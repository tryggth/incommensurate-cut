use std::collections::HashMap;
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
    build_smooth_graph, GraphTelemetry, NtGraph, SmoothOrdMode,
};
use incommensurate_cut_experiment::nt_carry::parity::{
    build_chowla_dial_graph, build_divisibility_cover_8primes, build_eratosthenes_sqrtn,
    build_s3_mod60_cover, build_weighted_patch_matrix, compute_selberg_sieve,
    evaluate_weighted_cech_cluster, l2_norm, omega_for_graph, rho_chowla_bulk, safe_cosine,
    vertex_weights_for_kind, ArithSieve, ClusterEvalOutput, PrecomputedResolvent, WeightingKind,
};
use incommensurate_cut_experiment::nt_carry::round2::{
    analyze_operator_with_core, build_beurling_equal_norm, build_s3_4fold_cover,
    build_smooth_real_graph, CoreLongRangeReport,
};
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::nt_carry::{
    assemble_dirichlet_gcc_c64, OperatorSpectralReport,
};
use incommensurate_cut_experiment::part1_spectral::long_range::{
    rk_benchmarks, w_goe_asymp, w_gue_asymp, RkBenchmarkPoint,
};
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{HodgeEngine, SimplicialNerve};
use serde::Serialize;

const ETA_PV: f64 = 0.125;
const SCALES_ALL: [usize; 3] = [512, 1024, 2048];
const SCALES_TRACK_B: [usize; 2] = [1024, 2048];
const KAPPAS_TRACK_B: [f64; 4] = [0.0, 0.25, 0.5, 1.0];

#[derive(Clone, Debug, Serialize)]
struct BenchmarksRound3 {
    e0_shift: f64,
    eta_pv: f64,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    w10_goe_asymp: f64,
    w10_gue_asymp: f64,
    slope_w_goe: f64,
    slope_w_gue: f64,
}

#[derive(Clone, Debug, Serialize)]
struct FBaselineRecord {
    m_interior: usize,
    n_total: usize,
    p_max: u32,
    num_primes: usize,
    rho_chowla_bulk: f64,
    solver_rel_residual: f64,
    sigma_rel_asym_frob: f64,
    telemetry: GraphTelemetry,
    h_rr_gcc: OperatorSpectralReport,
    h_rr_gcc_core: CoreLongRangeReport,
    h_eff: OperatorSpectralReport,
    h_eff_core: CoreLongRangeReport,
}

#[derive(Clone, Debug, Serialize)]
struct TrackARecord {
    condition: String,
    m_interior: usize,
    cover_name: String,
    normalization: String,
    is_real: bool,
    n0: usize,
    n1: usize,
    n2: usize,
    n3: usize,
    n4: usize,
    betti: [usize; 4],
    pole_delta_1: f64,
    pole_mult_1: usize,
    phi_norm2: f64,
    phi2_norm2: f64,
    phi3_norm2: f64,
    d2_phi_norm2: f64,
    d2_phi2_norm2: f64,
    d2_phi3_norm2: f64,
    d2_phi2_over_d2_phi: Option<f64>,
    f_exact_phi: f64,
    f_coexact_phi: f64,
    f_harm_phi: f64,
    f_exact_phi2: f64,
    f_coexact_phi2: f64,
    f_harm_phi2: f64,
    f_exact_phi3: f64,
    f_coexact_phi3: f64,
    f_harm_phi3: f64,
    cos_d2_phi_phi3: Option<f64>,
    cos_phi_phi3: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
struct TrackBRecord {
    condition: String,
    m_interior: usize,
    kappa: f64,
    rho_chowla_bulk: f64,
    num_components_r: usize,
    gcc_size_r: usize,
    d_boundary_r: usize,
    cut_edges: usize,
    solver_rel_residual: f64,
    sigma_rel_asym_frob: f64,
    h_eff: OperatorSpectralReport,
    h_eff_core: CoreLongRangeReport,
    phi_norm2: f64,
    phi2_norm2: f64,
    phi3_norm2: f64,
    d2_phi_norm2: f64,
    d2_phi2_norm2: f64,
    d2_phi3_norm2: f64,
    d2_phi2_over_d2_phi: Option<f64>,
    f_exact_phi: f64,
    f_coexact_phi: f64,
    f_harm_phi: f64,
    f_exact_phi2: f64,
    f_coexact_phi2: f64,
    f_exact_phi3: f64,
    f_coexact_phi3: f64,
    cos_d2_phi_phi3: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
struct TrackCWeightingRecord {
    m_interior: usize,
    cover_name: String,
    weighting: String,
    z_level: usize,
    j_z: f64,
    support_count: usize,
    weight_l1_sum: f64,
    active_patch_count: usize,
    n0: usize,
    n1: usize,
    n2: usize,
    n3: usize,
    betti: [usize; 4],
    b_frob_norm: f64,
    b_offdiag_norm: f64,
    phi_norm2: f64,
    phi2_norm2: f64,
    phi3_norm2: f64,
    d2_phi_norm2: f64,
    d2_phi2_norm2: f64,
    d2_phi3_norm2: f64,
    d2_phi2_over_d2_phi: Option<f64>,
    f_exact_phi: f64,
    f_coexact_phi: f64,
    f_harm_phi: f64,
    f_exact_phi2: f64,
    f_coexact_phi2: f64,
    f_exact_phi3: f64,
    f_coexact_phi3: f64,
    phi_coexact_norm2: f64,
    phi3_coexact_norm2: f64,
}

#[derive(Clone, Debug, Serialize)]
struct TrackCContrastRecord {
    m_interior: usize,
    cover_name: String,
    weight_a: String,
    weight_b: String,
    cos_b_full: Option<f64>,
    cos_b_offdiag: Option<f64>,
    cos_phi: Option<f64>,
    cos_phi2: Option<f64>,
    cos_phi3: Option<f64>,
    cos_d2_phi: Option<f64>,
    cos_d2_phi2: Option<f64>,
    cos_d2_phi3: Option<f64>,
    cos_phi_coexact: Option<f64>,
    cos_phi3_coexact: Option<f64>,
    ratio_b_frob: Option<f64>,
    ratio_b_offdiag: Option<f64>,
    ratio_phi: Option<f64>,
    ratio_phi2: Option<f64>,
    ratio_d2_phi: Option<f64>,
    ratio_d2_phi3: Option<f64>,
    ratio_phi_coexact: Option<f64>,
    ratio_phi3_coexact: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
struct NtConj3Report {
    experiment_id: String,
    prng_count: usize,
    tuned_parameter_count: usize,
    benchmarks: BenchmarksRound3,
    f_eratosthenes_baseline: Vec<FBaselineRecord>,
    track_a_pair_cluster: Vec<TrackARecord>,
    track_b_chowla_dial: Vec<TrackBRecord>,
    track_c_selberg_parity: Vec<TrackCWeightingRecord>,
    track_c_contrasts: Vec<TrackCContrastRecord>,
}

#[derive(Clone, Debug, Serialize)]
struct TimingEntry {
    track: String,
    condition: String,
    m_interior: usize,
    kappa: Option<f64>,
    build_secs: f64,
    schur_factor_secs: f64,
    schur_solve_secs: f64,
    evd_resolvent_secs: f64,
    cluster_eval_secs: f64,
}

#[derive(Clone, Debug, Serialize)]
struct TimingPayload {
    total_wall_secs: f64,
    entries: Vec<TimingEntry>,
}

fn opt_ratio(num: f64, den: f64) -> Option<f64> {
    if den > 1e-30 && num.is_finite() && den.is_finite() {
        Some(num / den)
    } else {
        None
    }
}

fn build_track_a_graph(cond_idx: usize, m: usize) -> (&'static str, bool, NtGraph) {
    match cond_idx {
        0 => (
            "D1_TwoPrime_S2",
            false,
            build_smooth_graph("D1_TwoPrime_S2", &[2, 3], m, SmoothOrdMode::GlobalArchimedean),
        ),
        1 => (
            "D2_ThreePrime_S3",
            false,
            build_smooth_graph("D2_ThreePrime_S3", &[2, 3, 5], m, SmoothOrdMode::GlobalArchimedean),
        ),
        2 => ("F_Eratosthenes_SqrtN", false, build_eratosthenes_sqrtn(m)),
        3 => (
            "B1_Beurling2D_Ord",
            false,
            build_beurling_equal_norm("B1_Beurling2D_Ord", 2, m, true),
        ),
        4 => (
            "D2_Real_S3",
            true,
            build_smooth_real_graph("D2_Real_S3", &[2, 3, 5], m),
        ),
        _ => panic!("Invalid Track A cond_idx={cond_idx}"),
    }
}

fn make_track_a_record(
    condition: &str,
    m_interior: usize,
    cover_name: &str,
    normalization: &str,
    is_real: bool,
    res: &PrecomputedResolvent,
    eval: &ClusterEvalOutput,
) -> TrackARecord {
    let rp = eval.report_phi();
    let rp2 = eval.report_phi2();
    let rp3 = eval.report_phi3();
    let poles = res.pole_stats();
    TrackARecord {
        condition: condition.to_string(),
        m_interior,
        cover_name: cover_name.to_string(),
        normalization: normalization.to_string(),
        is_real,
        n0: rp.n0,
        n1: rp.n1,
        n2: rp.n2,
        n3: rp.n3,
        n4: rp.n4,
        betti: rp.betti,
        pole_delta_1: poles.delta_1,
        pole_mult_1: poles.mult_1,
        phi_norm2: rp.phi_norm2,
        phi2_norm2: rp2.phi_norm2,
        phi3_norm2: rp3.phi_norm2,
        d2_phi_norm2: rp.bianchi_norm2,
        d2_phi2_norm2: rp2.bianchi_norm2,
        d2_phi3_norm2: rp3.bianchi_norm2,
        d2_phi2_over_d2_phi: opt_ratio(rp2.bianchi_norm2, rp.bianchi_norm2),
        f_exact_phi: rp.f_exact,
        f_coexact_phi: rp.f_coexact,
        f_harm_phi: rp.f_harm,
        f_exact_phi2: rp2.f_exact,
        f_coexact_phi2: rp2.f_coexact,
        f_harm_phi2: rp2.f_harm,
        f_exact_phi3: rp3.f_exact,
        f_coexact_phi3: rp3.f_coexact,
        f_harm_phi3: rp3.f_harm,
        cos_d2_phi_phi3: safe_cosine(&eval.d2_phi, &eval.d2_phi3),
        cos_phi_phi3: safe_cosine(&eval.phi, &eval.phi3),
    }
}

fn evaluate_f_baseline(
    m: usize,
    graph: &NtGraph,
    omega: &[usize],
    rk_bench: &[RkBenchmarkPoint],
) -> (FBaselineRecord, faer::Mat<faer::c64>, f64, f64, f64, f64) {
    let (h_rr_gcc, _, _) = assemble_dirichlet_gcc_c64(graph);
    let (h_rr_spec, h_rr_core, _) = analyze_operator_with_core("H_RR_gcc", h_rr_gcc.as_ref(), rk_bench, false);
    drop(h_rr_gcc);

    let mut schur = compute_sparse_schur(graph, E0_SHIFT, true);
    let h_eff = schur.h_eff.take().expect("h_eff requested");
    let (h_eff_spec, h_eff_core, _) = analyze_operator_with_core("H_eff", h_eff.as_ref(), rk_bench, false);
    let p_max = *graph.primes.last().unwrap_or(&0);
    let rho_ch = rho_chowla_bulk(omega, m);

    let rec = FBaselineRecord {
        m_interior: m,
        n_total: graph.n_total,
        p_max,
        num_primes: graph.primes.len(),
        rho_chowla_bulk: rho_ch,
        solver_rel_residual: schur.solver_rel_residual,
        sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
        telemetry: graph.telemetry.clone(),
        h_rr_gcc: h_rr_spec,
        h_rr_gcc_core: h_rr_core,
        h_eff: h_eff_spec,
        h_eff_core,
    };

    (
        rec,
        h_eff,
        schur.factor_seconds,
        schur.solve_seconds,
        schur.solver_rel_residual,
        schur.sigma_rel_asym_frob,
    )
}

fn write_track_a_csv(path: &Path, rows: &[TrackARecord]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "condition,m_interior,cover_name,normalization,is_real,n0,n1,n2,n3,b0,b1,b2,b3,pole_delta_1,pole_mult_1,phi_norm2,phi2_norm2,phi3_norm2,d2_phi_norm2,d2_phi2_norm2,d2_phi3_norm2,d2_phi2_over_d2_phi,f_exact_phi,f_coexact_phi,f_harm_phi,f_exact_phi2,f_coexact_phi2,f_exact_phi3,f_coexact_phi3,cos_d2_phi_phi3,cos_phi_phi3".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6e},{},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{}",
            csv_escape(&r.condition),
            r.m_interior,
            csv_escape(&r.cover_name),
            csv_escape(&r.normalization),
            r.is_real,
            r.n0,
            r.n1,
            r.n2,
            r.n3,
            r.betti[0],
            r.betti[1],
            r.betti[2],
            r.betti[3],
            r.pole_delta_1,
            r.pole_mult_1,
            r.phi_norm2,
            r.phi2_norm2,
            r.phi3_norm2,
            r.d2_phi_norm2,
            r.d2_phi2_norm2,
            r.d2_phi3_norm2,
            fmt_opt_sci(r.d2_phi2_over_d2_phi),
            r.f_exact_phi,
            r.f_coexact_phi,
            r.f_harm_phi,
            r.f_exact_phi2,
            r.f_coexact_phi2,
            r.f_exact_phi3,
            r.f_coexact_phi3,
            fmt_opt_f64(r.cos_d2_phi_phi3, 6),
            fmt_opt_f64(r.cos_phi_phi3, 6),
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track_a CSV");
}

fn write_track_b_csv(path: &Path, rows: &[TrackBRecord]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "condition,m_interior,kappa,rho_chowla_bulk,num_components_r,gcc_size_r,d_boundary_r,cut_edges,solver_rel_residual,mean_r,se_r,degen_filtered,w10_core,slope_w_core,i2_tilde,phi_norm2,phi2_norm2,phi3_norm2,d2_phi_norm2,d2_phi2_norm2,d2_phi3_norm2,d2_phi2_over_d2_phi,f_exact_phi,f_coexact_phi,f_harm_phi,f_coexact_phi2,f_coexact_phi3,cos_d2_phi_phi3".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{:.2},{:.6},{},{},{},{},{:.3e},{:.6},{:.6},{:.6},{},{},{},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
            csv_escape(&r.condition),
            r.m_interior,
            r.kappa,
            r.rho_chowla_bulk,
            r.num_components_r,
            r.gcc_size_r,
            r.d_boundary_r,
            r.cut_edges,
            r.solver_rel_residual,
            r.h_eff.mean_r,
            r.h_eff.se_r,
            r.h_eff.degeneracy_fraction_filtered,
            fmt_opt_f64(r.h_eff_core.w10_theta_core, 6),
            fmt_opt_f64(r.h_eff_core.slope_w_core, 6),
            fmt_opt_f64(r.h_eff.i2_tilde_mean, 6),
            r.phi_norm2,
            r.phi2_norm2,
            r.phi3_norm2,
            r.d2_phi_norm2,
            r.d2_phi2_norm2,
            r.d2_phi3_norm2,
            fmt_opt_sci(r.d2_phi2_over_d2_phi),
            r.f_exact_phi,
            r.f_coexact_phi,
            r.f_harm_phi,
            r.f_coexact_phi2,
            r.f_coexact_phi3,
            fmt_opt_f64(r.cos_d2_phi_phi3, 6),
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track_b CSV");
}

fn write_track_c_csv(path: &Path, rows: &[TrackCWeightingRecord]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "m_interior,cover_name,weighting,z_level,j_z,support_count,weight_l1_sum,active_patch_count,n0,n1,n2,n3,b_frob_norm,b_offdiag_norm,phi_norm2,phi2_norm2,phi3_norm2,d2_phi_norm2,d2_phi2_norm2,d2_phi3_norm2,d2_phi2_over_d2_phi,f_exact_phi,f_coexact_phi,f_harm_phi,f_coexact_phi2,f_coexact_phi3,phi_coexact_norm2,phi3_coexact_norm2".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{:.6},{},{:.4},{},{},{},{},{},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6e},{:.6e}",
            r.m_interior,
            csv_escape(&r.cover_name),
            csv_escape(&r.weighting),
            r.z_level,
            r.j_z,
            r.support_count,
            r.weight_l1_sum,
            r.active_patch_count,
            r.n0,
            r.n1,
            r.n2,
            r.n3,
            r.b_frob_norm,
            r.b_offdiag_norm,
            r.phi_norm2,
            r.phi2_norm2,
            r.phi3_norm2,
            r.d2_phi_norm2,
            r.d2_phi2_norm2,
            r.d2_phi3_norm2,
            fmt_opt_sci(r.d2_phi2_over_d2_phi),
            r.f_exact_phi,
            r.f_coexact_phi,
            r.f_harm_phi,
            r.f_coexact_phi2,
            r.f_coexact_phi3,
            r.phi_coexact_norm2,
            r.phi3_coexact_norm2,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track_c CSV");
}

fn write_track_c_contrasts_csv(path: &Path, rows: &[TrackCContrastRecord]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "m_interior,cover_name,weight_a,weight_b,cos_b_full,cos_b_offdiag,cos_phi,cos_phi2,cos_phi3,cos_d2_phi,cos_d2_phi2,cos_d2_phi3,cos_phi_coexact,cos_phi3_coexact,ratio_b_frob,ratio_b_offdiag,ratio_phi,ratio_phi2,ratio_d2_phi,ratio_d2_phi3,ratio_phi_coexact,ratio_phi3_coexact".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            r.m_interior,
            csv_escape(&r.cover_name),
            csv_escape(&r.weight_a),
            csv_escape(&r.weight_b),
            fmt_opt_f64(r.cos_b_full, 6),
            fmt_opt_f64(r.cos_b_offdiag, 6),
            fmt_opt_f64(r.cos_phi, 6),
            fmt_opt_f64(r.cos_phi2, 6),
            fmt_opt_f64(r.cos_phi3, 6),
            fmt_opt_f64(r.cos_d2_phi, 6),
            fmt_opt_f64(r.cos_d2_phi2, 6),
            fmt_opt_f64(r.cos_d2_phi3, 6),
            fmt_opt_f64(r.cos_phi_coexact, 6),
            fmt_opt_f64(r.cos_phi3_coexact, 6),
            fmt_opt_f64(r.ratio_b_frob, 6),
            fmt_opt_f64(r.ratio_b_offdiag, 6),
            fmt_opt_f64(r.ratio_phi, 6),
            fmt_opt_f64(r.ratio_phi2, 6),
            fmt_opt_f64(r.ratio_d2_phi, 6),
            fmt_opt_f64(r.ratio_d2_phi3, 6),
            fmt_opt_f64(r.ratio_phi_coexact, 6),
            fmt_opt_f64(r.ratio_phi3_coexact, 6),
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track_c_contrasts CSV");
}

fn main() {
    let t_total = Instant::now();
    fs::create_dir_all("results").expect("create results/");
    fs::create_dir_all("logs/timings").expect("create logs/timings/");

    let rk_bench = rk_benchmarks();
    let mut f_baseline_rows = Vec::new();
    let mut track_a_rows = Vec::new();
    let mut track_b_rows = Vec::new();
    let mut track_c_rows = Vec::new();
    let mut track_c_contrast_rows = Vec::new();
    let mut timing_entries = Vec::new();

    for &m in &SCALES_ALL {
        println!("\n============================================================");
        println!("SCALE M = {m}: F_ERATOSTHENES BASELINE + TRACK A + TRACK C");
        println!("============================================================");

        // Build Hodge engines once for this M across S3_4fold, S3_mod60, and R_div.
        let s3_4fold_patches = build_s3_4fold_cover(m);
        let s3_4fold_engine = HodgeEngine::new(SimplicialNerve::from_patches(m, &s3_4fold_patches));

        let s3_mod60_patches = build_s3_mod60_cover(m);
        let s3_mod60_engine = HodgeEngine::new(SimplicialNerve::from_patches(m, &s3_mod60_patches));

        let r_div_patches = build_divisibility_cover_8primes(m);
        let r_div_engine = HodgeEngine::new(SimplicialNerve::from_patches(m, &r_div_patches));
        println!(
            "  R_div nerve M={m}: (N0,N1,N2,N3,N4)=({},{},{},{},{}), betti={:?}",
            r_div_engine.nerve.s0.len(),
            r_div_engine.nerve.s1.len(),
            r_div_engine.nerve.s2.len(),
            r_div_engine.nerve.s3.len(),
            r_div_engine.nerve.s4.len(),
            r_div_engine.betti
        );

        let ones = vec![1.0f64; m];

        // Evaluate Track A conditions (saving F_Eratosthenes resolvent to reuse in Track C!).
        let mut f_res_saved: Option<(NtGraph, Vec<usize>, PrecomputedResolvent, FBaselineRecord)> =
            None;

        for cond_idx in 0..5usize {
            let t_b = Instant::now();
            let (cond, is_real, graph) = build_track_a_graph(cond_idx, m);
            let build_secs = t_b.elapsed().as_secs_f64();

            let (
                h_eff,
                schur_fac_secs,
                schur_sol_secs,
                maybe_f_base,
                maybe_f_omega,
            ) = if cond_idx == 2 {
                let omega = omega_for_graph(&graph);
                let (base_rec, h_eff, fs, ss, _, _) =
                    evaluate_f_baseline(m, &graph, &omega, &rk_bench);
                println!(
                    "[F_Baseline M={m}] H_RR <r>={:.5}±{:.5} degen={:.5} | H_eff <r>={:.5}±{:.5} W10_core={:?} rho_ch={:.4}",
                    base_rec.h_rr_gcc.mean_r,
                    base_rec.h_rr_gcc.se_r,
                    base_rec.h_rr_gcc.degeneracy_fraction_filtered,
                    base_rec.h_eff.mean_r,
                    base_rec.h_eff.se_r,
                    base_rec.h_eff_core.w10_theta_core,
                    base_rec.rho_chowla_bulk
                );
                (h_eff, fs, ss, Some(base_rec), Some(omega))
            } else {
                let mut schur = compute_sparse_schur(&graph, E0_SHIFT, true);
                let h_eff = schur.h_eff.take().expect("h_eff requested");
                (h_eff, schur.factor_seconds, schur.solve_seconds, None, None)
            };

            let t_evd = Instant::now();
            let res = PrecomputedResolvent::from_dense_c64(h_eff.as_ref(), E0_SHIFT, ETA_PV);
            let evd_resolvent_secs = t_evd.elapsed().as_secs_f64();
            drop(h_eff);

            let t_cl = Instant::now();
            // Track A: S3_4fold raw and balanced.
            for (norm_name, balanced) in [("raw", false), ("balanced", true)] {
                let (p_mat, _, _) =
                    build_weighted_patch_matrix(m, &s3_4fold_patches, &ones, balanced, false);
                let eval = evaluate_weighted_cech_cluster(&res, &s3_4fold_engine, &p_mat);
                let rec = make_track_a_record(
                    cond,
                    m,
                    "S3_4fold",
                    norm_name,
                    is_real,
                    &res,
                    &eval,
                );
                println!(
                    "  [TrackA] {:<20} M={:<4} S3_4fold/{:<8} |d2Phi2|/|d2Phi|={:?} f_coex(Phi)={:.4} f_coex(Phi3)={:.4}",
                    cond,
                    m,
                    norm_name,
                    rec.d2_phi2_over_d2_phi.map(|v| format!("{v:.4}")),
                    rec.f_coexact_phi,
                    rec.f_coexact_phi3
                );
                track_a_rows.push(rec);
            }

            // On F_Eratosthenes_SqrtN, also evaluate R_div raw vs balanced (exposing 4x4 leak!).
            if cond_idx == 2 {
                for (norm_name, balanced) in [("raw", false), ("balanced", true)] {
                    let (p_mat, _, _) =
                        build_weighted_patch_matrix(m, &r_div_patches, &ones, balanced, false);
                    let eval = evaluate_weighted_cech_cluster(&res, &r_div_engine, &p_mat);
                    let rec = make_track_a_record(
                        cond,
                        m,
                        "R_div",
                        norm_name,
                        is_real,
                        &res,
                        &eval,
                    );
                    println!(
                        "  [TrackA] {:<20} M={:<4} R_div/{:<8}    |d2Phi2|/|d2Phi|={:?} f_coex(Phi)={:.4} f_coex(Phi3)={:.4}",
                        cond,
                        m,
                        norm_name,
                        rec.d2_phi2_over_d2_phi.map(|v| format!("{v:.4}")),
                        rec.f_coexact_phi,
                        rec.f_coexact_phi3
                    );
                    track_a_rows.push(rec);
                }
            }
            let cluster_eval_secs = t_cl.elapsed().as_secs_f64();

            timing_entries.push(TimingEntry {
                track: "TrackA".to_string(),
                condition: cond.to_string(),
                m_interior: m,
                kappa: None,
                build_secs,
                schur_factor_secs: schur_fac_secs,
                schur_solve_secs: schur_sol_secs,
                evd_resolvent_secs,
                cluster_eval_secs,
            });

            if cond_idx == 2 {
                let base_rec = maybe_f_base.unwrap();
                let omega = maybe_f_omega.unwrap();
                f_baseline_rows.push(base_rec.clone());
                f_res_saved = Some((graph, omega, res, base_rec));
            }
        }

        // Track C on F_Eratosthenes_SqrtN reusing `f_res_saved`!
        {
            let (_f_graph, _f_omega, f_res, _) = f_res_saved.take().expect("F resolvent saved");
            let sieve = ArithSieve::new(m);
            let selberg = compute_selberg_sieve(m, &sieve);
            let kinds = [
                WeightingKind::Uniform,
                WeightingKind::SelbergSieve,
                WeightingKind::PrimesOmega1,
                WeightingKind::SemiprimesOmega2,
                WeightingKind::LiouvilleSigned,
            ];

            let mut prepped_weights: Vec<(WeightingKind, Vec<f64>, usize, f64)> =
                Vec::with_capacity(kinds.len());
            for &kind in &kinds {
                let (w, supp) = vertex_weights_for_kind(kind, m, &sieve, &selberg);
                let l1_sum: f64 = w.iter().map(|x| x.abs()).sum();
                prepped_weights.push((kind, w, supp, l1_sum));
            }

            let covs: Vec<(&str, &Vec<Vec<usize>>, &HodgeEngine)> = vec![
                ("S3_mod60", &s3_mod60_patches, &s3_mod60_engine),
                ("R_div", &r_div_patches, &r_div_engine),
            ];

            let t_c = Instant::now();
            for (cov_name, patches, engine) in covs {
                let mut evals: HashMap<&'static str, ClusterEvalOutput> = HashMap::new();
                for (kind, vweights, supp, l1_sum) in &prepped_weights {
                    let (p_mat, _, active_patches) =
                        build_weighted_patch_matrix(m, patches, vweights, true, kind.is_signed());
                    let eval = evaluate_weighted_cech_cluster(&f_res, engine, &p_mat);
                    let rp = eval.report_phi();
                    let rp2 = eval.report_phi2();
                    let rp3 = eval.report_phi3();

                    println!(
                        "  [TrackC] M={:<4} {:<8} {:<17} act={}/{} supp={:<4} ||B||={:.3e} |Phi|={:.3e} |d2Phi3|={:.3e} f_coex3={:.4}",
                        m,
                        cov_name,
                        kind.label(),
                        active_patches,
                        patches.len(),
                        supp,
                        eval.b_frob_norm,
                        rp.phi_norm2,
                        rp3.bianchi_norm2,
                        rp3.f_coexact
                    );

                    track_c_rows.push(TrackCWeightingRecord {
                        m_interior: m,
                        cover_name: cov_name.to_string(),
                        weighting: kind.label().to_string(),
                        z_level: selberg.z,
                        j_z: selberg.j_z,
                        support_count: *supp,
                        weight_l1_sum: *l1_sum,
                        active_patch_count: active_patches,
                        n0: rp.n0,
                        n1: rp.n1,
                        n2: rp.n2,
                        n3: rp.n3,
                        betti: rp.betti,
                        b_frob_norm: eval.b_frob_norm,
                        b_offdiag_norm: l2_norm(&eval.b_offdiag),
                        phi_norm2: rp.phi_norm2,
                        phi2_norm2: rp2.phi_norm2,
                        phi3_norm2: rp3.phi_norm2,
                        d2_phi_norm2: rp.bianchi_norm2,
                        d2_phi2_norm2: rp2.bianchi_norm2,
                        d2_phi3_norm2: rp3.bianchi_norm2,
                        d2_phi2_over_d2_phi: opt_ratio(rp2.bianchi_norm2, rp.bianchi_norm2),
                        f_exact_phi: rp.f_exact,
                        f_coexact_phi: rp.f_coexact,
                        f_harm_phi: rp.f_harm,
                        f_exact_phi2: rp2.f_exact,
                        f_coexact_phi2: rp2.f_coexact,
                        f_exact_phi3: rp3.f_exact,
                        f_coexact_phi3: rp3.f_coexact,
                        phi_coexact_norm2: rp.coexact_norm2,
                        phi3_coexact_norm2: rp3.coexact_norm2,
                    });
                    evals.insert(kind.label(), eval);
                }

                let contrast_pairs = [
                    ("Primes_Omega1", "Semiprimes_Omega2"),
                    ("Selberg_Sieve", "Primes_Omega1"),
                    ("Selberg_Sieve", "Semiprimes_Omega2"),
                    ("Uniform", "Selberg_Sieve"),
                    ("Primes_Omega1", "Liouville_Signed"),
                    ("Semiprimes_Omega2", "Liouville_Signed"),
                ];
                for (ka, kb) in contrast_pairs {
                    let ea = &evals[ka];
                    let eb = &evals[kb];
                    let rec = TrackCContrastRecord {
                        m_interior: m,
                        cover_name: cov_name.to_string(),
                        weight_a: ka.to_string(),
                        weight_b: kb.to_string(),
                        cos_b_full: safe_cosine(&ea.b_full, &eb.b_full),
                        cos_b_offdiag: safe_cosine(&ea.b_offdiag, &eb.b_offdiag),
                        cos_phi: safe_cosine(&ea.phi, &eb.phi),
                        cos_phi2: safe_cosine(&ea.phi2, &eb.phi2),
                        cos_phi3: safe_cosine(&ea.phi3, &eb.phi3),
                        cos_d2_phi: safe_cosine(&ea.d2_phi, &eb.d2_phi),
                        cos_d2_phi2: safe_cosine(&ea.d2_phi2, &eb.d2_phi2),
                        cos_d2_phi3: safe_cosine(&ea.d2_phi3, &eb.d2_phi3),
                        cos_phi_coexact: safe_cosine(
                            &ea.hodge_phi.phi_coexact,
                            &eb.hodge_phi.phi_coexact,
                        ),
                        cos_phi3_coexact: safe_cosine(
                            &ea.hodge_phi3.phi_coexact,
                            &eb.hodge_phi3.phi_coexact,
                        ),
                        ratio_b_frob: opt_ratio(ea.b_frob_norm, eb.b_frob_norm),
                        ratio_b_offdiag: opt_ratio(
                            l2_norm(&ea.b_offdiag),
                            l2_norm(&eb.b_offdiag),
                        ),
                        ratio_phi: opt_ratio(ea.report_phi().phi_norm2, eb.report_phi().phi_norm2),
                        ratio_phi2: opt_ratio(
                            ea.report_phi2().phi_norm2,
                            eb.report_phi2().phi_norm2,
                        ),
                        ratio_d2_phi: opt_ratio(
                            ea.report_phi().bianchi_norm2,
                            eb.report_phi().bianchi_norm2,
                        ),
                        ratio_d2_phi3: opt_ratio(
                            ea.report_phi3().bianchi_norm2,
                            eb.report_phi3().bianchi_norm2,
                        ),
                        ratio_phi_coexact: opt_ratio(
                            ea.report_phi().coexact_norm2,
                            eb.report_phi().coexact_norm2,
                        ),
                        ratio_phi3_coexact: opt_ratio(
                            ea.report_phi3().coexact_norm2,
                            eb.report_phi3().coexact_norm2,
                        ),
                    };
                    if ka == "Primes_Omega1" && kb == "Semiprimes_Omega2" {
                        println!(
                            "    -> Contrast Omega1 vs Omega2 ({cov_name}): cos(B_off)={:?}, cos(Phi2)={:?}, cos(d2Phi3)={:?}, cos(Phi3_coex)={:?}",
                            rec.cos_b_offdiag.map(|v| format!("{v:.4}")),
                            rec.cos_phi2.map(|v| format!("{v:.4}")),
                            rec.cos_d2_phi3.map(|v| format!("{v:.4}")),
                            rec.cos_phi3_coexact.map(|v| format!("{v:.4}"))
                        );
                    }
                    track_c_contrast_rows.push(rec);
                }
            }
            timing_entries.push(TimingEntry {
                track: "TrackC".to_string(),
                condition: "F_Eratosthenes_SqrtN".to_string(),
                m_interior: m,
                kappa: None,
                build_secs: 0.0,
                schur_factor_secs: 0.0,
                schur_solve_secs: 0.0,
                evd_resolvent_secs: 0.0,
                cluster_eval_secs: t_c.elapsed().as_secs_f64(),
            });
        }
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }

    println!("\n============================================================");
    println!("TRACK B: CHOWLA EQUAL-PARITY BRIDGE DIAL (E0 = 0.5, eta = 0.125)");
    println!("============================================================");

    for &m in &SCALES_TRACK_B {
        let s3_patches = build_s3_4fold_cover(m);
        let s3_engine = HodgeEngine::new(SimplicialNerve::from_patches(m, &s3_patches));
        let ones = vec![1.0f64; m];
        let (p_mat, _, _) = build_weighted_patch_matrix(m, &s3_patches, &ones, true, false);

        for cond_idx in [0usize, 1, 2] {
            let t_base = Instant::now();
            let (cond_name, _, base_graph) = build_track_a_graph(cond_idx, m);
            let omega = omega_for_graph(&base_graph);
            let rho_ch = rho_chowla_bulk(&omega, m);
            let base_build_secs = t_base.elapsed().as_secs_f64();

            for &kappa in &KAPPAS_TRACK_B {
                let t_dial = Instant::now();
                let dial_graph = build_chowla_dial_graph(&base_graph, &omega, kappa);
                let build_secs = (if kappa == 0.0 { base_build_secs } else { 0.0 })
                    + t_dial.elapsed().as_secs_f64();

                let mut schur = compute_sparse_schur(&dial_graph, E0_SHIFT, true);
                let h_eff = schur.h_eff.take().expect("h_eff requested");
                let (h_eff_spec, h_eff_core, _) =
                    analyze_operator_with_core("H_eff_kappa", h_eff.as_ref(), &rk_bench, false);

                let t_evd = Instant::now();
                let res = PrecomputedResolvent::from_dense_c64(h_eff.as_ref(), E0_SHIFT, ETA_PV);
                let evd_secs = t_evd.elapsed().as_secs_f64();
                drop(h_eff);

                let t_cl = Instant::now();
                let eval = evaluate_weighted_cech_cluster(&res, &s3_engine, &p_mat);
                let cl_secs = t_cl.elapsed().as_secs_f64();
                let rp = eval.report_phi();
                let rp2 = eval.report_phi2();
                let rp3 = eval.report_phi3();

                let rec = TrackBRecord {
                    condition: cond_name.to_string(),
                    m_interior: m,
                    kappa,
                    rho_chowla_bulk: rho_ch,
                    num_components_r: dial_graph.telemetry.num_components_r,
                    gcc_size_r: dial_graph.telemetry.gcc_size_r,
                    d_boundary_r: dial_graph.telemetry.d_boundary_r,
                    cut_edges: dial_graph.telemetry.cut_edges,
                    solver_rel_residual: schur.solver_rel_residual,
                    sigma_rel_asym_frob: schur.sigma_rel_asym_frob,
                    h_eff: h_eff_spec,
                    h_eff_core,
                    phi_norm2: rp.phi_norm2,
                    phi2_norm2: rp2.phi_norm2,
                    phi3_norm2: rp3.phi_norm2,
                    d2_phi_norm2: rp.bianchi_norm2,
                    d2_phi2_norm2: rp2.bianchi_norm2,
                    d2_phi3_norm2: rp3.bianchi_norm2,
                    d2_phi2_over_d2_phi: opt_ratio(rp2.bianchi_norm2, rp.bianchi_norm2),
                    f_exact_phi: rp.f_exact,
                    f_coexact_phi: rp.f_coexact,
                    f_harm_phi: rp.f_harm,
                    f_exact_phi2: rp2.f_exact,
                    f_coexact_phi2: rp2.f_coexact,
                    f_exact_phi3: rp3.f_exact,
                    f_coexact_phi3: rp3.f_coexact,
                    cos_d2_phi_phi3: safe_cosine(&eval.d2_phi, &eval.d2_phi3),
                };

                println!(
                    "  [TrackB] {:<20} M={:<4} k={:.2} gcc={}/{} <r>={:.4} |Phi|={:.3e} |d2Phi|={:.3e} f_coex={:.4} f_coex3={:.4}",
                    rec.condition,
                    m,
                    kappa,
                    rec.gcc_size_r,
                    rec.num_components_r,
                    rec.h_eff.mean_r,
                    rec.phi_norm2,
                    rec.d2_phi_norm2,
                    rec.f_coexact_phi,
                    rec.f_coexact_phi3
                );

                timing_entries.push(TimingEntry {
                    track: "TrackB".to_string(),
                    condition: cond_name.to_string(),
                    m_interior: m,
                    kappa: Some(kappa),
                    build_secs,
                    schur_factor_secs: schur.factor_seconds,
                    schur_solve_secs: schur.solve_seconds,
                    evd_resolvent_secs: evd_secs,
                    cluster_eval_secs: cl_secs,
                });
                track_b_rows.push(rec);
                let _ = std::io::Write::flush(&mut std::io::stdout());
            }
        }
    }

    let report = NtConj3Report {
        experiment_id: "nt_conj3_parity".to_string(),
        prng_count: 0,
        tuned_parameter_count: 0,
        benchmarks: BenchmarksRound3 {
            e0_shift: E0_SHIFT,
            eta_pv: ETA_PV,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            w10_goe_asymp: w_goe_asymp(10),
            w10_gue_asymp: w_gue_asymp(10),
            slope_w_goe: SIGMA2_SLOPE_GOE,
            slope_w_gue: SIGMA2_SLOPE_GUE,
        },
        f_eratosthenes_baseline: f_baseline_rows,
        track_a_pair_cluster: track_a_rows,
        track_b_chowla_dial: track_b_rows,
        track_c_selberg_parity: track_c_rows,
        track_c_contrasts: track_c_contrast_rows,
    };

    let json_text = serde_json::to_string_pretty(&report).expect("serialize nt_conj3_parity JSON");
    fs::write("results/nt_conj3_parity_metrics.json", json_text + "\n")
        .expect("write results/nt_conj3_parity_metrics.json");

    write_track_a_csv(
        Path::new("results/nt_conj3_parity_track_a.csv"),
        &report.track_a_pair_cluster,
    );
    write_track_b_csv(
        Path::new("results/nt_conj3_parity_track_b.csv"),
        &report.track_b_chowla_dial,
    );
    write_track_c_csv(
        Path::new("results/nt_conj3_parity_track_c.csv"),
        &report.track_c_selberg_parity,
    );
    write_track_c_contrasts_csv(
        Path::new("results/nt_conj3_parity_track_c_contrasts.csv"),
        &report.track_c_contrasts,
    );

    let timing_payload = TimingPayload {
        total_wall_secs: t_total.elapsed().as_secs_f64(),
        entries: timing_entries,
    };
    write_timing_json("nt_conj3_parity", &timing_payload);

    println!(
        "\nCompleted NT-ROUND-3 suite in {:.2}s. Written results/nt_conj3_parity_* and logs/timings/nt_conj3_parity.json.",
        timing_payload.total_wall_secs
    );
}
