use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::core::group::WeightScheme;
use incommensurate_cut_experiment::core::io::{csv_escape, fmt_opt_f64, write_timing_json};
use incommensurate_cut_experiment::part1_spectral::long_range::rk_benchmarks;
use incommensurate_cut_experiment::part2_hydro::hydro::{
    run_track_b_hydro, PropagatorKind, TrackBHydroReport,
};
use incommensurate_cut_experiment::part2_hydro::propagator::{CAYLEY_TAU, CHEB_ORDER};
use incommensurate_cut_experiment::part2_hydro::superop::{
    run_track_a_superop, TrackASuperopReport,
};
use incommensurate_cut_experiment::part2_hydro::weyl::{
    build_c3_planar, build_c3_uncut, build_c3_weyl, build_heis_weyl, build_p3_weyl,
    certify_stage0_spectral, CutUniformityAudit, InducedSparseGraph, Stage0SpectralCert, WEYL_C,
};
use serde::Serialize;

#[derive(Serialize)]
struct Conj2Round1Metadata {
    experiment_name: String,
    cayley_tau: f64,
    retention_fraction: f64,
    weyl_composite_weights: [u64; 6],
    chebyshev_order: usize,
}

#[derive(Serialize)]
struct Conj2Round1Output {
    metadata: Conj2Round1Metadata,
    uniformity_audits: Vec<CutUniformityAudit>,
    stage0_spectral: Vec<Stage0SpectralCert>,
    track_a_superop: Vec<TrackASuperopReport>,
    track_b_hydro: Vec<TrackBHydroReport>,
    chebyshev_equivalence: Vec<TrackBHydroReport>,
}

#[derive(Serialize)]
struct Conj2Round1Timings {
    binary: String,
    total_wall_seconds: f64,
    stage0_seconds: Vec<(String, String, f64)>,
    track_a_seconds: Vec<(String, String, f64)>,
    track_b_seconds: Vec<(String, f64)>,
    chebyshev_seconds: Vec<(String, f64)>,
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");
    let rk_bench = rk_benchmarks();

    println!("==========================================================================");
    println!("  CONJECTURE 2 (ROUND 1) — EMERGENT Q(i) HYDRODYNAMICS & LAX MEMORY DECAY");
    println!(
        "  tau = {CAYLEY_TAU}, f_R = 3/4, composite Weyl weights = {:?}",
        WEYL_C
    );
    println!("==========================================================================");

    let mut uniformity_audits: Vec<CutUniformityAudit> = Vec::new();
    let mut stage0_spectral: Vec<Stage0SpectralCert> = Vec::new();
    let mut track_a_superop: Vec<TrackASuperopReport> = Vec::new();
    let mut track_b_hydro: Vec<TrackBHydroReport> = Vec::new();
    let mut chebyshev_equivalence: Vec<TrackBHydroReport> = Vec::new();

    let mut stage0_seconds: Vec<(String, String, f64)> = Vec::new();
    let mut track_a_seconds: Vec<(String, String, f64)> = Vec::new();
    let mut track_b_seconds: Vec<(String, f64)> = Vec::new();
    let mut chebyshev_seconds: Vec<(String, f64)> = Vec::new();

    // STAGE 0: Spectral & Eigenvector Certification of Homogeneous f_R=3/4 Weyl Cuts
    println!("\n[STAGE 0] Spectral & Eigenvector Certification of H_RR_gc (f_R = 3/4 Weyl Cut)");
    let c3_8_real = build_c3_weyl(8, WeightScheme::Real);
    let c3_8_chiral = build_c3_weyl(8, WeightScheme::Chiral);
    let c3_12_real = build_c3_weyl(12, WeightScheme::Real);
    let c3_12_chiral = build_c3_weyl(12, WeightScheme::Chiral);
    let p3_24_real = build_p3_weyl(24, WeightScheme::Real);
    let p3_24_chiral = build_p3_weyl(24, WeightScheme::Chiral);

    uniformity_audits.push(c3_8_chiral.audit.clone());
    uniformity_audits.push(c3_12_chiral.audit.clone());
    uniformity_audits.push(p3_24_chiral.audit.clone());

    for (graph, cond) in [
        (&c3_8_real, "C_real_weyl_3d"),
        (&c3_8_chiral, "D_chiral_weyl_3d"),
        (&c3_12_real, "C_real_weyl_3d"),
        (&c3_12_chiral, "D_chiral_weyl_3d"),
        (&p3_24_real, "B_real_weyl_2d"),
        (&p3_24_chiral, "B_chiral_weyl_2d"),
    ] {
        let (cert, elapsed) = certify_stage0_spectral(graph, cond, &rk_bench);
        let sl = cert
            .long_range
            .as_ref()
            .map(|lr| format!("{:.4}±{:.4}", lr.slope_w, lr.se_jack_slope_w))
            .unwrap_or_else(|| "N/A".to_string());
        println!(
            "  Stage0 {:8} {:18} M_gc={:4} ({:.2}%) | <r>={:.4}±{:.4} | slope_W={:>13} | <I2>={:.4}±{:.4} | KS_GUE={:.4} | QT={:.5} | {:.2}s",
            cert.group_label,
            cert.condition,
            cert.dim_gc,
            100.0 * cert.gc_fraction_of_cut,
            cert.gap_stats.mean_r,
            cert.gap_stats.se_jack,
            sl,
            cert.eigen_stats.i2_tilde_mean,
            cert.eigen_stats.i2_tilde_se_jack,
            cert.eigen_stats.ks_gue,
            cert.eigen_stats.q_t_mean,
            elapsed
        );
        stage0_seconds.push((cert.group_label.clone(), cert.condition.clone(), elapsed));
        stage0_spectral.push(cert);
    }

    // TRACK A: Exact Superoperator Lax Defect & Nakajima-Zwanzig Memory Kernel
    println!("\n[TRACK A] Exact Coarse-Grained Superoperator Lax Defect & Memory Kernel (n = 0..=60)");
    let c3_8_uncut_chiral = build_c3_uncut(8, WeightScheme::Chiral);
    let c3_12_uncut_chiral = build_c3_uncut(12, WeightScheme::Chiral);

    let track_a_specs: Vec<(&InducedSparseGraph, &str, u32)> = vec![
        (&c3_8_uncut_chiral, "A_uncut_chiral", 2),
        (&c3_8_real, "C_real_weyl_3d", 2),
        (&c3_8_chiral, "D_chiral_weyl_3d", 2),
        (&p3_24_chiral, "B_chiral_weyl_2d", 3),
        (&c3_12_uncut_chiral, "A_uncut_chiral", 2),
        (&c3_12_real, "C_real_weyl_3d", 2),
        (&c3_12_chiral, "D_chiral_weyl_3d", 2),
    ];

    for (graph, cond, ell) in track_a_specs {
        let (rep, elapsed) = run_track_a_superop(graph, cond, ell, 60);
        println!(
            "  TrackA {:8} {:18} K={:3} | lax1(10/30)={:.4}/{:.4} | semi10(30)={:.4} | ||K_j||(0/10/20/40)={:.4}/{:.4}/{:.4}/{:.4} | M_cum(58)={:.4} | u_err={:.1e} | {:.2}s",
            rep.group_label,
            rep.condition,
            rep.k_cells,
            rep.lax_defect_1_n10,
            rep.lax_defect_1_n30,
            rep.semigroup_defect_10_n30,
            rep.mem_norm_j0,
            rep.mem_norm_j10,
            rep.mem_norm_j20,
            rep.mem_norm_j40,
            rep.m_cum_58,
            rep.unitarity_err,
            elapsed
        );
        for md in &rep.mode_decays {
            println!(
                "      mode {:6}: S(10/20/40)={:.4}/{:.4}/{:.4} | Gamma={:.5} (R2={:.4}) | D_eff={:.4}",
                md.mode_label, md.s_n10, md.s_n20, md.s_n40, md.gamma_fit, md.r2_exp_fit, md.d_mode_eff
            );
        }
        track_a_seconds.push((rep.group_label.clone(), rep.condition.clone(), elapsed));
        track_a_superop.push(rep);
    }

    // EQUIVALENCE CROSS-CHECK: Rational Cayley (tau=0.5) vs Chebyshev exp(-i*t*H)
    println!("\n[EQUIVALENCE] Rational Cayley (tau=0.5) vs 40-term Chebyshev exp(-i*dt*H) on c3_12 & c3_24 Chiral Weyl");
    let (eq_c3_12_cayley, t_eq1) = run_track_b_hydro(
        "EQ_c3_12_D_cayley",
        &c3_12_chiral,
        "D_chiral_weyl_3d",
        60,
        false,
        PropagatorKind::RationalCayley,
    );
    let (eq_c3_12_cheb, t_eq2) = run_track_b_hydro(
        "EQ_c3_12_D_cheb",
        &c3_12_chiral,
        "D_chiral_weyl_3d",
        60,
        false,
        PropagatorKind::ChebyshevContinuous,
    );
    for (r, t_el) in [(&eq_c3_12_cayley, t_eq1), (&eq_c3_12_cheb, t_eq2)] {
        println!(
            "  {:20} {:19} | alpha(20..60)={:.4} | D_eff={:.4} | D_par/D_perp={:.4} | inst(5/20/50)={:.3}/{:.3}/{:.3} | seam(60)={:.4} | drift={:.1e} | {:.2}s",
            r.run_id, r.propagator_kind, r.alpha_hydro_20_60, r.d_eff_20_60, r.aniso_ratio_20_60,
            r.inst_aniso_n5, r.inst_aniso_n20, r.inst_aniso_n50, r.seam_weight_n60, r.max_unitarity_drift, t_el
        );
    }
    chebyshev_seconds.push((eq_c3_12_cayley.run_id.clone(), t_eq1));
    chebyshev_seconds.push((eq_c3_12_cheb.run_id.clone(), t_eq2));
    chebyshev_equivalence.push(eq_c3_12_cayley);
    chebyshev_equivalence.push(eq_c3_12_cheb);

    // Drop smaller Track A graphs before building large Track B graphs to keep peak RAM low.
    drop(c3_8_real);
    drop(c3_8_chiral);
    drop(c3_12_real);
    drop(c3_12_chiral);
    drop(p3_24_real);
    drop(p3_24_chiral);
    drop(c3_8_uncut_chiral);
    drop(c3_12_uncut_chiral);

    // TRACK B: Matrix-Free Large-N Wavepacket Hydrodynamics & SO(3) / Hexagonal Isotropy
    println!("\n[TRACK B] Matrix-Free Large-N Rational Cayley Wavepacket Hydrodynamics (N up to 98,304)");

    let mut run_and_log_b = |run_id: &str,
                             graph: &InducedSparseGraph,
                             cond: &str,
                             n_steps: usize,
                             use_centroid: bool,
                             record_audit: bool| {
        if record_audit {
            uniformity_audits.push(graph.audit.clone());
        }
        let (rep, elapsed) = run_track_b_hydro(
            run_id,
            graph,
            cond,
            n_steps,
            use_centroid,
            PropagatorKind::RationalCayley,
        );
        let late_str = rep
            .alpha_late_60_end
            .map(|a| format!("{a:.4}"))
            .unwrap_or_else(|| "  -   ".to_string());
        let hex_str = rep
            .hex_aniso_ratio_20_60
            .map(|h| format!(" hex_aniso={h:.4}"))
            .unwrap_or_default();
        println!(
            "  {:24} dim={:5} ({:5.1}%) | a(2..10)={:.3} a(20..60)={:.3} a(60..)={:6} | D={:.4} (R2={:.4}) | Dpar/Dperp={:.4}{} | inst(5/20/50)={:.3}/{:.3}/{:.3} | S2(0/20/60)={:.2}/{:.2}/{:.2} (dr={}) | seam(60)={:.4} | cg={:2} res={:.1e} | {:.2}s",
            rep.run_id,
            rep.dim_gc,
            100.0 * rep.gc_fraction_of_cut,
            rep.alpha_early_2_10,
            rep.alpha_hydro_20_60,
            late_str,
            rep.d_eff_20_60,
            rep.r2_msd_20_60,
            rep.aniso_ratio_20_60,
            hex_str,
            rep.inst_aniso_n5,
            rep.inst_aniso_n20,
            rep.inst_aniso_n50,
            rep.s_ell2_0,
            rep.s_ell2_20,
            rep.s_ell2_60,
            rep.n_entropy_drops_ell2_1_60,
            rep.seam_weight_n60,
            rep.max_cg_iters,
            rep.max_cg_rel_res,
            elapsed
        );
        track_b_seconds.push((rep.run_id.clone(), elapsed));
        track_b_hydro.push(rep);
    };

    // Control A: Uncut 3D Crystal (c3_24 & c3_32, Real & Chiral)
    for m in [24u32, 32u32] {
        let g_real = build_c3_uncut(m, WeightScheme::Real);
        run_and_log_b(
            &format!("A_c3_{m}_uncut_real"),
            &g_real,
            "A_uncut_real",
            80,
            false,
            false,
        );
        drop(g_real);

        let g_chiral = build_c3_uncut(m, WeightScheme::Chiral);
        run_and_log_b(
            &format!("A_c3_{m}_uncut_chiral"),
            &g_chiral,
            "A_uncut_chiral",
            80,
            false,
            false,
        );
        drop(g_chiral);
    }

    // Control B: 2D Weyl Cut (p3_32 & p3_48, Real & Chiral, n=0..=160)
    for m in [32u32, 48u32] {
        let g_real = build_p3_weyl(m, WeightScheme::Real);
        run_and_log_b(
            &format!("B_p3_{m}_weyl_real"),
            &g_real,
            "B_real_weyl_2d",
            160,
            false,
            false,
        );
        drop(g_real);

        let g_chiral = build_p3_weyl(m, WeightScheme::Chiral);
        run_and_log_b(
            &format!("B_p3_{m}_weyl_chiral"),
            &g_chiral,
            "B_chiral_weyl_2d",
            160,
            false,
            true,
        );
        drop(g_chiral);
    }

    // Control C: 3D Real (+1) Weyl Cut (c3_16, c3_24, c3_32)
    for m in [16u32, 24u32, 32u32] {
        let g_real = build_c3_weyl(m, WeightScheme::Real);
        run_and_log_b(
            &format!("C_c3_{m}_weyl_real"),
            &g_real,
            "C_real_weyl_3d",
            80,
            false,
            false,
        );
        drop(g_real);
    }

    // Test D1: 3D Planar Folner Cut (Knudsen Control, c3_24 Chiral, centroid core)
    {
        let g_planar = build_c3_planar(24, WeightScheme::Chiral);
        run_and_log_b(
            "D1_c3_24_planar_chiral",
            &g_planar,
            "D1_chiral_planar_3d",
            80,
            true,
            true,
        );
        drop(g_planar);
    }

    // Test D2: 3D Chiral ({1, +-i}) Weyl Cut (c3_16, c3_24, c3_32) + Chebyshev cross-check at c3_24
    for m in [16u32, 24u32, 32u32] {
        let g_chiral = build_c3_weyl(m, WeightScheme::Chiral);
        run_and_log_b(
            &format!("D2_c3_{m}_weyl_chiral"),
            &g_chiral,
            "D2_chiral_weyl_3d",
            80,
            false,
            true,
        );
        if m == 24 {
            let (eq_c3_24_cheb, t_eq24) = run_track_b_hydro(
                "EQ_c3_24_D_cheb",
                &g_chiral,
                "D2_chiral_weyl_3d",
                80,
                false,
                PropagatorKind::ChebyshevContinuous,
            );
            println!(
                "  [EQ c3_24 Cheb] alpha(20..60)={:.4} | D_eff={:.4} (R2={:.4}) | Dpar/Dperp={:.4} | inst(5/20/50)={:.3}/{:.3}/{:.3} | seam(60)={:.4} | drift={:.1e} | {:.2}s",
                eq_c3_24_cheb.alpha_hydro_20_60,
                eq_c3_24_cheb.d_eff_20_60,
                eq_c3_24_cheb.r2_msd_20_60,
                eq_c3_24_cheb.aniso_ratio_20_60,
                eq_c3_24_cheb.inst_aniso_n5,
                eq_c3_24_cheb.inst_aniso_n20,
                eq_c3_24_cheb.inst_aniso_n50,
                eq_c3_24_cheb.seam_weight_n60,
                eq_c3_24_cheb.max_unitarity_drift,
                t_eq24
            );
            chebyshev_seconds.push((eq_c3_24_cheb.run_id.clone(), t_eq24));
            chebyshev_equivalence.push(eq_c3_24_cheb);
        }
        drop(g_chiral);
    }

    // Test D2 (Nilpotent Cross-Check): Heis_3(Z/mZ) Chiral Weyl Cut (m = 16, 24, 32)
    for m in [16u32, 24u32, 32u32] {
        let g_heis = build_heis_weyl(m, WeightScheme::Chiral);
        run_and_log_b(
            &format!("D2_heis_{m}_weyl_chiral"),
            &g_heis,
            "D2_heis_weyl_3d",
            80,
            false,
            true,
        );
        drop(g_heis);
    }

    let total_wall_seconds = t_global.elapsed().as_secs_f64();
    let out = Conj2Round1Output {
        metadata: Conj2Round1Metadata {
            experiment_name:
                "Conjecture 2 (Round 1) — Emergent Q(i) Hydrodynamics, SO(3) Isotropy & Lax Memory Decay"
                    .to_string(),
            cayley_tau: CAYLEY_TAU,
            retention_fraction: 0.75,
            weyl_composite_weights: WEYL_C,
            chebyshev_order: CHEB_ORDER,
        },
        uniformity_audits,
        stage0_spectral,
        track_a_superop,
        track_b_hydro,
        chebyshev_equivalence,
    };

    // 1. JSON
    {
        let f = File::create("results/conj2_round1_metrics.json").expect("create metrics json");
        let w = BufWriter::new(f);
        serde_json::to_writer_pretty(w, &out).expect("serialize metrics json");
    }

    // 2. Summary CSV (Track B + Chebyshev Equivalence; deterministic, timing-free, includes 2D hexagonal metric columns)
    {
        let f = File::create("results/conj2_round1_summary.csv").expect("create summary csv");
        let mut w = BufWriter::new(f);
        writeln!(
            w,
            "run_id,group_label,cut_label,condition,propagator,spatial_dim,m,n_total,dim_gc,gc_frac,n_core_init,n_steps,alpha_early_2_10,alpha_hydro_20_60,alpha_late_60_end,d_eff_20_60,r2_msd_20_60,d_par_20_60,d_perp_20_60,aniso_ratio_20_60,d_hex_eff_20_60,hex_aniso_ratio_20_60,inst_aniso_n5,inst_aniso_n20,inst_aniso_n50,inst_hex_aniso_n20,inst_hex_aniso_n50,com_drift_par_n20,com_drift_par_n60,msd_n20,msd_n60,msd_end,seam_n20,seam_n60,seam_end,s_ell2_0,s_ell2_20,s_ell2_60,s_ell4_0,s_ell4_20,s_ell4_60,n_drops_ell2,n_drops_ell4,max_cg_iters,max_cg_rel_res,max_unitarity_drift"
        )
        .unwrap();
        for r in out.track_b_hydro.iter().chain(out.chebyshev_equivalence.iter()) {
            writeln!(
                w,
                "{},{},{},{},{},{},{},{},{},{:.6},{},{},{:.6},{:.6},{},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{:.6},{:.6},{:.6},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6e},{:.6e},{:.6e},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{:.4e},{:.4e}",
                csv_escape(&r.run_id),
                csv_escape(&r.group_label),
                csv_escape(&r.cut_label),
                csv_escape(&r.condition),
                csv_escape(&r.propagator_kind),
                r.spatial_dim,
                r.m,
                r.n_total,
                r.dim_gc,
                r.gc_fraction_of_cut,
                r.n_core_init,
                r.n_steps,
                r.alpha_early_2_10,
                r.alpha_hydro_20_60,
                fmt_opt_f64(r.alpha_late_60_end, 6),
                r.d_eff_20_60,
                r.r2_msd_20_60,
                r.d_par_20_60,
                r.d_perp_20_60,
                r.aniso_ratio_20_60,
                fmt_opt_f64(r.d_hex_eff_20_60, 6),
                fmt_opt_f64(r.hex_aniso_ratio_20_60, 6),
                r.inst_aniso_n5,
                r.inst_aniso_n20,
                r.inst_aniso_n50,
                fmt_opt_f64(r.inst_hex_aniso_n20, 6),
                fmt_opt_f64(r.inst_hex_aniso_n50, 6),
                r.com_drift_par_n20,
                r.com_drift_par_n60,
                r.msd_n20,
                r.msd_n60,
                r.msd_end,
                r.seam_weight_n20,
                r.seam_weight_n60,
                r.seam_weight_end,
                r.s_ell2_0,
                r.s_ell2_20,
                r.s_ell2_60,
                r.s_ell4_0,
                r.s_ell4_20,
                r.s_ell4_60,
                r.n_entropy_drops_ell2_1_60,
                r.n_entropy_drops_ell4_1_60,
                r.max_cg_iters,
                r.max_cg_rel_res,
                r.max_unitarity_drift
            )
            .unwrap();
        }
    }

    // 3. Trajectories CSV
    {
        let f =
            File::create("results/conj2_round1_trajectories.csv").expect("create trajectories csv");
        let mut w = BufWriter::new(f);
        writeln!(
            w,
            "run_id,condition,propagator,step,com_x,com_y,com_z,msd,var_par,var_perp1,var_perp2,var_perp,inst_aniso,msd_hex,inst_hex_aniso,seam_weight,s_ell2,s_ell4,cg_iters,cg_rel_res,norm_drift"
        )
        .unwrap();
        for r in out.track_b_hydro.iter().chain(out.chebyshev_equivalence.iter()) {
            for p in &r.trajectory {
                writeln!(
                    w,
                    "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{:.6e},{:.6},{:.6},{},{:.4e},{:.4e}",
                    csv_escape(&r.run_id),
                    csv_escape(&r.condition),
                    csv_escape(&r.propagator_kind),
                    p.step,
                    p.com_x,
                    p.com_y,
                    p.com_z,
                    p.msd,
                    p.var_par,
                    p.var_perp1,
                    p.var_perp2,
                    p.var_perp,
                    p.inst_aniso,
                    fmt_opt_f64(p.msd_hex, 6),
                    fmt_opt_f64(p.inst_hex_aniso, 6),
                    p.seam_weight,
                    p.s_ell2,
                    p.s_ell4,
                    p.cg_iters,
                    p.cg_rel_res,
                    p.norm_drift
                )
                .unwrap();
            }
        }
    }

    // 4. Memory Kernels CSV (Track A)
    {
        let f = File::create("results/conj2_round1_memory_kernels.csv")
            .expect("create memory kernels csv");
        let mut w = BufWriter::new(f);
        writeln!(
            w,
            "group_label,condition,m,ell,k_cells,step,lax_defect_1,semigroup_defect_10,mem_norm,m_cum"
        )
        .unwrap();
        let fmt_e = |o: Option<f64>| o.map(|x| format!("{x:.8e}")).unwrap_or_default();
        for r in &out.track_a_superop {
            for pt in &r.curve {
                writeln!(
                    w,
                    "{},{},{},{},{},{},{},{},{},{}",
                    csv_escape(&r.group_label),
                    csv_escape(&r.condition),
                    r.m,
                    r.ell,
                    r.k_cells,
                    pt.step,
                    fmt_e(pt.lax_defect_1),
                    fmt_e(pt.semigroup_defect_10),
                    fmt_e(pt.mem_norm),
                    fmt_e(pt.m_cum)
                )
                .unwrap();
            }
        }
    }

    write_timing_json(
        "conj2_round1",
        &Conj2Round1Timings {
            binary: "conj2_round1".to_string(),
            total_wall_seconds,
            stage0_seconds,
            track_a_seconds,
            track_b_seconds,
            chebyshev_seconds,
        },
    );

    println!("\n==========================================================================");
    println!("  CONJECTURE 2 (ROUND 1) COMPLETED in {total_wall_seconds:.2} s");
    println!("  Saved: logs/timings/conj2_round1.json");
    println!("==========================================================================");
}
