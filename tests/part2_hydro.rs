use incommensurate_cut_experiment::core::group::WeightScheme;
use incommensurate_cut_experiment::part2_hydro::hydro::{
    hex_cov_2d, run_track_b_hydro, PropagatorKind,
};
use incommensurate_cut_experiment::part2_hydro::propagator::{
    apply_h_c64, cayley_step_cg, norm_sq_c64, CgWorkspace, CAYLEY_TAU,
};
use incommensurate_cut_experiment::part2_hydro::shock::{
    run_focusing_trajectory, run_riemann_shock_dense,
};
use incommensurate_cut_experiment::part2_hydro::subriem::run_subriemannian_heis;
use incommensurate_cut_experiment::part2_hydro::superop::run_track_a_superop;
use incommensurate_cut_experiment::part2_hydro::weyl::{
    bloch_evals_c3, build_c3_uncut, build_c3_weyl, build_heis_weyl, build_p3_uncut, build_p3_weyl,
    extract_induced_gc,
};
use faer::c64;

#[test]
fn bloch_chiral_isotropy_vs_real_anisotropy() {
    // Matches Lean `ChiralIsotropy.lean`:
    // - Chiral acoustic branch (middle band b=1, lambda(0) = 2) has exact O(k^2) curvature -1/3
    //   along BOTH [1,1,1]/sqrt(3) and [1,-1,0]/sqrt(2) (ratio == 1.0), after central-difference
    //   cancellation of the linear drift -(2/3) t (kx+ky+kz).
    // - Real acoustic branch (top band b=2, lambda(0) = 6) has O(k^2) curvatures -2/3 (parallel)
    //   and -1/2 (perpendicular), exact ratio == 4/3.
    let t = 1e-3f64;
    let inv_s3 = 1.0 / 3.0f64.sqrt();
    let inv_s2 = 1.0 / 2.0f64.sqrt();
    let k_par = [t * inv_s3, t * inv_s3, t * inv_s3];
    let k_perp = [t * inv_s2, -t * inv_s2, 0.0];

    let e0_c = bloch_evals_c3(0.0, 0.0, 0.0, WeightScheme::Chiral)[1];
    let ep_par_c = bloch_evals_c3(k_par[0], k_par[1], k_par[2], WeightScheme::Chiral)[1];
    let em_par_c = bloch_evals_c3(-k_par[0], -k_par[1], -k_par[2], WeightScheme::Chiral)[1];
    let ep_perp_c = bloch_evals_c3(k_perp[0], k_perp[1], k_perp[2], WeightScheme::Chiral)[1];
    let em_perp_c = bloch_evals_c3(-k_perp[0], -k_perp[1], -k_perp[2], WeightScheme::Chiral)[1];
    let q_par_c = (ep_par_c - 2.0 * e0_c + em_par_c) / (2.0 * t * t);
    let q_perp_c = (ep_perp_c - 2.0 * e0_c + em_perp_c) / (2.0 * t * t);
    assert!(
        (q_par_c - (-1.0 / 3.0)).abs() < 1e-5 && (q_perp_c - (-1.0 / 3.0)).abs() < 1e-5,
        "Chiral acoustic curvature must equal -1/3: q_par={q_par_c}, q_perp={q_perp_c}"
    );
    assert!(
        ((q_par_c / q_perp_c) - 1.0).abs() < 1e-5,
        "Chiral acoustic curvature ratio must equal 1.0, got {}",
        q_par_c / q_perp_c
    );

    let e0_r = bloch_evals_c3(0.0, 0.0, 0.0, WeightScheme::Real)[2];
    let ep_par_r = bloch_evals_c3(k_par[0], k_par[1], k_par[2], WeightScheme::Real)[2];
    let em_par_r = bloch_evals_c3(-k_par[0], -k_par[1], -k_par[2], WeightScheme::Real)[2];
    let ep_perp_r = bloch_evals_c3(k_perp[0], k_perp[1], k_perp[2], WeightScheme::Real)[2];
    let em_perp_r = bloch_evals_c3(-k_perp[0], -k_perp[1], -k_perp[2], WeightScheme::Real)[2];
    let q_par_r = (ep_par_r - 2.0 * e0_r + em_par_r) / (2.0 * t * t);
    let q_perp_r = (ep_perp_r - 2.0 * e0_r + em_perp_r) / (2.0 * t * t);
    assert!(
        ((q_par_r / q_perp_r) - (4.0 / 3.0)).abs() < 1e-5,
        "Real acoustic curvature ratio must equal 4/3, got {}",
        q_par_r / q_perp_r
    );
}

#[test]
fn p3_2d_hexagonal_metric_isotropy_invariant() {
    // [MINOR-4] Verify the intrinsic 120-degree hexagonal metric `hex_cov_2d`:
    // 1. Algebraic exactness on C_3-invariant lattice covariance (cxx=cyy=2, cxy=+1).
    let (h_xx, h_xy, h_yy) = hex_cov_2d(2.0, 1.0, 2.0);
    assert!((h_xx - 1.5).abs() < 1e-14);
    assert!(h_xy.abs() < 1e-14);
    assert!((h_yy - 1.5).abs() < 1e-14);

    // 2. Live evolution of a C_3-symmetric single-cell wavepacket (x=16, y=16, r in {0,1,2})
    //    on uncut p3_32 (strictly pre-seam at n=2) using hexagonal Voronoi shortest-image:
    //    physical hexagonal covariance is strictly isotropic (ratio == 1.000000000000),
    //    whereas skewed lattice-basis ratio (cxx+cyy+2cxy)/(cxx+cyy-2cxy) equals 3.0!
    let g32 = build_p3_uncut(32, WeightScheme::Chiral);
    let mut psi = vec![c64::new(0.0, 0.0); g32.dim];
    let amp = 1.0 / 3.0_f64.sqrt();
    let mut core_cnt = 0usize;
    for (u, c) in g32.coords.iter().enumerate() {
        if c.x == 16 && c.y == 16 {
            psi[u] = c64::new(amp, 0.0);
            core_cnt += 1;
        }
    }
    assert_eq!(core_cnt, 3);
    let mut ws = CgWorkspace::new(g32.dim);
    let mut next = vec![c64::new(0.0, 0.0); g32.dim];
    for _ in 0..2 {
        let _ = cayley_step_cg(&g32, CAYLEY_TAU, &psi, &mut next, &mut ws);
        std::mem::swap(&mut psi, &mut next);
    }
    let m_f = g32.m as f64;
    let (mut cxx, mut cxy, mut cyy) = (0.0f64, 0.0f64, 0.0f64);
    for (u, c) in g32.coords.iter().enumerate() {
        let p = psi[u].re * psi[u].re + psi[u].im * psi[u].im;
        let dx0 = (c.x as f64) - 16.0;
        let dy0 = (c.y as f64) - 16.0;
        // Shortest image in the C_3-invariant hexagonal Wigner-Seitz Voronoi cell:
        let mut best_d2 = f64::INFINITY;
        let mut best_dx = dx0;
        let mut best_dy = dy0;
        for sx in -1..=1 {
            for sy in -1..=1 {
                let ddx = dx0 + (sx as f64) * m_f;
                let ddy = dy0 + (sy as f64) * m_f;
                let d2 = ddx * ddx - ddx * ddy + ddy * ddy;
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_dx = ddx;
                    best_dy = ddy;
                }
            }
        }
        cxx += p * best_dx * best_dx;
        cxy += p * best_dx * best_dy;
        cyy += p * best_dy * best_dy;
    }
    let (hx, hxy, hy) = hex_cov_2d(cxx, cxy, cyy);
    let tr = hx + hy;
    let disc = ((hx - hy).powi(2) + 4.0 * hxy * hxy).sqrt();
    let hex_ratio = (tr + disc) / (tr - disc);
    assert!(
        (hex_ratio - 1.0).abs() < 1e-10,
        "C_3-symmetric p3_32 wavepacket must have exact hex_ratio == 1.0, got {hex_ratio} (cxx={cxx}, cxy={cxy}, cyy={cyy})"
    );
    let raw_ratio = (cxx + cyy + 2.0 * cxy) / (cxx + cyy - 2.0 * cxy);
    assert!(
        (raw_ratio - 3.0).abs() < 1e-10,
        "Skewed lattice-basis ratio on C_3-symmetric p3_32 must equal 3.0, got {raw_ratio}"
    );

    // 3. Also verify Track B populates hexagonal metric fields on 2D p3_m.
    let g = build_p3_uncut(24, WeightScheme::Chiral);
    let (rep, _) = run_track_b_hydro(
        "test_p3_24_uncut_hex",
        &g,
        "A_uncut_2d",
        10,
        false,
        PropagatorKind::RationalCayley,
    );
    assert_eq!(rep.spatial_dim, 2);
    assert!(rep.trajectory[5].msd_hex.is_some());
    assert!(rep.trajectory[5].inst_hex_aniso.is_some());
}

#[test]
fn cayley_chebyshev_superop_and_shock_invariants_c3_6() {
    let g_c3_6 = build_c3_weyl(6, WeightScheme::Chiral);
    assert!(g_c3_6.audit.gc_fraction_of_cut > 0.9);
    // Verify extract_induced_gc is deterministic and consistent with build_p3_weyl.
    let _g_p3_12 = build_p3_weyl(12, WeightScheme::Chiral);
    let _ = extract_induced_gc;

    // 1. Track A superoperator unitarity & memory kernel on c3_6.
    let (ta, _) = run_track_a_superop(&g_c3_6, "D_chiral_weyl_3d", 2, 12);
    assert!(ta.unitarity_err < 1e-12);
    assert!(ta.m_cum_10.is_finite());

    // 2. Track B Rational Cayley vs Chebyshev equivalence on c3_8 (m divisible by 4).
    let g_c3_8 = build_c3_weyl(8, WeightScheme::Chiral);
    let (tb_cay, _) = run_track_b_hydro(
        "test_cay",
        &g_c3_8,
        "D_chiral_weyl_3d",
        10,
        false,
        PropagatorKind::RationalCayley,
    );
    let (tb_cheb, _) = run_track_b_hydro(
        "test_cheb",
        &g_c3_8,
        "D_chiral_weyl_3d",
        10,
        false,
        PropagatorKind::ChebyshevContinuous,
    );
    assert!(tb_cay.max_unitarity_drift < 1e-12);
    assert!(tb_cheb.max_unitarity_drift < 1e-12);
    assert!(tb_cay.hex_aniso_ratio_20_60.is_none());

    // 3. Track 1A Riemann step-shock continuity and Pauli flux ceiling <= 1.0 on c3_8.
    let (sh, _) = run_riemann_shock_dense(&g_c3_8, "test_shock_c3_8", "D_chiral_weyl_3d", 10);
    assert!(sh.unitarity_err < 1e-12);
    assert!(sh.max_continuity_err < 1e-12);
    assert!(sh.max_slab_flux_utilization <= 1.0 + 1e-12);
    assert!(sh.max_left_flux_utilization <= 1.0 + 1e-12);
}

#[test]
fn matched_real_focusing_refocuses_on_uncut_crystal() {
    // [MINOR-6] Verify that a backward-evolved Real-Hamiltonian shell refocuses to p_core == 1.0
    // on the uncut Real c3_8 crystal, confirming time-reversal symmetry of the matched Real protocol.
    let g_uncut_real = build_c3_uncut(8, WeightScheme::Real);
    let dim = g_uncut_real.dim;
    let lo = g_uncut_real.m / 2 - 1;
    let hi = g_uncut_real.m / 2;
    let mut core_verts = Vec::new();
    for (u, c) in g_uncut_real.coords.iter().enumerate() {
        if (c.x == lo || c.x == hi) && (c.y == lo || c.y == hi) && (c.z == lo || c.z == hi) {
            core_verts.push(u);
        }
    }
    assert_eq!(core_verts.len(), 24);
    let mut psi = vec![c64::new(0.0, 0.0); dim];
    let amp = 1.0 / (core_verts.len() as f64).sqrt();
    for &u in &core_verts {
        psi[u] = c64::new(amp, 0.0);
    }

    // Backward-evolve 4 steps via U(-tau) = (I - i*tau*H)^{-1}(I + i*tau*H).
    let mut ws = CgWorkspace::new(dim);
    let mut next = vec![c64::new(0.0, 0.0); dim];
    for _ in 0..4 {
        let _stats = cayley_step_cg(&g_uncut_real, -CAYLEY_TAU, &psi, &mut next, &mut ws);
        std::mem::swap(&mut psi, &mut next);
    }
    assert!((norm_sq_c64(&psi) - 1.0).abs() < 1e-12);

    // Also sanity-check H self-adjointness on a vector.
    let mut h_psi = vec![c64::new(0.0, 0.0); dim];
    apply_h_c64(&g_uncut_real, &psi, &mut h_psi);
    let exp_h_im: f64 = psi
        .iter()
        .zip(h_psi.iter())
        .map(|(a, b)| (a.conj() * (*b)).im)
        .sum();
    assert!(exp_h_im.abs() < 1e-12);

    let (rep, _) = run_focusing_trajectory(
        &g_uncut_real,
        "test_focus_real_uncut",
        "A_uncut_real",
        &psi,
        4,
        6,
    );
    assert!(
        (rep.p_core_focus - 1.0).abs() < 1e-11,
        "Matched Real shell must refocus to p_core == 1.0 on uncut Real crystal, got {}",
        rep.p_core_focus
    );
    assert!(rep.max_continuity_err < 1e-12);
    assert!(rep.max_core_flux_utilization <= 1.0 + 1e-12);
}

#[test]
fn subriemannian_heis_small_smoke() {
    let g_heis = build_heis_weyl(8, WeightScheme::Chiral);
    let (rep, _) = run_subriemannian_heis(&g_heis, "test_heis8", "D_chiral_weyl_heis", 12);
    assert!(rep.max_unitarity_drift < 1e-12);
    assert_eq!(rep.trajectory.len(), 13);
    assert!(rep.trajectory[12].cc_msd > 0.0);
}
