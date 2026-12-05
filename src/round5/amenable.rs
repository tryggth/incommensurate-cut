use std::collections::VecDeque;
use std::time::Instant;

use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{CutPartition, GaussInt, GenId, WeightScheme};
use incommensurate_cut_experiment::schur::FullBulkResult;

/// Canonical helper to assemble a verified half-cut partition (R, E) of size M = N / 2.
fn build_cut_partition(n: usize, r_verts: Vec<usize>, e_verts: Vec<usize>) -> CutPartition {
    assert_eq!(n % 2, 0);
    let m_half = n / 2;
    assert_eq!(r_verts.len(), m_half);
    assert_eq!(e_verts.len(), m_half);

    let mut is_in_r = vec![false; n];
    let mut pos_in_side = vec![usize::MAX; n];
    for (pos, &u) in r_verts.iter().enumerate() {
        assert_eq!(pos_in_side[u], usize::MAX);
        is_in_r[u] = true;
        pos_in_side[u] = pos;
    }
    for (pos, &u) in e_verts.iter().enumerate() {
        assert_eq!(pos_in_side[u], usize::MAX);
        is_in_r[u] = false;
        pos_in_side[u] = pos;
    }
    for &p in &pos_in_side {
        assert_ne!(p, usize::MAX);
    }

    CutPartition {
        r_verts,
        e_verts,
        is_in_r,
        pos_in_side,
    }
}

/// Exact C_3 automorphism action R(u, v) = (-v, u - v) mod m (satisfies R^3 == I over Z).
#[inline]
pub const fn rot_c3(u: u32, v: u32, r: u32, m: u32) -> (u32, u32) {
    match r % 3 {
        0 => (u % m, v % m),
        1 => ((m - (v % m)) % m, ((u % m) + m - (v % m)) % m),
        2 => (((v % m) + m - (u % m)) % m, (m - (u % m)) % m),
        _ => unreachable!(),
    }
}

/// Element (x, y, r) of the 2D crystallographic wallpaper group p3_m = (Z / mZ)^2 x| C_3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct P3Elem {
    pub x: u32,
    pub y: u32,
    pub r: u32,
}

impl P3Elem {
    #[inline]
    pub const fn new(x: u32, y: u32, r: u32) -> Self {
        Self { x, y, r }
    }

    #[inline]
    pub const fn identity() -> Self {
        Self { x: 0, y: 0, r: 0 }
    }

    /// Canonical integer address idx_p3(x, y, r) = (x * m + y) * 3 + r in 0 .. 3*m^2.
    #[inline]
    pub const fn idx(self, m: u32) -> u64 {
        ((self.x as u64) * (m as u64) + (self.y as u64)) * 3 + (self.r as u64)
    }

    /// Semidirect group multiplication (x1, y1, r1) * (x2, y2, r2).
    #[inline]
    pub const fn mul(self, rhs: Self, m: u32) -> Self {
        let (dx, dy) = rot_c3(rhs.x, rhs.y, self.r, m);
        Self {
            x: (self.x + dx) % m,
            y: (self.y + dy) % m,
            r: (self.r + rhs.r) % 3,
        }
    }

    /// Archimedean integer sort key in Z (NOT reduced mod m): 4*x + 6*y + 8*r.
    #[inline]
    pub const fn arch_key(self) -> u64 {
        4 * (self.x as u64) + 6 * (self.y as u64) + 8 * (self.r as u64)
    }
}

/// 6 symmetric generators of p3_m = (Z / mZ)^2 x| C_3.
#[inline]
pub const fn p3_generator(gen: GenId, m: u32) -> P3Elem {
    match gen {
        GenId::G1 => P3Elem::new(1, 0, 0),
        GenId::G1Inv => P3Elem::new(m - 1, 0, 0),
        GenId::G2 => P3Elem::new(0, 0, 1),
        GenId::G2Inv => P3Elem::new(0, 0, 2),
        GenId::G3 => P3Elem::new(1, 0, 1),
        GenId::G3Inv => P3Elem::new(1, 1, 2),
    }
}

/// Deterministic 6-regular Cayley graph of amenable wallpaper group p3_m = (Z / mZ)^2 x| C_3.
pub struct P3Graph {
    pub m: u32,
    pub vertices: Vec<P3Elem>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl P3Graph {
    pub fn new(m: u32) -> Self {
        assert!(m >= 4 && m % 2 == 0, "p3_m requires even m >= 4, got {m}");
        let m_usize = m as usize;
        let expected_n = 3 * m_usize * m_usize;
        let mut vertices = Vec::with_capacity(expected_n);
        for x in 0..m {
            for y in 0..m {
                for r in 0..3 {
                    let elem = P3Elem::new(x, y, r);
                    assert_eq!(elem.idx(m) as usize, vertices.len());
                    vertices.push(elem);
                }
            }
        }
        assert_eq!(vertices.len(), expected_n);

        let gens: [(GenId, P3Elem); 6] = GenId::ALL.map(|g| (g, p3_generator(g, m)));
        let mut neighbors = Vec::with_capacity(expected_n);
        for &u_elem in &vertices {
            let mut row = [(0usize, GenId::G1); 6];
            for (k, &(gen_id, g_elem)) in gens.iter().enumerate() {
                let v_elem = u_elem.mul(g_elem, m);
                let v_id = v_elem.idx(m) as usize;
                row[k] = (v_id, gen_id);
            }
            neighbors.push(row);
        }

        Self {
            m,
            vertices,
            neighbors,
            identity_id: 0,
        }
    }

    #[inline]
    pub fn n(&self) -> usize {
        self.vertices.len()
    }
}

/// Incommensurate Archimedean half-cut R_p3 (M = N / 2):
/// sort ascending by (4*x + 6*y + 8*r, idx_p3(x, y, r)) in Z.
pub fn p3_cut(graph: &P3Graph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = graph.vertices[u];
        (e.arch_key(), e.idx(m))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Element (x, y, z) of the 3D 2-step nilpotent discrete Heisenberg group Heis_3(Z / mZ).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HeisElem {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl HeisElem {
    #[inline]
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub const fn identity() -> Self {
        Self { x: 0, y: 0, z: 0 }
    }

    /// Canonical integer address idx_heis(x, y, z) = (x * m + y) * m + z in 0 .. m^3.
    #[inline]
    pub const fn idx(self, m: u32) -> u64 {
        ((self.x as u64) * (m as u64) + (self.y as u64)) * (m as u64) + (self.z as u64)
    }

    /// Heisenberg multiplication: (x1, y1, z1) * (x2, y2, z2) = ((x1+x2)%m, (y1+y2)%m, (z1+z2+x1*y2)%m).
    #[inline]
    pub const fn mul(self, rhs: Self, m: u32) -> Self {
        let m64 = m as u64;
        Self {
            x: ((self.x as u64 + rhs.x as u64) % m64) as u32,
            y: ((self.y as u64 + rhs.y as u64) % m64) as u32,
            z: ((self.z as u64 + rhs.z as u64 + (self.x as u64) * (rhs.y as u64)) % m64) as u32,
        }
    }

    /// Archimedean integer sort key in Z (NOT reduced mod m): 4*x + 6*y + 8*z.
    #[inline]
    pub const fn arch_key(self) -> u64 {
        4 * (self.x as u64) + 6 * (self.y as u64) + 8 * (self.z as u64)
    }
}

/// 6 symmetric generators of Heis_3(Z / mZ).
#[inline]
pub const fn heis_generator(gen: GenId, m: u32) -> HeisElem {
    match gen {
        GenId::G1 => HeisElem::new(1, 0, 0),
        GenId::G1Inv => HeisElem::new(m - 1, 0, 0),
        GenId::G2 => HeisElem::new(0, 1, 0),
        GenId::G2Inv => HeisElem::new(0, m - 1, 0),
        GenId::G3 => HeisElem::new(2 % m, 2 % m, 1 % m),
        GenId::G3Inv => HeisElem::new((m - (2 % m)) % m, (m - (2 % m)) % m, 3 % m),
    }
}

/// Deterministic 6-regular Cayley graph of amenable 2-step nilpotent group Heis_3(Z / mZ).
pub struct Heis3Graph {
    pub m: u32,
    pub vertices: Vec<HeisElem>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl Heis3Graph {
    pub fn new(m: u32) -> Self {
        assert!(m >= 5 && m % 2 == 0, "Heis_3(Z/mZ) requires even m >= 6, got {m}");
        let m_usize = m as usize;
        let expected_n = m_usize * m_usize * m_usize;
        let mut vertices = Vec::with_capacity(expected_n);
        for x in 0..m {
            for y in 0..m {
                for z in 0..m {
                    let elem = HeisElem::new(x, y, z);
                    assert_eq!(elem.idx(m) as usize, vertices.len());
                    vertices.push(elem);
                }
            }
        }
        assert_eq!(vertices.len(), expected_n);

        let gens: [(GenId, HeisElem); 6] = GenId::ALL.map(|g| (g, heis_generator(g, m)));
        let mut neighbors = Vec::with_capacity(expected_n);
        for &u_elem in &vertices {
            let mut row = [(0usize, GenId::G1); 6];
            for (k, &(gen_id, g_elem)) in gens.iter().enumerate() {
                let v_elem = u_elem.mul(g_elem, m);
                let v_id = v_elem.idx(m) as usize;
                row[k] = (v_id, gen_id);
            }
            neighbors.push(row);
        }

        Self {
            m,
            vertices,
            neighbors,
            identity_id: 0,
        }
    }

    #[inline]
    pub fn n(&self) -> usize {
        self.vertices.len()
    }
}

/// Incommensurate Archimedean half-cut R_heis (M = N / 2):
/// sort ascending by (4*x + 6*y + 8*z, idx_heis(x, y, z)) in Z.
pub fn heis_cut(graph: &Heis3Graph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = graph.vertices[u];
        (e.arch_key(), e.idx(m))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Verify connectivity, strict 6-regularity, zero self-loops, and exact Hermitian pairing on any 6-regular Cayley graph.
pub fn verify_cayley_graph_structure(
    neighbors: &[[(usize, GenId); 6]],
    scheme: WeightScheme,
) -> (usize, usize) {
    let n = neighbors.len();
    assert!(n > 0);
    for u in 0..n {
        let mut targets = [0usize; 6];
        for (k, &(v, gen)) in neighbors[u].iter().enumerate() {
            assert_ne!(u, v, "Self-loop detected at vertex {u}");
            assert!(v < n, "Out-of-range neighbor {v} at vertex {u}");
            targets[k] = v;
            // Verify reverse edge exists with exact inverse generator and conjugate Gaussian weight.
            let w_uv = scheme.weight_gauss(gen);
            let rev = neighbors[v]
                .iter()
                .find(|&&(back, _)| back == u)
                .expect("Missing reverse edge");
            assert_eq!(rev.1, gen.inverse(), "Reverse edge generator mismatch");
            assert_eq!(
                scheme.weight_gauss(rev.1),
                w_uv.conj(),
                "Non-Hermitian edge weight pairing"
            );
        }
        targets.sort_unstable();
        for w in targets.windows(2) {
            assert_ne!(w[0], w[1], "Parallel/multi-edge detected at vertex {u}");
        }
    }

    // BFS from vertex 0 to verify full connectivity and compute eccentricity / radius lower bound.
    let mut dist = vec![usize::MAX; n];
    let mut q = VecDeque::new();
    dist[0] = 0;
    q.push_back(0usize);
    let mut visited = 0usize;
    let mut max_dist = 0usize;
    while let Some(u) = q.pop_front() {
        visited += 1;
        if dist[u] > max_dist {
            max_dist = dist[u];
        }
        for &(v, _) in &neighbors[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    assert_eq!(visited, n, "Graph is disconnected: visited {visited}/{n}");
    (visited, max_dist)
}

/// Compute exact Gaussian-integer walk holonomy along a word of generators starting from vertex `u`.
/// Returns `(end_vertex, holonomy_product)`.
pub fn walk_holonomy(
    neighbors: &[[(usize, GenId); 6]],
    start: usize,
    word: &[GenId],
    scheme: WeightScheme,
) -> (usize, GaussInt) {
    let mut cur = start;
    let mut prod = GaussInt::ONE;
    for &g in word {
        let &(next, gen_found) = neighbors[cur]
            .iter()
            .find(|&&(_, gen)| gen == g)
            .expect("Generator not found in neighbor row");
        assert_eq!(gen_found, g);
        prod = prod.mul(scheme.weight_gauss(g));
        cur = next;
    }
    (cur, prod)
}

/// Compute exact eigenvalues-only spectrum of the closed bulk adjacency operator H (N x N)
/// from any 6-regular neighbor table (Control A baseline for amenable groups).
pub fn full_bulk_eigenvalues_from_neighbors(
    neighbors: &[[(usize, GenId); 6]],
    scheme: WeightScheme,
) -> FullBulkResult {
    let t0 = Instant::now();
    let n = neighbors.len();
    let mut eigenvalues = match scheme {
        WeightScheme::Chiral => {
            let mut h = Mat::<c64>::zeros(n, n);
            for u in 0..n {
                for &(v, gen) in &neighbors[u] {
                    h[(u, v)] = scheme.weight_c64(gen);
                }
            }
            h.self_adjoint_eigenvalues(Side::Lower)
                .expect("Hermitian bulk eigensolver failed")
        }
        WeightScheme::Real => {
            let mut h = Mat::<f64>::zeros(n, n);
            for u in 0..n {
                for &(v, _) in &neighbors[u] {
                    h[(u, v)] = 1.0;
                }
            }
            h.self_adjoint_eigenvalues(Side::Lower)
                .expect("Symmetric bulk eigensolver failed")
        }
    };
    eigenvalues.sort_by(f64::total_cmp);
    FullBulkResult {
        eigenvalues,
        solve_seconds: t0.elapsed().as_secs_f64(),
    }
}
