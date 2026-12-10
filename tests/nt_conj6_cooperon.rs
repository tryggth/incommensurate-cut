use std::f64::consts::PI;

use incommensurate_cut_experiment::nt_carry::cooperon::{
    build_character_cut_graph, compute_cech_flux_direct_from_mat, compute_subset_sparse_schur,
    consume_and_sort_evd, cyclic_qr_star_minus_nqr_direct, evaluate_residue_band_eth_fast,
    mod5_qr_star_minus_nqr_contrast, CharSpec, PrimesMode, COOPERON_E0, COOPERON_ETA,
};
use incommensurate_cut_experiment::nt_carry::parity::gcd_usize;
use incommensurate_cut_experiment::nt_carry::round2::build_s3_4fold_cover;
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::part3_eth::eth::{
    analyze_eth_observable, normalize_real_obs, project_real_diag_to_eig, EigenDecomposition,
};

#[test]
fn test_primitive_roots_and_character_multiplicativity() {
    for &q in &[5u32, 13u32, 17u32] {
        let (_, dlog) = CharSpec::dlog_table(q);
        assert_eq!(dlog[1], 0, "dlog(1) must be 0 mod {q}");
    }

    let specs = [
        CharSpec::Principal(1),
        CharSpec::Quadratic(4),
        CharSpec::Principal(5),
        CharSpec::Quadratic(5),
        CharSpec::Quartic(5, false),
        CharSpec::Quartic(5, true),
        CharSpec::Quadratic(13),
        CharSpec::Quartic(13, false),
        CharSpec::Quadratic(17),
        CharSpec::Quartic(17, false),
    ];

    for spec in specs {
        let q = spec.modulus();
        let bound = if q == 1 { 12 } else { q * 2 };
        for a in 1..=bound {
            for b in 1..=bound {
                let (ar, ai) = spec.eval_zi(a);
                let (br, bi) = spec.eval_zi(b);
                let (pr, pi) = spec.eval_zi(a * b);
                let mul_re = (ar as i32) * (br as i32) - (ai as i32) * (bi as i32);
                let mul_im = (ar as i32) * (bi as i32) + (ai as i32) * (br as i32);
                assert_eq!(
                    (pr as i32, pi as i32),
                    (mul_re, mul_im),
                    "Multiplicativity failed for {:?} on ({a}, {b})",
                    spec
                );
            }
        }
    }
}

#[test]
fn test_conjugate_isospectrality_t0_and_splitting_t2() {
    let m = 256usize;
    let n = 2 * m;

    for &q in &[5u32, 13u32, 17u32] {
        // t = 0: H_eff(chi_4, 0) and H_eff(chi_4bar, 0) must be exact transposes -> isospectral.
        let g0_a = build_character_cut_graph(
            m,
            n,
            PrimesMode::EratosthenesSqrtN,
            CharSpec::Quartic(q, false),
            0.0,
        );
        let g0_b = build_character_cut_graph(
            m,
            n,
            PrimesMode::EratosthenesSqrtN,
            CharSpec::Quartic(q, true),
            0.0,
        );
        let s0_a = compute_sparse_schur(&g0_a, COOPERON_E0, true);
        let s0_b = compute_sparse_schur(&g0_b, COOPERON_E0, true);
        let e0_a = consume_and_sort_evd(s0_a.h_eff.unwrap(), false);
        let e0_b = consume_and_sort_evd(s0_b.h_eff.unwrap(), false);
        let max_diff_0 = e0_a
            .evals()
            .iter()
            .zip(e0_b.evals().iter())
            .map(|(&x, &y)| (x - y).abs())
            .fold(0.0f64, f64::max);
        assert!(
            max_diff_0 < 1e-13,
            "Expected exact conjugate isospectrality at t=0 for q={q}, got {max_diff_0:.3e}"
        );

        // t = 2.0: non-zero splitting due to p^{-i t} breaking transpose duality.
        let g2_a = build_character_cut_graph(
            m,
            n,
            PrimesMode::EratosthenesSqrtN,
            CharSpec::Quartic(q, false),
            2.0,
        );
        let g2_b = build_character_cut_graph(
            m,
            n,
            PrimesMode::EratosthenesSqrtN,
            CharSpec::Quartic(q, true),
            2.0,
        );
        let s2_a = compute_sparse_schur(&g2_a, COOPERON_E0, true);
        let s2_b = compute_sparse_schur(&g2_b, COOPERON_E0, true);
        let e2_a = consume_and_sort_evd(s2_a.h_eff.unwrap(), false);
        let e2_b = consume_and_sort_evd(s2_b.h_eff.unwrap(), false);
        let max_diff_2 = e2_a
            .evals()
            .iter()
            .zip(e2_b.evals().iter())
            .map(|(&x, &y)| (x - y).abs())
            .fold(0.0f64, f64::max);
        assert!(
            max_diff_2 > 1e-3,
            "Expected conjugate splitting > 1e-3 at t=2.0 for q={q}, got {max_diff_2:.3e}"
        );
    }
}

#[test]
fn test_real_char_zero_cech_flux_vs_quartic_nonzero() {
    let m = 256usize;
    let n = 2 * m;
    let patches = build_s3_4fold_cover(m);

    let real_chars = [
        CharSpec::Principal(1),
        CharSpec::Quadratic(4),
        CharSpec::Principal(5),
        CharSpec::Quadratic(5),
        CharSpec::Quadratic(13),
        CharSpec::Quadratic(17),
    ];
    for spec in real_chars {
        let g = build_character_cut_graph(m, n, PrimesMode::EratosthenesSqrtN, spec, 0.0);
        let s = compute_sparse_schur(&g, COOPERON_E0, true);
        let h_eff = s.h_eff.unwrap();
        let (_, phi_norm_2, _, _, _) =
            compute_cech_flux_direct_from_mat(h_eff.as_ref(), COOPERON_E0, COOPERON_ETA, &patches);
        assert!(
            phi_norm_2 < 1e-14,
            "Real character {} at t=0 must have ||Phi||_2 < 1e-14, got {phi_norm_2:.3e}",
            spec.label()
        );
    }

    let quartic_chars = [
        CharSpec::Quartic(5, false),
        CharSpec::Quartic(13, false),
        CharSpec::Quartic(17, false),
    ];
    for spec in quartic_chars {
        let g = build_character_cut_graph(m, n, PrimesMode::EratosthenesSqrtN, spec, 0.0);
        let s = compute_sparse_schur(&g, COOPERON_E0, true);
        let h_eff = s.h_eff.unwrap();
        let (_, phi_norm_2, _, _, _) =
            compute_cech_flux_direct_from_mat(h_eff.as_ref(), COOPERON_E0, COOPERON_ETA, &patches);
        assert!(
            phi_norm_2 > 1e-5,
            "Quartic character {} at t=0 must have non-zero ||Phi||_2 > 1e-5, got {phi_norm_2:.3e}",
            spec.label()
        );
    }
}

#[test]
fn test_qr_star_minus_nqr_fourier_identity() {
    for &q in &[5u32, 13u32, 17u32] {
        let phi_q = (q - 1) as usize;
        let obs: Vec<f64> = (0..phi_q)
            .map(|k| {
                let th = 2.0 * PI * (k as f64) / (phi_q as f64);
                1.25 + 0.37 * th.cos() + 0.11 * (2.0 * th).cos()
            })
            .collect();
        let (lhs, rhs) = cyclic_qr_star_minus_nqr_direct(q, &obs);
        assert!(
            (lhs - rhs).abs() < 1e-14,
            "Fourier QR*-NQR identity failed for q={q}: lhs={lhs:.16}, rhs={rhs:.16}"
        );
        if q == 5 {
            let obs4 = [obs[0], obs[1], obs[2], obs[3]];
            let c5 = mod5_qr_star_minus_nqr_contrast(obs4);
            assert!(
                (c5 - lhs).abs() < 1e-14,
                "mod-5 shortcut failed: c5={c5:.16}, lhs={lhs:.16}"
            );
        }
    }
}

#[test]
fn test_hard_progression_cut_zero_additive_edges() {
    let m = 256usize;
    let n = 2 * m;
    let g = build_character_cut_graph(
        m,
        n,
        PrimesMode::EratosthenesSqrtN,
        CharSpec::Quartic(5, false),
        0.0,
    );

    for &q in &[2usize, 3, 4, 5, 8, 12, 16] {
        for a in 1..q {
            if gcd_usize(a, q) != 1 {
                continue;
            }
            let slice_nodes: Vec<usize> = (0..m).filter(|&u| (u + 1) % q == a).collect();
            let res = compute_subset_sparse_schur(&g, &slice_nodes, COOPERON_E0, 32);
            assert_eq!(
                res.h_ss_add_edge_count, 0,
                "Expected 0 additive edges in progression ({a} mod {q}), got {}",
                res.h_ss_add_edge_count
            );
            assert!(res.solver_rel_residual < 1e-11);
        }
    }
}

#[test]
fn test_fast_band_sigma_eth_matches_reference() {
    let m = 256usize;
    let n = 2 * m;
    let g = build_character_cut_graph(
        m,
        n,
        PrimesMode::EratosthenesSqrtN,
        CharSpec::Quartic(5, false),
        0.0,
    );
    let schur = compute_sparse_schur(&g, COOPERON_E0, true);
    let evd = consume_and_sort_evd(schur.h_eff.unwrap(), false);

    let subset: Vec<usize> = (0..m).filter(|&u| (u + 1) % 5 == 1).collect();
    let o_raw: Vec<f64> = (0..m)
        .map(|u| if (u + 1) % 5 == 1 { 1.0 } else { 0.0 })
        .collect();
    let o_norm = normalize_real_obs(&o_raw);
    let o_eig = project_real_diag_to_eig(&evd, &o_norm);
    let ref_rep = analyze_eth_observable("p_5_1", &o_eig, evd.phis());

    let (vecs, phis) = match &evd {
        EigenDecomposition::Complex { vecs, phis, .. } => (vecs.as_ref(), phis),
        _ => unreachable!(),
    };
    let fast = evaluate_residue_band_eth_fast(vecs, phis, &subset);

    assert_eq!(fast.n_pairs_th_025, ref_rep.n_pairs_th_025);
    assert!(
        (fast.sigma_eth_025 - ref_rep.sigma_eth_025).abs() < 1e-13,
        "Sigma_ETH mismatch: fast={}, ref={}",
        fast.sigma_eth_025,
        ref_rep.sigma_eth_025
    );
    let f_eth_ref = ((m + 1) as f64) * ref_rep.sigma_diag_sq;
    assert!(
        (fast.f_eth - f_eth_ref).abs() < 1e-13,
        "F_ETH mismatch: fast={}, ref={}",
        fast.f_eth,
        f_eth_ref
    );
}

#[test]
fn test_subset_sparse_schur_matches_standard_schur() {
    let m = 128usize;
    let n = 2 * m;
    let g = build_character_cut_graph(
        m,
        n,
        PrimesMode::EratosthenesSqrtN,
        CharSpec::Quartic(5, false),
        0.0,
    );
    let std_schur = compute_sparse_schur(&g, COOPERON_E0, true);
    let std_heff = std_schur.h_eff.unwrap();
    let all_r: Vec<usize> = (0..m).collect();
    let sub_schur = compute_subset_sparse_schur(&g, &all_r, COOPERON_E0, 32);

    let mut diff_sq = 0.0f64;
    for j in 0..m {
        for i in 0..m {
            let d = sub_schur.h_eff[(i, j)] - std_heff[(i, j)];
            diff_sq += d.re * d.re + d.im * d.im;
        }
    }
    assert!(
        diff_sq.sqrt() < 1e-12,
        "Subset Schur q=1 diverged from standard Schur: frob_diff={:.3e}",
        diff_sq.sqrt()
    );
}
