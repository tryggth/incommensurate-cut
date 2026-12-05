use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, MatRef, Side};
use incommensurate_cut_experiment::group::{CutPartition, GenId, WeightScheme};
use incommensurate_cut_experiment::schur::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use incommensurate_cut_experiment::stats::{
    bulk_slice_indices, compute_gap_ratio_stats, GapRatioStats,
};
use rayon::prelude::*;
use serde::Serialize;

use crate::round2::long_range::{compute_long_range_stats, LongRangeStats, RkBenchmarkPoint};
use crate::round3::eigen_stats::{
    compute_eigenvector_stats_c64, compute_eigenvector_stats_f64, EigenVectorStats,
};
use crate::round3::fold_evd::{verify_evd_c64, verify_evd_f64};

/// Strict tolerances for Cut-Gram EVD and PSD verification.
pub const MAX_GRAM_EVD_RESIDUAL: f64 = 1e-12;
pub const MIN_GRAM_EIG_TOL: f64 = -1e-12;
pub const GRAM_RANK_THRESHOLD: f64 = 1e-10;

/// Summary of the kinematic 1-step Cut-Gram matrix G_cut = H_{dR, E} * H_{E, dR}.
#[derive(Clone, Debug, Serialize)]
pub struct CutGramSummary {
    pub dim_b: usize,
    pub cut_edges: usize,
    pub d_cut_counts: [usize; 6],
    pub rank_g_cut: usize,
    pub gamma_min_pos: f64,
    pub gamma_max: f64,
    pub gamma_max_zero: f64,
    pub gram_evd_recon_res: f64,
    pub gram_evd_ortho_err: f64,
    pub gram_evd_seconds: f64,
}

/// Energy-decile x cut-degree LDOS stratification diagnostics (G_deg).
#[derive(Clone, Debug, Serialize)]
pub struct DegreeStratificationStats {
    pub g_deg: f64,
    pub p1_by_deg: [f64; 6],
    pub p2_by_deg: [f64; 6],
    pub deg_vertex_counts: [usize; 6],
    pub x_bar_decile_deg: Vec<[f64; 6]>,
}

/// Complete joint spectral + eigenvector result for one boundary operator (Sigma_raw, Sigma_diag, or Sigma_gram).
#[derive(Clone, Debug, Serialize)]
pub struct BoundaryOperatorReport {
    pub operator_name: String,
    pub d_act_equals_rank_g_cut: bool,
    pub pre_sym_max_asym: f64,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub gap_stats: GapRatioStats,
    pub unfiltered_gap_stats: GapRatioStats,
    pub long_range: Option<LongRangeStats>,
    pub eigen_stats: EigenVectorStats,
    pub deg_strat: DegreeStratificationStats,
    pub evd_and_analysis_seconds: f64,
}

/// Full output of one Round 4 fold across all three boundary operators.
#[derive(Clone, Debug, Serialize)]
pub struct Round4FoldReport {
    pub track: String,
    pub group_label: String,
    pub modulus: u32,
    pub condition: String,
    pub n: usize,
    pub m: usize,
    pub boundary_dr: usize,
    pub cut_edges: usize,
    pub solver_rel_residual: f64,
    pub cut_gram: CutGramSummary,
    pub sigma_raw: BoundaryOperatorReport,
    pub sigma_diag: BoundaryOperatorReport,
    pub sigma_gram: BoundaryOperatorReport,
    pub factor_solve_seconds: f64,
    pub total_fold_seconds: f64,
}

/// Compute the unbiased energy-decile x cut-degree LDOS modulation factor G_deg
/// on complex eigenvectors U (B x B) and cut degrees `d_cut` in 1..=6.
pub fn compute_g_deg_c64(
    evals: &[f64],
    u_mat: MatRef<'_, c64>,
    d_cut: &[usize],
    filter_null_kernel: bool,
) -> DegreeStratificationStats {
    let dim_b = evals.len();
    assert_eq!(d_cut.len(), dim_b);

    let mut order: Vec<usize> = (0..dim_b).collect();
    order.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]).then_with(|| a.cmp(&b)));

    let active_cols: Vec<usize> = if filter_null_kernel {
        order
            .into_iter()
            .filter(|&c| evals[c].abs() >= 1e-10)
            .collect()
    } else {
        order
    };
    let d_active = active_cols.len();
    let da_f = d_active as f64;

    let mut p_u = vec![0.0f64; dim_b];
    for &col in &active_cols {
        for u in 0..dim_b {
            let z = u_mat[(u, col)];
            p_u[u] += z.re * z.re + z.im * z.im;
        }
    }

    let mut p1_by_deg = [0.0f64; 6];
    let mut p2_by_deg = [0.0f64; 6];
    let mut deg_vertex_counts = [0usize; 6];
    let mut active_verts_by_deg: [Vec<usize>; 6] = std::array::from_fn(|_| Vec::new());

    for u in 0..dim_b {
        let d = d_cut[u];
        assert!((1..=6).contains(&d), "Cut degree {d} out of 1..=6");
        if p_u[u] > 1e-8 {
            let di = d - 1;
            p1_by_deg[di] += p_u[u];
            p2_by_deg[di] += p_u[u] * p_u[u];
            deg_vertex_counts[di] += 1;
            active_verts_by_deg[di].push(u);
        }
    }
    let p2_tot: f64 = p2_by_deg.iter().sum();
    assert!(p2_tot > 0.0);

    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];
    let k_ev = bulk_cols.len();

    let mut x_bar_decile_deg = Vec::with_capacity(10);
    let mut g_deg_acc = 0.0f64;

    for b in 0..10 {
        let start_b = (b * k_ev) / 10;
        let end_b = ((b + 1) * k_ev) / 10;
        let len_b = (end_b - start_b) as f64;
        assert!(len_b > 0.0);

        let mut row_xbar = [0.0f64; 6];
        let mut decile_val = 0.0f64;
        for di in 0..6 {
            if p1_by_deg[di] > 0.0 {
                let mut sum_w = 0.0f64;
                for &col in &bulk_cols[start_b..end_b] {
                    for &u in &active_verts_by_deg[di] {
                        let z = u_mat[(u, col)];
                        sum_w += z.re * z.re + z.im * z.im;
                    }
                }
                let xbar = (da_f / (len_b * p1_by_deg[di])) * sum_w;
                row_xbar[di] = xbar;
                decile_val += (p2_by_deg[di] / p2_tot) * xbar * xbar;
            }
        }
        x_bar_decile_deg.push(row_xbar);
        g_deg_acc += decile_val;
    }

    DegreeStratificationStats {
        g_deg: g_deg_acc / 10.0,
        p1_by_deg,
        p2_by_deg,
        deg_vertex_counts,
        x_bar_decile_deg,
    }
}

/// Compute G_deg on real eigenvectors U (B x B) and cut degrees `d_cut` in 1..=6.
pub fn compute_g_deg_f64(
    evals: &[f64],
    u_mat: MatRef<'_, f64>,
    d_cut: &[usize],
    filter_null_kernel: bool,
) -> DegreeStratificationStats {
    let dim_b = evals.len();
    assert_eq!(d_cut.len(), dim_b);

    let mut order: Vec<usize> = (0..dim_b).collect();
    order.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]).then_with(|| a.cmp(&b)));

    let active_cols: Vec<usize> = if filter_null_kernel {
        order
            .into_iter()
            .filter(|&c| evals[c].abs() >= 1e-10)
            .collect()
    } else {
        order
    };
    let d_active = active_cols.len();
    let da_f = d_active as f64;

    let mut p_u = vec![0.0f64; dim_b];
    for &col in &active_cols {
        for u in 0..dim_b {
            let v = u_mat[(u, col)];
            p_u[u] += v * v;
        }
    }

    let mut p1_by_deg = [0.0f64; 6];
    let mut p2_by_deg = [0.0f64; 6];
    let mut deg_vertex_counts = [0usize; 6];
    let mut active_verts_by_deg: [Vec<usize>; 6] = std::array::from_fn(|_| Vec::new());

    for u in 0..dim_b {
        let d = d_cut[u];
        assert!((1..=6).contains(&d));
        if p_u[u] > 1e-8 {
            let di = d - 1;
            p1_by_deg[di] += p_u[u];
            p2_by_deg[di] += p_u[u] * p_u[u];
            deg_vertex_counts[di] += 1;
            active_verts_by_deg[di].push(u);
        }
    }
    let p2_tot: f64 = p2_by_deg.iter().sum();
    assert!(p2_tot > 0.0);

    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];
    let k_ev = bulk_cols.len();

    let mut x_bar_decile_deg = Vec::with_capacity(10);
    let mut g_deg_acc = 0.0f64;

    for b in 0..10 {
        let start_b = (b * k_ev) / 10;
        let end_b = ((b + 1) * k_ev) / 10;
        let len_b = (end_b - start_b) as f64;
        assert!(len_b > 0.0);

        let mut row_xbar = [0.0f64; 6];
        let mut decile_val = 0.0f64;
        for di in 0..6 {
            if p1_by_deg[di] > 0.0 {
                let mut sum_w = 0.0f64;
                for &col in &bulk_cols[start_b..end_b] {
                    for &u in &active_verts_by_deg[di] {
                        let v = u_mat[(u, col)];
                        sum_w += v * v;
                    }
                }
                let xbar = (da_f / (len_b * p1_by_deg[di])) * sum_w;
                row_xbar[di] = xbar;
                decile_val += (p2_by_deg[di] / p2_tot) * xbar * xbar;
            }
        }
        x_bar_decile_deg.push(row_xbar);
        g_deg_acc += decile_val;
    }

    DegreeStratificationStats {
        g_deg: g_deg_acc / 10.0,
        p1_by_deg,
        p2_by_deg,
        deg_vertex_counts,
        x_bar_decile_deg,
    }
}

/// Evaluate full EVD + Rounds 1–3 spectral/eigenvector suites + G_deg on one complex Hermitian boundary operator.
fn analyze_boundary_op_c64(
    operator_name: &str,
    mat: Mat<c64>,
    pre_sym_max_asym: f64,
    d_cut: &[usize],
    rank_g_cut: usize,
    compute_long_range: bool,
    export_histogram: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> BoundaryOperatorReport {
    let t0 = Instant::now();
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Full Hermitian EVD failed for boundary operator");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
    let (evd_recon_res, evd_ortho_err) = verify_evd_c64(mat.as_ref(), evd.U(), &evals_raw);
    drop(mat);

    let mut evals_sorted = evals_raw.clone();
    evals_sorted.sort_by(f64::total_cmp);

    let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, true);
    let (unfiltered_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, false);
    let long_range = if compute_long_range {
        Some(compute_long_range_stats(&evals_sorted, true, rk_bench))
    } else {
        None
    };

    let eigen_stats =
        compute_eigenvector_stats_c64(&evals_raw, evd.U(), true, false, export_histogram);
    let deg_strat = compute_g_deg_c64(&evals_raw, evd.U(), d_cut, true);
    drop(evd);

    let d_act_equals_rank_g_cut = eigen_stats.d_active == rank_g_cut;
    let evd_and_analysis_seconds = t0.elapsed().as_secs_f64();

    BoundaryOperatorReport {
        operator_name: operator_name.to_string(),
        d_act_equals_rank_g_cut,
        pre_sym_max_asym,
        evd_recon_res,
        evd_ortho_err,
        gap_stats,
        unfiltered_gap_stats,
        long_range,
        eigen_stats,
        deg_strat,
        evd_and_analysis_seconds,
    }
}

/// Evaluate full EVD + Rounds 1–3 spectral/eigenvector suites + G_deg on one real symmetric boundary operator.
fn analyze_boundary_op_f64(
    operator_name: &str,
    mat: Mat<f64>,
    pre_sym_max_asym: f64,
    d_cut: &[usize],
    rank_g_cut: usize,
    compute_long_range: bool,
    export_histogram: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> BoundaryOperatorReport {
    let t0 = Instant::now();
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Full symmetric EVD failed for boundary operator");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
    let (evd_recon_res, evd_ortho_err) = verify_evd_f64(mat.as_ref(), evd.U(), &evals_raw);
    drop(mat);

    let mut evals_sorted = evals_raw.clone();
    evals_sorted.sort_by(f64::total_cmp);

    let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, true);
    let (unfiltered_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, false);
    let long_range = if compute_long_range {
        Some(compute_long_range_stats(&evals_sorted, true, rk_bench))
    } else {
        None
    };

    let eigen_stats =
        compute_eigenvector_stats_f64(&evals_raw, evd.U(), true, false, export_histogram);
    let deg_strat = compute_g_deg_f64(&evals_raw, evd.U(), d_cut, true);
    drop(evd);

    let d_act_equals_rank_g_cut = eigen_stats.d_active == rank_g_cut;
    let evd_and_analysis_seconds = t0.elapsed().as_secs_f64();

    BoundaryOperatorReport {
        operator_name: operator_name.to_string(),
        d_act_equals_rank_g_cut,
        pre_sym_max_asym,
        evd_recon_res,
        evd_ortho_err,
        gap_stats,
        unfiltered_gap_stats,
        long_range,
        eigen_stats,
        deg_strat,
        evd_and_analysis_seconds,
    }
}

/// Verify ||G * U - U * diag(gamma)||_F / ||G||_F and ||U^H * U - I_k||_F for rectangular thin SVD left factor U (B x k).
fn verify_gram_svd_c64(g: MatRef<'_, c64>, u: MatRef<'_, c64>, gammas: &[f64]) -> (f64, f64) {
    let n = g.nrows();
    let k = u.ncols();
    assert_eq!(n, g.ncols());
    assert_eq!(n, u.nrows());
    assert_eq!(k, gammas.len());

    let mut g_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = g[(i, j)];
            g_frob_sq += z.re * z.re + z.im * z.im;
        }
    }
    let g_frob = g_frob_sq.sqrt();
    assert!(g_frob > 0.0);

    let gu = g * u;
    let mut recon_sq = 0.0f64;
    for j in 0..k {
        let lam = gammas[j];
        for i in 0..n {
            let z = gu[(i, j)];
            let uj = u[(i, j)];
            let dr = z.re - uj.re * lam;
            let di = z.im - uj.im * lam;
            recon_sq += dr * dr + di * di;
        }
    }
    let recon_res = recon_sq.sqrt() / g_frob;

    let uhu = u.adjoint() * u;
    let mut ortho_sq = 0.0f64;
    for j in 0..k {
        for i in 0..k {
            let z = uhu[(i, j)];
            let dr = if i == j { z.re - 1.0 } else { z.re };
            let di = z.im;
            ortho_sq += dr * dr + di * di;
        }
    }
    (recon_res, ortho_sq.sqrt())
}

/// Verify ||G * U - U * diag(gamma)||_F / ||G||_F and ||U^T * U - I_k||_F for real thin SVD left factor U (B x k).
fn verify_gram_svd_f64(g: MatRef<'_, f64>, u: MatRef<'_, f64>, gammas: &[f64]) -> (f64, f64) {
    let n = g.nrows();
    let k = u.ncols();
    assert_eq!(n, g.ncols());
    assert_eq!(n, u.nrows());
    assert_eq!(k, gammas.len());

    let mut g_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let v = g[(i, j)];
            g_frob_sq += v * v;
        }
    }
    let g_frob = g_frob_sq.sqrt();
    assert!(g_frob > 0.0);

    let gu = g * u;
    let mut recon_sq = 0.0f64;
    for j in 0..k {
        let lam = gammas[j];
        for i in 0..n {
            let d = gu[(i, j)] - u[(i, j)] * lam;
            recon_sq += d * d;
        }
    }
    let recon_res = recon_sq.sqrt() / g_frob;

    let utu = u.transpose() * u;
    let mut ortho_sq = 0.0f64;
    for j in 0..k {
        for i in 0..k {
            let v = utu[(i, j)];
            let d = if i == j { v - 1.0 } else { v };
            ortho_sq += d * d;
        }
    }
    (recon_res, ortho_sq.sqrt())
}

/// Build sparse Cut-Gram G_cut = H_{dR, E} * H_{E, dR} (complex) and its Moore-Penrose inverse square root M_gram = G_cut^{+/2}
/// via exact thin SVD of the compact cut-incidence matrix H_{dR, dE} (avoiding condition-number squaring in G_cut).
pub fn build_cut_gram_and_mgram_c64(
    m_ext: usize,
    h_re_bdry_rows: &[Vec<(usize, c64)>],
    d_cut: &[usize],
) -> (Mat<c64>, Mat<c64>, Mat<c64>, CutGramSummary) {
    let t0 = Instant::now();
    let b_len = h_re_bdry_rows.len();
    let mut e_to_dr: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m_ext];
    let mut d_cut_counts = [0usize; 6];
    let mut cut_edges = 0usize;

    for bi in 0..b_len {
        let deg = d_cut[bi];
        assert!((1..=6).contains(&deg));
        d_cut_counts[deg - 1] += 1;
        cut_edges += deg;
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            e_to_dr[j_e].push((bi, w));
        }
    }

    let mut g_cut = Mat::<c64>::zeros(b_len, b_len);
    let mut active_e_cols: Vec<usize> = Vec::new();
    for (j_e, adj) in e_to_dr.iter().enumerate() {
        if !adj.is_empty() {
            active_e_cols.push(j_e);
            for &(bi, wi) in adj {
                for &(bj, wj) in adj {
                    g_cut[(bi, bj)] += wi * wj.conj();
                }
            }
        }
    }
    for bi in 0..b_len {
        let diag = g_cut[(bi, bi)];
        assert!(
            (diag.re - (d_cut[bi] as f64)).abs() < 1e-13 && diag.im.abs() < 1e-13,
            "G_cut diagonal mismatch at bi={bi}: got {:?}, expected {}",
            diag,
            d_cut[bi]
        );
    }

    // Build compact B x B_E cut-incidence matrix H_bdry (exact non-zero columns of H_{dR, E}) and take thin SVD.
    let b_e = active_e_cols.len();
    let mut h_bdry = Mat::<c64>::zeros(b_len, b_e);
    for (col_e, &j_e) in active_e_cols.iter().enumerate() {
        for &(bi, wi) in &e_to_dr[j_e] {
            h_bdry[(bi, col_e)] = wi;
        }
    }
    let svd = h_bdry
        .thin_svd()
        .expect("Thin SVD failed for complex cut incidence matrix H_{dR, dE}");
    drop(h_bdry);

    let s_vals: Vec<f64> = svd.S().column_vector().iter().map(|z| z.re).collect();
    let gammas: Vec<f64> = s_vals.iter().map(|&s| s * s).collect();
    let (gram_evd_recon_res, gram_evd_ortho_err) =
        verify_gram_svd_c64(g_cut.as_ref(), svd.U(), &gammas);
    assert!(
        gram_evd_recon_res < MAX_GRAM_EVD_RESIDUAL,
        "G_cut SVD/EVD recon residual {gram_evd_recon_res:e} >= {MAX_GRAM_EVD_RESIDUAL:e}"
    );
    let trace_sum: f64 = gammas.iter().sum();
    assert!(
        (trace_sum - (cut_edges as f64)).abs() / (cut_edges as f64) < 1e-12,
        "G_cut trace mismatch: sum(gamma)={trace_sum}, cut_edges={cut_edges}"
    );

    let mut active_idx = Vec::with_capacity(gammas.len());
    let mut gamma_min_pos = f64::INFINITY;
    let mut gamma_max = f64::NEG_INFINITY;
    let mut gamma_max_zero = 0.0f64;

    for (a, &gam) in gammas.iter().enumerate() {
        if gam > gamma_max {
            gamma_max = gam;
        }
        if gam > GRAM_RANK_THRESHOLD {
            active_idx.push(a);
            if gam < gamma_min_pos {
                gamma_min_pos = gam;
            }
        } else if gam.abs() > gamma_max_zero {
            gamma_max_zero = gam.abs();
        }
    }
    let rank_g_cut = active_idx.len();

    // Construct U_act and M_gram = G_cut^{+/2} = U_act * diag(s_act^{-1}) * U_act^H = V_scaled * V_scaled^H.
    let u_g = svd.U();
    let mut u_act = Mat::<c64>::zeros(b_len, rank_g_cut);
    let mut v_scaled = Mat::<c64>::zeros(b_len, rank_g_cut);
    for (col_out, &a) in active_idx.iter().enumerate() {
        let scale = 1.0 / s_vals[a].sqrt();
        for bi in 0..b_len {
            let z = u_g[(bi, a)];
            u_act[(bi, col_out)] = z;
            v_scaled[(bi, col_out)] = c64::new(z.re * scale, z.im * scale);
        }
    }
    drop(svd);

    let mut m_gram = &v_scaled * v_scaled.adjoint();
    drop(v_scaled);
    symmetrize_hermitian_c64(&mut m_gram);

    let summary = CutGramSummary {
        dim_b: b_len,
        cut_edges,
        d_cut_counts,
        rank_g_cut,
        gamma_min_pos,
        gamma_max,
        gamma_max_zero,
        gram_evd_recon_res,
        gram_evd_ortho_err,
        gram_evd_seconds: t0.elapsed().as_secs_f64(),
    };

    (g_cut, m_gram, u_act, summary)
}

/// Build sparse Cut-Gram G_cut (real) and its Moore-Penrose inverse square root M_gram = G_cut^{+/2}
/// via exact thin SVD of the compact cut-incidence matrix H_{dR, dE}.
pub fn build_cut_gram_and_mgram_f64(
    m_ext: usize,
    h_re_bdry_rows: &[Vec<usize>],
    d_cut: &[usize],
) -> (Mat<f64>, Mat<f64>, Mat<f64>, CutGramSummary) {
    let t0 = Instant::now();
    let b_len = h_re_bdry_rows.len();
    let mut e_to_dr: Vec<Vec<usize>> = vec![Vec::new(); m_ext];
    let mut d_cut_counts = [0usize; 6];
    let mut cut_edges = 0usize;

    for bi in 0..b_len {
        let deg = d_cut[bi];
        assert!((1..=6).contains(&deg));
        d_cut_counts[deg - 1] += 1;
        cut_edges += deg;
        for &j_e in &h_re_bdry_rows[bi] {
            e_to_dr[j_e].push(bi);
        }
    }

    let mut g_cut = Mat::<f64>::zeros(b_len, b_len);
    let mut active_e_cols: Vec<usize> = Vec::new();
    for (j_e, adj) in e_to_dr.iter().enumerate() {
        if !adj.is_empty() {
            active_e_cols.push(j_e);
            for &bi in adj {
                for &bj in adj {
                    g_cut[(bi, bj)] += 1.0;
                }
            }
        }
    }
    for bi in 0..b_len {
        assert!(
            (g_cut[(bi, bi)] - (d_cut[bi] as f64)).abs() < 1e-13,
            "Real G_cut diagonal mismatch at bi={bi}"
        );
    }

    let b_e = active_e_cols.len();
    let mut h_bdry = Mat::<f64>::zeros(b_len, b_e);
    for (col_e, &j_e) in active_e_cols.iter().enumerate() {
        for &bi in &e_to_dr[j_e] {
            h_bdry[(bi, col_e)] = 1.0;
        }
    }
    let svd = h_bdry
        .thin_svd()
        .expect("Thin SVD failed for real cut incidence matrix H_{dR, dE}");
    drop(h_bdry);

    let s_vals: Vec<f64> = svd.S().column_vector().iter().copied().collect();
    let gammas: Vec<f64> = s_vals.iter().map(|&s| s * s).collect();
    let (gram_evd_recon_res, gram_evd_ortho_err) =
        verify_gram_svd_f64(g_cut.as_ref(), svd.U(), &gammas);
    assert!(
        gram_evd_recon_res < MAX_GRAM_EVD_RESIDUAL,
        "Real G_cut SVD/EVD recon residual {gram_evd_recon_res:e} >= {MAX_GRAM_EVD_RESIDUAL:e}"
    );
    let trace_sum: f64 = gammas.iter().sum();
    assert!(
        (trace_sum - (cut_edges as f64)).abs() / (cut_edges as f64) < 1e-12,
        "Real G_cut trace mismatch: sum(gamma)={trace_sum}, cut_edges={cut_edges}"
    );

    let mut active_idx = Vec::with_capacity(gammas.len());
    let mut gamma_min_pos = f64::INFINITY;
    let mut gamma_max = f64::NEG_INFINITY;
    let mut gamma_max_zero = 0.0f64;

    for (a, &gam) in gammas.iter().enumerate() {
        if gam > gamma_max {
            gamma_max = gam;
        }
        if gam > GRAM_RANK_THRESHOLD {
            active_idx.push(a);
            if gam < gamma_min_pos {
                gamma_min_pos = gam;
            }
        } else if gam.abs() > gamma_max_zero {
            gamma_max_zero = gam.abs();
        }
    }
    let rank_g_cut = active_idx.len();

    let u_g = svd.U();
    let mut u_act = Mat::<f64>::zeros(b_len, rank_g_cut);
    let mut v_scaled = Mat::<f64>::zeros(b_len, rank_g_cut);
    for (col_out, &a) in active_idx.iter().enumerate() {
        let scale = 1.0 / s_vals[a].sqrt();
        for bi in 0..b_len {
            let v = u_g[(bi, a)];
            u_act[(bi, col_out)] = v;
            v_scaled[(bi, col_out)] = v * scale;
        }
    }
    drop(svd);

    let mut m_gram = &v_scaled * v_scaled.transpose();
    drop(v_scaled);
    symmetrize_real_f64(&mut m_gram);

    let summary = CutGramSummary {
        dim_b: b_len,
        cut_edges,
        d_cut_counts,
        rank_g_cut,
        gamma_min_pos,
        gamma_max,
        gamma_max_zero,
        gram_evd_recon_res,
        gram_evd_ortho_err,
        gram_evd_seconds: t0.elapsed().as_secs_f64(),
    };

    (g_cut, m_gram, u_act, summary)
}

/// Run one full Round 4 boundary-impedance fold comparing {Sigma_raw, Sigma_diag, Sigma_gram}.
pub fn run_round4_boundary_fold(
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    export_histograms: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round4FoldReport {
    match scheme {
        WeightScheme::Chiral => run_round4_fold_c64(
            track,
            group_label,
            modulus,
            condition,
            n,
            neighbors,
            cut,
            scheme,
            compute_long_range,
            export_histograms,
            rk_bench,
        ),
        WeightScheme::Real => run_round4_fold_f64(
            track,
            group_label,
            modulus,
            condition,
            n,
            neighbors,
            cut,
            compute_long_range,
            export_histograms,
            rk_bench,
        ),
    }
}

fn run_round4_fold_c64(
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    export_histograms: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round4FoldReport {
    let t_total = Instant::now();
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut d_cut: Vec<usize> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                to_e.push((cut.pos_in_side[v], scheme.weight_c64(gen)));
            }
        }
        if !to_e.is_empty() {
            d_cut.push(to_e.len());
            cut_edge_count += to_e.len();
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push((cut.pos_in_side[v], scheme.weight_c64(gen)));
            }
        }
    }
    let b_len = d_cut.len();

    // 1. Solve (H_EE - 0.5 I) * X_bdry = H_ER_bdry via LBLT + conditional iterative refinement.
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<c64>::zeros(m, b_len);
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
                let mut ax_col = vec![c64::new(0.0, 0.0); m];
                for i_e in 0..m {
                    let mut acc = x[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                    for &(j_e, w) in &h_ee_rows[i_e] {
                        acc += w * x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &(j_e, w) in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= w.conj();
                }
                ax_col
                    .iter()
                    .map(|val| val.re * val.re + val.im * val.im)
                    .sum::<f64>()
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
        let mut r_bdry = Mat::<c64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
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
            for i_e in 0..m {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_c64(&x_bdry);
    }
    drop(factor);
    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Chiral solver residual {solver_rel_residual:e} >= {MAX_SOLVER_RESIDUAL:e}"
    );

    // 2. Assemble Sigma_raw = H_RE_bdry * X_bdry, drop X_bdry immediately.
    let mut sigma_raw_mat = Mat::<c64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = c64::new(0.0, 0.0);
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                acc += w * x_bdry[(j_e, bj)];
            }
            sigma_raw_mat[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);
    let raw_asym = symmetrize_hermitian_c64(&mut sigma_raw_mat);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    // 3. Kinematic Cut-Gram G_cut and M_gram = G_cut^{+/2}, then form Sigma_gram and drop G_cut & M_gram.
    let (g_cut, m_gram, u_act, cut_gram) = build_cut_gram_and_mgram_c64(m, &h_re_bdry_rows, &d_cut);
    drop(g_cut);
    drop(u_act);
    let rank_g_cut = cut_gram.rank_g_cut;

    let tmp = &m_gram * &sigma_raw_mat;
    let mut sigma_gram_mat = &tmp * &m_gram;
    drop(tmp);
    drop(m_gram);
    let gram_asym = symmetrize_hermitian_c64(&mut sigma_gram_mat);

    // 4. Form Sigma_diag = D_cut^{-1/2} * Sigma_raw * D_cut^{-1/2}.
    let inv_sqrt_d: Vec<f64> = d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
    let mut sigma_diag_mat = Mat::<c64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        let sj = inv_sqrt_d[bj];
        for bi in 0..b_len {
            let s = inv_sqrt_d[bi] * sj;
            let z = sigma_raw_mat[(bi, bj)];
            sigma_diag_mat[(bi, bj)] = c64::new(z.re * s, z.im * s);
        }
    }
    let diag_asym = symmetrize_hermitian_c64(&mut sigma_diag_mat);

    // 5. Evaluate all three boundary operators sequentially, dropping each EVD immediately.
    let sigma_raw = analyze_boundary_op_c64(
        "Sigma_raw",
        sigma_raw_mat,
        raw_asym,
        &d_cut,
        rank_g_cut,
        compute_long_range,
        export_histograms,
        rk_bench,
    );
    let sigma_diag = analyze_boundary_op_c64(
        "Sigma_diag",
        sigma_diag_mat,
        diag_asym,
        &d_cut,
        rank_g_cut,
        compute_long_range,
        export_histograms,
        rk_bench,
    );
    let sigma_gram = analyze_boundary_op_c64(
        "Sigma_gram",
        sigma_gram_mat,
        gram_asym,
        &d_cut,
        rank_g_cut,
        compute_long_range,
        export_histograms,
        rk_bench,
    );

    Round4FoldReport {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n,
        m,
        boundary_dr: b_len,
        cut_edges: cut_edge_count,
        solver_rel_residual,
        cut_gram,
        sigma_raw,
        sigma_diag,
        sigma_gram,
        factor_solve_seconds,
        total_fold_seconds: t_total.elapsed().as_secs_f64(),
    }
}

fn run_round4_fold_f64(
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    compute_long_range: bool,
    export_histograms: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round4FoldReport {
    let t_total = Instant::now();
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut d_cut: Vec<usize> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            d_cut.push(to_e.len());
            cut_edge_count += to_e.len();
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, _gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }
    let b_len = d_cut.len();

    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -E0_SHIFT;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<f64>::zeros(m, b_len);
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
                let mut ax_col = vec![0.0f64; m];
                for i_e in 0..m {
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
        let mut r_bdry = Mat::<f64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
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
            for i_e in 0..m {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_f64(&x_bdry);
    }
    drop(factor);
    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Real solver residual {solver_rel_residual:e} >= {MAX_SOLVER_RESIDUAL:e}"
    );

    let mut sigma_raw_mat = Mat::<f64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = 0.0f64;
            for &j_e in &h_re_bdry_rows[bi] {
                acc += x_bdry[(j_e, bj)];
            }
            sigma_raw_mat[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);
    let raw_asym = symmetrize_real_f64(&mut sigma_raw_mat);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    let (g_cut, m_gram, u_act, cut_gram) = build_cut_gram_and_mgram_f64(m, &h_re_bdry_rows, &d_cut);
    drop(g_cut);
    drop(u_act);
    let rank_g_cut = cut_gram.rank_g_cut;

    let tmp = &m_gram * &sigma_raw_mat;
    let mut sigma_gram_mat = &tmp * &m_gram;
    drop(tmp);
    drop(m_gram);
    let gram_asym = symmetrize_real_f64(&mut sigma_gram_mat);

    let inv_sqrt_d: Vec<f64> = d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
    let mut sigma_diag_mat = Mat::<f64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        let sj = inv_sqrt_d[bj];
        for bi in 0..b_len {
            sigma_diag_mat[(bi, bj)] = sigma_raw_mat[(bi, bj)] * inv_sqrt_d[bi] * sj;
        }
    }
    let diag_asym = symmetrize_real_f64(&mut sigma_diag_mat);

    let sigma_raw = analyze_boundary_op_f64(
        "Sigma_raw",
        sigma_raw_mat,
        raw_asym,
        &d_cut,
        rank_g_cut,
        compute_long_range,
        export_histograms,
        rk_bench,
    );
    let sigma_diag = analyze_boundary_op_f64(
        "Sigma_diag",
        sigma_diag_mat,
        diag_asym,
        &d_cut,
        rank_g_cut,
        compute_long_range,
        export_histograms,
        rk_bench,
    );
    let sigma_gram = analyze_boundary_op_f64(
        "Sigma_gram",
        sigma_gram_mat,
        gram_asym,
        &d_cut,
        rank_g_cut,
        compute_long_range,
        export_histograms,
        rk_bench,
    );

    Round4FoldReport {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n,
        m,
        boundary_dr: b_len,
        cut_edges: cut_edge_count,
        solver_rel_residual,
        cut_gram,
        sigma_raw,
        sigma_diag,
        sigma_gram,
        factor_solve_seconds,
        total_fold_seconds: t_total.elapsed().as_secs_f64(),
    }
}

pub fn symmetrize_hermitian_c64(a: &mut Mat<c64>) -> f64 {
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

pub fn symmetrize_real_f64(a: &mut Mat<f64>) -> f64 {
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
