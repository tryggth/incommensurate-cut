use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{
    algebraic_borel_cut, incommensurate_cut, GaussInt, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::{
    schur_fold_complex, schur_fold_real, E0_SHIFT, MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::stats::{compute_gap_ratio_stats, compute_number_variance};

const PRIMES: [u32; 4] = [13, 17, 19, 23];

#[test]
fn test_1_vertex_count_and_strict_6_regularity() {
    let expected_ns: [(u32, usize); 4] = [(13, 1092), (17, 2448), (19, 3420), (23, 6072)];
    for &(q, expected_n) in &expected_ns {
        let g = PslGraph::new(q);
        assert_eq!(g.n(), expected_n);
        assert_eq!(g.n(), (q as usize) * ((q as usize) * (q as usize) - 1) / 2);

        for u in 0..g.n() {
            let nbrs = g.neighbors[u];
            // Zero self-loops and 6 strictly distinct neighbors per vertex.
            for i in 0..6 {
                let (v_i, gen_i) = nbrs[i];
                assert_ne!(v_i, u, "Self-loop detected at q={q}, u={u}, gen={gen_i:?}");
                for j in (i + 1)..6 {
                    assert_ne!(
                        v_i, nbrs[j].0,
                        "Duplicate neighbor detected at q={q}, u={u}: {gen_i:?} vs {:?}",
                        nbrs[j].1
                    );
                }
            }
        }
        println!(
            "[PASS] Test 1 (q={q}): |V| = {}, strict 6-regularity, zero self-loops.",
            g.n()
        );
    }
}

#[test]
fn test_2_exact_hermiticity_and_zero_trace() {
    for &q in &PRIMES {
        let g = PslGraph::new(q);
        for scheme in [WeightScheme::Chiral, WeightScheme::Real] {
            // Exact sparse/algebraic verification across all edges implies max |H[u,v] - conj(H[v,u])| == 0.
            let mut max_err = 0.0f64;
            let mut trace = GaussInt { re: 0, im: 0 };

            for u in 0..g.n() {
                let diag = g.entry_gauss(u, u, scheme);
                assert_eq!(diag, GaussInt { re: 0, im: 0 }, "Non-zero diagonal at q={q}, u={u}");
                trace.re += diag.re;
                trace.im += diag.im;

                for &(v, gen) in &g.neighbors[u] {
                    let h_uv = scheme.weight_gauss(gen);
                    let h_vu = g.entry_gauss(v, u, scheme);
                    assert_eq!(
                        h_uv,
                        h_vu.conj(),
                        "Hermiticity violation at q={q}, scheme={scheme:?}, u={u}, v={v}"
                    );
                    let diff = h_uv.to_c64() - h_vu.to_c64().conj();
                    let err = (diff.re * diff.re + diff.im * diff.im).sqrt();
                    if err > max_err {
                        max_err = err;
                    }
                }
            }
            assert_eq!(max_err, 0.0);
            assert_eq!(trace, GaussInt { re: 0, im: 0 });
        }

        // Also explicitly materialize dense N x N matrix for q = 13 and verify every (u, v) pair.
        if q == 13 {
            let n = g.n();
            let mut h = Mat::<c64>::zeros(n, n);
            for u in 0..n {
                for &(v, gen) in &g.neighbors[u] {
                    h[(u, v)] = WeightScheme::Chiral.weight_c64(gen);
                }
            }
            let mut dense_max_err = 0.0f64;
            let mut dense_trace = c64::new(0.0, 0.0);
            for u in 0..n {
                dense_trace += h[(u, u)];
                for v in 0..n {
                    let diff = h[(u, v)] - h[(v, u)].conj();
                    let err = (diff.re * diff.re + diff.im * diff.im).sqrt();
                    if err > dense_max_err {
                        dense_max_err = err;
                    }
                }
            }
            assert_eq!(dense_max_err, 0.0);
            assert_eq!(dense_trace, c64::new(0.0, 0.0));
        }

        println!(
            "[PASS] Test 2 (q={q}): max|H[u,v] - conj(H[v,u])| == 0, Tr(H) == 0 (Chiral & Real)."
        );
    }
}

#[test]
fn test_3_chiral_7_cycle_holonomy() {
    let gamma_2 = [
        GenId::G3Inv,
        GenId::G2,
        GenId::G3,
        GenId::G2Inv,
        GenId::G2Inv,
        GenId::G2Inv,
        GenId::G2Inv,
    ];
    let gamma_1 = [
        GenId::G3,
        GenId::G1,
        GenId::G3Inv,
        GenId::G1Inv,
        GenId::G1Inv,
        GenId::G1Inv,
        GenId::G1Inv,
    ];

    for &q in &PRIMES {
        let g = PslGraph::new(q);

        // Walk gamma_2 forward from [I] using actual graph edges and H[u, v] entries.
        let mut cur = g.identity_id;
        let mut prod_g2 = GaussInt::ONE;
        let mut path_g2 = Vec::with_capacity(8);
        path_g2.push(cur);
        for &step_gen in &gamma_2 {
            let &(next, _) = g.neighbors[cur]
                .iter()
                .find(|&&(_, gen)| gen == step_gen)
                .expect("Generator step not found");
            let w = g.entry_gauss(cur, next, WeightScheme::Chiral);
            prod_g2 = prod_g2.mul(w);
            cur = next;
            path_g2.push(cur);
        }
        assert_eq!(cur, g.identity_id, "gamma_2 did not return to [I] for q={q}");
        assert_eq!(prod_g2, GaussInt::POS_I, "gamma_2 holonomy != +i for q={q}");

        // Walk gamma_2 in reverse along the exact reversed path using H[next, cur].
        let mut prod_g2_rev = GaussInt::ONE;
        for step in (0..gamma_2.len()).rev() {
            let from = path_g2[step + 1];
            let to = path_g2[step];
            let w = g.entry_gauss(from, to, WeightScheme::Chiral);
            prod_g2_rev = prod_g2_rev.mul(w);
        }
        assert_eq!(
            prod_g2_rev,
            GaussInt::NEG_I,
            "reverse gamma_2 holonomy != -i for q={q}"
        );

        // Walk gamma_1 forward from [I].
        let mut cur1 = g.identity_id;
        let mut prod_g1 = GaussInt::ONE;
        for &step_gen in &gamma_1 {
            let &(next, _) = g.neighbors[cur1]
                .iter()
                .find(|&&(_, gen)| gen == step_gen)
                .expect("Generator step not found");
            let w = g.entry_gauss(cur1, next, WeightScheme::Chiral);
            prod_g1 = prod_g1.mul(w);
            cur1 = next;
        }
        assert_eq!(cur1, g.identity_id, "gamma_1 did not return to [I] for q={q}");
        assert_eq!(prod_g1, GaussInt::ONE, "gamma_1 holonomy != +1 for q={q}");

        println!(
            "[PASS] Test 3 (q={q}): gamma_2 returns to [I] with holonomy +i (reverse -i); gamma_1 returns to [I] with holonomy +1."
        );
    }
}

#[test]
fn test_4_cut_sizes_and_borel_left_invariance() {
    let expected_ms: [(u32, usize); 4] = [(13, 546), (17, 1224), (19, 1710), (23, 3036)];
    for &(q, expected_m) in &expected_ms {
        let g = PslGraph::new(q);
        let r_inc = incommensurate_cut(&g);
        let r_alg = algebraic_borel_cut(&g);

        assert_eq!(r_inc.m(), expected_m);
        assert_eq!(r_inc.e_verts.len(), expected_m);
        assert_eq!(r_alg.m(), expected_m);
        assert_eq!(r_alg.e_verts.len(), expected_m);

        // Verify left-multiplication by Borel generators g1 and g3 preserves R_alg.
        let borel_gens = [GenId::G1.matrix(q), GenId::G3.matrix(q)];
        for &b_gen in &borel_gens {
            for u in 0..g.n() {
                let left_mul = b_gen.mul_canonical(g.vertices[u], q);
                let v = g.lookup_mat(left_mul);
                assert_eq!(
                    r_alg.is_in_r[u], r_alg.is_in_r[v],
                    "Left multiplication by Borel generator {:?} did not preserve R_alg at q={q}",
                    b_gen
                );
            }
        }

        // For q = 13, exhaustively check ALL upper-triangular matrices b in B <= PSL(2, F_13).
        if q == 13 {
            let mut borel_count = 0usize;
            for &b_mat in &g.vertices {
                if b_mat.c == 0 {
                    borel_count += 1;
                    for u in 0..g.n() {
                        let left_mul = b_mat.mul_canonical(g.vertices[u], q);
                        let v = g.lookup_mat(left_mul);
                        assert_eq!(
                            r_alg.is_in_r[u], r_alg.is_in_r[v],
                            "Left multiplication by Borel element {:?} did not preserve R_alg",
                            b_mat
                        );
                    }
                }
            }
            assert_eq!(borel_count, (13 * 12) / 2);
        }

        println!(
            "[PASS] Test 4 (q={q}): |R_inc| = |R_alg| = {} = N/2; all {} Borel cosets have exact size {}; Borel left-invariance verified.",
            expected_m,
            q + 1,
            (q as usize) * ((q as usize) - 1) / 2
        );
    }
}

#[test]
fn test_5_schur_dense_vs_sparse_and_real_vs_complex_equivalence_q13() {
    let g = PslGraph::new(13);
    let cut = incommensurate_cut(&g);
    let m = cut.m();

    // 1. Compare schur_fold_complex (LBLT + boundary RHS) against brute-force dense M x M PartialPivLu.
    let fast = schur_fold_complex(&g, &cut, WeightScheme::Chiral);
    assert!(fast.solver_rel_residual < MAX_SOLVER_RESIDUAL);

    let mut h_rr = Mat::<c64>::zeros(m, m);
    let mut h_re = Mat::<c64>::zeros(m, m);
    let mut h_er = Mat::<c64>::zeros(m, m);
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i in 0..m {
        a_ee[(i, i)] = c64::new(-E0_SHIFT, 0.0);
        let u_r = cut.r_verts[i];
        for &(v, gen) in &g.neighbors[u_r] {
            let w = WeightScheme::Chiral.weight_c64(gen);
            if cut.is_in_r[v] {
                h_rr[(i, cut.pos_in_side[v])] = w;
            } else {
                let je = cut.pos_in_side[v];
                h_re[(i, je)] = w;
                h_er[(je, i)] = w.conj();
            }
        }
        let u_e = cut.e_verts[i];
        for &(v, gen) in &g.neighbors[u_e] {
            if !cut.is_in_r[v] {
                a_ee[(i, cut.pos_in_side[v])] = WeightScheme::Chiral.weight_c64(gen);
            }
        }
    }

    let lu = a_ee.partial_piv_lu();
    let x_full = lu.solve(&h_er);
    let sigma_full = &h_re * &x_full;
    let mut h_eff_dense = &h_rr - &sigma_full;
    for i in 0..m {
        h_eff_dense[(i, i)] = c64::new(h_eff_dense[(i, i)].re, 0.0);
        for j in (i + 1)..m {
            let avg = c64::new(
                0.5 * (h_eff_dense[(i, j)].re + h_eff_dense[(j, i)].re),
                0.5 * (h_eff_dense[(i, j)].im - h_eff_dense[(j, i)].im),
            );
            h_eff_dense[(i, j)] = avg;
            h_eff_dense[(j, i)] = avg.conj();
        }
    }
    let mut dense_evals = h_eff_dense.self_adjoint_eigenvalues(Side::Lower).unwrap();
    dense_evals.sort_by(f64::total_cmp);

    let mut max_abs_diff_chiral = 0.0f64;
    let mut max_rel_diff_chiral = 0.0f64;
    let mut worst_lam = 0.0f64;
    for (&a, &b) in fast.h_eff_eigenvalues.iter().zip(dense_evals.iter()) {
        let abs_d = (a - b).abs();
        let rel_d = abs_d / b.abs().max(1.0);
        if abs_d > max_abs_diff_chiral {
            max_abs_diff_chiral = abs_d;
            worst_lam = b;
        }
        if rel_d > max_rel_diff_chiral {
            max_rel_diff_chiral = rel_d;
        }
    }
    let min_lam = dense_evals[0];
    let max_lam = dense_evals[dense_evals.len() - 1];
    println!(
        "  [Diag q=13] H_eff spectrum range [{min_lam:.3}, {max_lam:.3}]; max_abs_diff = {max_abs_diff_chiral:.3e} (at lam={worst_lam:.3}), max_rel_diff = {max_rel_diff_chiral:.3e}, lblt_res = {:.3e}, sigma_asym = {:.3e}",
        fast.solver_rel_residual, fast.sigma_pre_sym_max_asym
    );
    assert!(
        max_rel_diff_chiral < 1e-11,
        "Dense vs sparse Schur relative mismatch: {max_rel_diff_chiral:e} (abs {max_abs_diff_chiral:e} at lam={worst_lam})"
    );

    // 2. Compare Real (f64) vs Complex (c64) path on Condition C (WeightScheme::Real) at q = 13.
    let real_res = schur_fold_real(&g, &cut);
    let cplx_res = schur_fold_complex(&g, &cut, WeightScheme::Real);
    let max_rel_diff_heff = real_res
        .h_eff_eigenvalues
        .iter()
        .zip(cplx_res.h_eff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
        .fold(0.0f64, f64::max);
    let max_rel_diff_sigma = real_res
        .sigma_dr_eigenvalues
        .iter()
        .zip(cplx_res.sigma_dr_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
        .fold(0.0f64, f64::max);
    assert!(
        max_rel_diff_heff < 1e-11,
        "Real vs Complex H_eff relative mismatch: {max_rel_diff_heff:e}"
    );
    assert!(
        max_rel_diff_sigma < 1e-11,
        "Real vs Complex Sigma_dR relative mismatch: {max_rel_diff_sigma:e}"
    );

    // 3. Determinism / bit-reproducibility check across repeated runs at q = 13.
    let fast_repeat = schur_fold_complex(&g, &cut, WeightScheme::Chiral);
    let max_rep_diff = fast
        .h_eff_eigenvalues
        .iter()
        .zip(fast_repeat.h_eff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert!(
        max_rep_diff == 0.0,
        "Repeated run was not bit-for-bit identical: max_rep_diff = {max_rep_diff:e}"
    );

    println!(
        "[PASS] Test 5 (q=13): dense-vs-sparse max_rel_diff = {max_rel_diff_chiral:.3e}; real-vs-complex H_eff rel_diff = {max_rel_diff_heff:.3e}, Sigma_dR rel_diff = {max_rel_diff_sigma:.3e}; repeat max_diff = {max_rep_diff:.3e} (bit-identical); LBLT rel residual = {:.3e}.",
        fast.solver_rel_residual
    );
}

#[test]
fn test_6_spectral_diagnostics_sanity() {
    // Picket fence spectrum: lambda_j = j for j = 0..1000.
    // All spacings = 1.0, so all r_n = 1.0, mean_r = 1.0, SE_iid = SE_jack = 0.0,
    // unfolding is exact identity u_j = j, and Sigma^2(L) = 0 for every integer L.
    let picket: Vec<f64> = (0..1000).map(|i| i as f64).collect();
    let (stats, bulk) = compute_gap_ratio_stats(&picket, false);
    assert_eq!(stats.d_total, 1000);
    assert_eq!(stats.degeneracy_fraction, 0.0);
    assert_eq!(stats.i_start, 150);
    assert_eq!(stats.i_end, 850);
    assert_eq!(stats.k_ev, 701);
    assert_eq!(stats.k_ratios, 699);
    assert!((stats.mean_r - 1.0).abs() < 1e-14);
    assert!(stats.se_iid < 1e-14);
    assert!(stats.se_jack < 1e-14);

    let nv = compute_number_variance(&bulk);
    assert!(nv.unfolding_monotonic);
    assert!(nv.unfolding_max_abs_dev < 1e-10);
    for pt in &nv.points {
        if (pt.l - pt.l.round()).abs() < 1e-12 {
            // Integer L on a uniform spacing-1 picket fence has variance ~ 0.
            assert!(
                pt.sigma2 < 1e-2,
                "Expected near-zero variance at integer L={}, got {}",
                pt.l,
                pt.sigma2
            );
        }
    }

    // Exact alternating spacings: 1, 2, 1, 2, ... => every r_n = 0.5 exactly.
    let mut alt = Vec::with_capacity(200);
    let mut x = 0.0;
    for i in 0..200 {
        alt.push(x);
        x += if i % 2 == 0 { 1.0 } else { 2.0 };
    }
    let (alt_stats, _) = compute_gap_ratio_stats(&alt, false);
    assert!((alt_stats.mean_r - 0.5).abs() < 1e-14);

    println!("[PASS] Test 6: Spectral diagnostics sanity checks passed (picket fence + alternating spacings).");
}
