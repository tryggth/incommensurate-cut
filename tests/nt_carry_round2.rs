use faer::c64;
use incommensurate_cut_experiment::core::linalg::E0_SHIFT;
use incommensurate_cut_experiment::nt_carry::assemble_dirichlet_gcc_c64;
use incommensurate_cut_experiment::nt_carry::graphs::{build_smooth_graph, SmoothOrdMode};
use incommensurate_cut_experiment::nt_carry::round2::{
    analyze_operator_with_core, build_beurling_equal_norm, build_k4_4patch_cover, build_rank1_p2,
    build_s3_4fold_cover, build_smooth_real_graph, interior_midpoint_bfs_balls,
    run_cech_hodge_pv_multi,
};
use incommensurate_cut_experiment::part1_spectral::long_range::rk_benchmarks;
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{HodgeEngine, SimplicialNerve};

#[test]
fn test_s0_rank1_toeplitz_gauge_exact() {
    let m = 128usize;
    let g = build_rank1_p2(m);
    let (h_rr, num_comp, gcc_len) = assemble_dirichlet_gcc_c64(&g);
    assert_eq!(num_comp, 1);
    assert_eq!(gcc_len, m);

    let inv_sqrt2 = 1.0 / 2.0f64.sqrt();
    let omega = c64::new(inv_sqrt2, -inv_sqrt2);
    let mut diag = Vec::with_capacity(m);
    let mut cur = c64::new(1.0, 0.0);
    for _ in 0..m {
        diag.push(cur);
        cur *= omega;
    }

    let mut unit_err_sq = 0.0f64;
    for &d in &diag {
        let diff = (d.re * d.re + d.im * d.im) - 1.0;
        unit_err_sq += diff * diff;
    }
    assert!(
        unit_err_sq.sqrt() < 1e-12,
        "Unitary check failed: ||D^H D - I||_F = {:.3e}",
        unit_err_sq.sqrt()
    );

    let sqrt2 = 2.0f64.sqrt();
    let mut diff_sq = 0.0f64;
    for j in 0..m {
        for k in 0..m {
            let lhs = diag[j].conj() * h_rr[(j, k)] * diag[k];
            let rhs = if j + 1 == k || k + 1 == j {
                c64::new(sqrt2, 0.0)
            } else {
                c64::new(0.0, 0.0)
            };
            let d = lhs - rhs;
            diff_sq += d.re * d.re + d.im * d.im;
        }
    }
    let frob_err = diff_sq.sqrt();
    assert!(
        frob_err < 1e-12,
        "Toeplitz gauge equivalence error = {frob_err:.3e} >= 1e-12"
    );
}

#[test]
fn test_bfs_ball_volumes_match_lean_theorems() {
    let g_s0 = build_rank1_p2(256);
    let balls_s0 = interior_midpoint_bfs_balls(&g_s0, 6);
    let expected_s0: Vec<usize> = (0..=6).map(|r| 2 * r + 1).collect();
    assert_eq!(balls_s0, expected_s0);

    let g_b1 = build_beurling_equal_norm("B1_Beurling2D_Ord", 2, 1024, true);
    let balls_b1 = interior_midpoint_bfs_balls(&g_b1, 6);
    let expected_hex: Vec<usize> = (0..=6).map(|r| 1 + 3 * r * (r + 1)).collect();
    assert_eq!(balls_b1, expected_hex);

    let g_d1 = build_smooth_graph("D1_TwoPrime_S2", &[2, 3], 2048, SmoothOrdMode::GlobalArchimedean);
    let balls_d1 = interior_midpoint_bfs_balls(&g_d1, 4);
    let expected_oct3: Vec<usize> = (0..=4)
        .map(|r| (4 * r * r * r + 6 * r * r + 8 * r + 3) / 3)
        .collect();
    assert_eq!(expected_oct3, vec![1, 7, 25, 63, 129]);
    assert_eq!(balls_d1, expected_oct3);
    for r in 2..=4 {
        assert!(
            balls_d1[r] > 1 + 3 * r * (r + 1),
            "D1 BFS ball at R={r} must exceed hex ball"
        );
    }
}

#[test]
fn test_two_prime_ext_boundary_eq_add_one() {
    for &m in &[128usize, 512, 1024] {
        let g = build_smooth_graph("D1_TwoPrime_S2", &[2, 3], m, SmoothOrdMode::GlobalArchimedean);
        assert_eq!(
            g.telemetry.d_boundary_e,
            g.telemetry.d_mult_boundary_r + 1,
            "Failed |d_mult E| = |d_mult R| + 1 at M={m}"
        );
    }
}

#[test]
fn test_core_metrics_unfolded_sigma2_and_real_hodge_flatness() {
    let rk_bench = rk_benchmarks();
    let g_d2 = build_smooth_graph("D2_ThreePrime_S3", &[2, 3, 5], 512, SmoothOrdMode::GlobalArchimedean);
    let (h_d2, _, _) = assemble_dirichlet_gcc_c64(&g_d2);
    let (_spec, core, unfolded_opt) =
        analyze_operator_with_core("H_RR_gcc", h_d2.as_ref(), &rk_bench, true);
    assert!(core.w10_theta_core.is_some_and(f64::is_finite));
    assert!(core.slope_w_core.is_some_and(f64::is_finite));
    let unf = unfolded_opt.expect("Expected unfolded Sigma^2 report");
    assert!(unf.unfolding_monotonic, "Degree-3 unfolding must be monotonic");
    assert!(
        unf.unfolding_max_abs_dev < 10.0,
        "Unexpectedly large unfolding dev: {}",
        unf.unfolding_max_abs_dev
    );
    assert!(unf.sigma2_l2 > 0.0 && unf.sigma2_l5 > 0.0 && unf.sigma2_l10 > 0.0);

    let s3_patches = build_s3_4fold_cover(64);
    let k4_patches = build_k4_4patch_cover(64);
    assert_eq!(
        HodgeEngine::new(SimplicialNerve::from_patches(64, &s3_patches)).betti,
        [1, 0, 0, 1]
    );
    assert_eq!(
        HodgeEngine::new(SimplicialNerve::from_patches(64, &k4_patches)).betti,
        [1, 0, 0, 0]
    );

    let g_real = build_smooth_real_graph("D1_Real_S2", &[2, 3], 256);
    let (h_real, _, gcc_len) = assemble_dirichlet_gcc_c64(&g_real);
    assert_eq!(gcc_len, 256);
    let covers = vec![
        ("S3_4fold", build_s3_4fold_cover(gcc_len)),
        ("K4_4patch", build_k4_4patch_cover(gcc_len)),
    ];
    let res = run_cech_hodge_pv_multi(
        "D1_Real_S2",
        "H_RR_gcc",
        h_real.as_ref(),
        E0_SHIFT,
        0.125,
        &covers,
    );
    assert_eq!(res.len(), 2);
    for r in res {
        assert!(
            r.hodge.phi_norm2 < 1e-12,
            "Real H_RR produced non-zero phi_norm2={} on {}",
            r.hodge.phi_norm2,
            r.cover_name
        );
        assert_eq!(r.hodge.f_coexact, 0.0);
    }
}
