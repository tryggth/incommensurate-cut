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
use incommensurate_cut_experiment::nt_carry::graphs::GraphTelemetry;
use incommensurate_cut_experiment::nt_carry::parity::{
    build_divisibility_cover_shifted_8primes, build_eratosthenes_sqrtn, build_s3_crt_hi_cover,
    build_s3_mod60_cover, build_weighted_patch_matrix, compute_selberg_sieve,
    evaluate_weighted_cech_cluster_fast, l2_norm, omega_for_graph, rho_chowla_bulk, safe_cosine,
    verified_evd_owned_c64, vertex_weights_for_kind, ArithSieve, ClusterEvalOutput,
    DeciderResolvent, WeightingKind,
};
use incommensurate_cut_experiment::nt_carry::round2::{
    analyze_verified_evd_with_core, CoreLongRangeReport,
};
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::nt_carry::OperatorSpectralReport;
use incommensurate_cut_experiment::part1_spectral::long_range::{
    rk_benchmarks, w_goe_asymp, w_gue_asymp,
};
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{HodgeEngine, SimplicialNerve};
use serde::Serialize;

const ETA_PV: f64 = 0.125;
const SCALES_DECIDER: [usize; 6] = [512, 1024, 2048, 3072, 4096, 6144];

#[derive(Clone, Debug, Serialize)]
struct BenchmarksDecider {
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
struct DeciderBaselineRecord {
    m_interior: usize,
    n_total: usize,
    p_max: u32,
    num_primes: usize,
    rho_chowla_bulk: f64,
    solver_rel_residual: f64,
    sigma_rel_asym_frob: f64,
    telemetry: GraphTelemetry,
    h_eff: OperatorSpectralReport,
    h_eff_core: CoreLongRangeReport,
}

#[derive(Clone, Debug, Serialize)]
struct DeciderWeightingRecord {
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
struct DeciderContrastRecord {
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
struct ContrastAggregate {
    weight_a: String,
    weight_b: String,
    cover_scope: String,
    min_m: usize,
    n_pairs: usize,
    n_valid_d2_phi3: usize,
    cos_d2_phi3_neg_count: usize,
    cos_d2_phi3_pos_count: usize,
    cos_d2_phi3_mean: Option<f64>,
    cos_d2_phi3_std: Option<f64>,
    cos_d2_phi3_min: Option<f64>,
    cos_d2_phi3_max: Option<f64>,
    cos_phi3_coexact_mean: Option<f64>,
    cos_phi3_coexact_std: Option<f64>,
    cos_b_offdiag_mean: Option<f64>,
    ratio_d2_phi3_mean: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
struct DeciderTimingEntry {
    m_interior: usize,
    build_secs: f64,
    schur_factor_secs: f64,
    schur_solve_secs: f64,
    evd_secs: f64,
    spectral_secs: f64,
    resolvent_secs: f64,
    cluster_eval_secs: f64,
}

#[derive(Clone, Debug, Serialize)]
struct DeciderTimingPayload {
    total_wall_secs: f64,
    entries: Vec<DeciderTimingEntry>,
}

#[derive(Clone, Debug, Serialize)]
struct NtConj3bDeciderReport {
    experiment_id: String,
    prng_count: usize,
    tuned_parameter_count: usize,
    benchmarks: BenchmarksDecider,
    baseline: Vec<DeciderBaselineRecord>,
    weightings: Vec<DeciderWeightingRecord>,
    contrasts: Vec<DeciderContrastRecord>,
    summary_contrasts: Vec<ContrastAggregate>,
}

fn opt_ratio(num: f64, den: f64) -> Option<f64> {
    if den > 1e-30 && num.is_finite() && den.is_finite() {
        Some(num / den)
    } else {
        None
    }
}

fn mean_std(vals: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    if vals.is_empty() {
        return (None, None, None, None);
    }
    let n = vals.len() as f64;
    let mean = vals.iter().sum::<f64>() / n;
    let var = if vals.len() >= 2 {
        vals.iter().map(|&v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1.0)
    } else {
        0.0
    };
    let min_v = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let max_v = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (Some(mean), Some(var.sqrt()), Some(min_v), Some(max_v))
}

fn aggregate_contrast(
    rows: &[DeciderContrastRecord],
    weight_a: &str,
    weight_b: &str,
    cover_scope: &str,
    min_m: usize,
) -> ContrastAggregate {
    let filtered: Vec<&DeciderContrastRecord> = rows
        .iter()
        .filter(|r| {
            r.weight_a == weight_a
                && r.weight_b == weight_b
                && r.m_interior >= min_m
                && (cover_scope == "ALL" || r.cover_name == cover_scope)
        })
        .collect();

    let d2p3_vals: Vec<f64> = filtered.iter().filter_map(|r| r.cos_d2_phi3).collect();
    let neg_cnt = d2p3_vals.iter().filter(|&&v| v < 0.0).count();
    let pos_cnt = d2p3_vals.iter().filter(|&&v| v >= 0.0).count();
    let (mean_d2, std_d2, min_d2, max_d2) = mean_std(&d2p3_vals);

    let cx3_vals: Vec<f64> = filtered.iter().filter_map(|r| r.cos_phi3_coexact).collect();
    let (mean_cx3, std_cx3, _, _) = mean_std(&cx3_vals);

    let boff_vals: Vec<f64> = filtered.iter().filter_map(|r| r.cos_b_offdiag).collect();
    let (mean_boff, _, _, _) = mean_std(&boff_vals);

    let rat_vals: Vec<f64> = filtered.iter().filter_map(|r| r.ratio_d2_phi3).collect();
    let (mean_rat, _, _, _) = mean_std(&rat_vals);

    ContrastAggregate {
        weight_a: weight_a.to_string(),
        weight_b: weight_b.to_string(),
        cover_scope: cover_scope.to_string(),
        min_m,
        n_pairs: filtered.len(),
        n_valid_d2_phi3: d2p3_vals.len(),
        cos_d2_phi3_neg_count: neg_cnt,
        cos_d2_phi3_pos_count: pos_cnt,
        cos_d2_phi3_mean: mean_d2,
        cos_d2_phi3_std: std_d2,
        cos_d2_phi3_min: min_d2,
        cos_d2_phi3_max: max_d2,
        cos_phi3_coexact_mean: mean_cx3,
        cos_phi3_coexact_std: std_cx3,
        cos_b_offdiag_mean: mean_boff,
        ratio_d2_phi3_mean: mean_rat,
    }
}

fn write_baseline_csv(path: &Path, rows: &[DeciderBaselineRecord]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "m_interior,n_total,p_max,num_primes,d_boundary_r,cut_edges,rho_chowla_bulk,solver_rel_residual,sigma_rel_asym_frob,h_eff_mean_r,h_eff_se_r,h_eff_z_goe,h_eff_z_gue,h_eff_degen_filtered,h_eff_w10,h_eff_w10_core,h_eff_w10_core_se,h_eff_slope_core,h_eff_r2_core,h_eff_i2_tilde,h_eff_evd_res,h_eff_evd_ortho".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{},{},{:.6},{:.3e},{:.3e},{:.6},{:.6},{},{},{:.6},{},{},{},{},{},{},{:.3e},{:.3e}",
            r.m_interior,
            r.n_total,
            r.p_max,
            r.num_primes,
            r.telemetry.d_boundary_r,
            r.telemetry.cut_edges,
            r.rho_chowla_bulk,
            r.solver_rel_residual,
            r.sigma_rel_asym_frob,
            r.h_eff.mean_r,
            r.h_eff.se_r,
            fmt_opt_f64(r.h_eff.z_goe, 4),
            fmt_opt_f64(r.h_eff.z_gue, 4),
            r.h_eff.degen_fraction_filtered_compat(),
            fmt_opt_f64(r.h_eff.w10_theta, 6),
            fmt_opt_f64(r.h_eff_core.w10_theta_core, 6),
            fmt_opt_f64(r.h_eff_core.w10_theta_core_se, 6),
            fmt_opt_f64(r.h_eff_core.slope_w_core, 6),
            fmt_opt_f64(r.h_eff_core.r2_w_core, 6),
            fmt_opt_f64(r.h_eff.i2_tilde_mean, 6),
            r.h_eff.evd_rel_residual,
            r.h_eff.evd_ortho_err,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write decider baseline CSV");
}

trait CompatDegen {
    fn degen_fraction_filtered_compat(&self) -> f64;
}

impl CompatDegen for OperatorSpectralReport {
    fn degen_fraction_filtered_compat(&self) -> f64 {
        self.degeneracy_fraction_filtered
    }
}

fn write_weightings_csv(path: &Path, rows: &[DeciderWeightingRecord]) {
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
    fs::write(path, lines.join("\n") + "\n").expect("write decider weightings CSV");
}

fn write_contrasts_csv(path: &Path, rows: &[DeciderContrastRecord]) {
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
    fs::write(path, lines.join("\n") + "\n").expect("write decider contrasts CSV");
}

fn main() {
    let t_total = Instant::now();
    fs::create_dir_all("results").expect("create results/");
    fs::create_dir_all("logs/timings").expect("create logs/timings/");

    let rk_bench = rk_benchmarks();
    let mut baseline_rows = Vec::new();
    let mut weighting_rows = Vec::new();
    let mut contrast_rows = Vec::new();
    let mut timing_entries = Vec::new();

    for &m in &SCALES_DECIDER {
        println!("\n============================================================");
        println!("NT-ROUND-3B DECIDER SCALE M = {m} (N = {})", 2 * m);
        println!("============================================================");

        let t_b = Instant::now();
        let graph = build_eratosthenes_sqrtn(m);
        let omega = omega_for_graph(&graph);
        let rho_ch = rho_chowla_bulk(&omega, m);
        drop(omega);
        let n_total = graph.n_total;
        let p_max = *graph.primes.last().unwrap_or(&0);
        let num_primes = graph.primes.len();
        let telemetry = graph.telemetry.clone();
        let build_secs = t_b.elapsed().as_secs_f64();

        let mut schur = compute_sparse_schur(&graph, E0_SHIFT, true);
        let schur_factor_secs = schur.factor_seconds;
        let schur_solve_secs = schur.solve_seconds;
        let solver_rel_residual = schur.solver_rel_residual;
        let sigma_rel_asym_frob = schur.sigma_rel_asym_frob;
        let h_eff = schur.h_eff.take().expect("h_eff requested");
        drop(schur);
        drop(graph);

        let t_evd = Instant::now();
        let evd = verified_evd_owned_c64(h_eff);
        let evd_secs = t_evd.elapsed().as_secs_f64();

        let t_spec = Instant::now();
        let (h_eff_spec, h_eff_core) = analyze_verified_evd_with_core("H_eff", &evd, &rk_bench);
        let spectral_secs = t_spec.elapsed().as_secs_f64();

        let t_res = Instant::now();
        let res = DeciderResolvent::from_verified_evd(evd, E0_SHIFT, ETA_PV);
        let resolvent_secs = t_res.elapsed().as_secs_f64();

        println!(
            "  [Baseline M={m}] N={n_total} p_max={p_max} (#p={num_primes}) |dR|={} cut={} | H_eff <r>={:.5}±{:.5} (z_GUE={:?}) W10_core={:?} <I2>={:?}",
            telemetry.d_boundary_r,
            telemetry.cut_edges,
            h_eff_spec.mean_r,
            h_eff_spec.se_r,
            h_eff_spec.z_gue.map(|v| format!("{v:.2}")),
            h_eff_core.w10_theta_core.map(|v| format!("{v:.4}")),
            h_eff_spec.i2_tilde_mean.map(|v| format!("{v:.4}")),
        );

        baseline_rows.push(DeciderBaselineRecord {
            m_interior: m,
            n_total,
            p_max,
            num_primes,
            rho_chowla_bulk: rho_ch,
            solver_rel_residual,
            sigma_rel_asym_frob,
            telemetry,
            h_eff: h_eff_spec,
            h_eff_core,
        });

        let sieve = ArithSieve::new(m);
        let selberg = compute_selberg_sieve(m, &sieve);
        let kinds = [
            WeightingKind::Uniform,
            WeightingKind::SelbergSieve,
            WeightingKind::PrimesOmega1,
            WeightingKind::SemiprimesOmega2,
            WeightingKind::PrimesOmega1Matched,
            WeightingKind::PrimesEvenRank,
            WeightingKind::PrimesOddRank,
        ];

        let mut prepped_weights = Vec::with_capacity(kinds.len());
        for &kind in &kinds {
            let (w, supp) = vertex_weights_for_kind(kind, m, &sieve, &selberg);
            let l1_sum: f64 = w.iter().map(|x| x.abs()).sum();
            prepped_weights.push((kind, w, supp, l1_sum));
        }
        assert_eq!(
            prepped_weights[4].2, prepped_weights[3].2,
            "Matched prime support != Semiprimes_Omega2 support at M={m}"
        );

        let covers: [(&'static str, Vec<Vec<usize>>); 3] = [
            ("S3_mod60", build_s3_mod60_cover(m)),
            ("S3_crt_hi", build_s3_crt_hi_cover(m)),
            ("R_div_shift", build_divisibility_cover_shifted_8primes(m)),
        ];

        let t_cl = Instant::now();
        for (cov_name, patches) in &covers {
            let nerve = SimplicialNerve::from_patches(m, patches);
            let engine = HodgeEngine::new(nerve);
            let mut evals: HashMap<&'static str, ClusterEvalOutput> = HashMap::new();

            for (kind, vweights, supp, l1_sum) in &prepped_weights {
                let (p_mat, _, active_patches) =
                    build_weighted_patch_matrix(m, patches, vweights, true, kind.is_signed());

                if *cov_name == "S3_mod60" || *cov_name == "S3_crt_hi" {
                    assert_eq!(
                        active_patches, 8,
                        "Expected 8/8 active patches on {cov_name} at M={m} for {}",
                        kind.label()
                    );
                } else if m >= 1024
                    && matches!(kind, WeightingKind::PrimesOmega1 | WeightingKind::SemiprimesOmega2)
                {
                    assert_eq!(
                        active_patches, 8,
                        "Expected 8/8 active patches on R_div_shift at M={m} for {}",
                        kind.label()
                    );
                } else if m >= 2048 {
                    assert_eq!(
                        active_patches, 8,
                        "Expected 8/8 active patches on R_div_shift at M={m} for {}",
                        kind.label()
                    );
                }

                let eval = evaluate_weighted_cech_cluster_fast(&res, &engine, &p_mat);
                let rp = eval.report_phi();
                let rp2 = eval.report_phi2();
                let rp3 = eval.report_phi3();

                weighting_rows.push(DeciderWeightingRecord {
                    m_interior: m,
                    cover_name: (*cov_name).to_string(),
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
                ("Primes_Omega1_Matched", "Semiprimes_Omega2"),
                ("Primes_EvenRank", "Primes_OddRank"),
                ("Selberg_Sieve", "Primes_Omega1_Matched"),
                ("Selberg_Sieve", "Semiprimes_Omega2"),
            ];
            for (ka, kb) in contrast_pairs {
                let ea = &evals[ka];
                let eb = &evals[kb];
                let rec = DeciderContrastRecord {
                    m_interior: m,
                    cover_name: (*cov_name).to_string(),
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
                if (ka == "Primes_Omega1_Matched" && kb == "Semiprimes_Omega2")
                    || (ka == "Primes_EvenRank" && kb == "Primes_OddRank")
                {
                    println!(
                        "  [M={m} {cov_name:<11}] {ka:<21} vs {kb:<17}: cos(B_off)={:?} cos(d2Phi3)={:?} cos(Phi3_cx)={:?} r(d2P3)={:?}",
                        rec.cos_b_offdiag.map(|v| format!("{v:.4}")),
                        rec.cos_d2_phi3.map(|v| format!("{v:.4}")),
                        rec.cos_phi3_coexact.map(|v| format!("{v:.4}")),
                        rec.ratio_d2_phi3.map(|v| format!("{v:.4}")),
                    );
                }
                contrast_rows.push(rec);
            }
        }
        let cluster_eval_secs = t_cl.elapsed().as_secs_f64();
        drop(res);

        timing_entries.push(DeciderTimingEntry {
            m_interior: m,
            build_secs,
            schur_factor_secs,
            schur_solve_secs,
            evd_secs,
            spectral_secs,
            resolvent_secs,
            cluster_eval_secs,
        });
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }

    let mut summary_contrasts = Vec::new();
    for (ka, kb) in [
        ("Primes_Omega1", "Semiprimes_Omega2"),
        ("Primes_Omega1_Matched", "Semiprimes_Omega2"),
        ("Primes_EvenRank", "Primes_OddRank"),
        ("Selberg_Sieve", "Primes_Omega1_Matched"),
        ("Selberg_Sieve", "Semiprimes_Omega2"),
    ] {
        for cover_scope in ["ALL", "S3_mod60", "S3_crt_hi", "R_div_shift"] {
            for min_m in [512usize, 2048] {
                summary_contrasts.push(aggregate_contrast(
                    &contrast_rows,
                    ka,
                    kb,
                    cover_scope,
                    min_m,
                ));
            }
        }
    }

    let report = NtConj3bDeciderReport {
        experiment_id: "nt_conj3b_decider".to_string(),
        prng_count: 0,
        tuned_parameter_count: 0,
        benchmarks: BenchmarksDecider {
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
        baseline: baseline_rows,
        weightings: weighting_rows,
        contrasts: contrast_rows,
        summary_contrasts,
    };

    let json_text =
        serde_json::to_string_pretty(&report).expect("serialize nt_conj3b_decider JSON");
    fs::write("results/nt_conj3b_decider_metrics.json", json_text + "\n")
        .expect("write results/nt_conj3b_decider_metrics.json");

    write_baseline_csv(
        Path::new("results/nt_conj3b_decider_baseline.csv"),
        &report.baseline,
    );
    write_weightings_csv(
        Path::new("results/nt_conj3b_decider_weightings.csv"),
        &report.weightings,
    );
    write_contrasts_csv(
        Path::new("results/nt_conj3b_decider_contrasts.csv"),
        &report.contrasts,
    );

    let timing_payload = DeciderTimingPayload {
        total_wall_secs: t_total.elapsed().as_secs_f64(),
        entries: timing_entries,
    };
    write_timing_json("nt_conj3b_decider", &timing_payload);

    println!(
        "\nCompleted NT-ROUND-3B Decider in {:.2}s. Written results/nt_conj3b_decider_* and logs/timings/nt_conj3b_decider.json.",
        timing_payload.total_wall_secs
    );
}
