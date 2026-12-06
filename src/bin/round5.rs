use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::core::crystal::{heis_cut, p3_cut, Heis3Graph, P3Graph};
use incommensurate_cut_experiment::core::group::{
    algebraic_borel_cut, composite_cut_psl, composite_cut_ring, incommensurate_cut,
    sl2_ring_label, CompositeRingGraph, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::core::io::{csv_escape, write_timing_json};
use incommensurate_cut_experiment::core::linalg::{
    full_bulk_eigenvalues_neighbors, E0_SHIFT, MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::core::partition::CutPartition;
use incommensurate_cut_experiment::core::stats::{
    compute_gap_ratio_stats, GapRatioStats, R_GOE, R_GUE, R_POISSON, SIGMA2_SLOPE_GOE,
    SIGMA2_SLOPE_GUE,
};
use incommensurate_cut_experiment::part1_spectral::dirichlet::{
    audit_cut_topology, run_dirichlet_subgraph, CutTopologyAudit, DirichletOperatorReport,
};
use incommensurate_cut_experiment::part1_spectral::eigen_stats::EigenVectorStats;
use incommensurate_cut_experiment::part1_spectral::fold_r5::{
    run_round5_schur_fold, Round5FoldTimings, Round5OperatorReport, Round5SchurFoldReport,
};
use incommensurate_cut_experiment::part1_spectral::long_range::{
    rk_benchmarks, w_benchmarks, LongRangeStats, RkBenchmarkPoint, WBenchmarkPoint, W_FIT_K_MAX,
    W_FIT_K_MIN, W_K_MAX,
};
use serde::Serialize;

#[derive(Serialize)]
struct Round5Metadata {
    experiment_name: String,
    control_e_primes: Vec<u32>,
    track2_moduli: Vec<u32>,
    p3_moduli: Vec<u32>,
    heis_moduli: Vec<u32>,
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

#[derive(Serialize)]
struct ClosedBulkEntry {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    gap_stats: GapRatioStats,
}

#[derive(Serialize)]
struct Round5Entry {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    m: usize,
    topology: CutTopologyAudit,
    dirichlet_gc: DirichletOperatorReport,
    dirichlet_2core: Option<DirichletOperatorReport>,
    schur_fold: Option<Round5SchurFoldReport>,
}

#[derive(Serialize)]
struct Round5Output {
    metadata: Round5Metadata,
    closed_bulk: Vec<ClosedBulkEntry>,
    entries: Vec<Round5Entry>,
}

#[derive(Serialize)]
struct Round5EntryTiming {
    group_label: String,
    condition: String,
    dirichlet_gc_seconds: f64,
    dirichlet_2core_seconds: Option<f64>,
    schur_fold: Option<Round5FoldTimings>,
}

#[derive(Serialize)]
struct Round5Timings {
    binary: String,
    total_wall_seconds: f64,
    closed_bulk_seconds: Vec<(String, String, f64)>,
    entries: Vec<Round5EntryTiming>,
}

fn fmt_lr_short(lr_opt: &Option<LongRangeStats>) -> String {
    if let Some(lr) = lr_opt {
        let w10 = &lr.w_points[9];
        let r4 = lr.rk_points[3].mean_r_theta;
        let r8 = lr.rk_points[7].mean_r_theta;
        format!(
            "W10={:.3}±{:.3} sl={:.4}±{:.4} (raw={:.4}, R2={:.3}) r(4,8)=({:.4},{:.4})",
            w10.w_theta,
            w10.se_jack_w_theta,
            lr.slope_w,
            lr.se_jack_slope_w,
            lr.slope_w_raw,
            lr.r2_w,
            r4,
            r8
        )
    } else {
        "long_range=N/A".to_string()
    }
}

fn print_dirichlet_line(group: &str, cond: &str, rep: &DirichletOperatorReport, elapsed_s: f64) {
    let gs = &rep.gap_stats;
    let ngs = &rep.nonnull_gap_stats;
    let es = &rep.eigen_stats;
    println!(
        "  {:18} | {:12} | {:10} | D={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5} (nn={:.5}) | {} | I2={:.4}±{:.4} I3={:6.2} dS={:.4} KS(U/O)=({:.4}/{:.4}) Q_T={:.5} | evd=({:.1e},{:.1e}) | t={:.2}s",
        group,
        cond,
        rep.operator_name,
        rep.dim,
        gs.null_kernel_count,
        gs.degeneracy_fraction,
        gs.mean_r,
        gs.se_jack,
        ngs.mean_r,
        fmt_lr_short(&rep.long_range),
        es.i2_tilde_mean,
        es.i2_tilde_se_jack,
        es.i3_tilde_mean,
        es.ds_tilde_mean,
        es.ks_gue,
        es.ks_goe,
        es.q_t_mean,
        rep.evd_recon_res,
        rep.evd_ortho_err,
        elapsed_s,
    );
}

fn print_schur_op_line(group: &str, cond: &str, rep: &Round5OperatorReport, elapsed_s: f64) {
    let gs = &rep.gap_stats;
    let es = &rep.eigen_stats;
    let gdeg_str = rep
        .deg_strat
        .as_ref()
        .map(|d| format!("G_deg={:.4}", d.g_deg))
        .unwrap_or_else(|| "G_deg=N/A  ".to_string());
    println!(
        "  {:18} | {:12} | {:10} | D={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5}             | {} | I2={:.4}±{:.4} I3={:6.2} dS={:.4} KS(U/O)=({:.4}/{:.4}) Q_T={:.5} {} | evd=({:.1e},{:.1e}) | t={:.2}s",
        group,
        cond,
        rep.operator_name,
        gs.d_active,
        gs.null_kernel_count,
        gs.degeneracy_fraction,
        gs.mean_r,
        gs.se_jack,
        fmt_lr_short(&rep.long_range),
        es.i2_tilde_mean,
        es.i2_tilde_se_jack,
        es.i3_tilde_mean,
        es.ds_tilde_mean,
        es.ks_gue,
        es.ks_goe,
        es.q_t_mean,
        gdeg_str,
        rep.evd_recon_res,
        rep.evd_ortho_err,
        elapsed_s,
    );
}

#[allow(clippy::too_many_arguments)]
fn run_entry(
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    compute_long_range: bool,
    run_2core: bool,
    run_schur: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (Round5Entry, Round5EntryTiming) {
    let topo = audit_cut_topology(neighbors, cut);
    println!(
        "  [{} | {:12}] M={:4}, M_gc={:4}, M_2core={:4}, comps={:3}, deg0={:3}, deg1={:3}",
        group_label,
        condition,
        topo.m,
        topo.m_gc,
        topo.m_2core,
        topo.n_components,
        topo.isolated_deg0_count,
        topo.deg1_leaf_count
    );

    let (dirichlet_gc, t_gc) = run_dirichlet_subgraph(
        "H_RR_gc",
        neighbors,
        cut,
        &topo.r_gc_indices,
        scheme,
        compute_long_range,
        rk_bench,
    );
    print_dirichlet_line(group_label, condition, &dirichlet_gc, t_gc);

    let (dirichlet_2core, t_2core) = if run_2core {
        let (rep2, t2) = run_dirichlet_subgraph(
            "H_RR_2core",
            neighbors,
            cut,
            &topo.r_2core_indices,
            scheme,
            compute_long_range,
            rk_bench,
        );
        print_dirichlet_line(group_label, condition, &rep2, t2);
        (Some(rep2), Some(t2))
    } else {
        (None, None)
    };

    let (schur_fold, sf_timing) = if run_schur {
        let (sf, st) = run_round5_schur_fold(neighbors, cut, scheme, compute_long_range, rk_bench);
        println!(
            "    Schur fold: B={:4}, cut_edges={:5}, d_cut={:?}, solver_res={:.2e} (factor/solve {:.2}s)",
            sf.boundary_dr, sf.cut_edges, sf.d_cut_counts, sf.solver_rel_residual, st.factor_solve_seconds
        );
        print_schur_op_line(group_label, condition, &sf.sigma_raw, st.sigma_raw_seconds);
        print_schur_op_line(group_label, condition, &sf.sigma_diag, st.sigma_diag_seconds);
        print_schur_op_line(group_label, condition, &sf.h_eff, st.h_eff_seconds);
        (Some(sf), Some(st))
    } else {
        (None, None)
    };

    let entry = Round5Entry {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n,
        m: cut.m(),
        topology: topo,
        dirichlet_gc,
        dirichlet_2core,
        schur_fold,
    };
    let timing = Round5EntryTiming {
        group_label: group_label.to_string(),
        condition: condition.to_string(),
        dirichlet_gc_seconds: t_gc,
        dirichlet_2core_seconds: t_2core,
        schur_fold: sf_timing,
    };
    (entry, timing)
}

#[allow(clippy::too_many_arguments)]
fn write_summary_op_row(
    w: &mut BufWriter<File>,
    e: &Round5Entry,
    op_name: &str,
    dim: usize,
    solver_res: Option<f64>,
    evd_recon: f64,
    evd_ortho: f64,
    gs: &GapRatioStats,
    alt_r: f64,
    lr_opt: &Option<LongRangeStats>,
    es: &EigenVectorStats,
    g_deg_opt: Option<f64>,
) {
    let sres = solver_res.map(|v| format!("{v:.6e}")).unwrap_or_default();
    let gdeg = g_deg_opt.map(|v| format!("{v:.6}")).unwrap_or_default();
    let (w2, w6, w10, w10_se, sl, sl_se, r2w, sl_raw, sl_raw_se, r4, r8) = if let Some(lr) = lr_opt
    {
        (
            format!("{:.6}", lr.w_points[1].w_theta),
            format!("{:.6}", lr.w_points[5].w_theta),
            format!("{:.6}", lr.w_points[9].w_theta),
            format!("{:.6}", lr.w_points[9].se_jack_w_theta),
            format!("{:.6}", lr.slope_w),
            format!("{:.6}", lr.se_jack_slope_w),
            format!("{:.6}", lr.r2_w),
            format!("{:.6}", lr.slope_w_raw),
            format!("{:.6}", lr.se_jack_slope_w_raw),
            format!("{:.6}", lr.rk_points[3].mean_r_theta),
            format!("{:.6}", lr.rk_points[7].mean_r_theta),
        )
    } else {
        (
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
        )
    };
    let i2_ib = es
        .i2_tilde_inband_mean
        .map(|v| format!("{v:.6}"))
        .unwrap_or_default();

    writeln!(
        w,
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6e},{:.6e},{},{},{},{:.6},{:.8},{:.8},{:.8},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
        csv_escape(&e.track),
        csv_escape(&e.group_label),
        e.modulus,
        csv_escape(&e.condition),
        csv_escape(op_name),
        e.n,
        e.m,
        e.topology.m_gc,
        e.topology.m_2core,
        e.topology.n_components,
        e.topology.isolated_deg0_count,
        e.topology.deg1_leaf_count,
        dim,
        sres,
        evd_recon,
        evd_ortho,
        gs.d_active,
        gs.null_kernel_count,
        gs.k_ev,
        gs.degeneracy_fraction,
        gs.mean_r,
        gs.se_jack,
        alt_r,
        w2,
        w6,
        w10,
        w10_se,
        sl,
        sl_se,
        r2w,
        sl_raw,
        sl_raw_se,
        r4,
        r8,
        es.i2_tilde_mean,
        es.i2_tilde_se_jack,
        i2_ib,
        es.i3_tilde_mean,
        es.i3_tilde_se_jack,
        es.ds_tilde_mean,
        es.ds_tilde_se_jack,
        es.f_nodal,
        es.f_tail,
        es.ks_gue,
        es.ks_goe,
        es.q_t_mean,
        es.q_t_se_jack,
        gdeg,
    )
    .unwrap();
}

fn write_w_curve_rows(
    w: &mut BufWriter<File>,
    e: &Round5Entry,
    op_name: &str,
    lr_opt: &Option<LongRangeStats>,
    w_bench: &[WBenchmarkPoint],
) {
    if let Some(lr) = lr_opt {
        for (idx, pt) in lr.w_points.iter().enumerate() {
            let wb = &w_bench[idx];
            assert_eq!(pt.k, wb.k);
            writeln!(
                w,
                "{},{},{},{},{},{},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8}",
                csv_escape(&e.track),
                csv_escape(&e.group_label),
                e.modulus,
                csv_escape(&e.condition),
                csv_escape(op_name),
                pt.k,
                pt.n_stencils,
                pt.w_theta,
                pt.se_jack_w_theta,
                pt.w_raw,
                pt.se_jack_w_raw,
                wb.w_poi,
                wb.w_goe_asymp,
                wb.w_gue_asymp,
            )
            .unwrap();
        }
    }
}

fn export_csvs(entries: &[Round5Entry], w_bench: &[WBenchmarkPoint]) {
    let mut sw = BufWriter::new(File::create("results/round5_summary.csv").unwrap());
    writeln!(
        sw,
        "track,group_label,modulus,condition,operator,N,M,M_gc,M_2core,n_components,deg0_count,deg1_count,dim,solver_rel_residual,evd_recon_res,evd_ortho_err,D_act,null_kernel_count,K_ev,degeneracy_fraction,mean_r_raw,se_jack_r,alt_mean_r,W_theta_2,W_theta_6,W_theta_10,se_jack_W10,slope_W,se_jack_slope_W,R2_W,slope_W_raw,se_jack_slope_W_raw,r4_theta,r8_theta,i2_tilde,se_jack_i2,i2_tilde_inband,i3_tilde,se_jack_i3,dS_tilde,se_jack_dS,f_nodal,f_tail,ks_gue,ks_goe,Q_T,se_jack_Q_T,G_deg"
    )
    .unwrap();

    let mut ww = BufWriter::new(File::create("results/round5_W_curves.csv").unwrap());
    writeln!(
        ww,
        "track,group_label,modulus,condition,operator,k,n_stencils,W_theta,se_jack_W_theta,W_raw,se_jack_W_raw,W_poi,W_goe_asymp,W_gue_asymp"
    )
    .unwrap();

    for e in entries {
        write_summary_op_row(
            &mut sw,
            e,
            &e.dirichlet_gc.operator_name,
            e.dirichlet_gc.dim,
            None,
            e.dirichlet_gc.evd_recon_res,
            e.dirichlet_gc.evd_ortho_err,
            &e.dirichlet_gc.gap_stats,
            e.dirichlet_gc.nonnull_gap_stats.mean_r,
            &e.dirichlet_gc.long_range,
            &e.dirichlet_gc.eigen_stats,
            None,
        );
        write_w_curve_rows(
            &mut ww,
            e,
            &e.dirichlet_gc.operator_name,
            &e.dirichlet_gc.long_range,
            w_bench,
        );

        if let Some(ref d2) = e.dirichlet_2core {
            write_summary_op_row(
                &mut sw,
                e,
                &d2.operator_name,
                d2.dim,
                None,
                d2.evd_recon_res,
                d2.evd_ortho_err,
                &d2.gap_stats,
                d2.nonnull_gap_stats.mean_r,
                &d2.long_range,
                &d2.eigen_stats,
                None,
            );
            write_w_curve_rows(&mut ww, e, &d2.operator_name, &d2.long_range, w_bench);
        }

        if let Some(ref sf) = e.schur_fold {
            for op in [&sf.sigma_raw, &sf.sigma_diag, &sf.h_eff] {
                write_summary_op_row(
                    &mut sw,
                    e,
                    &op.operator_name,
                    op.dim,
                    Some(sf.solver_rel_residual),
                    op.evd_recon_res,
                    op.evd_ortho_err,
                    &op.gap_stats,
                    op.alt_gap_stats.mean_r,
                    &op.long_range,
                    &op.eigen_stats,
                    op.deg_strat.as_ref().map(|d| d.g_deg),
                );
                write_w_curve_rows(&mut ww, e, &op.operator_name, &op.long_range, w_bench);
            }
        }
    }
    sw.flush().unwrap();
    ww.flush().unwrap();
}

fn main() {
    let t_wall = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    let w_bench = w_benchmarks();
    let rk_bench = rk_benchmarks();

    println!("==========================================================================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Round 5 Peer-Review Controls & Scaling Extension");
    println!("  Control E: Bare Dirichlet H_RR_gc (& H_RR_2core) across PSL(2, F_q) q in [13,17,19,23] and SL(2, Z/mZ)/{{+-I}} m in [16,20,24,28]");
    println!("  Track 2 Extension: SL(2, Z/28Z)/{{+-I}} (N=8064, M=4032) full Sigma_raw, Sigma_diag, H_eff, H_RR_gc, H_RR_2core");
    println!("  Control F: Amenable Non-Abelian Cayley Graphs — p3_m (m in [20,28,36,44]) & Heis_3(Z/mZ) (m in [12,16])");
    println!("  Shift E_0 = {E0_SHIFT}; Zero fitted parameters; Zero PRNGs.");
    println!("==========================================================================================================================================");

    let mut closed_bulk: Vec<ClosedBulkEntry> = Vec::new();
    let mut closed_bulk_timings: Vec<(String, String, f64)> = Vec::new();
    let mut entries: Vec<Round5Entry> = Vec::new();
    let mut entry_timings: Vec<Round5EntryTiming> = Vec::new();

    let mut push_entry = |(e, t): (Round5Entry, Round5EntryTiming)| {
        entries.push(e);
        entry_timings.push(t);
    };

    // BLOCK 1: CONTROL E ON TRACK 1
    println!("\n=== BLOCK 1: Control E — Bare Dirichlet H_RR_gc on Track 1 PSL(2, F_q) ===");
    let primes = [13u32, 17, 19, 23];
    for &q in &primes {
        let g = PslGraph::new(q);
        let n = g.n();
        let label = format!("PSL(2,F_{q})");
        println!("\n--- Prime q = {q} (N = {n}, M = {}) ---", n / 2);

        let cut_alg = algebraic_borel_cut(&g);
        push_entry(run_entry(
            "control_e_track1",
            &label,
            q,
            "B_alg",
            n,
            &g.neighbors,
            &cut_alg,
            WeightScheme::Chiral,
            false,
            false,
            false,
            &rk_bench,
        ));

        let cut_inc = incommensurate_cut(&g);
        let do_2core = q == 23;
        push_entry(run_entry(
            "control_e_track1",
            &label,
            q,
            "C_real_inc",
            n,
            &g.neighbors,
            &cut_inc,
            WeightScheme::Real,
            true,
            do_2core,
            false,
            &rk_bench,
        ));
        push_entry(run_entry(
            "control_e_track1",
            &label,
            q,
            "D_chiral_inc",
            n,
            &g.neighbors,
            &cut_inc,
            WeightScheme::Chiral,
            true,
            do_2core,
            false,
            &rk_bench,
        ));

        if q == 23 {
            let cut_comp = composite_cut_psl(&g);
            push_entry(run_entry(
                "control_e_track1_comp_key",
                &label,
                q,
                "C_comp_key",
                n,
                &g.neighbors,
                &cut_comp,
                WeightScheme::Real,
                true,
                false,
                false,
                &rk_bench,
            ));
            push_entry(run_entry(
                "control_e_track1_comp_key",
                &label,
                q,
                "D_comp_key",
                n,
                &g.neighbors,
                &cut_comp,
                WeightScheme::Chiral,
                true,
                false,
                false,
                &rk_bench,
            ));
        }
    }

    // BLOCK 2: CONTROL E ON TRACK 2 + FULL SCALING EXTENSION AT m=28
    println!("\n=== BLOCK 2: Track 2 SL(2, Z/mZ)/{{+-I}} — Control E (m=16..28) & Full Schur Extension (m=28) ===");
    let track2_moduli = [16u32, 20, 24, 28];
    for &m_mod in &track2_moduli {
        let g = CompositeRingGraph::new(m_mod);
        let n = g.n();
        let label = sl2_ring_label(m_mod);
        let cut = composite_cut_ring(&g);
        let do_2core = m_mod == 24 || m_mod == 28;
        let do_schur = m_mod == 28;
        let track_name = if m_mod == 28 {
            "track2_ext_m28"
        } else {
            "control_e_track2"
        };
        println!(
            "\n--- Composite Modulus m = {m_mod} ({label}, N = {n}, M = {}, schur={do_schur}, 2core={do_2core}) ---",
            n / 2
        );

        push_entry(run_entry(
            track_name,
            &label,
            m_mod,
            "C_comp_ring",
            n,
            &g.neighbors,
            &cut,
            WeightScheme::Real,
            true,
            do_2core,
            do_schur,
            &rk_bench,
        ));
        push_entry(run_entry(
            track_name,
            &label,
            m_mod,
            "D_comp_ring",
            n,
            &g.neighbors,
            &cut,
            WeightScheme::Chiral,
            true,
            do_2core,
            do_schur,
            &rk_bench,
        ));
    }

    // BLOCK 3A: CONTROL F — 2D p3_m
    println!("\n=== BLOCK 3A: Control F — Amenable 2D Wallpaper Group p3_m = (Z/mZ)^2 x| C_3 ===");
    let p3_moduli = [20u32, 28, 36, 44];
    for &m_mod in &p3_moduli {
        let g = P3Graph::new(m_mod);
        let n = g.n();
        let label = format!("p3_{m_mod}");
        let cut = p3_cut(&g);
        println!("\n--- Amenable p3_{m_mod} (N = {n}, M = {}) ---", n / 2);

        if m_mod <= 36 {
            let bulk = full_bulk_eigenvalues_neighbors(&g.neighbors, WeightScheme::Chiral);
            let (gs, _) = compute_gap_ratio_stats(&bulk.eigenvalues, false);
            println!(
                "  {:18} | {:12} | Closed H   | N={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5} | t={:.2}s",
                label, "A_p3", n, gs.null_kernel_count, gs.degeneracy_fraction, gs.mean_r, gs.se_jack, bulk.solve_seconds
            );
            closed_bulk_timings.push((label.clone(), "A_p3".to_string(), bulk.solve_seconds));
            closed_bulk.push(ClosedBulkEntry {
                track: "control_f_p3".to_string(),
                group_label: label.clone(),
                modulus: m_mod,
                condition: "A_p3".to_string(),
                n,
                gap_stats: gs,
            });
        }

        push_entry(run_entry(
            "control_f_p3",
            &label,
            m_mod,
            "C_p3",
            n,
            &g.neighbors,
            &cut,
            WeightScheme::Real,
            true,
            false,
            true,
            &rk_bench,
        ));
        push_entry(run_entry(
            "control_f_p3",
            &label,
            m_mod,
            "D_p3",
            n,
            &g.neighbors,
            &cut,
            WeightScheme::Chiral,
            true,
            false,
            true,
            &rk_bench,
        ));
    }

    // BLOCK 3B: CONTROL F — 3D NILPOTENT Heis_3(Z/mZ)
    println!("\n=== BLOCK 3B: Control F — Amenable 3D Nilpotent Heisenberg Group Heis_3(Z/mZ) ===");
    let heis_moduli = [12u32, 16];
    for &m_mod in &heis_moduli {
        let g = Heis3Graph::new(m_mod);
        let n = g.n();
        let label = format!("Heis_3(Z/{m_mod}Z)");
        let cut = heis_cut(&g);
        println!("\n--- Amenable {label} (N = {n}, M = {}) ---", n / 2);

        if m_mod == 12 {
            let bulk = full_bulk_eigenvalues_neighbors(&g.neighbors, WeightScheme::Chiral);
            let (gs, _) = compute_gap_ratio_stats(&bulk.eigenvalues, false);
            println!(
                "  {:18} | {:12} | Closed H   | N={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5} | t={:.2}s",
                label, "A_heis", n, gs.null_kernel_count, gs.degeneracy_fraction, gs.mean_r, gs.se_jack, bulk.solve_seconds
            );
            closed_bulk_timings.push((label.clone(), "A_heis".to_string(), bulk.solve_seconds));
            closed_bulk.push(ClosedBulkEntry {
                track: "control_f_heis".to_string(),
                group_label: label.clone(),
                modulus: m_mod,
                condition: "A_heis".to_string(),
                n,
                gap_stats: gs,
            });
        }

        push_entry(run_entry(
            "control_f_heis",
            &label,
            m_mod,
            "C_heis",
            n,
            &g.neighbors,
            &cut,
            WeightScheme::Real,
            true,
            false,
            true,
            &rk_bench,
        ));
        push_entry(run_entry(
            "control_f_heis",
            &label,
            m_mod,
            "D_heis",
            n,
            &g.neighbors,
            &cut,
            WeightScheme::Chiral,
            true,
            false,
            true,
            &rk_bench,
        ));
    }

    let total_wall_seconds = t_wall.elapsed().as_secs_f64();
    export_csvs(&entries, &w_bench);

    let output = Round5Output {
        metadata: Round5Metadata {
            experiment_name:
                "Incommensurate-Cut Conjecture (Conjecture 1) — Round 5 Peer-Review Controls & Scaling Extension"
                    .to_string(),
            control_e_primes: primes.to_vec(),
            track2_moduli: track2_moduli.to_vec(),
            p3_moduli: p3_moduli.to_vec(),
            heis_moduli: heis_moduli.to_vec(),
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
            w_benchmarks: w_bench,
            rk_benchmarks: rk_bench,
        },
        closed_bulk,
        entries,
    };

    let json_file = File::create("results/round5_metrics.json").unwrap();
    serde_json::to_writer_pretty(BufWriter::new(json_file), &output).unwrap();

    write_timing_json(
        "round5",
        &Round5Timings {
            binary: "round5".to_string(),
            total_wall_seconds,
            closed_bulk_seconds: closed_bulk_timings,
            entries: entry_timings,
        },
    );

    println!("\n==========================================================================================================================================");
    println!("Round 5 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round5_metrics.json");
    println!("Saved: results/round5_summary.csv");
    println!("Saved: results/round5_W_curves.csv");
    println!("Saved: logs/timings/round5.json");
    println!("==========================================================================================================================================");
}
