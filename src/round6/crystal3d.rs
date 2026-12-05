use incommensurate_cut_experiment::group::{CutPartition, GenId};
use serde::Serialize;

use crate::round5::amenable::P3Graph;
use crate::round5::dirichlet::{audit_cut_topology, CutTopologyAudit};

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

/// Swap sides R <-> E of a CutPartition to audit exterior bath topology E with the exact same routine.
pub fn swap_cut_sides(cut: &CutPartition) -> CutPartition {
    CutPartition {
        r_verts: cut.e_verts.clone(),
        e_verts: cut.r_verts.clone(),
        is_in_r: cut.is_in_r.iter().map(|&b| !b).collect(),
        pos_in_side: cut.pos_in_side.clone(),
    }
}

/// Complete two-sided combinatorial topology audit for both interior R and exterior bath E.
#[derive(Clone, Debug, Serialize)]
pub struct BothSideTopologyAudit {
    pub n: usize,
    pub m: usize,
    pub boundary_dr: usize,
    pub cut_edges: usize,
    pub b_over_m: f64,
    pub r_side: CutTopologyAudit,
    pub e_side: CutTopologyAudit,
}

/// Audit cut boundary fraction B/M and induced graph percolation on BOTH R and E.
pub fn audit_both_sides(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
) -> BothSideTopologyAudit {
    let n = neighbors.len();
    let m = cut.m();
    let mut boundary_dr = 0usize;
    let mut cut_edges = 0usize;
    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut dc = 0usize;
        for &(v, _) in &neighbors[u] {
            if !cut.is_in_r[v] {
                dc += 1;
            }
        }
        if dc > 0 {
            boundary_dr += 1;
            cut_edges += dc;
        }
    }
    let r_side = audit_cut_topology(neighbors, cut);
    let swapped = swap_cut_sides(cut);
    let e_side = audit_cut_topology(neighbors, &swapped);

    BothSideTopologyAudit {
        n,
        m,
        boundary_dr,
        cut_edges,
        b_over_m: (boundary_dr as f64) / (m as f64),
        r_side,
        e_side,
    }
}

/// Exact cyclic axis action P(x, y, z) = (z, x, y) satisfying P^3 == I over Z for all m.
#[inline]
pub const fn rot3d(x: u32, y: u32, z: u32, r: u32) -> (u32, u32, u32) {
    match r % 3 {
        0 => (x, y, z),
        1 => (z, x, y),
        2 => (y, z, x),
        _ => unreachable!(),
    }
}

/// Element (x, y, z, r) of the 3D virtually-Abelian crystal c3_m = (Z / mZ)^3 x| C_3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct C3Elem {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub r: u32,
}

impl C3Elem {
    #[inline]
    pub const fn new(x: u32, y: u32, z: u32, r: u32) -> Self {
        Self { x, y, z, r }
    }

    #[inline]
    pub const fn identity() -> Self {
        Self {
            x: 0,
            y: 0,
            z: 0,
            r: 0,
        }
    }

    /// Canonical address idx_c3(x, y, z, r) = (((x * m + y) * m + z) * 3) + r in 0 .. 3*m^3.
    #[inline]
    pub const fn idx(self, m: u32) -> u64 {
        let m64 = m as u64;
        ((((self.x as u64) * m64 + (self.y as u64)) * m64 + (self.z as u64)) * 3)
            + (self.r as u64)
    }

    /// Semidirect multiplication (x1, y1, z1, r1) * (x2, y2, z2, r2).
    #[inline]
    pub const fn mul(self, rhs: Self, m: u32) -> Self {
        let (dx, dy, dz) = rot3d(rhs.x, rhs.y, rhs.z, self.r);
        Self {
            x: (self.x + dx) % m,
            y: (self.y + dy) % m,
            z: (self.z + dz) % m,
            r: (self.r + rhs.r) % 3,
        }
    }

    /// Planar Folner Archimedean key in Z: 4*x + 6*y + 8*z + 9*r.
    #[inline]
    pub const fn planar_key(self) -> u64 {
        4 * (self.x as u64) + 6 * (self.y as u64) + 8 * (self.z as u64) + 9 * (self.r as u64)
    }

    /// Quadratic sheared non-Folner key in Z: 4*x + 6*y + 8*z + 9*r + 12 * ((x*y + y*z + z*x) % m).
    #[inline]
    pub const fn shear_key(self, m: u32) -> u64 {
        let x = self.x as u64;
        let y = self.y as u64;
        let z = self.z as u64;
        let m64 = m as u64;
        let quad = (x * y + y * z + z * x) % m64;
        self.planar_key() + 12 * quad
    }
}

/// 6 symmetric screw/crystal generators of c3_m = (Z / mZ)^3 x| C_3.
#[inline]
pub const fn c3_generator(gen: GenId, m: u32) -> C3Elem {
    match gen {
        GenId::G1 => C3Elem::new(1, 0, 0, 0),
        GenId::G1Inv => C3Elem::new(m - 1, 0, 0, 0),
        GenId::G2 => C3Elem::new(0, 0, 0, 1),
        GenId::G2Inv => C3Elem::new(0, 0, 0, 2),
        GenId::G3 => C3Elem::new(1, 0, 0, 1),
        GenId::G3Inv => C3Elem::new(0, 0, m - 1, 2),
    }
}

/// Deterministic 6-regular Cayley graph of amenable 3D crystal c3_m = (Z / mZ)^3 x| C_3.
pub struct C3Graph {
    pub m: u32,
    pub vertices: Vec<C3Elem>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl C3Graph {
    pub fn new(m: u32) -> Self {
        assert!(m >= 4 && m % 2 == 0, "c3_m requires even m >= 4, got {m}");
        let m_usize = m as usize;
        let expected_n = 3 * m_usize * m_usize * m_usize;
        let mut vertices = Vec::with_capacity(expected_n);
        for x in 0..m {
            for y in 0..m {
                for z in 0..m {
                    for r in 0..3 {
                        let elem = C3Elem::new(x, y, z, r);
                        assert_eq!(elem.idx(m) as usize, vertices.len());
                        vertices.push(elem);
                    }
                }
            }
        }
        assert_eq!(vertices.len(), expected_n);

        let gens: [(GenId, C3Elem); 6] = GenId::ALL.map(|g| (g, c3_generator(g, m)));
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

/// Quadrant 2: 2D p3_m + Quadratic Sheared Non-Folner Cut R_p3_shear (M = N / 2).
/// Sort ascending by (4*x + 6*y + 8*r + 12 * ((x*y + x*x + y*y) % m), idx_p3(x, y, r)) in Z.
pub fn p3_shear_cut(graph: &P3Graph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m64 = m as u64;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = graph.vertices[u];
        let x = e.x as u64;
        let y = e.y as u64;
        let quad = (x * y + x * x + y * y) % m64;
        (e.arch_key() + 12 * quad, e.idx(m))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Quadrant 3: 3D c3_m + Planar Folner Cut R_c3_planar (M = N / 2).
/// Sort ascending by (4*x + 6*y + 8*z + 9*r, idx_c3(x, y, z, r)) in Z.
pub fn c3_planar_cut(graph: &C3Graph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = graph.vertices[u];
        (e.planar_key(), e.idx(m))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Quadrant 4: 3D c3_m + Quadratic Sheared Non-Folner Cut R_c3_shear (M = N / 2).
/// Sort ascending by (4*x + 6*y + 8*z + 9*r + 12 * ((x*y + y*z + z*x) % m), idx_c3(x, y, z, r)) in Z.
pub fn c3_shear_cut(graph: &C3Graph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = graph.vertices[u];
        (e.shear_key(m), e.idx(m))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}
