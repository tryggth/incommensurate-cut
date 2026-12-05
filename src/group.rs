use faer::c64;

/// Exact 2x2 matrix [[a, b], [c, d]] over F_q stored in lexicographic tuple order (a, b, c, d).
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

    /// Negation -x mod q = ((q - a) mod q, (q - b) mod q, (q - c) mod q, (q - d) mod q).
    #[inline]
    pub const fn neg_mod(self, q: u32) -> Self {
        Self {
            a: (q - self.a) % q,
            b: (q - self.b) % q,
            c: (q - self.c) % q,
            d: (q - self.d) % q,
        }
    }

    /// Canonical representative of [x] in PSL(2, F_q): min(x, -x mod q) in 4-tuple lex order.
    #[inline]
    pub fn canonical(self, q: u32) -> Self {
        let neg = self.neg_mod(q);
        if self < neg { self } else { neg }
    }

    /// Exact matrix multiplication self * rhs mod q (before projective canonicalization).
    #[inline]
    pub const fn mul_mod(self, rhs: Self, q: u32) -> Self {
        let a = (self.a * rhs.a + self.b * rhs.c) % q;
        let b = (self.a * rhs.b + self.b * rhs.d) % q;
        let c = (self.c * rhs.a + self.d * rhs.c) % q;
        let d = (self.c * rhs.b + self.d * rhs.d) % q;
        Self { a, b, c, d }
    }

    /// Right-multiplication in PSL(2, F_q): [self * rhs mod q].
    #[inline]
    pub fn mul_canonical(self, rhs: Self, q: u32) -> Self {
        self.mul_mod(rhs, q).canonical(q)
    }

    /// Unique integer address idx(x) = a*q^3 + b*q^2 + c*q + d.
    #[inline]
    pub const fn idx(self, q: u32) -> u64 {
        let q = q as u64;
        (((self.a as u64) * q + (self.b as u64)) * q + (self.c as u64)) * q + (self.d as u64)
    }

    /// Incommensurate Archimedean primary key in Z (NOT reduced mod q):
    /// S_arch(x) = 2*a + 3*b + 5*c + 7*d.
    #[inline]
    pub const fn s_arch(self) -> u64 {
        2 * (self.a as u64) + 3 * (self.b as u64) + 5 * (self.c as u64) + 7 * (self.d as u64)
    }

    /// Projective bottom-row ratio rho(x) in {0, 1, ..., q} indexing right Borel cosets B * x.
    /// If d != 0: (c * mod_inv(d, q)) mod q; if d == 0: q.
    #[inline]
    pub fn rho(self, q: u32) -> u32 {
        if self.d == 0 {
            q
        } else {
            (self.c * mod_inv(self.d, q)) % q
        }
    }
}

/// Exact modular inverse of a mod q for prime q and 1 <= a < q (extended Euclidean algorithm).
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

/// Exact Gaussian integer (re + i * im) for algebraic holonomy checks.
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

/// The 6 symmetric generators of the Cayley graph.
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
}

/// Edge weight scheme: Chiral Gaussian-integer weights (A, B, D) vs Real unoriented weights (C).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WeightScheme {
    Chiral,
    Real,
}

impl WeightScheme {
    /// Exact Gaussian-integer edge weight w(s) for H[u, u * s] = w(s).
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

/// Exact Cayley graph of PSL(2, F_q) with right-multiplication edges.
pub struct PslGraph {
    pub q: u32,
    pub vertices: Vec<Mat2>,
    lookup: Vec<usize>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl PslGraph {
    /// Construct PSL(2, F_q) deterministically with zero hashing and zero randomness.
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

    /// Return the exact Gaussian-integer matrix entry H[u, v] (or 0 if non-adjacent).
    pub fn entry_gauss(&self, u: usize, v: usize, scheme: WeightScheme) -> GaussInt {
        for &(nbr, gen) in &self.neighbors[u] {
            if nbr == v {
                return scheme.weight_gauss(gen);
            }
        }
        GaussInt { re: 0, im: 0 }
    }
}

/// Exact half-cut partition (R, E) of V with |R| = |E| = N / 2.
#[derive(Clone, Debug)]
pub struct CutPartition {
    pub r_verts: Vec<usize>,
    pub e_verts: Vec<usize>,
    pub is_in_r: Vec<bool>,
    pub pos_in_side: Vec<usize>,
}

impl CutPartition {
    fn from_sides(n: usize, r_verts: Vec<usize>, e_verts: Vec<usize>) -> Self {
        assert_eq!(n % 2, 0);
        let m = n / 2;
        assert_eq!(r_verts.len(), m, "|R| must equal N / 2");
        assert_eq!(e_verts.len(), m, "|E| must equal N / 2");

        let mut is_in_r = vec![false; n];
        let mut pos_in_side = vec![usize::MAX; n];

        for (pos, &u) in r_verts.iter().enumerate() {
            assert_eq!(pos_in_side[u], usize::MAX, "Duplicate vertex {u} in R");
            is_in_r[u] = true;
            pos_in_side[u] = pos;
        }
        for (pos, &u) in e_verts.iter().enumerate() {
            assert_eq!(pos_in_side[u], usize::MAX, "Duplicate/overlapping vertex {u} in E");
            is_in_r[u] = false;
            pos_in_side[u] = pos;
        }
        for (u, &p) in pos_in_side.iter().enumerate() {
            assert_ne!(p, usize::MAX, "Vertex {u} missing from partition");
        }

        Self {
            r_verts,
            e_verts,
            is_in_r,
            pos_in_side,
        }
    }

    #[inline]
    pub fn m(&self) -> usize {
        self.r_verts.len()
    }
}

/// Cut 1: Incommensurate Archimedean Cut R_inc (Conditions C and D).
/// Sort V ascending by (S_arch(x) = 2a + 3b + 5c + 7d in Z, idx(x) = a*q^3 + b*q^2 + c*q + d).
/// First M = N / 2 vertices form R_inc; remaining M form E_inc.
pub fn incommensurate_cut(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let m = n / 2;

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (x.s_arch(), x.idx(q))
    });

    let r_verts = order[..m].to_vec();
    let e_verts = order[m..].to_vec();
    CutPartition::from_sides(n, r_verts, e_verts)
}

/// Cut 2: Commensurate Algebraic Right-Borel Cut R_alg (Condition B).
/// R_alg = {x in V : rho(x) < (q + 1) / 2}; E_alg = V \ R_alg.
/// Asserts every coset rho in {0, ..., q} has exact size q * (q - 1) / 2.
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

    // Deterministic canonical ordering within each side.
    r_verts.sort_by_key(|&u| (graph.vertices[u].rho(q), graph.vertices[u].idx(q)));
    e_verts.sort_by_key(|&u| (graph.vertices[u].rho(q), graph.vertices[u].idx(q)));

    CutPartition::from_sides(n, r_verts, e_verts)
}
