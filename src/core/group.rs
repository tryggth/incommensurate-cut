use faer::c64;

use crate::core::partition::CutPartition;

/// Exact 2x2 matrix `[[a, b], [c, d]]` over `F_q` or `Z/mZ` stored in lex tuple order `(a, b, c, d)`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mat2 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

impl Mat2 {
    #[inline]
    pub const fn new(a: u32, b: u32, c: u32, d: u32) -> Self {
        Self { a, b, c, d }
    }

    #[inline]
    pub const fn identity() -> Self {
        Self::new(1, 0, 0, 1)
    }

    #[inline]
    pub fn det_mod(self, q: u32) -> u32 {
        let q64 = q as i64;
        let det = (self.a as i64) * (self.d as i64) - (self.b as i64) * (self.c as i64);
        det.rem_euclid(q64) as u32
    }

    /// Negation `-x mod q = ((q - a) mod q, (q - b) mod q, (q - c) mod q, (q - d) mod q)`.
    #[inline]
    pub const fn neg_mod(self, q: u32) -> Self {
        Self {
            a: (q - self.a) % q,
            b: (q - self.b) % q,
            c: (q - self.c) % q,
            d: (q - self.d) % q,
        }
    }

    /// Exact inverse of a det-1 matrix `[[a, b], [c, d]]` mod `q`: `[[d, -b], [-c, a]] mod q`.
    #[inline]
    pub const fn inv_sl2_mod(self, q: u32) -> Self {
        Self {
            a: self.d % q,
            b: (q - (self.b % q)) % q,
            c: (q - (self.c % q)) % q,
            d: self.a % q,
        }
    }

    /// Canonical representative of `[x]` in `SL(2, Z/mZ)/{+-I}`: `min(x, -x mod q)` in lex order.
    #[inline]
    pub fn canonical(self, q: u32) -> Self {
        let neg = self.neg_mod(q);
        if self < neg { self } else { neg }
    }

    /// Exact matrix multiplication `self * rhs mod q` (before projective canonicalization).
    #[inline]
    pub const fn mul_mod(self, rhs: Self, q: u32) -> Self {
        let a = (self.a * rhs.a + self.b * rhs.c) % q;
        let b = (self.a * rhs.b + self.b * rhs.d) % q;
        let c = (self.c * rhs.a + self.d * rhs.c) % q;
        let d = (self.c * rhs.b + self.d * rhs.d) % q;
        Self { a, b, c, d }
    }

    /// Right-multiplication in `PSL(2, F_q)` / `SL(2, Z/mZ)/{+-I}`: `[self * rhs mod q]`.
    #[inline]
    pub fn mul_canonical(self, rhs: Self, q: u32) -> Self {
        self.mul_mod(rhs, q).canonical(q)
    }

    /// Unique integer address `idx(x) = a*q^3 + b*q^2 + c*q + d`.
    #[inline]
    pub const fn idx(self, q: u32) -> u64 {
        let q = q as u64;
        (((self.a as u64) * q + (self.b as u64)) * q + (self.c as u64)) * q + (self.d as u64)
    }

    /// Incommensurate Archimedean primary key in `Z` (NOT reduced mod `q`):
    /// `S_arch(x) = 2*a + 3*b + 5*c + 7*d`.
    #[inline]
    pub const fn s_arch(self) -> u64 {
        2 * (self.a as u64) + 3 * (self.b as u64) + 5 * (self.c as u64) + 7 * (self.d as u64)
    }

    /// Composite-coefficient Archimedean sort key in `Z` (NOT reduced mod `m` or `q`):
    /// `S_comp(x) = 4*a + 6*b + 8*c + 9*d`.
    #[inline]
    pub const fn s_comp(self) -> u64 {
        4 * (self.a as u64) + 6 * (self.b as u64) + 8 * (self.c as u64) + 9 * (self.d as u64)
    }

    /// Projective bottom-row ratio `rho(x)` in `{0, 1, ..., q}` indexing right Borel cosets `B * x`.
    /// If `d != 0`: `(c * mod_inv(d, q)) mod q`; if `d == 0`: `q`.
    #[inline]
    pub fn rho(self, q: u32) -> u32 {
        if self.d == 0 {
            q
        } else {
            (self.c * mod_inv(self.d, q)) % q
        }
    }
}

/// Exact modular inverse of `a mod q` for prime `q` and `1 <= a < q` (extended Euclidean algorithm).
pub fn mod_inv(a: u32, q: u32) -> u32 {
    assert!(a > 0 && a < q, "mod_inv requires 0 < a < q, got a={a}, q={q}");
    let (mut t, mut new_t) = (0i64, 1i64);
    let (mut r, mut new_r) = (q as i64, a as i64);
    while new_r != 0 {
        let quotient = r / new_r;
        let tmp_t = t - quotient * new_t;
        t = new_t;
        new_t = tmp_t;
        let tmp_r = r - quotient * new_r;
        r = new_r;
        new_r = tmp_r;
    }
    assert_eq!(r, 1, "a={a} is not invertible mod q={q}");
    let inv = t.rem_euclid(q as i64) as u32;
    debug_assert_eq!((a * inv) % q, 1);
    inv
}

/// Exact Gaussian integer `re + i * im` for algebraic holonomy checks.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GaussInt {
    pub re: i32,
    pub im: i32,
}

impl GaussInt {
    pub const ONE: Self = Self { re: 1, im: 0 };
    pub const POS_I: Self = Self { re: 0, im: 1 };
    pub const NEG_I: Self = Self { re: 0, im: -1 };

    #[inline]
    pub const fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }

    #[inline]
    pub const fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    #[inline]
    pub fn to_c64(self) -> c64 {
        c64::new(self.re as f64, self.im as f64)
    }
}

/// The 6 symmetric generators of a 6-regular Cayley graph.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GenId {
    G1,
    G1Inv,
    G2,
    G2Inv,
    G3,
    G3Inv,
}

impl GenId {
    pub const ALL: [GenId; 6] = [
        GenId::G1,
        GenId::G1Inv,
        GenId::G2,
        GenId::G2Inv,
        GenId::G3,
        GenId::G3Inv,
    ];

    #[inline]
    pub const fn inverse(self) -> Self {
        match self {
            GenId::G1 => GenId::G1Inv,
            GenId::G1Inv => GenId::G1,
            GenId::G2 => GenId::G2Inv,
            GenId::G2Inv => GenId::G2,
            GenId::G3 => GenId::G3Inv,
            GenId::G3Inv => GenId::G3,
        }
    }

    #[inline]
    pub fn matrix(self, q: u32) -> Mat2 {
        assert!(q % 2 == 1 && q >= 5, "q must be an odd prime >= 5");
        let inv2 = (q + 1) / 2;
        match self {
            GenId::G1 => Mat2::new(1, 1, 0, 1),
            GenId::G1Inv => Mat2::new(1, q - 1, 0, 1),
            GenId::G2 => Mat2::new(1, 0, 1, 1),
            GenId::G2Inv => Mat2::new(1, 0, q - 1, 1),
            GenId::G3 => Mat2::new(2, 0, 0, inv2),
            GenId::G3Inv => Mat2::new(inv2, 0, 0, 2),
        }
    }

    /// Division-free `SL(2, Z)` generators reduced mod `m` (Arnold cat `g3 = [[2, 1], [1, 1]]`).
    #[inline]
    pub fn composite_matrix(self, m: u32) -> Mat2 {
        assert!(m >= 4, "Composite ring modulus m must be >= 4, got {m}");
        match self {
            GenId::G1 => Mat2::new(1, 1, 0, 1),
            GenId::G1Inv => Mat2::new(1, m - 1, 0, 1),
            GenId::G2 => Mat2::new(1, 0, 1, 1),
            GenId::G2Inv => Mat2::new(1, 0, m - 1, 1),
            GenId::G3 => Mat2::new(2, 1, 1, 1),
            GenId::G3Inv => Mat2::new(1, m - 1, m - 1, 2),
        }
    }
}

/// Edge weight scheme: Chiral Gaussian-integer weights (Class A) vs Real unoriented weights (Class AI).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WeightScheme {
    Chiral,
    Real,
}

impl WeightScheme {
    /// Exact Gaussian-integer edge weight `w(s)` for `H[u, u * s] = w(s)`.
    #[inline]
    pub const fn weight_gauss(self, gen: GenId) -> GaussInt {
        match self {
            WeightScheme::Chiral => match gen {
                GenId::G1 | GenId::G1Inv => GaussInt::ONE,
                GenId::G2 => GaussInt::POS_I,
                GenId::G2Inv => GaussInt::NEG_I,
                GenId::G3 => GaussInt::POS_I,
                GenId::G3Inv => GaussInt::NEG_I,
            },
            WeightScheme::Real => GaussInt::ONE,
        }
    }

    #[inline]
    pub fn weight_c64(self, gen: GenId) -> c64 {
        self.weight_gauss(gen).to_c64()
    }
}

/// Exact Cayley graph of `PSL(2, F_q)` with right-multiplication edges.
pub struct PslGraph {
    pub q: u32,
    pub vertices: Vec<Mat2>,
    lookup: Vec<usize>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl PslGraph {
    /// Construct `PSL(2, F_q)` deterministically with zero hashing and zero randomness.
    pub fn new(q: u32) -> Self {
        assert!(q % 2 == 1 && q >= 5, "q must be an odd prime >= 5");
        let q_usize = q as usize;
        let table_len = q_usize * q_usize * q_usize * q_usize;
        let expected_n = (q_usize * (q_usize * q_usize - 1)) / 2;

        let mut vertices = Vec::with_capacity(expected_n);
        let mut lookup = vec![usize::MAX; table_len];

        for a in 0..q {
            for b in 0..q {
                for c in 0..q {
                    for d in 0..q {
                        let x = Mat2::new(a, b, c, d);
                        if x.det_mod(q) == 1 && x < x.neg_mod(q) {
                            let id = vertices.len();
                            vertices.push(x);
                            lookup[x.idx(q) as usize] = id;
                        }
                    }
                }
            }
        }

        assert_eq!(
            vertices.len(),
            expected_n,
            "PSL(2, F_{q}) vertex count mismatch: got {}, expected {}",
            vertices.len(),
            expected_n
        );

        let gen_mats: [(GenId, Mat2); 6] = GenId::ALL.map(|g| (g, g.matrix(q)));
        let mut neighbors = Vec::with_capacity(expected_n);
        for &u_mat in &vertices {
            let mut row = [(0usize, GenId::G1); 6];
            for (k, &(gen_id, g_mat)) in gen_mats.iter().enumerate() {
                let v_mat = u_mat.mul_canonical(g_mat, q);
                let v_id = lookup[v_mat.idx(q) as usize];
                assert_ne!(v_id, usize::MAX, "Neighbor {:?} not found in PSL(2, F_{q})", v_mat);
                row[k] = (v_id, gen_id);
            }
            neighbors.push(row);
        }

        let id_mat = Mat2::identity().canonical(q);
        let identity_id = lookup[id_mat.idx(q) as usize];
        assert_ne!(identity_id, usize::MAX);

        Self {
            q,
            vertices,
            lookup,
            neighbors,
            identity_id,
        }
    }

    #[inline]
    pub fn n(&self) -> usize {
        self.vertices.len()
    }

    #[inline]
    pub fn lookup_mat(&self, x: Mat2) -> usize {
        let canon = x.canonical(self.q);
        let id = self.lookup[canon.idx(self.q) as usize];
        assert_ne!(id, usize::MAX, "Matrix {:?} not in PSL(2, F_{})", canon, self.q);
        id
    }

    /// Return the exact Gaussian-integer matrix entry `H[u, v]` (or 0 if non-adjacent).
    pub fn entry_gauss(&self, u: usize, v: usize, scheme: WeightScheme) -> GaussInt {
        for &(nbr, gen) in &self.neighbors[u] {
            if nbr == v {
                return scheme.weight_gauss(gen);
            }
        }
        GaussInt { re: 0, im: 0 }
    }
}

/// Canonical display label for Track 2 composite-ring quotient `SL(2, Z/mZ)/{+-I}`.
#[inline]
pub fn sl2_ring_label(m: u32) -> String {
    format!("SL(2,Z/{m}Z)/{{+-I}}")
}

/// Exact order `|SL(2, Z/mZ)/{+-I}| = (m^3 / 2) * prod_{p | m} (1 - 1/p^2)` for `m >= 4`.
pub fn expected_sl2_ring_order(m: u32) -> usize {
    assert!(m >= 4, "Composite ring modulus m must be >= 4, got {m}");
    let m64 = m as u64;
    let mut res = (m64 * m64 * m64) / 2;
    let mut rem = m64;
    let mut p = 2u64;
    while p * p <= rem {
        if rem % p == 0 {
            while rem % p == 0 {
                rem /= p;
            }
            res = (res / (p * p)) * (p * p - 1);
        }
        p += 1;
    }
    if rem > 1 {
        let p = rem;
        res = (res / (p * p)) * (p * p - 1);
    }
    res as usize
}

/// Deterministic Cayley graph of `SL(2, Z / mZ) / {+-I}` over a composite ring `Z / mZ`.
pub struct CompositeRingGraph {
    pub m: u32,
    pub vertices: Vec<Mat2>,
    lookup: Vec<usize>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl CompositeRingGraph {
    pub fn new(m: u32) -> Self {
        assert!(m >= 4, "Composite ring modulus m must be >= 4, got {m}");
        let m_usize = m as usize;
        let table_len = m_usize * m_usize * m_usize * m_usize;
        let expected_n = expected_sl2_ring_order(m);

        let mut vertices = Vec::with_capacity(expected_n);
        let mut lookup = vec![usize::MAX; table_len];

        for a in 0..m {
            for b in 0..m {
                for c in 0..m {
                    for d in 0..m {
                        let x = Mat2::new(a, b, c, d);
                        if x.det_mod(m) == 1 {
                            let neg = x.neg_mod(m);
                            assert_ne!(x, neg, "Unexpected fixed point x == -x mod {m}: {x:?}");
                            if x < neg {
                                let id = vertices.len();
                                vertices.push(x);
                                lookup[x.idx(m) as usize] = id;
                            }
                        }
                    }
                }
            }
        }

        assert_eq!(
            vertices.len(),
            expected_n,
            "SL(2,Z/{m}Z)/{{+-I}} vertex count mismatch: got {}, expected {}",
            vertices.len(),
            expected_n
        );

        let gen_mats: [(GenId, Mat2); 6] = GenId::ALL.map(|g| (g, g.composite_matrix(m)));
        let mut neighbors = Vec::with_capacity(expected_n);
        for &u_mat in &vertices {
            let mut row = [(0usize, GenId::G1); 6];
            for (k, &(gen_id, g_mat)) in gen_mats.iter().enumerate() {
                let v_mat = u_mat.mul_canonical(g_mat, m);
                let v_id = lookup[v_mat.idx(m) as usize];
                assert_ne!(
                    v_id,
                    usize::MAX,
                    "Neighbor {:?} not found in SL(2,Z/{m}Z)/{{+-I}}",
                    v_mat
                );
                row[k] = (v_id, gen_id);
            }
            neighbors.push(row);
        }

        let id_mat = Mat2::identity().canonical(m);
        let identity_id = lookup[id_mat.idx(m) as usize];
        assert_ne!(identity_id, usize::MAX);

        Self {
            m,
            vertices,
            lookup,
            neighbors,
            identity_id,
        }
    }

    #[inline]
    pub fn n(&self) -> usize {
        self.vertices.len()
    }

    pub fn entry_gauss(&self, u: usize, v: usize, scheme: WeightScheme) -> GaussInt {
        for &(nbr, gen) in &self.neighbors[u] {
            if nbr == v {
                return scheme.weight_gauss(gen);
            }
        }
        GaussInt { re: 0, im: 0 }
    }

    #[inline]
    pub fn lookup_mat(&self, x: Mat2) -> usize {
        let canon = x.canonical(self.m);
        let id = self.lookup[canon.idx(self.m) as usize];
        assert_ne!(id, usize::MAX);
        id
    }
}

/// Cut 1: Incommensurate Archimedean Cut `R_inc` on `PSL(2, F_q)` sorted by `(S_arch, idx)`.
pub fn incommensurate_cut(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let m = n / 2;

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (x.s_arch(), x.idx(q))
    });

    CutPartition::from_sides(n, order[..m].to_vec(), order[m..].to_vec())
}

/// Cut 1b: Composite-key incommensurate half-cut `R_comp` on `PSL(2, F_q)` sorted by `(S_comp, idx)`.
pub fn composite_cut_psl(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (x.s_comp(), x.idx(q))
    });

    CutPartition::from_sides(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Composite half-cut `R_comp` on `SL(2, Z/mZ)/{+-I}` sorted by `(S_comp, idx)`.
pub fn composite_cut_ring(graph: &CompositeRingGraph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m_half = n / 2;

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (x.s_comp(), x.idx(m))
    });

    CutPartition::from_sides(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Cut 2: Commensurate Algebraic Right-Borel Cut `R_alg` (Condition B).
pub fn algebraic_borel_cut(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let q_usize = q as usize;
    let expected_coset_size = (q_usize * (q_usize - 1)) / 2;
    let threshold = (q + 1) / 2;

    let mut coset_counts = vec![0usize; q_usize + 1];
    let mut r_verts = Vec::with_capacity(n / 2);
    let mut e_verts = Vec::with_capacity(n / 2);

    for u in 0..n {
        let rho = graph.vertices[u].rho(q);
        coset_counts[rho as usize] += 1;
        if rho < threshold {
            r_verts.push(u);
        } else {
            e_verts.push(u);
        }
    }

    for (rho, &cnt) in coset_counts.iter().enumerate() {
        assert_eq!(
            cnt, expected_coset_size,
            "Borel coset rho={rho} for q={q} has size {cnt}, expected {expected_coset_size}"
        );
    }

    r_verts.sort_by_key(|&u| (graph.vertices[u].rho(q), graph.vertices[u].idx(q)));
    e_verts.sort_by_key(|&u| (graph.vertices[u].rho(q), graph.vertices[u].idx(q)));

    CutPartition::from_sides(n, r_verts, e_verts)
}
