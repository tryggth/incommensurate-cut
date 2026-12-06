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
use crate::part1_spectral::dirichlet::MIN_K_EV_FOR_LONG_RANGE;
use crate::part1_spectral::eigen_stats::{
    compute_eigenvector_stats_c64, compute_eigenvector_stats_f64, EigenVectorStats,
};
use crate::part1_spectral::impedance::{
    compute_g_deg_c64, compute_g_deg_f64, DegreeStratificationStats,
};
use crate::part1_spectral::long_range::{
    compute_long_range_stats, LongRangeStats, RkBenchmarkPoint,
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
}

/// Complete low-memory Round 5/6 Schur fold output covering Sigma_raw, Sigma_diag, and H_eff.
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
}

/// Wall-clock timings for one Round 5/6 Schur fold (written to `logs/timings/`).
#[derive(Clone, Debug, Serialize)]
pub struct Round5FoldTimings {
    pub factor_solve_seconds: f64,
    pub sigma_raw_seconds: f64,
    pub sigma_diag_seconds: f64,
    pub h_eff_seconds: f64,
    pub total_seconds: f64,
}

#[allow(clippy::too_many_arguments)]
fn analyze_mat_ref_c64(
    operator_name: &str,
    mat: MatRef<'_, c64>,
    pre_sym_max_asym: f64,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    d_cut_opt: Option<&[usize]>,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (Round5OperatorReport, f64) {
    let t0 = Instant::now();
    let dim = mat.nrows();
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Complex Hermitian EVD failed");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
    let (evd_recon_res, evd_ortho_err) = verify_evd_c64(mat, evd.U(), &evals_raw);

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

    (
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
        },
        t0.elapsed().as_secs_f64(),
    )
}

#[allow(clippy::too_many_arguments)]
fn analyze_mat_ref_f64(
    operator_name: &str,
    mat: MatRef<'_, f64>,
    pre_sym_max_asym: f64,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    d_cut_opt: Option<&[usize]>,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (Round5OperatorReport, f64) {
    let t0 = Instant::now();
    let dim = mat.nrows();
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Real symmetric EVD failed");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
    let (evd_recon_res, evd_ortho_err) = verify_evd_f64(mat, evd.U(), &evals_raw);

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

    (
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
        },
        t0.elapsed().as_secs_f64(),
    )
}

/// Run low-memory Schur fold at E_0 = 0.5 extracting full EVD + spectral/eigenvector diagnostics
/// on Sigma_raw, Sigma_diag, and H_eff (peak RAM < 900 MB even at M = 4032).
pub fn run_round5_schur_fold(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (Round5SchurFoldReport, Round5FoldTimings) {
    let t_total = Instant::now();
    match scheme {
        WeightScheme::Chiral => {
            let f = schur_fold_matrices_c64(neighbors, cut, scheme, E0_SHIFT, true, None);
            let b_len = f.boundary_size;
            let mut d_cut_counts = [0usize; 6];
            for &deg in &f.d_cut {
                assert!((1..=6).contains(&deg));
                d_cut_counts[deg - 1] += 1;
            }

            let sigma_raw_mat = f.sigma_dr;
            let h_eff_mat = f.h_eff.expect("H_eff missing");
            let heff_asym = f.heff_pre_sym_max_asym.unwrap();

            let (sigma_raw, sigma_raw_seconds) = analyze_mat_ref_c64(
                "Sigma_raw",
                sigma_raw_mat.as_ref(),
                f.sigma_pre_sym_max_asym,
                true,
                false,
                Some(&f.d_cut),
                compute_long_range,
                rk_bench,
            );

            let inv_sqrt_d: Vec<f64> = f.d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
            let mut sigma_diag_mat = Mat::<c64>::zeros(b_len, b_len);
            for bj in 0..b_len {
                let sj = inv_sqrt_d[bj];
                for bi in 0..b_len {
                    let s = inv_sqrt_d[bi] * sj;
                    let z = sigma_raw_mat[(bi, bj)];
                    sigma_diag_mat[(bi, bj)] = c64::new(z.re * s, z.im * s);
                }
            }
            drop(sigma_raw_mat);
            let diag_asym = symmetrize_hermitian_c64(&mut sigma_diag_mat);
            let (sigma_diag, sigma_diag_seconds) = analyze_mat_ref_c64(
                "Sigma_diag",
                sigma_diag_mat.as_ref(),
                diag_asym,
                true,
                false,
                Some(&f.d_cut),
                compute_long_range,
                rk_bench,
            );
            drop(sigma_diag_mat);

            let (h_eff, h_eff_seconds) = analyze_mat_ref_c64(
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

            let report = Round5SchurFoldReport {
                m: f.m,
                boundary_dr: b_len,
                cut_edges: f.cut_edge_count,
                d_cut_counts,
                solver_rel_residual: f.solver_rel_residual,
                sigma_raw,
                sigma_diag,
                h_eff,
            };
            let timings = Round5FoldTimings {
                factor_solve_seconds: f.factor_solve_seconds,
                sigma_raw_seconds,
                sigma_diag_seconds,
                h_eff_seconds,
                total_seconds: t_total.elapsed().as_secs_f64(),
            };
            (report, timings)
        }
        WeightScheme::Real => {
            let f = schur_fold_matrices_f64(neighbors, cut, E0_SHIFT, true, None);
            let b_len = f.boundary_size;
            let mut d_cut_counts = [0usize; 6];
            for &deg in &f.d_cut {
                assert!((1..=6).contains(&deg));
                d_cut_counts[deg - 1] += 1;
            }

            let sigma_raw_mat = f.sigma_dr;
            let h_eff_mat = f.h_eff.expect("H_eff missing");
            let heff_asym = f.heff_pre_sym_max_asym.unwrap();

            let (sigma_raw, sigma_raw_seconds) = analyze_mat_ref_f64(
                "Sigma_raw",
                sigma_raw_mat.as_ref(),
                f.sigma_pre_sym_max_asym,
                true,
                false,
                Some(&f.d_cut),
                compute_long_range,
                rk_bench,
            );

            let inv_sqrt_d: Vec<f64> = f.d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
            let mut sigma_diag_mat = Mat::<f64>::zeros(b_len, b_len);
            for bj in 0..b_len {
                let sj = inv_sqrt_d[bj];
                for bi in 0..b_len {
                    sigma_diag_mat[(bi, bj)] = sigma_raw_mat[(bi, bj)] * inv_sqrt_d[bi] * sj;
                }
            }
            drop(sigma_raw_mat);
            let diag_asym = symmetrize_real_f64(&mut sigma_diag_mat);
            let (sigma_diag, sigma_diag_seconds) = analyze_mat_ref_f64(
                "Sigma_diag",
                sigma_diag_mat.as_ref(),
                diag_asym,
                true,
                false,
                Some(&f.d_cut),
                compute_long_range,
                rk_bench,
            );
            drop(sigma_diag_mat);

            let (h_eff, h_eff_seconds) = analyze_mat_ref_f64(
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

            let report = Round5SchurFoldReport {
                m: f.m,
                boundary_dr: b_len,
                cut_edges: f.cut_edge_count,
                d_cut_counts,
                solver_rel_residual: f.solver_rel_residual,
                sigma_raw,
                sigma_diag,
                h_eff,
            };
            let timings = Round5FoldTimings {
                factor_solve_seconds: f.factor_solve_seconds,
                sigma_raw_seconds,
                sigma_diag_seconds,
                h_eff_seconds,
                total_seconds: t_total.elapsed().as_secs_f64(),
            };
            (report, timings)
        }
    }
}
