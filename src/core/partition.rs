/// Exact half-cut partition (R, E) of V with |R| = |E| = N / 2.
#[derive(Clone, Debug)]
pub struct CutPartition {
    pub r_verts: Vec<usize>,
    pub e_verts: Vec<usize>,
    pub is_in_r: Vec<bool>,
    pub pos_in_side: Vec<usize>,
}

impl CutPartition {
    /// Construct and validate a half-cut partition (R, E) of `{0..n}`.
    pub fn from_sides(n: usize, r_verts: Vec<usize>, e_verts: Vec<usize>) -> Self {
        assert_eq!(n % 2, 0, "Vertex count n must be even, got {n}");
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
            assert_eq!(
                pos_in_side[u],
                usize::MAX,
                "Duplicate/overlapping vertex {u} in E"
            );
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
