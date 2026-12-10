use faer::{c64, Mat};
use incommensurate_cut_experiment::nt_carry::graphs::{build_smooth_graph, NtGraph, SmoothOrdMode};
use incommensurate_cut_experiment::nt_carry::parity::{
    build_chowla_dial_graph, build_divisibility_cover_8primes,
    build_divisibility_cover_shifted_8primes, build_eratosthenes_sqrtn, build_s3_crt_hi_cover,
    build_s3_mod60_cover, build_weighted_patch_matrix, compute_selberg_sieve,
    evaluate_weighted_cech_cluster, evaluate_weighted_cech_cluster_fast,
    exact_divisibility_nerve_reduced_euler, l2_norm, lcm_usize, mertens_sum, omega_for_graph,
    reference_triple_pair_cluster_flux, vertex_weights_for_kind, ArithSieve, DeciderResolvent,
    PrecomputedResolvent, WeightingKind,
};
use incommensurate_cut_experiment::nt_carry::round2::build_s3_4fold_cover;
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{HodgeEngine, SimplicialNerve};

fn assemble_full_h_rr(graph: &NtGraph) -> Mat<c64> {
    let m = graph.m_interior;
    let mut h_rr = Mat::<c64>::zeros(m, m);
    for u in 0..m {
        for &(v, w) in &graph.adj[u] {
            if v < m {
                h_rr[(u, v)] = w;
            }
        }
    }
    h_rr
}

fn direct_weighted_cech_flux(g_pv: &Mat<c64>, p_mat: &Mat<f64>, s2: &[[usize; 3]]) -> Vec<f64> {
    let dim = g_pv.nrows();
    s2.iter()
        .map(|&[a, b, c]| {
            let mut acc = c64::new(0.0, 0.0);
            for u in 0..dim {
                let pa = p_mat[(u, a)];
                if pa == 0.0 {
                    continue;
                }
                for w in 0..dim {
                    let pc = p_mat[(w, c)];
                    if pc == 0.0 {
                        continue;
                    }
                    let g_uw = g_pv[(u, w)];
                    for v in 0..dim {
                        let pb = p_mat[(v, b)];
                        if pb == 0.0 {
                            continue;
                        }
                        acc += c64::new(pa * pc * pb, 0.0) * g_uw * g_pv[(w, v)] * g_pv[(v, u)];
                    }
                }
            }
            acc.im
        })
        .collect()
}

#[test]
fn test_pair_cluster_closed_form_matches_triple_sum_m48() {
    let m = 48usize;
    let graph = build_eratosthenes_sqrtn(m);
    let schur = compute_sparse_schur(&graph, 0.5, true);
    let h_eff = schur.h_eff.as_ref().expect("h_eff requested");
    let res = PrecomputedResolvent::from_dense_c64(h_eff.as_ref(), 0.5, 0.125);

    let (evd, a_weights, g_pv) = match &res {
        PrecomputedResolvent::Complex {
            evd,
            a_weights,
            g_pv,
            ..
        } => (evd, a_weights, g_pv),
        PrecomputedResolvent::Real { .. } => panic!("Expected complex H_eff on F_Eratosthenes"),
    };

    let sieve = ArithSieve::new(m);
    let selberg = compute_selberg_sieve(m, &sieve);
    let (w_unif, _) = vertex_weights_for_kind(WeightingKind::Uniform, m, &sieve, &selberg);
    let (w_sel, _) = vertex_weights_for_kind(WeightingKind::SelbergSieve, m, &sieve, &selberg);

    let covers = vec![
        ("S3_mod60", build_s3_mod60_cover(m)),
        ("R_div", build_divisibility_cover_8primes(m)),
    ];

    for (cov_name, patches) in covers {
        let nerve = SimplicialNerve::from_patches(m, &patches);
        let engine = HodgeEngine::new(nerve);

        let configs: Vec<(&str, &[f64], bool)> = if cov_name == "S3_mod60" {
            vec![
                ("raw_unif", &w_unif, false),
                ("bal_sel", &w_sel, true),
            ]
        } else {
            vec![
                ("raw_unif", &w_unif, false),
                ("bal_unif", &w_unif, true),
            ]
        };

        for (cfg_name, weights, balanced) in configs {
            let (p_mat, _, _) =
                build_weighted_patch_matrix(m, &patches, weights, balanced, false);
            let eval = evaluate_weighted_cech_cluster(&res, &engine, &p_mat);
            let phi2_ref =
                reference_triple_pair_cluster_flux(evd, a_weights, &p_mat, &engine.nerve.s2);
            let phi_ref = direct_weighted_cech_flux(g_pv, &p_mat, &engine.nerve.s2);

            let max_phi2_err = eval
                .phi2
                .iter()
                .zip(phi2_ref.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f64, f64::max);
            assert!(
                max_phi2_err < 1e-13,
                "Phi^(2) mismatch on {cov_name}/{cfg_name}: max_err={max_phi2_err:.3e}"
            );

            let max_phi_err = eval
                .phi
                .iter()
                .zip(phi_ref.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f64, f64::max);
            assert!(
                max_phi_err < 1e-13,
                "Phi mismatch on {cov_name}/{cfg_name}: max_err={max_phi_err:.3e}"
            );
        }
    }
}

#[test]
fn test_rank_two_det4_and_balanced_cure() {
    let dim = 24usize;
    let inv_sqrt_d = 1.0 / (dim as f64).sqrt();
    let u_vec: Vec<c64> = vec![c64::new(inv_sqrt_d, 0.0); dim];
    let v_vec: Vec<c64> = (0..dim)
        .map(|k| {
            let th = std::f64::consts::TAU * (k as f64) / (dim as f64) + 0.17 * ((k * k) as f64);
            c64::new(inv_sqrt_d * th.cos(), inv_sqrt_d * th.sin())
        })
        .collect();

    let a1 = 1.7f64;
    let a2 = -0.9f64;
    let mut g2 = Mat::<c64>::zeros(dim, dim);
    for i in 0..dim {
        for j in 0..dim {
            g2[(i, j)] = c64::new(a1, 0.0) * u_vec[i] * u_vec[j].conj()
                + c64::new(a2, 0.0) * v_vec[i] * v_vec[j].conj();
        }
    }

    // Non-uniform overlapping 4-patch cover sharing vertices {0, 1} so [0,1,2,3] is a 3-simplex,
    // with sizes |R_0|=4, |R_1|=6, |R_2|=8, |R_3|=10.
    let patches = vec![
        vec![0, 1, 2, 3],
        vec![0, 1, 4, 5, 6, 7],
        vec![0, 1, 8, 9, 10, 11, 12, 13],
        vec![0, 1, 14, 15, 16, 17, 18, 19, 20, 21],
    ];
    let nerve = SimplicialNerve::from_patches(dim, &patches);
    assert_eq!(nerve.s2.len(), 4);
    assert_eq!(nerve.s3.len(), 1);
    let engine = HodgeEngine::new(nerve);

    let weights = vec![1.0f64; dim];
    let (p_raw, _, _) = build_weighted_patch_matrix(dim, &patches, &weights, false, false);
    let (p_bal, _, _) = build_weighted_patch_matrix(dim, &patches, &weights, true, false);

    let phi_raw = direct_weighted_cech_flux(&g2, &p_raw, &engine.nerve.s2);
    let d2_raw = engine.apply_d2(&phi_raw)[0];

    let phi_bal = direct_weighted_cech_flux(&g2, &p_bal, &engine.nerve.s2);
    let d2_bal = engine.apply_d2(&phi_bal)[0];

    // Exact 4x4 determinant det([[1,1,1,1], [mu_0..3], [x_0..3], [y_0..3]]).
    let mut mu = [0.0f64; 4];
    let mut xv = [0.0f64; 4];
    let mut yv = [0.0f64; 4];
    for t in 0..4 {
        let mut alpha = 0.0f64;
        let mut beta = 0.0f64;
        let mut uv_cross = c64::new(0.0, 0.0);
        for &k in &patches[t] {
            let pk = p_raw[(k, t)];
            alpha += pk * (u_vec[k].re * u_vec[k].re + u_vec[k].im * u_vec[k].im);
            beta += pk * (v_vec[k].re * v_vec[k].re + v_vec[k].im * v_vec[k].im);
            uv_cross += u_vec[k].conj() * c64::new(pk, 0.0) * v_vec[k];
        }
        mu[t] = a1 * a1 * a2 * alpha - a1 * a2 * a2 * beta;
        xv[t] = uv_cross.re;
        yv[t] = uv_cross.im;
    }
    let det3 = |m0: [f64; 3], m1: [f64; 3], m2: [f64; 3]| -> f64 {
        m0[0] * (m1[1] * m2[2] - m1[2] * m2[1])
            - m0[1] * (m1[0] * m2[2] - m1[2] * m2[0])
            + m0[2] * (m1[0] * m2[1] - m1[1] * m2[0])
    };
    let det4 = det3(
        [mu[1], mu[2], mu[3]],
        [xv[1], xv[2], xv[3]],
        [yv[1], yv[2], yv[3]],
    ) - det3(
        [mu[0], mu[2], mu[3]],
        [xv[0], xv[2], xv[3]],
        [yv[0], yv[2], yv[3]],
    ) + det3(
        [mu[0], mu[1], mu[3]],
        [xv[0], xv[1], xv[3]],
        [yv[0], yv[1], yv[3]],
    ) - det3(
        [mu[0], mu[1], mu[2]],
        [xv[0], xv[1], xv[2]],
        [yv[0], yv[1], yv[2]],
    );

    assert!(d2_raw.abs() > 1e-4, "Expected nonzero raw leak, got {d2_raw}");
    assert!(
        (d2_raw - det4).abs() < 1e-13,
        "4x4 determinant mismatch: d2_raw={d2_raw}, det4={det4}"
    );
    assert!(
        d2_bal.abs() < 1e-14,
        "Balanced d2_phi should vanish: got {d2_bal:.3e}"
    );
}

#[test]
fn test_pure_mult_gauge_flux_zero() {
    let m = 64usize;
    let graph = build_smooth_graph("A_PureMult_S3", &[2, 3, 5], m, SmoothOrdMode::None);
    let schur = compute_sparse_schur(&graph, 0.5, true);
    let h_eff = schur.h_eff.as_ref().unwrap();
    let res = PrecomputedResolvent::from_dense_c64(h_eff.as_ref(), 0.5, 0.125);
    let patches = build_s3_4fold_cover(m);
    let nerve = SimplicialNerve::from_patches(m, &patches);
    let engine = HodgeEngine::new(nerve);
    let weights = vec![1.0f64; m];
    let (p_mat, _, _) = build_weighted_patch_matrix(m, &patches, &weights, true, false);
    let eval = evaluate_weighted_cech_cluster(&res, &engine, &p_mat);
    assert!(
        l2_norm(&eval.phi) < 1e-14,
        "PureMult flux must vanish by Abelian gauge reduction, got {:.3e}",
        l2_norm(&eval.phi)
    );
    assert!(l2_norm(&eval.d2_phi) < 1e-14);
}

#[test]
fn test_bipartite_pv_zero_and_parity_twin_blindness() {
    let m = 48usize;
    let base = build_eratosthenes_sqrtn(m);
    let omega = omega_for_graph(&base);
    let g_zero = build_chowla_dial_graph(&base, &omega, 0.0);

    let h_minus = assemble_full_h_rr(&g_zero);
    let h_full = assemble_full_h_rr(&base);

    let res_minus = PrecomputedResolvent::from_dense_c64(h_minus.as_ref(), 0.0, 0.125);
    let patches = build_s3_4fold_cover(m);
    let nerve = SimplicialNerve::from_patches(m, &patches);
    let engine = HodgeEngine::new(nerve);
    let weights = vec![1.0f64; m];
    let (p_mat, _, _) = build_weighted_patch_matrix(m, &patches, &weights, true, false);

    let eval_minus = evaluate_weighted_cech_cluster(&res_minus, &engine, &p_mat);
    assert!(
        l2_norm(&eval_minus.phi) < 1e-14,
        "Bipartite E0=0 PV flux must vanish, got {:.3e}",
        l2_norm(&eval_minus.phi)
    );

    // Parity twin H' = -Gamma H Gamma => G_eta(0; H') = -Gamma G_eta(0; H) Gamma.
    let mut h_twin = Mat::<c64>::zeros(m, m);
    for i in 0..m {
        let si = if omega[i] % 2 == 0 { 1.0 } else { -1.0 };
        for j in 0..m {
            let sj = if omega[j] % 2 == 0 { 1.0 } else { -1.0 };
            h_twin[(i, j)] = c64::new(-si * sj, 0.0) * h_full[(i, j)];
        }
    }

    let res_full = PrecomputedResolvent::from_dense_c64(h_full.as_ref(), 0.0, 0.125);
    let res_twin = PrecomputedResolvent::from_dense_c64(h_twin.as_ref(), 0.0, 0.125);
    let eval_full = evaluate_weighted_cech_cluster(&res_full, &engine, &p_mat);
    let eval_twin = evaluate_weighted_cech_cluster(&res_twin, &engine, &p_mat);

    assert!(
        l2_norm(&eval_full.phi) > 1e-6,
        "Expected non-trivial E0=0 flux on full H_RR, got {:.3e}",
        l2_norm(&eval_full.phi)
    );
    let max_b_diff = eval_full
        .b_full
        .iter()
        .zip(eval_twin.b_full.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert!(
        max_b_diff < 1e-14,
        "Parity twin bilinear difference = {max_b_diff:.3e} >= 1e-14"
    );
    let max_phi_sum = eval_full
        .phi
        .iter()
        .zip(eval_twin.phi.iter())
        .map(|(a, b)| (a + b).abs())
        .fold(0.0f64, f64::max);
    assert!(
        max_phi_sum < 1e-14,
        "Parity twin flux failed to negate identically: max |Phi + Phi'| = {max_phi_sum:.3e}"
    );
}

#[test]
fn test_arith_triangle_234_witness() {
    let mut h_234 = Mat::<c64>::zeros(3, 3);
    h_234[(0, 1)] = c64::new(1.0, 0.0);
    h_234[(1, 0)] = c64::new(1.0, 0.0);
    h_234[(1, 2)] = c64::new(1.0, 0.0);
    h_234[(2, 1)] = c64::new(1.0, 0.0);
    h_234[(0, 2)] = c64::new(0.0, 1.0);
    h_234[(2, 0)] = c64::new(0.0, -1.0);

    let gamma = [ -1.0f64, -1.0, 1.0 ];
    let mut h_234_twin = Mat::<c64>::zeros(3, 3);
    for i in 0..3 {
        for j in 0..3 {
            h_234_twin[(i, j)] = c64::new(-gamma[i] * gamma[j], 0.0) * h_234[(i, j)];
        }
    }

    let res = PrecomputedResolvent::from_dense_c64(h_234.as_ref(), 0.0, 1.0);
    let res_twin = PrecomputedResolvent::from_dense_c64(h_234_twin.as_ref(), 0.0, 1.0);

    let s2 = [[0, 1, 2]];
    let mut p_mat = Mat::<f64>::zeros(3, 3);
    for i in 0..3 {
        p_mat[(i, i)] = 1.0;
    }

    let g_pv = match &res {
        PrecomputedResolvent::Complex { g_pv, .. } => g_pv,
        _ => panic!("Expected complex"),
    };
    let g_pv_twin = match &res_twin {
        PrecomputedResolvent::Complex { g_pv, .. } => g_pv,
        _ => panic!("Expected complex"),
    };

    let phi = direct_weighted_cech_flux(g_pv, &p_mat, &s2);
    let phi_twin = direct_weighted_cech_flux(g_pv_twin, &p_mat, &s2);

    assert!((phi[0] - 1.0 / 64.0).abs() < 1e-15, "phi={}", phi[0]);
    assert!(
        (phi_twin[0] + 1.0 / 64.0).abs() < 1e-15,
        "phi_twin={}",
        phi_twin[0]
    );

    for a in 0..3 {
        for b in 0..3 {
            if a != b {
                let b1 = (g_pv[(a, b)] * g_pv[(b, a)]).re;
                let b2 = (g_pv_twin[(a, b)] * g_pv_twin[(b, a)]).re;
                assert!((b1 - 1.0 / 16.0).abs() < 1e-15);
                assert!((b2 - 1.0 / 16.0).abs() < 1e-15);
            }
        }
    }
}

#[test]
fn test_mertens_divisibility_nerve_euler_exact() {
    let sieve = ArithSieve::new(100);
    for x in [30usize, 60, 100] {
        let euler = exact_divisibility_nerve_reduced_euler(&sieve, x);
        let mertens = mertens_sum(&sieve, x);
        assert_eq!(
            euler, mertens,
            "Mertens nerve mismatch at X={x}: 1-chi={euler}, M(X)={mertens}"
        );
    }
}

#[test]
fn test_selberg_sieve_kkt_and_primes_exact() {
    let sieve = ArithSieve::new(2048);
    for m in [512usize, 1024, 2048] {
        let sel = compute_selberg_sieve(m, &sieve);
        let z = sel.z;
        assert!((sel.rho[1] - 1.0).abs() < 1e-15, "rho[1]={}", sel.rho[1]);

        for n in 2..=m {
            if sieve.omega[n] == 1 && n > z {
                assert!(
                    (sel.weights[n - 1] - 1.0).abs() < 1e-14,
                    "Prime p={n} > z={z} has w_p={}",
                    sel.weights[n - 1]
                );
            }
            if sieve.omega[n] == 2 && sieve.spf[n] > z {
                assert!(
                    (sel.weights[n - 1] - 1.0).abs() < 1e-14,
                    "P2 n={n} (spf={}) > z={z} has w_n={}",
                    sieve.spf[n],
                    sel.weights[n - 1]
                );
            }
        }

        // Exact KKT optimality condition: sum_{d2<=z} rho[d2] / lcm(d1, d2) = delta_{d1,1} / J(z).
        for d1 in 1..=z {
            if sieve.mu[d1] == 0 {
                continue;
            }
            let mut lhs = 0.0f64;
            for d2 in 1..=z {
                if sieve.mu[d2] != 0 {
                    lhs += sel.rho[d2] / (lcm_usize(d1, d2) as f64);
                }
            }
            let rhs = if d1 == 1 { 1.0 / sel.j_z } else { 0.0 };
            assert!(
                (lhs - rhs).abs() < 1e-14,
                "Selberg KKT failed at M={m}, z={z}, d1={d1}: lhs={lhs:.16}, rhs={rhs:.16}"
            );
        }
    }
}

#[test]
fn test_matched_omega1_and_shifted_div_cover() {
    let sieve = ArithSieve::new(2048);

    for m in [512usize, 1024, 2048] {
        let sel = compute_selberg_sieve(m, &sieve);
        let (w_om1, c_om1) = vertex_weights_for_kind(WeightingKind::PrimesOmega1, m, &sieve, &sel);
        let (w_om2, c_om2) =
            vertex_weights_for_kind(WeightingKind::SemiprimesOmega2, m, &sieve, &sel);
        let (w_m, c_m) =
            vertex_weights_for_kind(WeightingKind::PrimesOmega1Matched, m, &sieve, &sel);
        let (w_ev, c_ev) = vertex_weights_for_kind(WeightingKind::PrimesEvenRank, m, &sieve, &sel);
        let (w_od, c_od) = vertex_weights_for_kind(WeightingKind::PrimesOddRank, m, &sieve, &sel);

        assert_eq!(c_m, c_om2, "Matched cardinality mismatch at M={m}");
        assert_eq!(c_ev + c_od, c_om1, "Even+Odd split cardinality mismatch at M={m}");

        for u in 0..m {
            if w_m[u] > 0.0 {
                assert!(w_om1[u] > 0.0, "Matched prime at u={u} not in Primes_Omega1");
            }
            assert!(
                !(w_ev[u] > 0.0 && w_od[u] > 0.0),
                "Even and Odd prime splits overlap at u={u}"
            );
            assert_eq!(
                (w_ev[u] + w_od[u] - w_om1[u]).abs() < 1e-15,
                true,
                "Even+Odd != Omega1 at u={u}"
            );
            let _ = w_om2[u];
        }
    }

    // Verify S3_mod60 & S3_crt_hi nerve, Betti, and 8/8 active patches across all 7 weightings at M = 1024.
    let m1024 = 1024usize;
    let sel1024 = compute_selberg_sieve(m1024, &sieve);
    let mod60_1024 = build_s3_mod60_cover(m1024);
    let crt_hi_1024 = build_s3_crt_hi_cover(m1024);
    let nerve_crt = SimplicialNerve::from_patches(m1024, &crt_hi_1024);
    assert_eq!(nerve_crt.s0.len(), 8);
    assert_eq!(nerve_crt.s1.len(), 24);
    assert_eq!(nerve_crt.s2.len(), 32);
    assert_eq!(nerve_crt.s3.len(), 16);
    let eng_crt = HodgeEngine::new(nerve_crt);
    assert_eq!(eng_crt.betti, [1, 0, 0, 1]);

    let all7 = [
        WeightingKind::Uniform,
        WeightingKind::SelbergSieve,
        WeightingKind::PrimesOmega1,
        WeightingKind::SemiprimesOmega2,
        WeightingKind::PrimesOmega1Matched,
        WeightingKind::PrimesEvenRank,
        WeightingKind::PrimesOddRank,
    ];
    for (cname, cov) in [("S3_mod60", &mod60_1024), ("S3_crt_hi", &crt_hi_1024)] {
        for kind in all7 {
            let (w, _) = vertex_weights_for_kind(kind, m1024, &sieve, &sel1024);
            let (_, _, act) = build_weighted_patch_matrix(m1024, cov, &w, true, false);
            assert_eq!(act, 8, "Expected 8/8 active patches on {cname} for {}", kind.label());
        }
    }

    // Option A on R_div_shift at M = 1024:
    // - 8/8 for Uniform, Selberg_Sieve, Primes_Omega1, Semiprimes_Omega2, Primes_EvenRank, Primes_OddRank.
    // - Exact 7/8 (p = 17, patch index 6 empty) for Primes_Omega1_Matched with fixed unweighted s_ref
    //   and zero NaN/Inf in P_mat.
    let div_shift_1024 = build_divisibility_cover_shifted_8primes(m1024);
    let s_ref_1024: f64 =
        div_shift_1024.iter().map(|p| p.len()).sum::<usize>() as f64 / div_shift_1024.len() as f64;
    for kind in [
        WeightingKind::Uniform,
        WeightingKind::SelbergSieve,
        WeightingKind::PrimesOmega1,
        WeightingKind::SemiprimesOmega2,
        WeightingKind::PrimesEvenRank,
        WeightingKind::PrimesOddRank,
    ] {
        let (w, _) = vertex_weights_for_kind(kind, m1024, &sieve, &sel1024);
        let (_, _, act) = build_weighted_patch_matrix(m1024, &div_shift_1024, &w, true, false);
        assert_eq!(
            act,
            8,
            "Expected 8/8 active patches on R_div_shift at M=1024 for {}",
            kind.label()
        );
    }
    let (w_matched_1024, _) =
        vertex_weights_for_kind(WeightingKind::PrimesOmega1Matched, m1024, &sieve, &sel1024);
    let (p_matched_1024, scales_matched_1024, act_matched_1024) =
        build_weighted_patch_matrix(m1024, &div_shift_1024, &w_matched_1024, true, false);
    assert_eq!(
        act_matched_1024, 7,
        "Option A: expected exact 7/8 active patches for Primes_Omega1_Matched on R_div_shift at M=1024"
    );
    assert_eq!(
        scales_matched_1024[6], 0.0,
        "Expected empty p=17 patch (idx 6) to have exact 0.0 scale"
    );
    for a in 0..8 {
        if a == 6 {
            for u in 0..m1024 {
                assert_eq!(p_matched_1024[(u, 6)], 0.0);
            }
        } else {
            let tr_a: f64 = div_shift_1024[a].iter().map(|&u| w_matched_1024[u]).sum();
            assert!(tr_a > 0.0);
            assert!(
                (scales_matched_1024[a] - s_ref_1024 / tr_a).abs() < 1e-13,
                "Expected fixed unweighted s_ref scaling at patch {a}"
            );
        }
        for u in 0..m1024 {
            assert!(p_matched_1024[(u, a)].is_finite(), "Non-finite P_mat entry at ({u}, {a})");
        }
    }

    // At M = 2048, all 7 weightings have 8/8 active patches on R_div_shift.
    let m2048 = 2048usize;
    let sel2048 = compute_selberg_sieve(m2048, &sieve);
    let div_shift_2048 = build_divisibility_cover_shifted_8primes(m2048);
    for kind in all7 {
        let (w, _) = vertex_weights_for_kind(kind, m2048, &sieve, &sel2048);
        let (_, _, act) = build_weighted_patch_matrix(m2048, &div_shift_2048, &w, true, false);
        assert_eq!(
            act,
            8,
            "Expected 8/8 active patches on R_div_shift at M=2048 for {}",
            kind.label()
        );
    }
}

#[test]
fn test_fast_cluster_evaluator_exactness() {
    let m_test = 128usize;
    let sieve = ArithSieve::new(m_test);
    let sel_test = compute_selberg_sieve(m_test, &sieve);

    let g_test = build_eratosthenes_sqrtn(m_test);
    let schur = compute_sparse_schur(&g_test, 0.5, true);
    let h_eff = schur.h_eff.expect("Expected h_eff");
    let res_ref = PrecomputedResolvent::from_dense_c64(h_eff.as_ref(), 0.5, 0.125);
    let res_fast = DeciderResolvent::from_heff_owned(h_eff, 0.5, 0.125);

    let covers_test = [
        ("S3_mod60", build_s3_mod60_cover(m_test)),
        ("S3_crt_hi", build_s3_crt_hi_cover(m_test)),
        ("R_div_shift", build_divisibility_cover_shifted_8primes(m_test)),
    ];
    let kinds_test = [
        WeightingKind::Uniform,
        WeightingKind::SelbergSieve,
        WeightingKind::LiouvilleSigned,
        WeightingKind::PrimesOmega1,
        WeightingKind::PrimesOmega1Matched,
        WeightingKind::SemiprimesOmega2,
    ];
    let diff_stats = |a: &[f64], b: &[f64]| -> (f64, f64) {
        let mut max_d = 0.0f64;
        let mut sq_d = 0.0f64;
        for (x, y) in a.iter().zip(b.iter()) {
            let d = (x - y).abs();
            if d > max_d {
                max_d = d;
            }
            sq_d += d * d;
        }
        (max_d, sq_d.sqrt())
    };
    for (cname, patches) in &covers_test {
        let nerve = SimplicialNerve::from_patches(m_test, patches);
        let engine = HodgeEngine::new(nerve);
        for &kind in &kinds_test {
            let (w, _) = vertex_weights_for_kind(kind, m_test, &sieve, &sel_test);
            let (p_mat, _, _) =
                build_weighted_patch_matrix(m_test, patches, &w, true, kind.is_signed());
            let out_ref = evaluate_weighted_cech_cluster(&res_ref, &engine, &p_mat);
            let out_fast = evaluate_weighted_cech_cluster_fast(&res_fast, &engine, &p_mat);

            for (field_name, a, b) in [
                ("b_full", &out_ref.b_full, &out_fast.b_full),
                ("phi", &out_ref.phi, &out_fast.phi),
                ("phi2", &out_ref.phi2, &out_fast.phi2),
                ("phi3", &out_ref.phi3, &out_fast.phi3),
                ("d2_phi", &out_ref.d2_phi, &out_fast.d2_phi),
                ("d2_phi2", &out_ref.d2_phi2, &out_fast.d2_phi2),
                ("d2_phi3", &out_ref.d2_phi3, &out_fast.d2_phi3),
            ] {
                let (max_d, frob_d) = diff_stats(a, b);
                let ref_max = a.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
                let ref_l2 = a.iter().map(|v| v * v).sum::<f64>().sqrt();
                let rel_max = max_d / ref_max.max(1.0);
                let rel_frob = frob_d / ref_l2.max(1.0);
                assert!(
                    rel_max < 1e-13 && rel_frob < 1e-13 && max_d < 1e-12 && frob_d < 1e-12,
                    "{field_name} mismatch on {cname}/{}: max={max_d:.3e} (rel={rel_max:.3e}), l2={frob_d:.3e} (rel={rel_frob:.3e})",
                    kind.label()
                );
            }
        }
    }
}
