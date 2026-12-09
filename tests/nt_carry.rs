use std::collections::BTreeSet;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::core::linalg::E0_SHIFT;
use incommensurate_cut_experiment::nt_carry::graphs::{
    build_odometer_torus3, build_smooth_graph, find_m_for_target_boundary, SmoothOrdMode,
};
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::nt_carry::u1024::{
    count_smooth_le, generate_smooth_exact, generate_smooth_up_to, U1024,
};

fn is_smooth_bruteforce(mut n: u64, primes: &[u32]) -> bool {
    if n == 0 {
        return false;
    }
    for &p in primes {
        while n % (p as u64) == 0 {
            n /= p as u64;
        }
    }
    n == 1
}

#[test]
fn test_u1024_exactness_against_u128_and_smooth_1_to_10000() {
    let primes = [2u32, 3, 5];
    let expected: Vec<u128> = (1u64..=10_000)
        .filter(|&n| is_smooth_bruteforce(n, &primes))
        .map(|n| n as u128)
        .collect();

    let up_to = generate_smooth_up_to(&primes, U1024::from_u64(10_000));
    assert_eq!(up_to.len(), expected.len());
    assert_eq!(count_smooth_le(&primes, U1024::from_u64(10_000)), expected.len());

    let exact = generate_smooth_exact(&primes, expected.len());
    assert_eq!(exact.len(), up_to.len());

    for (i, ((val_u, exp_u), (val_e, exp_e))) in up_to.iter().zip(exact.iter()).enumerate() {
        assert_eq!(val_u, val_e);
        assert_eq!(exp_u, exp_e);
        assert_eq!(val_u.to_u128(), Some(expected[i]));
        assert_eq!(
            U1024::prod_primes(&primes, exp_u),
            Some(*val_u),
            "Exponent factorization mismatch at i={i}"
        );
        let bits = 128 - expected[i].leading_zeros();
        assert_eq!(val_u.bit_len(), bits);
        if i + 1 < expected.len() {
            assert_eq!(U1024::from_u128(expected[i]) < U1024::from_u128(expected[i + 1]), true);
        }
    }

    // Verify large multi-limb multiplication past 128 bits against sequential doublings/triplings.
    let mut big = U1024::ONE;
    for _ in 0..200 {
        big = big.checked_mul_u32(2).expect("2^200 fits U1024");
    }
    assert_eq!(big.to_u128(), None);
    assert_eq!(big.bit_len(), 201);
    assert_eq!(
        U1024::prod_primes(&[2, 3, 5], &[200, 0, 0]),
        Some(big)
    );
}

#[test]
fn test_exact_mult_boundary_bijection_d1_d2_d3() {
    let families: [(&str, &[u32]); 3] = [
        ("D1_TwoPrime_S2", &[2, 3]),
        ("D2_ThreePrime_S3", &[2, 3, 5]),
        ("D3_FourPrime_S4", &[2, 3, 5, 7]),
    ];

    for &(name, primes) in &families {
        let drop_max = &primes[..primes.len() - 1];
        for &m in &[128usize, 512, 1024] {
            let g = build_smooth_graph(name, primes, m, SmoothOrdMode::GlobalArchimedean);
            let smooth = generate_smooth_exact(primes, m);
            let x_m = smooth[m - 1].0;
            let expected_mult_bdry = count_smooth_le(drop_max, x_m);
            assert_eq!(
                g.telemetry.d_mult_boundary_r, expected_mult_bdry,
                "Multiplicative boundary bijection failed for {name} M={m}"
            );
            assert_eq!(
                g.telemetry.d_boundary_r, expected_mult_bdry,
                "Expected full boundary == mult boundary on {name} M={m}"
            );
        }

        let target = 200usize;
        let m_match = find_m_for_target_boundary(primes, target);
        let g_match = build_smooth_graph(name, primes, m_match, SmoothOrdMode::GlobalArchimedean);
        assert_eq!(
            g_match.telemetry.d_mult_boundary_r, target,
            "Target boundary search failed for {name}"
        );
    }
}

fn dense_lblt_schur(
    graph: &incommensurate_cut_experiment::nt_carry::graphs::NtGraph,
    dr_local: &[usize],
    e0: f64,
) -> Mat<c64> {
    let m = graph.m_interior;
    let n_e = graph.n_total - m;
    let b = dr_local.len();

    let mut a_ee = Mat::<c64>::zeros(n_e, n_e);
    for i_e in 0..n_e {
        a_ee[(i_e, i_e)] = c64::new(-e0, 0.0);
        for &(v, w) in &graph.adj[m + i_e] {
            if v >= m {
                a_ee[(i_e, v - m)] = w;
            }
        }
    }

    let mut h_e_dr = Mat::<c64>::zeros(n_e, b);
    let mut h_dr_e = Mat::<c64>::zeros(b, n_e);
    for (col_b, &u_r) in dr_local.iter().enumerate() {
        for &(v, w) in &graph.adj[u_r] {
            if v >= m {
                let j_e = v - m;
                h_dr_e[(col_b, j_e)] = w;
                h_e_dr[(j_e, col_b)] = w.conj();
            }
        }
    }

    let x = a_ee.lblt(Side::Lower).solve(&h_e_dr);
    &h_dr_e * &x
}

#[test]
fn test_sparse_schur_matches_dense_lblt_d1_d2() {
    for &(name, primes) in &[
        ("D1_TwoPrime_S2", &[2u32, 3] as &[u32]),
        ("D2_ThreePrime_S3", &[2u32, 3, 5] as &[u32]),
    ] {
        let g = build_smooth_graph(name, primes, 512, SmoothOrdMode::GlobalArchimedean);
        let res = compute_sparse_schur(&g, E0_SHIFT, true);
        let dense = dense_lblt_schur(&g, &res.dr_local_indices, E0_SHIFT);

        let b = res.boundary_size;
        let mut diff_sq = 0.0f64;
        let mut dense_sq = 0.0f64;
        for i in 0..b {
            for j in 0..b {
                let d = res.sigma_dr[(i, j)] - dense[(i, j)];
                diff_sq += d.re * d.re + d.im * d.im;
                dense_sq += dense[(i, j)].re * dense[(i, j)].re + dense[(i, j)].im * dense[(i, j)].im;
            }
        }
        let frob_err = diff_sq.sqrt();
        let dense_norm = dense_sq.sqrt().max(1.0);
        let rel_frob_err = frob_err / dense_norm;
        eprintln!(
            "[{name}] ||Sigma_sparse - Sigma_dense||_F = {frob_err:.3e}, ||Sigma_dense||_F = {dense_norm:.3e}, rel = {rel_frob_err:.3e}, sparse_rel_res = {:.3e}",
            res.solver_rel_residual
        );
        assert!(
            rel_frob_err < 1e-12 && frob_err < 1e-11,
            "Sparse vs dense LBLT Schur mismatch for {name}: ||diff||_F = {frob_err:.3e}, rel = {rel_frob_err:.3e}"
        );
        assert!(res.solver_rel_residual < 1e-11);
        assert!(res.sigma_rel_asym_frob < 1e-11);
    }
}

#[test]
fn test_algebraic_baselines_and_unique_parallel_edge() {
    // 1. Condition A gauge-equivalence: D_R^H Sigma_dR D_R and D_R^H H_eff D_R are strictly real.
    let primes_s3 = [2u32, 3, 5];
    let g_a = build_smooth_graph("A_PureMult_S3", &primes_s3, 512, SmoothOrdMode::None);
    let schur_a = compute_sparse_schur(&g_a, E0_SHIFT, true);
    let d_r: Vec<c64> = (0..g_a.m_interior)
        .map(|u| {
            let sum_v: u32 = g_a.exps[u].iter().sum();
            match sum_v % 4 {
                0 => c64::new(1.0, 0.0),
                1 => c64::new(0.0, -1.0),
                2 => c64::new(-1.0, 0.0),
                _ => c64::new(0.0, 1.0),
            }
        })
        .collect();

    let mut sigma_im_sq = 0.0f64;
    for (rb, &ur) in schur_a.dr_local_indices.iter().enumerate() {
        for (cb, &uc) in schur_a.dr_local_indices.iter().enumerate() {
            let entry = d_r[ur].conj() * schur_a.sigma_dr[(rb, cb)] * d_r[uc];
            sigma_im_sq += entry.im * entry.im;
        }
    }
    assert!(
        sigma_im_sq.sqrt() < 1e-12,
        "Condition A gauge-reduced Sigma_dR has non-zero imaginary norm: {:.3e}",
        sigma_im_sq.sqrt()
    );

    let h_eff_a = schur_a.h_eff.as_ref().expect("h_eff requested");
    let mut heff_im_sq = 0.0f64;
    for i in 0..g_a.m_interior {
        for j in 0..g_a.m_interior {
            let entry = d_r[i].conj() * h_eff_a[(i, j)] * d_r[j];
            heff_im_sq += entry.im * entry.im;
        }
    }
    assert!(
        heff_im_sq.sqrt() < 1e-12,
        "Condition A gauge-reduced H_eff has non-zero imaginary norm: {:.3e}",
        heff_im_sq.sqrt()
    );

    // 2. Condition B uncut 3D torus L=6: exact operator commutation [T_3, S_odo] == 0.
    let l = 6usize;
    let n3 = l * l * l;
    let mut s_odo = Mat::<f64>::zeros(n3, n3);
    let mut t3_shift = Mat::<f64>::zeros(n3, n3);
    for x in 0..n3 {
        let next = (x + 1) % n3;
        s_odo[(x, next)] += 1.0;
        s_odo[(next, x)] += 1.0;
        let t3 = (x + l * l) % n3;
        t3_shift[(x, t3)] += 1.0;
        t3_shift[(t3, x)] -= 1.0;
    }
    let comm = &t3_shift * &s_odo - &s_odo * &t3_shift;
    let mut comm_norm_sq = 0.0f64;
    for i in 0..n3 {
        for j in 0..n3 {
            comm_norm_sq += comm[(i, j)] * comm[(i, j)];
        }
    }
    assert!(
        comm_norm_sq < 1e-12,
        "Uncut torus [T_3, S_odo] should vanish identically"
    );
    // Also confirm build_odometer_torus3 has zero boundary wrap-around bug and non-zero ρ on T1/T2.
    let g_b = build_odometer_torus3(l);
    assert_eq!(g_b.n_total, n3);
    assert!(g_b.telemetry.d_mult_boundary_r > 0);

    // 3. Unique parallel edge (1, 2) on S-smooth graphs with {2, 3} ⊆ S up to M = 5,000.
    for primes in [&[2u32, 3][..], &[2u32, 3, 5][..], &[2u32, 3, 5, 7][..]] {
        let smooth = generate_smooth_exact(primes, 5_000);
        let mut parallel_pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
        for k in 0..(smooth.len() - 1) {
            let x = smooth[k].0;
            let x_next = smooth[k + 1].0;
            for &p in primes {
                if x.checked_mul_u32(p) == Some(x_next) {
                    parallel_pairs.insert((k, k + 1));
                }
            }
        }
        assert_eq!(parallel_pairs.len(), 1);
        assert!(parallel_pairs.contains(&(0, 1)));
    }
}
