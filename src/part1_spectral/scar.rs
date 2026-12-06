use std::time::Instant;

use faer::{c64, Side};
use serde::Serialize;

use crate::core::group::{GenId, WeightScheme};
use crate::core::linalg::{
    schur_fold_matrices_c64, schur_fold_matrices_f64, symmetrize_hermitian_c64,
    symmetrize_real_f64,
};
use crate::core::partition::CutPartition;
use crate::core::stats::{
    bulk_slice_indices, compute_subband_gap_ratio_stats, jackknife_se_from_loo,
    non_straddling_loo_means, ols_linear_fit, JACKKNIFE_BLOCKS, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use crate::part1_spectral::long_range::{
    stencil_eta_sq, WScalePoint, W_FIT_K_MAX, W_FIT_K_MIN, W_K_MAX,
};

/// Default halo-free lower sub-band threshold on `H_eff(0.5)`.
pub const HALO_FREE_THRESHOLD: f64 = -0.2;

/// Output of exact Schur folding at an arbitrary rational shift `E_0`.
pub struct SchurShiftOutput {
    pub e0: f64,
    pub m: usize,
    pub boundary_dr: usize,
    pub cut_edges: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub sigma_diag_pre_sym_max_asym: Option<f64>,
    pub heff_pre_sym_max_asym: Option<f64>,
    pub sigma_dr_eigenvalues: Vec<f64>,
    pub sigma_diag_eigenvalues: Option<Vec<f64>>,
    pub h_eff_eigenvalues: Option<Vec<f64>>,
    pub factor_solve_seconds: f64,
    pub evd_seconds: f64,
}

/// Unfolding-free `W_theta(k)` statistics on a contiguous sub-band (no secondary trimming).
#[derive(Clone, Debug, Serialize)]
pub struct SubBandWStats {
    pub k_ev: usize,
    pub lam_min: f64,
    pub lam_max: f64,
    pub w_points: Vec<WScalePoint>,
    pub slope_w: f64,
    pub intercept_w: f64,
    pub r2_w: f64,
    pub se_jack_slope_w: f64,
    pub z_slope_goe: Option<f64>,
    pub z_slope_gue: Option<f64>,
    pub slope_w_raw: f64,
    pub se_jack_slope_w_raw: f64,
}

/// Halo-free lower sub-band (`lambda < -0.2` within middle 70% bulk of `H_eff(0.5)`) recovery statistics.
#[derive(Clone, Debug, Serialize)]
pub struct HaloFreeSubBandStats {
    pub threshold: f64,
    pub n_levels: usize,
    pub mean_r: f64,
    pub se_jack_r: f64,
    pub w_stats: SubBandWStats,
}

/// One largest consecutive gap inside the middle 70% bulk of `H_eff(0.5)`.
#[derive(Clone, Debug, Serialize)]
pub struct ScarGapPeak {
    pub bulk_idx: usize,
    pub lam_lo: f64,
    pub lam_hi: f64,
    pub d_lam: f64,
    pub d_theta: f64,
    pub d_lam_over_median: f64,
    pub d_theta_over_median: f64,
}

/// Ordered macro-scar spacing ratios on the middle 70% bulk of `H_eff(0.5)` vs active `Sigma_dR(0.5)`.
#[derive(Clone, Debug, Serialize)]
pub struct ScarSpacingSummary {
    pub heff_median_d_lam: f64,
    pub heff_median_d_theta: f64,
    pub heff_max_d_lam_over_median: f64,
    pub heff_max_d_theta_over_median: f64,
    pub heff_top5_d_theta_gaps: Vec<ScarGapPeak>,
    pub sigma_dr_median_d_theta: f64,
    pub sigma_dr_max_d_theta_over_median: f64,
}

/// Pooled stencil-count-weighted split-band `W_theta(k)` statistics excising stencils that cross `E_0`.
#[derive(Clone, Debug, Serialize)]
pub struct CombinedSplitWStats {
    pub k_ev_lower: usize,
    pub k_ev_upper: usize,
    pub k_ev_total: usize,
    pub w_points: Vec<WScalePoint>,
    pub slope_w: f64,
    pub intercept_w: f64,
    pub r2_w: f64,
    pub se_jack_slope_w: f64,
    pub z_slope_goe: Option<f64>,
    pub z_slope_gue: Option<f64>,
    pub slope_w_raw: f64,
    pub se_jack_slope_w_raw: f64,
}

/// Exact Schur-complement folding at an arbitrary rational shift `e0` via the unified refined solver.
/// Only computes `Sigma_diag` EVD when `compute_sigma_diag` is true and `H_eff` EVD when `compute_heff` is true.
pub fn schur_fold_at_e0(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    e0: f64,
    compute_heff: bool,
    compute_sigma_diag: bool,
) -> SchurShiftOutput {
    match scheme {
        WeightScheme::Chiral => {
            let mut f = schur_fold_matrices_c64(neighbors, cut, scheme, e0, compute_heff, None);
            let t_evd = Instant::now();

            let h_eff_eigenvalues = f.h_eff.take().map(|h_eff| {
                let mut evals = h_eff
                    .self_adjoint_eigenvalues(Side::Lower)
                    .expect("Hermitian EVD failed for H_eff");
                evals.sort_by(f64::total_cmp);
                evals
            });

            let mut sigma_dr_eigenvalues = f
                .sigma_dr
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Hermitian EVD failed for Sigma_dR");
            sigma_dr_eigenvalues.sort_by(f64::total_cmp);

            let (sigma_diag_eigenvalues, sigma_diag_pre_sym_max_asym) = if compute_sigma_diag {
                let b_len = f.boundary_size;
                let inv_sqrt_d: Vec<f64> = f.d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
                for bj in 0..b_len {
                    let sj = inv_sqrt_d[bj];
                    for bi in 0..b_len {
                        let scale = inv_sqrt_d[bi] * sj;
                        let v = f.sigma_dr[(bi, bj)];
                        f.sigma_dr[(bi, bj)] = c64::new(v.re * scale, v.im * scale);
                    }
                }
                let asym = symmetrize_hermitian_c64(&mut f.sigma_dr);
                let mut evals = f
                    .sigma_dr
                    .self_adjoint_eigenvalues(Side::Lower)
                    .expect("Hermitian EVD failed for Sigma_diag");
                evals.sort_by(f64::total_cmp);
                (Some(evals), Some(asym))
            } else {
                (None, None)
            };

            SchurShiftOutput {
                e0,
                m: f.m,
                boundary_dr: f.boundary_size,
                cut_edges: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                sigma_pre_sym_max_asym: f.sigma_pre_sym_max_asym,
                sigma_diag_pre_sym_max_asym,
                heff_pre_sym_max_asym: f.heff_pre_sym_max_asym,
                sigma_dr_eigenvalues,
                sigma_diag_eigenvalues,
                h_eff_eigenvalues,
                factor_solve_seconds: f.factor_solve_seconds,
                evd_seconds: t_evd.elapsed().as_secs_f64(),
            }
        }
        WeightScheme::Real => {
            let mut f = schur_fold_matrices_f64(neighbors, cut, e0, compute_heff, None);
            let t_evd = Instant::now();

            let h_eff_eigenvalues = f.h_eff.take().map(|h_eff| {
                let mut evals = h_eff
                    .self_adjoint_eigenvalues(Side::Lower)
                    .expect("Real EVD failed for H_eff");
                evals.sort_by(f64::total_cmp);
                evals
            });

            let mut sigma_dr_eigenvalues = f
                .sigma_dr
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Real EVD failed for Sigma_dR");
            sigma_dr_eigenvalues.sort_by(f64::total_cmp);

            let (sigma_diag_eigenvalues, sigma_diag_pre_sym_max_asym) = if compute_sigma_diag {
                let b_len = f.boundary_size;
                let inv_sqrt_d: Vec<f64> = f.d_cut.iter().map(|&d| 1.0 / (d as f64).sqrt()).collect();
                for bj in 0..b_len {
                    let sj = inv_sqrt_d[bj];
                    for bi in 0..b_len {
                        f.sigma_dr[(bi, bj)] *= inv_sqrt_d[bi] * sj;
                    }
                }
                let asym = symmetrize_real_f64(&mut f.sigma_dr);
                let mut evals = f
                    .sigma_dr
                    .self_adjoint_eigenvalues(Side::Lower)
                    .expect("Real EVD failed for Sigma_diag");
                evals.sort_by(f64::total_cmp);
                (Some(evals), Some(asym))
            } else {
                (None, None)
            };

            SchurShiftOutput {
                e0,
                m: f.m,
                boundary_dr: f.boundary_size,
                cut_edges: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                sigma_pre_sym_max_asym: f.sigma_pre_sym_max_asym,
                sigma_diag_pre_sym_max_asym,
                heff_pre_sym_max_asym: f.heff_pre_sym_max_asym,
                sigma_dr_eigenvalues,
                sigma_diag_eigenvalues,
                h_eff_eigenvalues,
                factor_solve_seconds: f.factor_solve_seconds,
                evd_seconds: t_evd.elapsed().as_secs_f64(),
            }
        }
    }
}

/// Compute unfolding-free `W_theta(k)` and `slope_W` directly on an already-trimmed sub-band.
pub fn compute_subband_w_stats(sub_lam: &[f64]) -> SubBandWStats {
    let k_ev = sub_lam.len();
    assert!(
        k_ev > 3 * W_K_MAX,
        "Sub-band too small for W_K_MAX={W_K_MAX}: got {k_ev}"
    );
    assert!(sub_lam.windows(2).all(|w| w[0] <= w[1]));

    let theta: Vec<f64> = sub_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();

    let mut w_points = Vec::with_capacity(W_K_MAX);
    let mut fit_ln_k = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_theta = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_raw = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut loo_fit_w_theta: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));
    let mut loo_fit_w_raw: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));

    for k in 1..=W_K_MAX {
        let scale = ((k * k) as f64) / 10.0;
        let eta_sq_theta = stencil_eta_sq(&theta, k);
        let eta_sq_raw = stencil_eta_sq(sub_lam, k);
        let n_stencils = eta_sq_theta.len();

        let w_theta = scale * (eta_sq_theta.iter().sum::<f64>() / (n_stencils as f64));
        let w_raw = scale * (eta_sq_raw.iter().sum::<f64>() / (n_stencils as f64));

        let loo_theta: Vec<f64> = non_straddling_loo_means(&eta_sq_theta, k_ev, 3 * k)
            .iter()
            .map(|&m| scale * m)
            .collect();
        let loo_raw: Vec<f64> = non_straddling_loo_means(&eta_sq_raw, k_ev, 3 * k)
            .iter()
            .map(|&m| scale * m)
            .collect();

        let se_jack_w_theta = jackknife_se_from_loo(&loo_theta);
        let se_jack_w_raw = jackknife_se_from_loo(&loo_raw);

        w_points.push(WScalePoint {
            k,
            n_stencils,
            w_theta,
            se_jack_w_theta,
            w_raw,
            se_jack_w_raw,
        });

        if (W_FIT_K_MIN..=W_FIT_K_MAX).contains(&k) {
            fit_ln_k.push((k as f64).ln());
            fit_w_theta.push(w_theta);
            fit_w_raw.push(w_raw);
            for b in 0..JACKKNIFE_BLOCKS {
                loo_fit_w_theta[b].push(loo_theta[b]);
                loo_fit_w_raw[b].push(loo_raw[b]);
            }
        }
    }

    let (slope_w, intercept_w, r2_w) = ols_linear_fit(&fit_ln_k, &fit_w_theta);
    let (slope_w_raw, _, _) = ols_linear_fit(&fit_ln_k, &fit_w_raw);
    let loo_slopes_theta: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_theta[b]).0)
        .collect();
    let loo_slopes_raw: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_raw[b]).0)
        .collect();
    let se_jack_slope_w = jackknife_se_from_loo(&loo_slopes_theta);
    let se_jack_slope_w_raw = jackknife_se_from_loo(&loo_slopes_raw);
    let (z_slope_goe, z_slope_gue) = if se_jack_slope_w > 1e-15 {
        (
            Some((slope_w - SIGMA2_SLOPE_GOE) / se_jack_slope_w),
            Some((slope_w - SIGMA2_SLOPE_GUE) / se_jack_slope_w),
        )
    } else {
        (None, None)
    };

    SubBandWStats {
        k_ev,
        lam_min: sub_lam[0],
        lam_max: *sub_lam.last().unwrap(),
        w_points,
        slope_w,
        intercept_w,
        r2_w,
        se_jack_slope_w,
        z_slope_goe,
        z_slope_gue,
        slope_w_raw,
        se_jack_slope_w_raw,
    }
}

/// Compute halo-free lower sub-band (`lambda < threshold` inside middle 70% bulk of `H_eff`)
/// returning `<r> +/- SE` and full `W_theta(k)` / `slope_W +/- SE` with 10-block non-straddling jackknife.
pub fn compute_halo_free_subband_stats(
    h_eff_evals: &[f64],
    threshold: f64,
) -> Option<HaloFreeSubBandStats> {
    let (i_start, i_end) = bulk_slice_indices(h_eff_evals.len());
    let far_lo: Vec<f64> = h_eff_evals[i_start..=i_end]
        .iter()
        .copied()
        .filter(|&lam| lam < threshold)
        .collect();
    if far_lo.len() <= 3 * W_K_MAX + JACKKNIFE_BLOCKS {
        return None;
    }
    let (mean_r, se_jack_r) = compute_subband_gap_ratio_stats(&far_lo);
    let w_stats = compute_subband_w_stats(&far_lo);
    Some(HaloFreeSubBandStats {
        threshold,
        n_levels: far_lo.len(),
        mean_r,
        se_jack_r,
        w_stats,
    })
}

fn median_f64(vals: &[f64]) -> f64 {
    assert!(!vals.is_empty());
    let mut s = vals.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        0.5 * (s[n / 2 - 1] + s[n / 2])
    }
}

/// Compute ordered macro-scar spacing ratios on the middle 70% bulk of `H_eff` vs active `Sigma_dR`.
pub fn compute_scar_spacing_summary(
    h_eff_evals: &[f64],
    sigma_dr_evals: &[f64],
) -> ScarSpacingSummary {
    let (i0, i1) = bulk_slice_indices(h_eff_evals.len());
    let bulk_he = &h_eff_evals[i0..=i1];
    let th_he: Vec<f64> = bulk_he.iter().map(|&l| 2.0 * l.atan()).collect();
    let d_lam_he: Vec<f64> = bulk_he.windows(2).map(|w| w[1] - w[0]).collect();
    let d_th_he: Vec<f64> = th_he.windows(2).map(|w| w[1] - w[0]).collect();
    let med_lam = median_f64(&d_lam_he);
    let med_th = median_f64(&d_th_he);

    let mut peaks: Vec<ScarGapPeak> = (0..d_lam_he.len())
        .map(|idx| ScarGapPeak {
            bulk_idx: idx,
            lam_lo: bulk_he[idx],
            lam_hi: bulk_he[idx + 1],
            d_lam: d_lam_he[idx],
            d_theta: d_th_he[idx],
            d_lam_over_median: d_lam_he[idx] / med_lam,
            d_theta_over_median: d_th_he[idx] / med_th,
        })
        .collect();
    let max_d_lam_over_median = peaks
        .iter()
        .map(|p| p.d_lam_over_median)
        .fold(0.0f64, f64::max);
    peaks.sort_by(|a, b| {
        b.d_theta_over_median
            .total_cmp(&a.d_theta_over_median)
            .then_with(|| a.bulk_idx.cmp(&b.bulk_idx))
    });
    let max_d_theta_over_median = peaks[0].d_theta_over_median;
    peaks.truncate(5);

    let sig_act: Vec<f64> = sigma_dr_evals
        .iter()
        .copied()
        .filter(|&l| l.abs() >= 1e-10)
        .collect();
    let (s0, s1) = bulk_slice_indices(sig_act.len());
    let th_sg: Vec<f64> = sig_act[s0..=s1].iter().map(|&l| 2.0 * l.atan()).collect();
    let d_th_sg: Vec<f64> = th_sg.windows(2).map(|w| w[1] - w[0]).collect();
    let med_th_sg = median_f64(&d_th_sg);
    let max_d_th_sg_ratio = d_th_sg
        .iter()
        .map(|&d| d / med_th_sg)
        .fold(0.0f64, f64::max);

    ScarSpacingSummary {
        heff_median_d_lam: med_lam,
        heff_median_d_theta: med_th,
        heff_max_d_lam_over_median: max_d_lam_over_median,
        heff_max_d_theta_over_median: max_d_theta_over_median,
        heff_top5_d_theta_gaps: peaks,
        sigma_dr_median_d_theta: med_th_sg,
        sigma_dr_max_d_theta_over_median: max_d_th_sg_ratio,
    }
}

/// Compute pooled (stencil-count weighted) split-band `W_theta_split(k)` and `slope_W_split`
/// across `lower_lam` and `upper_lam`, excluding only stencils that cross `E_0`.
pub fn compute_combined_split_w_stats(lower_lam: &[f64], upper_lam: &[f64]) -> CombinedSplitWStats {
    let k_lo = lower_lam.len();
    let k_hi = upper_lam.len();
    let k_tot = k_lo + k_hi;
    assert!(k_lo > 3 * W_K_MAX && k_hi > 3 * W_K_MAX);

    let theta_lo: Vec<f64> = lower_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();
    let theta_hi: Vec<f64> = upper_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();

    let mut w_points = Vec::with_capacity(W_K_MAX);
    let mut fit_ln_k = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_theta = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_raw = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut loo_fit_w_theta: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));
    let mut loo_fit_w_raw: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));

    for k in 1..=W_K_MAX {
        let span = 3 * k;
        let scale = ((k * k) as f64) / 10.0;
        let eta_th_lo = stencil_eta_sq(&theta_lo, k);
        let eta_th_hi = stencil_eta_sq(&theta_hi, k);
        let eta_rw_lo = stencil_eta_sq(lower_lam, k);
        let eta_rw_hi = stencil_eta_sq(upper_lam, k);

        let n_lo = eta_th_lo.len();
        let n_hi = eta_th_hi.len();
        let n_stencils = n_lo + n_hi;

        let w_theta = scale
            * ((eta_th_lo.iter().sum::<f64>() + eta_th_hi.iter().sum::<f64>())
                / (n_stencils as f64));
        let w_raw = scale
            * ((eta_rw_lo.iter().sum::<f64>() + eta_rw_hi.iter().sum::<f64>())
                / (n_stencils as f64));

        let mut loo_theta = Vec::with_capacity(JACKKNIFE_BLOCKS);
        let mut loo_raw = Vec::with_capacity(JACKKNIFE_BLOCKS);
        for b in 0..JACKKNIFE_BLOCKS {
            let start_b = (b * k_tot) / JACKKNIFE_BLOCKS;
            let end_b = ((b + 1) * k_tot) / JACKKNIFE_BLOCKS;

            let mut sum_th = 0.0f64;
            let mut sum_rw = 0.0f64;
            let mut cnt = 0usize;

            for n in 0..n_lo {
                let s0 = n;
                let s1 = n + span;
                if s1 < start_b || s0 >= end_b {
                    sum_th += eta_th_lo[n];
                    sum_rw += eta_rw_lo[n];
                    cnt += 1;
                }
            }
            for n in 0..n_hi {
                let s0 = k_lo + n;
                let s1 = k_lo + n + span;
                if s1 < start_b || s0 >= end_b {
                    sum_th += eta_th_hi[n];
                    sum_rw += eta_rw_hi[n];
                    cnt += 1;
                }
            }
            assert!(cnt > 0, "Empty combined split jackknife block {b}");
            loo_theta.push(scale * (sum_th / (cnt as f64)));
            loo_raw.push(scale * (sum_rw / (cnt as f64)));
        }

        let se_jack_w_theta = jackknife_se_from_loo(&loo_theta);
        let se_jack_w_raw = jackknife_se_from_loo(&loo_raw);

        w_points.push(WScalePoint {
            k,
            n_stencils,
            w_theta,
            se_jack_w_theta,
            w_raw,
            se_jack_w_raw,
        });

        if (W_FIT_K_MIN..=W_FIT_K_MAX).contains(&k) {
            fit_ln_k.push((k as f64).ln());
            fit_w_theta.push(w_theta);
            fit_w_raw.push(w_raw);
            for b in 0..JACKKNIFE_BLOCKS {
                loo_fit_w_theta[b].push(loo_theta[b]);
                loo_fit_w_raw[b].push(loo_raw[b]);
            }
        }
    }

    let (slope_w, intercept_w, r2_w) = ols_linear_fit(&fit_ln_k, &fit_w_theta);
    let (slope_w_raw, _, _) = ols_linear_fit(&fit_ln_k, &fit_w_raw);
    let loo_slopes_theta: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_theta[b]).0)
        .collect();
    let loo_slopes_raw: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_raw[b]).0)
        .collect();
    let se_jack_slope_w = jackknife_se_from_loo(&loo_slopes_theta);
    let se_jack_slope_w_raw = jackknife_se_from_loo(&loo_slopes_raw);
    let (z_slope_goe, z_slope_gue) = if se_jack_slope_w > 1e-15 {
        (
            Some((slope_w - SIGMA2_SLOPE_GOE) / se_jack_slope_w),
            Some((slope_w - SIGMA2_SLOPE_GUE) / se_jack_slope_w),
        )
    } else {
        (None, None)
    };

    CombinedSplitWStats {
        k_ev_lower: k_lo,
        k_ev_upper: k_hi,
        k_ev_total: k_tot,
        w_points,
        slope_w,
        intercept_w,
        r2_w,
        se_jack_slope_w,
        z_slope_goe,
        z_slope_gue,
        slope_w_raw,
        se_jack_slope_w_raw,
    }
}

/// Split the frozen `[15%, 85%]` bulk slice of `H_eff` strictly at `e0`.
pub fn split_heff_bulk_at_e0(h_eff_evals: &[f64], e0: f64) -> (Vec<f64>, Vec<f64>) {
    let (i_start, i_end) = bulk_slice_indices(h_eff_evals.len());
    let bulk_lam = &h_eff_evals[i_start..=i_end];
    let lower: Vec<f64> = bulk_lam.iter().copied().filter(|&x| x < e0).collect();
    let upper: Vec<f64> = bulk_lam.iter().copied().filter(|&x| x > e0).collect();
    (lower, upper)
}

/// Minimum spectral distance `min_i |lam_i - e0|`.
pub fn min_dist_to_e0(evals: &[f64], e0: f64) -> f64 {
    evals
        .iter()
        .map(|&lam| (lam - e0).abs())
        .fold(f64::INFINITY, f64::min)
}
