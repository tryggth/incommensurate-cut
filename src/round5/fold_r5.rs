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
use crate::round4::impedance::{
    compute_g_deg_c64, compute_g_deg_f64, symmetrize_hermitian_c64, symmetrize_real_f64,
    DegreeStratificationStats,
};
use crate::round5::dirichlet::{
    verify_evd_lowmem_c64, verify_evd_lowmem_f64, MIN_K_EV_FOR_LONG_RANGE,
};

/// Joint spectral + eigenvector report for one Schur-folded operator (Sigma_raw, Sigma_diag, or H_eff).
#[derive(Clone, Debug, Serialize)]
pub struct Round5OperatorReport {
    pub operator_name: String,
    pub dim: usize,
    pub pre_sym_max_asym: f64,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub gap_stats: GapRatioStats,
    pub alt_gap_stats: GapRatioStats,
    pub long_range: Option<LongRangeStats>,
    pub eigen_stats: EigenVectorStats,
    pub deg_strat: Option<DegreeStratificationStats>,
    pub evd_and_analysis_seconds: f64,
}

/// Complete low-memory Round 5 Schur fold output covering Sigma_raw, Sigma_diag, and H_eff.
#[derive(Clone, Debug, Serialize)]
pub struct Round5SchurFoldReport {
    pub m: usize,
    pub boundary_dr: usize,
    pub cut_edges: usize,
    pub d_cut_counts: [usize; 6],
    pub solver_rel_residual: f64,
    pub sigma_raw: Round5OperatorReport,
    pub sigma_diag: Round5OperatorReport,
    pub h_eff: Round5OperatorReport,
    pub factor_solve_seconds: f64,
    pub total_seconds: f64,
}

fn analyze_mat_ref_c64(
    operator_name: &str,
    mat: MatRef<'_, c64>,
    pre_sym_max_asym: f64,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    d_cut_opt: Option<&[usize]>,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round5OperatorReport {
    let t0 = Instant::now();
    let dim = mat.nrows();
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Complex Hermitian EVD failed");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
    let (evd_recon_res, evd_ortho_err) = verify_evd_lowmem_c64(mat, evd.U(), &evals_raw);

    let mut evals_sorted = evals_raw.clone();
    evals_sorted.sort_by(f64::total_cmp);

    let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, filter_null_kernel);
    let (alt_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, !filter_null_kernel);

    let active_len = gap_stats.d_active;
    let long_range = if compute_long_range && active_len >= 12 {
        let (i_start, i_end) = bulk_slice_indices(active_len);
        let k_ev = i_end - i_start + 1;
        if k_ev >= MIN_K_EV_FOR_LONG_RANGE {
            Some(compute_long_range_stats(
                &evals_sorted,
                filter_null_kernel,
                rk_bench,
            ))
        } else {
            None
        }
    } else {
        None
    };

    let eigen_stats = compute_eigenvector_stats_c64(
        &evals_raw,
        evd.U(),
        filter_null_kernel,
        compute_inband_heff,
        false,
    );
    let deg_strat =
        d_cut_opt.map(|d_cut| compute_g_deg_c64(&evals_raw, evd.U(), d_cut, filter_null_kernel));
    drop(evd);

    Round5OperatorReport {
        operator_name: operator_name.to_string(),
        dim,
        pre_sym_max_asym,
        evd_recon_res,
        evd_ortho_err,
        gap_stats,
        alt_gap_stats,
        long_range,
        eigen_stats,
        deg_strat,
        evd_and_analysis_seconds: t0.elapsed().as_secs_f64(),
    }
}

fn analyze_mat_ref_f64(
    operator_name: &str,
    mat: MatRef<'_, f64>,
    pre_sym_max_asym: f64,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    d_cut_opt: Option<&[usize]>,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round5OperatorReport {
    let t0 = Instant::now();
    let dim = mat.nrows();
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Real symmetric EVD failed");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
    let (evd_recon_res, evd_ortho_err) = verify_evd_lowmem_f64(mat, evd.U(), &evals_raw);

    let mut evals_sorted = evals_raw.clone();
    evals_sorted.sort_by(f64::total_cmp);

    let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, filter_null_kernel);
    let (alt_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, !filter_null_kernel);

    let active_len = gap_stats.d_active;
    let long_range = if compute_long_range && active_len >= 12 {
        let (i_start, i_end) = bulk_slice_indices(active_len);
        let k_ev = i_end - i_start + 1;
        if k_ev >= MIN_K_EV_FOR_LONG_RANGE {
            Some(compute_long_range_stats(
                &evals_sorted,
                filter_null_kernel,
                rk_bench,
            ))
        } else {
            None
        }
    } else {
        None
    };

    let eigen_stats = compute_eigenvector_stats_f64(
        &evals_raw,
        evd.U(),
        filter_null_kernel,
        compute_inband_heff,
        false,
    );
    let deg_strat =
        d_cut_opt.map(|d_cut| compute_g_deg_f64(&evals_raw, evd.U(), d_cut, filter_null_kernel));
    drop(evd);

    Round5OperatorReport {
        operator_name: operator_name.to_string(),
        dim,
        pre_sym_max_asym,
        evd_recon_res,
        evd_ortho_err,
        gap_stats,
        alt_gap_stats,
        long_range,
        eigen_stats,
        deg_strat,
        evd_and_analysis_seconds: t0.elapsed().as_secs_f64(),
    }
}

/// Run low-memory Schur fold at E_0 = 0.5 extracting full EVD + spectral/eigenvector diagnostics
/// on Sigma_raw, Sigma_diag, and H_eff (peak RAM < 900 MB even at M = 4032).
pub fn run_round5_schur_fold(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round5SchurFoldReport {
    match scheme {
        WeightScheme::Chiral => {
            run_round5_schur_fold_c64(neighbors, cut, scheme, compute_long_range, rk_bench)
        }
        WeightScheme::Real => {
            run_round5_schur_fold_f64(neighbors, cut, compute_long_range, rk_bench)
        }
    }
}

fn run_round5_schur_fold_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round5SchurFoldReport {
    let t_total = Instant::now();
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut bdry_to_r: Vec<usize> = Vec::new();
    let mut d_cut: Vec<usize> = Vec::new();
    let mut d_cut_counts = [0usize; 6];
    let mut cut_edges = 0usize;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &neighbors[u] {
            let w = scheme.weight_c64(gen);
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push((cut.pos_in_side[v], w));
            } else {
                to_e.push((cut.pos_in_side[v], w));
            }
        }
        if !to_e.is_empty() {
            let deg = to_e.len();
            assert!((1..=6).contains(&deg));
            d_cut_counts[deg - 1] += 1;
            cut_edges += deg;
            d_cut.push(deg);
            bdry_to_r.push(i_r);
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

    // 1. Solve (H_EE - 0.5 I) * X_bdry = H_ER_bdry via LBLT + conditional 2-step iterative refinement.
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

    // 2. Assemble Sigma_raw (B x B), drop X_bdry immediately.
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

    // 3. Analyze Sigma_raw by reference (keeps only one B x B matrix live besides EVD).
    let sigma_raw = analyze_mat_ref_c64(
        "Sigma_raw",
        sigma_raw_mat.as_ref(),
        raw_asym,
        true,
        false,
        Some(&d_cut),
        compute_long_range,
        rk_bench,
    );

    // 4. Build Sigma_diag = D_cut^{-1/2} * Sigma_raw * D_cut^{-1/2}, analyze, and drop immediately.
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
    let sigma_diag = analyze_mat_ref_c64(
        "Sigma_diag",
        sigma_diag_mat.as_ref(),
        diag_asym,
        true,
        false,
        Some(&d_cut),
        compute_long_range,
        rk_bench,
    );
    drop(sigma_diag_mat);

    // 5. Assemble H_eff = H_RR - Sigma_raw (M x M), drop Sigma_raw immediately, then analyze H_eff.
    let mut h_eff_mat = Mat::<c64>::zeros(m, m);
    for i_r in 0..m {
        for &(j_r, w) in &h_rr_rows[i_r] {
            h_eff_mat[(i_r, j_r)] = w;
        }
    }
    for bj in 0..b_len {
        let j_r = bdry_to_r[bj];
        for bi in 0..b_len {
            let i_r = bdry_to_r[bi];
            h_eff_mat[(i_r, j_r)] -= sigma_raw_mat[(bi, bj)];
        }
    }
    drop(sigma_raw_mat);
    let heff_asym = symmetrize_hermitian_c64(&mut h_eff_mat);
    let h_eff = analyze_mat_ref_c64(
        "H_eff",
        h_eff_mat.as_ref(),
        heff_asym,
        false,
        true,
        None,
        compute_long_range,
        rk_bench,
    );
    drop(h_eff_mat);

    Round5SchurFoldReport {
        m,
        boundary_dr: b_len,
        cut_edges,
        d_cut_counts,
        solver_rel_residual,
        sigma_raw,
        sigma_diag,
        h_eff,
        factor_solve_seconds,
        total_seconds: t_total.elapsed().as_secs_f64(),
    }
}

fn run_round5_schur_fold_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> Round5SchurFoldReport {
    let t_total = Instant::now();
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut bdry_to_r: Vec<usize> = Vec::new();
    let mut d_cut: Vec<usize> = Vec::new();
    let mut d_cut_counts = [0usize; 6];
    let mut cut_edges = 0usize;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _) in &neighbors[u] {
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push(cut.pos_in_side[v]);
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            let deg = to_e.len();
            assert!((1..=6).contains(&deg));
            d_cut_counts[deg - 1] += 1;
            cut_edges += deg;
            d_cut.push(deg);
            bdry_to_r.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, _) in &neighbors[u] {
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

    let h_er_frob_sq = cut_edges as f64;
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
                ax_col.iter().map(|val| val * val).sum::<f64>()
            })
            .collect();
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / h_er_frob_sq).sqrt()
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

    let sigma_raw = analyze_mat_ref_f64(
        "Sigma_raw",
        sigma_raw_mat.as_ref(),
        raw_asym,
        true,
        false,
        Some(&d_cut),
        compute_long_range,
        rk_bench,
    );

    let inv_sqrt_d: Vec<f64> = d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
    let mut sigma_diag_mat = Mat::<f64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        let sj = inv_sqrt_d[bj];
        for bi in 0..b_len {
            sigma_diag_mat[(bi, bj)] = sigma_raw_mat[(bi, bj)] * inv_sqrt_d[bi] * sj;
        }
    }
    let diag_asym = symmetrize_real_f64(&mut sigma_diag_mat);
    let sigma_diag = analyze_mat_ref_f64(
        "Sigma_diag",
        sigma_diag_mat.as_ref(),
        diag_asym,
        true,
        false,
        Some(&d_cut),
        compute_long_range,
        rk_bench,
    );
    drop(sigma_diag_mat);

    let mut h_eff_mat = Mat::<f64>::zeros(m, m);
    for i_r in 0..m {
        for &j_r in &h_rr_rows[i_r] {
            h_eff_mat[(i_r, j_r)] = 1.0;
        }
    }
    for bj in 0..b_len {
        let j_r = bdry_to_r[bj];
        for bi in 0..b_len {
            let i_r = bdry_to_r[bi];
            h_eff_mat[(i_r, j_r)] -= sigma_raw_mat[(bi, bj)];
        }
    }
    drop(sigma_raw_mat);
    let heff_asym = symmetrize_real_f64(&mut h_eff_mat);
    let h_eff = analyze_mat_ref_f64(
        "H_eff",
        h_eff_mat.as_ref(),
        heff_asym,
        false,
        true,
        None,
        compute_long_range,
        rk_bench,
    );
    drop(h_eff_mat);

    Round5SchurFoldReport {
        m,
        boundary_dr: b_len,
        cut_edges,
        d_cut_counts,
        solver_rel_residual,
        sigma_raw,
        sigma_diag,
        h_eff,
        factor_solve_seconds,
        total_seconds: t_total.elapsed().as_secs_f64(),
    }
}
