use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::core::group::WeightScheme;
use incommensurate_cut_experiment::core::io::{csv_escape, write_timing_json};
use incommensurate_cut_experiment::part2_hydro::propagator::CAYLEY_TAU;
use incommensurate_cut_experiment::part2_hydro::shock::{
    run_riemann_shock_dense, run_riemann_shock_uncut_c3_exact, run_track1b_focusing_c3_24,
    FocusComparisonSummary, FocusReport, ShockReport,
};
use incommensurate_cut_experiment::part2_hydro::subriem::{
    run_subriemannian_heis, run_track3_disorder, SubRiemReport, Track3DisorderReport,
};
use incommensurate_cut_experiment::part2_hydro::weyl::{
    build_c3_uncut, build_c3_weyl, build_c3_weyl_frac, build_heis_uncut, build_heis_weyl,
    build_p3_weyl_frac, InducedSparseGraph, WEYL_C,
};
use serde::Serialize;

#[derive(Serialize)]
struct Conj2Round2Metadata {
    experiment_name: String,
    cayley_tau: f64,
    weyl_composite_weights: [u64; 6],
    track1_retention_fraction: f64,
    track3_retention_fraction: f64,
}

#[derive(Serialize)]
struct Conj2Round2Output {
    metadata: Conj2Round2Metadata,
    track1a_shocks: Vec<ShockReport>,
    track1b_focusing: FocusComparisonSummary,
    track2_subriemannian: Vec<SubRiemReport>,
    track3_disorder_f58: Vec<Track3DisorderReport>,
}

#[derive(Serialize)]
struct Conj2Round2Timings {
    binary: String,
    total_wall_seconds: f64,
    track1a_seconds: Vec<(String, f64)>,
    track1b_seconds: f64,
    track2_seconds: Vec<(String, f64)>,
    track3_seconds: Vec<(String, f64)>,
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    println!("==========================================================================");
    println!("  CONJECTURE 2 (ROUND 2) — SHOCKS, FOCUSING, HEIS_3 CC & 2D f_R=5/8");
    println!("  tau = {CAYLEY_TAU}, composite Weyl weights = {:?}", WEYL_C);
    println!("==========================================================================");

    // TRACK 1A: Exact Many-Fermion Riemann Step Shock, Pauli Ceiling & Fick's Law
    println!("\n[TRACK 1A] Many-Fermion Riemann Step Shock (Delta rho = 1.0, n = 0..60)");
    let mut track1a_shocks = Vec::new();
    let mut track1a_seconds = Vec::new();

    let g_c3_8_uncut = build_c3_uncut(8, WeightScheme::Chiral);
    let g_c3_8_real = build_c3_weyl(8, WeightScheme::Real);
    let g_c3_8_chiral = build_c3_weyl(8, WeightScheme::Chiral);
    let g_c3_12_uncut = build_c3_uncut(12, WeightScheme::Chiral);
    let g_c3_12_real = build_c3_weyl(12, WeightScheme::Real);
    let g_c3_12_chiral = build_c3_weyl(12, WeightScheme::Chiral);

    let shock_results = [
        run_riemann_shock_dense(&g_c3_8_uncut, "Shock_c3_8_A_uncut", "A_uncut_chiral", 60),
        run_riemann_shock_dense(&g_c3_8_real, "Shock_c3_8_C_real", "C_real_weyl_3d", 60),
        run_riemann_shock_dense(&g_c3_8_chiral, "Shock_c3_8_D_chiral", "D_chiral_weyl_3d", 60),
        run_riemann_shock_uncut_c3_exact(
            &g_c3_12_uncut,
            "Shock_c3_12_A_uncut",
            "A_uncut_chiral",
            60,
        ),
        run_riemann_shock_dense(&g_c3_12_real, "Shock_c3_12_C_real", "C_real_weyl_3d", 60),
        run_riemann_shock_dense(&g_c3_12_chiral, "Shock_c3_12_D_chiral", "D_chiral_weyl_3d", 60),
    ];

    for (r, elapsed) in shock_results {
        println!(
            "  {:22} dim={:4} K={:4} | cont_err={:.2e} | peak_util(slab/L)={:.4}/{:.4} | kappa_Fick={:.4} (R2_prop={:.4}, R2_ols={:.4}, pts={:2}) | uphill(4..40/all)={:2}/{:2} | {:.2}s",
            r.run_id,
            r.dim_gc,
            r.k_occ,
            r.max_continuity_err,
            r.max_slab_flux_utilization,
            r.max_left_flux_utilization,
            r.kappa_fick_prop,
            r.r2_fick_prop,
            r.r2_fick_ols,
            r.fick_fit_points,
            r.uphill_reversals_4_40,
            r.uphill_reversals_0_59,
            elapsed,
        );
        track1a_seconds.push((r.run_id.clone(), elapsed));
        track1a_shocks.push(r);
    }

    drop(g_c3_8_uncut);
    drop(g_c3_8_real);
    drop(g_c3_8_chiral);
    drop(g_c3_12_uncut);
    drop(g_c3_12_real);
    drop(g_c3_12_chiral);

    // TRACK 1B: 3D Coherent Phase-Focused Wavepacket Implosion (c3_24)
    println!("\n[TRACK 1B] 3D Coherent Phase-Focused Wavepacket Implosion (c3_24, n_focus = 12)");
    let (track1b_focusing, track1b_seconds) = run_track1b_focusing_c3_24();
    println!(
        "  Chiral Shell (back-12): p_core={:.5}, msd={:.2} | Suppression p_core(Chiral/Real-cross)={:.2}x/{:.2}x | max_site={:.2}x/{:.2}x",
        track1b_focusing.shell_p_core_uncut,
        track1b_focusing.shell_msd_uncut,
        track1b_focusing.suppression_p_core_chiral,
        track1b_focusing.suppression_p_core_real,
        track1b_focusing.suppression_max_site_chiral,
        track1b_focusing.suppression_max_site_real,
    );
    println!(
        "  Real   Shell (back-12): p_core={:.5}, msd={:.2} | Matched Real Suppression: p_core={:.2}x, max_site={:.2}x | total {:.2}s",
        track1b_focusing.shell_p_core_uncut_real,
        track1b_focusing.shell_msd_uncut_real,
        track1b_focusing.suppression_p_core_real_matched,
        track1b_focusing.suppression_max_site_real_matched,
        track1b_seconds,
    );
    for r in &track1b_focusing.runs {
        println!(
            "  {:28} dim={:5} | p_core(0/12/peak)={:.4}/{:.5}/{:.5}@n={:2} | max_site(12)={:.6} | msd(0/12/30)={:.1}/{:.1}/{:.1} | max_flux_util={:.4} | cont_err={:.2e}",
            r.run_id,
            r.dim_gc,
            r.p_core_0,
            r.p_core_focus,
            r.p_core_peak,
            r.step_peak_core,
            r.max_site_focus,
            r.msd_0,
            r.msd_focus,
            r.msd_end,
            r.max_core_flux_utilization,
            r.max_continuity_err,
        );
    }

    // TRACK 2: Intrinsic Sub-Riemannian Carnot-Caratheodory Diffusion on Heis_3(Z/mZ)
    println!("\n[TRACK 2] Intrinsic Sub-Riemannian Carnot-Caratheodory Diffusion on Heis_3(Z/mZ)");
    let mut track2_subriemannian = Vec::new();
    let mut track2_seconds = Vec::new();
    let heis_jobs: Vec<(&str, &str, InducedSparseGraph)> = vec![
        (
            "Heis_32_uncut_chiral",
            "A_uncut_chiral",
            build_heis_uncut(32, WeightScheme::Chiral),
        ),
        (
            "Heis_24_weyl_real",
            "C_real_weyl_heis",
            build_heis_weyl(24, WeightScheme::Real),
        ),
        (
            "Heis_24_weyl_chiral",
            "D_chiral_weyl_heis",
            build_heis_weyl(24, WeightScheme::Chiral),
        ),
        (
            "Heis_32_weyl_real",
            "C_real_weyl_heis",
            build_heis_weyl(32, WeightScheme::Real),
        ),
        (
            "Heis_32_weyl_chiral",
            "D_chiral_weyl_heis",
            build_heis_weyl(32, WeightScheme::Chiral),
        ),
        (
            "Heis_48_weyl_real",
            "C_real_weyl_heis",
            build_heis_weyl(48, WeightScheme::Real),
        ),
        (
            "Heis_48_weyl_chiral",
            "D_chiral_weyl_heis",
            build_heis_weyl(48, WeightScheme::Chiral),
        ),
    ];
    for (rid, cond, g) in heis_jobs {
        let (r, elapsed) = run_subriemannian_heis(&g, rid, cond, 60);
        println!(
            "  {:22} dim={:5} ({:.1}%) | a_horiz(10..40)={:.3} (D_h={:.4}, R2={:.4}) | a_varz(5..25)={:.3} | a_absz(5..25)={:.3} | a_cc(10..40)={:.3} (R2={:.4}) | seam_xy/z(40/25)={:.4}/{:.4} | S2(0/60)={:.2}/{:.2} (dr={}) | {:.2}s",
            r.run_id,
            r.dim_gc,
            100.0 * r.gc_fraction_of_cut,
            r.alpha_horiz_10_40,
            r.d_horiz_10_40,
            r.r2_lin_horiz_10_40,
            r.alpha_var_z_5_25,
            r.alpha_abs_z_5_25,
            r.alpha_cc_10_40,
            r.r2_lin_cc_10_40,
            r.seam_xy_n40,
            r.seam_z_n25,
            r.s_ell2_0,
            r.s_ell2_60,
            r.n_entropy_drops_ell2_1_60,
            elapsed,
        );
        track2_seconds.push((r.run_id.clone(), elapsed));
        track2_subriemannian.push(r);
        drop(g);
    }

    // TRACK 3: 2D Class A Stronger-Disorder Localization vs 3D Metallicity (f_R = 5/8)
    println!("\n[TRACK 3] Stronger-Disorder Localization Closure (f_R = 5/8 = 0.625)");
    let mut track3_disorder_f58 = Vec::new();
    let mut track3_seconds = Vec::new();
    let t3_jobs: Vec<(&str, &str, usize, InducedSparseGraph)> = vec![
        (
            "T3_p3_48_f58_real",
            "B_real_weyl_2d_f58",
            240,
            build_p3_weyl_frac(48, 5, 8, WeightScheme::Real),
        ),
        (
            "T3_p3_48_f58_chiral",
            "B_chiral_weyl_2d_f58",
            240,
            build_p3_weyl_frac(48, 5, 8, WeightScheme::Chiral),
        ),
        (
            "T3_p3_64_f58_real",
            "B_real_weyl_2d_f58",
            240,
            build_p3_weyl_frac(64, 5, 8, WeightScheme::Real),
        ),
        (
            "T3_p3_64_f58_chiral",
            "B_chiral_weyl_2d_f58",
            240,
            build_p3_weyl_frac(64, 5, 8, WeightScheme::Chiral),
        ),
        (
            "T3_c3_24_f58_real",
            "C_real_weyl_3d_f58",
            80,
            build_c3_weyl_frac(24, 5, 8, WeightScheme::Real),
        ),
        (
            "T3_c3_24_f58_chiral",
            "D_chiral_weyl_3d_f58",
            80,
            build_c3_weyl_frac(24, 5, 8, WeightScheme::Chiral),
        ),
    ];
    for (rid, cond, steps, g) in t3_jobs {
        let (r, elapsed) = run_track3_disorder(&g, rid, cond, steps);
        let a_late = r
            .alpha_80_240
            .map(|v| format!("{v:.4}"))
            .unwrap_or_else(|| "   -  ".to_string());
        let d_late = r
            .d_eff_80_240
            .map(|v| format!("{v:.4}"))
            .unwrap_or_else(|| "   -  ".to_string());
        println!(
            "  {:20} dim={:5} ({:.1}%, dbar={:.2}) | a(10..40)={:.3} a(20..60)={:.3} a(80..240)={} | D(20..60)={:.4} D(80..240)={} | aniso={:.3} | msd(80/end)={:.1}/{:.1} | seam(60/end)={:.4}/{:.4} | dr2={} | {:.2}s",
            r.hydro.run_id,
            r.hydro.dim_gc,
            100.0 * r.hydro.gc_fraction_of_cut,
            r.mean_degree,
            r.alpha_10_40,
            r.hydro.alpha_hydro_20_60,
            a_late,
            r.hydro.d_eff_20_60,
            d_late,
            r.hydro.aniso_ratio_20_60,
            r.msd_n80,
            r.hydro.msd_end,
            r.hydro.seam_weight_n60,
            r.hydro.seam_weight_end,
            r.hydro.n_entropy_drops_ell2_1_60,
            elapsed,
        );
        track3_seconds.push((r.hydro.run_id.clone(), elapsed));
        track3_disorder_f58.push(r);
        drop(g);
    }

    let total_wall_seconds = t_global.elapsed().as_secs_f64();
    let out = Conj2Round2Output {
        metadata: Conj2Round2Metadata {
            experiment_name:
                "Conjecture 2 (Round 2) — Shocks, Coherent Focusing, Heis_3 Sub-Riemannian & 2D f_R=5/8"
                    .to_string(),
            cayley_tau: CAYLEY_TAU,
            weyl_composite_weights: WEYL_C,
            track1_retention_fraction: 0.75,
            track3_retention_fraction: 0.625,
        },
        track1a_shocks,
        track1b_focusing,
        track2_subriemannian,
        track3_disorder_f58,
    };

    let json_str = serde_json::to_string_pretty(&out).expect("JSON serialization failed");
    fs::write("results/conj2_round2_metrics.json", json_str)
        .expect("Failed to write results/conj2_round2_metrics.json");

    write_shocks_csv("results/conj2_round2_shocks.csv", &out.track1a_shocks);
    write_focusing_csv(
        "results/conj2_round2_focusing.csv",
        &out.track1b_focusing.runs,
    );
    write_subriem_and_2d_csv(
        "results/conj2_round2_subriemannian_and_2d.csv",
        &out.track2_subriemannian,
        &out.track3_disorder_f58,
    );

    write_timing_json(
        "conj2_round2",
        &Conj2Round2Timings {
            binary: "conj2_round2".to_string(),
            total_wall_seconds,
            track1a_seconds,
            track1b_seconds,
            track2_seconds,
            track3_seconds,
        },
    );

    println!("\n==========================================================================");
    println!("  CONJECTURE 2 (ROUND 2) COMPLETED in {total_wall_seconds:.2} s");
    println!("  Saved: logs/timings/conj2_round2.json");
    println!("==========================================================================");
}

fn write_shocks_csv(path: &str, reports: &[ShockReport]) {
    let mut w = BufWriter::new(File::create(path).expect("Create shocks CSV"));
    writeln!(
        w,
        "run_id,group_label,condition,m,dim_gc,k_occ,cap_slab,cap_left,step,n_slab,n_slab_next,j_out_slab,continuity_err,slab_flux_utilization,j_left,left_flux_utilization,j_bond_left,rho_left_in,rho_left_out,grad_rho_left"
    )
    .unwrap();
    for r in reports {
        for p in &r.trajectory {
            writeln!(
                w,
                "{},{},{},{},{},{},{:.6},{:.6},{},{:.10},{:.10},{:.10},{:.6e},{:.8},{:.10},{:.8},{:.10},{:.10},{:.10},{:.10}",
                csv_escape(&r.run_id),
                csv_escape(&r.group_label),
                csv_escape(&r.condition),
                r.m,
                r.dim_gc,
                r.k_occ,
                r.cap_slab,
                r.cap_left,
                p.step,
                p.n_slab,
                p.n_slab_next,
                p.j_out_slab,
                p.continuity_err,
                p.slab_flux_utilization,
                p.j_left,
                p.left_flux_utilization,
                p.j_bond_left,
                p.rho_left_in,
                p.rho_left_out,
                p.grad_rho_left,
            )
            .unwrap();
        }
    }
    w.flush().unwrap();
}

fn write_focusing_csv(path: &str, reports: &[FocusReport]) {
    let mut w = BufWriter::new(File::create(path).expect("Create focusing CSV"));
    writeln!(
        w,
        "run_id,group_label,condition,m,dim_gc,n_core_active,cap_core_boundary,step,p_core,max_site_prob,msd,j_out_core,core_flux_utilization,continuity_err,cg_iters,cg_rel_res,norm_drift"
    )
    .unwrap();
    for r in reports {
        for p in &r.trajectory {
            let js = p
                .j_out_core
                .map(|v| format!("{v:.10}"))
                .unwrap_or_default();
            let us = p
                .core_flux_utilization
                .map(|v| format!("{v:.8}"))
                .unwrap_or_default();
            let cs = p
                .continuity_err
                .map(|v| format!("{v:.6e}"))
                .unwrap_or_default();
            writeln!(
                w,
                "{},{},{},{},{},{},{:.6},{},{:.10},{:.10},{:.10},{},{},{},{},{:.6e},{:.6e}",
                csv_escape(&r.run_id),
                csv_escape(&r.group_label),
                csv_escape(&r.condition),
                r.m,
                r.dim_gc,
                r.n_core_active,
                r.cap_core_boundary,
                p.step,
                p.p_core,
                p.max_site_prob,
                p.msd,
                js,
                us,
                cs,
                p.cg_iters,
                p.cg_rel_res,
                p.norm_drift,
            )
            .unwrap();
        }
    }
    w.flush().unwrap();
}

fn write_subriem_and_2d_csv(
    path: &str,
    subriem: &[SubRiemReport],
    track3: &[Track3DisorderReport],
) {
    let mut w = BufWriter::new(File::create(path).expect("Create subriem/2d CSV"));
    writeln!(
        w,
        "track,run_id,group_label,cut_label,condition,m,dim_gc,step,msd_primary,var_z_or_par,mean_abs_z_or_perp,cc_msd_or_aniso,seam_primary,seam_secondary,s_ell2,cg_iters,cg_rel_res,norm_drift"
    )
    .unwrap();
    for r in subriem {
        for p in &r.trajectory {
            writeln!(
                w,
                "track2_subriem,{},{},{},{},{},{},{},{:.10},{:.10},{:.10},{:.10},{:.8},{:.8},{:.10},{},{:.6e},{:.6e}",
                csv_escape(&r.run_id),
                csv_escape(&r.group_label),
                csv_escape(&r.cut_label),
                csv_escape(&r.condition),
                r.m,
                r.dim_gc,
                p.step,
                p.msd_horiz,
                p.var_z,
                p.mean_abs_z,
                p.cc_msd,
                p.seam_xy,
                p.seam_z,
                p.s_ell2,
                p.cg_iters,
                p.cg_rel_res,
                p.norm_drift,
            )
            .unwrap();
        }
    }
    for r in track3 {
        let h = &r.hydro;
        for p in &h.trajectory {
            writeln!(
                w,
                "track3_f58,{},{},{},{},{},{},{},{:.10},{:.10},{:.10},{:.10},{:.8},{:.8},{:.10},{},{:.6e},{:.6e}",
                csv_escape(&h.run_id),
                csv_escape(&h.group_label),
                csv_escape(&h.cut_label),
                csv_escape(&h.condition),
                h.m,
                h.dim_gc,
                p.step,
                p.msd,
                p.var_par,
                p.var_perp,
                p.inst_aniso,
                p.seam_weight,
                0.0,
                p.s_ell2,
                p.cg_iters,
                p.cg_rel_res,
                p.norm_drift,
            )
            .unwrap();
        }
    }
    w.flush().unwrap();
}
