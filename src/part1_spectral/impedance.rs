use std::time::Instant;

use faer::{c64, Mat, MatRef, Side};
use serde::Serialize;

use crate::core::group::{GenId, WeightScheme};
use crate::core::linalg::{
    schur_fold_matrices_c64, schur_fold_matrices_f64, symmetrize_hermitian_c64,
    symmetrize_real_f64, verify_evd_c64, verify_evd_f64, E0_SHIFT,
};
use crate::core::partition::CutPartition;
use crate::core::stats::{bulk_slice_indices, compute_gap_ratio_stats, GapRatioStats};
use crate::part1_spectral::eigen_stats::{
    compute_eigenvector_stats_c64, compute_eigenvector_stats_f64, EigenVectorStats,
};
use crate::part1_spectral::long_range::{
    compute_long_range_stats, LongRangeStats, RkBenchmarkPoint,
};

/// Strict tolerances for Cut-Gram EVD and PSD verification.
pub const MAX_GRAM_EVD_RESIDUAL: f64 = 1e-12;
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
}

/// Full deterministic scientific output of one Round 4 fold across all three boundary operators.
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
}

/// Wall-clock timings for one Round 4 fold (logged to `logs/timings/round4.json`, never in `results/`).
#[derive(Clone, Debug, Serialize)]
pub struct Round4FoldTimings {
    pub group_label: String,
    pub condition: String,
    pub factor_solve_seconds: f64,
    pub gram_svd_seconds: f64,
    pub sigma_raw_seconds: f64,
    pub sigma_diag_seconds: f64,
    pub sigma_gram_seconds: f64,
    pub total_fold_seconds: f64,
}

/// Compute the energy-decile x cut-degree LDOS modulation factor G_deg on complex eigenvectors.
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

#[allow(clippy::too_many_arguments)]
fn analyze_boundary_op_c64(
    operator_name: &str,
    mat: Mat<c64>,
    pre_sym_max_asym: f64,
    d_cut: &[usize],
    rank_g_cut: usize,
    compute_long_range: bool,
    export_histogram: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (BoundaryOperatorReport, f64) {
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
    let secs = t0.elapsed().as_secs_f64();

    (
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
        },
        secs,
    )
}

#[allow(clippy::too_many_arguments)]
fn analyze_boundary_op_f64(
    operator_name: &str,
    mat: Mat<f64>,
    pre_sym_max_asym: f64,
    d_cut: &[usize],
    rank_g_cut: usize,
    compute_long_range: bool,
    export_histogram: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (BoundaryOperatorReport, f64) {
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
    let secs = t0.elapsed().as_secs_f64();

    (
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
        },
        secs,
    )
}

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

    let recon_res = {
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
        recon_sq.sqrt() / g_frob
    };

    let ortho_err = {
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
        ortho_sq.sqrt()
    };
    (recon_res, ortho_err)
}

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

    let recon_res = {
        let gu = g * u;
        let mut recon_sq = 0.0f64;
        for j in 0..k {
            let lam = gammas[j];
            for i in 0..n {
                let d = gu[(i, j)] - u[(i, j)] * lam;
                recon_sq += d * d;
            }
        }
        recon_sq.sqrt() / g_frob
    };

    let ortho_err = {
        let utu = u.transpose() * u;
        let mut ortho_sq = 0.0f64;
        for j in 0..k {
            for i in 0..k {
                let v = utu[(i, j)];
                let d = if i == j { v - 1.0 } else { v };
                ortho_sq += d * d;
            }
        }
        ortho_sq.sqrt()
    };
    (recon_res, ortho_err)
}

/// Build sparse Cut-Gram G_cut = H_{dR, E} * H_{E, dR} (complex) and its Moore-Penrose inverse square root
/// M_gram = G_cut^{+/2} via exact thin SVD of H_{dR, dE}.
pub fn build_cut_gram_and_mgram_c64(
    m_ext: usize,
    h_re_bdry_rows: &[Vec<(usize, c64)>],
    d_cut: &[usize],
) -> (Mat<c64>, Mat<c64>, Mat<c64>, CutGramSummary, f64) {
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
    };

    (g_cut, m_gram, u_act, summary, t0.elapsed().as_secs_f64())
}

/// Build sparse Cut-Gram G_cut (real) and its Moore-Penrose inverse square root M_gram = G_cut^{+/2}.
pub fn build_cut_gram_and_mgram_f64(
    m_ext: usize,
    h_re_bdry_rows: &[Vec<usize>],
    d_cut: &[usize],
) -> (Mat<f64>, Mat<f64>, Mat<f64>, CutGramSummary, f64) {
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
    };

    (g_cut, m_gram, u_act, summary, t0.elapsed().as_secs_f64())
}

/// Run one full Round 4 boundary-impedance fold comparing {Sigma_raw, Sigma_diag, Sigma_gram}.
#[allow(clippy::too_many_arguments)]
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
) -> (Round4FoldReport, Round4FoldTimings) {
    let t_total = Instant::now();
    match scheme {
        WeightScheme::Chiral => {
            let f = schur_fold_matrices_c64(neighbors, cut, scheme, E0_SHIFT, false, None);
            let b_len = f.boundary_size;
            let (g_cut, m_gram, u_act, cut_gram, gram_svd_seconds) =
                build_cut_gram_and_mgram_c64(f.m, &f.h_re_bdry_rows, &f.d_cut);
            drop(g_cut);
            drop(u_act);
            let rank_g_cut = cut_gram.rank_g_cut;

            let tmp = &m_gram * &f.sigma_dr;
            let mut sigma_gram_mat = &tmp * &m_gram;
            drop(tmp);
            drop(m_gram);
            let gram_asym = symmetrize_hermitian_c64(&mut sigma_gram_mat);

            let inv_sqrt_d: Vec<f64> = f.d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
            let mut sigma_diag_mat = Mat::<c64>::zeros(b_len, b_len);
            for bj in 0..b_len {
                let sj = inv_sqrt_d[bj];
                for bi in 0..b_len {
                    let s = inv_sqrt_d[bi] * sj;
                    let z = f.sigma_dr[(bi, bj)];
                    sigma_diag_mat[(bi, bj)] = c64::new(z.re * s, z.im * s);
                }
            }
            let diag_asym = symmetrize_hermitian_c64(&mut sigma_diag_mat);

            let (sigma_raw, sigma_raw_seconds) = analyze_boundary_op_c64(
                "Sigma_raw",
                f.sigma_dr,
                f.sigma_pre_sym_max_asym,
                &f.d_cut,
                rank_g_cut,
                compute_long_range,
                export_histograms,
                rk_bench,
            );
            let (sigma_diag, sigma_diag_seconds) = analyze_boundary_op_c64(
                "Sigma_diag",
                sigma_diag_mat,
                diag_asym,
                &f.d_cut,
                rank_g_cut,
                compute_long_range,
                export_histograms,
                rk_bench,
            );
            let (sigma_gram, sigma_gram_seconds) = analyze_boundary_op_c64(
                "Sigma_gram",
                sigma_gram_mat,
                gram_asym,
                &f.d_cut,
                rank_g_cut,
                compute_long_range,
                export_histograms,
                rk_bench,
            );

            let report = Round4FoldReport {
                track: track.to_string(),
                group_label: group_label.to_string(),
                modulus,
                condition: condition.to_string(),
                n,
                m: f.m,
                boundary_dr: b_len,
                cut_edges: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                cut_gram,
                sigma_raw,
                sigma_diag,
                sigma_gram,
            };
            let timings = Round4FoldTimings {
                group_label: group_label.to_string(),
                condition: condition.to_string(),
                factor_solve_seconds: f.factor_solve_seconds,
                gram_svd_seconds,
                sigma_raw_seconds,
                sigma_diag_seconds,
                sigma_gram_seconds,
                total_fold_seconds: t_total.elapsed().as_secs_f64(),
            };
            (report, timings)
        }
        WeightScheme::Real => {
            let f = schur_fold_matrices_f64(neighbors, cut, E0_SHIFT, false, None);
            let b_len = f.boundary_size;
            let (g_cut, m_gram, u_act, cut_gram, gram_svd_seconds) =
                build_cut_gram_and_mgram_f64(f.m, &f.h_re_bdry_rows, &f.d_cut);
            drop(g_cut);
            drop(u_act);
            let rank_g_cut = cut_gram.rank_g_cut;

            let tmp = &m_gram * &f.sigma_dr;
            let mut sigma_gram_mat = &tmp * &m_gram;
            drop(tmp);
            drop(m_gram);
            let gram_asym = symmetrize_real_f64(&mut sigma_gram_mat);

            let inv_sqrt_d: Vec<f64> = f.d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
            let mut sigma_diag_mat = Mat::<f64>::zeros(b_len, b_len);
            for bj in 0..b_len {
                let sj = inv_sqrt_d[bj];
                for bi in 0..b_len {
                    sigma_diag_mat[(bi, bj)] = f.sigma_dr[(bi, bj)] * inv_sqrt_d[bi] * sj;
                }
            }
            let diag_asym = symmetrize_real_f64(&mut sigma_diag_mat);

            let (sigma_raw, sigma_raw_seconds) = analyze_boundary_op_f64(
                "Sigma_raw",
                f.sigma_dr,
                f.sigma_pre_sym_max_asym,
                &f.d_cut,
                rank_g_cut,
                compute_long_range,
                export_histograms,
                rk_bench,
            );
            let (sigma_diag, sigma_diag_seconds) = analyze_boundary_op_f64(
                "Sigma_diag",
                sigma_diag_mat,
                diag_asym,
                &f.d_cut,
                rank_g_cut,
                compute_long_range,
                export_histograms,
                rk_bench,
            );
            let (sigma_gram, sigma_gram_seconds) = analyze_boundary_op_f64(
                "Sigma_gram",
                sigma_gram_mat,
                gram_asym,
                &f.d_cut,
                rank_g_cut,
                compute_long_range,
                export_histograms,
                rk_bench,
            );

            let report = Round4FoldReport {
                track: track.to_string(),
                group_label: group_label.to_string(),
                modulus,
                condition: condition.to_string(),
                n,
                m: f.m,
                boundary_dr: b_len,
                cut_edges: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                cut_gram,
                sigma_raw,
                sigma_diag,
                sigma_gram,
            };
            let timings = Round4FoldTimings {
                group_label: group_label.to_string(),
                condition: condition.to_string(),
                factor_solve_seconds: f.factor_solve_seconds,
                gram_svd_seconds,
                sigma_raw_seconds,
                sigma_diag_seconds,
                sigma_gram_seconds,
                total_fold_seconds: t_total.elapsed().as_secs_f64(),
            };
            (report, timings)
        }
    }
}
