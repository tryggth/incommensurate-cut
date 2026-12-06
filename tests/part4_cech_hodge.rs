use incommensurate_cut_experiment::core::group::{Mat2, PslGraph, WeightScheme};
use incommensurate_cut_experiment::part2_hydro::weyl::{build_c3_weyl, build_p3_weyl};
use incommensurate_cut_experiment::part4_cech_hodge::covers::{
    build_2d_torus_2cycle, build_3d_torus_2cycle, build_leray_cover_2d, build_leray_cover_3d,
    build_psl_4fold_borel_cover, build_psl_4fold_conj_borel_cover, build_psl_4fold_inc_cover,
    chiral_triangle_adj, dot_f64,
};
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{HodgeCache, SimplicialNerve};
use incommensurate_cut_experiment::part4_cech_hodge::spectral::{
    weights_bare, weights_excised, weights_pv, VerifiedHermitianEvd,
};
use incommensurate_cut_experiment::part4_cech_hodge::wilson::{
    audit_nonabelian_gauge_invariance, compute_cech_flux_block_exact, compute_cech_flux_direct,
    compute_cech_flux_direct_c64, compute_resolvent_induced, compute_resolvent_psl,
    compute_resolvent_sparse_c64, verify_uniform_cover_divergence, BareResolvent,
};

#[test]
fn lean_witness_chiral_triangle_exact_minus_64_over_121() {
    // Matches Lean `ChiralTriangleFlux.lean`:
    // H_tri has H_{01}=H_{12}=H_{20}=+i; at E_0 = 1/2, singleton patches {0},{1},{2}
    // yield exact Cech-Wilson holonomy flux Phi(0,1,2) = -64/121.
    let adj = chiral_triangle_adj();
    let (g, res, herm) = compute_resolvent_sparse_c64(3, &adj, 0.5);
    assert!(res < 1e-14 && herm < 1e-14);
    let patches = vec![vec![0usize], vec![1usize], vec![2usize]];
    let phi = compute_cech_flux_direct_c64(&g, &patches, &[[0, 1, 2]]);
    let expected = -64.0 / 121.0;
    assert!(
        (phi[0] - expected).abs() < 1e-14,
        "Chiral triangle flux must equal -64/121 = {expected:.15}, got {:.15}",
        phi[0]
    );
}

#[test]
fn real_flatness_and_leray_hodge_slice_invariance() {
    let mut cache = HodgeCache::new();

    // 1. Real (+1) T-symmetric control on 3D c3_8 must have exact zero flux ||Phi||_2 == 0.0.
    let g_real = build_c3_weyl(8, WeightScheme::Real);
    let res_real = compute_resolvent_induced(&g_real, 0.5);
    let cov3_r = build_leray_cover_3d(&g_real, 4);
    let nrv3_r = SimplicialNerve::from_patches(g_real.dim, &cov3_r.patches);
    let eng3_r = cache.get_or_build(nrv3_r);
    assert_eq!(eng3_r.betti, [1, 3, 3, 1]);
    let (b_r, pb_r) = cov3_r.atomic_blocks.unwrap();
    let phi_r =
        compute_cech_flux_block_exact(&res_real, &cov3_r.patches, &b_r, &pb_r, &eng3_r.nerve.s2);
    let hv_r = eng3_r.decompose(&phi_r);
    assert_eq!(hv_r.report.phi_norm2, 0.0);

    // 2. Chiral 3D c3_8: exact Hodge Pythagorean decomposition & homological slice invariance.
    let g_chiral = build_c3_weyl(8, WeightScheme::Chiral);
    let res_ch = compute_resolvent_induced(&g_chiral, 0.5);
    let cov3 = build_leray_cover_3d(&g_chiral, 4);
    let nrv3 = SimplicialNerve::from_patches(g_chiral.dim, &cov3.patches);
    let eng3 = cache.get_or_build(nrv3);
    let (b, pb) = cov3.atomic_blocks.unwrap();
    let phi_ch =
        compute_cech_flux_block_exact(&res_ch, &cov3.patches, &b, &pb, &eng3.nerve.s2);
    let hv_ch = eng3.decompose(&phi_ch);
    assert!(hv_ch.report.phi_norm2 > 0.0);
    assert!(
        ((hv_ch.report.f_exact + hv_ch.report.f_coexact + hv_ch.report.f_harm) - 1.0).abs()
            < 1e-12,
        "Eckmann Hodge energy fractions must sum to 1"
    );
    let pn = hv_ch.report.phi_norm2;
    assert!(hv_ch.report.pythag_err <= 1e-12 * pn * pn);
    assert!(hv_ch.report.harm_div_err <= 1e-12 * pn);
    assert!(hv_ch.report.harm_curl_err <= 1e-12 * pn);
    assert!(hv_ch.report.ldown_lup_frob_err < 1e-11);

    // Verify slice invariance across all 4 parallel 2-torus cycles in each coordinate plane.
    for plane in 0..3 {
        let p0 = dot_f64(&hv_ch.phi_harm, &build_3d_torus_2cycle(eng3, 4, plane, 0));
        for s in 1..4 {
            let ps = dot_f64(&hv_ch.phi_harm, &build_3d_torus_2cycle(eng3, 4, plane, s));
            assert!(
                (ps - p0).abs() <= 1e-11 * p0.abs().max(1.0),
                "3D slice invariance violated on plane {plane} slice {s}: {ps} vs {p0}"
            );
        }
    }

    // 3. 2D p3_8 Leray cover has exact T^2 Betti [1, 2, 1, 0].
    let g_p3 = build_p3_weyl(8, WeightScheme::Chiral);
    let res_p3 = compute_resolvent_induced(&g_p3, 0.5);
    let cov2 = build_leray_cover_2d(&g_p3, 4);
    let nrv2 = SimplicialNerve::from_patches(g_p3.dim, &cov2.patches);
    let eng2 = cache.get_or_build(nrv2);
    assert_eq!(eng2.betti, [1, 2, 1, 0]);
    let (b2, pb2) = cov2.atomic_blocks.unwrap();
    let phi2 = compute_cech_flux_block_exact(&res_p3, &cov2.patches, &b2, &pb2, &eng2.nerve.s2);
    let hv2 = eng2.decompose(&phi2);
    let c_xy = dot_f64(&hv2.phi_harm, &build_2d_torus_2cycle(eng2, 4));
    assert!(c_xy.is_finite());
}

#[test]
fn psl13_matched_s3_conj_borel_cover_gauge_invariance_and_spectral_pv() {
    let psl = PslGraph::new(13);
    let n = psl.n();
    let mut cache = HodgeCache::new();

    let inc_patches = build_psl_4fold_inc_cover(&psl);
    let borel_patches = build_psl_4fold_borel_cover(&psl);
    let conj_borel_patches = build_psl_4fold_conj_borel_cover(&psl);

    // 1. Verify matched S^3 nerve topology between Inc and 4-Subgroup Conjugate-Borel covers,
    //    contrasting with S^1 single-Borel cover!
    let inc_nerve = SimplicialNerve::from_patches(n, &inc_patches);
    let borel_nerve = SimplicialNerve::from_patches(n, &borel_patches);
    let cb_nerve = SimplicialNerve::from_patches(n, &conj_borel_patches);

    let eng_inc = cache.get_or_build(inc_nerve.clone());
    assert_eq!(
        (eng_inc.nerve.s0.len(), eng_inc.nerve.s1.len(), eng_inc.nerve.s2.len(), eng_inc.nerve.s3.len(), eng_inc.betti),
        (8, 24, 32, 16, [1, 0, 0, 1])
    );

    let eng_cb = cache.get_or_build(cb_nerve.clone());
    assert_eq!(
        (eng_cb.nerve.s0.len(), eng_cb.nerve.s1.len(), eng_cb.nerve.s2.len(), eng_cb.nerve.s3.len(), eng_cb.betti),
        (8, 24, 32, 16, [1, 0, 0, 1]),
        "Conjugate-Borel 4-fold cover must have exact matched S^3 nerve f=(8,24,32,16) and Betti=(1,0,0,1)"
    );

    let eng_b = cache.get_or_build(borel_nerve);
    assert_eq!(eng_b.betti, [1, 1, 0, 0], "Single-Borel shifted cover has S^1 nerve");

    // 2. Verify exact left-B_j-invariance of every Conjugate-Borel half-cut pair (R_j, E_j)
    //    under its conjugate Borel subgroup B_j = g_j^{-1} B g_j!
    let q = psl.q;
    let conj_elems = [
        Mat2::new(1, 0, 0, 1),
        Mat2::new(0, q - 1, 1, 0),
        Mat2::new(1, 0, 1, 1),
        Mat2::new(1, 0, q - 1, 1),
    ];
    let borel_gens = [Mat2::new(1, 1, 0, 1), Mat2::new(2, 0, 0, 7)];
    for (j, &g_j) in conj_elems.iter().enumerate() {
        let g_j_inv = g_j.inv_sl2_mod(q);
        let mut in_r = vec![false; n];
        for &u in &conj_borel_patches[2 * j] {
            in_r[u] = true;
        }
        for &b0 in &borel_gens {
            // b_j = g_j^{-1} * b0 * g_j in B_j
            let b_j = g_j_inv.mul_mod(b0, q).mul_mod(g_j, q);
            for u in 0..n {
                let v = psl.lookup_mat(b_j.mul_mod(psl.vertices[u], q));
                assert_eq!(
                    in_r[u], in_r[v],
                    "Conjugate-Borel half-cut {j} must be strictly left-invariant under B_{j}"
                );
            }
        }
    }

    // 3. Verify 4-fold uniform cover divergence identity & non-Abelian U(M_a) gauge invariance.
    let res = compute_resolvent_psl(&psl, WeightScheme::Chiral, 0.5);
    let comp_nerve = SimplicialNerve::complete(8);
    let comp_eng = cache.get_or_build(comp_nerve);
    let phi_comp = compute_cech_flux_direct(&res, &conj_borel_patches, &comp_eng.nerve.s2);
    let d1t_comp = comp_eng.apply_d1_transpose(&phi_comp);
    let (div_err, div_rhs) = verify_uniform_cover_divergence(
        &res,
        &conj_borel_patches,
        4.0,
        &comp_eng.nerve,
        &phi_comp,
        &d1t_comp,
    );
    assert!(div_err / div_rhs.max(1.0) < 1e-12);

    if let BareResolvent::Complex { ref g, .. } = res {
        let gauge_reps = audit_nonabelian_gauge_invariance(
            "PSL(2,F_13)_test",
            g,
            &inc_patches,
            &[[0, 1, 2]],
        );
        assert!(gauge_reps[0].phi_abs_err < 1e-12);
        assert!(gauge_reps[0].holonomy_conj_frob_err < 1e-11);
        assert!(gauge_reps[0].spec_max_abs_err < 1e-11);
    } else {
        panic!("Expected complex resolvent");
    }

    // 4. Verify spectral EVD pole excision + rational PV G_eta(0.5) + off-spectrum E_0 = -6.5.
    let evd = VerifiedHermitianEvd::from_psl(&psl, WeightScheme::Chiral);
    assert!(evd.recon_res < 1e-11 && evd.ortho_err < 1e-11);
    let w_bare = weights_bare(&evd.evals, 0.5);
    let (w_ex1, n_ex1) = weights_excised(&evd.evals, 0.5, 1);
    assert!(n_ex1 >= 1);
    assert_eq!(w_ex1.iter().filter(|&&x| x == 0.0).count(), n_ex1);
    let w_pv = weights_pv(&evd.evals, 0.5, 0.25);
    for (lam, wp) in evd.evals.iter().zip(w_pv.iter()) {
        let d = lam - 0.5;
        let expected = d / (d * d + 0.25 * 0.25);
        assert!((wp - expected).abs() < 1e-14);
    }
    let g_bare_evd = evd.reconstruct_resolvent(&w_bare);
    let phi_evd = compute_cech_flux_direct_c64(&g_bare_evd, &inc_patches, &inc_nerve.s2);
    let phi_direct = compute_cech_flux_direct(&res, &inc_patches, &inc_nerve.s2);
    for (a, b) in phi_evd.iter().zip(phi_direct.iter()) {
        assert!(
            (a - b).abs() < 1e-10 * a.abs().max(1.0),
            "EVD resolvent reconstruction must match LBLT direct solve: {a} vs {b}"
        );
    }
}
