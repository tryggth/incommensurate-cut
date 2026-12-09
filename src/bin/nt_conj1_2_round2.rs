use std::fs;
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::core::io::{
    csv_escape, fmt_opt_f64, fmt_opt_sci, write_timing_json,
};
use incommensurate_cut_experiment::core::linalg::E0_SHIFT;
use incommensurate_cut_experiment::core::stats::{
    R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use incommensurate_cut_experiment::nt_carry::graphs::{
    build_smooth_graph, find_m_for_target_boundary, GraphTelemetry, NtGraph, SmoothOrdMode,
};
use incommensurate_cut_experiment::nt_carry::round2::{
    analyze_operator_with_core, build_beurling_equal_norm, build_k4_4patch_cover, build_rank1_p2,
    build_s3_4fold_cover, build_smooth_real_graph, interior_midpoint_bfs_balls,
    run_bulk_eth_shell, run_cech_hodge_pv_multi, CoreLongRangeReport, Track4EthSummary,
    Track4HodgeSummary, UnfoldedSigma2Report,
};
use incommensurate_cut_experiment::nt_carry::sparse_schur::{
    compute_sparse_schur, compute_sparse_schur_with_chunk, SPARSE_SCHUR_TOL,
};
use incommensurate_cut_experiment::nt_carry::{assemble_dirichlet_gcc_c64, OperatorSpectralReport};
use incommensurate_cut_experiment::part1_spectral::long_range::{
    rk_benchmarks, w_goe_asymp, w_gue_asymp,
};
use serde::Serialize;

const ETA_PV: f64 = 0.125;
const TRACK2_EXT_CHUNK: usize = 32;
const TRACK4_M: usize = 1536;

#[derive(Clone, Debug, Serialize)]
struct BenchmarksRound2 {
    e0_shift: f64,
    eta_pv: f64,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    w10_goe_asymp: f64,
    w10_gue_asymp: f64,
    slope_w_goe: f64,
    slope_w_gue: f64,
    sigma2_slope_goe: f64,
    sigma2_slope_gue: f64,
    i2_goe_exact: f64,
    i2_gue_exact: f64,
    r4_goe_exact: f64,
    r4_gue_exact: f64,
    sigma_eth_goe_exact: f64,
    sigma_eth_gue_exact: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Track3OperatorEntry {
    spec: OperatorSpectralReport,
    core: CoreLongRangeReport,
}

#[derive(Clone, Debug, Serialize)]
struct Track3Record {
    scale_label: String,
    m_target: usize,
    telemetry: GraphTelemetry,
    bfs_balls_r0_to_8: Vec<usize>,
    solver_rel_residual: f64,
    sigma_frob: f64,
    sigma_asym_frob: f64,
    sigma_rel_asym_frob: f64,
    sigma_pre_sym_max_asym: f64,
    heff_pre_sym_max_asym: f64,
    operators: Vec<Track3OperatorEntry>,
}

#[derive(Clone, Debug, Serialize)]
struct Track2ExtRecord {
    target_dr: usize,
    telemetry: GraphTelemetry,
    solver_rel_residual: f64,
    sigma_frob: f64,
    sigma_asym_frob: f64,
    sigma_rel_asym_frob: f64,
    sigma_pre_sym_max_asym: f64,
    sigma_dr: OperatorSpectralReport,
    core: CoreLongRangeReport,
    unfolded_sigma2: UnfoldedSigma2Report,
}

#[derive(Clone, Debug, Serialize)]
struct Track4ConditionRecord {
    condition: String,
    m_interior: usize,
    is_real: bool,
    telemetry: GraphTelemetry,
    solver_rel_residual: f64,
    sigma_rel_asym_frob: f64,
    eth: Vec<Track4EthSummary>,
    hodge: Vec<Track4HodgeSummary>,
}

#[derive(Clone, Debug, Serialize)]
struct NtRound2MetricsReport {
    experiment_id: String,
    prng_count: usize,
    tuned_parameter_count: usize,
    benchmarks: BenchmarksRound2,
    track3_bulk_ablations: Vec<Track3Record>,
    track2_ext_boundary: Vec<Track2ExtRecord>,
    track4_eth_hodge: Vec<Track4ConditionRecord>,
}

#[derive(Clone, Debug, Serialize)]
struct Round2TimingEntry {
    track: String,
    condition: String,
    scale_param: usize,
    build_secs: f64,
    sparse_factor_secs: f64,
    sparse_solve_secs: f64,
    analysis_secs: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round2TimingPayload {
    total_wall_secs: f64,
    entries: Vec<Round2TimingEntry>,
}

fn rho_for_prime(rho_list: &[(u32, f64)], p: u32) -> Option<f64> {
    rho_list.iter().find(|&&(q, _)| q == p).map(|&(_, r)| r)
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
}

fn append_core_csv_cols(fields: &mut Vec<String>, core: &CoreLongRangeReport) {
    fields.push(core.k_core.to_string());
    fields.push(fmt_opt_f64(core.mean_r_core, 6));
    fields.push(fmt_opt_f64(core.se_r_core, 6));
    fields.push(fmt_opt_f64(core.w10_theta_core, 6));
    fields.push(fmt_opt_f64(core.w10_theta_core_se, 6));
    fields.push(fmt_opt_f64(core.slope_w_core, 6));
    fields.push(fmt_opt_f64(core.slope_w_core_se, 6));
    fields.push(fmt_opt_f64(core.r2_w_core, 6));
}

fn write_track3_csv(path: &Path, rows: &[Track3Record]) {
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
        "mean_ord_l1_jump",
        "rho_ax0",
        "rho_ax1",
        "rho_ax2",
        "bfs_r0",
        "bfs_r1",
        "bfs_r2",
        "bfs_r3",
        "bfs_r4",
        "bfs_r5",
        "bfs_r6",
        "bfs_r7",
        "bfs_r8",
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
        "k_core",
        "mean_r_core",
        "se_r_core",
        "w10_theta_core",
        "w10_theta_core_se",
        "slope_w_core",
        "slope_w_core_se",
        "r2_w_core",
        "solver_rel_residual",
        "sigma_rel_asym_frob",
        "evd_rel_residual",
        "evd_ortho_err",
    ];
    let mut lines = Vec::new();
    lines.push(header.join(","));

    for rec in rows {
        let t = &rec.telemetry;
        let n_e = t.n_total - t.m_interior;
        assert_eq!(rec.bfs_balls_r0_to_8.len(), 9);
        for op_entry in &rec.operators {
            let op = &op_entry.spec;
            let core = &op_entry.core;
            let mut fields = vec![
                "Track3".to_string(),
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
                format!("{:.6}", t.mean_ord_l1_jump),
                fmt_opt_f64(t.rho_comm_by_prime.first().map(|x| x.1), 6),
                fmt_opt_f64(t.rho_comm_by_prime.get(1).map(|x| x.1), 6),
                fmt_opt_f64(t.rho_comm_by_prime.get(2).map(|x| x.1), 6),
            ];
            for &b in &rec.bfs_balls_r0_to_8 {
                fields.push(b.to_string());
            }
            append_operator_csv_cols(&mut fields, op);
            append_core_csv_cols(&mut fields, core);
            fields.push(fmt_opt_sci(Some(rec.solver_rel_residual)));
            fields.push(fmt_opt_sci(Some(rec.sigma_rel_asym_frob)));
            fields.push(fmt_opt_sci(Some(op.evd_rel_residual)));
            fields.push(fmt_opt_sci(Some(op.evd_ortho_err)));
            assert_eq!(fields.len(), header.len());
            lines.push(fields.join(","));
        }
    }

    fs::write(path, lines.join("\n") + "\n").expect("write track3 CSV");
}

fn write_track2_ext_csv(path: &Path, rows: &[Track2ExtRecord]) {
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
        "k_core",
        "mean_r_core",
        "se_r_core",
        "w10_theta_core",
        "w10_theta_core_se",
        "slope_w_core",
        "slope_w_core_se",
        "r2_w_core",
        "unfolding_monotonic",
        "n_non_monotonic_steps",
        "unfolding_max_abs_dev",
        "sigma2_l2",
        "sigma2_l2_se",
        "sigma2_l5",
        "sigma2_l5_se",
        "sigma2_l10",
        "sigma2_l10_se",
        "slope_sigma2",
        "slope_sigma2_se",
        "r2_sigma2",
        "solver_rel_residual",
        "sigma_rel_asym_frob",
        "evd_rel_residual",
        "evd_ortho_err",
    ];
    let mut lines = Vec::new();
    lines.push(header.join(","));

    for rec in rows {
        let t = &rec.telemetry;
        let op = &rec.sigma_dr;
        let core = &rec.core;
        let unf = &rec.unfolded_sigma2;
        let n_e = t.n_total - t.m_interior;
        let mut fields = vec![
            "Track2Ext".to_string(),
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
        append_core_csv_cols(&mut fields, core);
        fields.push(unf.unfolding_monotonic.to_string());
        fields.push(unf.n_non_monotonic_steps.to_string());
        fields.push(format!("{:.6}", unf.unfolding_max_abs_dev));
        fields.push(format!("{:.6}", unf.sigma2_l2));
        fields.push(format!("{:.6}", unf.sigma2_l2_se));
        fields.push(format!("{:.6}", unf.sigma2_l5));
        fields.push(format!("{:.6}", unf.sigma2_l5_se));
        fields.push(format!("{:.6}", unf.sigma2_l10));
        fields.push(format!("{:.6}", unf.sigma2_l10_se));
        fields.push(format!("{:.6}", unf.slope_sigma2));
        fields.push(format!("{:.6}", unf.slope_sigma2_se));
        fields.push(format!("{:.6}", unf.r2_sigma2));
        fields.push(fmt_opt_sci(Some(rec.solver_rel_residual)));
        fields.push(fmt_opt_sci(Some(rec.sigma_rel_asym_frob)));
        fields.push(fmt_opt_sci(Some(op.evd_rel_residual)));
        fields.push(fmt_opt_sci(Some(op.evd_ortho_err)));
        assert_eq!(fields.len(), header.len());
        lines.push(fields.join(","));
    }

    fs::write(path, lines.join("\n") + "\n").expect("write track2_ext CSV");
}

fn write_track4_csv(path: &Path, rows: &[Track4ConditionRecord]) {
    let header = [
        "track",
        "analysis",
        "condition",
        "m_interior",
        "operator",
        "cover_name",
        "dim",
        "is_real",
        "e0",
        "eta",
        "k_bulk",
        "parseval_sum_rule_err",
        "degen_offdiag_pair_frac",
        "sigma_diag_sq",
        "n_cells_used",
        "n_pairs_used",
        "r4_off",
        "r1_off",
        "ks_exp",
        "ks_chi2_1",
        "sigma_eth_025",
        "sigma_eth_025_unbiased",
        "sigma_eth_025_se_jack",
        "n_pairs_th_025",
        "betti_0",
        "betti_1",
        "betti_2",
        "betti_3",
        "delta2_spectral_gap",
        "phi_norm2",
        "f_exact",
        "f_coexact",
        "f_harm",
        "bianchi_norm2",
        "bianchi_rel",
        "pole_delta_1",
        "pole_mult_1",
        "evd_recon_res",
        "evd_ortho_err",
    ];
    let mut lines = Vec::new();
    lines.push(header.join(","));

    for rec in rows {
        for e in &rec.eth {
            let fields = vec![
                "Track4".to_string(),
                "ETH".to_string(),
                csv_escape(&e.condition),
                rec.m_interior.to_string(),
                csv_escape(&e.operator),
                String::new(),
                e.dim.to_string(),
                e.is_real.to_string(),
                String::new(),
                String::new(),
                e.k_bulk.to_string(),
                fmt_opt_sci(Some(e.parseval_sum_rule_err)),
                format!("{:.6}", e.degen_offdiag_pair_frac),
                format!("{:.6}", e.sigma_diag_sq),
                e.n_cells_used.to_string(),
                e.n_pairs_used.to_string(),
                fmt_opt_f64(e.r4_off, 6),
                fmt_opt_f64(e.r1_off, 6),
                fmt_opt_f64(e.ks_exp, 6),
                fmt_opt_f64(e.ks_chi2_1, 6),
                fmt_opt_f64(e.sigma_eth_025, 6),
                fmt_opt_f64(e.sigma_eth_025_unbiased, 6),
                fmt_opt_f64(e.sigma_eth_025_se_jack, 6),
                e.n_pairs_th_025.to_string(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                fmt_opt_sci(Some(e.evd_recon_res)),
                fmt_opt_sci(Some(e.evd_ortho_err)),
            ];
            assert_eq!(fields.len(), header.len());
            lines.push(fields.join(","));
        }

        for h in &rec.hodge {
            let hd = &h.hodge;
            let fields = vec![
                "Track4".to_string(),
                "CechHodge".to_string(),
                csv_escape(&h.condition),
                rec.m_interior.to_string(),
                csv_escape(&h.operator),
                csv_escape(&h.cover_name),
                h.dim.to_string(),
                rec.is_real.to_string(),
                format!("{:.6}", h.e0),
                format!("{:.6}", h.eta),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                hd.betti[0].to_string(),
                hd.betti[1].to_string(),
                hd.betti[2].to_string(),
                hd.betti[3].to_string(),
                format!("{:.6}", hd.delta2_spectral_gap),
                fmt_opt_sci(Some(hd.phi_norm2)),
                format!("{:.6}", hd.f_exact),
                format!("{:.6}", hd.f_coexact),
                format!("{:.6}", hd.f_harm),
                fmt_opt_sci(Some(hd.bianchi_norm2)),
                format!("{:.6}", hd.bianchi_rel),
                fmt_opt_sci(Some(h.pole_delta_1)),
                h.pole_mult_1.to_string(),
                fmt_opt_sci(Some(h.evd_recon_res)),
                fmt_opt_sci(Some(h.evd_ortho_err)),
            ];
            assert_eq!(fields.len(), header.len());
            lines.push(fields.join(","));
        }
    }

    fs::write(path, lines.join("\n") + "\n").expect("write track4 CSV");
}

fn build_track3_graph(spec_idx: usize, m: usize) -> NtGraph {
    match spec_idx {
        0 => build_rank1_p2(m),
        1 => build_beurling_equal_norm("B0_Beurling2D_Pure", 2, m, false),
        2 => build_beurling_equal_norm("B1_Beurling2D_Ord", 2, m, true),
        3 => build_beurling_equal_norm("B2_Beurling3D_Pure", 3, m, false),
        4 => build_beurling_equal_norm("B3_Beurling3D_Ord", 3, m, true),
        5 => build_smooth_real_graph("D1_Real_S2", &[2, 3], m),
        6 => build_smooth_real_graph("D2_Real_S3", &[2, 3, 5], m),
        _ => unreachable!(),
    }
}

fn build_track4_graph(cond_idx: usize, m: usize) -> (&'static str, bool, NtGraph) {
    match cond_idx {
        0 => (
            "B1_Beurling2D_Ord",
            false,
            build_beurling_equal_norm("B1_Beurling2D_Ord", 2, m, true),
        ),
        1 => (
            "D1_Real_S2",
            true,
            build_smooth_real_graph("D1_Real_S2", &[2, 3], m),
        ),
        2 => (
            "D1_TwoPrime_S2",
            false,
            build_smooth_graph("D1_TwoPrime_S2", &[2, 3], m, SmoothOrdMode::GlobalArchimedean),
        ),
        3 => (
            "D2_Real_S3",
            true,
            build_smooth_real_graph("D2_Real_S3", &[2, 3, 5], m),
        ),
        4 => (
            "D2_ThreePrime_S3",
            false,
            build_smooth_graph(
                "D2_ThreePrime_S3",
                &[2, 3, 5],
                m,
                SmoothOrdMode::GlobalArchimedean,
            ),
        ),
        _ => unreachable!(),
    }
}

fn main() {
    let t_total = Instant::now();
    fs::create_dir_all("results").expect("create results/");
    fs::create_dir_all("logs/timings").expect("create logs/timings/");

    let rk_bench = rk_benchmarks();
    let mut timing_entries: Vec<Round2TimingEntry> = Vec::new();
    let mut track3_rows: Vec<Track3Record> = Vec::new();

    println!("=== TRACK III: SUB-THRESHOLD & SYMMETRY-CHAIN BULK ABLATIONS ===");
    for spec_idx in 0..7usize {
        let m_scales: &[usize] = if spec_idx == 0 {
            &[256, 512, 1000]
        } else {
            &[1024, 2048, 4096]
        };
        for &m_target in m_scales {
            let t_build = Instant::now();
            let graph = build_track3_graph(spec_idx, m_target);
            let bfs_balls = interior_midpoint_bfs_balls(&graph, 8);
            let build_secs = t_build.elapsed().as_secs_f64();
            let cond = graph.condition.clone();
            let telemetry = graph.telemetry.clone();

            println!(
                "[Track3] {} M={} N={} |dR|={} comp={} gcc={} balls[0..8]={:?}",
                cond,
                telemetry.m_interior,
                telemetry.n_total,
                telemetry.d_boundary_r,
                telemetry.num_components_r,
                telemetry.gcc_size_r,
                bfs_balls
            );

            let (h_rr_gcc, _, _) = assemble_dirichlet_gcc_c64(&graph);
            let mut schur = compute_sparse_schur(&graph, E0_SHIFT, true);
            assert!(schur.solver_rel_residual < SPARSE_SCHUR_TOL);
            assert!(schur.sigma_rel_asym_frob < SPARSE_SCHUR_TOL);
            drop(graph);

            let t_an = Instant::now();
            let (spec_hrr, core_hrr, _) =
                analyze_operator_with_core("H_RR_gcc", h_rr_gcc.as_ref(), &rk_bench, false);
            drop(h_rr_gcc);

            let h_eff = schur.h_eff.take().expect("h_eff requested in Track III");
            let (spec_heff, core_heff, _) =
                analyze_operator_with_core("H_eff", h_eff.as_ref(), &rk_bench, false);
            drop(h_eff);
            let analysis_secs = t_an.elapsed().as_secs_f64();

            for (spec, core) in [(&spec_hrr, &core_hrr), (&spec_heff, &core_heff)] {
                println!(
                    "  op={:<8} active={:>4} degen_raw={:.4} <r>={:.5}±{:.5} z_GOE={} z_GUE={} W10_core={:?} I2={:?}",
                    spec.operator,
                    spec.d_active,
                    spec.degeneracy_fraction_raw,
                    spec.mean_r,
                    spec.se_r,
                    fmt_opt_f64(spec.z_goe, 2),
                    fmt_opt_f64(spec.z_gue, 2),
                    core.w10_theta_core.map(|v| format!("{v:.4}")),
                    spec.i2_tilde_mean.map(|v| format!("{v:.4}")),
                );
            }

            timing_entries.push(Round2TimingEntry {
                track: "Track3".to_string(),
                condition: cond.clone(),
                scale_param: m_target,
                build_secs,
                sparse_factor_secs: schur.factor_seconds,
                sparse_solve_secs: schur.solve_seconds,
                analysis_secs,
            });

            track3_rows.push(Track3Record {
                scale_label: format!("M={m_target}"),
                m_target,
                telemetry,
                bfs_balls_r0_to_8: bfs_balls,
                solver_rel_residual: schur.solver_rel_residual,
                sigma_frob: schur.sigma_frob,
                sigma_asym_frob: schur.sigma_asym_frob,
                sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
                sigma_pre_sym_max_asym: schur.sigma_pre_sym_max_asym,
                heff_pre_sym_max_asym: schur.heff_pre_sym_max_asym.unwrap_or(0.0),
                operators: vec![
                    Track3OperatorEntry {
                        spec: spec_hrr,
                        core: core_hrr,
                    },
                    Track3OperatorEntry {
                        spec: spec_heff,
                        core: core_heff,
                    },
                ],
            });
            drop(schur);
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
    }

    println!("\n=== TRACK II-EXTENDED: HIGH-POWER BOUNDARY RESOLUTION (|dR| in {{350, 500, 650}}) ===");
    let track2_families: [(&str, &[u32]); 3] = [
        ("D1_TwoPrime_S2", &[2, 3]),
        ("D2_ThreePrime_S3", &[2, 3, 5]),
        ("D3_FourPrime_S4", &[2, 3, 5, 7]),
    ];
    let mut track2_rows: Vec<Track2ExtRecord> = Vec::new();

    for &(cond, primes) in &track2_families {
        for &target_dr in &[350usize, 500, 650] {
            let t_build = Instant::now();
            let m_match = find_m_for_target_boundary(primes, target_dr);
            let graph = build_smooth_graph(cond, primes, m_match, SmoothOrdMode::GlobalArchimedean);
            let build_secs = t_build.elapsed().as_secs_f64();
            let telemetry = graph.telemetry.clone();
            assert!(
                telemetry.x_m_bits < 1024,
                "U1024 bit budget exceeded: {} >= 1024",
                telemetry.x_m_bits
            );
            assert!(
                telemetry.d_boundary_r.abs_diff(target_dr) <= 1,
                "Boundary mismatch on {cond} target={target_dr}: got {}",
                telemetry.d_boundary_r
            );

            println!(
                "[Track2Ext] {} target_|dR|={} -> M={} N={} |E|={} |dR|={} bits={} rho={:?}",
                cond,
                target_dr,
                telemetry.m_interior,
                telemetry.n_total,
                telemetry.n_total - telemetry.m_interior,
                telemetry.d_boundary_r,
                telemetry.x_m_bits,
                telemetry.rho_comm_by_prime
            );

            let schur = compute_sparse_schur_with_chunk(&graph, E0_SHIFT, false, TRACK2_EXT_CHUNK);
            assert!(schur.solver_rel_residual < SPARSE_SCHUR_TOL);
            assert!(schur.sigma_rel_asym_frob < SPARSE_SCHUR_TOL);
            drop(graph);

            let t_an = Instant::now();
            let (spec, core, unfolded_opt) =
                analyze_operator_with_core("Sigma_dR", schur.sigma_dr.as_ref(), &rk_bench, true);
            let unfolded = unfolded_opt.expect("unfolded_sigma2 requested in Track2Ext");
            let analysis_secs = t_an.elapsed().as_secs_f64();

            println!(
                "  active={:>3} <r>={:.5}±{:.5} z_GOE={} z_GUE={} W10={:?} W10_core={:?}±{:?} mono={} (n_neg={}) S2(10)={:.4}±{:.4} slopeS2={:.4}±{:.4} I2={:?} res={:.2e}",
                spec.d_active,
                spec.mean_r,
                spec.se_r,
                fmt_opt_f64(spec.z_goe, 2),
                fmt_opt_f64(spec.z_gue, 2),
                spec.w10_theta.map(|v| format!("{v:.4}")),
                core.w10_theta_core.map(|v| format!("{v:.4}")),
                core.w10_theta_core_se.map(|v| format!("{v:.4}")),
                unfolded.unfolding_monotonic,
                unfolded.n_non_monotonic_steps,
                unfolded.sigma2_l10,
                unfolded.sigma2_l10_se,
                unfolded.slope_sigma2,
                unfolded.slope_sigma2_se,
                spec.i2_tilde_mean.map(|v| format!("{v:.4}")),
                schur.solver_rel_residual
            );

            timing_entries.push(Round2TimingEntry {
                track: "Track2Ext".to_string(),
                condition: cond.to_string(),
                scale_param: target_dr,
                build_secs,
                sparse_factor_secs: schur.factor_seconds,
                sparse_solve_secs: schur.solve_seconds,
                analysis_secs,
            });

            track2_rows.push(Track2ExtRecord {
                target_dr,
                telemetry,
                solver_rel_residual: schur.solver_rel_residual,
                sigma_frob: schur.sigma_frob,
                sigma_asym_frob: schur.sigma_asym_frob,
                sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
                sigma_pre_sym_max_asym: schur.sigma_pre_sym_max_asym,
                sigma_dr: spec,
                core,
                unfolded_sigma2: unfolded,
            });
            drop(schur);
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
    }

    println!("\n=== TRACK IV: CROSS-PILLAR ETH & CECH-HODGE AUDIT (M = {TRACK4_M}) ===");
    let mut track4_rows: Vec<Track4ConditionRecord> = Vec::new();
    for cond_idx in 0..5usize {
        let t_build = Instant::now();
        let (cond, is_real, graph) = build_track4_graph(cond_idx, TRACK4_M);
        let build_secs = t_build.elapsed().as_secs_f64();
        let telemetry = graph.telemetry.clone();
        assert_eq!(telemetry.num_components_r, 1);
        assert_eq!(telemetry.gcc_size_r, TRACK4_M);

        println!(
            "[Track4] {} M={} N={} |dR|={} is_real={}",
            cond, telemetry.m_interior, telemetry.n_total, telemetry.d_boundary_r, is_real
        );

        let (h_rr_gcc, _, _) = assemble_dirichlet_gcc_c64(&graph);
        let mut schur = compute_sparse_schur(&graph, E0_SHIFT, true);
        drop(graph);

        let t_an = Instant::now();
        let eth_hrr = run_bulk_eth_shell(cond, "H_RR_gcc", h_rr_gcc.as_ref(), is_real);
        drop(h_rr_gcc);

        let h_eff = schur.h_eff.take().expect("h_eff requested in Track IV");
        let eth_heff = run_bulk_eth_shell(cond, "H_eff", h_eff.as_ref(), is_real);

        let covers_heff = vec![
            ("S3_4fold", build_s3_4fold_cover(h_eff.nrows())),
            ("K4_4patch", build_k4_4patch_cover(h_eff.nrows())),
        ];
        let mut hodge_list = run_cech_hodge_pv_multi(
            cond,
            "H_eff",
            h_eff.as_ref(),
            E0_SHIFT,
            ETA_PV,
            &covers_heff,
        );
        drop(h_eff);

        let covers_sigma = vec![
            ("S3_4fold", build_s3_4fold_cover(schur.sigma_dr.nrows())),
            ("K4_4patch", build_k4_4patch_cover(schur.sigma_dr.nrows())),
        ];
        hodge_list.extend(run_cech_hodge_pv_multi(
            cond,
            "Sigma_dR",
            schur.sigma_dr.as_ref(),
            E0_SHIFT,
            ETA_PV,
            &covers_sigma,
        ));
        let analysis_secs = t_an.elapsed().as_secs_f64();

        for e in [&eth_hrr, &eth_heff] {
            println!(
                "  ETH {:<8} R4={:?} Sigma_ETH={:?} ks_exp={:?} ks_chi2={:?}",
                e.operator,
                e.r4_off.map(|v| format!("{v:.4}")),
                e.sigma_eth_025.map(|v| format!("{v:.4}")),
                e.ks_exp.map(|v| format!("{v:.4}")),
                e.ks_chi2_1.map(|v| format!("{v:.4}")),
            );
        }
        for h in &hodge_list {
            println!(
                "  Hodge {:<8} {:<9} betti={:?} |Phi|={:.3e} f_ex={:.4} f_coex={:.4} f_harm={:.4} |d2Phi|={:.3e}",
                h.operator,
                h.cover_name,
                h.hodge.betti,
                h.hodge.phi_norm2,
                h.hodge.f_exact,
                h.hodge.f_coexact,
                h.hodge.f_harm,
                h.hodge.bianchi_norm2,
            );
        }

        timing_entries.push(Round2TimingEntry {
            track: "Track4".to_string(),
            condition: cond.to_string(),
            scale_param: TRACK4_M,
            build_secs,
            sparse_factor_secs: schur.factor_seconds,
            sparse_solve_secs: schur.solve_seconds,
            analysis_secs,
        });

        track4_rows.push(Track4ConditionRecord {
            condition: cond.to_string(),
            m_interior: TRACK4_M,
            is_real,
            telemetry,
            solver_rel_residual: schur.solver_rel_residual,
            sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
            eth: vec![eth_hrr, eth_heff],
            hodge: hodge_list,
        });
        drop(schur);
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }

    let report = NtRound2MetricsReport {
        experiment_id: "nt_conj1_2_carry_round2".to_string(),
        prng_count: 0,
        tuned_parameter_count: 0,
        benchmarks: BenchmarksRound2 {
            e0_shift: E0_SHIFT,
            eta_pv: ETA_PV,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            w10_goe_asymp: w_goe_asymp(10),
            w10_gue_asymp: w_gue_asymp(10),
            slope_w_goe: SIGMA2_SLOPE_GOE,
            slope_w_gue: SIGMA2_SLOPE_GUE,
            sigma2_slope_goe: SIGMA2_SLOPE_GOE,
            sigma2_slope_gue: SIGMA2_SLOPE_GUE,
            i2_goe_exact: 3.0,
            i2_gue_exact: 2.0,
            r4_goe_exact: 3.0,
            r4_gue_exact: 2.0,
            sigma_eth_goe_exact: 2.0,
            sigma_eth_gue_exact: 1.0,
        },
        track3_bulk_ablations: track3_rows,
        track2_ext_boundary: track2_rows,
        track4_eth_hodge: track4_rows,
    };

    let json_text = serde_json::to_string_pretty(&report).expect("serialize Round 2 metrics JSON");
    fs::write("results/nt_conj1_2_round2_metrics.json", json_text + "\n")
        .expect("write results/nt_conj1_2_round2_metrics.json");

    write_track3_csv(
        Path::new("results/nt_conj1_2_round2_track3_bulk.csv"),
        &report.track3_bulk_ablations,
    );
    write_track2_ext_csv(
        Path::new("results/nt_conj1_2_round2_track2_ext_boundary.csv"),
        &report.track2_ext_boundary,
    );
    write_track4_csv(
        Path::new("results/nt_conj1_2_round2_track4_eth_hodge.csv"),
        &report.track4_eth_hodge,
    );

    let timing_payload = Round2TimingPayload {
        total_wall_secs: t_total.elapsed().as_secs_f64(),
        entries: timing_entries,
    };
    write_timing_json("nt_conj1_2_round2", &timing_payload);

    println!(
        "\nCompleted NT-ROUND-2 closure suite in {:.2}s. Outputs written to results/nt_conj1_2_round2_* and logs/timings/nt_conj1_2_round2.json.",
        timing_payload.total_wall_secs
    );
}
