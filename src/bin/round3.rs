use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::core::group::{
    algebraic_borel_cut, composite_cut_psl, composite_cut_ring, incommensurate_cut,
    sl2_ring_label, CompositeRingGraph, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::core::io::{csv_escape, fmt_opt_f64, write_timing_json};
use incommensurate_cut_experiment::core::linalg::{
    E0_SHIFT, MAX_EVD_ORTHO_ERROR, MAX_EVD_RECON_RESIDUAL, MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::core::partition::CutPartition;
use incommensurate_cut_experiment::part1_spectral::eigen_stats::{
    schur_fold_full_evd, BathColumnStats, EigenVectorStats, CAYLEY_BAND_EDGE, PT_HIST_BINS,
    PT_HIST_DX, PT_NODAL_THRESHOLD, PT_TAIL_THRESHOLD,
};
use serde::Serialize;

const TRACK1_PRIMES: [u32; 4] = [13, 17, 19, 23];
const TRACK2_MODULI: [u32; 3] = [16, 20, 24];

#[derive(Clone, Debug, Serialize)]
struct Round3Metadata {
    experiment_name: String,
    track1_primes: Vec<u32>,
    track2_composite_moduli: Vec<u32>,
    e0_shift: f64,
    cayley_band_edge: f64,
    pt_nodal_threshold: f64,
    pt_tail_threshold: f64,
    pt_hist_bins: usize,
    pt_hist_dx: f64,
    max_solver_residual_threshold: f64,
    max_evd_recon_threshold: f64,
    max_evd_ortho_threshold: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round3FoldRecord {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    m: usize,
    boundary_dr: usize,
    cut_edges: usize,
    solver_rel_residual: f64,
    sigma_pre_sym_max_asym: f64,
    heff_pre_sym_max_asym: f64,
    sigma_evd_recon_res: f64,
    sigma_evd_ortho_err: f64,
    heff_evd_recon_res: f64,
    heff_evd_ortho_err: f64,
    sigma_stats: EigenVectorStats,
    heff_stats: EigenVectorStats,
    bath_stats: BathColumnStats,
}

#[derive(Clone, Debug, Serialize)]
struct Round3Output {
    metadata: Round3Metadata,
    folds: Vec<Round3FoldRecord>,
}

#[derive(Clone, Debug, Serialize)]
struct Round3FoldTiming {
    group_label: String,
    condition: String,
    factor_solve_seconds: f64,
    sigma_evd_seconds: f64,
    heff_evd_seconds: f64,
    total_fold_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round3Timings {
    binary: String,
    total_wall_seconds: f64,
    folds: Vec<Round3FoldTiming>,
}

#[allow(clippy::too_many_arguments)]
fn run_one_fold(
    folds: &mut Vec<Round3FoldRecord>,
    timings: &mut Vec<Round3FoldTiming>,
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) {
    let out = schur_fold_full_evd(neighbors, cut, scheme, export_sigma_hist);
    let total_fold_seconds = out.factor_solve_seconds + out.sigma_evd_seconds + out.heff_evd_seconds;

    let s = &out.sigma_stats;
    let h = &out.heff_stats;
    let b = &out.bath_stats;
    let inb = h
        .i2_tilde_inband_mean
        .map(|v| format!("{v:.4}"))
        .unwrap_or_else(|| "N/A".to_string());

    println!(
        "  {:<18} | {:<13} | Sigma_dR (B={:>4}, D_act={:>4}, min_p={:.3}) | I2={:.4}±{:.4} I3={:.3}±{:.3} dS={:.4}±{:.4} | nod={:.4} tail={:.4} KS(U/O)=({:.4}/{:.4}) | Q_T={:.5} (pred={:.5}) | evd=({:.1e},{:.1e}) | t={:.2}s",
        group_label,
        condition,
        s.dim_b,
        s.d_active,
        s.min_p_u,
        s.i2_tilde_mean,
        s.i2_tilde_se_jack,
        s.i3_tilde_mean,
        s.i3_tilde_se_jack,
        s.ds_tilde_mean,
        s.ds_tilde_se_jack,
        s.f_nodal,
        s.f_tail,
        s.ks_gue,
        s.ks_goe,
        s.q_t_mean,
        s.benchmarks.q_t_gue_exact,
        out.sigma_evd_recon_res,
        out.sigma_evd_ortho_err,
        out.sigma_evd_seconds
    );
    println!(
        "  {:<18} | {:<13} | H_eff    (M={:>4})                      | I2={:.4}±{:.4} (inb={}) I3={:.3}±{:.3} dS={:.4}±{:.4} | nod={:.4} tail={:.4} KS(U/O)=({:.4}/{:.4}) | Q_T={:.5} | evd=({:.1e},{:.1e}) | t={:.2}s",
        group_label,
        condition,
        h.dim_b,
        h.i2_tilde_mean,
        h.i2_tilde_se_jack,
        inb,
        h.i3_tilde_mean,
        h.i3_tilde_se_jack,
        h.ds_tilde_mean,
        h.ds_tilde_se_jack,
        h.f_nodal,
        h.f_tail,
        h.ks_gue,
        h.ks_goe,
        h.q_t_mean,
        out.heff_evd_recon_res,
        out.heff_evd_ortho_err,
        out.heff_evd_seconds
    );
    println!(
        "  {:<18} | {:<13} | E5 Bath  (M={:>4}, |dR|={:>4})          | bath_I2={:.4}±{:.4} | bath_nod={:.4} bath_tail={:.4} | bath_Q_T={:.5} | res={:.2e} | fold_t={:.2}s",
        group_label,
        condition,
        b.m_ext,
        b.boundary_dr,
        b.bath_i2_mean,
        b.bath_i2_se_jack,
        b.bath_f_nodal,
        b.bath_f_tail,
        b.bath_q_t_mean,
        out.solver_rel_residual,
        out.factor_solve_seconds
    );

    timings.push(Round3FoldTiming {
        group_label: group_label.to_string(),
        condition: condition.to_string(),
        factor_solve_seconds: out.factor_solve_seconds,
        sigma_evd_seconds: out.sigma_evd_seconds,
        heff_evd_seconds: out.heff_evd_seconds,
        total_fold_seconds,
    });

    folds.push(Round3FoldRecord {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n,
        m: out.m,
        boundary_dr: out.boundary_size,
        cut_edges: out.cut_edge_count,
        solver_rel_residual: out.solver_rel_residual,
        sigma_pre_sym_max_asym: out.sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym: out.heff_pre_sym_max_asym,
        sigma_evd_recon_res: out.sigma_evd_recon_res,
        sigma_evd_ortho_err: out.sigma_evd_ortho_err,
        heff_evd_recon_res: out.heff_evd_recon_res,
        heff_evd_ortho_err: out.heff_evd_ortho_err,
        sigma_stats: out.sigma_stats,
        heff_stats: out.heff_stats,
        bath_stats: out.bath_stats,
    });
}

fn write_obs_csv_row(
    w: &mut BufWriter<File>,
    f: &Round3FoldRecord,
    obs_name: &str,
    s: &EigenVectorStats,
    evd_recon: f64,
    evd_ortho: f64,
) {
    let bm = &s.benchmarks;
    writeln!(
        w,
        "{},{},{},{},{},{},{},{},{},{},{:.6},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{},{},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.3e},{:.3e},{:.3e}",
        csv_escape(&f.track),
        csv_escape(&f.group_label),
        f.modulus,
        csv_escape(&f.condition),
        csv_escape(obs_name),
        f.n,
        f.m,
        s.dim_b,
        s.d_active,
        s.null_kernel_count,
        s.min_p_u,
        s.ipr_raw_mean,
        s.ipr_raw_se_jack,
        bm.ipr_raw_gue_pred,
        bm.ipr_raw_goe_pred,
        s.i2_tilde_mean,
        s.i2_tilde_se_jack,
        bm.i2_gue_exact,
        bm.i2_goe_exact,
        fmt_opt_f64(s.i2_tilde_inband_mean, 8),
        fmt_opt_f64(s.i2_tilde_inband_se_jack, 8),
        s.k_ev_inband.map(|v| v.to_string()).unwrap_or_default(),
        s.i3_tilde_mean,
        s.i3_tilde_se_jack,
        bm.i3_gue_exact,
        bm.i3_goe_exact,
        s.ds_tilde_mean,
        s.ds_tilde_se_jack,
        bm.ds_gue_exact,
        bm.ds_goe_exact,
        s.pool_x_mean,
        s.f_nodal,
        s.f_tail,
        s.ks_gue,
        s.ks_goe,
        s.q_t_mean,
        s.q_t_se_jack,
        bm.q_t_gue_exact,
        f.solver_rel_residual,
        evd_recon,
        evd_ortho
    )
    .unwrap();
}

fn main() {
    let total_t0 = Instant::now();
    println!("========================================================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Round 3 Eigenvector, Born-Weight & Porter-Thomas Falsification Experiment");
    println!(
        "  Track 1: PSL(2, F_q), q in {:?} (B_alg, C_real_inc, D_chiral_inc) + q=23 Composite-Key (C_comp_key, D_comp_key)",
        TRACK1_PRIMES
    );
    println!(
        "  Track 2: Prime-Free Composite Ring Ladder SL(2, Z/mZ)/{{+-I}}, m in {:?} (C_comp_ring, D_comp_ring)",
        TRACK2_MODULI
    );
    println!("  Observables: Sigma_dR (active |lambda|>=1e-10), H_eff (full 70% bulk + in-band |lambda|<=2*sqrt(5)), E5 Bath X columns");
    println!("  Shift E_0 = {E0_SHIFT}; Nodal x < {PT_NODAL_THRESHOLD}; Tail x > {PT_TAIL_THRESHOLD}; Zero PRNGs.");
    println!("========================================================================================================================");

    let mut folds: Vec<Round3FoldRecord> = Vec::new();
    let mut timings: Vec<Round3FoldTiming> = Vec::new();

    // =========================================================================
    // TRACK 1: PSL(2, F_q)
    // =========================================================================
    println!("\n=== TRACK 1: PSL(2, F_q) Eigenvector & Bath Sweep ===");
    for &q in &TRACK1_PRIMES {
        let g = PslGraph::new(q);
        let n = g.n();
        let label = format!("PSL(2,F_{q})");
        println!("\n--- Prime q = {q} (N = {n}, M = {}) ---", n / 2);

        let cut_alg = algebraic_borel_cut(&g);
        let cut_inc = incommensurate_cut(&g);

        run_one_fold(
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
        );
        run_one_fold(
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
            q == 23,
        );
        run_one_fold(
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
            q == 23,
        );

        if q == 23 {
            println!("  --- q = 23 Composite Cut-Key Control S_comp(x) = 4a + 6b + 8c + 9d ---");
            let cut_comp = composite_cut_psl(&g);
            run_one_fold(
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
            );
            run_one_fold(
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
            );
        }
    }

    // =========================================================================
    // TRACK 2: 100% Prime-Free Composite Ring Ladder SL(2, Z / mZ) / {+-I}
    // =========================================================================
    println!("\n=== TRACK 2: Zero-Prime Composite Ring Ladder SL(2, Z / mZ) / {{+-I}} ===");
    for &m in &TRACK2_MODULI {
        let g = CompositeRingGraph::new(m);
        let n = g.n();
        let label = sl2_ring_label(m);
        println!("\n--- Composite Modulus m = {m} ({label}, N = {n}, M = {}) ---", n / 2);

        let cut_comp = composite_cut_ring(&g);

        run_one_fold(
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
            m == 24,
        );
        run_one_fold(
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
            m == 24,
        );
    }

    let total_wall_seconds = total_t0.elapsed().as_secs_f64();
    let output = Round3Output {
        metadata: Round3Metadata {
            experiment_name:
                "Incommensurate-Cut Conjecture (Conjecture 1) — Round 3 Eigenvector & Born-Weight Experiment"
                    .to_string(),
            track1_primes: TRACK1_PRIMES.to_vec(),
            track2_composite_moduli: TRACK2_MODULI.to_vec(),
            e0_shift: E0_SHIFT,
            cayley_band_edge: CAYLEY_BAND_EDGE,
            pt_nodal_threshold: PT_NODAL_THRESHOLD,
            pt_tail_threshold: PT_TAIL_THRESHOLD,
            pt_hist_bins: PT_HIST_BINS,
            pt_hist_dx: PT_HIST_DX,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
            max_evd_recon_threshold: MAX_EVD_RECON_RESIDUAL,
            max_evd_ortho_threshold: MAX_EVD_ORTHO_ERROR,
        },
        folds,
    };

    let results_dir = Path::new("results");
    fs::create_dir_all(results_dir).expect("Failed to ensure results/");

    // 1. results/round3_metrics.json
    let json_str = serde_json::to_string_pretty(&output).expect("JSON serialization failed");
    fs::write(results_dir.join("round3_metrics.json"), json_str)
        .expect("Failed to write results/round3_metrics.json");

    // 2. results/round3_summary.csv (deterministic, timing-free, RFC-4180 escaped)
    let mut csv_w = BufWriter::new(
        File::create(results_dir.join("round3_summary.csv"))
            .expect("Failed to create results/round3_summary.csv"),
    );
    writeln!(
        csv_w,
        "track,group_label,modulus,condition,observable,N,M,B,D_act,null_kernel_count,min_p_u,ipr_raw_mean,ipr_raw_se_jack,ipr_raw_gue_pred,ipr_raw_goe_pred,i2_tilde_mean,i2_tilde_se_jack,i2_gue_exact,i2_goe_exact,i2_tilde_inband_mean,i2_tilde_inband_se_jack,k_ev_inband,i3_tilde_mean,i3_tilde_se_jack,i3_gue_exact,i3_goe_exact,ds_tilde_mean,ds_tilde_se_jack,ds_gue_exact,ds_goe_exact,pool_x_mean,f_nodal,f_tail,ks_gue,ks_goe,q_t_mean,q_t_se_jack,q_t_gue_exact,solver_rel_residual,evd_recon_res,evd_ortho_err"
    )
    .unwrap();
    for f in &output.folds {
        write_obs_csv_row(
            &mut csv_w,
            f,
            "Sigma_dR",
            &f.sigma_stats,
            f.sigma_evd_recon_res,
            f.sigma_evd_ortho_err,
        );
        write_obs_csv_row(
            &mut csv_w,
            f,
            "H_eff",
            &f.heff_stats,
            f.heff_evd_recon_res,
            f.heff_evd_ortho_err,
        );
    }
    csv_w.flush().unwrap();

    // 3. results/round3_pt_histograms.csv
    let mut hist_w = BufWriter::new(
        File::create(results_dir.join("round3_pt_histograms.csv"))
            .expect("Failed to create results/round3_pt_histograms.csv"),
    );
    writeln!(
        hist_w,
        "track,group_label,modulus,condition,observable,D_act,bin_idx,x_lo,x_hi,x_mid,count,pdf_emp,pdf_gue_exact,pdf_goe_exact"
    )
    .unwrap();
    for f in &output.folds {
        if let Some(bins) = &f.sigma_stats.histogram {
            for bin in bins {
                writeln!(
                    hist_w,
                    "{},{},{},{},Sigma_dR,{},{},{:.2},{:.2},{:.3},{},{:.8},{:.8},{:.8}",
                    csv_escape(&f.track),
                    csv_escape(&f.group_label),
                    f.modulus,
                    csv_escape(&f.condition),
                    f.sigma_stats.d_active,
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
    hist_w.flush().unwrap();

    write_timing_json(
        "round3",
        &Round3Timings {
            binary: "round3".to_string(),
            total_wall_seconds,
            folds: timings,
        },
    );

    println!("\n========================================================================================================================");
    println!("Round 3 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round3_metrics.json");
    println!("Saved: results/round3_summary.csv");
    println!("Saved: results/round3_pt_histograms.csv");
    println!("Saved: logs/timings/round3.json");
    println!("========================================================================================================================");
}
