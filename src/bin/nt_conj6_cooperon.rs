use std::fs;
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::core::io::{csv_escape, fmt_opt_f64, write_timing_json};
use incommensurate_cut_experiment::core::stats::{
    bulk_slice_indices, R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use incommensurate_cut_experiment::nt_carry::cooperon::{
    evaluate_progression_slice_6b1, evaluate_single_character_run, evaluate_track6b2_for_model,
    mod5_qr_star_minus_nqr_contrast, CharSpec, PrimesMode, Track6A1Row, Track6B1SliceRow,
    Track6B2EquidistRow, COOPERON_E0, COOPERON_ETA,
};
use incommensurate_cut_experiment::part1_spectral::long_range::{w_goe_asymp, w_gue_asymp};
use serde::Serialize;

const TRACK6A2_HEIGHTS: [f64; 9] = [0.0, 0.05, 0.15, 0.35, 0.75, 1.5, 3.0, 6.0, 14.134725];

#[derive(Clone, Debug, Serialize)]
struct BenchmarksConj6 {
    e0_shift: f64,
    eta_pv: f64,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    w10_goe_asymp: f64,
    w10_gue_asymp: f64,
    slope_w_goe: f64,
    slope_w_gue: f64,
    i2_goe_asymp: f64,
    i2_gue_asymp: f64,
    r4_goe_asymp: f64,
    r4_gue_asymp: f64,
    sigma_eth_goe_asymp: f64,
    sigma_eth_gue_asymp: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Track6A2CharRow {
    m_interior: usize,
    t_height: f64,
    k_idx: usize,
    row: Track6A1Row,
}

#[derive(Clone, Debug, Serialize)]
struct Track6A2FamilyRow {
    m_interior: usize,
    t_height: f64,
    split_13_all: f64,
    split_13_bulk: f64,
    core_delta_mean_chi4: f64,
    r_chi0: f64,
    r_chi4: f64,
    r_chi2: f64,
    r_chi4bar: f64,
    i2_chi0: f64,
    i2_chi4: f64,
    i2_chi2: f64,
    i2_chi4bar: f64,
    sigma_eth_chi0: Option<f64>,
    sigma_eth_chi4: Option<f64>,
    sigma_eth_chi2: Option<f64>,
    sigma_eth_chi4bar: Option<f64>,
    r4_chi0: Option<f64>,
    r4_chi4: Option<f64>,
    r4_chi2: Option<f64>,
    r4_chi4bar: Option<f64>,
    cooperon_bias_i2: f64,
    cooperon_bias_sigma_eth: Option<f64>,
    cooperon_bias_mean_r: f64,
    cooperon_bias_r4: Option<f64>,
    cooperon_bias_d2_phi: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Track6A2CrossoverSummary {
    m_interior: usize,
    split_13_t0: f64,
    split_13_tmax: f64,
    t_c_split05: Option<f64>,
    t_c_r_chi2_rmt_mid: Option<f64>,
    t_c_i2_chi2_mid: Option<f64>,
    t_c_bias_i2_half: Option<f64>,
    bias_i2_t0: f64,
    bias_i2_tmax: f64,
    bias_sigma_eth_t0: Option<f64>,
    bias_sigma_eth_tmax: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
struct NtConj6Report {
    experiment_id: String,
    prng_count: usize,
    tuned_parameter_count: usize,
    benchmarks: BenchmarksConj6,
    track6a1: Vec<Track6A1Row>,
    track6a2_chars: Vec<Track6A2CharRow>,
    track6a2_family: Vec<Track6A2FamilyRow>,
    track6a2_crossover: Vec<Track6A2CrossoverSummary>,
    track6b1_slices: Vec<Track6B1SliceRow>,
    track6b2_equidist: Vec<Track6B2EquidistRow>,
}

#[derive(Clone, Debug, Serialize)]
struct Conj6TimingPayload {
    total_wall_secs: f64,
    track6a1_secs: f64,
    track6a2_secs: f64,
    track6b1_secs: f64,
    track6b2_secs: f64,
    peak_rss_mb: Option<f64>,
}

fn read_peak_rss_mb() -> Option<f64> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let kb_str = rest.trim().split_whitespace().next()?;
            let kb: f64 = kb_str.parse().ok()?;
            return Some(kb / 1024.0);
        }
    }
    None
}

fn active_bulk_mean_spacing(evals: &[f64]) -> (f64, usize, usize) {
    let active: Vec<f64> = evals
        .iter()
        .copied()
        .filter(|&x| x.abs() >= 1e-10)
        .collect();
    let (i_start, i_end) = bulk_slice_indices(active.len());
    let k_ev = i_end - i_start + 1;
    let delta = (active[i_end] - active[i_start]) / ((k_ev - 1) as f64);
    (delta, i_start, i_end)
}

fn linear_crossing(xs: &[f64], ys: &[f64], target: f64, falling: bool) -> Option<f64> {
    for w in 0..xs.len().saturating_sub(1) {
        let (x0, x1) = (xs[w], xs[w + 1]);
        let (y0, y1) = (ys[w], ys[w + 1]);
        if !y0.is_finite() || !y1.is_finite() {
            continue;
        }
        let hit = if falling {
            y0 >= target && y1 < target
        } else {
            y0 <= target && y1 > target
        };
        if hit && (y1 - y0).abs() > 1e-15 {
            let frac = (target - y0) / (y1 - y0);
            return Some(x0 + frac * (x1 - x0));
        }
    }
    None
}

fn write_track6a1_csv(path: &Path, rows: &[Track6A1Row]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "primes_mode,m_interior,n_total,char_label,modulus,family_order,is_real_char,d_boundary_r,d_mult_boundary_r,cut_edges,num_components_r,schur_rel_residual,evd_rel_residual,evd_ortho_err,d_active,null_kernel_count,degen_frac_filtered,degen_frac_raw,mean_r,se_r,z_goe,z_gue,w10_core,w10_core_se,slope_w_core,slope_w_core_se,i2_tilde_mean,i2_tilde_se,eth_r4_off,eth_ks_exp,eth_ks_chi2_1,eth_sigma_025,eth_sigma_025_se,cech_phi_norm_2,cech_d2_phi_norm_2,cech_f_exact,cech_f_coexact,d3_d_kubo_4d_6_12,d3_msd_4d_slope_6_12,d3_msd_lnx_slope_6_12,d3_msd_4d_n12,d3_p_ret_scaled_mean_6_12".to_string(),
    );
    for r in rows {
        let dk = r.d3_kubo.as_ref().map(|k| k.d_kubo_4d_6_12);
        let ms4 = r.d3_kubo.as_ref().map(|k| k.msd_4d_slope_6_12);
        let mlx = r.d3_kubo.as_ref().map(|k| k.msd_lnx_slope_6_12);
        let mn12 = r.d3_kubo.as_ref().map(|k| k.msd_4d_n12);
        let prt = r.d3_kubo.as_ref().map(|k| k.p_ret_scaled_mean_6_12);
        lines.push(format!(
            "{},{},{},{},{},{},{},{},{},{},{},{:.3e},{:.3e},{:.3e},{},{},{:.6},{:.6},{:.6},{:.6},{},{},{},{},{},{},{:.6},{:.6},{},{},{},{},{},{:.6e},{:.6e},{:.6},{:.6},{},{},{},{},{}",
            csv_escape(&r.primes_mode),
            r.m_interior,
            r.n_total,
            csv_escape(&r.char_label),
            r.modulus,
            r.family_order,
            r.is_real_char,
            r.d_boundary_r,
            r.d_mult_boundary_r,
            r.cut_edges,
            r.num_components_r,
            r.schur_rel_residual,
            r.evd_rel_residual,
            r.evd_ortho_err,
            r.d_active,
            r.null_kernel_count,
            r.degen_frac_filtered,
            r.degen_frac_raw,
            r.mean_r,
            r.se_r,
            fmt_opt_f64(r.z_goe, 4),
            fmt_opt_f64(r.z_gue, 4),
            fmt_opt_f64(r.w10_core, 6),
            fmt_opt_f64(r.w10_core_se, 6),
            fmt_opt_f64(r.slope_w_core, 6),
            fmt_opt_f64(r.slope_w_core_se, 6),
            r.i2_tilde_mean,
            r.i2_tilde_se,
            fmt_opt_f64(r.eth_r4_off, 6),
            fmt_opt_f64(r.eth_ks_exp, 6),
            fmt_opt_f64(r.eth_ks_chi2_1, 6),
            fmt_opt_f64(r.eth_sigma_025, 6),
            fmt_opt_f64(r.eth_sigma_025_se, 6),
            r.cech_phi_norm_2,
            r.cech_d2_phi_norm_2,
            r.cech_f_exact,
            r.cech_f_coexact,
            fmt_opt_f64(dk, 6),
            fmt_opt_f64(ms4, 6),
            fmt_opt_f64(mlx, 6),
            fmt_opt_f64(mn12, 6),
            fmt_opt_f64(prt, 6),
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track6a1 CSV");
}

fn write_track6a2_chars_csv(path: &Path, rows: &[Track6A2CharRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "m_interior,t_height,k_idx,char_label,is_real_char,mean_r,se_r,z_goe,z_gue,w10_core,w10_core_se,i2_tilde_mean,i2_tilde_se,eth_r4_off,eth_sigma_025,cech_phi_norm_2,cech_d2_phi_norm_2".to_string(),
    );
    for r in rows {
        let c = &r.row;
        lines.push(format!(
            "{},{:.6},{},{},{},{:.6},{:.6},{},{},{},{},{:.6},{:.6},{},{},{:.6e},{:.6e}",
            r.m_interior,
            r.t_height,
            r.k_idx,
            csv_escape(&c.char_label),
            c.is_real_char,
            c.mean_r,
            c.se_r,
            fmt_opt_f64(c.z_goe, 4),
            fmt_opt_f64(c.z_gue, 4),
            fmt_opt_f64(c.w10_core, 6),
            fmt_opt_f64(c.w10_core_se, 6),
            c.i2_tilde_mean,
            c.i2_tilde_se,
            fmt_opt_f64(c.eth_r4_off, 6),
            fmt_opt_f64(c.eth_sigma_025, 6),
            c.cech_phi_norm_2,
            c.cech_d2_phi_norm_2,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track6a2 chars CSV");
}

fn write_track6a2_family_csv(path: &Path, rows: &[Track6A2FamilyRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "m_interior,t_height,split_13_all,split_13_bulk,core_delta_mean_chi4,r_chi0,r_chi4,r_chi2,r_chi4bar,i2_chi0,i2_chi4,i2_chi2,i2_chi4bar,sigma_eth_chi0,sigma_eth_chi4,sigma_eth_chi2,sigma_eth_chi4bar,r4_chi0,r4_chi4,r4_chi2,r4_chi4bar,cooperon_bias_i2,cooperon_bias_sigma_eth,cooperon_bias_mean_r,cooperon_bias_r4,cooperon_bias_d2_phi".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{:.6},{:.6e},{:.6e},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{},{},{},{},{},{:.6},{},{:.6},{},{:.6e}",
            r.m_interior,
            r.t_height,
            r.split_13_all,
            r.split_13_bulk,
            r.core_delta_mean_chi4,
            r.r_chi0,
            r.r_chi4,
            r.r_chi2,
            r.r_chi4bar,
            r.i2_chi0,
            r.i2_chi4,
            r.i2_chi2,
            r.i2_chi4bar,
            fmt_opt_f64(r.sigma_eth_chi0, 6),
            fmt_opt_f64(r.sigma_eth_chi4, 6),
            fmt_opt_f64(r.sigma_eth_chi2, 6),
            fmt_opt_f64(r.sigma_eth_chi4bar, 6),
            fmt_opt_f64(r.r4_chi0, 6),
            fmt_opt_f64(r.r4_chi4, 6),
            fmt_opt_f64(r.r4_chi2, 6),
            fmt_opt_f64(r.r4_chi4bar, 6),
            r.cooperon_bias_i2,
            fmt_opt_f64(r.cooperon_bias_sigma_eth, 6),
            r.cooperon_bias_mean_r,
            fmt_opt_f64(r.cooperon_bias_r4, 6),
            r.cooperon_bias_d2_phi,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track6a2 family CSV");
}

fn write_track6b1_csv(path: &Path, rows: &[Track6B1SliceRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "subtrack,weight_scheme,q,m_interior,n_total,k_slice,h_ss_edge_count,h_ss_add_edge_count,h_ss_mult_edge_count,h_ss_num_components,h_ss_gcc_size,schur_rel_residual,evd_rel_residual,evd_ortho_err,d_active,mean_r,se_r,i2_tilde_mean,i2_tilde_se,w5_core,w5_core_se,g_vel,core_delta_mean,core_rms_vel".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{},{},{},{},{},{},{},{:.3e},{:.3e},{:.3e},{},{:.6},{:.6},{:.6},{:.6},{},{},{:.6},{:.6},{:.6e}",
            csv_escape(&r.subtrack),
            csv_escape(&r.weight_scheme),
            r.q,
            r.m_interior,
            r.n_total,
            r.k_slice,
            r.h_ss_edge_count,
            r.h_ss_add_edge_count,
            r.h_ss_mult_edge_count,
            r.h_ss_num_components,
            r.h_ss_gcc_size,
            r.schur_rel_residual,
            r.evd_rel_residual,
            r.evd_ortho_err,
            r.d_active,
            r.mean_r,
            r.se_r,
            r.i2_tilde_mean,
            r.i2_tilde_se,
            fmt_opt_f64(r.w5_core, 6),
            fmt_opt_f64(r.w5_core_se, 6),
            r.g_vel,
            r.core_delta_mean,
            r.core_rms_vel,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track6b1 CSV");
}

fn write_track6b2_csv(path: &Path, rows: &[Track6B2EquidistRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "weight_scheme,m_interior,n_total,q,phi_q,q_le_sqrt_2m,f_eth_mean,f_eth_se,sigma_eth_mean,sigma_eth_se,f_eth_a1,sigma_eth_a1,f_eth_qm1,f_eth_interior_mean,r_fg_ldos,ldos_all_mean,ldos_all_var,ldos_pm1_mean,ldos_interior_mean,pm1_excess_norm".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{:.6},{:.6},{:.6e},{:.6},{},{}",
            csv_escape(&r.weight_scheme),
            r.m_interior,
            r.n_total,
            r.q,
            r.phi_q,
            r.q_le_sqrt_2m,
            r.f_eth_mean,
            r.f_eth_se,
            r.sigma_eth_mean,
            r.sigma_eth_se,
            r.f_eth_a1,
            r.sigma_eth_a1,
            r.f_eth_qm1,
            fmt_opt_f64(r.f_eth_interior_mean, 6),
            r.r_fg_ldos,
            r.ldos_all_mean,
            r.ldos_all_var,
            r.ldos_pm1_mean,
            fmt_opt_f64(r.ldos_interior_mean, 6),
            fmt_opt_f64(r.pm1_excess_norm, 6),
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track6b2 CSV");
}

fn main() {
    let t_total = Instant::now();
    println!("=== NT Conjecture 6 (`nt-conj6-cooperon`) Pre-Registered Run (0 PRNGs, E_0=0.5, eta=0.125) ===");

    // -------------------------------------------------------------------------
    // Track 6A-I: Exact Z[i] Katz-Sarnak Character Table at t = 0
    // -------------------------------------------------------------------------
    let t_6a1 = Instant::now();
    let chars_6a1 = [
        CharSpec::Principal(1),
        CharSpec::Quadratic(4),
        CharSpec::Principal(5),
        CharSpec::Quadratic(5),
        CharSpec::Quartic(5, false),
        CharSpec::Quadratic(13),
        CharSpec::Quartic(13, false),
        CharSpec::Quadratic(17),
        CharSpec::Quartic(17, false),
    ];
    let setups_6a1 = [
        (PrimesMode::EratosthenesSqrtN, 1024usize, false),
        (PrimesMode::EratosthenesSqrtN, 2048usize, false),
        (PrimesMode::FourPrimeS4, 2048usize, true),
    ];
    let mut track6a1 = Vec::with_capacity(chars_6a1.len() * setups_6a1.len());
    for &(mode, m, do_kubo) in &setups_6a1 {
        println!("[Track 6A-I] Running {} M={m} ...", mode.label());
        for &ch in &chars_6a1 {
            let (row, _) = evaluate_single_character_run(mode, m, ch, 0.0, do_kubo);
            println!(
                "  {} real={} <r>={:.4} <I_2>={:.4} R_4={} Sigma={} |Phi|={:.3e}",
                row.char_label,
                row.is_real_char,
                row.mean_r,
                row.i2_tilde_mean,
                fmt_opt_f64(row.eth_r4_off, 4),
                fmt_opt_f64(row.eth_sigma_025, 4),
                row.cech_phi_norm_2
            );
            track6a1.push(row);
        }
    }
    let track6a1_secs = t_6a1.elapsed().as_secs_f64();

    // -------------------------------------------------------------------------
    // Track 6A-II: Critical-Line Pandey-Mehta Crossover (q = 5 Family)
    // -------------------------------------------------------------------------
    let t_6a2 = Instant::now();
    let family_q5 = [
        CharSpec::Principal(5),
        CharSpec::Quartic(5, false),
        CharSpec::Quadratic(5),
        CharSpec::Quartic(5, true),
    ];
    let mut track6a2_chars = Vec::new();
    let mut track6a2_family = Vec::new();
    let mut track6a2_crossover = Vec::new();

    for &m in &[512usize, 1024, 2048] {
        println!("[Track 6A-II] Running mod-5 height sweep M={m} ...");
        let mut ts_list = Vec::new();
        let mut splits_list = Vec::new();
        let mut r2_list = Vec::new();
        let mut i2_chi2_list = Vec::new();
        let mut bias_i2_list = Vec::new();
        let mut bias_sig_list = Vec::new();

        for &t_h in &TRACK6A2_HEIGHTS {
            let mut char_rows: Vec<Track6A1Row> = Vec::with_capacity(4);
            let mut evals_list: Vec<Vec<f64>> = Vec::with_capacity(4);
            for (k_idx, &ch) in family_q5.iter().enumerate() {
                let (row, evals) = evaluate_single_character_run(
                    PrimesMode::EratosthenesSqrtN,
                    m,
                    ch,
                    t_h,
                    false,
                );
                track6a2_chars.push(Track6A2CharRow {
                    m_interior: m,
                    t_height: t_h,
                    k_idx,
                    row: row.clone(),
                });
                char_rows.push(row);
                evals_list.push(evals);
            }

            let (d_chi4, i_s, i_e) = active_bulk_mean_spacing(&evals_list[1]);
            let (d_chi4b, _, _) = active_bulk_mean_spacing(&evals_list[3]);
            let delta_mean = 0.5 * (d_chi4 + d_chi4b);
            let diff_all_sq: f64 = evals_list[1]
                .iter()
                .zip(evals_list[3].iter())
                .map(|(&a, &b)| (a - b).powi(2))
                .sum();
            let split_13_all = (diff_all_sq / (m as f64)).sqrt() / delta_mean;

            let act1: Vec<f64> = evals_list[1]
                .iter()
                .copied()
                .filter(|&x| x.abs() >= 1e-10)
                .collect();
            let act3: Vec<f64> = evals_list[3]
                .iter()
                .copied()
                .filter(|&x| x.abs() >= 1e-10)
                .collect();
            let k_ev = i_e - i_s + 1;
            let diff_bulk_sq: f64 = act1[i_s..=i_e]
                .iter()
                .zip(act3[i_s..=i_e].iter())
                .map(|(&a, &b)| (a - b).powi(2))
                .sum();
            let split_13_bulk = (diff_bulk_sq / (k_ev as f64)).sqrt() / delta_mean;

            let bias_i2 = mod5_qr_star_minus_nqr_contrast([
                char_rows[0].i2_tilde_mean,
                char_rows[1].i2_tilde_mean,
                char_rows[2].i2_tilde_mean,
                char_rows[3].i2_tilde_mean,
            ]);
            let bias_r = mod5_qr_star_minus_nqr_contrast([
                char_rows[0].mean_r,
                char_rows[1].mean_r,
                char_rows[2].mean_r,
                char_rows[3].mean_r,
            ]);
            let bias_d2_phi = mod5_qr_star_minus_nqr_contrast([
                char_rows[0].cech_d2_phi_norm_2,
                char_rows[1].cech_d2_phi_norm_2,
                char_rows[2].cech_d2_phi_norm_2,
                char_rows[3].cech_d2_phi_norm_2,
            ]);
            let bias_sigma = match (
                char_rows[0].eth_sigma_025,
                char_rows[1].eth_sigma_025,
                char_rows[2].eth_sigma_025,
                char_rows[3].eth_sigma_025,
            ) {
                (Some(a), Some(b), Some(c), Some(d)) => {
                    Some(mod5_qr_star_minus_nqr_contrast([a, b, c, d]))
                }
                _ => None,
            };
            let bias_r4 = match (
                char_rows[0].eth_r4_off,
                char_rows[1].eth_r4_off,
                char_rows[2].eth_r4_off,
                char_rows[3].eth_r4_off,
            ) {
                (Some(a), Some(b), Some(c), Some(d)) => {
                    Some(mod5_qr_star_minus_nqr_contrast([a, b, c, d]))
                }
                _ => None,
            };

            let fam = Track6A2FamilyRow {
                m_interior: m,
                t_height: t_h,
                split_13_all,
                split_13_bulk,
                core_delta_mean_chi4: delta_mean,
                r_chi0: char_rows[0].mean_r,
                r_chi4: char_rows[1].mean_r,
                r_chi2: char_rows[2].mean_r,
                r_chi4bar: char_rows[3].mean_r,
                i2_chi0: char_rows[0].i2_tilde_mean,
                i2_chi4: char_rows[1].i2_tilde_mean,
                i2_chi2: char_rows[2].i2_tilde_mean,
                i2_chi4bar: char_rows[3].i2_tilde_mean,
                sigma_eth_chi0: char_rows[0].eth_sigma_025,
                sigma_eth_chi4: char_rows[1].eth_sigma_025,
                sigma_eth_chi2: char_rows[2].eth_sigma_025,
                sigma_eth_chi4bar: char_rows[3].eth_sigma_025,
                r4_chi0: char_rows[0].eth_r4_off,
                r4_chi4: char_rows[1].eth_r4_off,
                r4_chi2: char_rows[2].eth_r4_off,
                r4_chi4bar: char_rows[3].eth_r4_off,
                cooperon_bias_i2: bias_i2,
                cooperon_bias_sigma_eth: bias_sigma,
                cooperon_bias_mean_r: bias_r,
                cooperon_bias_r4: bias_r4,
                cooperon_bias_d2_phi: bias_d2_phi,
            };
            println!(
                "  M={m} t={t_h:.3} split_13={:.4} <r>(chi2)={:.4} <I_2>(chi2)={:.4} bias_I2={:.4} bias_Sig={}",
                fam.split_13_all,
                fam.r_chi2,
                fam.i2_chi2,
                fam.cooperon_bias_i2,
                fmt_opt_f64(fam.cooperon_bias_sigma_eth, 4)
            );
            ts_list.push(t_h);
            splits_list.push(split_13_all);
            r2_list.push(fam.r_chi2);
            i2_chi2_list.push(fam.i2_chi2);
            bias_i2_list.push(fam.cooperon_bias_i2);
            bias_sig_list.push(fam.cooperon_bias_sigma_eth);
            track6a2_family.push(fam);
        }

        let r_mid = 0.5 * (R_GOE + R_GUE);
        let i2_t0 = i2_chi2_list[0];
        let i2_tmax = *i2_chi2_list.last().unwrap();
        let i2_mid = 0.5 * (i2_t0 + i2_tmax);
        let bias_t0 = bias_i2_list[0];
        let bias_tmax = *bias_i2_list.last().unwrap();
        let t_c_bias_i2_half = if bias_t0 > 0.0 && bias_tmax < 0.5 * bias_t0 {
            linear_crossing(&ts_list, &bias_i2_list, 0.5 * bias_t0, true)
        } else {
            None
        };

        track6a2_crossover.push(Track6A2CrossoverSummary {
            m_interior: m,
            split_13_t0: splits_list[0],
            split_13_tmax: *splits_list.last().unwrap(),
            t_c_split05: linear_crossing(&ts_list, &splits_list, 0.5, false),
            t_c_r_chi2_rmt_mid: linear_crossing(&ts_list, &r2_list, r_mid, false),
            t_c_i2_chi2_mid: if i2_t0 > i2_tmax {
                linear_crossing(&ts_list, &i2_chi2_list, i2_mid, true)
            } else {
                None
            },
            t_c_bias_i2_half,
            bias_i2_t0: bias_t0,
            bias_i2_tmax: bias_tmax,
            bias_sigma_eth_t0: bias_sig_list[0],
            bias_sigma_eth_tmax: *bias_sig_list.last().unwrap(),
        });
    }
    let track6a2_secs = t_6a2.elapsed().as_secs_f64();

    // -------------------------------------------------------------------------
    // Track 6B-1: Schur-Folded Progression Slice H_eff^{(q, 1)}(0.5)
    // -------------------------------------------------------------------------
    let t_6b1 = Instant::now();
    let schemes_6b = [CharSpec::Quartic(5, false), CharSpec::ChiralStandardI];
    let mut track6b1_slices = Vec::new();
    for &ch in &schemes_6b {
        println!("[Track 6B-1 Fixed-M=1536] Weight={} ...", ch.label());
        for &q in &[1usize, 2, 4, 8, 16, 32, 48, 96] {
            let row = evaluate_progression_slice_6b1("Fixed_M1536", ch, q, 1536);
            println!(
                "  q={q:>2} K={:>4} Hss_edges={:>4} (add={}) comp={:>2} <r>={:.4} <I_2>={:.4} g_vel={:.4}",
                row.k_slice,
                row.h_ss_edge_count,
                row.h_ss_add_edge_count,
                row.h_ss_num_components,
                row.mean_r,
                row.i2_tilde_mean,
                row.g_vel
            );
            track6b1_slices.push(row);
        }

        println!("[Track 6B-1 Matched-K=128] Weight={} ...", ch.label());
        for &q in &[1usize, 2, 4, 8, 12, 16, 24] {
            let m = 128 * q;
            let row = evaluate_progression_slice_6b1("Matched_K128", ch, q, m);
            println!(
                "  q={q:>2} M={:>4} K={:>3} Hss_edges={:>3} comp={:>2} <r>={:.4} <I_2>={:.4} g_vel={:.4}",
                row.m_interior,
                row.k_slice,
                row.h_ss_edge_count,
                row.h_ss_num_components,
                row.mean_r,
                row.i2_tilde_mean,
                row.g_vel
            );
            track6b1_slices.push(row);
        }
    }
    let track6b1_secs = t_6b1.elapsed().as_secs_f64();

    // -------------------------------------------------------------------------
    // Track 6B-2: Cross-Residue ETH Fano Factor & Cauchy LDOS Dispersion
    // -------------------------------------------------------------------------
    let t_6b2 = Instant::now();
    let mut track6b2_equidist = Vec::new();
    for &ch in &schemes_6b {
        for &m in &[1024usize, 2048, 3072] {
            println!("[Track 6B-2] Weight={} M={m} ...", ch.label());
            let mut rows = evaluate_track6b2_for_model(ch, m);
            for r in &rows {
                if matches!(r.q, 3 | 5 | 12 | 30 | 60 | 120 | 199) {
                    println!(
                        "  q={:>3} (<sqrt2M={}) F_ETH={:.4}±{:.4} Sigma={:.4} R_FG={:.4} pm1_z={}",
                        r.q,
                        r.q_le_sqrt_2m,
                        r.f_eth_mean,
                        r.f_eth_se,
                        r.sigma_eth_mean,
                        r.r_fg_ldos,
                        fmt_opt_f64(r.pm1_excess_norm, 3)
                    );
                }
            }
            track6b2_equidist.append(&mut rows);
        }
    }
    let track6b2_secs = t_6b2.elapsed().as_secs_f64();

    let report = NtConj6Report {
        experiment_id: "nt_conj6_cooperon".to_string(),
        prng_count: 0,
        tuned_parameter_count: 0,
        benchmarks: BenchmarksConj6 {
            e0_shift: COOPERON_E0,
            eta_pv: COOPERON_ETA,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            w10_goe_asymp: w_goe_asymp(10),
            w10_gue_asymp: w_gue_asymp(10),
            slope_w_goe: SIGMA2_SLOPE_GOE,
            slope_w_gue: SIGMA2_SLOPE_GUE,
            i2_goe_asymp: 3.0,
            i2_gue_asymp: 2.0,
            r4_goe_asymp: 3.0,
            r4_gue_asymp: 2.0,
            sigma_eth_goe_asymp: 2.0,
            sigma_eth_gue_asymp: 1.0,
        },
        track6a1,
        track6a2_chars,
        track6a2_family,
        track6a2_crossover,
        track6b1_slices,
        track6b2_equidist,
    };

    let json_text =
        serde_json::to_string_pretty(&report).expect("serialize nt_conj6_cooperon JSON");
    fs::write("results/nt_conj6_cooperon_metrics.json", json_text + "\n")
        .expect("write results/nt_conj6_cooperon_metrics.json");

    write_track6a1_csv(
        Path::new("results/nt_conj6_track6a1_table.csv"),
        &report.track6a1,
    );
    write_track6a2_chars_csv(
        Path::new("results/nt_conj6_track6a2_crossover.csv"),
        &report.track6a2_chars,
    );
    write_track6a2_family_csv(
        Path::new("results/nt_conj6_track6a2_family.csv"),
        &report.track6a2_family,
    );
    write_track6b1_csv(
        Path::new("results/nt_conj6_track6b1_slices.csv"),
        &report.track6b1_slices,
    );
    write_track6b2_csv(
        Path::new("results/nt_conj6_track6b2_equidist.csv"),
        &report.track6b2_equidist,
    );

    let peak_rss_mb = read_peak_rss_mb();
    let timing_payload = Conj6TimingPayload {
        total_wall_secs: t_total.elapsed().as_secs_f64(),
        track6a1_secs,
        track6a2_secs,
        track6b1_secs,
        track6b2_secs,
        peak_rss_mb,
    };
    write_timing_json("nt_conj6_cooperon", &timing_payload);

    println!(
        "\nCompleted NT Conjecture 6 suite in {:.2}s (peak RSS = {} MB). Written results/nt_conj6_* and logs/timings/nt_conj6_cooperon.json.",
        timing_payload.total_wall_secs,
        fmt_opt_f64(peak_rss_mb, 2)
    );
}
