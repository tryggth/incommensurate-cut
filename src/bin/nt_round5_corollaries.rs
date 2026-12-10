use std::fs;
use std::path::Path;
use std::time::Instant;

use faer::c64;
use serde::Serialize;

use incommensurate_cut_experiment::core::io::{csv_escape, fmt_opt_f64, write_timing_json};
use incommensurate_cut_experiment::nt_carry::cooperon::{CharSpec, Track6B2EquidistRow};
use incommensurate_cut_experiment::nt_carry::corollaries::{
    compute_uhp_sparse_schur, eval_pole_separated_cech_sweep, evaluate_referee_1x4_uhp_witness,
    evaluate_track5b_graph, evaluate_track5c2_ihara, run_track5a_weyl_audit, BenchmarksRound5,
    Track5APolePointRow, Track5APoleSweepSummary, Track5AWeylAuditRow, Track5BBundle,
    Track5C2IharaSpecRow, UhpSchurRankResult, POLE_EPS_RATIOS, WEYL_GAMMAS,
};
use incommensurate_cut_experiment::nt_carry::graphs::{
    build_odometer_torus3, build_smooth_graph_with_mult_weight, SmoothOrdMode,
};
use incommensurate_cut_experiment::nt_carry::parity::{
    build_eratosthenes_sqrtn, build_s3_mod60_cover,
};
use incommensurate_cut_experiment::nt_carry::round2::{
    build_beurling_equal_norm, build_s3_4fold_cover, build_smooth_real_graph,
};
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur_with_chunk;
use incommensurate_cut_experiment::part3_eth::eth::EigenDecomposition;

#[derive(Clone, Debug, Serialize)]
struct NtRound5Report {
    experiment_id: String,
    prng_count: usize,
    tuned_parameter_count: usize,
    benchmarks: BenchmarksRound5,
    track5a_pole_summaries: Vec<Track5APoleSweepSummary>,
    track5a_weyl_audit: Vec<Track5AWeylAuditRow>,
    track5b_bundles: Vec<Track5BBundle>,
    track5c1_uhp_rank: Vec<UhpSchurRankResult>,
    track5c2_ihara_spec: Vec<Track5C2IharaSpecRow>,
    track5c2_ihara_ldos: Vec<Track6B2EquidistRow>,
}

#[derive(Clone, Debug, Serialize)]
struct Round5TimingPayload {
    total_wall_secs: f64,
    track5a_secs: f64,
    track5b_secs: f64,
    track5c1_secs: f64,
    track5c2_secs: f64,
    peak_rss_mb: Option<f64>,
}

fn read_peak_rss_mb() -> Option<f64> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let kb_str = rest.trim().split_whitespace().next()?;
            let kb: f64 = kb_str.parse().ok()?;
            return Some(kb / 1024.0);
        }
    }
    None
}

fn write_track5a_pole_csv(path: &Path, summaries: &[Track5APoleSweepSummary]) {
    let total_rows: usize = summaries.iter().map(|s| s.rows.len()).sum();
    let mut lines = Vec::with_capacity(total_rows + 1);
    lines.push(
        "condition,cover_name,m_interior,idx0,lambda_0,delta_loc,eps_ratio,eps,e_probe,eta,a0,var_std_u0_patch,cv_std_u0_patch,coex2_rel_std,coex2_rel_eig,phi_norm2_std,bianchi_norm2_std,f_exact_std,f_coexact_std,phi_norm2_eig,bianchi_norm2_eig,f_exact_eig,f_coexact_eig".to_string(),
    );
    for s in summaries {
        for r in &s.rows {
            let row: &Track5APolePointRow = r;
            lines.push(format!(
                "{},{},{},{},{:.9},{:.9},{:.8},{:.9e},{:.9},{:.9e},{:.9e},{:.6e},{:.6},{:.6e},{:.6e},{:.6e},{:.6e},{:.9},{:.9},{:.6e},{:.6e},{:.9},{:.9}",
                csv_escape(&row.condition),
                csv_escape(&row.cover_name),
                row.m_interior,
                row.idx0,
                row.lambda_0,
                row.delta_loc,
                row.eps_ratio,
                row.eps,
                row.e_probe,
                row.eta,
                row.a0,
                row.var_std_u0_patch,
                row.cv_std_u0_patch,
                row.coex2_rel_std,
                row.coex2_rel_eig,
                row.phi_norm2_std,
                row.bianchi_norm2_std,
                row.f_exact_std,
                row.f_coexact_std,
                row.phi_norm2_eig,
                row.bianchi_norm2_eig,
                row.f_exact_eig,
                row.f_coexact_eig,
            ));
        }
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track5a pole CSV");
}

fn write_track5a_weyl_csv(path: &Path, rows: &[Track5AWeylAuditRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "condition,cover_name,m_interior,gamma,lambda_max,closest_idx_05,closest_lam_05,mean_r_full,se_r_full,mean_r_loc50,se_r_loc50,w10_core,w10_core_se,cech_phi_norm2,cech_bianchi_norm2,cech_f_exact,cech_f_coexact".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{:.2},{:.9},{},{:.9},{:.6},{:.6},{:.6},{:.6},{},{},{:.6e},{:.6e},{:.6},{:.6}",
            csv_escape(&r.condition),
            csv_escape(&r.cover_name),
            r.m_interior,
            r.gamma,
            r.lambda_max,
            r.closest_idx_05,
            r.closest_lam_05,
            r.mean_r_full,
            r.se_r_full,
            r.mean_r_loc50,
            r.se_r_loc50,
            fmt_opt_f64(r.w10_core, 6),
            fmt_opt_f64(r.w10_core_se, 6),
            r.cech_phi_norm2,
            r.cech_bianchi_norm2,
            r.cech_f_exact,
            r.cech_f_coexact,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track5a weyl CSV");
}

fn write_track5b_csv(path: &Path, bundles: &[Track5BBundle]) {
    let mut lines = Vec::with_capacity(bundles.len() + 1);
    lines.push(
        "condition,m_interior,n_total,is_real,schur_rel_residual,evd_rel_residual,evd_ortho_err,d_active,null_kernel_count,degen_frac_filtered,mean_r,se_r,z_poi,z_goe,z_gue,i2_tilde_mean,i2_tilde_se,k_core,unfolding_monotonic,unfolding_max_abs_dev,w10_core,w10_core_se,slope_w_core,slope_w_core_se,max_gk_sum_rule_err,cj_0,cj_1,cj_2,msd_1,msd_5,msd_15,msd_25,d_eff_1,d_eff_15,d_eff_25,overshoot_ratio_1_15,backscatter_cum_1_14,backscatter_cum_1_24,min_cj_norm,mean_k_b1_5,short_deficit_gue_b1_5,short_deficit_goe_b1_5,ramp_ratio_gue_b2_10,ramp_ratio_goe_b2_10,plateau_mean_b25_40".to_string(),
    );
    for b in bundles {
        lines.push(format!(
            "{},{},{},{},{:.3e},{:.3e},{:.3e},{},{},{:.6},{:.6},{:.6},{},{},{},{:.6},{:.6},{},{},{:.6},{},{},{},{},{:.3e},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
            csv_escape(&b.condition),
            b.m_interior,
            b.n_total,
            b.is_real,
            b.schur_rel_residual,
            b.evd_rel_residual,
            b.evd_ortho_err,
            b.d_active,
            b.null_kernel_count,
            b.degen_frac_filtered,
            b.mean_r,
            b.se_r,
            fmt_opt_f64(b.z_poi, 4),
            fmt_opt_f64(b.z_goe, 4),
            fmt_opt_f64(b.z_gue, 4),
            b.i2_tilde_mean,
            b.i2_tilde_se,
            b.core_sff.k_core,
            b.core_sff.unfolding_monotonic,
            b.core_sff.unfolding_max_abs_dev,
            fmt_opt_f64(b.core_sff.w10_core, 6),
            fmt_opt_f64(b.core_sff.w10_core_se, 6),
            fmt_opt_f64(b.core_sff.slope_w_core, 6),
            fmt_opt_f64(b.core_sff.slope_w_core_se, 6),
            b.kubo.max_gk_sum_rule_err,
            b.kubo.cj_0,
            b.kubo.cj_1,
            b.kubo.cj_2,
            b.kubo.msd_1,
            b.kubo.msd_5,
            b.kubo.msd_15,
            b.kubo.msd_25,
            b.kubo.d_eff_1,
            b.kubo.d_eff_15,
            b.kubo.d_eff_25,
            b.kubo.overshoot_ratio_1_15,
            b.kubo.backscatter_cum_1_14,
            b.kubo.backscatter_cum_1_24,
            b.kubo.min_cj_norm,
            b.core_sff.mean_k_b1_5,
            b.core_sff.short_deficit_gue_b1_5,
            b.core_sff.short_deficit_goe_b1_5,
            b.core_sff.ramp_ratio_gue_b2_10,
            b.core_sff.ramp_ratio_goe_b2_10,
            b.core_sff.plateau_mean_b25_40,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track5b CSV");
}

fn write_track5c1_csv(path: &Path, rows: &[UhpSchurRankResult]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "condition,m_interior,n_e,b_len,e0,eta,solver_rel_residual,rank_g_cut,null_g_cut,min_nonzero_sv_w,max_sv_w,rank_sigma_1e10,rank_sigma_1e12,null_sigma_1e10,min_nonzero_sv_sigma,max_sv_sigma,sigma_rel_asym_frob,min_im_eig_sigma,max_im_eig_sigma".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{:.6},{:.6e},{:.3e},{},{},{:.6e},{:.6e},{},{},{},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e}",
            csv_escape(&r.condition),
            r.m_interior,
            r.n_e,
            r.b_len,
            r.e0,
            r.eta,
            r.solver_rel_residual,
            r.rank_g_cut,
            r.null_g_cut,
            r.min_nonzero_sv_w,
            r.max_sv_w,
            r.rank_sigma_1e10,
            r.rank_sigma_1e12,
            r.null_sigma_1e10,
            r.min_nonzero_sv_sigma,
            r.max_sv_sigma,
            r.sigma_rel_asym_frob,
            r.min_im_eig_sigma,
            r.max_im_eig_sigma,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track5c1 CSV");
}

fn write_track5c2_spec_csv(path: &Path, rows: &[Track5C2IharaSpecRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "weight_scheme,m_interior,n_total,n_boundary_r,schur_rel_residual,sigma_rel_asym_frob,evd_rel_residual,evd_ortho_err,d_active,null_kernel_count,degen_frac_filtered,mean_r,se_r,z_goe,z_gue,w10_core,w10_core_se,slope_w_core,slope_w_core_se,i2_tilde_mean,i2_tilde_se,eth_r4_off,eth_sigma_025,eth_sigma_025_se,q5_r_fg,q5_pm1_z,q5_f_eth,q5_sigma_eth".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{:.3e},{:.3e},{:.3e},{:.3e},{},{},{:.6},{:.6},{:.6},{},{},{},{},{},{},{:.6},{:.6},{},{},{},{:.6},{},{:.6},{:.6}",
            csv_escape(&r.weight_scheme),
            r.m_interior,
            r.n_total,
            r.n_boundary_r,
            r.schur_rel_residual,
            r.sigma_rel_asym_frob,
            r.evd_rel_residual,
            r.evd_ortho_err,
            r.d_active,
            r.null_kernel_count,
            r.degen_frac_filtered,
            r.mean_r,
            r.se_r,
            fmt_opt_f64(r.z_goe, 4),
            fmt_opt_f64(r.z_gue, 4),
            fmt_opt_f64(r.w10_core, 6),
            fmt_opt_f64(r.w10_core_se, 6),
            fmt_opt_f64(r.slope_w_core, 6),
            fmt_opt_f64(r.slope_w_core_se, 6),
            r.i2_tilde_mean,
            r.i2_tilde_se,
            fmt_opt_f64(r.eth_r4_off, 6),
            fmt_opt_f64(r.eth_sigma_025, 6),
            fmt_opt_f64(r.eth_sigma_025_se, 6),
            r.q5_r_fg,
            fmt_opt_f64(r.q5_pm1_z, 6),
            r.q5_f_eth,
            r.q5_sigma_eth,
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track5c2 spec CSV");
}

fn write_track5c2_ldos_csv(path: &Path, rows: &[Track6B2EquidistRow]) {
    let mut lines = Vec::with_capacity(rows.len() + 1);
    lines.push(
        "weight_scheme,m_interior,n_total,q,phi_q,q_le_sqrt_2m,f_eth_mean,f_eth_se,sigma_eth_mean,sigma_eth_se,f_eth_a1,sigma_eth_a1,f_eth_qm1,f_eth_interior_mean,r_fg_ldos,ldos_all_mean,ldos_all_var,ldos_pm1_mean,ldos_interior_mean,pm1_excess_norm".to_string(),
    );
    for r in rows {
        lines.push(format!(
            "{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{:.6},{:.6},{:.6e},{:.6},{},{}",
            csv_escape(&r.weight_scheme),
            r.m_interior,
            r.n_total,
            r.q,
            r.phi_q,
            r.q_le_sqrt_2m,
            r.f_eth_mean,
            r.f_eth_se,
            r.sigma_eth_mean,
            r.sigma_eth_se,
            r.f_eth_a1,
            r.sigma_eth_a1,
            r.f_eth_qm1,
            fmt_opt_f64(r.f_eth_interior_mean, 6),
            r.r_fg_ldos,
            r.ldos_all_mean,
            r.ldos_all_var,
            r.ldos_pm1_mean,
            fmt_opt_f64(r.ldos_interior_mean, 6),
            fmt_opt_f64(r.pm1_excess_norm, 6),
        ));
    }
    fs::write(path, lines.join("\n") + "\n").expect("write track5c2 ldos CSV");
}

fn main() {
    let t_total = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");
    println!("=== NT-ROUND-5: Corollaries, Scoped NT Conjectures 4-5 & Twisted Bass-Ihara ===");

    // ------------------------------------------------------------------
    // Track 5A: Pole-Separated Cech-Hodge Scaling & Weyl Rank-1 Audit
    // ------------------------------------------------------------------
    let t_5a = Instant::now();
    let mut track5a_pole_summaries = Vec::new();
    let mut track5a_weyl_audit = Vec::new();

    for &m in &[512usize, 1024, 2048] {
        // 1. F_Eratosthenes_SqrtN + S3_mod60
        let g_er = build_eratosthenes_sqrtn(m);
        let schur_er = compute_sparse_schur_with_chunk(&g_er, 0.5, true, 32);
        drop(g_er);
        let h_eff_er = schur_er.h_eff.expect("h_eff requested");
        drop(schur_er.sigma_dr);

        let patches_mod60 = build_s3_mod60_cover(m);
        if m == 1024 {
            let mut w_rows = run_track5a_weyl_audit(
                "F_Eratosthenes_SqrtN",
                "S3_mod60",
                h_eff_er.as_ref(),
                &patches_mod60,
                &WEYL_GAMMAS,
            );
            track5a_weyl_audit.append(&mut w_rows);
        }

        let evd_er = incommensurate_cut_experiment::nt_carry::cooperon::consume_and_sort_evd(
            h_eff_er, false,
        );
        let (evals_er, vecs_er) = match &evd_er {
            EigenDecomposition::Complex { evals, vecs, .. } => (evals, vecs.as_ref()),
            EigenDecomposition::Real { .. } => unreachable!(),
        };
        let sweep_er = eval_pole_separated_cech_sweep(
            "F_Eratosthenes_SqrtN",
            "S3_mod60",
            evals_er,
            vecs_er,
            &patches_mod60,
            &POLE_EPS_RATIOS,
        );
        println!(
            "[5A Pole] F_Eratosthenes_SqrtN M={m}: slope_asymp={:.4} (R2={:.6}), max_coex2_rel_eig={:.3e}, f_coex_std(min_eps)={:.4e}, f_coex_eig(min_eps)={:.4e}",
            sweep_er.slope_log_f_coex_eig_asymptotic,
            sweep_er.r2_log_f_coex_eig_asymptotic,
            sweep_er.max_coex2_rel_eig,
            sweep_er.f_coexact_std_at_min_eps,
            sweep_er.f_coexact_eig_at_min_eps
        );
        track5a_pole_summaries.push(sweep_er);
        drop(evd_er);

        // 2. D2_ThreePrime_S3 + S3_4fold
        let g_d2 = build_smooth_graph_with_mult_weight(
            "D2_ThreePrime_S3",
            &[2, 3, 5],
            m,
            SmoothOrdMode::GlobalArchimedean,
            c64::new(0.0, 1.0),
        );
        let schur_d2 = compute_sparse_schur_with_chunk(&g_d2, 0.5, true, 32);
        drop(g_d2);
        let h_eff_d2 = schur_d2.h_eff.expect("h_eff requested");
        drop(schur_d2.sigma_dr);

        let patches_4f = build_s3_4fold_cover(m);
        if m == 1024 {
            let mut w_rows = run_track5a_weyl_audit(
                "D2_ThreePrime_S3",
                "S3_4fold",
                h_eff_d2.as_ref(),
                &patches_4f,
                &WEYL_GAMMAS,
            );
            track5a_weyl_audit.append(&mut w_rows);
        }

        let evd_d2 = incommensurate_cut_experiment::nt_carry::cooperon::consume_and_sort_evd(
            h_eff_d2, false,
        );
        let (evals_d2, vecs_d2) = match &evd_d2 {
            EigenDecomposition::Complex { evals, vecs, .. } => (evals, vecs.as_ref()),
            EigenDecomposition::Real { .. } => unreachable!(),
        };
        let sweep_d2 = eval_pole_separated_cech_sweep(
            "D2_ThreePrime_S3",
            "S3_4fold",
            evals_d2,
            vecs_d2,
            &patches_4f,
            &POLE_EPS_RATIOS,
        );
        println!(
            "[5A Pole] D2_ThreePrime_S3    M={m}: slope_asymp={:.4} (R2={:.6}), max_coex2_rel_eig={:.3e}, f_coex_std(min_eps)={:.4e}, f_coex_eig(min_eps)={:.4e}",
            sweep_d2.slope_log_f_coex_eig_asymptotic,
            sweep_d2.r2_log_f_coex_eig_asymptotic,
            sweep_d2.max_coex2_rel_eig,
            sweep_d2.f_coexact_std_at_min_eps,
            sweep_d2.f_coexact_eig_at_min_eps
        );
        track5a_pole_summaries.push(sweep_d2);
        drop(evd_d2);
    }
    let track5a_secs = t_5a.elapsed().as_secs_f64();

    // ------------------------------------------------------------------
    // Track 5B: Green-Kubo MSD & Connected Hann SFF
    // ------------------------------------------------------------------
    let t_5b = Instant::now();
    let mut track5b_bundles = Vec::new();
    let specs_5b: Vec<(&str, usize, bool)> = vec![
        ("D2_ThreePrime_S3", 1024, false),
        ("D2_ThreePrime_S3", 2048, false),
        ("D3_FourPrime_S4", 1024, false),
        ("D3_FourPrime_S4", 2048, false),
        ("B1_Beurling2D_Ord", 2048, false),
        ("D2_Real_S3", 2048, true),
    ];
    for (cond, m, is_real) in specs_5b {
        let g = match cond {
            "D2_ThreePrime_S3" => build_smooth_graph_with_mult_weight(
                "D2_ThreePrime_S3",
                &[2, 3, 5],
                m,
                SmoothOrdMode::GlobalArchimedean,
                c64::new(0.0, 1.0),
            ),
            "D3_FourPrime_S4" => build_smooth_graph_with_mult_weight(
                "D3_FourPrime_S4",
                &[2, 3, 5, 7],
                m,
                SmoothOrdMode::GlobalArchimedean,
                c64::new(0.0, 1.0),
            ),
            "B1_Beurling2D_Ord" => build_beurling_equal_norm("B1_Beurling2D_Ord", 2, m, true),
            "D2_Real_S3" => build_smooth_real_graph("D2_Real_S3", &[2, 3, 5], m),
            _ => unreachable!(),
        };
        let bundle = evaluate_track5b_graph(g, is_real);
        println!(
            "[5B Kubo+SFF] {} M={}: D_eff(1)={:.4}, D_eff(15)={:.4}, overshoot={:.2}x, SFF_def_GUE={:.4}, ramp_GUE={:.4}, plat={:.4}",
            bundle.condition,
            bundle.m_interior,
            bundle.kubo.d_eff_1,
            bundle.kubo.d_eff_15,
            bundle.kubo.overshoot_ratio_1_15,
            bundle.core_sff.short_deficit_gue_b1_5,
            bundle.core_sff.ramp_ratio_gue_b2_10,
            bundle.core_sff.plateau_mean_b25_40
        );
        track5b_bundles.push(bundle);
    }
    let track5b_secs = t_5b.elapsed().as_secs_f64();

    // ------------------------------------------------------------------
    // Track 5C-1: Upper-Half-Plane Cut-Rank Holography
    // ------------------------------------------------------------------
    let t_5c1 = Instant::now();
    let mut track5c1_uhp_rank = Vec::new();
    let etas = [0.0f64, 1e-7, 1e-3, 0.125];

    let torus16 = build_odometer_torus3(16);
    for &eta in &etas {
        let rep = compute_uhp_sparse_schur(&torus16, 0.5, eta, 32);
        println!(
            "[5C-1 UHP] B_Odometer_Torus3 L=16 eta={:.1e}: rank_Gcut={}/{}, rank_Sig(1e-10)={}, min_sv={:.3e}, min_Im={:.3e}",
            eta, rep.rank_g_cut, rep.b_len, rep.rank_sigma_1e10, rep.min_nonzero_sv_sigma, rep.min_im_eig_sigma
        );
        track5c1_uhp_rank.push(rep);
    }
    drop(torus16);

    for &eta in &etas {
        let (rep, _) = evaluate_referee_1x4_uhp_witness(eta);
        println!(
            "[5C-1 UHP] Referee_1x4 eta={:.1e}: rank_Gcut={}/{}, rank_Sig(1e-10)={}, max_sv={:.3e}, min_Im={:.3e}",
            eta, rep.rank_g_cut, rep.b_len, rep.rank_sigma_1e10, rep.max_sv_sigma, rep.min_im_eig_sigma
        );
        track5c1_uhp_rank.push(rep);
    }
    let track5c1_secs = t_5c1.elapsed().as_secs_f64();

    // ------------------------------------------------------------------
    // Track 5C-2: Rational u0 = 2/5 Twisted Bass-Ihara Schur Pencil
    // ------------------------------------------------------------------
    let t_5c2 = Instant::now();
    let mut track5c2_ihara_spec = Vec::new();
    let mut track5c2_ihara_ldos = Vec::new();

    for &m in &[1024usize, 2048] {
        for &spec in &[CharSpec::ChiralStandardI, CharSpec::Quartic(5, false)] {
            let (s_row, mut l_rows) = evaluate_track5c2_ihara(spec, m);
            println!(
                "[5C-2 Ihara 2/5] {} M={}: <r>={:.4}, <I_2>={:.4}, R_4={:?}, Sig_ETH={:?}, q5_R_FG={:.4}, q5_pm1_z={:?}, res={:.2e}",
                s_row.weight_scheme,
                s_row.m_interior,
                s_row.mean_r,
                s_row.i2_tilde_mean,
                s_row.eth_r4_off,
                s_row.eth_sigma_025,
                s_row.q5_r_fg,
                s_row.q5_pm1_z,
                s_row.schur_rel_residual
            );
            track5c2_ihara_spec.push(s_row);
            track5c2_ihara_ldos.append(&mut l_rows);
        }
    }
    let track5c2_secs = t_5c2.elapsed().as_secs_f64();

    let total_wall_secs = t_total.elapsed().as_secs_f64();
    let peak_rss_mb = read_peak_rss_mb();

    write_track5a_pole_csv(
        Path::new("results/nt_round5_track5a_pole_sweep.csv"),
        &track5a_pole_summaries,
    );
    write_track5a_weyl_csv(
        Path::new("results/nt_round5_track5a_weyl_audit.csv"),
        &track5a_weyl_audit,
    );
    write_track5b_csv(
        Path::new("results/nt_round5_track5b_kubo_sff.csv"),
        &track5b_bundles,
    );
    write_track5c1_csv(
        Path::new("results/nt_round5_track5c1_uhp_rank.csv"),
        &track5c1_uhp_rank,
    );
    write_track5c2_spec_csv(
        Path::new("results/nt_round5_track5c2_ihara_spec.csv"),
        &track5c2_ihara_spec,
    );
    write_track5c2_ldos_csv(
        Path::new("results/nt_round5_track5c2_ihara_ldos.csv"),
        &track5c2_ihara_ldos,
    );

    let report = NtRound5Report {
        experiment_id: "nt_round5_corollaries".to_string(),
        prng_count: 0,
        tuned_parameter_count: 0,
        benchmarks: BenchmarksRound5::canonical(),
        track5a_pole_summaries,
        track5a_weyl_audit,
        track5b_bundles,
        track5c1_uhp_rank,
        track5c2_ihara_spec,
        track5c2_ihara_ldos,
    };
    let json_text = serde_json::to_string_pretty(&report).expect("Serialize Round 5 report");
    fs::write("results/nt_round5_corollaries_metrics.json", json_text)
        .expect("write results/nt_round5_corollaries_metrics.json");

    let timing_payload = Round5TimingPayload {
        total_wall_secs,
        track5a_secs,
        track5b_secs,
        track5c1_secs,
        track5c2_secs,
        peak_rss_mb,
    };
    write_timing_json("nt_round5_corollaries", &timing_payload);
    println!(
        "DONE NT-ROUND-5 in {:.2}s (peak_rss_mb={:?})",
        total_wall_secs, peak_rss_mb
    );
}
