use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::core::group::{PslGraph, WeightScheme};
use incommensurate_cut_experiment::core::io::{csv_escape, write_timing_json};
use incommensurate_cut_experiment::part2_hydro::weyl::{
    build_c3_uncut, build_c3_weyl, build_c3_weyl_frac, build_heis_uncut, build_heis_weyl,
    build_p3_uncut, build_p3_weyl, build_p3_weyl_frac, InducedSparseGraph,
};
use incommensurate_cut_experiment::part4_cech_hodge::covers::{
    build_2d_torus_2cycle, build_3d_torus_2cycle, build_leray_cover_2d, build_leray_cover_3d,
    build_psl_4fold_borel_cover, build_psl_4fold_conj_borel_cover, build_psl_4fold_inc_cover,
    dot_f64,
};
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{
    HodgeCache, HodgeDecompositionReport, SimplicialNerve,
};
use incommensurate_cut_experiment::part4_cech_hodge::wilson::{
    audit_nonabelian_gauge_invariance, compute_cech_flux_block_exact, compute_cech_flux_direct,
    compute_resolvent_induced, compute_resolvent_psl, verify_uniform_cover_divergence,
    BareResolvent, GaugeInvarianceTriangleReport,
};
use serde::Serialize;

#[derive(Serialize)]
struct Track1SystemReport {
    run_id: String,
    group_label: String,
    cut_label: String,
    condition: String,
    scheme: String,
    spatial_dim: usize,
    m: u32,
    dim_gc: usize,
    cover_l: usize,
    e0: f64,
    inv_rel_res: f64,
    herm_err: f64,
    hodge: HodgeDecompositionReport,
    c_yz: f64,
    c_zx: f64,
    c_xy: f64,
    c_harm_norm: f64,
    cos_111: Option<f64>,
    vert_horiz_ratio: Option<f64>,
    max_slice_drift: f64,
    slice_periods_yz: Vec<f64>,
    slice_periods_zx: Vec<f64>,
    slice_periods_xy: Vec<f64>,
}

#[derive(Serialize)]
struct Track2SystemReport {
    run_id: String,
    group_label: String,
    cut_label: String,
    condition: String,
    scheme: String,
    q: u32,
    n_total: usize,
    e0: f64,
    inv_rel_res: f64,
    herm_err: f64,
    cech_hodge: HodgeDecompositionReport,
    complete_hodge: HodgeDecompositionReport,
    uniform_cover_div_max_err: f64,
    uniform_cover_div_max_rhs: f64,
}

#[derive(Serialize)]
struct Conj4Metadata {
    experiment_name: String,
    e0_default: f64,
    e0_shifts: Vec<f64>,
    n_track1_systems: usize,
    n_track2_systems: usize,
    n_gauge_triangles: usize,
}

#[derive(Serialize)]
struct Conj4MetricsPayload {
    metadata: Conj4Metadata,
    track1_systems: Vec<Track1SystemReport>,
    track2_systems: Vec<Track2SystemReport>,
    gauge_invariance_audit: Vec<GaugeInvarianceTriangleReport>,
}

#[derive(Serialize)]
struct Conj4Timings {
    binary: String,
    total_wall_seconds: f64,
    track1_seconds: Vec<(String, f64)>,
    track2_seconds: Vec<(String, f64)>,
}

fn scheme_str(s: WeightScheme) -> &'static str {
    match s {
        WeightScheme::Chiral => "Chiral",
        WeightScheme::Real => "Real",
    }
}

#[allow(clippy::too_many_arguments)]
fn run_track1_system(
    run_id: &str,
    condition: &str,
    graph: &InducedSparseGraph,
    cover_l: usize,
    e0: f64,
    cache: &mut HodgeCache,
    dump_cochains: bool,
    cochain_writer: &mut BufWriter<File>,
) -> (Track1SystemReport, f64) {
    let t0 = Instant::now();
    let res = compute_resolvent_induced(graph, e0);

    let (nerve, patches, atomic_opt) = if graph.spatial_dim == 3 {
        let cov = build_leray_cover_3d(graph, cover_l);
        let nrv = SimplicialNerve::from_patches(graph.dim, &cov.patches);
        (nrv, cov.patches, cov.atomic_blocks)
    } else {
        let cov = build_leray_cover_2d(graph, cover_l);
        let nrv = SimplicialNerve::from_patches(graph.dim, &cov.patches);
        (nrv, cov.patches, cov.atomic_blocks)
    };

    let engine = cache.get_or_build(nerve);
    if graph.spatial_dim == 3 {
        assert_eq!(
            engine.betti,
            [1, 3, 3, 1],
            "{run_id}: expected 3D Leray Betti [1,3,3,1], got {:?}",
            engine.betti
        );
    } else {
        assert_eq!(
            engine.betti,
            [1, 2, 1, 0],
            "{run_id}: expected 2D Leray Betti [1,2,1,0], got {:?}",
            engine.betti
        );
    }

    let phi = if let Some((ref blocks, ref patch_blocks)) = atomic_opt {
        compute_cech_flux_block_exact(&res, &patches, blocks, patch_blocks, &engine.nerve.s2)
    } else {
        compute_cech_flux_direct(&res, &patches, &engine.nerve.s2)
    };

    let hv = engine.decompose(&phi);
    if graph.scheme == WeightScheme::Real {
        assert_eq!(
            hv.report.phi_norm2, 0.0,
            "{run_id}: T-symmetric Real control must have ||Phi||_2 == 0.0"
        );
    }

    let (
        c_yz,
        c_zx,
        c_xy,
        c_harm_norm,
        cos_111,
        vert_horiz_ratio,
        max_slice_drift,
        slice_periods_yz,
        slice_periods_zx,
        slice_periods_xy,
    ) = if graph.spatial_dim == 3 {
        let mut p_yz = Vec::with_capacity(cover_l);
        let mut p_zx = Vec::with_capacity(cover_l);
        let mut p_xy = Vec::with_capacity(cover_l);
        for s0 in 0..cover_l {
            let z_yz = build_3d_torus_2cycle(engine, cover_l, 0, s0);
            let z_zx = build_3d_torus_2cycle(engine, cover_l, 1, s0);
            let z_xy = build_3d_torus_2cycle(engine, cover_l, 2, s0);
            p_yz.push(dot_f64(&hv.phi_harm, &z_yz));
            p_zx.push(dot_f64(&hv.phi_harm, &z_zx));
            p_xy.push(dot_f64(&hv.phi_harm, &z_xy));
        }
        let cyz = p_yz[0];
        let czx = p_zx[0];
        let cxy = p_xy[0];
        let mut drift = 0.0f64;
        for s0 in 1..cover_l {
            drift = drift
                .max((p_yz[s0] - cyz).abs())
                .max((p_zx[s0] - czx).abs())
                .max((p_xy[s0] - cxy).abs());
        }
        let cnorm = (cyz * cyz + czx * czx + cxy * cxy).sqrt();
        assert!(
            drift <= 1e-11 * cnorm.max(1.0),
            "{run_id}: homological slice invariance violated! max_drift = {drift:.3e} (|C|={cnorm:.3e})"
        );
        let cos111 = if cnorm > 1e-15 {
            Some((cyz + czx + cxy).abs() / (3.0f64.sqrt() * cnorm))
        } else {
            None
        };
        let horiz_rms = (0.5 * (cyz * cyz + czx * czx)).sqrt();
        let vh = if horiz_rms > 1e-15 {
            Some(cxy.abs() / horiz_rms)
        } else {
            None
        };
        (cyz, czx, cxy, cnorm, cos111, vh, drift, p_yz, p_zx, p_xy)
    } else {
        let z_xy = build_2d_torus_2cycle(engine, cover_l);
        let cxy = dot_f64(&hv.phi_harm, &z_xy);
        (
            0.0,
            0.0,
            cxy,
            cxy.abs(),
            None,
            None,
            0.0,
            Vec::new(),
            Vec::new(),
            vec![cxy],
        )
    };

    if dump_cochains {
        for (idx, &[a, b, c]) in engine.nerve.s2.iter().enumerate() {
            writeln!(
                cochain_writer,
                "{},{idx},{a},{b},{c},{:.10e},{:.10e},{:.10e},{:.10e}",
                csv_escape(run_id),
                phi[idx],
                hv.phi_exact[idx],
                hv.phi_coexact[idx],
                hv.phi_harm[idx]
            )
            .unwrap();
        }
    }

    let elapsed = t0.elapsed().as_secs_f64();
    println!(
        "[T1] {:28} | M={:4} L={} E0={:+.3} | b={:?} | ||Phi||={:.4e} | f=({:.4}, {:.4}, {:.4}) | B_rel={:.4} | C=({:+.4e}, {:+.4e}, {:+.4e}) cos111={} vh={} drift={:.2e} | {:.2}s",
        run_id,
        graph.dim,
        cover_l,
        e0,
        hv.report.betti,
        hv.report.phi_norm2,
        hv.report.f_exact,
        hv.report.f_coexact,
        hv.report.f_harm,
        hv.report.bianchi_rel,
        c_yz,
        c_zx,
        c_xy,
        cos_111.map_or("---".to_string(), |v| format!("{v:.4}")),
        vert_horiz_ratio.map_or("---".to_string(), |v| format!("{v:.3}")),
        max_slice_drift,
        elapsed
    );

    let report = Track1SystemReport {
        run_id: run_id.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        scheme: scheme_str(graph.scheme).to_string(),
        spatial_dim: graph.spatial_dim,
        m: graph.m,
        dim_gc: graph.dim,
        cover_l,
        e0,
        inv_rel_res: res.inv_rel_res(),
        herm_err: res.herm_err(),
        hodge: hv.report,
        c_yz,
        c_zx,
        c_xy,
        c_harm_norm,
        cos_111,
        vert_horiz_ratio,
        max_slice_drift,
        slice_periods_yz,
        slice_periods_zx,
        slice_periods_xy,
    };
    (report, elapsed)
}

#[allow(clippy::too_many_arguments)]
fn run_track2_system(
    run_id: &str,
    cut_label: &str,
    condition: &str,
    graph: &PslGraph,
    scheme: WeightScheme,
    patches: &[Vec<usize>],
    res: &BareResolvent,
    e0: f64,
    cache: &mut HodgeCache,
    dump_cochains: bool,
    cochain_writer: &mut BufWriter<File>,
) -> (Track2SystemReport, f64) {
    let t0 = Instant::now();
    let n = graph.n();

    // 1. Exact Cech nerve N(R) Hodge decomposition.
    let cech_nerve = SimplicialNerve::from_patches(n, patches);
    let cech_engine = cache.get_or_build(cech_nerve);
    let phi_cech = compute_cech_flux_direct(res, patches, &cech_engine.nerve.s2);
    let hv_cech = cech_engine.decompose(&phi_cech);
    if scheme == WeightScheme::Real {
        assert_eq!(hv_cech.report.phi_norm2, 0.0);
    }

    if dump_cochains {
        for (idx, &[a, b, c]) in cech_engine.nerve.s2.iter().enumerate() {
            writeln!(
                cochain_writer,
                "{},{idx},{a},{b},{c},{:.10e},{:.10e},{:.10e},{:.10e}",
                csv_escape(run_id),
                phi_cech[idx],
                hv_cech.phi_exact[idx],
                hv_cech.phi_coexact[idx],
                hv_cech.phi_harm[idx]
            )
            .unwrap();
        }
    }

    // 2. Complete-nerve K_8 Hodge decomposition & exact 4-fold uniform cover divergence identity.
    let comp_nerve = SimplicialNerve::complete(patches.len());
    let comp_engine = cache.get_or_build(comp_nerve);
    let phi_comp = compute_cech_flux_direct(res, patches, &comp_engine.nerve.s2);
    let hv_comp = comp_engine.decompose(&phi_comp);
    let d1t_comp = comp_engine.apply_d1_transpose(&phi_comp);
    let (div_max_err, div_max_rhs) = verify_uniform_cover_divergence(
        res,
        patches,
        4.0,
        &comp_engine.nerve,
        &phi_comp,
        &d1t_comp,
    );
    assert!(
        div_max_err / div_max_rhs.max(1.0) < 1e-12,
        "{run_id}: 4-fold uniform cover divergence identity failed: err={div_max_err:.3e}, max_rhs={div_max_rhs:.3e}"
    );

    let elapsed = t0.elapsed().as_secs_f64();
    println!(
        "[T2] {:26} | q={:2} N={:4} | Cech N=({},{},{},{}) b={:?} ||Phi||={:.4e} f=({:.4}, {:.4}, {:.4}) B_rel={:.4} | K8 f=({:.4}, {:.4}, {:.4}) div_id_err={:.2e} | {:.2}s",
        run_id,
        graph.q,
        n,
        hv_cech.report.n0,
        hv_cech.report.n1,
        hv_cech.report.n2,
        hv_cech.report.n3,
        hv_cech.report.betti,
        hv_cech.report.phi_norm2,
        hv_cech.report.f_exact,
        hv_cech.report.f_coexact,
        hv_cech.report.f_harm,
        hv_cech.report.bianchi_rel,
        hv_comp.report.f_exact,
        hv_comp.report.f_coexact,
        hv_comp.report.f_harm,
        div_max_err,
        elapsed
    );

    let report = Track2SystemReport {
        run_id: run_id.to_string(),
        group_label: format!("PSL(2,F_{})", graph.q),
        cut_label: cut_label.to_string(),
        condition: condition.to_string(),
        scheme: scheme_str(scheme).to_string(),
        q: graph.q,
        n_total: n,
        e0,
        inv_rel_res: res.inv_rel_res(),
        herm_err: res.herm_err(),
        cech_hodge: hv_cech.report,
        complete_hodge: hv_comp.report,
        uniform_cover_div_max_err: div_max_err,
        uniform_cover_div_max_rhs: div_max_rhs,
    };
    (report, elapsed)
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    let mut cache = HodgeCache::new();
    let mut cochain_writer = BufWriter::new(
        File::create("results/conj4_round1_hodge_cochains.csv")
            .expect("Failed to create hodge_cochains CSV"),
    );
    writeln!(
        cochain_writer,
        "run_id,simplex_idx,a,b,c,phi,phi_exact,phi_coexact,phi_harm"
    )
    .unwrap();

    println!("==========================================================================================");
    println!("CONJECTURE 4 (ROUND 1): ZERO-SCAFFOLDING CECH-WILSON CURVATURE & COMBINATORIAL HODGE SWEEP");
    println!("==========================================================================================");

    let mut track1 = Vec::new();
    let mut track1_seconds = Vec::new();
    let mut push_t1 = |(r, t): (Track1SystemReport, f64)| {
        track1_seconds.push((r.run_id.clone(), t));
        track1.push(r);
    };

    let e0_half = 0.5f64;
    let e0_m13 = -1.0 / 3.0;
    let e0_p13 = 1.0 / 3.0;

    // 1. 3D Chiral Weyl (f_R = 3/4, L = 4)
    let g_c3_8_d34 = build_c3_weyl(8, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "D_c3_8_weyl_f34_L4_e05",
        "D_chiral_weyl_3d",
        &g_c3_8_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));

    let g_c3_12_d34 = build_c3_weyl(12, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "D_c3_12_weyl_f34_L4_e05",
        "D_chiral_weyl_3d",
        &g_c3_12_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));

    // 2. 3D Stronger-Vacancy Chiral Weyl (f_R = 5/8, L = 4)
    let g_c3_8_d58 = build_c3_weyl_frac(8, 5, 8, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "D_c3_8_weyl_f58_L4_e05",
        "D_chiral_weyl_3d_f58",
        &g_c3_8_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    let g_c3_12_d58 = build_c3_weyl_frac(12, 5, 8, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "D_c3_12_weyl_f58_L4_e05",
        "D_chiral_weyl_3d_f58",
        &g_c3_12_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // 3. Cover-Refinement (L=3 on c3_12) & Rational Shift Sweep
    push_t1(run_track1_system(
        "D_c3_12_weyl_f34_L3_e05",
        "D_chiral_weyl_3d_L3",
        &g_c3_12_d34,
        3,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    push_t1(run_track1_system(
        "D_c3_8_weyl_f34_L4_em13",
        "D_chiral_weyl_3d_shift",
        &g_c3_8_d34,
        4,
        e0_m13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    push_t1(run_track1_system(
        "D_c3_8_weyl_f34_L4_ep13",
        "D_chiral_weyl_3d_shift",
        &g_c3_8_d34,
        4,
        e0_p13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    push_t1(run_track1_system(
        "D_c3_12_weyl_f34_L3_em13",
        "D_chiral_weyl_3d_L3_shift",
        &g_c3_12_d34,
        3,
        e0_m13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    push_t1(run_track1_system(
        "D_c3_12_weyl_f34_L3_ep13",
        "D_chiral_weyl_3d_L3_shift",
        &g_c3_12_d34,
        3,
        e0_p13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // 4. 3D Uncut Chiral Controls (L = 4)
    let g_c3_8_unc = build_c3_uncut(8, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "A_c3_8_uncut_L4_e05",
        "A_uncut_chiral_3d",
        &g_c3_8_unc,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_c3_12_unc = build_c3_uncut(12, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "A_c3_12_uncut_L4_e05",
        "A_uncut_chiral_3d",
        &g_c3_12_unc,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));

    // 5. 3D Real +1 T-Symmetric Flatness Controls (L = 4)
    let g_c3_8_c34 = build_c3_weyl(8, WeightScheme::Real);
    push_t1(run_track1_system(
        "C_c3_8_weyl_f34_L4_e05",
        "C_real_weyl_3d",
        &g_c3_8_c34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_c3_12_c34 = build_c3_weyl(12, WeightScheme::Real);
    push_t1(run_track1_system(
        "C_c3_12_weyl_f34_L4_e05",
        "C_real_weyl_3d",
        &g_c3_12_c34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // 6. 3D Nilpotent Sub-Riemannian Heis_3(Z/mZ) (L = 4, Chiral)
    let g_heis12_d34 = build_heis_weyl(12, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "D_heis12_weyl_f34_L4_e05",
        "D_heis_chiral_weyl",
        &g_heis12_d34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_heis16_d34 = build_heis_weyl(16, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "D_heis16_weyl_f34_L4_e05",
        "D_heis_chiral_weyl",
        &g_heis16_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));
    let g_heis12_unc = build_heis_uncut(12, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "A_heis12_uncut_L4_e05",
        "A_heis_uncut_chiral",
        &g_heis12_unc,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // 7. 2D Crystal Controls (L = 4, 16 patches, b = (1, 2, 1, 0))
    let g_p3_16_d34 = build_p3_weyl(16, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "B_p3_16_weyl_f34_L4_e05",
        "B_2d_weyl_f34_chiral",
        &g_p3_16_d34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_16_d58 = build_p3_weyl_frac(16, 5, 8, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "B_p3_16_weyl_f58_L4_e05",
        "B_2d_weyl_f58_chiral",
        &g_p3_16_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_24_d34 = build_p3_weyl(24, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "B_p3_24_weyl_f34_L4_e05",
        "B_2d_weyl_f34_chiral",
        &g_p3_24_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));
    let g_p3_24_d58 = build_p3_weyl_frac(24, 5, 8, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "B_p3_24_weyl_f58_L4_e05",
        "B_2d_weyl_f58_chiral",
        &g_p3_24_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_24_unc = build_p3_uncut(24, WeightScheme::Chiral);
    push_t1(run_track1_system(
        "A_p3_24_uncut_L4_e05",
        "A_2d_uncut_chiral",
        &g_p3_24_unc,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_24_c34 = build_p3_weyl(24, WeightScheme::Real);
    push_t1(run_track1_system(
        "C_p3_24_weyl_f34_L4_e05",
        "C_2d_weyl_f34_real",
        &g_p3_24_c34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // TRACK 2 — Coordinate-Free Algebraic 4-Fold Covers on PSL(2, F_13) & PSL(2, F_17)
    // Includes Inc (S^3), Shifted Borel (S^1), and Matched-S^3 4-Subgroup Conjugate-Borel!
    println!("\n--- TRACK 2: COORDINATE-FREE PSL(2, F_q) 4-FOLD COVERS (INC, BOREL, CONJ-BOREL S^3) & U(M_a) GAUGE AUDIT ---");
    let mut track2 = Vec::new();
    let mut track2_seconds = Vec::new();
    let mut gauge_reports = Vec::new();

    let mut push_t2 = |(r, t): (Track2SystemReport, f64)| {
        track2_seconds.push((r.run_id.clone(), t));
        track2.push(r);
    };

    for &q in &[13u32, 17u32] {
        let psl = PslGraph::new(q);
        let inc_patches = build_psl_4fold_inc_cover(&psl);
        let borel_patches = build_psl_4fold_borel_cover(&psl);
        let conj_borel_patches = build_psl_4fold_conj_borel_cover(&psl);

        let res_chiral = compute_resolvent_psl(&psl, WeightScheme::Chiral, e0_half);
        let res_real = compute_resolvent_psl(&psl, WeightScheme::Real, e0_half);

        push_t2(run_track2_system(
            &format!("D_psl{q}_inc_cover"),
            "inc_4fold",
            "D_psl_inc_cover",
            &psl,
            WeightScheme::Chiral,
            &inc_patches,
            &res_chiral,
            e0_half,
            &mut cache,
            true,
            &mut cochain_writer,
        ));
        push_t2(run_track2_system(
            &format!("C_psl{q}_inc_cover"),
            "inc_4fold",
            "C_psl_inc_cover",
            &psl,
            WeightScheme::Real,
            &inc_patches,
            &res_real,
            e0_half,
            &mut cache,
            false,
            &mut cochain_writer,
        ));
        push_t2(run_track2_system(
            &format!("B_psl{q}_borel_cover"),
            "borel_4fold",
            "B_psl_borel_cover",
            &psl,
            WeightScheme::Chiral,
            &borel_patches,
            &res_chiral,
            e0_half,
            &mut cache,
            true,
            &mut cochain_writer,
        ));

        let (conj_rep, conj_t) = run_track2_system(
            &format!("B_psl{q}_conj_borel_cover"),
            "conj_borel_4fold",
            "B_psl_conj_borel_cover",
            &psl,
            WeightScheme::Chiral,
            &conj_borel_patches,
            &res_chiral,
            e0_half,
            &mut cache,
            true,
            &mut cochain_writer,
        );
        assert_eq!(
            (
                conj_rep.cech_hodge.n0,
                conj_rep.cech_hodge.n1,
                conj_rep.cech_hodge.n2,
                conj_rep.cech_hodge.n3,
                conj_rep.cech_hodge.betti
            ),
            (8, 24, 32, 16, [1, 0, 0, 1]),
            "B_psl{q}_conj_borel_cover must have exact S^3 cross-polytope nerve"
        );
        push_t2((conj_rep, conj_t));

        if q == 13 {
            if let BareResolvent::Complex { ref g, .. } = res_chiral {
                let tris = [[0, 1, 2], [0, 2, 4], [1, 3, 5]];
                let reps = audit_nonabelian_gauge_invariance(
                    "PSL(2,F_13)_inc_4fold",
                    g,
                    &inc_patches,
                    &tris,
                );
                for r in &reps {
                    println!(
                        "[GAUGE] {} tri={:?} M_a={} | Phi_orig={:+.10e} Phi_rot={:+.10e} |dPhi|={:.2e} | ||W'-Om^H W Om||_F={:.2e} | max|dEig(F)|={:.2e} | ||F||_F={:.4e} eigs=[{:.3e}, {:.3e}]",
                        r.group_label,
                        r.triangle,
                        r.patch_dim,
                        r.phi_orig,
                        r.phi_rot,
                        r.phi_abs_err,
                        r.holonomy_conj_frob_err,
                        r.spec_max_abs_err,
                        r.f_frob_norm,
                        r.f_min_eig,
                        r.f_max_eig
                    );
                }
                gauge_reports.extend(reps);
            }
        }
    }

    cochain_writer.flush().unwrap();

    // Write results/conj4_round1_summary.csv (deterministic, timing-free, RFC-4180 escaped)
    {
        let mut sw = BufWriter::new(
            File::create("results/conj4_round1_summary.csv")
                .expect("Failed to create summary CSV"),
        );
        writeln!(
            sw,
            "track,run_id,group_label,cut_label,condition,scheme,spatial_dim,m_or_q,dim_gc,cover_l,e0,n0,n1,n2,n3,b0,b1,b2,b3,delta2_gap,phi_norm2,f_exact,f_coexact,f_harm,bianchi_norm2,bianchi_rel,div_norm2,c_yz,c_zx,c_xy,c_harm_norm,cos_111,vert_horiz_ratio,max_slice_drift,div_id_err,inv_rel_res"
        )
        .unwrap();
        for r in &track1 {
            writeln!(
                sw,
                "Track1,{},{},{},{},{},{},{},{},{},{:.6},{},{},{},{},{},{},{},{},{:.6e},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e},{},{},{:.3e},,{:.3e}",
                csv_escape(&r.run_id),
                csv_escape(&r.group_label),
                csv_escape(&r.cut_label),
                csv_escape(&r.condition),
                csv_escape(&r.scheme),
                r.spatial_dim,
                r.m,
                r.dim_gc,
                r.cover_l,
                r.e0,
                r.hodge.n0,
                r.hodge.n1,
                r.hodge.n2,
                r.hodge.n3,
                r.hodge.betti[0],
                r.hodge.betti[1],
                r.hodge.betti[2],
                r.hodge.betti[3],
                r.hodge.delta2_spectral_gap,
                r.hodge.phi_norm2,
                r.hodge.f_exact,
                r.hodge.f_coexact,
                r.hodge.f_harm,
                r.hodge.bianchi_norm2,
                r.hodge.bianchi_rel,
                r.hodge.div_norm2,
                r.c_yz,
                r.c_zx,
                r.c_xy,
                r.c_harm_norm,
                r.cos_111.map_or(String::new(), |v| format!("{v:.8}")),
                r.vert_horiz_ratio.map_or(String::new(), |v| format!("{v:.8}")),
                r.max_slice_drift,
                r.inv_rel_res
            )
            .unwrap();
        }
        for r in &track2 {
            writeln!(
                sw,
                "Track2_Cech,{},{},{},{},{},0,{},{},4,{:.6},{},{},{},{},{},{},{},{},{:.6e},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},,,,,,,,{:.3e},{:.3e}",
                csv_escape(&r.run_id),
                csv_escape(&r.group_label),
                csv_escape(&r.cut_label),
                csv_escape(&r.condition),
                csv_escape(&r.scheme),
                r.q,
                r.n_total,
                r.e0,
                r.cech_hodge.n0,
                r.cech_hodge.n1,
                r.cech_hodge.n2,
                r.cech_hodge.n3,
                r.cech_hodge.betti[0],
                r.cech_hodge.betti[1],
                r.cech_hodge.betti[2],
                r.cech_hodge.betti[3],
                r.cech_hodge.delta2_spectral_gap,
                r.cech_hodge.phi_norm2,
                r.cech_hodge.f_exact,
                r.cech_hodge.f_coexact,
                r.cech_hodge.f_harm,
                r.cech_hodge.bianchi_norm2,
                r.cech_hodge.bianchi_rel,
                r.cech_hodge.div_norm2,
                r.uniform_cover_div_max_err,
                r.inv_rel_res
            )
            .unwrap();
            let k8_id = format!("{}_K8", r.run_id);
            writeln!(
                sw,
                "Track2_K8,{},{},{},{},{},0,{},{},4,{:.6},{},{},{},{},{},{},{},{},{:.6e},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},,,,,,,,{:.3e},{:.3e}",
                csv_escape(&k8_id),
                csv_escape(&r.group_label),
                csv_escape(&r.cut_label),
                csv_escape(&r.condition),
                csv_escape(&r.scheme),
                r.q,
                r.n_total,
                r.e0,
                r.complete_hodge.n0,
                r.complete_hodge.n1,
                r.complete_hodge.n2,
                r.complete_hodge.n3,
                r.complete_hodge.betti[0],
                r.complete_hodge.betti[1],
                r.complete_hodge.betti[2],
                r.complete_hodge.betti[3],
                r.complete_hodge.delta2_spectral_gap,
                r.complete_hodge.phi_norm2,
                r.complete_hodge.f_exact,
                r.complete_hodge.f_coexact,
                r.complete_hodge.f_harm,
                r.complete_hodge.bianchi_norm2,
                r.complete_hodge.bianchi_rel,
                r.complete_hodge.div_norm2,
                r.uniform_cover_div_max_err,
                r.inv_rel_res
            )
            .unwrap();
        }
        sw.flush().unwrap();
    }

    // Write results/conj4_round1_gauge_invariance.csv
    {
        let mut gw = BufWriter::new(
            File::create("results/conj4_round1_gauge_invariance.csv")
                .expect("Failed to create gauge_invariance CSV"),
        );
        writeln!(
            gw,
            "group_label,a,b,c,patch_dim,max_omega_unitarity_err,phi_orig,phi_rot,phi_abs_err,holonomy_conj_frob_err,spec_max_abs_err,f_frob_norm,f_min_eig,f_max_eig"
        )
        .unwrap();
        for r in &gauge_reports {
            writeln!(
                gw,
                "{},{},{},{},{},{:.3e},{:.12e},{:.12e},{:.3e},{:.3e},{:.3e},{:.8e},{:.8e},{:.8e}",
                csv_escape(&r.group_label),
                r.triangle[0],
                r.triangle[1],
                r.triangle[2],
                r.patch_dim,
                r.max_omega_unitarity_err,
                r.phi_orig,
                r.phi_rot,
                r.phi_abs_err,
                r.holonomy_conj_frob_err,
                r.spec_max_abs_err,
                r.f_frob_norm,
                r.f_min_eig,
                r.f_max_eig
            )
            .unwrap();
        }
        gw.flush().unwrap();
    }

    let total_wall = t_global.elapsed().as_secs_f64();
    let payload = Conj4MetricsPayload {
        metadata: Conj4Metadata {
            experiment_name:
                "Conjecture 4 (Round 1): Zero-Scaffolding Cech-Wilson Curvature & Combinatorial Hodge Decomposition"
                    .to_string(),
            e0_default: e0_half,
            e0_shifts: vec![e0_m13, e0_p13, e0_half],
            n_track1_systems: track1.len(),
            n_track2_systems: track2.len(),
            n_gauge_triangles: gauge_reports.len(),
        },
        track1_systems: track1,
        track2_systems: track2,
        gauge_invariance_audit: gauge_reports,
    };

    let json_file = File::create("results/conj4_round1_metrics.json")
        .expect("Failed to create conj4_round1_metrics.json");
    serde_json::to_writer_pretty(BufWriter::new(json_file), &payload)
        .expect("Failed to write JSON");

    write_timing_json(
        "conj4_round1",
        &Conj4Timings {
            binary: "conj4_round1".to_string(),
            total_wall_seconds: total_wall,
            track1_seconds,
            track2_seconds,
        },
    );

    println!(
        "\nCONJECTURE 4 (ROUND 1) COMPLETE: {} Track 1 + {} Track 2 systems + {} Gauge triangles in {:.2}s.",
        payload.metadata.n_track1_systems,
        payload.metadata.n_track2_systems,
        payload.metadata.n_gauge_triangles,
        total_wall
    );
    println!("Saved logs/timings/conj4_round1.json");
}
