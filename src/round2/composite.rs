use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{
    CutPartition, GaussInt, GenId, Mat2, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::{
    FullBulkResult, SchurFoldResult, E0_SHIFT, MAX_SOLVER_RESIDUAL,
};
use rayon::prelude::*;

/// Composite-coefficient Archimedean sort key in Z (NOT reduced mod m or q):
/// S_comp(x) = 4*a + 6*b + 8*c + 9*d (first four composite integers).
#[inline]
pub const fn s_comp(x: Mat2) -> u64 {
    4 * (x.a as u64) + 6 * (x.b as u64) + 8 * (x.c as u64) + 9 * (x.d as u64)
}

/// Construct the composite-key half-cut R_comp on an existing Round 1 PSL(2, F_q) graph.
pub fn composite_cut_psl(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let m_half = n / 2;
    assert_eq!(n % 2, 0);

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (s_comp(x), x.idx(q))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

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

/// Exact order |PSL(2, Z / mZ)| = (m^3 / 2) * prod_{p | m} (1 - 1/p^2) for m >= 4.
pub fn expected_psl_ring_order(m: u32) -> usize {
    assert!(m >= 4);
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

/// Division-free SL(2, Z) generators reduced mod m (Arnold cat g3 = [[2, 1], [1, 1]]).
#[inline]
pub fn composite_gen_matrix(gen: GenId, m: u32) -> Mat2 {
    assert!(m >= 4);
    match gen {
        GenId::G1 => Mat2::new(1, 1, 0, 1),
        GenId::G1Inv => Mat2::new(1, m - 1, 0, 1),
        GenId::G2 => Mat2::new(1, 0, 1, 1),
        GenId::G2Inv => Mat2::new(1, 0, m - 1, 1),
        GenId::G3 => Mat2::new(2, 1, 1, 1),
        GenId::G3Inv => Mat2::new(1, m - 1, m - 1, 2),
    }
}

/// Deterministic Cayley graph of PSL(2, Z / mZ) over a composite ring Z / mZ.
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
        let expected_n = expected_psl_ring_order(m);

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
            "PSL(2, Z/{m}Z) vertex count mismatch: got {}, expected {}",
            vertices.len(),
            expected_n
        );

        let gen_mats: [(GenId, Mat2); 6] = GenId::ALL.map(|g| (g, composite_gen_matrix(g, m)));
        let mut neighbors = Vec::with_capacity(expected_n);
        for &u_mat in &vertices {
            let mut row = [(0usize, GenId::G1); 6];
            for (k, &(gen_id, g_mat)) in gen_mats.iter().enumerate() {
                let v_mat = u_mat.mul_canonical(g_mat, m);
                let v_id = lookup[v_mat.idx(m) as usize];
                assert_ne!(
                    v_id,
                    usize::MAX,
                    "Neighbor {:?} not found in PSL(2, Z/{m}Z)",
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

/// Composite half-cut R_comp on PSL(2, Z / mZ) sorted by (S_comp(x), idx(x)).
pub fn composite_cut_ring(graph: &CompositeRingGraph) -> CutPartition {
    let n = graph.n();
    let m = graph.m;
    let m_half = n / 2;

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (s_comp(x), x.idx(m))
    });

    build_cut_partition(n, order[..m_half].to_vec(), order[m_half..].to_vec())
}

/// Full dense N x N Hermitian EVD for closed bulk H on PSL(2, Z / mZ) (Control A).
pub fn full_bulk_eigenvalues_ring(
    graph: &CompositeRingGraph,
    scheme: WeightScheme,
) -> FullBulkResult {
    let t0 = Instant::now();
    let n = graph.n();
    let mut h = Mat::<c64>::zeros(n, n);
    for u in 0..n {
        for &(v, gen) in &graph.neighbors[u] {
            h[(u, v)] = scheme.weight_c64(gen);
        }
    }

    let mut evals = h
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for composite-ring full bulk H");
    evals.sort_by(f64::total_cmp);
    let solve_seconds = t0.elapsed().as_secs_f64();

    FullBulkResult {
        eigenvalues: evals,
        solve_seconds,
    }
}

/// Exact Schur-complement folding at E_0 = 0.5 on PSL(2, Z / mZ).
pub fn schur_fold_ring_and_eigenvalues(
    graph: &CompositeRingGraph,
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    match scheme {
        WeightScheme::Chiral => schur_fold_ring_complex(graph, cut, scheme),
        WeightScheme::Real => schur_fold_ring_real(graph, cut),
    }
}

fn schur_fold_ring_complex(
    graph: &CompositeRingGraph,
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    let t_fold = Instant::now();
    let m_half = cut.m();

    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m_half];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m_half];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m_half {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &graph.neighbors[u] {
            let w = scheme.weight_c64(gen);
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push((cut.pos_in_side[v], w));
            } else {
                to_e.push((cut.pos_in_side[v], w));
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m_half {
        let u = cut.e_verts[i_e];
        for &(v, gen) in &graph.neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push((cut.pos_in_side[v], scheme.weight_c64(gen)));
            }
        }
    }

    let b_len = dr_local_indices.len();

    let mut a_ee = Mat::<c64>::zeros(m_half, m_half);
    for i_e in 0..m_half {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<c64>::zeros(m_half, b_len);
    for bi in 0..b_len {
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = w.conj();
        }
    }
    factor.solve_in_place(&mut x_bdry);

    let h_er_frob_sq: f64 = h_re_bdry_rows
        .iter()
        .flat_map(|row| row.iter())
        .map(|&(_, w)| w.re * w.re + w.im * w.im)
        .sum();
    let compute_rel_res_c64 = |x: &Mat<c64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![c64::new(0.0, 0.0); m_half];
                for i_e in 0..m_half {
                    let mut acc = x[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                    for &(j_e, w) in &h_ee_rows[i_e] {
                        acc += w * x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &(j_e, w) in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= w.conj();
                }
                let mut sum_sq = 0.0f64;
                for val in ax_col {
                    sum_sq += val.re * val.re + val.im * val.im;
                }
                sum_sq
            })
            .collect();
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / h_er_frob_sq).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res_c64(&x_bdry);
    for _step in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<c64>::zeros(m_half, b_len);
        for bi in 0..b_len {
            for i_e in 0..m_half {
                let mut acc = x_bdry[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                for &(j_e, w) in &h_ee_rows[i_e] {
                    acc += w * x_bdry[(j_e, bi)];
                }
                r_bdry[(i_e, bi)] = -acc;
            }
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                r_bdry[(j_e, bi)] += w.conj();
            }
        }
        factor.solve_in_place(&mut r_bdry);
        for bi in 0..b_len {
            for i_e in 0..m_half {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_c64(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Composite-ring chiral solver residual {} >= {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    let mut sigma_dr = Mat::<c64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = c64::new(0.0, 0.0);
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                acc += w * x_bdry[(j_e, bj)];
            }
            sigma_dr[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);

    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);

    let mut h_eff = Mat::<c64>::zeros(m_half, m_half);
    for i_r in 0..m_half {
        for &(j_r, w) in &h_rr_rows[i_r] {
            h_eff[(i_r, j_r)] = w;
        }
    }
    for bj in 0..b_len {
        let j_r = dr_local_indices[bj];
        for bi in 0..b_len {
            let i_r = dr_local_indices[bi];
            h_eff[(i_r, j_r)] -= sigma_dr[(bi, bj)];
        }
    }
    let heff_pre_sym_max_asym = symmetrize_hermitian_c64(&mut h_eff);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    let t_sig = Instant::now();
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for composite-ring Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);
    let sigma_dr_evd_seconds = t_sig.elapsed().as_secs_f64();
    drop(sigma_dr);

    let t_heff = Instant::now();
    let mut h_eff_eigenvalues = h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for composite-ring H_eff");
    h_eff_eigenvalues.sort_by(f64::total_cmp);
    let h_eff_evd_seconds = t_heff.elapsed().as_secs_f64();
    drop(h_eff);

    SchurFoldResult {
        m: m_half,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        h_eff_eigenvalues,
        sigma_dr_eigenvalues,
        factor_solve_seconds,
        h_eff_evd_seconds,
        sigma_dr_evd_seconds,
    }
}

fn schur_fold_ring_real(graph: &CompositeRingGraph, cut: &CutPartition) -> SchurFoldResult {
    let t_fold = Instant::now();
    let m_half = cut.m();

    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m_half];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m_half];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m_half {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _gen) in &graph.neighbors[u] {
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push(cut.pos_in_side[v]);
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m_half {
        let u = cut.e_verts[i_e];
        for &(v, _gen) in &graph.neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }

    let b_len = dr_local_indices.len();

    let mut a_ee = Mat::<f64>::zeros(m_half, m_half);
    for i_e in 0..m_half {
        a_ee[(i_e, i_e)] = -E0_SHIFT;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<f64>::zeros(m_half, b_len);
    for bi in 0..b_len {
        for &j_e in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = 1.0;
        }
    }
    factor.solve_in_place(&mut x_bdry);

    let compute_rel_res_f64 = |x: &Mat<f64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![0.0f64; m_half];
                for i_e in 0..m_half {
                    let mut acc = -E0_SHIFT * x[(i_e, bi)];
                    for &j_e in &h_ee_rows[i_e] {
                        acc += x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &j_e in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= 1.0;
                }
                ax_col.iter().map(|&v| v * v).sum::<f64>()
            })
            .collect();
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / (cut_edge_count as f64)).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res_f64(&x_bdry);
    for _step in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<f64>::zeros(m_half, b_len);
        for bi in 0..b_len {
            for i_e in 0..m_half {
                let mut acc = -E0_SHIFT * x_bdry[(i_e, bi)];
                for &j_e in &h_ee_rows[i_e] {
                    acc += x_bdry[(j_e, bi)];
                }
                r_bdry[(i_e, bi)] = -acc;
            }
            for &j_e in &h_re_bdry_rows[bi] {
                r_bdry[(j_e, bi)] += 1.0;
            }
        }
        factor.solve_in_place(&mut r_bdry);
        for bi in 0..b_len {
            for i_e in 0..m_half {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_f64(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Composite-ring real solver residual {} >= {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    let mut sigma_dr = Mat::<f64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = 0.0f64;
            for &j_e in &h_re_bdry_rows[bi] {
                acc += x_bdry[(j_e, bj)];
            }
            sigma_dr[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);

    let sigma_pre_sym_max_asym = symmetrize_real_f64(&mut sigma_dr);

    let mut h_eff = Mat::<f64>::zeros(m_half, m_half);
    for i_r in 0..m_half {
        for &j_r in &h_rr_rows[i_r] {
            h_eff[(i_r, j_r)] = 1.0;
        }
    }
    for bj in 0..b_len {
        let j_r = dr_local_indices[bj];
        for bi in 0..b_len {
            let i_r = dr_local_indices[bi];
            h_eff[(i_r, j_r)] -= sigma_dr[(bi, bj)];
        }
    }
    let heff_pre_sym_max_asym = symmetrize_real_f64(&mut h_eff);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    let t_sig = Instant::now();
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Symmetric EVD failed for composite-ring Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);
    let sigma_dr_evd_seconds = t_sig.elapsed().as_secs_f64();
    drop(sigma_dr);

    let t_heff = Instant::now();
    let mut h_eff_eigenvalues = h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Symmetric EVD failed for composite-ring H_eff");
    h_eff_eigenvalues.sort_by(f64::total_cmp);
    let h_eff_evd_seconds = t_heff.elapsed().as_secs_f64();
    drop(h_eff);

    SchurFoldResult {
        m: m_half,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        h_eff_eigenvalues,
        sigma_dr_eigenvalues,
        factor_solve_seconds,
        h_eff_evd_seconds,
        sigma_dr_evd_seconds,
    }
}

fn symmetrize_hermitian_c64(a: &mut Mat<c64>) -> f64 {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        let diag = a[(i, i)];
        max_asym = max_asym.max((2.0 * diag.im).abs());
        a[(i, i)] = c64::new(diag.re, 0.0);
        for j in (i + 1)..n {
            let aij = a[(i, j)];
            let aji_conj = a[(j, i)].conj();
            let diff = aij - aji_conj;
            let mag = (diff.re * diff.re + diff.im * diff.im).sqrt();
            if mag > max_asym {
                max_asym = mag;
            }
            let avg = c64::new(0.5 * (aij.re + aji_conj.re), 0.5 * (aij.im + aji_conj.im));
            a[(i, j)] = avg;
            a[(j, i)] = avg.conj();
        }
    }
    max_asym
}

fn symmetrize_real_f64(a: &mut Mat<f64>) -> f64 {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        for j in (i + 1)..n {
            let aij = a[(i, j)];
            let aji = a[(j, i)];
            let diff = (aij - aji).abs();
            if diff > max_asym {
                max_asym = diff;
            }
            let avg = 0.5 * (aij + aji);
            a[(i, j)] = avg;
            a[(j, i)] = avg;
        }
    }
    max_asym
}
