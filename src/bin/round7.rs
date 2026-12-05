#[allow(dead_code)]
#[path = "../round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../round3/mod.rs"]
mod round3;

#[allow(dead_code)]
#[path = "../round7/mod.rs"]
mod round7;

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use faer::Side;
use incommensurate_cut_experiment::group::{
    incommensurate_cut, CutPartition, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use incommensurate_cut_experiment::stats::{
    compute_gap_ratio_stats, GapRatioStats, R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE,
    SIGMA2_SLOPE_GUE,
};
use round2::composite::{composite_cut_ring, CompositeRingGraph};
use round2::long_range::{
    compute_long_range_stats, rk_benchmarks, w_benchmarks, LongRangeStats, RkBenchmarkPoint,
    WBenchmarkPoint, W_FIT_K_MAX, W_FIT_K_MIN, W_K_MAX,
};
use round3::eigen_stats::{compute_eigenvector_stats_c64, compute_eigenvector_stats_f64};
use round7::diagnostics::{
    build_heff_matrix_c64, build_heff_matrix_f64, compute_combined_split_w_stats,
    compute_subband_w_stats, full_bulk_eigenvalues_neighbors, min_dist_to_e0, schur_fold_at_e0,
    split_heff_bulk_at_e0, CombinedSplitWStats, SubBandWStats,
};
use serde::Serialize;

#[derive(Serialize)]
struct Round7Metadata {
    experiment_name: String,
    track1_moduli: Vec<u32>,
    track2_moduli: Vec<u32>,
    e0_shifts: Vec<(String, f64)>,
    max_solver_residual_threshold: f64,
    w_k_max: usize,
    w_fit_k_min: usize,
    w_fit_k_max: usize,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    slope_w_goe: f64,
    slope_w_gue: f64,
    w_benchmarks: Vec<WBenchmarkPoint>,
    rk_benchmarks: Vec<RkBenchmarkPoint>,
    total_wall_seconds: f64,
}

#[derive(Serialize)]
struct SplitBandEntry {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    m: usize,
    boundary_dr: usize,
    e0: f64,
    solver_rel_residual: f64,
    delta_h: f64,
    delta_heff: f64,
    scar_bound_holds: bool,
    scar_gap_width_heff: f64,
    heff_gap_stats: GapRatioStats,
    heff_global_lr: LongRangeStats,
    heff_lower_subband: SubBandWStats,
    heff_upper_subband: SubBandWStats,
    heff_combined_split: CombinedSplitWStats,
    sigma_dr_gap_stats: GapRatioStats,
    sigma_dr_lr: LongRangeStats,
    bulk_evd_seconds: f64,
    fold_and_evd_seconds: f64,
}

#[derive(Serialize)]
struct ShiftOperatorSummary {
    operator_name: String,
    dim_b: usize,
    d_active: usize,
    null_kernel_count: usize,
    pre_sym_max_asym: f64,
    gap_stats_raw: GapRatioStats,
    long_range: LongRangeStats,
}

#[derive(Serialize)]
struct ShiftSweepEntry {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    e0_label: String,
    e0: f64,
    n: usize,
    m: usize,
    boundary_dr: usize,
    cut_edges: usize,
    solver_rel_residual: f64,
    sigma_dr: ShiftOperatorSummary,
    sigma_diag: ShiftOperatorSummary,
    factor_solve_seconds: f64,
    evd_seconds: f64,
}

#[derive(Serialize)]
struct Round7Output {
    metadata: Round7Metadata,
    split_band_entries: Vec<SplitBandEntry>,
    e0_sweep_entries: Vec<ShiftSweepEntry>,
}

fn export_scar_profile_csv(
    path: &str,
    h_evals: &[f64],
    heff_evals: &[f64],
    sigma_evals: &[f64],
) {
    let f = File::create(path).expect("Failed to create scar profile CSV");
    let mut w = BufWriter::new(f);
    writeln!(
        w,
        "operator,rank_idx,total_dim,lambda,theta,staircase_frac,delta_from_half,local_spacing_prev"
    )
    .unwrap();

    let sigma_active: Vec<f64> = sigma_evals
        .iter()
        .copied()
        .filter(|&x| x.abs() >= 1e-10)
        .collect();

    for (label, arr) in [
        ("H_bulk", h_evals),
        ("H_eff", heff_evals),
        ("Sigma_dR_active", sigma_active.as_slice()),
    ] {
        let total = arr.len();
        for (idx, &lam) in arr.iter().enumerate() {
            let theta = 2.0 * lam.atan();
            let stair = ((idx + 1) as f64) / (total as f64);
            let delta = lam - E0_SHIFT;
            let sp = if idx == 0 { 0.0 } else { lam - arr[idx - 1] };
            writeln!(
                w,
                "{},{},{},{:.15e},{:.15e},{:.12},{:.15e},{:.15e}",
                label, idx, total, lam, theta, stair, delta, sp
            )
            .unwrap();
        }
    }
    w.flush().unwrap();
}

fn run_split_band_case(
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    rk_bench: &[RkBenchmarkPoint],
    export_q23_profile: bool,
) -> SplitBandEntry {
    let n = neighbors.len();
    let m = cut.m();

    let (h_evals, bulk_evd_seconds) = full_bulk_eigenvalues_neighbors(neighbors, scheme);
    let delta_h = min_dist_to_e0(&h_evals, E0_SHIFT);

    let fold = schur_fold_at_e0(neighbors, cut, scheme, E0_SHIFT, true);
    let heff_evals = fold.h_eff_eigenvalues.as_ref().unwrap();
    let delta_heff = min_dist_to_e0(heff_evals, E0_SHIFT);
    let scar_bound_holds = delta_heff + 1e-12 >= delta_h;
    assert!(
        scar_bound_holds,
        "Spectral scar bound violated on {} {}: delta_heff={:.6e} < delta_h={:.6e}",
        group_label, condition, delta_heff, delta_h
    );

    // Exact gap across 0.5 in H_eff: smallest eigenvalue > 0.5 minus largest eigenvalue < 0.5.
    let lam_below = heff_evals
        .iter()
        .copied()
        .filter(|&x| x < E0_SHIFT)
        .last()
        .unwrap();
    let lam_above = heff_evals
        .iter()
        .copied()
        .find(|&x| x > E0_SHIFT)
        .unwrap();
    let scar_gap_width_heff = lam_above - lam_below;

    if export_q23_profile {
        export_scar_profile_csv(
            "results/round7_scar_profile_q23.csv",
            &h_evals,
            heff_evals,
            &fold.sigma_dr_eigenvalues,
        );
    }

    let (heff_gap_stats, _) = compute_gap_ratio_stats(heff_evals, false);
    let heff_global_lr = compute_long_range_stats(heff_evals, false, rk_bench);

    let (lower_lam, upper_lam) = split_heff_bulk_at_e0(heff_evals, E0_SHIFT);
    let heff_lower_subband = compute_subband_w_stats(&lower_lam);
    let heff_upper_subband = compute_subband_w_stats(&upper_lam);
    let heff_combined_split = compute_combined_split_w_stats(&lower_lam, &upper_lam);

    let (sigma_dr_gap_stats, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
    let sigma_dr_lr = compute_long_range_stats(&fold.sigma_dr_eigenvalues, true, rk_bench);

    println!(
        "  {:<18} {:<12} | dH={:.5} dHeff={:.5} gap={:.5} | H_eff glob sl={:.4}±{:.4} | lo({:4})={:.4}±{:.4} hi({:4})={:.4}±{:.4} | SPLIT={:.4}±{:.4} (R2={:.3}, W10={:.3}±{:.3}) | Sig={:.4}±{:.4}",
        group_label,
        condition,
        delta_h,
        delta_heff,
        scar_gap_width_heff,
        heff_global_lr.slope_w,
        heff_global_lr.se_jack_slope_w,
        heff_lower_subband.k_ev,
        heff_lower_subband.slope_w,
        heff_lower_subband.se_jack_slope_w,
        heff_upper_subband.k_ev,
        heff_upper_subband.slope_w,
        heff_upper_subband.se_jack_slope_w,
        heff_combined_split.slope_w,
        heff_combined_split.se_jack_slope_w,
        heff_combined_split.r2_w,
        heff_combined_split.w_points[9].w_theta,
        heff_combined_split.w_points[9].se_jack_w_theta,
        sigma_dr_lr.slope_w,
        sigma_dr_lr.se_jack_slope_w,
    );

    SplitBandEntry {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n,
        m,
        boundary_dr: fold.boundary_dr,
        e0: E0_SHIFT,
        solver_rel_residual: fold.solver_rel_residual,
        delta_h,
        delta_heff,
        scar_bound_holds,
        scar_gap_width_heff,
        heff_gap_stats,
        heff_global_lr,
        heff_lower_subband,
        heff_upper_subband,
        heff_combined_split,
        sigma_dr_gap_stats,
        sigma_dr_lr,
        bulk_evd_seconds,
        fold_and_evd_seconds: fold.factor_solve_seconds + fold.evd_seconds,
    }
}

fn run_e0_shift_case(
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    e0_label: &str,
    e0: f64,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    rk_bench: &[RkBenchmarkPoint],
) -> ShiftSweepEntry {
    let n = neighbors.len();
    let m = cut.m();
    let fold = schur_fold_at_e0(neighbors, cut, scheme, e0, false);

    let (sig_gap, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
    let sig_lr = compute_long_range_stats(&fold.sigma_dr_eigenvalues, true, rk_bench);

    let (diag_gap, _) = compute_gap_ratio_stats(&fold.sigma_diag_eigenvalues, true);
    let diag_lr = compute_long_range_stats(&fold.sigma_diag_eigenvalues, true, rk_bench);

    println!(
        "  {:<18} {:<12} E0={:<5} res={:.2e} | Sig_dR(D={:4}): <r>={:.5}±{:.5} W10={:.3}±{:.3} sl={:.4}±{:.4} r4/8=({:.4},{:.4}) | Sig_diag: <r>={:.5}±{:.5} W10={:.3}±{:.3} sl={:.4}±{:.4}",
        group_label,
        condition,
        e0_label,
        fold.solver_rel_residual,
        sig_gap.d_active,
        sig_gap.mean_r,
        sig_gap.se_jack,
        sig_lr.w_points[9].w_theta,
        sig_lr.w_points[9].se_jack_w_theta,
        sig_lr.slope_w,
        sig_lr.se_jack_slope_w,
        sig_lr.rk_points[3].mean_r_theta,
        sig_lr.rk_points[7].mean_r_theta,
        diag_gap.mean_r,
        diag_gap.se_jack,
        diag_lr.w_points[9].w_theta,
        diag_lr.w_points[9].se_jack_w_theta,
        diag_lr.slope_w,
        diag_lr.se_jack_slope_w,
    );

    ShiftSweepEntry {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        e0_label: e0_label.to_string(),
        e0,
        n,
        m,
        boundary_dr: fold.boundary_dr,
        cut_edges: fold.cut_edges,
        solver_rel_residual: fold.solver_rel_residual,
        sigma_dr: ShiftOperatorSummary {
            operator_name: "Sigma_dR".to_string(),
            dim_b: fold.boundary_dr,
            d_active: sig_gap.d_active,
            null_kernel_count: sig_gap.null_kernel_count,
            pre_sym_max_asym: fold.sigma_pre_sym_max_asym,
            gap_stats_raw: sig_gap,
            long_range: sig_lr,
        },
        sigma_diag: ShiftOperatorSummary {
            operator_name: "Sigma_diag".to_string(),
            dim_b: fold.boundary_dr,
            d_active: diag_gap.d_active,
            null_kernel_count: diag_gap.null_kernel_count,
            pre_sym_max_asym: fold.sigma_diag_pre_sym_max_asym,
            gap_stats_raw: diag_gap,
            long_range: diag_lr,
        },
        factor_solve_seconds: fold.factor_solve_seconds,
        evd_seconds: fold.evd_seconds,
    }
}

fn write_e0_sweep_csv(path: &str, entries: &[ShiftSweepEntry]) {
    let f = File::create(path).expect("Failed to create round7_e0_sweep.csv");
    let mut w = BufWriter::new(f);
    writeln!(
        w,
        "track,group_label,modulus,condition,e0_label,e0,operator,dim_b,d_active,null_kernel,solver_rel_residual,mean_r_raw,se_jack_r_raw,mean_r_theta,se_jack_r_theta,w10_theta,se_jack_w10,slope_w,se_jack_slope_w,r2_w,r4_theta,se_jack_r4,r8_theta,se_jack_r8"
    )
    .unwrap();

    for e in entries {
        for op in [&e.sigma_dr, &e.sigma_diag] {
            let lr = &op.long_range;
            let r1 = &lr.rk_points[0];
            let r4 = &lr.rk_points[3];
            let r8 = &lr.rk_points[7];
            let w10 = &lr.w_points[9];
            writeln!(
                w,
                "{},{},{},{},{},{:.12},{},{},{},{},{:.6e},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8}",
                e.track,
                e.group_label,
                e.modulus,
                e.condition,
                e.e0_label,
                e.e0,
                op.operator_name,
                op.dim_b,
                op.d_active,
                op.null_kernel_count,
                e.solver_rel_residual,
                op.gap_stats_raw.mean_r,
                op.gap_stats_raw.se_jack,
                r1.mean_r_theta,
                r1.se_jack_r_theta,
                w10.w_theta,
                w10.se_jack_w_theta,
                lr.slope_w,
                lr.se_jack_slope_w,
                lr.r2_w,
                r4.mean_r_theta,
                r4.se_jack_r_theta,
                r8.mean_r_theta,
                r8.se_jack_r_theta,
            )
            .unwrap();
        }
    }
    w.flush().unwrap();
}

fn export_heff_pt_q23_csv(path: &str) {
    let t0 = Instant::now();
    let g23 = PslGraph::new(23);
    let cut23 = incommensurate_cut(&g23);

    let f = File::create(path).expect("Failed to create round7_heff_pt_q23.csv");
    let mut w = BufWriter::new(f);
    writeln!(
        w,
        "group_label,modulus,condition,observable,D_act,bin_idx,x_lo,x_hi,x_mid,count,pdf_emp,pdf_gue_exact,pdf_goe_exact"
    )
    .unwrap();

    // Real C_real_inc
    {
        let (h_eff, _) = build_heff_matrix_f64(&g23.neighbors, &cut23, E0_SHIFT);
        let evd = h_eff
            .self_adjoint_eigen(Side::Lower)
            .expect("Real H_eff EVD failed for q=23 histogram");
        let evals: Vec<f64> = evd.S().column_vector().iter().copied().collect();
        let es = compute_eigenvector_stats_f64(&evals, evd.U(), false, true, true);
        let hist = es.histogram.as_ref().expect("Missing H_eff Real histogram");
        println!(
            "  q=23 C_real_inc   H_eff PT hist: <I2>={:.4}, KS_GOE={:.4}, f_nodal={:.4}",
            es.i2_tilde_mean, es.ks_goe, es.f_nodal
        );
        for b in hist {
            writeln!(
                w,
                "\"PSL(2,F_23)\",23,C_real_inc,H_eff,{},{},{:.2},{:.2},{:.3},{},{:.8},{:.8},{:.8}",
                es.d_active,
                b.bin_idx,
                b.x_lo,
                b.x_hi,
                b.x_mid,
                b.count,
                b.pdf_emp,
                b.pdf_gue_exact,
                b.pdf_goe_exact
            )
            .unwrap();
        }
    }

    // Chiral D_chiral_inc
    {
        let (h_eff, _) = build_heff_matrix_c64(&g23.neighbors, &cut23, WeightScheme::Chiral, E0_SHIFT);
        let evd = h_eff
            .self_adjoint_eigen(Side::Lower)
            .expect("Chiral H_eff EVD failed for q=23 histogram");
        let evals: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
        let es = compute_eigenvector_stats_c64(&evals, evd.U(), false, true, true);
        let hist = es.histogram.as_ref().expect("Missing H_eff Chiral histogram");
        println!(
            "  q=23 D_chiral_inc H_eff PT hist: <I2>={:.4}, KS_GUE={:.4}, f_nodal={:.4}",
            es.i2_tilde_mean, es.ks_gue, es.f_nodal
        );
        for b in hist {
            writeln!(
                w,
                "\"PSL(2,F_23)\",23,D_chiral_inc,H_eff,{},{},{:.2},{:.2},{:.3},{},{:.8},{:.8},{:.8}",
                es.d_active,
                b.bin_idx,
                b.x_lo,
                b.x_hi,
                b.x_mid,
                b.count,
                b.pdf_emp,
                b.pdf_gue_exact,
                b.pdf_goe_exact
            )
            .unwrap();
        }
    }

    w.flush().unwrap();
    println!(
        "Saved {} in {:.2}s.",
        path,
        t0.elapsed().as_secs_f64()
    );
}

fn main() {
    let t_all = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--heff-hist-only") {
        export_heff_pt_q23_csv("results/round7_heff_pt_q23.csv");
        return;
    }

    let w_bench = w_benchmarks();
    let rk_bench = rk_benchmarks();

    println!("==========================================================================================================================================");
    println!("ROUND 7 DIAGNOSTIC SWEEP — SPLIT-BAND H_eff SCAR ANATOMY & RATIONAL E_0 SHIFT ROBUSTNESS");
    println!("==========================================================================================================================================");

    // =========================================================================
    // PART 1: Quantitative Split-Band Scar Anatomy on H_eff(E_0 = 0.5)
    // =========================================================================
    println!("\n[PART 1] Quantitative Split-Band Scar Anatomy on H_eff(E_0 = 0.5):");
    let mut split_band_entries: Vec<SplitBandEntry> = Vec::new();

    let track1_moduli = vec![13u32, 17, 19, 23];
    for &q in &track1_moduli {
        let g = PslGraph::new(q);
        let cut = incommensurate_cut(&g);
        let label = format!("PSL(2,F_{q})");
        for (cond, scheme) in [
            ("C_real_inc", WeightScheme::Real),
            ("D_chiral_inc", WeightScheme::Chiral),
        ] {
            let export = q == 23 && cond == "D_chiral_inc";
            split_band_entries.push(run_split_band_case(
                "Track1_PSL2_Fq",
                &label,
                q,
                cond,
                &g.neighbors,
                &cut,
                scheme,
                &rk_bench,
                export,
            ));
        }
    }

    let track2_moduli = vec![16u32, 20, 24];
    for &m in &track2_moduli {
        let g = CompositeRingGraph::new(m);
        let cut = composite_cut_ring(&g);
        let label = format!("SL(2,Z/{m}Z)/{{+-I}}");
        for (cond, scheme) in [
            ("C_comp_ring", WeightScheme::Real),
            ("D_comp_ring", WeightScheme::Chiral),
        ] {
            split_band_entries.push(run_split_band_case(
                "Track2_SL2_ZmZ",
                &label,
                m,
                cond,
                &g.neighbors,
                &cut,
                scheme,
                &rk_bench,
                false,
            ));
        }
    }

    // =========================================================================
    // PART 2: Non-Integer Rational Shift Robustness Sweep E_0 in {-1/3, +1/3, +1/2, +3/2}
    // =========================================================================
    println!("\n[PART 2] Non-Integer Rational Shift Robustness Sweep (E_0 in {{-1/3, +1/3, +1/2, +3/2}}):");
    let e0_shifts: Vec<(String, f64)> = vec![
        ("-1/3".to_string(), -1.0 / 3.0),
        ("+1/3".to_string(), 1.0 / 3.0),
        ("+1/2".to_string(), 0.5),
        ("+3/2".to_string(), 1.5),
    ];

    let mut e0_sweep_entries: Vec<ShiftSweepEntry> = Vec::new();

    {
        let g23 = PslGraph::new(23);
        let cut23 = incommensurate_cut(&g23);
        for (cond, scheme) in [
            ("C_real_inc", WeightScheme::Real),
            ("D_chiral_inc", WeightScheme::Chiral),
        ] {
            for (e0_label, e0) in &e0_shifts {
                e0_sweep_entries.push(run_e0_shift_case(
                    "Track1_PSL2_Fq",
                    "PSL(2,F_23)",
                    23,
                    cond,
                    e0_label,
                    *e0,
                    &g23.neighbors,
                    &cut23,
                    scheme,
                    &rk_bench,
                ));
            }
        }
    }

    {
        let g24 = CompositeRingGraph::new(24);
        let cut24 = composite_cut_ring(&g24);
        for (cond, scheme) in [
            ("C_comp_ring", WeightScheme::Real),
            ("D_comp_ring", WeightScheme::Chiral),
        ] {
            for (e0_label, e0) in &e0_shifts {
                e0_sweep_entries.push(run_e0_shift_case(
                    "Track2_SL2_ZmZ",
                    "SL(2,Z/24Z)/{+-I}",
                    24,
                    cond,
                    e0_label,
                    *e0,
                    &g24.neighbors,
                    &cut24,
                    scheme,
                    &rk_bench,
                ));
            }
        }
    }

    write_e0_sweep_csv("results/round7_e0_sweep.csv", &e0_sweep_entries);
    export_heff_pt_q23_csv("results/round7_heff_pt_q23.csv");

    let total_wall_seconds = t_all.elapsed().as_secs_f64();
    let output = Round7Output {
        metadata: Round7Metadata {
            experiment_name: "Conjecture 1 Round 7: Split-Band H_eff Scar Anatomy & Rational E_0 Shift Robustness".to_string(),
            track1_moduli,
            track2_moduli,
            e0_shifts,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
            w_k_max: W_K_MAX,
            w_fit_k_min: W_FIT_K_MIN,
            w_fit_k_max: W_FIT_K_MAX,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            slope_w_goe: SIGMA2_SLOPE_GOE,
            slope_w_gue: SIGMA2_SLOPE_GUE,
            w_benchmarks: w_bench,
            rk_benchmarks: rk_bench,
            total_wall_seconds,
        },
        split_band_entries,
        e0_sweep_entries,
    };

    let f_json = File::create("results/round7_metrics.json").expect("Failed to create round7_metrics.json");
    serde_json::to_writer_pretty(BufWriter::new(f_json), &output)
        .expect("Failed to serialize round7_metrics.json");

    println!("\n==========================================================================================================================================");
    println!("Round 7 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round7_metrics.json");
    println!("Saved: results/round7_e0_sweep.csv");
    println!("Saved: results/round7_scar_profile_q23.csv");
    println!("==========================================================================================================================================");
}
