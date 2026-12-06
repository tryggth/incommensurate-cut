use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::core::crystal::{
    c3_planar_cut, c3_shear_cut, p3_cut, p3_shear_cut, C3Graph, Heis3Graph, P3Graph,
};
use incommensurate_cut_experiment::core::group::{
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
    audit_both_sides, run_dirichlet_subgraph, BothSideTopologyAudit, DirichletOperatorReport,
};
use incommensurate_cut_experiment::part1_spectral::eigen_stats::EigenVectorStats;
use incommensurate_cut_experiment::part1_spectral::fold_r5::{
    run_round5_schur_fold, Round5FoldTimings, Round5OperatorReport, Round5SchurFoldReport,
};
use incommensurate_cut_experiment::part1_spectral::long_range::{
    rk_benchmarks, w_benchmarks, LongRangeStats, RkBenchmarkPoint, WBenchmarkPoint, W_FIT_K_MAX,
    W_FIT_K_MIN, W_K_MAX,
};
use incommensurate_cut_experiment::part1_spectral::odd_trace::OddTraceAuditRow;
use serde::Serialize;

#[derive(Serialize)]
struct Round6Metadata {
    experiment_name: String,
    p3_moduli: Vec<u32>,
    c3_moduli: Vec<u32>,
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
    quadrant: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    gap_stats: GapRatioStats,
}

#[derive(Serialize)]
struct PlanarRefTopology {
    quadrant: String,
    group_label: String,
    modulus: u32,
    cut_label: String,
    topology: BothSideTopologyAudit,
}

#[derive(Serialize)]
struct Round6Entry {
    quadrant: String,
    dimension: u32,
    cut_type: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    m: usize,
    topology: BothSideTopologyAudit,
    dirichlet_gc: DirichletOperatorReport,
    dirichlet_2core: Option<DirichletOperatorReport>,
    schur_fold: Round5SchurFoldReport,
}

#[derive(Serialize)]
struct Round6Output {
    metadata: Round6Metadata,
    q1_p3_planar_topologies: Vec<PlanarRefTopology>,
    closed_bulk: Vec<ClosedBulkEntry>,
    odd_traces: Vec<OddTraceAuditRow>,
    entries: Vec<Round6Entry>,
}

#[derive(Serialize)]
struct Round6EntryTiming {
    quadrant: String,
    group_label: String,
    condition: String,
    dirichlet_gc_seconds: f64,
    dirichlet_2core_seconds: Option<f64>,
    schur_fold: Round5FoldTimings,
}

#[derive(Serialize)]
struct Round6Timings {
    binary: String,
    total_wall_seconds: f64,
    closed_bulk_seconds: Vec<(String, String, f64)>,
    entries: Vec<Round6EntryTiming>,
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
        "  {:8} | {:12} | {:10} | D={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5} (nn={:.5}) | {} | I2={:.4}±{:.4} I3={:7.2} dS={:.4} KS(U/O)=({:.4}/{:.4}) Q_T={:.5} | evd=({:.1e},{:.1e}) | t={:.2}s",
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
        "  {:8} | {:12} | {:10} | D={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5}             | {} | I2={:.4}±{:.4} I3={:7.2} dS={:.4} KS(U/O)=({:.4}/{:.4}) Q_T={:.5} {} | evd=({:.1e},{:.1e}) | t={:.2}s",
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
fn run_factorial_entry(
    quadrant: &str,
    dimension: u32,
    cut_type: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    run_2core: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> (Round6Entry, Round6EntryTiming) {
    let topo = audit_both_sides(neighbors, cut);
    println!(
        "  [{} | {:8} | {:12}] M={:4}, B={:4} (B/M={:5.1}%), R(gc={:4}, 2c={:4}, comps={:2}, d0={:2}, d1={:2}), E(gc={:4}, 2c={:4}, comps={:2}, d0={:2}, d1={:2})",
        quadrant,
        group_label,
        condition,
        topo.m,
        topo.boundary_dr,
        100.0 * topo.b_over_m,
        topo.r_side.m_gc,
        topo.r_side.m_2core,
        topo.r_side.n_components,
        topo.r_side.isolated_deg0_count,
        topo.r_side.deg1_leaf_count,
        topo.e_side.m_gc,
        topo.e_side.m_2core,
        topo.e_side.n_components,
        topo.e_side.isolated_deg0_count,
        topo.e_side.deg1_leaf_count,
    );

    let (dirichlet_gc, t_gc) = run_dirichlet_subgraph(
        "H_RR_gc",
        neighbors,
        cut,
        &topo.r_side.r_gc_indices,
        scheme,
        true,
        rk_bench,
    );
    print_dirichlet_line(group_label, condition, &dirichlet_gc, t_gc);

    let (dirichlet_2core, t_2core) = if run_2core && topo.r_side.m_2core >= 80 {
        let (rep2, t2) = run_dirichlet_subgraph(
            "H_RR_2core",
            neighbors,
            cut,
            &topo.r_side.r_2core_indices,
            scheme,
            true,
            rk_bench,
        );
        print_dirichlet_line(group_label, condition, &rep2, t2);
        (Some(rep2), Some(t2))
    } else {
        (None, None)
    };

    let (schur_fold, sf_timing) = run_round5_schur_fold(neighbors, cut, scheme, true, rk_bench);
    println!(
        "    Schur fold: B={:4}, cut_edges={:5}, d_cut={:?}, solver_res={:.2e} (factor/solve {:.2}s)",
        schur_fold.boundary_dr,
        schur_fold.cut_edges,
        schur_fold.d_cut_counts,
        schur_fold.solver_rel_residual,
        sf_timing.factor_solve_seconds
    );
    print_schur_op_line(
        group_label,
        condition,
        &schur_fold.sigma_raw,
        sf_timing.sigma_raw_seconds,
    );
    print_schur_op_line(
        group_label,
        condition,
        &schur_fold.sigma_diag,
        sf_timing.sigma_diag_seconds,
    );
    print_schur_op_line(
        group_label,
        condition,
        &schur_fold.h_eff,
        sf_timing.h_eff_seconds,
    );

    let entry = Round6Entry {
        quadrant: quadrant.to_string(),
        dimension,
        cut_type: cut_type.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n: topo.n,
        m: topo.m,
        topology: topo,
        dirichlet_gc,
        dirichlet_2core,
        schur_fold,
    };
    let timing = Round6EntryTiming {
        quadrant: quadrant.to_string(),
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
    e: &Round6Entry,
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
        "{},{},{},{},{},{},{},{},{},{},{:.6},{},{},{},{},{},{},{},{},{},{},{},{},{:.6e},{:.6e},{},{},{},{:.6},{:.8},{:.8},{:.8},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
        csv_escape(&e.quadrant),
        e.dimension,
        csv_escape(&e.cut_type),
        csv_escape(&e.group_label),
        e.modulus,
        csv_escape(&e.condition),
        csv_escape(op_name),
        e.n,
        e.m,
        e.topology.boundary_dr,
        e.topology.b_over_m,
        e.topology.r_side.m_gc,
        e.topology.r_side.m_2core,
        e.topology.r_side.n_components,
        e.topology.r_side.isolated_deg0_count,
        e.topology.r_side.deg1_leaf_count,
        e.topology.e_side.m_gc,
        e.topology.e_side.m_2core,
        e.topology.e_side.n_components,
        e.topology.e_side.isolated_deg0_count,
        e.topology.e_side.deg1_leaf_count,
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
    e: &Round6Entry,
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
                "{},{},{},{},{},{},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8}",
                csv_escape(&e.quadrant),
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
                e.topology.b_over_m,
            )
            .unwrap();
        }
    }
}

fn export_csvs(entries: &[Round6Entry], w_bench: &[WBenchmarkPoint]) {
    let mut sw = BufWriter::new(File::create("results/round6_summary.csv").unwrap());
    writeln!(
        sw,
        "quadrant,dimension,cut_type,group_label,modulus,condition,operator,N,M,B,B_over_M,R_gc,R_2core,R_comps,R_deg0,R_deg1,E_gc,E_2core,E_comps,E_deg0,E_deg1,dim,solver_rel_residual,evd_recon_res,evd_ortho_err,D_act,null_kernel_count,K_ev,degeneracy_fraction,mean_r_raw,se_jack_r,alt_mean_r,W_theta_2,W_theta_6,W_theta_10,se_jack_W10,slope_W,se_jack_slope_W,R2_W,slope_W_raw,se_jack_slope_W_raw,r4_theta,r8_theta,i2_tilde,se_jack_i2,i2_tilde_inband,i3_tilde,se_jack_i3,dS_tilde,se_jack_dS,f_nodal,f_tail,ks_gue,ks_goe,Q_T,se_jack_Q_T,G_deg"
    )
    .unwrap();

    let mut ww = BufWriter::new(File::create("results/round6_W_curves.csv").unwrap());
    writeln!(
        ww,
        "quadrant,group_label,modulus,condition,operator,k,n_stencils,W_theta,se_jack_W_theta,W_raw,se_jack_W_raw,W_poi,W_goe_asymp,W_gue_asymp,B_over_M"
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

        for op in [
            &e.schur_fold.sigma_raw,
            &e.schur_fold.sigma_diag,
            &e.schur_fold.h_eff,
        ] {
            write_summary_op_row(
                &mut sw,
                e,
                &op.operator_name,
                op.dim,
                Some(e.schur_fold.solver_rel_residual),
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
    sw.flush().unwrap();
    ww.flush().unwrap();
}

fn main() {
    let t_wall = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    let w_bench = w_benchmarks();
    let rk_bench = rk_benchmarks();

    println!("==========================================================================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Round 6 2x2 Amenable Dimension x Cut-Shear Factorial + Global Odd-Trace Audit");
    println!("  Q1 (Ref):  2D p3_m (m in [20,28,36,44]) + Planar Folner Cut (R/E percolation audit; spectra from Round 5)");
    println!("  Q2:        2D p3_m (m in [20,28,36,44]) + Quadratic Sheared Non-Folner Cut");
    println!("  Q3:        3D c3_m (m in [8,10,12])     + Planar Folner Cut (incl. Closed Bulk A_c3 for m=8,10)");
    println!("  Q4:        3D c3_m (m in [8,10,12])     + Quadratic Sheared Non-Folner Cut");
    println!("  Odd Trace: Exact i64 Gaussian-integer Tr(H^k) on PSL(2,F_q), SL(2,Z/mZ)/{{+-I}}, p3_m, c3_m, Heis_3(Z/12Z)");
    println!("  Shift E_0 = {E0_SHIFT}; Zero fitted parameters; Zero PRNGs.");
    println!("==========================================================================================================================================");

    let p3_moduli = [20u32, 28, 36, 44];
    let c3_moduli = [8u32, 10, 12];

    let mut q1_p3_planar_topologies = Vec::new();
    let mut closed_bulk = Vec::new();
    let mut closed_bulk_timings = Vec::new();
    let mut entries = Vec::new();
    let mut entry_timings = Vec::new();

    let mut push_entry = |(e, t): (Round6Entry, Round6EntryTiming)| {
        entries.push(e);
        entry_timings.push(t);
    };

    // QUADRANTS 1 & 2: 2D p3_m
    println!("\n=== QUADRANTS 1 & 2: 2D Virtually-Abelian Crystal p3_m = (Z/mZ)^2 x| C_3 ===");
    for &m_mod in &p3_moduli {
        let g = P3Graph::new(m_mod);
        let label = format!("p3_{m_mod}");
        println!("\n--- 2D p3_{m_mod} (N = {}, M = {}) ---", g.n(), g.n() / 2);

        let cut_planar = p3_cut(&g);
        let topo_q1 = audit_both_sides(&g.neighbors, &cut_planar);
        println!(
            "  [Q1_2D_planar | {:8}] B={:4} (B/M={:5.1}%), R(gc={:4}, 2c={:4}, comps={:2}, d0={:2}, d1={:2}), E(gc={:4}, 2c={:4}, comps={:2}, d0={:2}, d1={:2})",
            label,
            topo_q1.boundary_dr,
            100.0 * topo_q1.b_over_m,
            topo_q1.r_side.m_gc,
            topo_q1.r_side.m_2core,
            topo_q1.r_side.n_components,
            topo_q1.r_side.isolated_deg0_count,
            topo_q1.r_side.deg1_leaf_count,
            topo_q1.e_side.m_gc,
            topo_q1.e_side.m_2core,
            topo_q1.e_side.n_components,
            topo_q1.e_side.isolated_deg0_count,
            topo_q1.e_side.deg1_leaf_count,
        );
        q1_p3_planar_topologies.push(PlanarRefTopology {
            quadrant: "Q1_2D_planar".to_string(),
            group_label: label.clone(),
            modulus: m_mod,
            cut_label: "R_p3".to_string(),
            topology: topo_q1,
        });

        let cut_shear = p3_shear_cut(&g);
        push_entry(run_factorial_entry(
            "Q2_2D_shear",
            2,
            "quadratic_shear",
            &label,
            m_mod,
            "C_p3_shear",
            &g.neighbors,
            &cut_shear,
            WeightScheme::Real,
            true,
            &rk_bench,
        ));
        push_entry(run_factorial_entry(
            "Q2_2D_shear",
            2,
            "quadratic_shear",
            &label,
            m_mod,
            "D_p3_shear",
            &g.neighbors,
            &cut_shear,
            WeightScheme::Chiral,
            true,
            &rk_bench,
        ));
    }

    // QUADRANTS 3 & 4: 3D c3_m
    println!("\n=== QUADRANTS 3 & 4: 3D Virtually-Abelian Crystal c3_m = (Z/mZ)^3 x| C_3 ===");
    for &m_mod in &c3_moduli {
        let g = C3Graph::new(m_mod);
        let n = g.n();
        let label = format!("c3_{m_mod}");
        println!("\n--- 3D c3_{m_mod} (N = {n}, M = {}) ---", n / 2);

        if m_mod <= 10 {
            let bulk = full_bulk_eigenvalues_neighbors(&g.neighbors, WeightScheme::Chiral);
            let (gs, _) = compute_gap_ratio_stats(&bulk.eigenvalues, false);
            println!(
                "  {:8} | {:12} | Closed H   | N={:4} null={:3} deg={:.4} | <r>={:.5}±{:.5} | t={:.2}s",
                label, "A_c3", n, gs.null_kernel_count, gs.degeneracy_fraction, gs.mean_r, gs.se_jack, bulk.solve_seconds
            );
            closed_bulk_timings.push((label.clone(), "A_c3".to_string(), bulk.solve_seconds));
            closed_bulk.push(ClosedBulkEntry {
                quadrant: "Q3_3D_planar".to_string(),
                group_label: label.clone(),
                modulus: m_mod,
                condition: "A_c3".to_string(),
                n,
                gap_stats: gs,
            });
        }

        let cut_planar = c3_planar_cut(&g);
        push_entry(run_factorial_entry(
            "Q3_3D_planar",
            3,
            "planar_folner",
            &label,
            m_mod,
            "C_c3_planar",
            &g.neighbors,
            &cut_planar,
            WeightScheme::Real,
            false,
            &rk_bench,
        ));
        push_entry(run_factorial_entry(
            "Q3_3D_planar",
            3,
            "planar_folner",
            &label,
            m_mod,
            "D_c3_planar",
            &g.neighbors,
            &cut_planar,
            WeightScheme::Chiral,
            false,
            &rk_bench,
        ));

        let cut_shear = c3_shear_cut(&g);
        let do_2core = m_mod == 12;
        push_entry(run_factorial_entry(
            "Q4_3D_shear",
            3,
            "quadratic_shear",
            &label,
            m_mod,
            "C_c3_shear",
            &g.neighbors,
            &cut_shear,
            WeightScheme::Real,
            do_2core,
            &rk_bench,
        ));
        push_entry(run_factorial_entry(
            "Q4_3D_shear",
            3,
            "quadratic_shear",
            &label,
            m_mod,
            "D_c3_shear",
            &g.neighbors,
            &cut_shear,
            WeightScheme::Chiral,
            do_2core,
            &rk_bench,
        ));
    }

    // GLOBAL ODD-TRACE PARTICLE-HOLE OBSTRUCTION AUDIT (EXACT GAUSSIAN INTEGERS)
    println!("\n=== GLOBAL ODD-TRACE PARTICLE-HOLE OBSTRUCTION AUDIT (EXACT i64 Z[i]) ===");
    let mut odd_traces = Vec::new();
    for q in [13u32, 17, 19, 23] {
        let g = PslGraph::new(q);
        let lbl = format!("PSL(2,F_{q})");
        for k in [3usize, 5, 7] {
            let row = OddTraceAuditRow::compute(&lbl, q, &g.neighbors, k, WeightScheme::Chiral);
            println!(
                "  {:18} | k={:1} | (H^{k})_{{0,0}} = {:10} + {:2}i | Tr(H^{k}) = {:14} | obstructed={}",
                row.group_label, row.power_k, row.diag_re, row.diag_im, row.trace_re, row.particle_hole_obstructed
            );
            odd_traces.push(row);
        }
    }
    for m_mod in [16u32, 20, 24, 28] {
        let g = CompositeRingGraph::new(m_mod);
        let lbl = sl2_ring_label(m_mod);
        let row = OddTraceAuditRow::compute(&lbl, m_mod, &g.neighbors, 3, WeightScheme::Chiral);
        println!(
            "  {:18} | k=3 | (H^3)_{{0,0}} = {:10} + {:2}i | Tr(H^3) = {:14} | obstructed={}",
            row.group_label, row.diag_re, row.diag_im, row.trace_re, row.particle_hole_obstructed
        );
        odd_traces.push(row);
    }
    for m_mod in [20u32, 44] {
        let g = P3Graph::new(m_mod);
        let lbl = format!("p3_{m_mod}");
        let row = OddTraceAuditRow::compute(&lbl, m_mod, &g.neighbors, 3, WeightScheme::Chiral);
        println!(
            "  {:18} | k=3 | (H^3)_{{0,0}} = {:10} + {:2}i | Tr(H^3) = {:14} | obstructed={}",
            row.group_label, row.diag_re, row.diag_im, row.trace_re, row.particle_hole_obstructed
        );
        odd_traces.push(row);
    }
    for m_mod in [8u32, 10, 12] {
        let g = C3Graph::new(m_mod);
        let lbl = format!("c3_{m_mod}");
        let row = OddTraceAuditRow::compute(&lbl, m_mod, &g.neighbors, 3, WeightScheme::Chiral);
        println!(
            "  {:18} | k=3 | (H^3)_{{0,0}} = {:10} + {:2}i | Tr(H^3) = {:14} | obstructed={}",
            row.group_label, row.diag_re, row.diag_im, row.trace_re, row.particle_hole_obstructed
        );
        odd_traces.push(row);
    }
    {
        let g = Heis3Graph::new(12);
        let lbl = "Heis_3(Z/12Z)";
        for k in [3usize, 5, 7] {
            let row = OddTraceAuditRow::compute(lbl, 12, &g.neighbors, k, WeightScheme::Chiral);
            println!(
                "  {:18} | k={:1} | (H^{k})_{{0,0}} = {:10} + {:2}i | Tr(H^{k}) = {:14} | obstructed={}",
                row.group_label, row.power_k, row.diag_re, row.diag_im, row.trace_re, row.particle_hole_obstructed
            );
            odd_traces.push(row);
        }
    }

    let total_wall_seconds = t_wall.elapsed().as_secs_f64();
    export_csvs(&entries, &w_bench);

    let output = Round6Output {
        metadata: Round6Metadata {
            experiment_name:
                "Incommensurate-Cut Conjecture (Conjecture 1) — Round 6 2x2 Amenable Dimension x Cut-Shear Factorial + Odd-Trace Audit"
                    .to_string(),
            p3_moduli: p3_moduli.to_vec(),
            c3_moduli: c3_moduli.to_vec(),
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
        q1_p3_planar_topologies,
        closed_bulk,
        odd_traces,
        entries,
    };

    let json_file = File::create("results/round6_metrics.json").unwrap();
    serde_json::to_writer_pretty(BufWriter::new(json_file), &output).unwrap();

    write_timing_json(
        "round6",
        &Round6Timings {
            binary: "round6".to_string(),
            total_wall_seconds,
            closed_bulk_seconds: closed_bulk_timings,
            entries: entry_timings,
        },
    );

    println!("\n==========================================================================================================================================");
    println!("Round 6 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round6_metrics.json");
    println!("Saved: results/round6_summary.csv");
    println!("Saved: results/round6_W_curves.csv");
    println!("Saved: logs/timings/round6.json");
    println!("==========================================================================================================================================");
}
