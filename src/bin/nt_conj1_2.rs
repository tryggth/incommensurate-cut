use std::fs;
use std::path::Path;
use std::time::Instant;

use faer::c64;
use incommensurate_cut_experiment::core::io::{csv_escape, fmt_opt_f64, fmt_opt_sci, write_timing_json};
use incommensurate_cut_experiment::core::linalg::E0_SHIFT;
use incommensurate_cut_experiment::core::stats::{
    R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use incommensurate_cut_experiment::nt_carry::graphs::{
    build_allint_bs_s2, build_odometer_torus3, build_smooth_graph, find_m_for_target_boundary,
    GraphTelemetry, NtGraph, SmoothOrdMode,
};
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::nt_carry::{
    analyze_hermitian_operator, assemble_dirichlet_gcc_c64, OperatorSpectralReport,
};
use incommensurate_cut_experiment::part1_spectral::long_range::rk_benchmarks;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
struct BenchmarksSummary {
    e0_shift: f64,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    slope_w_goe: f64,
    slope_w_gue: f64,
    i2_goe_exact: f64,
    i2_gue_exact: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Track1Record {
    scale_label: String,
    m_target: usize,
    telemetry: GraphTelemetry,
    solver_rel_residual: f64,
    sigma_frob: f64,
    sigma_asym_frob: f64,
    sigma_rel_asym_frob: f64,
    sigma_pre_sym_max_asym: f64,
    heff_pre_sym_max_asym: f64,
    operators: Vec<OperatorSpectralReport>,
}

#[derive(Clone, Debug, Serialize)]
struct Track2Record {
    target_dr: usize,
    telemetry: GraphTelemetry,
    solver_rel_residual: f64,
    sigma_frob: f64,
    sigma_asym_frob: f64,
    sigma_rel_asym_frob: f64,
    sigma_pre_sym_max_asym: f64,
    sigma_dr: OperatorSpectralReport,
}

#[derive(Clone, Debug, Serialize)]
struct NtMetricsReport {
    experiment_id: String,
    prng_count: usize,
    tuned_parameter_count: usize,
    benchmarks: BenchmarksSummary,
    track1_matched_bulk: Vec<Track1Record>,
    track2_matched_boundary: Vec<Track2Record>,
}

#[derive(Clone, Debug, Serialize)]
struct RunTimingEntry {
    track: String,
    condition: String,
    scale_param: usize,
    build_secs: f64,
    sparse_factor_secs: f64,
    sparse_solve_secs: f64,
    evd_secs: f64,
}

#[derive(Clone, Debug, Serialize)]
struct NtTimingPayload {
    total_wall_secs: f64,
    entries: Vec<RunTimingEntry>,
}

fn rho_for_prime(rho_list: &[(u32, f64)], p: u32) -> Option<f64> {
    rho_list.iter().find(|&&(q, _)| q == p).map(|&(_, r)| r)
}

fn build_track1_condition(cond_idx: usize, scale_idx: usize) -> (String, usize, NtGraph) {
    let m_std = [1024usize, 2048, 4096][scale_idx];
    let l_torus = [13usize, 16, 20][scale_idx];

    match cond_idx {
        0 => (
            format!("M={m_std}"),
            m_std,
            build_smooth_graph("A_PureMult_S3", &[2, 3, 5], m_std, SmoothOrdMode::None),
        ),
        1 => {
            let g = build_odometer_torus3(l_torus);
            let m_act = g.m_interior;
            (format!("L={l_torus}(M={m_act})"), m_act, g)
        }
        2 => (
            format!("M={m_std}"),
            m_std,
            build_smooth_graph(
                "C_FiberCarry_2of3",
                &[2, 3, 5],
                m_std,
                SmoothOrdMode::FiberDropLast,
            ),
        ),
        3 => (
            format!("M={m_std}"),
            m_std,
            build_smooth_graph(
                "D1_TwoPrime_S2",
                &[2, 3],
                m_std,
                SmoothOrdMode::GlobalArchimedean,
            ),
        ),
        4 => (
            format!("M={m_std}"),
            m_std,
            build_smooth_graph(
                "D2_ThreePrime_S3",
                &[2, 3, 5],
                m_std,
                SmoothOrdMode::GlobalArchimedean,
            ),
        ),
        5 => (
            format!("M={m_std}"),
            m_std,
            build_smooth_graph(
                "D3_FourPrime_S4",
                &[2, 3, 5, 7],
                m_std,
                SmoothOrdMode::GlobalArchimedean,
            ),
        ),
        6 => (format!("M={m_std}"), m_std, build_allint_bs_s2(m_std)),
        _ => unreachable!(),
    }
}

fn append_operator_csv_cols(fields: &mut Vec<String>, op: &OperatorSpectralReport) {
    fields.push(csv_escape(&op.operator));
    fields.push(op.dim.to_string());
    fields.push(op.k_ev.to_string());
    fields.push(op.null_kernel_count.to_string());
    fields.push(op.d_active.to_string());
    fields.push(format!("{:.6}", op.degeneracy_fraction_filtered));
    fields.push(format!("{:.6}", op.degeneracy_fraction_raw));
    fields.push(format!("{:.6}", op.mean_r));
    fields.push(format!("{:.6}", op.se_r));
    fields.push(fmt_opt_f64(op.z_poi, 3));
    fields.push(fmt_opt_f64(op.z_goe, 3));
    fields.push(fmt_opt_f64(op.z_gue, 3));
    fields.push(fmt_opt_f64(op.w10_theta, 6));
    fields.push(fmt_opt_f64(op.w10_theta_se, 6));
    fields.push(fmt_opt_f64(op.slope_w, 6));
    fields.push(fmt_opt_f64(op.slope_w_se, 6));
    fields.push(fmt_opt_f64(op.i2_tilde_mean, 6));
    fields.push(fmt_opt_f64(op.i2_tilde_se, 6));
    fields.push(fmt_opt_f64(op.ipr_raw_mean, 6));
    fields.push(fmt_opt_f64(op.ds_tilde_mean, 6));
    fields.push(fmt_opt_f64(op.ks_goe, 6));
    fields.push(fmt_opt_f64(op.ks_gue, 6));
    fields.push(fmt_opt_f64(op.q_t_mean, 6));
}

fn write_track1_csv(path: &Path, rows: &[Track1Record]) {
    let header = [
        "track",
        "condition",
        "m_target",
        "m_actual",
        "n_total",
        "n_e",
        "d_boundary_r",
        "d_mult_boundary_r",
        "d_boundary_e",
        "cut_edges",
        "num_components_r",
        "gcc_size_r",
        "x_m_bits",
        "x_m_ln",
        "mean_ord_l1_jump",
        "rho_p2",
        "rho_p3",
        "rho_p5",
        "rho_p7",
        "operator",
        "dim",
        "k_ev",
        "null_kernel_count",
        "d_active",
        "degeneracy_fraction",
        "degeneracy_fraction_raw",
        "mean_r",
        "se_r",
        "z_poi",
        "z_goe",
        "z_gue",
        "w10_theta",
        "w10_theta_se",
        "slope_w",
        "slope_w_se",
        "i2_tilde_mean",
        "i2_tilde_se",
        "ipr_raw_mean",
        "ds_tilde_mean",
        "ks_goe",
        "ks_gue",
        "q_t_mean",
        "solver_rel_residual",
        "sigma_frob",
        "sigma_asym_frob",
        "sigma_rel_asym_frob",
        "evd_rel_residual",
        "evd_ortho_err",
    ];
    let mut lines = Vec::new();
    lines.push(header.join(","));

    for rec in rows {
        let t = &rec.telemetry;
        let n_e = t.n_total - t.m_interior;
        for op in &rec.operators {
            let mut fields = vec![
                "Track1".to_string(),
                csv_escape(&t.condition),
                rec.m_target.to_string(),
                t.m_interior.to_string(),
                t.n_total.to_string(),
                n_e.to_string(),
                t.d_boundary_r.to_string(),
                t.d_mult_boundary_r.to_string(),
                t.d_boundary_e.to_string(),
                t.cut_edges.to_string(),
                t.num_components_r.to_string(),
                t.gcc_size_r.to_string(),
                t.x_m_bits.to_string(),
                format!("{:.6}", t.x_m_ln),
                format!("{:.6}", t.mean_ord_l1_jump),
                fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 2), 6),
                fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 3), 6),
                fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 5), 6),
                fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 7), 6),
            ];
            append_operator_csv_cols(&mut fields, op);
            fields.push(fmt_opt_sci(Some(rec.solver_rel_residual)));
            fields.push(fmt_opt_sci(Some(rec.sigma_frob)));
            fields.push(fmt_opt_sci(Some(rec.sigma_asym_frob)));
            fields.push(fmt_opt_sci(Some(rec.sigma_rel_asym_frob)));
            fields.push(fmt_opt_sci(Some(op.evd_rel_residual)));
            fields.push(fmt_opt_sci(Some(op.evd_ortho_err)));
            debug_assert_eq!(fields.len(), header.len());
            lines.push(fields.join(","));
        }
    }

    fs::write(path, lines.join("\n") + "\n").expect("Failed to write Track I CSV");
}

fn write_track2_csv(path: &Path, rows: &[Track2Record]) {
    let header = [
        "track",
        "condition",
        "target_dr",
        "m_actual",
        "n_total",
        "n_e",
        "d_boundary_r",
        "d_mult_boundary_r",
        "d_boundary_e",
        "cut_edges",
        "x_m_bits",
        "x_m_ln",
        "mean_ord_l1_jump",
        "rho_p2",
        "rho_p3",
        "rho_p5",
        "rho_p7",
        "operator",
        "dim",
        "k_ev",
        "null_kernel_count",
        "d_active",
        "degeneracy_fraction",
        "degeneracy_fraction_raw",
        "mean_r",
        "se_r",
        "z_poi",
        "z_goe",
        "z_gue",
        "w10_theta",
        "w10_theta_se",
        "slope_w",
        "slope_w_se",
        "i2_tilde_mean",
        "i2_tilde_se",
        "ipr_raw_mean",
        "ds_tilde_mean",
        "ks_goe",
        "ks_gue",
        "q_t_mean",
        "solver_rel_residual",
        "sigma_frob",
        "sigma_asym_frob",
        "sigma_rel_asym_frob",
        "evd_rel_residual",
        "evd_ortho_err",
    ];
    let mut lines = Vec::new();
    lines.push(header.join(","));

    for rec in rows {
        let t = &rec.telemetry;
        let op = &rec.sigma_dr;
        let n_e = t.n_total - t.m_interior;
        let mut fields = vec![
            "Track2".to_string(),
            csv_escape(&t.condition),
            rec.target_dr.to_string(),
            t.m_interior.to_string(),
            t.n_total.to_string(),
            n_e.to_string(),
            t.d_boundary_r.to_string(),
            t.d_mult_boundary_r.to_string(),
            t.d_boundary_e.to_string(),
            t.cut_edges.to_string(),
            t.x_m_bits.to_string(),
            format!("{:.6}", t.x_m_ln),
            format!("{:.6}", t.mean_ord_l1_jump),
            fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 2), 6),
            fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 3), 6),
            fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 5), 6),
            fmt_opt_f64(rho_for_prime(&t.rho_comm_by_prime, 7), 6),
        ];
        append_operator_csv_cols(&mut fields, op);
        fields.push(fmt_opt_sci(Some(rec.solver_rel_residual)));
        fields.push(fmt_opt_sci(Some(rec.sigma_frob)));
        fields.push(fmt_opt_sci(Some(rec.sigma_asym_frob)));
        fields.push(fmt_opt_sci(Some(rec.sigma_rel_asym_frob)));
        fields.push(fmt_opt_sci(Some(op.evd_rel_residual)));
        fields.push(fmt_opt_sci(Some(op.evd_ortho_err)));
        debug_assert_eq!(fields.len(), header.len());
        lines.push(fields.join(","));
    }

    fs::write(path, lines.join("\n") + "\n").expect("Failed to write Track II CSV");
}

fn main() {
    let t_total = Instant::now();
    fs::create_dir_all("results").expect("create results/");
    fs::create_dir_all("logs/timings").expect("create logs/timings/");

    let rk_bench = rk_benchmarks();
    let mut timing_entries: Vec<RunTimingEntry> = Vec::new();
    let mut track1_rows: Vec<Track1Record> = Vec::new();

    println!("=== TRACK I: MATCHED BULK CUT SIZE (M in {{1024, 2048, 4096}}) ===");
    for cond_idx in 0..7 {
        for scale_idx in 0..3 {
            let t_build = Instant::now();
            let (scale_label, m_target, graph) = build_track1_condition(cond_idx, scale_idx);
            let build_secs = t_build.elapsed().as_secs_f64();
            let cond = graph.condition.clone();
            let telemetry = graph.telemetry.clone();

            println!(
                "[Track1] {} {} | N={} M={} |dR|={} (mult={}) |dE|={} comp={} gcc={} rho={:?}",
                cond,
                scale_label,
                telemetry.n_total,
                telemetry.m_interior,
                telemetry.d_boundary_r,
                telemetry.d_mult_boundary_r,
                telemetry.d_boundary_e,
                telemetry.num_components_r,
                telemetry.gcc_size_r,
                telemetry.rho_comm_by_prime
            );

            let t_evd = Instant::now();
            let (h_rr_gcc, _num_comp, _gcc_len) = assemble_dirichlet_gcc_c64(&graph);
            let rep_hrr = analyze_hermitian_operator("H_RR_gcc", h_rr_gcc.as_ref(), &rk_bench);
            drop(h_rr_gcc);

            let mut schur = compute_sparse_schur(&graph, E0_SHIFT, true);
            drop(graph);

            let rep_sigma =
                analyze_hermitian_operator("Sigma_dR", schur.sigma_dr.as_ref(), &rk_bench);
            let h_eff = schur.h_eff.take().expect("h_eff requested in Track I");
            let rep_heff = analyze_hermitian_operator("H_eff", h_eff.as_ref(), &rk_bench);
            drop(h_eff);

            let evd_secs = t_evd.elapsed().as_secs_f64() - schur.factor_seconds - schur.solve_seconds;
            for rep in [&rep_hrr, &rep_heff, &rep_sigma] {
                println!(
                    "  op={:<8} dim={:>4} active={:>4} degen={:.4} <r>={:.5}±{:.5} z_GUE={} W10={:?} I2={:?}",
                    rep.operator,
                    rep.dim,
                    rep.d_active,
                    rep.degeneracy_fraction_filtered,
                    rep.mean_r,
                    rep.se_r,
                    fmt_opt_f64(rep.z_gue, 2),
                    rep.w10_theta.map(|v| format!("{v:.4}")),
                    rep.i2_tilde_mean.map(|v| format!("{v:.4}")),
                );
            }

            timing_entries.push(RunTimingEntry {
                track: "Track1".to_string(),
                condition: cond,
                scale_param: m_target,
                build_secs,
                sparse_factor_secs: schur.factor_seconds,
                sparse_solve_secs: schur.solve_seconds,
                evd_secs: evd_secs.max(0.0),
            });

            track1_rows.push(Track1Record {
                scale_label,
                m_target,
                telemetry,
                solver_rel_residual: schur.solver_rel_residual,
                sigma_frob: schur.sigma_frob,
                sigma_asym_frob: schur.sigma_asym_frob,
                sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
                sigma_pre_sym_max_asym: schur.sigma_pre_sym_max_asym,
                heff_pre_sym_max_asym: schur.heff_pre_sym_max_asym.unwrap_or(0.0),
                operators: vec![rep_hrr, rep_heff, rep_sigma],
            });
            drop(schur);
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
    }

    println!("\n=== TRACK II: MATCHED ACTIVE BOUNDARY RANK (|dR_M| in {{200, 350, 500}}) ===");
    let track2_families: [(&str, &[u32]); 3] = [
        ("D1_TwoPrime_S2", &[2, 3]),
        ("D2_ThreePrime_S3", &[2, 3, 5]),
        ("D3_FourPrime_S4", &[2, 3, 5, 7]),
    ];
    let mut track2_rows: Vec<Track2Record> = Vec::new();

    for &(cond, primes) in &track2_families {
        for &target_dr in &[200usize, 350, 500] {
            let t_build = Instant::now();
            let m_match = find_m_for_target_boundary(primes, target_dr);
            let graph = build_smooth_graph(cond, primes, m_match, SmoothOrdMode::GlobalArchimedean);
            let build_secs = t_build.elapsed().as_secs_f64();
            let telemetry = graph.telemetry.clone();
            assert!(
                telemetry.d_boundary_r.abs_diff(target_dr) <= 1,
                "Boundary rank mismatch for {cond} target={target_dr}: got {}",
                telemetry.d_boundary_r
            );

            println!(
                "[Track2] {} target_|dR|={} -> M={} N={} |E|={} |dR|={} bits={} rho={:?}",
                cond,
                target_dr,
                telemetry.m_interior,
                telemetry.n_total,
                telemetry.n_total - telemetry.m_interior,
                telemetry.d_boundary_r,
                telemetry.x_m_bits,
                telemetry.rho_comm_by_prime
            );

            let schur = compute_sparse_schur(&graph, E0_SHIFT, false);
            drop(graph);

            let t_evd = Instant::now();
            let rep_sigma =
                analyze_hermitian_operator("Sigma_dR", schur.sigma_dr.as_ref(), &rk_bench);
            let evd_secs = t_evd.elapsed().as_secs_f64();

            println!(
                "  op=Sigma_dR dim={:>4} active={:>4} degen={:.4} <r>={:.5}±{:.5} z_GOE={} z_GUE={} W10={:?} slopeW={:?} I2={:?} res={:.2e}",
                rep_sigma.dim,
                rep_sigma.d_active,
                rep_sigma.degeneracy_fraction_filtered,
                rep_sigma.mean_r,
                rep_sigma.se_r,
                fmt_opt_f64(rep_sigma.z_goe, 2),
                fmt_opt_f64(rep_sigma.z_gue, 2),
                rep_sigma.w10_theta.map(|v| format!("{v:.4}")),
                rep_sigma.slope_w.map(|v| format!("{v:.4}")),
                rep_sigma.i2_tilde_mean.map(|v| format!("{v:.4}")),
                schur.solver_rel_residual
            );

            timing_entries.push(RunTimingEntry {
                track: "Track2".to_string(),
                condition: cond.to_string(),
                scale_param: target_dr,
                build_secs,
                sparse_factor_secs: schur.factor_seconds,
                sparse_solve_secs: schur.solve_seconds,
                evd_secs,
            });

            track2_rows.push(Track2Record {
                target_dr,
                telemetry,
                solver_rel_residual: schur.solver_rel_residual,
                sigma_frob: schur.sigma_frob,
                sigma_asym_frob: schur.sigma_asym_frob,
                sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
                sigma_pre_sym_max_asym: schur.sigma_pre_sym_max_asym,
                sigma_dr: rep_sigma,
            });
            drop(schur);
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
    }

    // Keep compiler happy if c64 import wasn't directly named in binary (used via types).
    let _zero_check = c64::new(0.0, 0.0);

    let report = NtMetricsReport {
        experiment_id: "nt_conj1_2_carry_round1".to_string(),
        prng_count: 0,
        tuned_parameter_count: 0,
        benchmarks: BenchmarksSummary {
            e0_shift: E0_SHIFT,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            slope_w_goe: SIGMA2_SLOPE_GOE,
            slope_w_gue: SIGMA2_SLOPE_GUE,
            i2_goe_exact: 3.0,
            i2_gue_exact: 2.0,
        },
        track1_matched_bulk: track1_rows,
        track2_matched_boundary: track2_rows,
    };

    let json_text = serde_json::to_string_pretty(&report).expect("serialize metrics JSON");
    fs::write("results/nt_conj1_2_metrics.json", json_text + "\n")
        .expect("write results/nt_conj1_2_metrics.json");

    write_track1_csv(
        Path::new("results/nt_conj1_2_track1_summary.csv"),
        &report.track1_matched_bulk,
    );
    write_track2_csv(
        Path::new("results/nt_conj1_2_track2_matched_boundary.csv"),
        &report.track2_matched_boundary,
    );

    let timing_payload = NtTimingPayload {
        total_wall_secs: t_total.elapsed().as_secs_f64(),
        entries: timing_entries,
    };
    write_timing_json("nt_conj1_2", &timing_payload);

    println!(
        "\nCompleted NT Conjectures 1 & 2 experiment in {:.2}s. Outputs written to results/nt_conj1_2_* and logs/timings/nt_conj1_2.json.",
        timing_payload.total_wall_secs
    );
}
