use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::core::group::WeightScheme;
use incommensurate_cut_experiment::core::io::{csv_escape, write_timing_json};
use incommensurate_cut_experiment::part2_hydro::propagator::CAYLEY_TAU;
use incommensurate_cut_experiment::part2_hydro::weyl::{
    build_c3_uncut, build_c3_weyl, build_c3_weyl_frac, build_heis_weyl, build_p3_weyl_frac,
    InducedSparseGraph, WEYL_C,
};
use incommensurate_cut_experiment::part3_eth::eth::{
    analyze_eth_observable, build_cell_fourier_diag_from_graph,
    build_normalized_cosine_obs_from_graph, build_psl_cut_gc, compute_verified_evd,
    normalize_real_obs, project_complex_diag_intensity_sq, project_real_diag_to_eig,
    EthObservableReport, DIAG_WINDOW_W, THOULESS_DPHI_PRIMARY,
};
use incommensurate_cut_experiment::part3_eth::kubo::{
    analyze_kubo_mode, KuboModeReport, TrackAModeRef,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Conj2MetricsPartial {
    track_a_superop: Vec<Conj2TrackAPartial>,
}

#[derive(Deserialize)]
struct Conj2TrackAPartial {
    group_label: String,
    condition: String,
    mode_decays: Vec<Conj2ModePartial>,
}

#[derive(Deserialize)]
struct Conj2ModePartial {
    mode_label: String,
    s_n10: f64,
    s_n20: f64,
    s_n40: f64,
    s_n60: f64,
    gamma_fit: f64,
    r2_exp_fit: f64,
    d_mode_eff: f64,
}

fn load_track_a_refs(path: &str) -> HashMap<(String, String, String), TrackAModeRef> {
    let raw = fs::read_to_string(path).expect("Failed to read results/conj2_round1_metrics.json");
    let parsed: Conj2MetricsPartial =
        serde_json::from_str(&raw).expect("Failed to parse conj2_round1_metrics.json");
    let mut map = HashMap::new();
    for r in parsed.track_a_superop {
        for md in r.mode_decays {
            map.insert(
                (r.group_label.clone(), r.condition.clone(), md.mode_label),
                TrackAModeRef {
                    s_n10: md.s_n10,
                    s_n20: md.s_n20,
                    s_n40: md.s_n40,
                    s_n60: md.s_n60,
                    gamma_fit: md.gamma_fit,
                    r2_exp_fit: md.r2_exp_fit,
                    d_mode_eff: md.d_mode_eff,
                },
            );
        }
    }
    map
}

#[derive(Clone, Debug, Serialize)]
struct SystemEthReport {
    run_id: String,
    ladder: String,
    group_label: String,
    cut_label: String,
    condition: String,
    scheme: String,
    spatial_dim: usize,
    m: u32,
    ell: u32,
    dim_gc: usize,
    gc_fraction_of_cut: f64,
    mean_degree: f64,
    evd_recon_res: f64,
    evd_ortho_err: f64,
    bulk_mean_phase_spacing: f64,
    eth_observables: Vec<EthObservableReport>,
    kubo_modes: Vec<KuboModeReport>,
    kubo_aniso_par_over_perp: Option<f64>,
    max_track_a_bridge_err: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
struct ScalingFitSummary {
    ladder_label: String,
    obs_label: String,
    dims: Vec<usize>,
    sigma_diag_sqs: Vec<f64>,
    gamma_diag_exponent: f64,
    r2_loglog: f64,
}

#[derive(Clone, Debug, Serialize)]
struct ThoulessThresholdRow {
    run_id: String,
    group_label: String,
    condition: String,
    dim_gc: usize,
    mode_label: String,
    q_eff_sq: f64,
    e_thouless_gamma_eth: f64,
    bulk_mean_phase_spacing: f64,
    g_thouless_ratio: f64,
    d_eth_eff: f64,
    r2_eth_fit: f64,
}

#[derive(Serialize)]
struct Conj3Metadata {
    experiment_name: String,
    cayley_tau: f64,
    cell_ell: u32,
    diag_window_w: usize,
    thouless_dphi_primary: f64,
    weyl_composite_weights: [u64; 6],
    n_systems: usize,
}

#[derive(Serialize)]
struct Conj3Output {
    metadata: Conj3Metadata,
    systems: Vec<SystemEthReport>,
    scaling_fits: Vec<ScalingFitSummary>,
    thouless_thresholds: Vec<ThoulessThresholdRow>,
}

#[derive(Serialize)]
struct Conj3Timings {
    binary: String,
    total_wall_seconds: f64,
    system_seconds: Vec<(String, f64)>,
}

fn fit_power_law_decay(dims: &[usize], vals: &[f64]) -> (f64, f64) {
    assert_eq!(dims.len(), vals.len());
    let n = dims.len() as f64;
    let xs: Vec<f64> = dims.iter().map(|&d| (d as f64).ln()).collect();
    let ys: Vec<f64> = vals.iter().map(|&v| v.ln()).collect();
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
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
    (-slope, r2)
}

fn run_lattice_system(
    run_id: &str,
    ladder: &str,
    graph: &InducedSparseGraph,
    condition: &str,
    ell: u32,
    track_a_refs: &HashMap<(String, String, String), TrackAModeRef>,
    check_track_a_traj: bool,
) -> (SystemEthReport, f64) {
    let t0 = Instant::now();
    let evd = compute_verified_evd(graph);
    let dim = evd.dim();
    let phis = evd.phis();
    let bulk_lo = dim / 4;
    let bulk_hi = (3 * dim) / 4;
    let bulk_mean_phase_spacing =
        (phis[bulk_hi - 1] - phis[bulk_lo]) / ((bulk_hi - bulk_lo - 1) as f64);

    let eth_modes: Vec<(&str, [i32; 3])> = if graph.spatial_dim == 3 {
        vec![("O_q100", [1, 0, 0]), ("O_q111", [1, 1, 1])]
    } else {
        vec![("O_q10", [1, 0, 0]), ("O_q11", [1, 1, 0])]
    };

    let mut eth_observables = Vec::with_capacity(eth_modes.len());
    for (label, qi) in eth_modes {
        let (o_diag, _shifted) = build_normalized_cosine_obs_from_graph(graph, ell, qi);
        let o_eig = project_real_diag_to_eig(&evd, &o_diag);
        let rep = analyze_eth_observable(label, &o_eig, phis);
        drop(o_eig);
        eth_observables.push(rep);
    }

    let kubo_specs: Vec<(&str, [i32; 3])> = if graph.spatial_dim == 3 {
        vec![
            ("q_100", [1, 0, 0]),
            ("q_110", [1, 1, 0]),
            ("q_1m10", [1, -1, 0]),
            ("q_111", [1, 1, 1]),
        ]
    } else {
        vec![
            ("q_10", [1, 0, 0]),
            ("q_01", [0, 1, 0]),
            ("q_11", [1, 1, 0]),
            ("q_1m1", [1, -1, 0]),
        ]
    };

    let mut kubo_modes = Vec::with_capacity(kubo_specs.len());
    let mut max_ta_err: Option<f64> = None;
    for (mlabel, qi) in kubo_specs {
        let (f_diag, q_cont_sq, q_eff_sq) = build_cell_fourier_diag_from_graph(graph, ell, qi);
        let p_mat = project_complex_diag_intensity_sq(&evd, &f_diag);
        let ta_ref = track_a_refs.get(&(
            graph.group_label.clone(),
            condition.to_string(),
            mlabel.to_string(),
        ));
        let rep = analyze_kubo_mode(
            &p_mat,
            phis,
            &f_diag,
            mlabel,
            qi,
            q_cont_sq,
            q_eff_sq,
            ta_ref,
            check_track_a_traj && ta_ref.is_some(),
        );
        drop(p_mat);
        if let Some(e) = rep.max_s_eig_vs_track_a_err {
            max_ta_err = Some(max_ta_err.map_or(e, |prev| prev.max(e)));
        }
        kubo_modes.push(rep);
    }

    let kubo_aniso_par_over_perp = if graph.spatial_dim == 3 {
        let d_par = kubo_modes
            .iter()
            .find(|m| m.mode_label == "q_111")
            .map(|m| m.d_eth_eff);
        let d_perp = kubo_modes
            .iter()
            .find(|m| m.mode_label == "q_1m10")
            .map(|m| m.d_eth_eff);
        match (d_par, d_perp) {
            (Some(dp), Some(dq)) if dq.abs() > 1e-12 => Some(dp / dq),
            _ => None,
        }
    } else {
        None
    };

    let scheme_str = match graph.scheme {
        WeightScheme::Chiral => "Chiral",
        WeightScheme::Real => "Real",
    };

    let elapsed = t0.elapsed().as_secs_f64();
    let report = SystemEthReport {
        run_id: run_id.to_string(),
        ladder: ladder.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        scheme: scheme_str.to_string(),
        spatial_dim: graph.spatial_dim,
        m: graph.m,
        ell,
        dim_gc: dim,
        gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
        mean_degree: graph.audit.mean_degree,
        evd_recon_res: evd.recon_res(),
        evd_ortho_err: evd.ortho_err(),
        bulk_mean_phase_spacing,
        eth_observables,
        kubo_modes,
        kubo_aniso_par_over_perp,
        max_track_a_bridge_err: max_ta_err,
    };
    drop(evd);

    let o0 = &report.eth_observables[0];
    let aniso_str = report
        .kubo_aniso_par_over_perp
        .map(|v| format!("{v:.4}"))
        .unwrap_or_else(|| "N/A".to_string());
    let ta_str = report
        .max_track_a_bridge_err
        .map(|v| format!("{v:.2e}"))
        .unwrap_or_else(|| "N/A".to_string());
    println!(
        "  {:24} M={:4} | {} sig2={:.3e} Minf={:.3e} | R4={:.4} (Th={:.4}) R1={:.4} KS_e={:.4}/c={:.4} | SigETH={:.4}±{:.4} (unb={:.4}) | aniso={} | TA_err={} | {:.2}s",
        report.run_id,
        report.dim_gc,
        o0.obs_label,
        o0.sigma_diag_sq,
        o0.m_inf_o,
        o0.r4_off,
        o0.r4_thouless_unrescaled,
        o0.r1_off,
        o0.ks_exp,
        o0.ks_chi2_1,
        o0.sigma_eth_025,
        o0.sigma_eth_025_se_jack,
        o0.sigma_eth_025_unbiased,
        aniso_str,
        ta_str,
        elapsed
    );
    (report, elapsed)
}

fn run_psl17_control(run_id: &str, borel: bool, condition: &str) -> (SystemEthReport, f64) {
    let t0 = Instant::now();
    let (graph, rhos, s_archs) = build_psl_cut_gc(17, borel, WeightScheme::Chiral);
    let evd = compute_verified_evd(&graph);
    let dim = evd.dim();
    let phis = evd.phis();
    let bulk_lo = dim / 4;
    let bulk_hi = (3 * dim) / 4;
    let bulk_mean_phase_spacing =
        (phis[bulk_hi - 1] - phis[bulk_lo]) / ((bulk_hi - bulk_lo - 1) as f64);

    let raw_coset: Vec<f64> = rhos
        .iter()
        .map(|&r| if r % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    let raw_arch: Vec<f64> = s_archs
        .iter()
        .map(|&s| if s % 2 == 0 { 1.0 } else { -1.0 })
        .collect();

    let mut eth_observables = Vec::with_capacity(2);
    for (label, raw) in [("O_coset_sign", raw_coset), ("O_arch_sign", raw_arch)] {
        let o_diag = normalize_real_obs(&raw);
        let o_eig = project_real_diag_to_eig(&evd, &o_diag);
        let rep = analyze_eth_observable(label, &o_eig, phis);
        drop(o_eig);
        eth_observables.push(rep);
    }

    let elapsed = t0.elapsed().as_secs_f64();
    let report = SystemEthReport {
        run_id: run_id.to_string(),
        ladder: "PSL17_commensurate_control".to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        scheme: "Chiral".to_string(),
        spatial_dim: 0,
        m: 17,
        ell: 0,
        dim_gc: dim,
        gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
        mean_degree: graph.audit.mean_degree,
        evd_recon_res: evd.recon_res(),
        evd_ortho_err: evd.ortho_err(),
        bulk_mean_phase_spacing,
        eth_observables,
        kubo_modes: Vec::new(),
        kubo_aniso_par_over_perp: None,
        max_track_a_bridge_err: None,
    };
    drop(evd);

    for o in &report.eth_observables {
        println!(
            "  {:24} M={:4} | {:12} sig2={:.3e} Minf={:.4} degF={:.4} | R4={:.4} R1={:.4} KS_e={:.4}/c={:.4} | SigETH={:.4}±{:.4} | {:.2}s",
            report.run_id,
            report.dim_gc,
            o.obs_label,
            o.sigma_diag_sq,
            o.m_inf_o,
            o.degen_offdiag_pair_frac,
            o.r4_off,
            o.r1_off,
            o.ks_exp,
            o.ks_chi2_1,
            o.sigma_eth_025,
            o.sigma_eth_025_se_jack,
            elapsed
        );
    }
    (report, elapsed)
}

fn write_summary_csv(path: &str, systems: &[SystemEthReport]) {
    let mut w = BufWriter::new(File::create(path).expect("create summary csv"));
    writeln!(
        w,
        "run_id,ladder,group_label,cut_label,condition,scheme,spatial_dim,m,dim_gc,mean_deg,obs_label,sigma_diag_sq,sigma_diag_sq_unb,max_diag_dev,m_diag_o,m_inf_o,degen_pair_frac,r4_off,r4_thouless,r1_off,ks_exp,ks_chi2_1,sigma_off_th_025,sigma_eth_025,sigma_eth_025_unb,sigma_eth_025_se,sigma_eth_015,sigma_eth_040,n_pairs_used,kubo_aniso_par_perp,max_track_a_err"
    )
    .unwrap();
    for s in systems {
        let aniso = s
            .kubo_aniso_par_over_perp
            .map(|v| format!("{v:.6}"))
            .unwrap_or_default();
        let ta_e = s
            .max_track_a_bridge_err
            .map(|v| format!("{v:.3e}"))
            .unwrap_or_default();
        for o in &s.eth_observables {
            writeln!(
                w,
                "{},{},{},{},{},{},{},{},{},{:.6},{},{:.8e},{:.8e},{:.6},{:.8e},{:.8e},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.8e},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{}",
                csv_escape(&s.run_id),
                csv_escape(&s.ladder),
                csv_escape(&s.group_label),
                csv_escape(&s.cut_label),
                csv_escape(&s.condition),
                csv_escape(&s.scheme),
                s.spatial_dim,
                s.m,
                s.dim_gc,
                s.mean_degree,
                csv_escape(&o.obs_label),
                o.sigma_diag_sq,
                o.sigma_diag_sq_unbiased,
                o.max_diag_dev,
                o.m_diag_o,
                o.m_inf_o,
                o.degen_offdiag_pair_frac,
                o.r4_off,
                o.r4_thouless_unrescaled,
                o.r1_off,
                o.ks_exp,
                o.ks_chi2_1,
                o.sigma_off_th_sq_025,
                o.sigma_eth_025,
                o.sigma_eth_025_unbiased,
                o.sigma_eth_025_se_jack,
                o.sigma_eth_015,
                o.sigma_eth_040,
                o.n_pairs_used,
                aniso,
                ta_e
            )
            .unwrap();
        }
    }
    w.flush().unwrap();
}

fn write_spectral_csv(path: &str, systems: &[SystemEthReport]) {
    let mut w = BufWriter::new(File::create(path).expect("create spectral csv"));
    writeln!(
        w,
        "run_id,group_label,condition,mode_label,grid_kind,bin_idx,dphi_lo,dphi_hi,dphi_mid,s_eth,s_poisson_fit,s_track_a_pred,gamma_eth,track_a_gamma,d_eth_eff,r2_eth_fit,r2_track_a_pred"
    )
    .unwrap();
    for s in systems {
        for km in &s.kubo_modes {
            let ta_g = km
                .track_a_gamma
                .map(|v| format!("{v:.8}"))
                .unwrap_or_default();
            let r2_ta = km
                .r2_track_a_pred
                .map(|v| format!("{v:.6}"))
                .unwrap_or_default();
            for b in km.coarse_bins.iter().chain(km.fine25_bins.iter()) {
                let pred_s = b
                    .s_track_a_pred
                    .map(|v| format!("{v:.8e}"))
                    .unwrap_or_default();
                writeln!(
                    w,
                    "{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.8e},{:.8e},{},{:.8},{},{:.6},{:.6},{}",
                    csv_escape(&s.run_id),
                    csv_escape(&s.group_label),
                    csv_escape(&s.condition),
                    csv_escape(&km.mode_label),
                    csv_escape(&b.grid_kind),
                    b.bin_idx,
                    b.dphi_lo,
                    b.dphi_hi,
                    b.dphi_mid,
                    b.s_eth,
                    b.s_poisson_fit,
                    pred_s,
                    km.gamma_eth,
                    ta_g,
                    km.d_eth_eff,
                    km.r2_eth_fit,
                    r2_ta
                )
                .unwrap();
            }
        }
    }
    w.flush().unwrap();
}

fn write_distributions_csv(path: &str, systems: &[SystemEthReport]) {
    let mut w = BufWriter::new(File::create(path).expect("create distributions csv"));
    writeln!(
        w,
        "run_id,group_label,condition,obs_label,bin_idx,u_lo,u_hi,u_mid,count,pdf_emp,pdf_gue_exp,pdf_goe_chi2"
    )
    .unwrap();
    for s in systems {
        for o in &s.eth_observables {
            for b in &o.offdiag_hist {
                writeln!(
                    w,
                    "{},{},{},{},{},{:.4},{:.4},{:.4},{},{:.8e},{:.8e},{:.8e}",
                    csv_escape(&s.run_id),
                    csv_escape(&s.group_label),
                    csv_escape(&s.condition),
                    csv_escape(&o.obs_label),
                    b.bin_idx,
                    b.u_lo,
                    b.u_hi,
                    b.u_mid,
                    b.count,
                    b.pdf_emp,
                    b.pdf_gue_exp,
                    b.pdf_goe_chi2
                )
                .unwrap();
            }
        }
    }
    w.flush().unwrap();
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("create results/");
    let track_a_refs = load_track_a_refs("results/conj2_round1_metrics.json");

    println!("==========================================================================");
    println!("  CONJECTURE 3 (ROUND 1) — DETERMINISTIC ETH & POISSON-LORENTZIAN BRIDGE");
    println!(
        "  tau = {CAYLEY_TAU}, ell = 2, w = {DIAG_WINDOW_W}, dphi_th = {THOULESS_DPHI_PRIMARY}, WEYL_C = {:?}",
        WEYL_C
    );
    println!("==========================================================================");

    let mut systems: Vec<SystemEthReport> = Vec::with_capacity(18);
    let mut system_seconds: Vec<(String, f64)> = Vec::with_capacity(18);

    let mut push_sys = |(r, t): (SystemEthReport, f64)| {
        system_seconds.push((r.run_id.clone(), t));
        systems.push(r);
    };

    // 1. 3D Chiral Weyl Scaling Ladder (f_R = 3/4) + f_R = 5/8 + Heis_3(Z/16Z)
    println!("\n[1] 3D Chiral Weyl Scaling Ladder (f_R = 3/4), c3_12 (f_R = 5/8) & Heis_3(Z/16Z)");
    for m in [6u32, 8, 12] {
        let g = build_c3_weyl(m, WeightScheme::Chiral);
        push_sys(run_lattice_system(
            &format!("D_c3_{m}_weyl_f34_chiral"),
            "3d_chiral_weyl_f34",
            &g,
            "D_chiral_weyl_3d",
            2,
            &track_a_refs,
            m == 8 || m == 12,
        ));
    }
    {
        let g = build_c3_weyl_frac(12, 5, 8, WeightScheme::Chiral);
        push_sys(run_lattice_system(
            "D_c3_12_weyl_f58_chiral",
            "3d_chiral_weyl_f58",
            &g,
            "D_chiral_weyl_3d_f58",
            2,
            &track_a_refs,
            false,
        ));
    }
    {
        let g = build_heis_weyl(16, WeightScheme::Chiral);
        push_sys(run_lattice_system(
            "D_heis16_weyl_f34_chiral",
            "heis3_chiral_weyl_f34",
            &g,
            "D_heis_chiral_weyl",
            2,
            &track_a_refs,
            false,
        ));
    }

    // 2. 3D Real Weyl Scaling Ladder (GOE Control, f_R = 3/4)
    println!("\n[2] 3D Real Weyl Scaling Ladder (GOE Control, f_R = 3/4)");
    for m in [6u32, 8, 12] {
        let g = build_c3_weyl(m, WeightScheme::Real);
        push_sys(run_lattice_system(
            &format!("C_c3_{m}_weyl_f34_real"),
            "3d_real_weyl_f34",
            &g,
            "C_real_weyl_3d",
            2,
            &track_a_refs,
            m == 8 || m == 12,
        ));
    }

    // 3. Uncut Crystal Controls (Bloch Conservation)
    println!("\n[3] Uncut Crystal Control (A_uncut_chiral)");
    for m in [8u32, 12] {
        let g = build_c3_uncut(m, WeightScheme::Chiral);
        push_sys(run_lattice_system(
            &format!("A_c3_{m}_uncut_chiral"),
            "3d_uncut_control",
            &g,
            "A_uncut_chiral",
            2,
            &track_a_refs,
            true,
        ));
    }

    // 4. Commensurate Subgroup Control: PSL(2, F_17) Borel R_alg vs Incommensurate R_inc
    println!("\n[4] Commensurate Subgroup Control: PSL(2, F_17) Borel R_alg vs Incommensurate R_inc");
    push_sys(run_psl17_control(
        "B_psl17_borel_chiral",
        true,
        "B_borel_psl17",
    ));
    push_sys(run_psl17_control(
        "D_psl17_inc_chiral",
        false,
        "D_inc_psl17",
    ));

    // 5. 2D Localized Weyl Ladder (f_R = 5/8, ell = 2): p3_16, p3_24, p3_32 (Real & Chiral)
    println!("\n[5] 2D Localized Weyl Ladder (f_R = 5/8, ell = 2): p3_16, p3_24, p3_32");
    for (scheme, tag, cond, ladder) in [
        (
            WeightScheme::Real,
            "real",
            "B_2d_weyl_f58_real",
            "2d_real_weyl_f58",
        ),
        (
            WeightScheme::Chiral,
            "chiral",
            "B_2d_weyl_f58_chiral",
            "2d_chiral_weyl_f58",
        ),
    ] {
        for m in [16u32, 24, 32] {
            let g = build_p3_weyl_frac(m, 5, 8, scheme);
            push_sys(run_lattice_system(
                &format!("B_p3_{m}_weyl_f58_{tag}"),
                ladder,
                &g,
                cond,
                2,
                &track_a_refs,
                false,
            ));
        }
    }

    // Finite-size scaling exponents gamma_diag across all 4 ladders.
    let mut scaling_fits = Vec::new();
    let ladder_specs = [
        ("3d_chiral_weyl_f34", ["O_q100", "O_q111"]),
        ("3d_real_weyl_f34", ["O_q100", "O_q111"]),
        ("2d_chiral_weyl_f58", ["O_q10", "O_q11"]),
        ("2d_real_weyl_f58", ["O_q10", "O_q11"]),
    ];
    println!("\n[SCALING] Finite-Size Diagonal Variance Scaling (sigma_diag^2 ~ M_gc^(-gamma_diag)):");
    for (ladder_name, obs_names) in ladder_specs {
        for obs_name in obs_names {
            let mut dims = Vec::new();
            let mut sigs = Vec::new();
            for s in systems.iter().filter(|x| x.ladder == ladder_name) {
                if let Some(o) = s.eth_observables.iter().find(|o| o.obs_label == obs_name) {
                    dims.push(s.dim_gc);
                    sigs.push(o.sigma_diag_sq);
                }
            }
            let (gamma_exp, r2) = fit_power_law_decay(&dims, &sigs);
            println!(
                "  {:20} {:8}: dims={:?} | gamma_diag = {:.4} (R2 = {:.5})",
                ladder_name, obs_name, dims, gamma_exp, r2
            );
            scaling_fits.push(ScalingFitSummary {
                ladder_label: ladder_name.to_string(),
                obs_label: obs_name.to_string(),
                dims,
                sigma_diag_sqs: sigs,
                gamma_diag_exponent: gamma_exp,
                r2_loglog: r2,
            });
        }
    }

    // Kubo Poisson-Lorentzian & Thouless threshold summary table.
    println!("\n[KUBO & THOULESS] Poisson-Lorentzian Bridge vs Track A & SO(3) Spectral Isotropy:");
    let mut thouless_thresholds = Vec::new();
    for s in &systems {
        if s.kubo_modes.is_empty() {
            continue;
        }
        for km in &s.kubo_modes {
            let g_th = km.e_thouless / s.bulk_mean_phase_spacing;
            thouless_thresholds.push(ThoulessThresholdRow {
                run_id: s.run_id.clone(),
                group_label: s.group_label.clone(),
                condition: s.condition.clone(),
                dim_gc: s.dim_gc,
                mode_label: km.mode_label.clone(),
                q_eff_sq: km.q_eff_sq,
                e_thouless_gamma_eth: km.e_thouless,
                bulk_mean_phase_spacing: s.bulk_mean_phase_spacing,
                g_thouless_ratio: g_th,
                d_eth_eff: km.d_eth_eff,
                r2_eth_fit: km.r2_eth_fit,
            });
            if s.run_id.contains("c3_12")
                || s.run_id.contains("c3_8_weyl")
                || s.run_id.contains("heis16")
            {
                let ta_g = km
                    .track_a_gamma
                    .map(|v| format!("{v:.5}"))
                    .unwrap_or_else(|| "   N/A ".to_string());
                let r2_ta = km
                    .r2_track_a_pred
                    .map(|v| format!("{v:.4}"))
                    .unwrap_or_else(|| "  N/A ".to_string());
                let rel_d = km
                    .rel_gamma_diff_vs_track_a
                    .map(|v| format!("{:.2}%", 100.0 * v))
                    .unwrap_or_else(|| "  N/A ".to_string());
                println!(
                    "  {:24} {:6} | Gam_ETH={:.5} (TA={}) diff={} | R2_fit={:.4} R2_TA={} | D_ETH={:.4} | g_Th={:.1} | Minf_c={:.2e}",
                    s.run_id,
                    km.mode_label,
                    km.gamma_eth,
                    ta_g,
                    rel_d,
                    km.r2_eth_fit,
                    r2_ta,
                    km.d_eth_eff,
                    g_th,
                    km.m_inf_conn
                );
            }
        }
    }

    let total_wall = t_global.elapsed().as_secs_f64();
    let out = Conj3Output {
        metadata: Conj3Metadata {
            experiment_name:
                "Conjecture 3 (Round 1): Deterministic ETH & Poisson-Lorentzian Bridge".to_string(),
            cayley_tau: CAYLEY_TAU,
            cell_ell: 2,
            diag_window_w: DIAG_WINDOW_W,
            thouless_dphi_primary: THOULESS_DPHI_PRIMARY,
            weyl_composite_weights: WEYL_C,
            n_systems: systems.len(),
        },
        systems,
        scaling_fits,
        thouless_thresholds,
    };

    let json_str = serde_json::to_string_pretty(&out).expect("serialize conj3 json");
    fs::write("results/conj3_round1_metrics.json", json_str).expect("write json");
    write_summary_csv("results/conj3_round1_summary.csv", &out.systems);
    write_spectral_csv("results/conj3_round1_spectral_functions.csv", &out.systems);
    write_distributions_csv("results/conj3_round1_distributions.csv", &out.systems);

    write_timing_json(
        "conj3_round1",
        &Conj3Timings {
            binary: "conj3_round1".to_string(),
            total_wall_seconds: total_wall,
            system_seconds,
        },
    );

    println!("\n==========================================================================");
    println!(
        "  CONJECTURE 3 (ROUND 1) COMPLETE: {} systems in {:.2} s",
        out.metadata.n_systems, total_wall
    );
    println!("  Saved results/conj3_round1_{{metrics.json,summary.csv,spectral_functions.csv,distributions.csv}}");
    println!("  Saved logs/timings/conj3_round1.json");
    println!("==========================================================================");
}
