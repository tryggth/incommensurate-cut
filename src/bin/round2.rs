use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::core::group::{
    composite_cut_psl, composite_cut_ring, incommensurate_cut, sl2_ring_label, CompositeRingGraph,
    PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::core::io::{
    csv_escape, fmt_opt_f64, fmt_opt_sci, write_timing_json,
};
use incommensurate_cut_experiment::core::linalg::{
    full_bulk_eigenvalues_neighbors, schur_fold_eigenvalues_neighbors, SchurFoldResult, E0_SHIFT,
    MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::core::stats::{
    compute_gap_ratio_stats, GapRatioStats, R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE,
    SIGMA2_SLOPE_GUE,
};
use incommensurate_cut_experiment::part1_spectral::long_range::{
    compute_long_range_stats, rk_benchmarks, w_benchmarks, LongRangeStats, RkBenchmarkPoint,
    WBenchmarkPoint, W_FIT_K_MAX, W_FIT_K_MIN, W_K_MAX,
};
use serde::Serialize;

const TRACK1_PRIMES: [u32; 4] = [13, 17, 19, 23];
const TRACK2_MODULI: [u32; 3] = [16, 20, 24];

#[derive(Clone, Debug, Serialize)]
struct Round2Metadata {
    experiment_name: String,
    track1_primes: Vec<u32>,
    track2_composite_moduli: Vec<u32>,
    e0_shift: f64,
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
}

#[derive(Clone, Debug, Serialize)]
struct Round2Record {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    observable: String,
    n: usize,
    m: usize,
    boundary_dr: usize,
    cut_edges: usize,
    solver_rel_residual: Option<f64>,
    pre_sym_max_asym: Option<f64>,
    gap_stats_raw: GapRatioStats,
    unfiltered_gap_stats_raw: Option<GapRatioStats>,
    long_range: Option<LongRangeStats>,
}

#[derive(Clone, Debug, Serialize)]
struct Round2Output {
    metadata: Round2Metadata,
    records: Vec<Round2Record>,
}

#[derive(Clone, Debug, Serialize)]
struct Round2RecordTiming {
    group_label: String,
    condition: String,
    observable: String,
    factor_solve_seconds: f64,
    evd_seconds: f64,
    solve_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round2Timings {
    binary: String,
    total_wall_seconds: f64,
    records: Vec<Round2RecordTiming>,
}

fn print_record(rec: &Round2Record, solve_seconds: f64) {
    let gs = &rec.gap_stats_raw;
    let res_s = rec
        .solver_rel_residual
        .map(|r| format!("res={r:.2e}"))
        .unwrap_or_else(|| "res=N/A     ".to_string());
    if let Some(lr) = &rec.long_range {
        let w2 = lr.w_points[1].w_theta;
        let w6 = lr.w_points[5].w_theta;
        let w10 = lr.w_points[9].w_theta;
        let r1_th = lr.rk_points[0].mean_r_theta;
        let r4_th = lr.rk_points[3].mean_r_theta;
        let r8_th = lr.rk_points[7].mean_r_theta;
        let z_sg = fmt_opt_f64(lr.z_slope_goe, 2);
        let z_su = fmt_opt_f64(lr.z_slope_gue, 2);
        println!(
            "  {:<18} | {:<18} | {:<8} | N={:>4} M={:>4} |dR|={:>4} null={:>3} degen={:.4} | <r>_raw={:.5}±{:.5} <r>_th={:.5} | W(2,6,10)=({:.3},{:.3},{:.3}) | slope_W={:.4}±{:.4} (zG={:>6}, zU={:>6}, raw={:.3}) | r(4,8)=({:.4},{:.4}) | {} | t={:.2}s",
            rec.group_label,
            rec.condition,
            rec.observable,
            rec.n,
            rec.m,
            rec.boundary_dr,
            gs.null_kernel_count,
            gs.degeneracy_fraction,
            gs.mean_r,
            gs.se_jack,
            r1_th,
            w2,
            w6,
            w10,
            lr.slope_w,
            lr.se_jack_slope_w,
            if z_sg.is_empty() { "N/A" } else { &z_sg },
            if z_su.is_empty() { "N/A" } else { &z_su },
            lr.slope_w_raw,
            r4_th,
            r8_th,
            res_s,
            solve_seconds
        );
    } else {
        println!(
            "  {:<18} | {:<18} | {:<8} | N={:>4} M={:>4} |dR|={:>4} null={:>3} degen={:.4} | <r>_raw={:.5}±{:.5} (z_GOE={}, z_GUE={}) | long_range=N/A (degenerate closed bulk) | {} | t={:.2}s",
            rec.group_label,
            rec.condition,
            rec.observable,
            rec.n,
            rec.m,
            rec.boundary_dr,
            gs.null_kernel_count,
            gs.degeneracy_fraction,
            gs.mean_r,
            gs.se_jack,
            fmt_opt_f64(gs.z_goe, 2),
            fmt_opt_f64(gs.z_gue, 2),
            res_s,
            solve_seconds
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn push_schur_pair(
    records: &mut Vec<Round2Record>,
    timings: &mut Vec<Round2RecordTiming>,
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    fold: SchurFoldResult,
    rk_bench: &[RkBenchmarkPoint],
) {
    let (heff_gap, _) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
    let heff_lr = compute_long_range_stats(&fold.h_eff_eigenvalues, false, rk_bench);

    let (sig_gap, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
    let (sig_gap_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);
    let sig_lr = compute_long_range_stats(&fold.sigma_dr_eigenvalues, true, rk_bench);

    let t_heff = fold.factor_solve_seconds + fold.h_eff_evd_seconds;
    let rec_heff = Round2Record {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        observable: "H_eff".to_string(),
        n,
        m: fold.m,
        boundary_dr: fold.boundary_size,
        cut_edges: fold.cut_edge_count,
        solver_rel_residual: Some(fold.solver_rel_residual),
        pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
        gap_stats_raw: heff_gap,
        unfiltered_gap_stats_raw: None,
        long_range: Some(heff_lr),
    };
    print_record(&rec_heff, t_heff);
    timings.push(Round2RecordTiming {
        group_label: rec_heff.group_label.clone(),
        condition: rec_heff.condition.clone(),
        observable: rec_heff.observable.clone(),
        factor_solve_seconds: fold.factor_solve_seconds,
        evd_seconds: fold.h_eff_evd_seconds,
        solve_seconds: t_heff,
    });
    records.push(rec_heff);

    let t_sig = fold.factor_solve_seconds + fold.sigma_dr_evd_seconds;
    let rec_sig = Round2Record {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        observable: "Sigma_dR".to_string(),
        n,
        m: fold.m,
        boundary_dr: fold.boundary_size,
        cut_edges: fold.cut_edge_count,
        solver_rel_residual: Some(fold.solver_rel_residual),
        pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
        gap_stats_raw: sig_gap,
        unfiltered_gap_stats_raw: Some(sig_gap_unfilt),
        long_range: Some(sig_lr),
    };
    print_record(&rec_sig, t_sig);
    timings.push(Round2RecordTiming {
        group_label: rec_sig.group_label.clone(),
        condition: rec_sig.condition.clone(),
        observable: rec_sig.observable.clone(),
        factor_solve_seconds: fold.factor_solve_seconds,
        evd_seconds: fold.sigma_dr_evd_seconds,
        solve_seconds: t_sig,
    });
    records.push(rec_sig);
}

fn main() {
    let total_t0 = Instant::now();
    let w_bench = w_benchmarks();
    let rk_bench = rk_benchmarks();

    println!("==============================================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Round 2 Pre-Registered Falsification Experiment");
    println!(
        "  Track 1: PSL(2, F_q), q in {:?} (C & D on R_inc) + Composite Cut-Key (4,6,8,9) Control at q = 23",
        TRACK1_PRIMES
    );
    println!(
        "  Track 2: Prime-Free Composite Ring Ladder SL(2, Z/mZ)/{{+-I}}, m in {:?} (A, C, D on R_comp)",
        TRACK2_MODULI
    );
    println!(
        "  Unfolding-Free Cayley Phase Map: theta_j = 2 * atan(lambda_j); W_theta(k) fit k in {W_FIT_K_MIN}..={W_FIT_K_MAX}; E_0 = {E0_SHIFT}"
    );
    println!(
        "  Benchmarks: slope_W GOE={SIGMA2_SLOPE_GOE:.5}, GUE={SIGMA2_SLOPE_GUE:.5}; W_Poi(10)={:.4}, W_GOE(10)={:.4}, W_GUE(10)={:.4}",
        w_bench[9].w_poi, w_bench[9].w_goe_asymp, w_bench[9].w_gue_asymp
    );
    println!("==============================================================================================================");

    let mut records: Vec<Round2Record> = Vec::new();
    let mut timings: Vec<Round2RecordTiming> = Vec::new();

    // =========================================================================
    // TRACK 1: PSL(2, F_q) Long-Range Hyperuniformity + q = 23 Composite-Key Control
    // =========================================================================
    println!("\n=== TRACK 1: PSL(2, F_q) Unfolding-Free Long-Range Diagnostics & q=23 Composite-Key Control ===");
    for &q in &TRACK1_PRIMES {
        let g = PslGraph::new(q);
        let n = g.n();
        let label = format!("PSL(2,F_{q})");
        let cut_inc = incommensurate_cut(&g);

        let fold_c = schur_fold_eigenvalues_neighbors(&g.neighbors, &cut_inc, WeightScheme::Real);
        push_schur_pair(
            &mut records,
            &mut timings,
            "track1_prime_field",
            &label,
            q,
            "C_real_inc",
            n,
            fold_c,
            &rk_bench,
        );

        let fold_d = schur_fold_eigenvalues_neighbors(&g.neighbors, &cut_inc, WeightScheme::Chiral);
        push_schur_pair(
            &mut records,
            &mut timings,
            "track1_prime_field",
            &label,
            q,
            "D_chiral_inc",
            n,
            fold_d,
            &rk_bench,
        );

        if q == 23 {
            println!("  --- q = 23 Composite Cut-Key Control S_comp(x) = 4a + 6b + 8c + 9d ---");
            let cut_comp = composite_cut_psl(&g);
            let fold_cc =
                schur_fold_eigenvalues_neighbors(&g.neighbors, &cut_comp, WeightScheme::Real);
            push_schur_pair(
                &mut records,
                &mut timings,
                "track1_comp_key",
                &label,
                q,
                "C_comp_key",
                n,
                fold_cc,
                &rk_bench,
            );

            let fold_dc =
                schur_fold_eigenvalues_neighbors(&g.neighbors, &cut_comp, WeightScheme::Chiral);
            push_schur_pair(
                &mut records,
                &mut timings,
                "track1_comp_key",
                &label,
                q,
                "D_comp_key",
                n,
                fold_dc,
                &rk_bench,
            );
        }
    }

    // =========================================================================
    // TRACK 2: 100% Prime-Free Composite Ring Ladder SL(2, Z / mZ) / {+-I}
    // =========================================================================
    println!("\n=== TRACK 2: 100% Prime-Free Composite Ring Ladder SL(2, Z / mZ) / {{+-I}} (m in [16, 20, 24]) ===");
    for &m in &TRACK2_MODULI {
        let g = CompositeRingGraph::new(m);
        let n = g.n();
        let label = sl2_ring_label(m);
        println!("\n--- Composite Modulus m = {m} ({label}, N = {n}, M = {}) ---", n / 2);

        let full_res = full_bulk_eigenvalues_neighbors(&g.neighbors, WeightScheme::Chiral);
        let (a_gap, _) = compute_gap_ratio_stats(&full_res.eigenvalues, false);
        let rec_a = Round2Record {
            track: "track2_comp_ring".to_string(),
            group_label: label.clone(),
            modulus: m,
            condition: "A_comp_ring".to_string(),
            observable: "H".to_string(),
            n,
            m: n,
            boundary_dr: 0,
            cut_edges: 0,
            solver_rel_residual: None,
            pre_sym_max_asym: Some(0.0),
            gap_stats_raw: a_gap,
            unfiltered_gap_stats_raw: None,
            long_range: None,
        };
        print_record(&rec_a, full_res.solve_seconds);
        timings.push(Round2RecordTiming {
            group_label: rec_a.group_label.clone(),
            condition: rec_a.condition.clone(),
            observable: rec_a.observable.clone(),
            factor_solve_seconds: 0.0,
            evd_seconds: full_res.solve_seconds,
            solve_seconds: full_res.solve_seconds,
        });
        records.push(rec_a);

        let cut_comp = composite_cut_ring(&g);

        let fold_c = schur_fold_eigenvalues_neighbors(&g.neighbors, &cut_comp, WeightScheme::Real);
        push_schur_pair(
            &mut records,
            &mut timings,
            "track2_comp_ring",
            &label,
            m,
            "C_comp_ring",
            n,
            fold_c,
            &rk_bench,
        );

        let fold_d = schur_fold_eigenvalues_neighbors(&g.neighbors, &cut_comp, WeightScheme::Chiral);
        push_schur_pair(
            &mut records,
            &mut timings,
            "track2_comp_ring",
            &label,
            m,
            "D_comp_ring",
            n,
            fold_d,
            &rk_bench,
        );
    }

    let total_wall_seconds = total_t0.elapsed().as_secs_f64();
    let output = Round2Output {
        metadata: Round2Metadata {
            experiment_name:
                "Incommensurate-Cut Conjecture (Conjecture 1) — Round 2 Pre-Registered Experiment"
                    .to_string(),
            track1_primes: TRACK1_PRIMES.to_vec(),
            track2_composite_moduli: TRACK2_MODULI.to_vec(),
            e0_shift: E0_SHIFT,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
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
        records,
    };

    let results_dir = Path::new("results");
    fs::create_dir_all(results_dir).expect("Failed to ensure results/");

    // 1. results/round2_metrics.json
    let json_str = serde_json::to_string_pretty(&output).expect("JSON serialization failed");
    fs::write(results_dir.join("round2_metrics.json"), json_str)
        .expect("Failed to write results/round2_metrics.json");

    // 2. results/round2_summary.csv (deterministic, timing-free, RFC-4180 escaped)
    let mut sum_w = BufWriter::new(
        File::create(results_dir.join("round2_summary.csv"))
            .expect("Failed to create results/round2_summary.csv"),
    );
    writeln!(
        sum_w,
        "track,group_label,modulus,condition,observable,N,M,boundary_dR,cut_edges,solver_rel_residual,null_kernel_count,degeneracy_fraction,D_active,K_ratios_raw,mean_r_raw,se_jack_r_raw,z_Poi_raw,z_GOE_raw,z_GUE_raw,unfiltered_mean_r_raw,mean_r_theta,se_jack_r_theta,W_theta_2,W_theta_6,W_theta_10,se_jack_W10,slope_W,se_jack_slope_W,z_slope_GOE,z_slope_GUE,r2_W,slope_W_raw,se_jack_slope_W_raw"
    )
    .unwrap();
    for rec in &output.records {
        let gs = &rec.gap_stats_raw;
        let unfilt_r = rec.unfiltered_gap_stats_raw.as_ref().map(|u| u.mean_r);
        let lr = rec.long_range.as_ref();
        writeln!(
            sum_w,
            "{},{},{},{},{},{},{},{},{},{},{},{:.8},{},{},{:.8},{:.8},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            csv_escape(&rec.track),
            csv_escape(&rec.group_label),
            rec.modulus,
            csv_escape(&rec.condition),
            csv_escape(&rec.observable),
            rec.n,
            rec.m,
            rec.boundary_dr,
            rec.cut_edges,
            fmt_opt_sci(rec.solver_rel_residual),
            gs.null_kernel_count,
            gs.degeneracy_fraction,
            gs.d_active,
            gs.k_ratios,
            gs.mean_r,
            gs.se_jack,
            fmt_opt_f64(gs.z_poi, 4),
            fmt_opt_f64(gs.z_goe, 4),
            fmt_opt_f64(gs.z_gue, 4),
            fmt_opt_f64(unfilt_r, 8),
            fmt_opt_f64(lr.map(|x| x.rk_points[0].mean_r_theta), 8),
            fmt_opt_f64(lr.map(|x| x.rk_points[0].se_jack_r_theta), 8),
            fmt_opt_f64(lr.map(|x| x.w_points[1].w_theta), 8),
            fmt_opt_f64(lr.map(|x| x.w_points[5].w_theta), 8),
            fmt_opt_f64(lr.map(|x| x.w_points[9].w_theta), 8),
            fmt_opt_f64(lr.map(|x| x.w_points[9].se_jack_w_theta), 8),
            fmt_opt_f64(lr.map(|x| x.slope_w), 8),
            fmt_opt_f64(lr.map(|x| x.se_jack_slope_w), 8),
            fmt_opt_f64(lr.and_then(|x| x.z_slope_goe), 4),
            fmt_opt_f64(lr.and_then(|x| x.z_slope_gue), 4),
            fmt_opt_f64(lr.map(|x| x.r2_w), 6),
            fmt_opt_f64(lr.map(|x| x.slope_w_raw), 8),
            fmt_opt_f64(lr.map(|x| x.se_jack_slope_w_raw), 8)
        )
        .unwrap();
    }
    sum_w.flush().unwrap();

    // 3. results/round2_W_curves.csv
    let mut w_csv = BufWriter::new(
        File::create(results_dir.join("round2_W_curves.csv"))
            .expect("Failed to create results/round2_W_curves.csv"),
    );
    writeln!(
        w_csv,
        "track,group_label,modulus,condition,observable,k,ln_k,n_stencils,W_theta,se_jack_W_theta,W_raw,se_jack_W_raw,W_Poi_exact,W_GOE_asymp,W_GUE_asymp"
    )
    .unwrap();
    for rec in &output.records {
        if let Some(lr) = &rec.long_range {
            for pt in &lr.w_points {
                let wb = &w_bench[pt.k - 1];
                writeln!(
                    w_csv,
                    "{},{},{},{},{},{},{:.8},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8}",
                    csv_escape(&rec.track),
                    csv_escape(&rec.group_label),
                    rec.modulus,
                    csv_escape(&rec.condition),
                    csv_escape(&rec.observable),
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
    w_csv.flush().unwrap();

    // 4. results/round2_rk_curves.csv
    let mut rk_csv = BufWriter::new(
        File::create(results_dir.join("round2_rk_curves.csv"))
            .expect("Failed to create results/round2_rk_curves.csv"),
    );
    writeln!(
        rk_csv,
        "track,group_label,modulus,condition,observable,k,n_stencils,mean_r_theta,se_jack_r_theta,z_Poi,z_GOE,z_GUE,r_Poi_bench,r_Tekur_GOE,r_Tekur_GUE"
    )
    .unwrap();
    for rec in &output.records {
        if let Some(lr) = &rec.long_range {
            for pt in &lr.rk_points {
                let rb = &rk_bench[pt.k - 1];
                writeln!(
                    rk_csv,
                    "{},{},{},{},{},{},{},{:.8},{:.8},{},{},{},{:.8},{:.8},{:.8}",
                    csv_escape(&rec.track),
                    csv_escape(&rec.group_label),
                    rec.modulus,
                    csv_escape(&rec.condition),
                    csv_escape(&rec.observable),
                    pt.k,
                    pt.n_stencils,
                    pt.mean_r_theta,
                    pt.se_jack_r_theta,
                    fmt_opt_f64(pt.z_poi, 4),
                    fmt_opt_f64(pt.z_goe, 4),
                    fmt_opt_f64(pt.z_gue, 4),
                    rb.r_poi,
                    rb.r_tekur_goe,
                    rb.r_tekur_gue
                )
                .unwrap();
            }
        }
    }
    rk_csv.flush().unwrap();

    write_timing_json(
        "round2",
        &Round2Timings {
            binary: "round2".to_string(),
            total_wall_seconds,
            records: timings,
        },
    );

    println!("\n==============================================================================================================");
    println!("Round 2 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round2_metrics.json");
    println!("Saved: results/round2_summary.csv");
    println!("Saved: results/round2_W_curves.csv");
    println!("Saved: results/round2_rk_curves.csv");
    println!("Saved: logs/timings/round2.json");
    println!("==============================================================================================================");
}
