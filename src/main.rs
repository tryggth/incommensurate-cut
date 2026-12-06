use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::core::group::{
    algebraic_borel_cut, incommensurate_cut, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::core::io::{
    csv_escape, fmt_opt_f64, fmt_opt_sci, write_timing_json,
};
use incommensurate_cut_experiment::core::linalg::{
    full_bulk_eigenvalues_neighbors, schur_fold_eigenvalues_neighbors, E0_SHIFT,
    MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::core::stats::{
    compute_gap_ratio_stats, compute_number_variance, GapRatioStats, NumberVarianceStats, R_GOE,
    R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use serde::Serialize;

const PRIMES: [u32; 4] = [13, 17, 19, 23];

#[derive(Clone, Debug, Serialize)]
struct ExperimentMetadata {
    experiment_name: String,
    primes: Vec<u32>,
    e0_shift: f64,
    max_solver_residual_threshold: f64,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    sigma2_slope_goe: f64,
    sigma2_slope_gue: f64,
    control_a_q23_included: bool,
    control_a_q23_decision_note: String,
}

#[derive(Clone, Debug, Serialize)]
struct AblationRecord {
    q: u32,
    condition: String,
    observable: String,
    n: usize,
    m: usize,
    boundary_dr: usize,
    cut_edges: usize,
    solver_rel_residual: Option<f64>,
    pre_sym_max_asym: Option<f64>,
    gap_stats: GapRatioStats,
    unfiltered_gap_stats: Option<GapRatioStats>,
    number_variance: Option<NumberVarianceStats>,
}

#[derive(Clone, Debug, Serialize)]
struct FullExperimentOutput {
    metadata: ExperimentMetadata,
    records: Vec<AblationRecord>,
}

#[derive(Clone, Debug, Serialize)]
struct RecordTiming {
    q: u32,
    condition: String,
    observable: String,
    factor_solve_seconds: f64,
    evd_seconds: f64,
    solve_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round1Timings {
    binary: String,
    total_wall_seconds: f64,
    records: Vec<RecordTiming>,
}

fn print_record_line(rec: &AblationRecord, solve_seconds: f64) {
    let gs = &rec.gap_stats;
    let zp = fmt_opt_f64(gs.z_poi, 2);
    let zg = fmt_opt_f64(gs.z_goe, 2);
    let zu = fmt_opt_f64(gs.z_gue, 2);
    let slope_str = rec
        .number_variance
        .as_ref()
        .map(|nv| {
            format!(
                "{:.5} (R2={:.4}, mono={})",
                nv.slope, nv.r_squared, nv.unfolding_monotonic
            )
        })
        .unwrap_or_else(|| "N/A".to_string());
    let unfilt_str = rec
        .unfiltered_gap_stats
        .as_ref()
        .map(|u| format!(" | unfilt_<r>={:.5}", u.mean_r))
        .unwrap_or_default();
    let res_str = rec
        .solver_rel_residual
        .map(|r| format!(" | res={r:.2e}"))
        .unwrap_or_default();

    println!(
        "  q={:>2} | {:<23} | {:<8} | N={:>4} M={:>4} |dR|={:>4} | null={:>4} degen={:.4} | K={:>4} | <r>={:.5} (SE_iid={:.5}, SE_jack={:.5}) | z_Poi={:>7} z_GOE={:>7} z_GUE={:>7} | slope={} | t={:.2}s{}{}",
        rec.q,
        rec.condition,
        rec.observable,
        rec.n,
        rec.m,
        rec.boundary_dr,
        gs.null_kernel_count,
        gs.degeneracy_fraction,
        gs.k_ratios,
        gs.mean_r,
        gs.se_iid,
        gs.se_jack,
        if zp.is_empty() { "N/A" } else { &zp },
        if zg.is_empty() { "N/A" } else { &zg },
        if zu.is_empty() { "N/A" } else { &zu },
        slope_str,
        solve_seconds,
        res_str,
        unfilt_str
    );
}

fn main() {
    let total_t0 = Instant::now();
    println!("==========================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Pre-Registered 4-Way Falsification Experiment");
    println!(
        "Group family: PSL(2, F_q), q in {:?}; Shift E_0 = {}; Zero PRNGs.",
        PRIMES, E0_SHIFT
    );
    println!(
        "Benchmarks (Atas et al.): r_Poi={:.6}, r_GOE={:.4}, r_GUE={:.4}; slopes: GOE={:.5}, GUE={:.5}",
        R_POISSON, R_GOE, R_GUE, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE
    );
    println!("==========================================================================================");

    let mut records: Vec<AblationRecord> = Vec::new();
    let mut timings: Vec<RecordTiming> = Vec::new();

    for &q in &PRIMES {
        println!("\n--- Prime q = {q} ---");
        let graph = PslGraph::new(q);
        let n = graph.n();
        let m = n / 2;
        println!("Constructed PSL(2, F_{q}): N = {n}, M = {m}");

        // ------------------------------------------------------------------
        // Control A: Closed Bulk (Chiral weights, full N x N matrix H)
        // Always executed deterministically for all q in [13, 17, 19, 23].
        // ------------------------------------------------------------------
        {
            let full_res = full_bulk_eigenvalues_neighbors(&graph.neighbors, WeightScheme::Chiral);
            let (gap_stats, _bulk) = compute_gap_ratio_stats(&full_res.eigenvalues, false);
            let rec = AblationRecord {
                q,
                condition: "A_closed_bulk".to_string(),
                observable: "H".to_string(),
                n,
                m: n,
                boundary_dr: 0,
                cut_edges: 0,
                solver_rel_residual: None,
                pre_sym_max_asym: Some(0.0),
                gap_stats,
                unfiltered_gap_stats: None,
                number_variance: None,
            };
            print_record_line(&rec, full_res.solve_seconds);
            timings.push(RecordTiming {
                q,
                condition: rec.condition.clone(),
                observable: rec.observable.clone(),
                factor_solve_seconds: 0.0,
                evd_seconds: full_res.solve_seconds,
                solve_seconds: full_res.solve_seconds,
            });
            records.push(rec);
        }

        // Build cuts for Conditions B, C, D.
        let cut_alg = algebraic_borel_cut(&graph);
        let cut_inc = incommensurate_cut(&graph);

        // ------------------------------------------------------------------
        // Control B: Algebraic Right-Borel Cut (Chiral weights, cut R_alg)
        // ------------------------------------------------------------------
        {
            let fold = schur_fold_eigenvalues_neighbors(&graph.neighbors, &cut_alg, WeightScheme::Chiral);
            let (heff_stats, _heff_bulk) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
            let (sig_stats, _sig_bulk) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
            let (sig_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);

            let rec_heff = AblationRecord {
                q,
                condition: "B_algebraic_cut".to_string(),
                observable: "H_eff".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
                gap_stats: heff_stats,
                unfiltered_gap_stats: None,
                number_variance: None,
            };
            let t_heff = fold.factor_solve_seconds + fold.h_eff_evd_seconds;
            print_record_line(&rec_heff, t_heff);
            timings.push(RecordTiming {
                q,
                condition: rec_heff.condition.clone(),
                observable: rec_heff.observable.clone(),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.h_eff_evd_seconds,
                solve_seconds: t_heff,
            });
            records.push(rec_heff);

            let rec_sig = AblationRecord {
                q,
                condition: "B_algebraic_cut".to_string(),
                observable: "Sigma_dR".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
                gap_stats: sig_stats,
                unfiltered_gap_stats: Some(sig_unfilt),
                number_variance: None,
            };
            let t_sig = fold.factor_solve_seconds + fold.sigma_dr_evd_seconds;
            print_record_line(&rec_sig, t_sig);
            timings.push(RecordTiming {
                q,
                condition: rec_sig.condition.clone(),
                observable: rec_sig.observable.clone(),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.sigma_dr_evd_seconds,
                solve_seconds: t_sig,
            });
            records.push(rec_sig);
        }

        // ------------------------------------------------------------------
        // Control C: Real Incommensurate Cut (Real weights, cut R_inc)
        // ------------------------------------------------------------------
        {
            let fold = schur_fold_eigenvalues_neighbors(&graph.neighbors, &cut_inc, WeightScheme::Real);
            let (heff_stats, heff_bulk) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
            let heff_nv = compute_number_variance(&heff_bulk);
            let (sig_stats, sig_bulk) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
            let sig_nv = compute_number_variance(&sig_bulk);
            let (sig_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);

            let rec_heff = AblationRecord {
                q,
                condition: "C_real_incommensurate".to_string(),
                observable: "H_eff".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
                gap_stats: heff_stats,
                unfiltered_gap_stats: None,
                number_variance: Some(heff_nv),
            };
            let t_heff = fold.factor_solve_seconds + fold.h_eff_evd_seconds;
            print_record_line(&rec_heff, t_heff);
            timings.push(RecordTiming {
                q,
                condition: rec_heff.condition.clone(),
                observable: rec_heff.observable.clone(),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.h_eff_evd_seconds,
                solve_seconds: t_heff,
            });
            records.push(rec_heff);

            let rec_sig = AblationRecord {
                q,
                condition: "C_real_incommensurate".to_string(),
                observable: "Sigma_dR".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
                gap_stats: sig_stats,
                unfiltered_gap_stats: Some(sig_unfilt),
                number_variance: Some(sig_nv),
            };
            let t_sig = fold.factor_solve_seconds + fold.sigma_dr_evd_seconds;
            print_record_line(&rec_sig, t_sig);
            timings.push(RecordTiming {
                q,
                condition: rec_sig.condition.clone(),
                observable: rec_sig.observable.clone(),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.sigma_dr_evd_seconds,
                solve_seconds: t_sig,
            });
            records.push(rec_sig);
        }

        // ------------------------------------------------------------------
        // Test D: Chiral Incommensurate Cut (Chiral weights, cut R_inc)
        // ------------------------------------------------------------------
        {
            let fold = schur_fold_eigenvalues_neighbors(&graph.neighbors, &cut_inc, WeightScheme::Chiral);
            let (heff_stats, heff_bulk) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
            let heff_nv = compute_number_variance(&heff_bulk);
            let (sig_stats, sig_bulk) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
            let sig_nv = compute_number_variance(&sig_bulk);
            let (sig_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);

            let rec_heff = AblationRecord {
                q,
                condition: "D_chiral_incommensurate".to_string(),
                observable: "H_eff".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
                gap_stats: heff_stats,
                unfiltered_gap_stats: None,
                number_variance: Some(heff_nv),
            };
            let t_heff = fold.factor_solve_seconds + fold.h_eff_evd_seconds;
            print_record_line(&rec_heff, t_heff);
            timings.push(RecordTiming {
                q,
                condition: rec_heff.condition.clone(),
                observable: rec_heff.observable.clone(),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.h_eff_evd_seconds,
                solve_seconds: t_heff,
            });
            records.push(rec_heff);

            let rec_sig = AblationRecord {
                q,
                condition: "D_chiral_incommensurate".to_string(),
                observable: "Sigma_dR".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
                gap_stats: sig_stats,
                unfiltered_gap_stats: Some(sig_unfilt),
                number_variance: Some(sig_nv),
            };
            let t_sig = fold.factor_solve_seconds + fold.sigma_dr_evd_seconds;
            print_record_line(&rec_sig, t_sig);
            timings.push(RecordTiming {
                q,
                condition: rec_sig.condition.clone(),
                observable: rec_sig.observable.clone(),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.sigma_dr_evd_seconds,
                solve_seconds: t_sig,
            });
            records.push(rec_sig);
        }
    }

    let total_wall_seconds = total_t0.elapsed().as_secs_f64();
    let output = FullExperimentOutput {
        metadata: ExperimentMetadata {
            experiment_name: "Incommensurate-Cut Conjecture (Conjecture 1) Falsification Experiment"
                .to_string(),
            primes: PRIMES.to_vec(),
            e0_shift: E0_SHIFT,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            sigma2_slope_goe: SIGMA2_SLOPE_GOE,
            sigma2_slope_gue: SIGMA2_SLOPE_GUE,
            control_a_q23_included: true,
            control_a_q23_decision_note:
                "Deterministic unconditional inclusion of Control A for all q in [13, 17, 19, 23]."
                    .to_string(),
        },
        records,
    };

    // Export deterministic scientific results to results/.
    let results_dir = Path::new("results");
    fs::create_dir_all(results_dir).expect("Failed to create results/ directory");

    // 1. results/ablation_metrics.json
    let json_path = results_dir.join("ablation_metrics.json");
    let json_str = serde_json::to_string_pretty(&output).expect("JSON serialization failed");
    fs::write(&json_path, json_str).expect("Failed to write ablation_metrics.json");

    // 2. results/ablation_summary.csv (deterministic, timing-free, RFC-4180 escaped)
    let csv_path = results_dir.join("ablation_summary.csv");
    let mut csv_w =
        BufWriter::new(File::create(&csv_path).expect("Failed to create ablation_summary.csv"));
    writeln!(
        csv_w,
        "q,condition,observable,N,M,boundary_dR,cut_edges,solver_rel_residual,pre_sym_max_asym,null_kernel_count,degeneracy_fraction,D_active,K_ratios,mean_r,se_iid,se_jack,z_Poi,z_GOE,z_GUE,unfiltered_mean_r,sigma2_slope,sigma2_intercept,sigma2_r2,unfolding_monotonic"
    )
    .unwrap();
    for rec in &output.records {
        let gs = &rec.gap_stats;
        let unfilt_r = rec.unfiltered_gap_stats.as_ref().map(|u| u.mean_r);
        let nv_slope = rec.number_variance.as_ref().map(|nv| nv.slope);
        let nv_int = rec.number_variance.as_ref().map(|nv| nv.intercept);
        let nv_r2 = rec.number_variance.as_ref().map(|nv| nv.r_squared);
        let nv_mono = rec
            .number_variance
            .as_ref()
            .map(|nv| nv.unfolding_monotonic.to_string())
            .unwrap_or_default();

        writeln!(
            csv_w,
            "{},{},{},{},{},{},{},{},{},{},{:.8},{},{},{:.8},{:.8},{:.8},{},{},{},{},{},{},{},{}",
            rec.q,
            csv_escape(&rec.condition),
            csv_escape(&rec.observable),
            rec.n,
            rec.m,
            rec.boundary_dr,
            rec.cut_edges,
            fmt_opt_sci(rec.solver_rel_residual),
            fmt_opt_sci(rec.pre_sym_max_asym),
            gs.null_kernel_count,
            gs.degeneracy_fraction,
            gs.d_active,
            gs.k_ratios,
            gs.mean_r,
            gs.se_iid,
            gs.se_jack,
            fmt_opt_f64(gs.z_poi, 4),
            fmt_opt_f64(gs.z_goe, 4),
            fmt_opt_f64(gs.z_gue, 4),
            fmt_opt_f64(unfilt_r, 8),
            fmt_opt_f64(nv_slope, 8),
            fmt_opt_f64(nv_int, 8),
            fmt_opt_f64(nv_r2, 6),
            nv_mono
        )
        .unwrap();
    }
    csv_w.flush().unwrap();

    // 3. results/number_variance_curves.csv
    let nv_path = results_dir.join("number_variance_curves.csv");
    let mut nv_w = BufWriter::new(
        File::create(&nv_path).expect("Failed to create number_variance_curves.csv"),
    );
    writeln!(nv_w, "q,condition,observable,L,ln_L,mean_N,sigma2").unwrap();
    for rec in &output.records {
        if let Some(nv) = &rec.number_variance {
            for pt in &nv.points {
                writeln!(
                    nv_w,
                    "{},{},{},{:.1},{:.8},{:.8},{:.8}",
                    rec.q,
                    csv_escape(&rec.condition),
                    csv_escape(&rec.observable),
                    pt.l,
                    pt.l.ln(),
                    pt.mean_n,
                    pt.sigma2
                )
                .unwrap();
            }
        }
    }
    nv_w.flush().unwrap();

    // 4. Wall-clock telemetry stored strictly outside results/.
    write_timing_json(
        "round1",
        &Round1Timings {
            binary: "incommensurate-cut-experiment".to_string(),
            total_wall_seconds,
            records: timings,
        },
    );

    println!("\n==========================================================================================");
    println!("Experiment complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/ablation_metrics.json");
    println!("Saved: results/ablation_summary.csv");
    println!("Saved: results/number_variance_curves.csv");
    println!("Saved: logs/timings/round1.json");
    println!("==========================================================================================");
}
