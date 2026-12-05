use std::f64::consts::PI;

use faer::{c64, Mat};
use rayon::prelude::*;
use serde::Serialize;

use crate::conj3::eth::DEGEN_PHI_TOL;

/// Coarse spectral bins on (0, pi]: 60 uniform bins of width pi/60.
pub const KUBO_COARSE_BINS: usize = 60;

/// Fine low-frequency bins on (0, 0.35]: 35 uniform bins of width 0.01 (first 25 cover (0, 0.25]).
pub const KUBO_FINE35_BINS: usize = 35;
pub const KUBO_FINE25_BINS: usize = 25;
pub const KUBO_FINE_DW: f64 = 0.01;

/// Exact discrete Poisson-Lorentzian kernel P_r(phi) = (1 - r^2) / (1 - 2*r*cos(phi) + r^2).
#[inline]
pub fn poisson_kernel(r: f64, phi: f64) -> f64 {
    (1.0 - r * r) / (1.0 - 2.0 * r * phi.cos() + r * r)
}

/// Exact normalized Poisson-Lorentzian density (1 / (2*pi)) * P_r(phi) integrated over [lo, hi]
/// divided by (hi - lo), using the exact antiderivative (1/pi) * atan(((1+r)/(1-r)) * tan(phi/2)).
#[inline]
pub fn poisson_density_bin_avg(r: f64, lo: f64, hi: f64) -> f64 {
    let scale = (1.0 + r) / (1.0 - r);
    let cdf = |phi: f64| -> f64 {
        if phi <= 0.0 {
            0.0
        } else if phi >= PI {
            0.5
        } else {
            (scale * (0.5 * phi).tan()).atan() / PI
        }
    };
    (cdf(hi) - cdf(lo)) / (hi - lo)
}

/// Exact fast 2-GEMM evaluation of eigenbasis dynamical mode correlation:
///   S_eig(q, n) = |(1 / M_gc) * sum_{a, b} P[a, b] * exp(-i * n * (phi_a - phi_b))|
/// for all n = 0..=n_max simultaneously, where P[a, b] = |F_eig[a, b]|^2.
pub fn compute_s_eig_trajectory(p_mat: &Mat<f64>, phis: &[f64], n_max: usize) -> Vec<f64> {
    let dim = p_mat.nrows();
    assert_eq!(dim, p_mat.ncols());
    assert_eq!(dim, phis.len());
    let n_cols = n_max + 1;

    let mut w_re = Mat::<f64>::zeros(dim, n_cols);
    let mut w_im = Mat::<f64>::zeros(dim, n_cols);
    for n in 0..n_cols {
        let nf = n as f64;
        for b in 0..dim {
            let ang = nf * phis[b];
            w_re[(b, n)] = ang.cos();
            w_im[(b, n)] = ang.sin();
        }
    }

    let pw_re = p_mat * &w_re;
    let pw_im = p_mat * &w_im;
    let inv_m = 1.0 / (dim as f64);

    let mut out = Vec::with_capacity(n_cols);
    for n in 0..n_cols {
        // sum_a exp(-i n phi_a) * (pw_re[a, n] + i pw_im[a, n])
        // = sum_a (w_re[a, n] - i w_im[a, n]) * (pw_re[a, n] + i pw_im[a, n])
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        for a in 0..dim {
            let ca = w_re[(a, n)];
            let sa = w_im[(a, n)];
            let pr = pw_re[(a, n)];
            let pi_v = pw_im[(a, n)];
            re += ca * pr + sa * pi_v;
            im += ca * pi_v - sa * pr;
        }
        out.push((re * re + im * im).sqrt() * inv_m);
    }
    out
}

/// Exact Track A exponential decay OLS fit rule (mirroring `conj2::superop::compute_mode_decays`).
pub fn fit_exp_decay_track_a_rule(s_vals: &[f64]) -> (f64, f64, usize) {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for n in 5..s_vals.len().min(41) {
        if s_vals[n] > 0.05 {
            xs.push(n as f64);
            ys.push(s_vals[n].ln());
        } else {
            break;
        }
    }
    if xs.len() < 4 {
        xs.clear();
        ys.clear();
        for n in 1..s_vals.len().min(21) {
            if s_vals[n] > 0.02 {
                xs.push(n as f64);
                ys.push(s_vals[n].ln());
            } else {
                break;
            }
        }
    }
    if xs.len() < 2 {
        return (f64::NAN, f64::NAN, xs.len());
    }
    let nf = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / nf;
    let my = ys.iter().sum::<f64>() / nf;
    let mut sxx = 0.0f64;
    let mut sxy = 0.0f64;
    let mut syy = 0.0f64;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    let slope = if sxx > 1e-30 { sxy / sxx } else { 0.0 };
    let r2 = if sxx > 1e-30 && syy > 1e-30 {
        (sxy * sxy) / (sxx * syy)
    } else {
        1.0
    };
    (-slope, r2, xs.len())
}

/// Reference mode metrics loaded from frozen `results/conj2_round1_metrics.json`.
#[derive(Clone, Debug)]
pub struct TrackAModeRef {
    pub s_n10: f64,
    pub s_n20: f64,
    pub s_n40: f64,
    pub s_n60: f64,
    pub gamma_fit: f64,
    pub r2_exp_fit: f64,
    pub d_mode_eff: f64,
}

/// One frequency bin of the Kubo/ETH spectral function S_ETH(q, dphi).
#[derive(Clone, Debug, Serialize)]
pub struct KuboSpectralBin {
    pub grid_kind: String, // "coarse60" or "fine25"
    pub bin_idx: usize,
    pub dphi_lo: f64,
    pub dphi_hi: f64,
    pub dphi_mid: f64,
    pub s_eth: f64,
    pub s_poisson_fit: f64,
    pub s_track_a_pred: Option<f64>,
}

/// Complete Kubo / Poisson-Lorentzian spectral bridge report for a single Fourier mode F_q.
#[derive(Clone, Debug, Serialize)]
pub struct KuboModeReport {
    pub mode_label: String,
    pub q_int: [i32; 3],
    pub q_cont_sq: f64,
    pub q_eff_sq: f64,
    pub sum_rule_err: f64,
    pub integral_conservation_err: f64,
    pub static_inhomog_sq: f64,
    pub m_diag_f: f64,
    pub m_diag_conn: f64,
    pub m_inf_f: f64,
    pub m_inf_conn: f64,

    // Exact cross-check against Conjecture 2 Track A (when available)
    pub track_a_gamma: Option<f64>,
    pub track_a_d_eff: Option<f64>,
    pub max_s_eig_vs_track_a_err: Option<f64>,
    pub gamma_eig_vs_track_a_err: Option<f64>,
    pub z_hydro_track_a: Option<f64>,
    pub r2_track_a_pred: Option<f64>,

    // Independent 2-parameter Poisson-Lorentzian fit on [0.015, 0.35]
    pub gamma_eth: f64,
    pub z_fit_eth: f64,
    pub r2_eth_fit: f64,
    pub d_eth_eff: f64,
    pub rel_gamma_diff_vs_track_a: Option<f64>,
    pub e_thouless: f64,

    pub coarse_bins: Vec<KuboSpectralBin>,
    pub fine25_bins: Vec<KuboSpectralBin>,
}

/// Deterministic 2-parameter least-squares fit of Z * poisson_density_bin_avg(exp(-Gamma), lo, hi)
/// on fine bins k = 1..35 (dphi in [0.01, 0.35], centers 0.015..=0.345).
fn fit_poisson_lorentzian(fine35_s: &[f64]) -> (f64, f64, f64) {
    assert_eq!(fine35_s.len(), KUBO_FINE35_BINS);
    let ys = &fine35_s[1..KUBO_FINE35_BINS]; // 34 bins on [0.01, 0.35]
    let n = ys.len() as f64;
    let y_mean = ys.iter().sum::<f64>() / n;
    let sst = ys.iter().map(|&y| (y - y_mean).powi(2)).sum::<f64>();

    let eval_sse_and_z = |gamma: f64| -> (f64, f64) {
        let r = (-gamma).exp();
        let mut s_yp = 0.0f64;
        let mut s_pp = 0.0f64;
        let mut ps = [0.0f64; KUBO_FINE35_BINS - 1];
        for idx in 0..(KUBO_FINE35_BINS - 1) {
            let k = idx + 1;
            let lo = (k as f64) * KUBO_FINE_DW;
            let hi = ((k + 1) as f64) * KUBO_FINE_DW;
            let p = poisson_density_bin_avg(r, lo, hi);
            ps[idx] = p;
            s_yp += ys[idx] * p;
            s_pp += p * p;
        }
        let z = if s_pp > 1e-30 { (s_yp / s_pp).max(0.0) } else { 0.0 };
        let mut sse = 0.0f64;
        for idx in 0..(KUBO_FINE35_BINS - 1) {
            let d = ys[idx] - z * ps[idx];
            sse += d * d;
        }
        (sse, z)
    };

    // 500-point log-spaced global grid over [0.002, 2.0]
    let g_min = 0.002f64;
    let g_max = 2.0f64;
    let n_grid = 500usize;
    let ln_min = g_min.ln();
    let ln_max = g_max.ln();
    let mut best_i = 0usize;
    let mut best_sse = f64::INFINITY;
    for i in 0..=n_grid {
        let ln_g = ln_min + (ln_max - ln_min) * (i as f64) / (n_grid as f64);
        let g = ln_g.exp();
        let (sse, _) = eval_sse_and_z(g);
        if sse < best_sse {
            best_sse = sse;
            best_i = i;
        }
    }

    // Golden-section refinement in log(Gamma) around the global grid minimum.
    let i_lo = best_i.saturating_sub(2);
    let i_hi = (best_i + 2).min(n_grid);
    let mut a = ln_min + (ln_max - ln_min) * (i_lo as f64) / (n_grid as f64);
    let mut b = ln_min + (ln_max - ln_min) * (i_hi as f64) / (n_grid as f64);
    let inv_phi = 0.5 * (5.0_f64.sqrt() - 1.0);
    let mut c = b - inv_phi * (b - a);
    let mut d = a + inv_phi * (b - a);
    let mut fc = eval_sse_and_z(c.exp()).0;
    let mut fd = eval_sse_and_z(d.exp()).0;
    for _ in 0..80 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - inv_phi * (b - a);
            fc = eval_sse_and_z(c.exp()).0;
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + inv_phi * (b - a);
            fd = eval_sse_and_z(d.exp()).0;
        }
    }
    let gamma_opt = (0.5 * (a + b)).exp();
    let (sse_opt, z_opt) = eval_sse_and_z(gamma_opt);
    let r2 = if sst > 1e-30 { 1.0 - sse_opt / sst } else { 1.0 };
    (gamma_opt, z_opt, r2)
}

/// Evaluate Diagnostic 4 (Mazur plateau, exact Track A bridge, Kubo spectral function S_ETH(q, dphi),
/// parameter-free Track A prediction, and independent Poisson-Lorentzian fit) for one mode F_q.
#[allow(clippy::too_many_arguments)]
pub fn analyze_kubo_mode(
    p_mat: &Mat<f64>,
    phis: &[f64],
    f_diag: &[c64],
    mode_label: &str,
    q_int: [i32; 3],
    q_cont_sq: f64,
    q_eff_sq: f64,
    track_a_ref: Option<&TrackAModeRef>,
    compute_traj: bool,
) -> KuboModeReport {
    let dim = p_mat.nrows();
    assert_eq!(dim, p_mat.ncols());
    assert_eq!(dim, phis.len());
    assert_eq!(dim, f_diag.len());
    let dim_f = dim as f64;

    // Static cut-inhomogeneity squared |(1/M) Tr(F_q)|^2.
    let mut tr_re = 0.0f64;
    let mut tr_im = 0.0f64;
    for &z in f_diag {
        tr_re += z.re;
        tr_im += z.im;
    }
    tr_re /= dim_f;
    tr_im /= dim_f;
    let static_inhomog_sq = tr_re * tr_re + tr_im * tr_im;

    let dw_coarse = PI / (KUBO_COARSE_BINS as f64);
    let fine35_max = (KUBO_FINE35_BINS as f64) * KUBO_FINE_DW;

    // Parallel scan over all (a, b) accumulating Parseval sum, M_diag, M_inf, coarse60, and fine35 bins.
    #[derive(Clone)]
    struct BinAcc {
        total_sq: f64,
        diag_sq: f64,
        inf_sq: f64,
        coarse: [f64; KUBO_COARSE_BINS],
        fine35: [f64; KUBO_FINE35_BINS],
    }
    impl BinAcc {
        fn zero() -> Self {
            Self {
                total_sq: 0.0,
                diag_sq: 0.0,
                inf_sq: 0.0,
                coarse: [0.0; KUBO_COARSE_BINS],
                fine35: [0.0; KUBO_FINE35_BINS],
            }
        }
        fn merge(mut self, other: Self) -> Self {
            self.total_sq += other.total_sq;
            self.diag_sq += other.diag_sq;
            self.inf_sq += other.inf_sq;
            for i in 0..KUBO_COARSE_BINS {
                self.coarse[i] += other.coarse[i];
            }
            for i in 0..KUBO_FINE35_BINS {
                self.fine35[i] += other.fine35[i];
            }
            self
        }
    }

    // Deterministic fixed-chunk parallel scan + ordered sequential merge (zero thread-order ULP jitter).
    const N_CHUNKS: usize = 64;
    let chunk_accs: Vec<BinAcc> = (0..N_CHUNKS)
        .into_par_iter()
        .map(|cid| {
            let mut loc = BinAcc::zero();
            let a_lo = (cid * dim) / N_CHUNKS;
            let a_hi = ((cid + 1) * dim) / N_CHUNKS;
            for a in a_lo..a_hi {
                let phi_a = phis[a];
                loc.diag_sq += p_mat[(a, a)];
                for b in 0..dim {
                    let v2 = p_mat[(a, b)];
                    loc.total_sq += v2;
                    let mut diff = phi_a - phis[b];
                    if diff > PI {
                        diff -= 2.0 * PI;
                    } else if diff <= -PI {
                        diff += 2.0 * PI;
                    }
                    let dphi = diff.abs();
                    if dphi < DEGEN_PHI_TOL {
                        loc.inf_sq += v2;
                    } else {
                        let c_idx = ((dphi / dw_coarse).floor() as usize).min(KUBO_COARSE_BINS - 1);
                        loc.coarse[c_idx] += v2;
                        if dphi <= fine35_max {
                            let f_idx = ((dphi / KUBO_FINE_DW).floor() as usize)
                                .min(KUBO_FINE35_BINS - 1);
                            loc.fine35[f_idx] += v2;
                        }
                    }
                }
            }
            loc
        })
        .collect();
    let mut acc = BinAcc::zero();
    for c_acc in chunk_accs {
        acc = acc.merge(c_acc);
    }

    let sum_rule_err = (acc.total_sq / dim_f - 1.0).abs();
    assert!(
        sum_rule_err < 1e-11,
        "Fourier mode {mode_label} sum rule failed: err={sum_rule_err:e}"
    );
    let m_diag_f = acc.diag_sq / dim_f;
    let m_inf_f = acc.inf_sq / dim_f;
    let m_diag_conn = m_diag_f - static_inhomog_sq;
    let m_inf_conn = m_inf_f - static_inhomog_sq;

    let mut coarse_s = [0.0f64; KUBO_COARSE_BINS];
    let mut coarse_int = 0.0f64;
    for k in 0..KUBO_COARSE_BINS {
        coarse_s[k] = acc.coarse[k] / (2.0 * dim_f * dw_coarse);
        coarse_int += 2.0 * coarse_s[k] * dw_coarse;
    }
    let integral_conservation_err = ((m_inf_f + coarse_int) - 1.0).abs();
    assert!(
        integral_conservation_err < 1e-11,
        "Spectral integral conservation failed on {mode_label}: err={integral_conservation_err:e}"
    );

    let mut fine35_s = [0.0f64; KUBO_FINE35_BINS];
    for k in 0..KUBO_FINE35_BINS {
        fine35_s[k] = acc.fine35[k] / (2.0 * dim_f * KUBO_FINE_DW);
    }

    // Exact cross-check against frozen Conjecture 2 Track A S(q, n) & Gamma_TrackA.
    let (max_s_eig_vs_track_a_err, gamma_eig_vs_track_a_err) =
        if compute_traj {
            let s_traj = compute_s_eig_trajectory(p_mat, phis, 60);
            if let Some(ta) = track_a_ref {
                let e10 = (s_traj[10] - ta.s_n10).abs();
                let e20 = (s_traj[20] - ta.s_n20).abs();
                let e40 = (s_traj[40] - ta.s_n40).abs();
                let e60 = (s_traj[60] - ta.s_n60).abs();
                let max_s_err = e10.max(e20).max(e40).max(e60);
                let (g_eig, _, _) = fit_exp_decay_track_a_rule(&s_traj);
                let g_err = (g_eig - ta.gamma_fit).abs();
                assert!(
                    max_s_err < 1e-11,
                    "S_eig vs Track A mismatch on {mode_label}: max_err={max_s_err:e}"
                );
                (Some(max_s_err), Some(g_err))
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };

    // Parameter-free Track A prediction on (0, 0.35] (0 fitted width parameters; Z_hydro matches integral).
    let (z_hydro_track_a, r2_track_a_pred) = if let Some(ta) = track_a_ref {
        if ta.gamma_fit.is_finite() && ta.gamma_fit > 1e-6 {
            let r_ta = (-ta.gamma_fit).exp();
            let emp_int: f64 = fine35_s.iter().sum::<f64>() * KUBO_FINE_DW;
            let scale = (1.0 + r_ta) / (1.0 - r_ta);
            let model_int = (scale * (0.5 * fine35_max).tan()).atan() / PI;
            let z_h = emp_int / model_int;
            let y_mean = fine35_s.iter().sum::<f64>() / (KUBO_FINE35_BINS as f64);
            let mut sst = 0.0f64;
            let mut sse = 0.0f64;
            for k in 0..KUBO_FINE35_BINS {
                let lo = (k as f64) * KUBO_FINE_DW;
                let hi = ((k + 1) as f64) * KUBO_FINE_DW;
                let pred = z_h * poisson_density_bin_avg(r_ta, lo, hi);
                let d = fine35_s[k] - pred;
                sse += d * d;
                let dy = fine35_s[k] - y_mean;
                sst += dy * dy;
            }
            let r2 = if sst > 1e-30 { 1.0 - sse / sst } else { 1.0 };
            (Some(z_h), Some(r2))
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    // Independent 2-parameter Poisson-Lorentzian fit (Z_fit, Gamma_ETH) on [0.015, 0.35].
    let (gamma_eth, z_fit_eth, r2_eth_fit) = fit_poisson_lorentzian(&fine35_s);
    let r_fit = (-gamma_eth).exp();
    let d_eth_eff = gamma_eth / q_eff_sq;
    let rel_gamma_diff_vs_track_a = track_a_ref.and_then(|ta| {
        if ta.gamma_fit.abs() > 1e-12 {
            Some((gamma_eth - ta.gamma_fit).abs() / ta.gamma_fit.abs())
        } else {
            None
        }
    });

    let coarse_bins: Vec<KuboSpectralBin> = (0..KUBO_COARSE_BINS)
        .map(|k| {
            let lo = (k as f64) * dw_coarse;
            let hi = ((k + 1) as f64) * dw_coarse;
            let pred_ta = match (track_a_ref, z_hydro_track_a) {
                (Some(ta), Some(zh)) => Some(zh * poisson_density_bin_avg((-ta.gamma_fit).exp(), lo, hi)),
                _ => None,
            };
            KuboSpectralBin {
                grid_kind: "coarse60".to_string(),
                bin_idx: k,
                dphi_lo: lo,
                dphi_hi: hi,
                dphi_mid: 0.5 * (lo + hi),
                s_eth: coarse_s[k],
                s_poisson_fit: z_fit_eth * poisson_density_bin_avg(r_fit, lo, hi),
                s_track_a_pred: pred_ta,
            }
        })
        .collect();

    let fine25_bins: Vec<KuboSpectralBin> = (0..KUBO_FINE25_BINS)
        .map(|k| {
            let lo = (k as f64) * KUBO_FINE_DW;
            let hi = ((k + 1) as f64) * KUBO_FINE_DW;
            let pred_ta = match (track_a_ref, z_hydro_track_a) {
                (Some(ta), Some(zh)) => Some(zh * poisson_density_bin_avg((-ta.gamma_fit).exp(), lo, hi)),
                _ => None,
            };
            KuboSpectralBin {
                grid_kind: "fine25".to_string(),
                bin_idx: k,
                dphi_lo: lo,
                dphi_hi: hi,
                dphi_mid: 0.5 * (lo + hi),
                s_eth: fine35_s[k],
                s_poisson_fit: z_fit_eth * poisson_density_bin_avg(r_fit, lo, hi),
                s_track_a_pred: pred_ta,
            }
        })
        .collect();

    KuboModeReport {
        mode_label: mode_label.to_string(),
        q_int,
        q_cont_sq,
        q_eff_sq,
        sum_rule_err,
        integral_conservation_err,
        static_inhomog_sq,
        m_diag_f,
        m_diag_conn,
        m_inf_f,
        m_inf_conn,
        track_a_gamma: track_a_ref.map(|t| t.gamma_fit),
        track_a_d_eff: track_a_ref.map(|t| t.d_mode_eff),
        max_s_eig_vs_track_a_err,
        gamma_eig_vs_track_a_err,
        z_hydro_track_a,
        r2_track_a_pred,
        gamma_eth,
        z_fit_eth,
        r2_eth_fit,
        d_eth_eff,
        rel_gamma_diff_vs_track_a,
        e_thouless: gamma_eth,
        coarse_bins,
        fine25_bins,
    }
}
