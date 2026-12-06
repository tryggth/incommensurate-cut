use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::core::group::{
    algebraic_borel_cut, composite_cut_psl, composite_cut_ring, incommensurate_cut,
    sl2_ring_label, CompositeRingGraph, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::core::io::{csv_escape, fmt_opt_f64, write_timing_json};
use incommensurate_cut_experiment::core::linalg::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use incommensurate_cut_experiment::core::partition::CutPartition;
use incommensurate_cut_experiment::core::stats::{
    R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use incommensurate_cut_experiment::part1_spectral::impedance::{
    run_round4_boundary_fold, BoundaryOperatorReport, Round4FoldReport, Round4FoldTimings,
    GRAM_RANK_THRESHOLD, MAX_GRAM_EVD_RESIDUAL,
};
use incommensurate_cut_experiment::part1_spectral::long_range::{
    rk_benchmarks, w_benchmarks, RkBenchmarkPoint, WBenchmarkPoint, W_FIT_K_MAX, W_FIT_K_MIN,
    W_K_MAX,
};
use serde::Serialize;

const TRACK1_PRIMES: [u32; 4] = [13, 17, 19, 23];
const TRACK2_MODULI: [u32; 3] = [16, 20, 24];

#[derive(Clone, Debug, Serialize)]
struct Round4Metadata {
    experiment_name: String,
    track1_primes: Vec<u32>,
    track2_composite_moduli: Vec<u32>,
    e0_shift: f64,
    gram_rank_threshold: f64,
    max_solver_residual_threshold: f64,
    max_gram_evd_threshold: f64,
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
}

#[derive(Clone, Debug, Serialize)]
struct Round4Output {
    metadata: Round4Metadata,
    folds: Vec<Round4FoldReport>,
}

#[derive(Clone, Debug, Serialize)]
struct Round4Timings {
    binary: String,
    total_wall_seconds: f64,
    folds: Vec<Round4FoldTimings>,
}

fn print_op_line(f: &Round4FoldReport, op: &BoundaryOperatorReport, op_seconds: f64) {
    let gs = &op.gap_stats;
    let es = &op.eigen_stats;
    let gdeg = op.deg_strat.g_deg;
    let lr_part = if let Some(lr) = &op.long_range {
        format!(
            "W10={:.3}±{:.3} slope_W={:.4}±{:.4} (R2={:.3}) r(4,8)=({:.4},{:.4})",
            lr.w_points[9].w_theta,
            lr.w_points[9].se_jack_w_theta,
            lr.slope_w,
            lr.se_jack_slope_w,
            lr.r2_w,
            lr.rk_points[3].mean_r_theta,
            lr.rk_points[7].mean_r_theta
        )
    } else {
        "long_range=N/A (Borel degenerate)".to_string()
    };

    println!(
        "  {:<18} | {:<13} | {:<10} | D={:>4}(==rk:{:<5}) | <r>={:.5}±{:.5} | {:<58} | I2={:.4}±{:.4} I3={:.2} dS={:.4} nod={:.4} KS(U/O)=({:.4}/{:.4}) Q_T={:.5} G_deg={:.4} | evd=({:.1e},{:.1e}) | t={:.2}s",
        f.group_label,
        f.condition,
        op.operator_name,
        es.d_active,
        op.d_act_equals_rank_g_cut,
        gs.mean_r,
        gs.se_jack,
        lr_part,
        es.i2_tilde_mean,
        es.i2_tilde_se_jack,
        es.i3_tilde_mean,
        es.ds_tilde_mean,
        es.f_nodal,
        es.ks_gue,
        es.ks_goe,
        es.q_t_mean,
        gdeg,
        op.evd_recon_res,
        op.evd_ortho_err,
        op_seconds
    );
}

#[allow(clippy::too_many_arguments)]
fn run_and_log_fold(
    folds: &mut Vec<Round4FoldReport>,
    timings: &mut Vec<Round4FoldTimings>,
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    export_histograms: bool,
    rk_bench: &[RkBenchmarkPoint],
) {
    let (report, ft) = run_round4_boundary_fold(
        track,
        group_label,
        modulus,
        condition,
        n,
        neighbors,
        cut,
        scheme,
        compute_long_range,
        export_histograms,
        rk_bench,
    );
    let cg = &report.cut_gram;
    println!(
        "  [{:<18} | {:<13}] B={:>4}, rank(G_cut)={:>4}, gamma=[{:.4}, {:.4}] (max_zero={:.1e}), d_cut={:?}, res={:.2e}, G_evd={:.1e} ({:.2}s)",
        report.group_label,
        report.condition,
        cg.dim_b,
        cg.rank_g_cut,
        cg.gamma_min_pos,
        cg.gamma_max,
        cg.gamma_max_zero,
        cg.d_cut_counts,
        report.solver_rel_residual,
        cg.gram_evd_recon_res,
        ft.gram_svd_seconds
    );
    print_op_line(&report, &report.sigma_raw, ft.sigma_raw_seconds);
    print_op_line(&report, &report.sigma_diag, ft.sigma_diag_seconds);
    print_op_line(&report, &report.sigma_gram, ft.sigma_gram_seconds);
    folds.push(report);
    timings.push(ft);
}

fn write_summary_op_row(w: &mut BufWriter<File>, f: &Round4FoldReport, op: &BoundaryOperatorReport) {
    let gs = &op.gap_stats;
    let es = &op.eigen_stats;
    let bm = &es.benchmarks;
    let lr = op.long_range.as_ref();
    writeln!(
        w,
        "{},{},{},{},{},{},{},{},{},{},{},{},{:.8},{:.8},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.3e},{:.3e},{:.3e}",
        csv_escape(&f.track),
        csv_escape(&f.group_label),
        f.modulus,
        csv_escape(&f.condition),
        csv_escape(&op.operator_name),
        f.n,
        f.m,
        f.boundary_dr,
        f.cut_gram.rank_g_cut,
        es.d_active,
        op.d_act_equals_rank_g_cut,
        gs.null_kernel_count,
        gs.mean_r,
        gs.se_jack,
        fmt_opt_f64(gs.z_goe, 4),
        fmt_opt_f64(gs.z_gue, 4),
        fmt_opt_f64(lr.map(|x| x.rk_points[0].mean_r_theta), 8),
        fmt_opt_f64(lr.map(|x| x.w_points[1].w_theta), 8),
        fmt_opt_f64(lr.map(|x| x.w_points[5].w_theta), 8),
        fmt_opt_f64(lr.map(|x| x.w_points[9].w_theta), 8),
        fmt_opt_f64(lr.map(|x| x.w_points[9].se_jack_w_theta), 8),
        fmt_opt_f64(lr.map(|x| x.slope_w), 8),
        fmt_opt_f64(lr.map(|x| x.se_jack_slope_w), 8),
        fmt_opt_f64(lr.and_then(|x| x.z_slope_goe), 4),
        fmt_opt_f64(lr.and_then(|x| x.z_slope_gue), 4),
        fmt_opt_f64(lr.map(|x| x.rk_points[3].mean_r_theta), 8),
        fmt_opt_f64(lr.map(|x| x.rk_points[7].mean_r_theta), 8),
        es.ipr_raw_mean,
        es.i2_tilde_mean,
        es.i2_tilde_se_jack,
        es.i3_tilde_mean,
        es.i3_tilde_se_jack,
        es.ds_tilde_mean,
        es.ds_tilde_se_jack,
        es.f_nodal,
        es.f_tail,
        es.ks_gue,
        es.ks_goe,
        es.q_t_mean,
        bm.q_t_gue_exact,
        op.deg_strat.g_deg,
        es.min_p_u,
        f.solver_rel_residual,
        op.evd_recon_res,
        op.evd_ortho_err
    )
    .unwrap();
}

fn main() {
    let total_t0 = Instant::now();
    let w_bench = w_benchmarks();
    let rk_bench = rk_benchmarks();

    println!("==================================================================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Round 4 Kinematic Boundary Impedance Normalization Experiment");
    println!("  Operators: Sigma_raw, Sigma_diag = D_cut^(-1/2) Sigma_raw D_cut^(-1/2), Sigma_gram = G_cut^(+/2) Sigma_raw G_cut^(+/2)");
    println!(
        "  Track 1: PSL(2, F_q), q in {:?} (C & D on R_inc) + q=23 B_alg, C_comp_key, D_comp_key",
        TRACK1_PRIMES
    );
    println!(
        "  Track 2: Prime-Free Composite Ring Ladder SL(2, Z/mZ)/{{+-I}}, m in {:?} (C & D on R_comp)",
        TRACK2_MODULI
    );
    println!("  Shift E_0 = {E0_SHIFT}; Zero fitted parameters; Zero PRNGs.");
    println!("==================================================================================================================================");

    let mut folds: Vec<Round4FoldReport> = Vec::new();
    let mut timings: Vec<Round4FoldTimings> = Vec::new();

    // =========================================================================
    // TRACK 1: PSL(2, F_q)
    // =========================================================================
    println!("\n=== TRACK 1: PSL(2, F_q) Kinematic Boundary Impedance Sweep ===");
    for &q in &TRACK1_PRIMES {
        let g = PslGraph::new(q);
        let n = g.n();
        let label = format!("PSL(2,F_{q})");
        println!("\n--- Prime q = {q} (N = {n}, M = {}) ---", n / 2);

        let cut_inc = incommensurate_cut(&g);

        if q == 23 {
            let cut_alg = algebraic_borel_cut(&g);
            run_and_log_fold(
                &mut folds,
                &mut timings,
                "track1_prime_field",
                &label,
                q,
                "B_alg",
                n,
                &g.neighbors,
                &cut_alg,
                WeightScheme::Chiral,
                false,
                false,
                &rk_bench,
            );
        }

        run_and_log_fold(
            &mut folds,
            &mut timings,
            "track1_prime_field",
            &label,
            q,
            "C_real_inc",
            n,
            &g.neighbors,
            &cut_inc,
            WeightScheme::Real,
            true,
            q == 23,
            &rk_bench,
        );
        run_and_log_fold(
            &mut folds,
            &mut timings,
            "track1_prime_field",
            &label,
            q,
            "D_chiral_inc",
            n,
            &g.neighbors,
            &cut_inc,
            WeightScheme::Chiral,
            true,
            q == 23,
            &rk_bench,
        );

        if q == 23 {
            println!("  --- q = 23 Composite Cut-Key Control S_comp(x) = 4a + 6b + 8c + 9d ---");
            let cut_comp = composite_cut_psl(&g);
            run_and_log_fold(
                &mut folds,
                &mut timings,
                "track1_comp_key",
                &label,
                q,
                "C_comp_key",
                n,
                &g.neighbors,
                &cut_comp,
                WeightScheme::Real,
                true,
                true,
                &rk_bench,
            );
            run_and_log_fold(
                &mut folds,
                &mut timings,
                "track1_comp_key",
                &label,
                q,
                "D_comp_key",
                n,
                &g.neighbors,
                &cut_comp,
                WeightScheme::Chiral,
                true,
                true,
                &rk_bench,
            );
        }
    }

    // =========================================================================
    // TRACK 2: Zero-Prime Composite Ring Ladder SL(2, Z / mZ) / {+-I}
    // =========================================================================
    println!("\n=== TRACK 2: Zero-Prime Composite Ring Ladder SL(2, Z / mZ) / {{+-I}} ===");
    for &m in &TRACK2_MODULI {
        let g = CompositeRingGraph::new(m);
        let n = g.n();
        let label = sl2_ring_label(m);
        println!("\n--- Composite Modulus m = {m} ({label}, N = {n}, M = {}) ---", n / 2);

        let cut_comp = composite_cut_ring(&g);
        run_and_log_fold(
            &mut folds,
            &mut timings,
            "track2_comp_ring",
            &label,
            m,
            "C_comp_ring",
            n,
            &g.neighbors,
            &cut_comp,
            WeightScheme::Real,
            true,
            m == 24,
            &rk_bench,
        );
        run_and_log_fold(
            &mut folds,
            &mut timings,
            "track2_comp_ring",
            &label,
            m,
            "D_comp_ring",
            n,
            &g.neighbors,
            &cut_comp,
            WeightScheme::Chiral,
            true,
            m == 24,
            &rk_bench,
        );
    }

    let total_wall_seconds = total_t0.elapsed().as_secs_f64();
    let output = Round4Output {
        metadata: Round4Metadata {
            experiment_name:
                "Incommensurate-Cut Conjecture (Conjecture 1) — Round 4 Boundary Impedance Normalization Experiment"
                    .to_string(),
            track1_primes: TRACK1_PRIMES.to_vec(),
            track2_composite_moduli: TRACK2_MODULI.to_vec(),
            e0_shift: E0_SHIFT,
            gram_rank_threshold: GRAM_RANK_THRESHOLD,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
            max_gram_evd_threshold: MAX_GRAM_EVD_RESIDUAL,
            w_k_max: W_K_MAX,
            w_fit_k_min: W_FIT_K_MIN,
            w_fit_k_max: W_FIT_K_MAX,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            slope_w_goe: SIGMA2_SLOPE_GOE,
            slope_w_gue: SIGMA2_SLOPE_GUE,
            w_benchmarks: w_bench.clone(),
            rk_benchmarks: rk_bench.clone(),
        },
        folds,
    };

    let results_dir = Path::new("results");
    fs::create_dir_all(results_dir).expect("Failed to ensure results/");

    // 1. results/round4_metrics.json
    let json_str = serde_json::to_string_pretty(&output).expect("JSON serialization failed");
    fs::write(results_dir.join("round4_metrics.json"), json_str)
        .expect("Failed to write results/round4_metrics.json");

    // 2. results/round4_summary.csv (deterministic, timing-free, RFC-4180 escaped)
    let mut sum_w = BufWriter::new(
        File::create(results_dir.join("round4_summary.csv"))
            .expect("Failed to create results/round4_summary.csv"),
    );
    writeln!(
        sum_w,
        "track,group_label,modulus,condition,operator,N,M,B,rank_g_cut,D_act,d_act_eq_rank,null_kernel_count,mean_r_raw,se_jack_r_raw,z_GOE_raw,z_GUE_raw,mean_r_theta,W_theta_2,W_theta_6,W_theta_10,se_jack_W10,slope_W,se_jack_slope_W,z_slope_GOE,z_slope_GUE,r4_theta,r8_theta,ipr_raw_mean,i2_tilde_mean,i2_tilde_se_jack,i3_tilde_mean,i3_tilde_se_jack,ds_tilde_mean,ds_tilde_se_jack,f_nodal,f_tail,ks_gue,ks_goe,q_t_mean,q_t_gue_exact,G_deg,min_p_u,solver_rel_residual,evd_recon_res,evd_ortho_err"
    )
    .unwrap();
    for f in &output.folds {
        write_summary_op_row(&mut sum_w, f, &f.sigma_raw);
        write_summary_op_row(&mut sum_w, f, &f.sigma_diag);
        write_summary_op_row(&mut sum_w, f, &f.sigma_gram);
    }
    sum_w.flush().unwrap();

    // 3. results/round4_W_curves.csv
    let mut w_csv = BufWriter::new(
        File::create(results_dir.join("round4_W_curves.csv"))
            .expect("Failed to create results/round4_W_curves.csv"),
    );
    writeln!(
        w_csv,
        "track,group_label,modulus,condition,operator,k,ln_k,n_stencils,W_theta,se_jack_W_theta,W_raw,se_jack_W_raw,W_Poi_exact,W_GOE_asymp,W_GUE_asymp"
    )
    .unwrap();
    for f in &output.folds {
        for op in [&f.sigma_raw, &f.sigma_diag, &f.sigma_gram] {
            if let Some(lr) = &op.long_range {
                for pt in &lr.w_points {
                    let wb = &w_bench[pt.k - 1];
                    writeln!(
                        w_csv,
                        "{},{},{},{},{},{},{:.8},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8}",
                        csv_escape(&f.track),
                        csv_escape(&f.group_label),
                        f.modulus,
                        csv_escape(&f.condition),
                        csv_escape(&op.operator_name),
                        pt.k,
                        (pt.k as f64).ln(),
                        pt.n_stencils,
                        pt.w_theta,
                        pt.se_jack_w_theta,
                        pt.w_raw,
                        pt.se_jack_w_raw,
                        wb.w_poi,
                        wb.w_goe_asymp,
                        wb.w_gue_asymp
                    )
                    .unwrap();
                }
            }
        }
    }
    w_csv.flush().unwrap();

    // 4. results/round4_pt_histograms.csv
    let mut hist_w = BufWriter::new(
        File::create(results_dir.join("round4_pt_histograms.csv"))
            .expect("Failed to create results/round4_pt_histograms.csv"),
    );
    writeln!(
        hist_w,
        "track,group_label,modulus,condition,operator,D_act,bin_idx,x_lo,x_hi,x_mid,count,pdf_emp,pdf_gue_exact,pdf_goe_exact"
    )
    .unwrap();
    for f in &output.folds {
        for op in [&f.sigma_raw, &f.sigma_diag, &f.sigma_gram] {
            if let Some(bins) = &op.eigen_stats.histogram {
                for bin in bins {
                    writeln!(
                        hist_w,
                        "{},{},{},{},{},{},{},{:.2},{:.2},{:.3},{},{:.8},{:.8},{:.8}",
                        csv_escape(&f.track),
                        csv_escape(&f.group_label),
                        f.modulus,
                        csv_escape(&f.condition),
                        csv_escape(&op.operator_name),
                        op.eigen_stats.d_active,
                        bin.bin_idx,
                        bin.x_lo,
                        bin.x_hi,
                        bin.x_mid,
                        bin.count,
                        bin.pdf_emp,
                        bin.pdf_gue_exact,
                        bin.pdf_goe_exact
                    )
                    .unwrap();
                }
            }
        }
    }
    hist_w.flush().unwrap();

    write_timing_json(
        "round4",
        &Round4Timings {
            binary: "round4".to_string(),
            total_wall_seconds,
            folds: timings,
        },
    );

    println!("\n==================================================================================================================================");
    println!("Round 4 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round4_metrics.json");
    println!("Saved: results/round4_summary.csv");
    println!("Saved: results/round4_W_curves.csv");
    println!("Saved: results/round4_pt_histograms.csv");
    println!("Saved: logs/timings/round4.json");
    println!("==================================================================================================================================");
}
