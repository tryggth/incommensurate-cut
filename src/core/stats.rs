use faer::linalg::solvers::SolveLstsq;
use faer::Mat;
use serde::Serialize;

/// Exact asymptotic large-N RMT benchmark for Poisson: 2 * ln(2) - 1 = 0.38629436...
pub const R_POISSON: f64 = 2.0 * std::f64::consts::LN_2 - 1.0;

/// Asymptotic large-N RMT benchmark for GOE (Atas et al., PRL 110, 084101).
pub const R_GOE: f64 = 0.5307;

/// Asymptotic large-N RMT benchmark for GUE (Atas et al., PRL 110, 084101).
pub const R_GUE: f64 = 0.5996;

/// Asymptotic large-L number variance logarithmic slope for GOE: 2 / pi^2.
pub const SIGMA2_SLOPE_GOE: f64 = 2.0 / (std::f64::consts::PI * std::f64::consts::PI);

/// Asymptotic large-L number variance logarithmic slope for GUE: 1 / pi^2.
pub const SIGMA2_SLOPE_GUE: f64 = 1.0 / (std::f64::consts::PI * std::f64::consts::PI);

/// Number of contiguous blocks for delete-1-block jackknife standard error.
pub const JACKKNIFE_BLOCKS: usize = 10;

/// Number of evenly spaced window centers for number variance Sigma^2(L).
pub const NUM_VAR_CENTERS: usize = 500;

/// Primary unfolding-free consecutive gap ratio statistics.
#[derive(Clone, Debug, Serialize)]
pub struct GapRatioStats {
    pub d_total: usize,
    pub d_active: usize,
    pub null_kernel_count: usize,
    /// Degeneracy fraction on the active spectrum (`d_active - 1` spacings after null filtering).
    pub degeneracy_fraction: f64,
    /// Unfiltered degeneracy fraction across all `d_total - 1` spacings (includes structural null kernel).
    pub raw_degeneracy_fraction: f64,
    pub i_start: usize,
    pub i_end: usize,
    pub k_ev: usize,
    pub k_ratios: usize,
    pub mean_r: f64,
    pub se_iid: f64,
    pub se_jack: f64,
    pub z_poi: Option<f64>,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
}

/// One point (L, Sigma^2(L)) on the long-range number variance curve.
#[derive(Clone, Debug, Serialize)]
pub struct NumberVariancePoint {
    pub l: f64,
    pub mean_n: f64,
    pub sigma2: f64,
}

/// Secondary long-range number variance diagnostics via degree-5 OLS unfolding.
#[derive(Clone, Debug, Serialize)]
pub struct NumberVarianceStats {
    pub k_ev: usize,
    pub poly_degree: usize,
    pub unfolding_monotonic: bool,
    pub unfolding_max_abs_dev: f64,
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub points: Vec<NumberVariancePoint>,
}

/// Extract the middle 70% bulk slice `[floor(0.15 * D_act) ..= ceil(0.85 * D_act).min(D_act - 1)]` (0-based inclusive).
pub fn bulk_slice_indices(d_act: usize) -> (usize, usize) {
    assert!(d_act >= 4, "Need at least 4 active eigenvalues, got {d_act}");
    let i_start = (0.15 * (d_act as f64)).floor() as usize;
    let i_end = ((0.85 * (d_act as f64)).ceil() as usize).min(d_act - 1);
    assert!(
        i_end >= i_start + 2,
        "Bulk slice too small: i_start={i_start}, i_end={i_end}, d_act={d_act}"
    );
    (i_start, i_end)
}

/// Unified ordinary least squares linear regression `y = slope * x + intercept`, returning `(slope, intercept, r2)`.
pub fn ols_linear_fit(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    let n = xs.len();
    assert_eq!(n, ys.len(), "OLS input length mismatch");
    if n < 2 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let nf = n as f64;
    let x_bar = xs.iter().sum::<f64>() / nf;
    let y_bar = ys.iter().sum::<f64>() / nf;
    let mut s_xx = 0.0f64;
    let mut s_xy = 0.0f64;
    let mut s_yy = 0.0f64;
    for i in 0..n {
        let dx = xs[i] - x_bar;
        let dy = ys[i] - y_bar;
        s_xx += dx * dx;
        s_xy += dx * dy;
        s_yy += dy * dy;
    }
    if s_xx <= 1e-30 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let slope = s_xy / s_xx;
    let intercept = y_bar - slope * x_bar;
    let r2 = if s_yy > 1e-30 {
        ((s_xy * s_xy) / (s_xx * s_yy)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    (slope, intercept, r2)
}

/// Standard delete-1-block jackknife SE from `B` leave-one-block-out estimates.
pub fn jackknife_se_from_loo(loo: &[f64]) -> f64 {
    let b = loo.len();
    assert!(b >= 2, "Need at least 2 jackknife blocks, got {b}");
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

/// Compute non-straddling leave-block-b-out means of stencil values whose closed eigenvalue
/// index span is `[n, n + span]`. Stencil `n` is retained iff `(n + span < start_b) || (n >= end_b)`.
pub fn non_straddling_loo_means(
    stencil_vals: &[f64],
    k_ev: usize,
    span: usize,
) -> [f64; JACKKNIFE_BLOCKS] {
    let n_stencils = stencil_vals.len();
    assert_eq!(
        n_stencils + span,
        k_ev,
        "Stencil count + span must equal k_ev ({n_stencils} + {span} != {k_ev})"
    );

    let mut prefix = vec![0.0f64; n_stencils + 1];
    for i in 0..n_stencils {
        prefix[i + 1] = prefix[i] + stencil_vals[i];
    }

    let mut loo = [0.0f64; JACKKNIFE_BLOCKS];
    for b in 0..JACKKNIFE_BLOCKS {
        let start_b = (b * k_ev) / JACKKNIFE_BLOCKS;
        let end_b = ((b + 1) * k_ev) / JACKKNIFE_BLOCKS;
        let left_end = start_b.saturating_sub(span).min(n_stencils);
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

/// Delete-1-block jackknife standard error across `num_blocks` contiguous equal-sized blocks
/// for independent single-state values (`span = 0`).
pub fn jackknife_se_contiguous(values: &[f64], num_blocks: usize) -> f64 {
    let k = values.len();
    assert!(
        k >= num_blocks && num_blocks >= 2,
        "Need k >= num_blocks >= 2, got k={k}, num_blocks={num_blocks}"
    );
    let total_sum: f64 = values.iter().sum();
    let mut leave_one_out = Vec::with_capacity(num_blocks);

    for b in 0..num_blocks {
        let start = (b * k) / num_blocks;
        let end = ((b + 1) * k) / num_blocks;
        let block_len = end - start;
        let block_sum: f64 = values[start..end].iter().sum();
        let theta_minus_b = (total_sum - block_sum) / ((k - block_len) as f64);
        leave_one_out.push(theta_minus_b);
    }
    jackknife_se_from_loo(&leave_one_out)
}

/// Compute consecutive gap ratios `r_n` on a sorted slice (no secondary trimming), returning
/// `(mean_r, se_jack_non_straddling)`.
pub fn compute_subband_gap_ratio_stats(sorted_evals: &[f64]) -> (f64, f64) {
    let k_ev = sorted_evals.len();
    assert!(k_ev >= 12, "Need at least 12 eigenvalues for subband <r> jackknife, got {k_ev}");
    let spacings: Vec<f64> = sorted_evals.windows(2).map(|w| w[1] - w[0]).collect();
    let k_ratios = spacings.len() - 1;
    let mut ratios = Vec::with_capacity(k_ratios);
    for n in 1..spacings.len() {
        let s_prev = spacings[n - 1];
        let s_curr = spacings[n];
        let mx = s_curr.max(s_prev);
        let mn = s_curr.min(s_prev);
        let r = if mx < 1e-12 { 0.0 } else { mn / mx };
        ratios.push(r);
    }
    let mean_r = ratios.iter().sum::<f64>() / (k_ratios as f64);
    let loo = non_straddling_loo_means(&ratios, k_ev, 2);
    let se_jack = jackknife_se_from_loo(&loo);
    (mean_r, se_jack)
}

/// Compute frozen unfolding-free consecutive gap ratio diagnostics and return
/// both the statistics struct and the exact bulk eigenvalue slice used.
pub fn compute_gap_ratio_stats(
    evals: &[f64],
    filter_null_kernel: bool,
) -> (GapRatioStats, Vec<f64>) {
    let d_total = evals.len();
    assert!(d_total >= 4, "Need at least 4 eigenvalues, got {d_total}");
    assert!(
        evals.windows(2).all(|w| w[0] <= w[1]),
        "Eigenvalues must be sorted in nondecreasing order"
    );

    // 1. Raw degeneracy fraction over all D - 1 unfiltered spacings (diagnostic).
    let raw_degen_count = evals
        .windows(2)
        .filter(|w| (w[1] - w[0]) < 1e-10)
        .count();
    let raw_degeneracy_fraction = (raw_degen_count as f64) / ((d_total - 1) as f64);

    // 2. Null kernel count |lambda_i| < 1e-10; filter ONLY when filter_null_kernel is true.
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

    // 3. Post-null-filter active degeneracy fraction over all D_act - 1 active spacings.
    let active_degen_count = active
        .windows(2)
        .filter(|w| (w[1] - w[0]) < 1e-10)
        .count();
    let degeneracy_fraction = if d_active >= 2 {
        (active_degen_count as f64) / ((d_active - 1) as f64)
    } else {
        0.0
    };

    // 4. Slice exact middle 70% bulk of active spectrum.
    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk = active[i_start..=i_end].to_vec();
    let k_ev = bulk.len();

    // 5. Compute consecutive spacings and gap ratios r_n.
    let spacings: Vec<f64> = bulk.windows(2).map(|w| w[1] - w[0]).collect();
    let k_ratios = spacings.len() - 1;
    let mut ratios = Vec::with_capacity(k_ratios);
    for n in 1..spacings.len() {
        let s_prev = spacings[n - 1];
        let s_curr = spacings[n];
        let mx = s_curr.max(s_prev);
        let mn = s_curr.min(s_prev);
        let r = if mx < 1e-12 { 0.0 } else { mn / mx };
        ratios.push(r);
    }

    // 6. Mean, naive SE_iid, non-straddling 10-block delete-1 jackknife SE_jack (span = 2), and Z-scores.
    let total_sum: f64 = ratios.iter().sum();
    let mean_r = total_sum / (k_ratios as f64);
    let var_r = ratios
        .iter()
        .map(|&r| {
            let d = r - mean_r;
            d * d
        })
        .sum::<f64>()
        / ((k_ratios - 1) as f64);
    let se_iid = var_r.sqrt() / (k_ratios as f64).sqrt();

    let se_jack = if k_ev >= JACKKNIFE_BLOCKS + 3 {
        let loo = non_straddling_loo_means(&ratios, k_ev, 2);
        jackknife_se_from_loo(&loo)
    } else {
        jackknife_se_contiguous(&ratios, JACKKNIFE_BLOCKS)
    };

    let (z_poi, z_goe, z_gue) = if se_jack > 1e-15 {
        (
            Some((mean_r - R_POISSON) / se_jack),
            Some((mean_r - R_GOE) / se_jack),
            Some((mean_r - R_GUE) / se_jack),
        )
    } else {
        (None, None, None)
    };

    let stats = GapRatioStats {
        d_total,
        d_active,
        null_kernel_count,
        degeneracy_fraction,
        raw_degeneracy_fraction,
        i_start,
        i_end,
        k_ev,
        k_ratios,
        mean_r,
        se_iid,
        se_jack,
        z_poi,
        z_goe,
        z_gue,
    };

    (stats, bulk)
}

/// Compute long-range number variance Sigma^2(L) and OLS log-slope d(Sigma^2)/d(ln L)
/// over L in {2.0, 2.5, ..., 12.0} using degree-5 OLS polynomial unfolding on `bulk`.
pub fn compute_number_variance(bulk: &[f64]) -> NumberVarianceStats {
    let k_ev = bulk.len();
    assert!(
        k_ev >= 20,
        "Need at least 20 bulk eigenvalues for number variance, got {k_ev}"
    );
    assert!(
        bulk.windows(2).all(|w| w[0] <= w[1]),
        "Bulk eigenvalues must be sorted ascending"
    );

    const DEG: usize = 5;
    const NCOLS: usize = DEG + 1;

    let lam_min = bulk[0];
    let lam_max = bulk[k_ev - 1];
    let mid = 0.5 * (lam_min + lam_max);
    let half_span = 0.5 * (lam_max - lam_min);
    assert!(half_span > 0.0, "Degenerate zero-span bulk spectrum");

    let mut design = Mat::<f64>::zeros(k_ev, NCOLS);
    let mut y_stair = Mat::<f64>::zeros(k_ev, 1);
    for j in 0..k_ev {
        let t = (bulk[j] - mid) / half_span;
        let mut p = 1.0f64;
        for deg in 0..NCOLS {
            design[(j, deg)] = p;
            p *= t;
        }
        y_stair[(j, 0)] = j as f64;
    }

    let coeffs_mat = design.qr().solve_lstsq(&y_stair);
    let mut coeffs = [0.0f64; NCOLS];
    for deg in 0..NCOLS {
        coeffs[deg] = coeffs_mat[(deg, 0)];
    }

    let mut u = Vec::with_capacity(k_ev);
    let mut unfolding_max_abs_dev = 0.0f64;
    for j in 0..k_ev {
        let t = (bulk[j] - mid) / half_span;
        let mut val = coeffs[DEG];
        for deg in (0..DEG).rev() {
            val = val * t + coeffs[deg];
        }
        let dev = (val - (j as f64)).abs();
        if dev > unfolding_max_abs_dev {
            unfolding_max_abs_dev = dev;
        }
        u.push(val);
    }

    let unfolding_monotonic = u.windows(2).all(|w| w[0] <= w[1]);
    let u_first = u[0];
    let u_last = u[k_ev - 1];

    let mut points = Vec::with_capacity(21);
    for idx in 0..=20 {
        let l = 2.0 + 0.5 * (idx as f64);
        let c_min = u_first + 0.5 * l;
        let c_max = u_last - 0.5 * l;
        assert!(
            c_max > c_min,
            "Unfolded bulk span [{u_first}, {u_last}] too short for window L={l}"
        );

        let mut counts = Vec::with_capacity(NUM_VAR_CENTERS);
        for m in 0..NUM_VAR_CENTERS {
            let c = c_min + (c_max - c_min) * (m as f64) / ((NUM_VAR_CENTERS - 1) as f64);
            let lo = c - 0.5 * l;
            let hi = c + 0.5 * l;
            let cnt = if unfolding_monotonic {
                let left = u.partition_point(|&val| val < lo);
                let right = u.partition_point(|&val| val <= hi);
                right - left
            } else {
                u.iter().filter(|&&val| val >= lo && val <= hi).count()
            };
            counts.push(cnt as f64);
        }

        let mean_n = counts.iter().sum::<f64>() / (NUM_VAR_CENTERS as f64);
        let sigma2 = counts
            .iter()
            .map(|&n_val| {
                let d = n_val - mean_n;
                d * d
            })
            .sum::<f64>()
            / ((NUM_VAR_CENTERS - 1) as f64);

        points.push(NumberVariancePoint { l, mean_n, sigma2 });
    }

    let xs: Vec<f64> = points.iter().map(|p| p.l.ln()).collect();
    let ys: Vec<f64> = points.iter().map(|p| p.sigma2).collect();
    let (slope, intercept, r_squared) = ols_linear_fit(&xs, &ys);

    NumberVarianceStats {
        k_ev,
        poly_degree: DEG,
        unfolding_monotonic,
        unfolding_max_abs_dev,
        slope,
        intercept,
        r_squared,
        points,
    }
}
