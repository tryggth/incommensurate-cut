use std::time::Instant;

use faer::{c64, Mat, MatRef, Side};
use rayon::prelude::*;
use serde::Serialize;

use crate::core::group::{GenId, WeightScheme};
use crate::core::linalg::{
    schur_fold_matrices_c64, schur_fold_matrices_f64, verify_evd_c64, verify_evd_f64, E0_SHIFT,
};
use crate::core::partition::CutPartition;
use crate::core::stats::{bulk_slice_indices, jackknife_se_contiguous, JACKKNIFE_BLOCKS};

/// Frozen bulk bare Cayley band edge 2 * sqrt(5) = 4.47213595499958 for H_eff in-band diagnostic.
pub const CAYLEY_BAND_EDGE: f64 = 4.47213595499958;

/// Frozen thresholds for Porter-Thomas nodal spike and speckle tail.
pub const PT_NODAL_THRESHOLD: f64 = 0.05;
pub const PT_TAIL_THRESHOLD: f64 = 4.0;

/// Frozen histogram parameters: 40 bins on [0.0, 6.0], dx = 0.15.
pub const PT_HIST_BINS: usize = 40;
pub const PT_HIST_X_MAX: f64 = 6.0;
pub const PT_HIST_DX: f64 = 0.15;

/// Number of Simpson panels for exact finite-D GOE Beta(1/2, (D-1)/2) CDF table.
pub const GOE_SIMPSON_PANELS: usize = 20_000;

/// Exact harmonic number H_n = sum_{j=1..=n} 1 / j.
pub fn harmonic_number(n: usize) -> f64 {
    let mut acc = 0.0f64;
    for j in 1..=n {
        acc += 1.0 / (j as f64);
    }
    acc
}

/// Exact finite-D Haar-GUE expected Shannon entropy S_haar_GUE(D) = H_D - 1.
#[inline]
pub fn s_haar_gue_exact(d: usize) -> f64 {
    assert!(d >= 1);
    harmonic_number(d) - 1.0
}

/// Exact finite-D Haar-GUE Shannon entropy deficit dS_GUE_exact(D) = ln(D) - (H_D - 1).
#[inline]
pub fn ds_gue_exact(d: usize) -> f64 {
    assert!(d >= 1);
    (d as f64).ln() - s_haar_gue_exact(d)
}

/// Exact finite-D Haar-GOE expected Shannon entropy S_haar_GOE(D).
/// - Even D = 2m: H_m - 2 + 2*ln(2)
/// - Odd  D = 2m + 1: sum_{j=1..=m} 2 / (2j + 1)
pub fn s_haar_goe_exact(d: usize) -> f64 {
    assert!(d >= 1);
    if d % 2 == 0 {
        let m = d / 2;
        harmonic_number(m) - 2.0 + 2.0 * 2.0_f64.ln()
    } else {
        let m = (d - 1) / 2;
        let mut acc = 0.0f64;
        for j in 1..=m {
            acc += 2.0 / ((2 * j + 1) as f64);
        }
        acc
    }
}

/// Exact finite-D Haar-GOE Shannon entropy deficit dS_GOE_exact(D) = ln(D) - S_haar_GOE(D).
#[inline]
pub fn ds_goe_exact(d: usize) -> f64 {
    assert!(d >= 1);
    (d as f64).ln() - s_haar_goe_exact(d)
}

/// Exact finite-D Haar-GUE Porter-Thomas CDF:
/// F_GUE_D(x) = 1 - (1 - x/D)^(D - 1) for 0 < x < D.
#[inline]
pub fn f_gue_exact(x: f64, d: usize) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let df = d as f64;
    if x >= df {
        return 1.0;
    }
    1.0 - (((d - 1) as f64) * (-x / df).ln_1p()).exp()
}

/// Exact finite-D Haar-GUE Porter-Thomas PDF on (0, D):
/// p_GUE_D(x) = ((D - 1) / D) * (1 - x / D)^(D - 2).
#[inline]
pub fn pdf_gue_exact(x: f64, d: usize) -> f64 {
    let df = d as f64;
    if x <= 0.0 || x >= df {
        return 0.0;
    }
    ((d - 1) as f64 / df) * (((d - 2) as f64) * (-x / df).ln_1p()).exp()
}

/// Deterministic 20,000-panel Simpson integration table for the exact finite-D Haar-GOE
/// Beta(1/2, (D - 1)/2) CDF in transformed coordinate s = sqrt(x) in [0, min(sqrt(D), 12.0)].
pub struct GoeCdfTable {
    d: usize,
    s_max: f64,
    h: f64,
    cum: Vec<f64>,
    total_integral: f64,
}

impl GoeCdfTable {
    #[inline]
    fn integrand(s: f64, d: usize) -> f64 {
        let df = d as f64;
        let ratio = (s * s) / df;
        if ratio >= 1.0 {
            0.0
        } else {
            (0.5 * ((d - 3) as f64) * (-ratio).ln_1p()).exp()
        }
    }

    pub fn new(d: usize) -> Self {
        assert!(d >= 4, "GoeCdfTable requires D >= 4, got {d}");
        let sqrt_d = (d as f64).sqrt();
        let s_max = sqrt_d.min(12.0);
        let h = s_max / (GOE_SIMPSON_PANELS as f64);

        let mut cum = Vec::with_capacity(GOE_SIMPSON_PANELS + 1);
        cum.push(0.0f64);
        let mut acc = 0.0f64;
        for i in 0..GOE_SIMPSON_PANELS {
            let s0 = (i as f64) * h;
            let sm = s0 + 0.5 * h;
            let s1 = ((i + 1) as f64) * h;
            let panel = (h / 6.0)
                * (Self::integrand(s0, d) + 4.0 * Self::integrand(sm, d) + Self::integrand(s1, d));
            acc += panel;
            cum.push(acc);
        }

        let pi = std::f64::consts::PI;
        let sqrt_pi = pi.sqrt();
        let mut gamma_ratio = if d % 2 == 0 { sqrt_pi } else { 2.0 / sqrt_pi };
        let start = if d % 2 == 0 { 4usize } else { 5usize };
        let mut k = start;
        while k <= d {
            gamma_ratio *= ((k - 3) as f64) / ((k - 2) as f64);
            k += 2;
        }
        let total_integral = 0.5 * sqrt_pi * sqrt_d * gamma_ratio;

        Self {
            d,
            s_max,
            h,
            cum,
            total_integral,
        }
    }

    /// Evaluate exact finite-D F_GOE_D(x) via grid lookup + one local Simpson sub-panel (< 1e-13 error).
    #[inline]
    pub fn eval(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        let s = x.sqrt();
        if s >= self.s_max {
            return 1.0;
        }
        let idx = ((s / self.h).floor() as usize).min(GOE_SIMPSON_PANELS - 1);
        let s0 = (idx as f64) * self.h;
        let delta = s - s0;
        let local = if delta > 0.0 {
            (delta / 6.0)
                * (Self::integrand(s0, self.d)
                    + 4.0 * Self::integrand(s0 + 0.5 * delta, self.d)
                    + Self::integrand(s, self.d))
        } else {
            0.0
        };
        ((self.cum[idx] + local) / self.total_integral).clamp(0.0, 1.0)
    }

    /// Exact finite-D GOE Porter-Thomas PDF p_GOE_D(x).
    #[inline]
    pub fn pdf(&self, x: f64) -> f64 {
        if x <= 0.0 || x >= (self.d as f64) {
            return 0.0;
        }
        let s = x.sqrt();
        Self::integrand(s, self.d) / (2.0 * s * self.total_integral)
    }
}

/// One empirical PDF histogram bin on x in [0.0, 6.0] (dx = 0.15).
#[derive(Clone, Debug, Serialize)]
pub struct PtHistogramBin {
    pub bin_idx: usize,
    pub x_lo: f64,
    pub x_hi: f64,
    pub x_mid: f64,
    pub count: usize,
    pub pdf_emp: f64,
    pub pdf_gue_exact: f64,
    pub pdf_goe_exact: f64,
}

/// Exact analytical finite-D benchmarks for a given active subspace geometry.
#[derive(Clone, Debug, Serialize)]
pub struct EigenBenchmarks {
    pub i2_gue_exact: f64,
    pub i2_goe_exact: f64,
    pub ipr_raw_gue_pred: f64,
    pub ipr_raw_goe_pred: f64,
    pub i3_gue_exact: f64,
    pub i3_goe_exact: f64,
    pub ds_gue_exact: f64,
    pub ds_goe_exact: f64,
    pub f_nodal_gue_exact: f64,
    pub f_nodal_goe_exact: f64,
    pub f_tail_gue_exact: f64,
    pub f_tail_goe_exact: f64,
    pub q_t_gue_exact: f64,
    pub q_t_goe_exact: f64,
}

/// Complete eigenvector & Born-weight statistics (Metrics E1–E4).
#[derive(Clone, Debug, Serialize)]
pub struct EigenVectorStats {
    pub dim_b: usize,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub i_start: usize,
    pub i_end: usize,
    pub k_ev: usize,
    pub active_trace_err: f64,
    pub min_p_u: f64,
    pub p2_sum: f64,
    pub p3_sum: f64,
    pub s_geom: f64,
    pub tr_pa_pa_conj: f64,
    pub ipr_raw_mean: f64,
    pub ipr_raw_se_jack: f64,
    pub i2_tilde_mean: f64,
    pub i2_tilde_se_jack: f64,
    pub i2_tilde_inband_mean: Option<f64>,
    pub i2_tilde_inband_se_jack: Option<f64>,
    pub k_ev_inband: Option<usize>,
    pub i3_tilde_mean: f64,
    pub i3_tilde_se_jack: f64,
    pub ds_tilde_mean: f64,
    pub ds_tilde_se_jack: f64,
    pub n_pool: usize,
    pub pool_x_mean: f64,
    pub f_nodal: f64,
    pub f_tail: f64,
    pub ks_gue: f64,
    pub ks_goe: f64,
    pub q_t_mean: f64,
    pub q_t_se_jack: f64,
    pub benchmarks: EigenBenchmarks,
    pub histogram: Option<Vec<PtHistogramBin>>,
}

/// Metric E5: Eigensolver-free exterior bath propagator column statistics.
#[derive(Clone, Debug, Serialize)]
pub struct BathColumnStats {
    pub m_ext: usize,
    pub boundary_dr: usize,
    pub bath_i2_mean: f64,
    pub bath_i2_se_jack: f64,
    pub bath_i2_gue_bench: f64,
    pub bath_i2_goe_bench: f64,
    pub bath_q_t_mean: f64,
    pub bath_q_t_se_jack: f64,
    pub bath_q_t_gue_bench: f64,
    pub bath_q_t_goe_bench: f64,
    pub bath_f_nodal: f64,
    pub bath_f_tail: f64,
    pub bath_f_nodal_gue_bench: f64,
    pub bath_f_nodal_goe_bench: f64,
}

/// Full output of one Schur-complement fold + E5 bath test + full EVD on Sigma_dR and H_eff.
pub struct Round3FoldOutput {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: f64,
    pub sigma_evd_recon_res: f64,
    pub sigma_evd_ortho_err: f64,
    pub heff_evd_recon_res: f64,
    pub heff_evd_ortho_err: f64,
    pub sigma_eigenvalues: Vec<f64>,
    pub heff_eigenvalues: Vec<f64>,
    pub sigma_stats: EigenVectorStats,
    pub heff_stats: EigenVectorStats,
    pub bath_stats: BathColumnStats,
    pub factor_solve_seconds: f64,
    pub sigma_evd_seconds: f64,
    pub heff_evd_seconds: f64,
}

fn mean_and_jack(vals: &[f64]) -> (f64, f64) {
    let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
    let se = if vals.len() >= JACKKNIFE_BLOCKS {
        jackknife_se_contiguous(vals, JACKKNIFE_BLOCKS)
    } else {
        0.0
    };
    (mean, se)
}

/// Core computation for Metrics E1–E4 on a complex eigenvector matrix U (B x B).
pub fn compute_eigenvector_stats_c64(
    evals: &[f64],
    u_mat: MatRef<'_, c64>,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    export_histogram: bool,
) -> EigenVectorStats {
    let dim_b = evals.len();
    assert_eq!(u_mat.nrows(), dim_b);
    assert_eq!(u_mat.ncols(), dim_b);

    let mut order: Vec<usize> = (0..dim_b).collect();
    order.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]).then_with(|| a.cmp(&b)));

    let null_kernel_count = order.iter().filter(|&&c| evals[c].abs() < 1e-10).count();
    let active_cols: Vec<usize> = if filter_null_kernel {
        order
            .into_iter()
            .filter(|&c| evals[c].abs() >= 1e-10)
            .collect()
    } else {
        order
    };
    let d_active = active_cols.len();
    assert!(d_active >= 4, "Need at least 4 active eigenstates, got {d_active}");

    let mut p_u = vec![0.0f64; dim_b];
    for &col in &active_cols {
        for u in 0..dim_b {
            let z = u_mat[(u, col)];
            p_u[u] += z.re * z.re + z.im * z.im;
        }
    }
    let p_sum: f64 = p_u.iter().sum();
    let active_trace_err = (p_sum - (d_active as f64)).abs();
    assert!(
        active_trace_err < 1e-9,
        "Active projector trace error {active_trace_err:e} >= 1e-9 (sum={p_sum}, D_act={d_active})"
    );

    let min_p_u = p_u.iter().copied().fold(f64::INFINITY, f64::min);
    let p2_sum: f64 = p_u.iter().map(|&p| p * p).sum();
    let p3_sum: f64 = p_u.iter().map(|&p| p * p * p).sum();
    let p_ln_p: f64 = p_u
        .iter()
        .filter(|&&p| p > 1e-15)
        .map(|&p| p * p.ln())
        .sum();
    let s_geom = (d_active as f64).ln() - p_ln_p / (d_active as f64);

    let tr_pa_pa_conj = if d_active == dim_b {
        d_active as f64
    } else {
        let mut u_act = Mat::<c64>::zeros(dim_b, d_active);
        for (j, &col) in active_cols.iter().enumerate() {
            for u in 0..dim_b {
                u_act[(u, j)] = u_mat[(u, col)];
            }
        }
        let s_mat = u_act.transpose() * &u_act;
        drop(u_act);
        let mut frob_sq = 0.0f64;
        for j in 0..d_active {
            for i in 0..d_active {
                let z = s_mat[(i, j)];
                frob_sq += z.re * z.re + z.im * z.im;
            }
        }
        drop(s_mat);
        frob_sq
    };

    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];
    let k_ev = bulk_cols.len();

    let da_f = d_active as f64;
    let b_f = dim_b as f64;
    let c2_norm = (da_f * (da_f + 1.0)) / p2_sum;
    let c3_norm = (da_f * (da_f + 1.0) * (da_f + 2.0)) / p3_sum;

    let mut ipr_raw_vec = Vec::with_capacity(k_ev);
    let mut i2_tilde_vec = Vec::with_capacity(k_ev);
    let mut i3_tilde_vec = Vec::with_capacity(k_ev);
    let mut ds_tilde_vec = Vec::with_capacity(k_ev);
    let mut q_t_vec = Vec::with_capacity(k_ev);
    let mut i2_inband_vec = Vec::new();

    for &col in bulk_cols {
        let mut m4 = 0.0f64;
        let mut m6 = 0.0f64;
        let mut entropy = 0.0f64;
        let mut qt_re = 0.0f64;
        let mut qt_im = 0.0f64;
        for u in 0..dim_b {
            let z = u_mat[(u, col)];
            let w = z.re * z.re + z.im * z.im;
            let w2 = w * w;
            m4 += w2;
            m6 += w2 * w;
            if w > 1e-30 {
                entropy -= w * w.ln();
            }
            qt_re += z.re * z.re - z.im * z.im;
            qt_im += 2.0 * z.re * z.im;
        }
        ipr_raw_vec.push(b_f * m4);
        let i2_val = c2_norm * m4;
        i2_tilde_vec.push(i2_val);
        i3_tilde_vec.push(c3_norm * m6);
        ds_tilde_vec.push(s_geom - entropy);
        q_t_vec.push(qt_re * qt_re + qt_im * qt_im);

        if compute_inband_heff && evals[col].abs() <= CAYLEY_BAND_EDGE {
            i2_inband_vec.push(i2_val);
        }
    }

    let (ipr_raw_mean, ipr_raw_se_jack) = mean_and_jack(&ipr_raw_vec);
    let (i2_tilde_mean, i2_tilde_se_jack) = mean_and_jack(&i2_tilde_vec);
    let (i3_tilde_mean, i3_tilde_se_jack) = mean_and_jack(&i3_tilde_vec);
    let (ds_tilde_mean, ds_tilde_se_jack) = mean_and_jack(&ds_tilde_vec);
    let (q_t_mean, q_t_se_jack) = mean_and_jack(&q_t_vec);

    let (i2_tilde_inband_mean, i2_tilde_inband_se_jack, k_ev_inband) = if compute_inband_heff {
        if i2_inband_vec.is_empty() {
            (None, None, Some(0))
        } else {
            let (m, se) = mean_and_jack(&i2_inband_vec);
            (Some(m), Some(se), Some(i2_inband_vec.len()))
        }
    } else {
        (None, None, None)
    };

    let active_verts: Vec<(usize, f64)> = p_u
        .iter()
        .enumerate()
        .filter(|&(_, &p)| p > 1e-8)
        .map(|(u, &p)| (u, da_f / p))
        .collect();
    let n_pool = k_ev * active_verts.len();
    let mut pool = Vec::with_capacity(n_pool);
    let mut pool_sum = 0.0f64;
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;
    let mut hist_counts = [0usize; PT_HIST_BINS];

    for &col in bulk_cols {
        for &(u, scale_u) in &active_verts {
            let z = u_mat[(u, col)];
            let x = scale_u * (z.re * z.re + z.im * z.im);
            pool.push(x);
            pool_sum += x;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
            if export_histogram && (0.0..PT_HIST_X_MAX).contains(&x) {
                let b = ((x / PT_HIST_DX).floor() as usize).min(PT_HIST_BINS - 1);
                hist_counts[b] += 1;
            }
        }
    }

    let pool_x_mean = pool_sum / (n_pool as f64);
    let f_nodal = (nodal_cnt as f64) / (n_pool as f64);
    let f_tail = (tail_cnt as f64) / (n_pool as f64);

    pool.par_sort_unstable_by(f64::total_cmp);
    let goe_cdf = GoeCdfTable::new(d_active);

    let inv_n = 1.0 / (n_pool as f64);
    let (ks_gue, ks_goe) = pool
        .par_iter()
        .enumerate()
        .fold(
            || (0.0f64, 0.0f64),
            |(mg, mo), (i, &x)| {
                let f_lo = (i as f64) * inv_n;
                let f_hi = ((i + 1) as f64) * inv_n;
                let fg = f_gue_exact(x, d_active);
                let dg = (fg - f_lo).abs().max((f_hi - fg).abs());
                let fo = goe_cdf.eval(x);
                let do_ = (fo - f_lo).abs().max((f_hi - fo).abs());
                (mg.max(dg), mo.max(do_))
            },
        )
        .reduce(|| (0.0, 0.0), |(g1, o1), (g2, o2)| (g1.max(g2), o1.max(o2)));
    drop(pool);

    let histogram = if export_histogram {
        let bins: Vec<PtHistogramBin> = (0..PT_HIST_BINS)
            .map(|b| {
                let x_lo = (b as f64) * PT_HIST_DX;
                let x_hi = ((b + 1) as f64) * PT_HIST_DX;
                let x_mid = x_lo + 0.5 * PT_HIST_DX;
                PtHistogramBin {
                    bin_idx: b,
                    x_lo,
                    x_hi,
                    x_mid,
                    count: hist_counts[b],
                    pdf_emp: (hist_counts[b] as f64) / ((n_pool as f64) * PT_HIST_DX),
                    pdf_gue_exact: pdf_gue_exact(x_mid, d_active),
                    pdf_goe_exact: goe_cdf.pdf(x_mid),
                }
            })
            .collect();
        Some(bins)
    } else {
        None
    };

    let benchmarks = EigenBenchmarks {
        i2_gue_exact: 2.0,
        i2_goe_exact: 3.0 * (da_f + 1.0) / (da_f + 2.0),
        ipr_raw_gue_pred: 2.0 * b_f * p2_sum / (da_f * (da_f + 1.0)),
        ipr_raw_goe_pred: 3.0 * b_f * p2_sum / (da_f * (da_f + 2.0)),
        i3_gue_exact: 6.0,
        i3_goe_exact: 15.0 * (da_f + 1.0) / (da_f + 4.0),
        ds_gue_exact: ds_gue_exact(d_active),
        ds_goe_exact: ds_goe_exact(d_active),
        f_nodal_gue_exact: f_gue_exact(PT_NODAL_THRESHOLD, d_active),
        f_nodal_goe_exact: goe_cdf.eval(PT_NODAL_THRESHOLD),
        f_tail_gue_exact: 1.0 - f_gue_exact(PT_TAIL_THRESHOLD, d_active),
        f_tail_goe_exact: 1.0 - goe_cdf.eval(PT_TAIL_THRESHOLD),
        q_t_gue_exact: 2.0 * tr_pa_pa_conj / (da_f * (da_f + 1.0)),
        q_t_goe_exact: 1.0,
    };

    EigenVectorStats {
        dim_b,
        d_active,
        null_kernel_count,
        i_start,
        i_end,
        k_ev,
        active_trace_err,
        min_p_u,
        p2_sum,
        p3_sum,
        s_geom,
        tr_pa_pa_conj,
        ipr_raw_mean,
        ipr_raw_se_jack,
        i2_tilde_mean,
        i2_tilde_se_jack,
        i2_tilde_inband_mean,
        i2_tilde_inband_se_jack,
        k_ev_inband,
        i3_tilde_mean,
        i3_tilde_se_jack,
        ds_tilde_mean,
        ds_tilde_se_jack,
        n_pool,
        pool_x_mean,
        f_nodal,
        f_tail,
        ks_gue,
        ks_goe,
        q_t_mean,
        q_t_se_jack,
        benchmarks,
        histogram,
    }
}

/// Core computation for Metrics E1–E4 on a real eigenvector matrix U (B x B, Control C).
pub fn compute_eigenvector_stats_f64(
    evals: &[f64],
    u_mat: MatRef<'_, f64>,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    export_histogram: bool,
) -> EigenVectorStats {
    let dim_b = evals.len();
    assert_eq!(u_mat.nrows(), dim_b);
    assert_eq!(u_mat.ncols(), dim_b);

    let mut order: Vec<usize> = (0..dim_b).collect();
    order.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]).then_with(|| a.cmp(&b)));

    let null_kernel_count = order.iter().filter(|&&c| evals[c].abs() < 1e-10).count();
    let active_cols: Vec<usize> = if filter_null_kernel {
        order
            .into_iter()
            .filter(|&c| evals[c].abs() >= 1e-10)
            .collect()
    } else {
        order
    };
    let d_active = active_cols.len();
    assert!(d_active >= 4);

    let mut p_u = vec![0.0f64; dim_b];
    for &col in &active_cols {
        for u in 0..dim_b {
            let v = u_mat[(u, col)];
            p_u[u] += v * v;
        }
    }
    let p_sum: f64 = p_u.iter().sum();
    let active_trace_err = (p_sum - (d_active as f64)).abs();
    assert!(
        active_trace_err < 1e-9,
        "Active projector trace error {active_trace_err:e} >= 1e-9"
    );

    let min_p_u = p_u.iter().copied().fold(f64::INFINITY, f64::min);
    let p2_sum: f64 = p_u.iter().map(|&p| p * p).sum();
    let p3_sum: f64 = p_u.iter().map(|&p| p * p * p).sum();
    let p_ln_p: f64 = p_u
        .iter()
        .filter(|&&p| p > 1e-15)
        .map(|&p| p * p.ln())
        .sum();
    let s_geom = (d_active as f64).ln() - p_ln_p / (d_active as f64);
    let tr_pa_pa_conj = d_active as f64;

    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];
    let k_ev = bulk_cols.len();

    let da_f = d_active as f64;
    let b_f = dim_b as f64;
    let c2_norm = (da_f * (da_f + 1.0)) / p2_sum;
    let c3_norm = (da_f * (da_f + 1.0) * (da_f + 2.0)) / p3_sum;

    let mut ipr_raw_vec = Vec::with_capacity(k_ev);
    let mut i2_tilde_vec = Vec::with_capacity(k_ev);
    let mut i3_tilde_vec = Vec::with_capacity(k_ev);
    let mut ds_tilde_vec = Vec::with_capacity(k_ev);
    let mut q_t_vec = Vec::with_capacity(k_ev);
    let mut i2_inband_vec = Vec::new();

    for &col in bulk_cols {
        let mut m4 = 0.0f64;
        let mut m6 = 0.0f64;
        let mut entropy = 0.0f64;
        let mut norm_sq = 0.0f64;
        for u in 0..dim_b {
            let v = u_mat[(u, col)];
            let w = v * v;
            let w2 = w * w;
            norm_sq += w;
            m4 += w2;
            m6 += w2 * w;
            if w > 1e-30 {
                entropy -= w * w.ln();
            }
        }
        ipr_raw_vec.push(b_f * m4);
        let i2_val = c2_norm * m4;
        i2_tilde_vec.push(i2_val);
        i3_tilde_vec.push(c3_norm * m6);
        ds_tilde_vec.push(s_geom - entropy);
        q_t_vec.push(norm_sq * norm_sq);

        if compute_inband_heff && evals[col].abs() <= CAYLEY_BAND_EDGE {
            i2_inband_vec.push(i2_val);
        }
    }

    let (ipr_raw_mean, ipr_raw_se_jack) = mean_and_jack(&ipr_raw_vec);
    let (i2_tilde_mean, i2_tilde_se_jack) = mean_and_jack(&i2_tilde_vec);
    let (i3_tilde_mean, i3_tilde_se_jack) = mean_and_jack(&i3_tilde_vec);
    let (ds_tilde_mean, ds_tilde_se_jack) = mean_and_jack(&ds_tilde_vec);
    let (q_t_mean, q_t_se_jack) = mean_and_jack(&q_t_vec);

    let (i2_tilde_inband_mean, i2_tilde_inband_se_jack, k_ev_inband) = if compute_inband_heff {
        if i2_inband_vec.is_empty() {
            (None, None, Some(0))
        } else {
            let (m, se) = mean_and_jack(&i2_inband_vec);
            (Some(m), Some(se), Some(i2_inband_vec.len()))
        }
    } else {
        (None, None, None)
    };

    let active_verts: Vec<(usize, f64)> = p_u
        .iter()
        .enumerate()
        .filter(|&(_, &p)| p > 1e-8)
        .map(|(u, &p)| (u, da_f / p))
        .collect();
    let n_pool = k_ev * active_verts.len();
    let mut pool = Vec::with_capacity(n_pool);
    let mut pool_sum = 0.0f64;
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;
    let mut hist_counts = [0usize; PT_HIST_BINS];

    for &col in bulk_cols {
        for &(u, scale_u) in &active_verts {
            let v = u_mat[(u, col)];
            let x = scale_u * (v * v);
            pool.push(x);
            pool_sum += x;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
            if export_histogram && (0.0..PT_HIST_X_MAX).contains(&x) {
                let b = ((x / PT_HIST_DX).floor() as usize).min(PT_HIST_BINS - 1);
                hist_counts[b] += 1;
            }
        }
    }

    let pool_x_mean = pool_sum / (n_pool as f64);
    let f_nodal = (nodal_cnt as f64) / (n_pool as f64);
    let f_tail = (tail_cnt as f64) / (n_pool as f64);

    pool.par_sort_unstable_by(f64::total_cmp);
    let goe_cdf = GoeCdfTable::new(d_active);

    let inv_n = 1.0 / (n_pool as f64);
    let (ks_gue, ks_goe) = pool
        .par_iter()
        .enumerate()
        .fold(
            || (0.0f64, 0.0f64),
            |(mg, mo), (i, &x)| {
                let f_lo = (i as f64) * inv_n;
                let f_hi = ((i + 1) as f64) * inv_n;
                let fg = f_gue_exact(x, d_active);
                let dg = (fg - f_lo).abs().max((f_hi - fg).abs());
                let fo = goe_cdf.eval(x);
                let do_ = (fo - f_lo).abs().max((f_hi - fo).abs());
                (mg.max(dg), mo.max(do_))
            },
        )
        .reduce(|| (0.0, 0.0), |(g1, o1), (g2, o2)| (g1.max(g2), o1.max(o2)));
    drop(pool);

    let histogram = if export_histogram {
        let bins: Vec<PtHistogramBin> = (0..PT_HIST_BINS)
            .map(|b| {
                let x_lo = (b as f64) * PT_HIST_DX;
                let x_hi = ((b + 1) as f64) * PT_HIST_DX;
                let x_mid = x_lo + 0.5 * PT_HIST_DX;
                PtHistogramBin {
                    bin_idx: b,
                    x_lo,
                    x_hi,
                    x_mid,
                    count: hist_counts[b],
                    pdf_emp: (hist_counts[b] as f64) / ((n_pool as f64) * PT_HIST_DX),
                    pdf_gue_exact: pdf_gue_exact(x_mid, d_active),
                    pdf_goe_exact: goe_cdf.pdf(x_mid),
                }
            })
            .collect();
        Some(bins)
    } else {
        None
    };

    let benchmarks = EigenBenchmarks {
        i2_gue_exact: 2.0,
        i2_goe_exact: 3.0 * (da_f + 1.0) / (da_f + 2.0),
        ipr_raw_gue_pred: 2.0 * b_f * p2_sum / (da_f * (da_f + 1.0)),
        ipr_raw_goe_pred: 3.0 * b_f * p2_sum / (da_f * (da_f + 2.0)),
        i3_gue_exact: 6.0,
        i3_goe_exact: 15.0 * (da_f + 1.0) / (da_f + 4.0),
        ds_gue_exact: ds_gue_exact(d_active),
        ds_goe_exact: ds_goe_exact(d_active),
        f_nodal_gue_exact: f_gue_exact(PT_NODAL_THRESHOLD, d_active),
        f_nodal_goe_exact: goe_cdf.eval(PT_NODAL_THRESHOLD),
        f_tail_gue_exact: 1.0 - f_gue_exact(PT_TAIL_THRESHOLD, d_active),
        f_tail_goe_exact: 1.0 - goe_cdf.eval(PT_TAIL_THRESHOLD),
        q_t_gue_exact: 2.0 * tr_pa_pa_conj / (da_f * (da_f + 1.0)),
        q_t_goe_exact: 1.0,
    };

    EigenVectorStats {
        dim_b,
        d_active,
        null_kernel_count,
        i_start,
        i_end,
        k_ev,
        active_trace_err,
        min_p_u,
        p2_sum,
        p3_sum,
        s_geom,
        tr_pa_pa_conj,
        ipr_raw_mean,
        ipr_raw_se_jack,
        i2_tilde_mean,
        i2_tilde_se_jack,
        i2_tilde_inband_mean,
        i2_tilde_inband_se_jack,
        k_ev_inband,
        i3_tilde_mean,
        i3_tilde_se_jack,
        ds_tilde_mean,
        ds_tilde_se_jack,
        n_pool,
        pool_x_mean,
        f_nodal,
        f_tail,
        ks_gue,
        ks_goe,
        q_t_mean,
        q_t_se_jack,
        benchmarks,
        histogram,
    }
}

/// Metric E5: Eigensolver-free exterior bath propagator Born test on complex columns X_bdry (M x |dR|).
pub fn compute_bath_stats_c64(x_bdry: MatRef<'_, c64>) -> BathColumnStats {
    let m_ext = x_bdry.nrows();
    let b_len = x_bdry.ncols();
    let mf = m_ext as f64;

    let mut i2_cols = Vec::with_capacity(b_len);
    let mut qt_cols = Vec::with_capacity(b_len);
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;

    for bi in 0..b_len {
        let mut norm2 = 0.0f64;
        for e in 0..m_ext {
            let z = x_bdry[(e, bi)];
            norm2 += z.re * z.re + z.im * z.im;
        }
        assert!(norm2 > 0.0, "Zero bath column bi={bi}");
        let inv_norm2 = 1.0 / norm2;
        let mut m4 = 0.0f64;
        let mut qt_re = 0.0f64;
        let mut qt_im = 0.0f64;
        for e in 0..m_ext {
            let z = x_bdry[(e, bi)];
            let w = (z.re * z.re + z.im * z.im) * inv_norm2;
            m4 += w * w;
            let x = mf * w;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
            qt_re += (z.re * z.re - z.im * z.im) * inv_norm2;
            qt_im += (2.0 * z.re * z.im) * inv_norm2;
        }
        i2_cols.push(mf * m4);
        qt_cols.push(qt_re * qt_re + qt_im * qt_im);
    }

    let (bath_i2_mean, bath_i2_se_jack) = mean_and_jack(&i2_cols);
    let (bath_q_t_mean, bath_q_t_se_jack) = mean_and_jack(&qt_cols);
    let total_entries = (b_len * m_ext) as f64;
    let goe_cdf = GoeCdfTable::new(m_ext);

    BathColumnStats {
        m_ext,
        boundary_dr: b_len,
        bath_i2_mean,
        bath_i2_se_jack,
        bath_i2_gue_bench: 2.0 * mf / (mf + 1.0),
        bath_i2_goe_bench: 3.0 * mf / (mf + 2.0),
        bath_q_t_mean,
        bath_q_t_se_jack,
        bath_q_t_gue_bench: 2.0 / (mf + 1.0),
        bath_q_t_goe_bench: 1.0,
        bath_f_nodal: (nodal_cnt as f64) / total_entries,
        bath_f_tail: (tail_cnt as f64) / total_entries,
        bath_f_nodal_gue_bench: f_gue_exact(PT_NODAL_THRESHOLD, m_ext),
        bath_f_nodal_goe_bench: goe_cdf.eval(PT_NODAL_THRESHOLD),
    }
}

/// Metric E5: Eigensolver-free exterior bath propagator Born test on real columns X_bdry (M x |dR|).
pub fn compute_bath_stats_f64(x_bdry: MatRef<'_, f64>) -> BathColumnStats {
    let m_ext = x_bdry.nrows();
    let b_len = x_bdry.ncols();
    let mf = m_ext as f64;

    let mut i2_cols = Vec::with_capacity(b_len);
    let mut qt_cols = Vec::with_capacity(b_len);
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;

    for bi in 0..b_len {
        let mut norm2 = 0.0f64;
        for e in 0..m_ext {
            let v = x_bdry[(e, bi)];
            norm2 += v * v;
        }
        assert!(norm2 > 0.0, "Zero real bath column bi={bi}");
        let inv_norm2 = 1.0 / norm2;
        let mut m4 = 0.0f64;
        for e in 0..m_ext {
            let v = x_bdry[(e, bi)];
            let w = (v * v) * inv_norm2;
            m4 += w * w;
            let x = mf * w;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
        }
        i2_cols.push(mf * m4);
        qt_cols.push(1.0);
    }

    let (bath_i2_mean, bath_i2_se_jack) = mean_and_jack(&i2_cols);
    let (bath_q_t_mean, bath_q_t_se_jack) = mean_and_jack(&qt_cols);
    let total_entries = (b_len * m_ext) as f64;
    let goe_cdf = GoeCdfTable::new(m_ext);

    BathColumnStats {
        m_ext,
        boundary_dr: b_len,
        bath_i2_mean,
        bath_i2_se_jack,
        bath_i2_gue_bench: 2.0 * mf / (mf + 1.0),
        bath_i2_goe_bench: 3.0 * mf / (mf + 2.0),
        bath_q_t_mean,
        bath_q_t_se_jack,
        bath_q_t_gue_bench: 2.0 / (mf + 1.0),
        bath_q_t_goe_bench: 1.0,
        bath_f_nodal: (nodal_cnt as f64) / total_entries,
        bath_f_tail: (tail_cnt as f64) / total_entries,
        bath_f_nodal_gue_bench: f_gue_exact(PT_NODAL_THRESHOLD, m_ext),
        bath_f_nodal_goe_bench: goe_cdf.eval(PT_NODAL_THRESHOLD),
    }
}

/// Dispatch Schur fold + E5 bath + full EVD on Sigma_dR and H_eff using the unified refined solver.
pub fn schur_fold_full_evd(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
    match scheme {
        WeightScheme::Chiral => {
            let mut bath_opt: Option<BathColumnStats> = None;
            let mut hook = |x: MatRef<'_, c64>| {
                bath_opt = Some(compute_bath_stats_c64(x));
            };
            let f = schur_fold_matrices_c64(neighbors, cut, scheme, E0_SHIFT, true, Some(&mut hook));
            let bath_stats = bath_opt.expect("on_x_bdry hook did not run");
            let sigma_dr = f.sigma_dr;
            let h_eff = f.h_eff.expect("H_eff matrix missing");

            let t_sig = Instant::now();
            let evd_sig = sigma_dr
                .self_adjoint_eigen(Side::Lower)
                .expect("Full Hermitian EVD failed for Sigma_dR");
            let sig_evals_raw: Vec<f64> = evd_sig.S().column_vector().iter().map(|z| z.re).collect();
            let (sigma_evd_recon_res, sigma_evd_ortho_err) =
                verify_evd_c64(sigma_dr.as_ref(), evd_sig.U(), &sig_evals_raw);
            drop(sigma_dr);
            let sigma_stats = compute_eigenvector_stats_c64(
                &sig_evals_raw,
                evd_sig.U(),
                true,
                false,
                export_sigma_hist,
            );
            drop(evd_sig);
            let mut sigma_eigenvalues = sig_evals_raw;
            sigma_eigenvalues.sort_by(f64::total_cmp);
            let sigma_evd_seconds = t_sig.elapsed().as_secs_f64();

            let t_heff = Instant::now();
            let evd_heff = h_eff
                .self_adjoint_eigen(Side::Lower)
                .expect("Full Hermitian EVD failed for H_eff");
            let heff_evals_raw: Vec<f64> = evd_heff.S().column_vector().iter().map(|z| z.re).collect();
            let (heff_evd_recon_res, heff_evd_ortho_err) =
                verify_evd_c64(h_eff.as_ref(), evd_heff.U(), &heff_evals_raw);
            drop(h_eff);
            let heff_stats = compute_eigenvector_stats_c64(
                &heff_evals_raw,
                evd_heff.U(),
                false,
                true,
                false,
            );
            drop(evd_heff);
            let mut heff_eigenvalues = heff_evals_raw;
            heff_eigenvalues.sort_by(f64::total_cmp);
            let heff_evd_seconds = t_heff.elapsed().as_secs_f64();

            Round3FoldOutput {
                m: f.m,
                boundary_size: f.boundary_size,
                cut_edge_count: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                sigma_pre_sym_max_asym: f.sigma_pre_sym_max_asym,
                heff_pre_sym_max_asym: f.heff_pre_sym_max_asym.unwrap(),
                sigma_evd_recon_res,
                sigma_evd_ortho_err,
                heff_evd_recon_res,
                heff_evd_ortho_err,
                sigma_eigenvalues,
                heff_eigenvalues,
                sigma_stats,
                heff_stats,
                bath_stats,
                factor_solve_seconds: f.factor_solve_seconds,
                sigma_evd_seconds,
                heff_evd_seconds,
            }
        }
        WeightScheme::Real => {
            let mut bath_opt: Option<BathColumnStats> = None;
            let mut hook = |x: MatRef<'_, f64>| {
                bath_opt = Some(compute_bath_stats_f64(x));
            };
            let f = schur_fold_matrices_f64(neighbors, cut, E0_SHIFT, true, Some(&mut hook));
            let bath_stats = bath_opt.expect("on_x_bdry hook did not run");
            let sigma_dr = f.sigma_dr;
            let h_eff = f.h_eff.expect("H_eff matrix missing");

            let t_sig = Instant::now();
            let evd_sig = sigma_dr
                .self_adjoint_eigen(Side::Lower)
                .expect("Full symmetric EVD failed for Sigma_dR");
            let sig_evals_raw: Vec<f64> = evd_sig.S().column_vector().iter().copied().collect();
            let (sigma_evd_recon_res, sigma_evd_ortho_err) =
                verify_evd_f64(sigma_dr.as_ref(), evd_sig.U(), &sig_evals_raw);
            drop(sigma_dr);
            let sigma_stats = compute_eigenvector_stats_f64(
                &sig_evals_raw,
                evd_sig.U(),
                true,
                false,
                export_sigma_hist,
            );
            drop(evd_sig);
            let mut sigma_eigenvalues = sig_evals_raw;
            sigma_eigenvalues.sort_by(f64::total_cmp);
            let sigma_evd_seconds = t_sig.elapsed().as_secs_f64();

            let t_heff = Instant::now();
            let evd_heff = h_eff
                .self_adjoint_eigen(Side::Lower)
                .expect("Full symmetric EVD failed for H_eff");
            let heff_evals_raw: Vec<f64> = evd_heff.S().column_vector().iter().copied().collect();
            let (heff_evd_recon_res, heff_evd_ortho_err) =
                verify_evd_f64(h_eff.as_ref(), evd_heff.U(), &heff_evals_raw);
            drop(h_eff);
            let heff_stats = compute_eigenvector_stats_f64(
                &heff_evals_raw,
                evd_heff.U(),
                false,
                true,
                false,
            );
            drop(evd_heff);
            let mut heff_eigenvalues = heff_evals_raw;
            heff_eigenvalues.sort_by(f64::total_cmp);
            let heff_evd_seconds = t_heff.elapsed().as_secs_f64();

            Round3FoldOutput {
                m: f.m,
                boundary_size: f.boundary_size,
                cut_edge_count: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                sigma_pre_sym_max_asym: f.sigma_pre_sym_max_asym,
                heff_pre_sym_max_asym: f.heff_pre_sym_max_asym.unwrap(),
                sigma_evd_recon_res,
                sigma_evd_ortho_err,
                heff_evd_recon_res,
                heff_evd_ortho_err,
                sigma_eigenvalues,
                heff_eigenvalues,
                sigma_stats,
                heff_stats,
                bath_stats,
                factor_solve_seconds: f.factor_solve_seconds,
                sigma_evd_seconds,
                heff_evd_seconds,
            }
        }
    }
}
