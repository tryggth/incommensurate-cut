use std::f64::consts::PI;

use incommensurate_cut_experiment::core::group::WeightScheme;
use incommensurate_cut_experiment::part2_hydro::weyl::{build_c3_uncut, build_c3_weyl};
use incommensurate_cut_experiment::part3_eth::eth::{
    analyze_eth_observable, build_cell_fourier_diag_from_graph,
    build_normalized_cosine_obs_from_graph, build_psl_cut_gc, compute_verified_evd,
    normalize_real_obs, project_complex_diag_intensity_sq, project_real_diag_to_eig,
    DEGEN_PHI_TOL, DIAG_WINDOW_W,
};
use incommensurate_cut_experiment::part3_eth::kubo::{
    analyze_kubo_mode, compute_s_eig_trajectory, poisson_density_bin_avg, poisson_kernel,
};

#[test]
fn lean_witness_poisson_lorentzian_kernel_identity() {
    // Matches Lean `PoissonKuboKernel.lean`:
    // sum_{n in Z} r^|n| cos(n * phi) == (1 - r^2) / (1 - 2*r*cos(phi) + r^2)
    // and bin-averaged density integrates to 1/2 over [0, pi].
    for &gamma in &[0.05f64, 0.25, 0.8] {
        let r = (-gamma).exp();
        for &phi in &[0.0, 0.17, 1.0, 2.3, PI] {
            let mut series = 1.0f64;
            let mut rk = 1.0f64;
            for k in 1..2000 {
                rk *= r;
                series += 2.0 * rk * ((k as f64) * phi).cos();
                if rk < 1e-16 {
                    break;
                }
            }
            let exact = poisson_kernel(r, phi);
            assert!(
                (series - exact).abs() < 1e-12 * exact.max(1.0),
                "Poisson kernel identity mismatch at gamma={gamma}, phi={phi}: {series} vs {exact}"
            );
        }

        // Exact integral over [0, pi] of (1/(2*pi)) * P_r(phi) dphi == 1/2.
        let n_bins = 60usize;
        let dw = PI / (n_bins as f64);
        let total: f64 = (0..n_bins)
            .map(|b| poisson_density_bin_avg(r, (b as f64) * dw, ((b + 1) as f64) * dw) * dw)
            .sum();
        assert!(
            (total - 0.5).abs() < 1e-12,
            "Poisson density integral over [0, pi] must equal 0.5, got {total}"
        );
    }
}

#[test]
fn lean_witness_degenerate_mazur_bound_and_eth_invariants() {
    // Uncut c3_6 has exact translational symmetries (massive degenerate eigenspaces),
    // testing the degenerate Mazur bound upgraded in Lean `MazurBound.lean`:
    //   M_inf(O) = (1/M) * sum_{|phi_a - phi_b| < tol} |O_{ab}|^2 >= |Tr(Q^H O)|^2 / (M * Tr(Q^H Q))
    // Here take Q = H (exact commuting charge U H = H U).
    let g_uncut = build_c3_uncut(6, WeightScheme::Chiral);
    let evd = compute_verified_evd(&g_uncut);
    assert!(evd.recon_res() < 1e-11 && evd.ortho_err() < 1e-11);

    let (o_diag, _) = build_normalized_cosine_obs_from_graph(&g_uncut, 2, [1, 0, 0]);
    let o_eig = project_real_diag_to_eig(&evd, &o_diag);
    let rep_uncut = analyze_eth_observable("O_q100", &o_eig, evd.phis());

    // Exact Parseval conservation: (1/M) sum_{a,b} |O_{ab}|^2 == 1.0 (since O is unit-variance normalized).
    let dim = evd.dim();
    let mut sum_all = 0.0f64;
    let mut sum_degen = 0.0f64;
    let phis = evd.phis();
    for a in 0..dim {
        for b in 0..dim {
            let sq = o_eig.abs_sq(a, b);
            sum_all += sq;
            if (phis[a] - phis[b]).abs() < DEGEN_PHI_TOL {
                sum_degen += sq;
            }
        }
    }
    assert!((sum_all / (dim as f64) - 1.0).abs() < 1e-11);
    assert!((sum_degen / (dim as f64) - rep_uncut.m_inf_o).abs() < 1e-11);
    assert!(
        rep_uncut.m_inf_o >= rep_uncut.m_diag_o - 1e-14,
        "Degenerate Mazur memory M_inf must bound M_diag from above"
    );

    // Test ETH & Kubo pipeline + unbiased running variance relation on c3_6 Chiral Weyl cut.
    let g_weyl = build_c3_weyl(6, WeightScheme::Chiral);
    let evd_w = compute_verified_evd(&g_weyl);
    let (ow_diag, _) = build_normalized_cosine_obs_from_graph(&g_weyl, 2, [1, 0, 0]);
    let ow_eig = project_real_diag_to_eig(&evd_w, &ow_diag);
    let rep_w = analyze_eth_observable("O_q100", &ow_eig, evd_w.phis());
    let rep_w2 = analyze_eth_observable("O_q100", &ow_eig, evd_w.phis());
    assert_eq!(rep_w.sigma_diag_sq, rep_w2.sigma_diag_sq);
    assert_eq!(rep_w.sigma_eth_025, rep_w2.sigma_eth_025);

    // Exact unbiased Bessel factor: (2*w + 1) / (2*w) == 31 / 30.
    let expected_factor = ((2 * DIAG_WINDOW_W + 1) as f64) / ((2 * DIAG_WINDOW_W) as f64);
    assert!(
        (rep_w.sigma_diag_sq_unbiased / rep_w.sigma_diag_sq - expected_factor).abs() < 1e-12,
        "Unbiased running-window variance must scale by exactly (2w+1)/(2w)"
    );
    assert!(rep_w.sigma_eth_025_se_jack.is_finite() && rep_w.sigma_eth_025_se_jack > 0.0);

    // Verify Kubo mode spectral density & Parseval sum rule.
    let (f_diag, q_cont_sq, q_eff_sq) = build_cell_fourier_diag_from_graph(&g_weyl, 2, [1, 0, 0]);
    let p_mat = project_complex_diag_intensity_sq(&evd_w, &f_diag);
    let s_traj = compute_s_eig_trajectory(&p_mat, evd_w.phis(), 5);
    assert!((s_traj[0] - 1.0).abs() < 1e-11);
    let km = analyze_kubo_mode(
        &p_mat,
        evd_w.phis(),
        &f_diag,
        "q_100",
        [1, 0, 0],
        q_cont_sq,
        q_eff_sq,
        None,
        false,
    );
    assert!(km.gamma_eth > 0.0 && km.d_eth_eff > 0.0);
}

#[test]
fn psl13_borel_vs_incommensurate_eth_contrast() {
    // Commensurate Borel cut retains high Mazur memory on coset observable,
    // whereas incommensurate cut shatters it cleanly.
    let (g_borel, rhos_b, _) = build_psl_cut_gc(13, true, WeightScheme::Chiral);
    let evd_b = compute_verified_evd(&g_borel);
    let raw_b: Vec<f64> = rhos_b.iter().map(|&r| if r % 2 == 0 { 1.0 } else { -1.0 }).collect();
    let o_b = project_real_diag_to_eig(&evd_b, &normalize_real_obs(&raw_b));
    let rep_b = analyze_eth_observable("O_coset_sign", &o_b, evd_b.phis());

    let (g_inc, rhos_i, _) = build_psl_cut_gc(13, false, WeightScheme::Chiral);
    let evd_i = compute_verified_evd(&g_inc);
    let raw_i: Vec<f64> = rhos_i.iter().map(|&r| if r % 2 == 0 { 1.0 } else { -1.0 }).collect();
    let o_i = project_real_diag_to_eig(&evd_i, &normalize_real_obs(&raw_i));
    let rep_i = analyze_eth_observable("O_coset_sign", &o_i, evd_i.phis());

    assert!(
        rep_b.m_inf_o > 2.0 * rep_i.m_inf_o,
        "Borel cut must retain >2x higher Mazur memory than incommensurate cut: {} vs {}",
        rep_b.m_inf_o,
        rep_i.m_inf_o
    );
    assert!(
        rep_b.r4_off > 3.0 * rep_i.r4_off && (rep_i.r4_off - 2.0).abs() < 0.25,
        "Borel cut must break Gaussian off-diagonal ETH (R4={}) while Inc matches GUE (R4={})",
        rep_b.r4_off,
        rep_i.r4_off
    );
    assert!(
        rep_b.ks_exp > 5.0 * rep_i.ks_exp,
        "Borel cut must exhibit >5x larger KS_exp deviation than Inc: {} vs {}",
        rep_b.ks_exp,
        rep_i.ks_exp
    );
}
