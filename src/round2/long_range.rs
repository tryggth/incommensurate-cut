use incommensurate_cut_experiment::stats::{
    bulk_slice_indices, R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use serde::Serialize;

/// Euler-Mascheroni constant gamma_E.
pub const GAMMA_E: f64 = 0.5772156649015329;

/// Frozen scale range for W_theta(k) evaluation: k in 1..=12.
pub const W_K_MAX: usize = 12;

/// Frozen universal OLS fit range for slope_W: k in 2..=10.
pub const W_FIT_K_MIN: usize = 2;
pub const W_FIT_K_MAX: usize = 10;

/// Frozen scale range for higher-order gap ratios <r^(k)>: k in 1..=8.
pub const RK_K_MAX: usize = 8;

/// Number of contiguous blocks for non-straddling delete-1-block jackknife.
pub const JACKKNIFE_BLOCKS: usize = 10;

/// Number of midpoint quadrature points on [0, 1] for benchmark integrals.
pub const QUAD_POINTS: usize = 10_000;

/// Exact theoretical W(k) benchmarks at integer scale k.
#[derive(Clone, Debug, Serialize)]
pub struct WBenchmarkPoint {
    pub k: usize,
    pub w_poi: f64,
    pub w_goe_asymp: f64,
    pub w_gue_asymp: f64,
}

/// Exact quadrature benchmarks for higher-order gap ratios <r^(k)>.
#[derive(Clone, Debug, Serialize)]
pub struct RkBenchmarkPoint {
    pub k: usize,
    pub r_poi: f64,
    pub r_tekur_goe: f64,
    pub r_tekur_gue: f64,
    pub r_large_n_goe: Option<f64>,
    pub r_large_n_gue: Option<f64>,
}

/// Measured W_theta(k) and W_raw(k) at scale k.
#[derive(Clone, Debug, Serialize)]
pub struct WScalePoint {
    pub k: usize,
    pub n_stencils: usize,
    pub w_theta: f64,
    pub se_jack_w_theta: f64,
    pub w_raw: f64,
    pub se_jack_w_raw: f64,
}

/// Measured higher-order non-overlapping gap ratio <r^(k)> on theta at scale k.
#[derive(Clone, Debug, Serialize)]
pub struct RkScalePoint {
    pub k: usize,
    pub n_stencils: usize,
    pub mean_r_theta: f64,
    pub se_jack_r_theta: f64,
    pub z_poi: Option<f64>,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
}

/// Full unfolding-free long-range spectral diagnostics for one spectrum.
#[derive(Clone, Debug, Serialize)]
pub struct LongRangeStats {
    pub d_total: usize,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub i_start: usize,
    pub i_end: usize,
    pub k_ev: usize,
    pub w_points: Vec<WScalePoint>,
    pub slope_w: f64,
    pub intercept_w: f64,
    pub r2_w: f64,
    pub se_jack_slope_w: f64,
    pub z_slope_goe: Option<f64>,
    pub z_slope_gue: Option<f64>,
    pub slope_w_raw: f64,
    pub intercept_w_raw: f64,
    pub r2_w_raw: f64,
    pub se_jack_slope_w_raw: f64,
    pub rk_points: Vec<RkScalePoint>,
}

/// Exact Poisson W_Poi(k) = 9 k^2 / (5 (3k + 1)) via Dirichlet(k, k, k).
#[inline]
pub fn w_poi_exact(k: usize) -> f64 {
    let kf = k as f64;
    (9.0 * kf * kf) / (5.0 * (3.0 * kf + 1.0))
}

/// Dyson-Mehta asymptotic GOE curve W_GOE_asymp(k).
#[inline]
pub fn w_goe_asymp(k: usize) -> f64 {
    let pi = std::f64::consts::PI;
    let c_diff = (3.0_f64.ln() - 6.0 * 2.0_f64.ln()) / 10.0;
    SIGMA2_SLOPE_GOE * ((2.0 * pi * (k as f64)).ln() + GAMMA_E + 1.0 - (pi * pi) / 8.0 + c_diff)
}

/// Dyson-Mehta asymptotic GUE curve W_GUE_asymp(k).
#[inline]
pub fn w_gue_asymp(k: usize) -> f64 {
    let pi = std::f64::consts::PI;
    let c_diff = (3.0_f64.ln() - 6.0 * 2.0_f64.ln()) / 10.0;
    SIGMA2_SLOPE_GUE * ((2.0 * pi * (k as f64)).ln() + GAMMA_E + 1.0 + c_diff)
}

/// Generate W(k) theoretical benchmark table for k in 1..=W_K_MAX.
pub fn w_benchmarks() -> Vec<WBenchmarkPoint> {
    (1..=W_K_MAX)
        .map(|k| WBenchmarkPoint {
            k,
            w_poi: w_poi_exact(k),
            w_goe_asymp: w_goe_asymp(k),
            w_gue_asymp: w_gue_asymp(k),
        })
        .collect()
}

/// Exact log-factorial ln(n!) for non-negative integer n.
fn ln_factorial(n: usize) -> f64 {
    let mut acc = 0.0f64;
    for j in 2..=n {
        acc += (j as f64).ln();
    }
    acc
}

/// Deterministic 10,000-point midpoint quadrature for Poisson <r^(k)>.
/// Integrates r * 2 * (Gamma(2k) / Gamma(k)^2) * r^(k-1) / (1 + r)^(2k) in log-space.
pub fn quad_r_poi(k: usize) -> f64 {
    assert!(k >= 1);
    let ln_norm = 2.0_f64.ln() + ln_factorial(2 * k - 1) - 2.0 * ln_factorial(k - 1);
    let dr = 1.0 / (QUAD_POINTS as f64);
    let mut num = 0.0f64;
    let mut den = 0.0f64;
    for i in 0..QUAD_POINTS {
        let r = ((i as f64) + 0.5) * dr;
        let ln_p = ln_norm + ((k - 1) as f64) * r.ln() - ((2 * k) as f64) * (1.0 + r).ln();
        let p = ln_p.exp();
        num += r * p * dr;
        den += p * dr;
    }
    assert!(
        (den - 1.0).abs() < 1e-6,
        "Poisson PDF normalization check failed at k={k}: integral={den}"
    );
    num
}

/// Deterministic 10,000-point midpoint quadrature for Tekur-Bhosale-Santhanam (PRB 98, 104305)
/// higher-order gap ratio benchmark <r^(k)>(beta) for beta in {1, 2}.
pub fn quad_r_tekur(k: usize, beta: usize) -> f64 {
    assert!(k >= 1 && (beta == 1 || beta == 2));
    let beta_p = (k * (k + 1) / 2) * beta + (k - 1);
    let bp = beta_p as f64;
    let c_shift = bp * 2.0_f64.ln() - (1.0 + 1.5 * bp) * 3.0_f64.ln();
    let dr = 1.0 / (QUAD_POINTS as f64);

    let mut num = 0.0f64;
    let mut den = 0.0f64;
    for i in 0..QUAD_POINTS {
        let r = ((i as f64) + 0.5) * dr;
        let ln_w = bp * (r + r * r).ln() - (1.0 + 1.5 * bp) * (1.0 + r + r * r).ln() - c_shift;
        let w = ln_w.exp();
        assert!(w.is_finite(), "Non-finite Tekur weight at k={k}, beta={beta}, r={r}");
        num += r * w;
        den += w;
    }
    let val = num / den;
    assert!(val.is_finite(), "Non-finite Tekur integral at k={k}, beta={beta}");
    val
}

/// Generate deterministic <r^(k)> benchmark table for k in 1..=RK_K_MAX.
pub fn rk_benchmarks() -> Vec<RkBenchmarkPoint> {
    (1..=RK_K_MAX)
        .map(|k| RkBenchmarkPoint {
            k,
            r_poi: if k == 1 { R_POISSON } else { quad_r_poi(k) },
            r_tekur_goe: quad_r_tekur(k, 1),
            r_tekur_gue: quad_r_tekur(k, 2),
            r_large_n_goe: if k == 1 { Some(R_GOE) } else { None },
            r_large_n_gue: if k == 1 { Some(R_GUE) } else { None },
        })
        .collect()
}

/// Ordinary least squares linear regression y = slope * x + intercept; returns (slope, intercept, r2).
fn ols_linear_fit(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    assert_eq!(xs.len(), ys.len());
    let n = xs.len() as f64;
    let x_bar = xs.iter().sum::<f64>() / n;
    let y_bar = ys.iter().sum::<f64>() / n;
    let mut s_xx = 0.0f64;
    let mut s_xy = 0.0f64;
    let mut s_yy = 0.0f64;
    for i in 0..xs.len() {
        let dx = xs[i] - x_bar;
        let dy = ys[i] - y_bar;
        s_xx += dx * dx;
        s_xy += dx * dy;
        s_yy += dy * dy;
    }
    let slope = s_xy / s_xx;
    let intercept = y_bar - slope * x_bar;
    let r2 = if s_yy > 0.0 {
        (s_xy * s_xy) / (s_xx * s_yy)
    } else {
        1.0
    };
    (slope, intercept, r2)
}

/// Standard delete-1-block jackknife SE from B leave-one-block-out estimates.
fn jackknife_se_from_loo(loo: &[f64]) -> f64 {
    let b = loo.len();
    assert!(b >= 2);
    let mean = loo.iter().sum::<f64>() / (b as f64);
    let sum_sq: f64 = loo
        .iter()
        .map(|&v| {
            let d = v - mean;
            d * d
        })
        .sum();
    (((b - 1) as f64 / (b as f64)) * sum_sq).sqrt()
}

/// Compute per-stencil eta^2 values for 3-block spacing variance at scale k on sorted `coords`.
fn stencil_eta_sq(coords: &[f64], k: usize) -> Vec<f64> {
    let k_ev = coords.len();
    assert!(k_ev > 3 * k, "Need K_ev > 3*k, got K_ev={k_ev}, k={k}");
    let n_stencils = k_ev - 3 * k;
    let mut out = Vec::with_capacity(n_stencils);
    for n in 0..n_stencils {
        let s1 = coords[n + k] - coords[n];
        let s2 = coords[n + 2 * k] - coords[n + k];
        let s3 = coords[n + 3 * k] - coords[n + 2 * k];
        let sum = s1 + s2 + s3;
        let eta = if sum < 1e-15 {
            0.0
        } else {
            (s3 - 2.0 * s2 + s1) / (sum / 3.0)
        };
        out.push(eta * eta);
    }
    out
}

/// Compute non-straddling leave-block-b-out mean of stencil values whose closed index span is [n, n + span].
/// Stencil n is kept iff (n + span < start_b) || (n >= end_b).
fn non_straddling_loo_means(stencil_vals: &[f64], k_ev: usize, span: usize) -> [f64; JACKKNIFE_BLOCKS] {
    let n_stencils = stencil_vals.len();
    assert_eq!(n_stencils + span, k_ev);

    // Prefix sums for O(1) range sum queries.
    let mut prefix = vec![0.0f64; n_stencils + 1];
    for i in 0..n_stencils {
        prefix[i + 1] = prefix[i] + stencil_vals[i];
    }

    let mut loo = [0.0f64; JACKKNIFE_BLOCKS];
    for b in 0..JACKKNIFE_BLOCKS {
        let start_b = (b * k_ev) / JACKKNIFE_BLOCKS;
        let end_b = ((b + 1) * k_ev) / JACKKNIFE_BLOCKS;

        // Left valid stencils: n + span < start_b => n < start_b.saturating_sub(span)
        let left_end = start_b.saturating_sub(span).min(n_stencils);
        // Right valid stencils: n >= end_b and n < n_stencils
        let right_start = end_b.min(n_stencils);

        let left_sum = prefix[left_end];
        let right_sum = prefix[n_stencils] - prefix[right_start];
        let count = left_end + (n_stencils - right_start);
        assert!(
            count > 0,
            "No non-straddling stencils remain for block {b} (K_ev={k_ev}, span={span})"
        );
        loo[b] = (left_sum + right_sum) / (count as f64);
    }
    loo
}

/// Compute full Round 2 unfolding-free long-range diagnostics (W_theta(k), slope_W, W_raw, <r^(k)>)
/// from a sorted eigenvalue array `evals`.
pub fn compute_long_range_stats(
    evals: &[f64],
    filter_null_kernel: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> LongRangeStats {
    let d_total = evals.len();
    assert!(d_total >= 4);
    assert!(
        evals.windows(2).all(|w| w[0] <= w[1]),
        "Eigenvalues must be sorted ascending"
    );

    let null_kernel_count = evals.iter().filter(|&&lam| lam.abs() < 1e-10).count();
    let active: Vec<f64> = if filter_null_kernel {
        evals
            .iter()
            .copied()
            .filter(|&lam| lam.abs() >= 1e-10)
            .collect()
    } else {
        evals.to_vec()
    };
    let d_active = active.len();
    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_lam = &active[i_start..=i_end];
    let k_ev = bulk_lam.len();

    // Parameter-free Cayley scattering phase map: theta_j = 2 * atan(lambda_j) in (-pi, pi).
    let theta: Vec<f64> = bulk_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();

    // ------------------------------------------------------------------
    // Metric L1: Curvature-immune 3-block spacing variance W_theta(k) & W_raw(k)
    // ------------------------------------------------------------------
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
        let eta_sq_raw = stencil_eta_sq(bulk_lam, k);
        let n_stencils = eta_sq_theta.len();

        let w_theta = scale * (eta_sq_theta.iter().sum::<f64>() / (n_stencils as f64));
        let w_raw = scale * (eta_sq_raw.iter().sum::<f64>() / (n_stencils as f64));

        let loo_theta_means = non_straddling_loo_means(&eta_sq_theta, k_ev, 3 * k);
        let loo_raw_means = non_straddling_loo_means(&eta_sq_raw, k_ev, 3 * k);
        let loo_w_theta: Vec<f64> = loo_theta_means.iter().map(|&m| scale * m).collect();
        let loo_w_raw: Vec<f64> = loo_raw_means.iter().map(|&m| scale * m).collect();

        let se_jack_w_theta = jackknife_se_from_loo(&loo_w_theta);
        let se_jack_w_raw = jackknife_se_from_loo(&loo_w_raw);

        w_points.push(WScalePoint {
            k,
            n_stencils,
            w_theta,
            se_jack_w_theta,
            w_raw,
            se_jack_w_raw,
        });

        if k >= W_FIT_K_MIN && k <= W_FIT_K_MAX {
            fit_ln_k.push((k as f64).ln());
            fit_w_theta.push(w_theta);
            fit_w_raw.push(w_raw);
            for b in 0..JACKKNIFE_BLOCKS {
                loo_fit_w_theta[b].push(loo_w_theta[b]);
                loo_fit_w_raw[b].push(loo_w_raw[b]);
            }
        }
    }

    let (slope_w, intercept_w, r2_w) = ols_linear_fit(&fit_ln_k, &fit_w_theta);
    let (slope_w_raw, intercept_w_raw, r2_w_raw) = ols_linear_fit(&fit_ln_k, &fit_w_raw);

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

    // ------------------------------------------------------------------
    // Metric L2: Higher-order non-overlapping gap ratios <r^(k)> on theta
    // ------------------------------------------------------------------
    let mut rk_points = Vec::with_capacity(RK_K_MAX);
    for k in 1..=RK_K_MAX {
        assert!(k_ev > 2 * k, "Need K_ev > 2*k, got K_ev={k_ev}, k={k}");
        let n_stencils = k_ev - 2 * k;
        let mut ratios = Vec::with_capacity(n_stencils);
        for n in 0..n_stencils {
            let s1 = theta[n + k] - theta[n];
            let s2 = theta[n + 2 * k] - theta[n + k];
            let mx = s1.max(s2);
            let mn = s1.min(s2);
            let r = if mx < 1e-15 { 0.0 } else { mn / mx };
            ratios.push(r);
        }
        let mean_r_theta = ratios.iter().sum::<f64>() / (n_stencils as f64);
        let loo_r = non_straddling_loo_means(&ratios, k_ev, 2 * k);
        let se_jack_r_theta = jackknife_se_from_loo(&loo_r);

        let bench = &rk_bench[k - 1];
        assert_eq!(bench.k, k);
        let ref_poi = bench.r_poi;
        // Exact large-N 0.5307 / 0.5996 for k = 1 Z-scores; Tekur scaling for k >= 2.
        let ref_goe = bench.r_large_n_goe.unwrap_or(bench.r_tekur_goe);
        let ref_gue = bench.r_large_n_gue.unwrap_or(bench.r_tekur_gue);

        let (z_poi, z_goe, z_gue) = if se_jack_r_theta > 1e-15 {
            (
                Some((mean_r_theta - ref_poi) / se_jack_r_theta),
                Some((mean_r_theta - ref_goe) / se_jack_r_theta),
                Some((mean_r_theta - ref_gue) / se_jack_r_theta),
            )
        } else {
            (None, None, None)
        };

        rk_points.push(RkScalePoint {
            k,
            n_stencils,
            mean_r_theta,
            se_jack_r_theta,
            z_poi,
            z_goe,
            z_gue,
        });
    }

    LongRangeStats {
        d_total,
        d_active,
        null_kernel_count,
        i_start,
        i_end,
        k_ev,
        w_points,
        slope_w,
        intercept_w,
        r2_w,
        se_jack_slope_w,
        z_slope_goe,
        z_slope_gue,
        slope_w_raw,
        intercept_w_raw,
        r2_w_raw,
        se_jack_slope_w_raw,
        rk_points,
    }
}
