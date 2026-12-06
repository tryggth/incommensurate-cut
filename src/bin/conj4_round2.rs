use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use faer::{c64, Mat};
use incommensurate_cut_experiment::core::group::{PslGraph, WeightScheme};
use incommensurate_cut_experiment::core::io::{csv_escape, write_timing_json};
use incommensurate_cut_experiment::part2_hydro::weyl::{
    build_c3_uncut, build_c3_weyl, build_heis_uncut, build_heis_weyl, build_p3_weyl,
    build_p3_weyl_frac, InducedSparseGraph,
};
use incommensurate_cut_experiment::part4_cech_hodge::covers::{
    build_2d_torus_2cycle, build_3d_torus_2cycle, build_leray_cover_2d, build_leray_cover_3d,
    build_psl_4fold_borel_cover, build_psl_4fold_conj_borel_cover, build_psl_4fold_inc_cover,
    dot_f64,
};
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{
    HodgeCache, HodgeDecompositionReport, HodgeEngine, SimplicialNerve,
};
use incommensurate_cut_experiment::part4_cech_hodge::spectral::{
    weights_bare, weights_excised, weights_pv, PoleStats, VerifiedHermitianEvd,
};
use incommensurate_cut_experiment::part4_cech_hodge::wilson::{
    compute_cech_flux_block_exact_c64, compute_cech_flux_direct_c64,
};
use serde::Serialize;

#[derive(Clone, Serialize)]
struct EvalPointReport {
    section: String,
    run_id: String,
    group_label: String,
    cut_label: String,
    spatial_dim: usize,
    dim_gc: usize,
    mode_tag: String,
    e0: f64,
    eta: f64,
    n_excised: usize,
    hodge: HodgeDecompositionReport,
    c_yz: f64,
    c_zx: f64,
    c_xy: f64,
    c_harm_norm: f64,
    cos_111: Option<f64>,
    vert_horiz_ratio: Option<f64>,
    max_slice_drift: f64,
}

#[derive(Serialize)]
struct PoleAuditRecord {
    group_label: String,
    cut_label: String,
    dim_gc: usize,
    evd_recon_res: f64,
    evd_ortho_err: f64,
    poles_e05: PoleStats,
}

#[derive(Serialize)]
struct Conj4R2Metadata {
    experiment_name: String,
    e0_center: f64,
    e0_offspec: f64,
    eta_grid: Vec<f64>,
    n_evd_graphs: usize,
    n_pole_excision_rows: usize,
    n_pv_sweep_rows: usize,
}

#[derive(Serialize)]
struct Conj4R2Payload {
    metadata: Conj4R2Metadata,
    pole_audits: Vec<PoleAuditRecord>,
    pole_excision_rows: Vec<EvalPointReport>,
    pv_sweep_rows: Vec<EvalPointReport>,
}

#[derive(Serialize)]
struct Conj4R2Timings {
    binary: String,
    total_wall_seconds: f64,
    evd_seconds: Vec<(String, String, f64)>,
}

#[allow(clippy::too_many_arguments)]
fn eval_lattice_point(
    section: &str,
    run_id: &str,
    graph: &InducedSparseGraph,
    patches: &[Vec<usize>],
    blocks: &[Vec<usize>],
    patch_blocks: &[Vec<usize>],
    engine: &HodgeEngine,
    g_mat: &Mat<c64>,
    mode_tag: &str,
    e0: f64,
    eta: f64,
    n_excised: usize,
) -> EvalPointReport {
    let phi = compute_cech_flux_block_exact_c64(
        g_mat,
        patches,
        blocks,
        patch_blocks,
        &engine.nerve.s2,
    );
    let hv = engine.decompose(&phi);

    let (c_yz, c_zx, c_xy, c_harm_norm, cos_111, vh, drift) = if graph.spatial_dim == 3 {
        let mut p_yz = Vec::with_capacity(4);
        let mut p_zx = Vec::with_capacity(4);
        let mut p_xy = Vec::with_capacity(4);
        for s0 in 0..4 {
            p_yz.push(dot_f64(&hv.phi_harm, &build_3d_torus_2cycle(engine, 4, 0, s0)));
            p_zx.push(dot_f64(&hv.phi_harm, &build_3d_torus_2cycle(engine, 4, 1, s0)));
            p_xy.push(dot_f64(&hv.phi_harm, &build_3d_torus_2cycle(engine, 4, 2, s0)));
        }
        let cyz = p_yz[0];
        let czx = p_zx[0];
        let cxy = p_xy[0];
        let mut dr = 0.0f64;
        for s0 in 1..4 {
            dr = dr
                .max((p_yz[s0] - cyz).abs())
                .max((p_zx[s0] - czx).abs())
                .max((p_xy[s0] - cxy).abs());
        }
        let cnorm = (cyz * cyz + czx * czx + cxy * cxy).sqrt();
        assert!(
            dr <= 1e-11 * cnorm.max(1.0),
            "{run_id} ({mode_tag}): slice drift {dr:.3e} exceeds tolerance (|C|={cnorm:.3e})"
        );
        let c111 = if cnorm > 1e-15 {
            Some((cyz + czx + cxy).abs() / (3.0f64.sqrt() * cnorm))
        } else {
            None
        };
        let hrms = (0.5 * (cyz * cyz + czx * czx)).sqrt();
        let vh_opt = if hrms > 1e-15 {
            Some(cxy.abs() / hrms)
        } else {
            None
        };
        (cyz, czx, cxy, cnorm, c111, vh_opt, dr)
    } else {
        let cxy = dot_f64(&hv.phi_harm, &build_2d_torus_2cycle(engine, 4));
        (0.0, 0.0, cxy, cxy.abs(), None, None, 0.0)
    };

    EvalPointReport {
        section: section.to_string(),
        run_id: run_id.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        spatial_dim: graph.spatial_dim,
        dim_gc: graph.dim,
        mode_tag: mode_tag.to_string(),
        e0,
        eta,
        n_excised,
        hodge: hv.report,
        c_yz,
        c_zx,
        c_xy,
        c_harm_norm,
        cos_111,
        vert_horiz_ratio: vh,
        max_slice_drift: drift,
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_psl_point(
    section: &str,
    run_id: &str,
    group_label: &str,
    cut_label: &str,
    dim_n: usize,
    patches: &[Vec<usize>],
    engine: &HodgeEngine,
    g_mat: &Mat<c64>,
    mode_tag: &str,
    e0: f64,
    eta: f64,
    n_excised: usize,
) -> EvalPointReport {
    let phi = compute_cech_flux_direct_c64(g_mat, patches, &engine.nerve.s2);
    let hv = engine.decompose(&phi);
    EvalPointReport {
        section: section.to_string(),
        run_id: run_id.to_string(),
        group_label: group_label.to_string(),
        cut_label: cut_label.to_string(),
        spatial_dim: 0,
        dim_gc: dim_n,
        mode_tag: mode_tag.to_string(),
        e0,
        eta,
        n_excised,
        hodge: hv.report,
        c_yz: 0.0,
        c_zx: 0.0,
        c_xy: 0.0,
        c_harm_norm: 0.0,
        cos_111: None,
        vert_horiz_ratio: None,
        max_slice_drift: 0.0,
    }
}

fn print_row(r: &EvalPointReport) {
    println!(
        "[{:4}] {:24} {:10} | E0={:+.2} eta={:.4} ex={:2} | ||Phi||={:.4e} | f=({:.4}, {:.4}, {:.4}) B_rel={:.4} | cos111={} vh={}",
        if r.section == "pole_excision" {
            "EXC"
        } else {
            "PV "
        },
        r.run_id,
        r.mode_tag,
        r.e0,
        r.eta,
        r.n_excised,
        r.hodge.phi_norm2,
        r.hodge.f_exact,
        r.hodge.f_coexact,
        r.hodge.f_harm,
        r.hodge.bianchi_rel,
        r.cos_111.map_or("---".to_string(), |v| format!("{v:.4}")),
        r.vert_horiz_ratio
            .map_or("---".to_string(), |v| format!("{v:.3}")),
    );
}

fn write_csv_rows(path: &str, rows: &[EvalPointReport]) {
    let mut w = BufWriter::new(File::create(path).expect("Failed to create CSV"));
    writeln!(
        w,
        "section,run_id,group_label,cut_label,spatial_dim,dim_gc,mode_tag,e0,eta,n_excised,b0,b1,b2,b3,phi_norm2,f_exact,f_coexact,f_harm,bianchi_norm2,bianchi_rel,c_yz,c_zx,c_xy,c_harm_norm,cos_111,vert_horiz_ratio,max_slice_drift"
    )
    .unwrap();
    for r in rows {
        writeln!(
            w,
            "{},{},{},{},{},{},{},{:.6},{:.6},{},{},{},{},{},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},{:.8e},{:.8e},{:.8e},{},{},{:.3e}",
            csv_escape(&r.section),
            csv_escape(&r.run_id),
            csv_escape(&r.group_label),
            csv_escape(&r.cut_label),
            r.spatial_dim,
            r.dim_gc,
            csv_escape(&r.mode_tag),
            r.e0,
            r.eta,
            r.n_excised,
            r.hodge.betti[0],
            r.hodge.betti[1],
            r.hodge.betti[2],
            r.hodge.betti[3],
            r.hodge.phi_norm2,
            r.hodge.f_exact,
            r.hodge.f_coexact,
            r.hodge.f_harm,
            r.hodge.bianchi_norm2,
            r.hodge.bianchi_rel,
            r.c_yz,
            r.c_zx,
            r.c_xy,
            r.c_harm_norm,
            r.cos_111.map_or(String::new(), |v| format!("{v:.8}")),
            r.vert_horiz_ratio
                .map_or(String::new(), |v| format!("{v:.8}")),
            r.max_slice_drift,
        )
        .unwrap();
    }
    w.flush().unwrap();
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    let e0_center = 0.5f64;
    let e0_offspec = -6.5f64;
    let eta_grid: [(&str, f64); 5] = [
        ("eta_1_16", 1.0 / 16.0),
        ("eta_1_8", 1.0 / 8.0),
        ("eta_1_4", 1.0 / 4.0),
        ("eta_1_2", 1.0 / 2.0),
        ("eta_1", 1.0),
    ];

    let mut cache = HodgeCache::new();
    let mut pole_audits: Vec<PoleAuditRecord> = Vec::new();
    let mut pole_excision_rows: Vec<EvalPointReport> = Vec::new();
    let mut pv_sweep_rows: Vec<EvalPointReport> = Vec::new();
    let mut evd_seconds: Vec<(String, String, f64)> = Vec::new();

    println!("=========================================================================================================");
    println!("CONJECTURE 4 ROUND 2: POLE-EXCISION, RATIONAL PRINCIPAL-VALUE G_eta(0.5), AND OFF-SPECTRUM E_0 = -6.5");
    println!("=========================================================================================================");

    // PART A: TRACK 2 SCALING LADDER — PSL(2, F_13), PSL(2, F_17), PSL(2, F_19) (Inc, Borel, Conj-Borel S^3)
    println!("\n--- TRACK 2: PSL(2, F_q) (q = 13, 17, 19) SINGLE-EVD POLE EXCISION + G_eta + E_0 = -6.5 ---");
    for &q in &[13u32, 17u32, 19u32] {
        let t_evd = Instant::now();
        let psl = PslGraph::new(q);
        let n = psl.n();
        let glabel = format!("PSL(2,F_{q})");
        let inc_patches = build_psl_4fold_inc_cover(&psl);
        let borel_patches = build_psl_4fold_borel_cover(&psl);
        let conj_borel_patches = build_psl_4fold_conj_borel_cover(&psl);
        let inc_nerve = SimplicialNerve::from_patches(n, &inc_patches);
        let borel_nerve = SimplicialNerve::from_patches(n, &borel_patches);
        let conj_borel_nerve = SimplicialNerve::from_patches(n, &conj_borel_patches);
        let evd = VerifiedHermitianEvd::from_psl(&psl, WeightScheme::Chiral);
        let poles = evd.pole_stats(e0_center);
        let evd_s = t_evd.elapsed().as_secs_f64();

        println!(
            "[POLE] {:14} N={:4} | d1={:.6e} (x{:2}), d2={:.6e} (x{:2}), d3={:.6e} (x{:2}) | EVD {:.2}s (recon={:.2e}, ortho={:.2e})",
            glabel, n, poles.delta_1, poles.mult_1, poles.delta_2, poles.mult_2, poles.delta_3, poles.mult_3,
            evd_s, evd.recon_res, evd.ortho_err
        );
        evd_seconds.push((glabel.clone(), "closed_bulk".to_string(), evd_s));
        pole_audits.push(PoleAuditRecord {
            group_label: glabel.clone(),
            cut_label: "closed_bulk".to_string(),
            dim_gc: n,
            evd_recon_res: evd.recon_res,
            evd_ortho_err: evd.ortho_err,
            poles_e05: poles,
        });

        // Pre-warm all three nerves in cache.
        let _ = cache.get_or_build(inc_nerve.clone());
        let _ = cache.get_or_build(borel_nerve.clone());
        {
            let eng_cb = cache.get_or_build(conj_borel_nerve.clone());
            assert_eq!(
                eng_cb.betti,
                [1, 0, 0, 1],
                "B_psl{q}_conj_borel must have S^3 nerve"
            );
        }

        let cover_specs: [(&str, &str, &[Vec<usize>], &SimplicialNerve); 3] = [
            ("inc", "inc_4fold", &inc_patches, &inc_nerve),
            ("borel", "borel_4fold", &borel_patches, &borel_nerve),
            (
                "conj_borel",
                "conj_borel_4fold",
                &conj_borel_patches,
                &conj_borel_nerve,
            ),
        ];

        // 1. Surgical pole-excision at E_0 = 0.5 (unexcised, excised1, excised2).
        let w_bare = weights_bare(&evd.evals, e0_center);
        let (w_ex1, n_ex1) = weights_excised(&evd.evals, e0_center, 1);
        let (w_ex2, n_ex2) = weights_excised(&evd.evals, e0_center, 2);
        for (tag, w, nex) in [
            ("unexcised", &w_bare, 0usize),
            ("excised1", &w_ex1, n_ex1),
            ("excised2", &w_ex2, n_ex2),
        ] {
            let g_mat = evd.reconstruct_resolvent(w);
            for &(short_tag, cut_label, patches, nerve) in &cover_specs {
                let prefix = if short_tag == "inc" { "D" } else { "B" };
                let rid = format!("{prefix}_psl{q}_{short_tag}");
                let eng = cache.get_or_build(nerve.clone());
                let r = eval_psl_point(
                    "pole_excision",
                    &rid,
                    &glabel,
                    cut_label,
                    n,
                    patches,
                    eng,
                    &g_mat,
                    tag,
                    e0_center,
                    0.0,
                    nex,
                );
                print_row(&r);
                pole_excision_rows.push(r);
            }
        }

        // 2. Rational PV sweep G_eta(0.5) + definite off-spectrum E_0 = -6.5.
        for &(tag, eta) in &eta_grid {
            let g_mat = evd.reconstruct_resolvent(&weights_pv(&evd.evals, e0_center, eta));
            for &(short_tag, cut_label, patches, nerve) in &cover_specs {
                let prefix = if short_tag == "inc" { "D" } else { "B" };
                let rid = format!("{prefix}_psl{q}_{short_tag}");
                let eng = cache.get_or_build(nerve.clone());
                let r = eval_psl_point(
                    "pv_sweep",
                    &rid,
                    &glabel,
                    cut_label,
                    n,
                    patches,
                    eng,
                    &g_mat,
                    tag,
                    e0_center,
                    eta,
                    0,
                );
                print_row(&r);
                pv_sweep_rows.push(r);
            }
        }
        {
            let g_mat = evd.reconstruct_resolvent(&weights_bare(&evd.evals, e0_offspec));
            for &(short_tag, cut_label, patches, nerve) in &cover_specs {
                let prefix = if short_tag == "inc" { "D" } else { "B" };
                let rid = format!("{prefix}_psl{q}_{short_tag}");
                let eng = cache.get_or_build(nerve.clone());
                let r = eval_psl_point(
                    "pv_sweep",
                    &rid,
                    &glabel,
                    cut_label,
                    n,
                    patches,
                    eng,
                    &g_mat,
                    "e0_m6_5",
                    e0_offspec,
                    0.0,
                    0,
                );
                print_row(&r);
                pv_sweep_rows.push(r);
            }
        }
    }

    // PART B: TRACK 1 LATTICE SYSTEMS (3D c3_8/12, Heis_3(12/16), 2D p3_24) — L = 4
    println!("\n--- TRACK 1: 3D c3_m, SUB-RIEMANNIAN Heis_3, AND 2D p3_24 (L = 4) ---");
    let lattice_specs: Vec<(&str, InducedSparseGraph, bool)> = vec![
        ("D_c3_8_weyl_f34", build_c3_weyl(8, WeightScheme::Chiral), true),
        (
            "D_c3_12_weyl_f34",
            build_c3_weyl(12, WeightScheme::Chiral),
            true,
        ),
        ("A_c3_8_uncut", build_c3_uncut(8, WeightScheme::Chiral), false),
        (
            "A_c3_12_uncut",
            build_c3_uncut(12, WeightScheme::Chiral),
            false,
        ),
        (
            "D_heis12_weyl_f34",
            build_heis_weyl(12, WeightScheme::Chiral),
            true,
        ),
        (
            "D_heis16_weyl_f34",
            build_heis_weyl(16, WeightScheme::Chiral),
            true,
        ),
        (
            "A_heis12_uncut",
            build_heis_uncut(12, WeightScheme::Chiral),
            false,
        ),
        (
            "B_p3_24_weyl_f34",
            build_p3_weyl(24, WeightScheme::Chiral),
            false,
        ),
        (
            "B_p3_24_weyl_f58",
            build_p3_weyl_frac(24, 5, 8, WeightScheme::Chiral),
            false,
        ),
    ];

    for (run_id, graph, do_excision) in lattice_specs {
        let t_evd = Instant::now();
        let evd = VerifiedHermitianEvd::from_induced(&graph);
        let poles = evd.pole_stats(e0_center);
        let evd_s = t_evd.elapsed().as_secs_f64();

        println!(
            "\n[POLE] {:18} M={:4} | d1={:.6e} (x{:2}), d2={:.6e} (x{:2}), d3={:.6e} (x{:2}) | EVD {:.2}s (recon={:.2e}, ortho={:.2e})",
            run_id, graph.dim, poles.delta_1, poles.mult_1, poles.delta_2, poles.mult_2, poles.delta_3, poles.mult_3,
            evd_s, evd.recon_res, evd.ortho_err
        );
        evd_seconds.push((
            graph.group_label.clone(),
            graph.cut_label.clone(),
            evd_s,
        ));
        pole_audits.push(PoleAuditRecord {
            group_label: graph.group_label.clone(),
            cut_label: graph.cut_label.clone(),
            dim_gc: graph.dim,
            evd_recon_res: evd.recon_res,
            evd_ortho_err: evd.ortho_err,
            poles_e05: poles,
        });

        let (patches, blocks, patch_blocks, nerve) = if graph.spatial_dim == 3 {
            let cov = build_leray_cover_3d(&graph, 4);
            let nrv = SimplicialNerve::from_patches(graph.dim, &cov.patches);
            let (b, pb) = cov.atomic_blocks.unwrap();
            (cov.patches, b, pb, nrv)
        } else {
            let cov = build_leray_cover_2d(&graph, 4);
            let nrv = SimplicialNerve::from_patches(graph.dim, &cov.patches);
            let (b, pb) = cov.atomic_blocks.unwrap();
            (cov.patches, b, pb, nrv)
        };
        let eng = cache.get_or_build(nerve);

        if do_excision {
            let w_bare = weights_bare(&evd.evals, e0_center);
            let (w_ex1, n_ex1) = weights_excised(&evd.evals, e0_center, 1);
            let (w_ex2, n_ex2) = weights_excised(&evd.evals, e0_center, 2);
            for (tag, w, nex) in [
                ("unexcised", &w_bare, 0usize),
                ("excised1", &w_ex1, n_ex1),
                ("excised2", &w_ex2, n_ex2),
            ] {
                let g_mat = evd.reconstruct_resolvent(w);
                let r = eval_lattice_point(
                    "pole_excision",
                    run_id,
                    &graph,
                    &patches,
                    &blocks,
                    &patch_blocks,
                    eng,
                    &g_mat,
                    tag,
                    e0_center,
                    0.0,
                    nex,
                );
                print_row(&r);
                pole_excision_rows.push(r);
            }
        }

        for &(tag, eta) in &eta_grid {
            let g_mat = evd.reconstruct_resolvent(&weights_pv(&evd.evals, e0_center, eta));
            let r = eval_lattice_point(
                "pv_sweep",
                run_id,
                &graph,
                &patches,
                &blocks,
                &patch_blocks,
                eng,
                &g_mat,
                tag,
                e0_center,
                eta,
                0,
            );
            print_row(&r);
            pv_sweep_rows.push(r);
        }
        {
            let g_mat = evd.reconstruct_resolvent(&weights_bare(&evd.evals, e0_offspec));
            let r = eval_lattice_point(
                "pv_sweep",
                run_id,
                &graph,
                &patches,
                &blocks,
                &patch_blocks,
                eng,
                &g_mat,
                "e0_m6_5",
                e0_offspec,
                0.0,
                0,
            );
            print_row(&r);
            pv_sweep_rows.push(r);
        }
    }

    write_csv_rows("results/conj4_round2_pole_excision.csv", &pole_excision_rows);
    write_csv_rows("results/conj4_round2_pv_sweep.csv", &pv_sweep_rows);

    let total_wall = t_global.elapsed().as_secs_f64();
    let payload = Conj4R2Payload {
        metadata: Conj4R2Metadata {
            experiment_name:
                "Conjecture 4 (Round 2): Pole-Excision, Rational Principal-Value G_eta(0.5), and Off-Spectrum E_0 = -6.5"
                    .to_string(),
            e0_center,
            e0_offspec,
            eta_grid: eta_grid.iter().map(|&(_, v)| v).collect(),
            n_evd_graphs: pole_audits.len(),
            n_pole_excision_rows: pole_excision_rows.len(),
            n_pv_sweep_rows: pv_sweep_rows.len(),
        },
        pole_audits,
        pole_excision_rows,
        pv_sweep_rows,
    };

    let jf = File::create("results/conj4_round2_metrics.json")
        .expect("Failed to create conj4_round2_metrics.json");
    serde_json::to_writer_pretty(BufWriter::new(jf), &payload).expect("Failed to write JSON");

    write_timing_json(
        "conj4_round2",
        &Conj4R2Timings {
            binary: "conj4_round2".to_string(),
            total_wall_seconds: total_wall,
            evd_seconds,
        },
    );

    println!(
        "\nCONJECTURE 4 (ROUND 2) COMPLETE: {} EVD graphs, {} pole-excision rows, {} PV/off-spectrum rows in {:.2}s.",
        payload.metadata.n_evd_graphs,
        payload.metadata.n_pole_excision_rows,
        payload.metadata.n_pv_sweep_rows,
        total_wall
    );
    println!("Saved logs/timings/conj4_round2.json");
}
