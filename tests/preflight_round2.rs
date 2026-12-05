#[allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;

use std::collections::VecDeque;
use std::process::Command;

use incommensurate_cut_experiment::group::{GaussInt, GenId, Mat2, PslGraph, WeightScheme};
use incommensurate_cut_experiment::stats::{
    bulk_slice_indices, compute_number_variance, R_POISSON,
};
use round2::composite::{
    composite_cut_psl, composite_cut_ring, composite_gen_matrix, expected_psl_ring_order,
    schur_fold_ring_and_eigenvalues, CompositeRingGraph,
};
use round2::long_range::{
    compute_long_range_stats, quad_r_poi, quad_r_tekur, rk_benchmarks, w_benchmarks, w_poi_exact,
};

const COMPOSITE_MODULI: [(u32, usize, usize); 3] = [
    (16, 1536, 768),
    (20, 2880, 1440),
    (24, 4608, 2304),
];

#[test]
fn test_r2_1_composite_ring_algebra_and_cuts() {
    for &(m, expected_n, expected_half) in &COMPOSITE_MODULI {
        assert_eq!(expected_psl_ring_order(m), expected_n);
        let g = CompositeRingGraph::new(m);
        assert_eq!(g.n(), expected_n);

        // Strict 6-regularity, zero self-loops, exact Hermiticity, Tr(H) == 0.
        for scheme in [WeightScheme::Chiral, WeightScheme::Real] {
            let mut trace = GaussInt { re: 0, im: 0 };
            for u in 0..g.n() {
                let diag = g.entry_gauss(u, u, scheme);
                assert_eq!(diag, GaussInt { re: 0, im: 0 });
                trace.re += diag.re;
                trace.im += diag.im;

                let nbrs = g.neighbors[u];
                for i in 0..6 {
                    let (v_i, gen_i) = nbrs[i];
                    assert_ne!(v_i, u, "Self-loop at m={m}, u={u}, gen={gen_i:?}");
                    for j in (i + 1)..6 {
                        assert_ne!(v_i, nbrs[j].0, "Duplicate neighbor at m={m}, u={u}");
                    }
                    let h_uv = scheme.weight_gauss(gen_i);
                    let h_vu = g.entry_gauss(v_i, u, scheme);
                    assert_eq!(
                        h_uv,
                        h_vu.conj(),
                        "Hermiticity violation at m={m}, u={u}, v={v_i}"
                    );
                }
            }
            assert_eq!(trace, GaussInt { re: 0, im: 0 });
        }

        // Verify connectivity via deterministic BFS from [I].
        let mut visited = vec![false; g.n()];
        let mut queue = VecDeque::new();
        visited[g.identity_id] = true;
        queue.push_back(g.identity_id);
        let mut count = 0usize;
        while let Some(u) = queue.pop_front() {
            count += 1;
            for &(v, _) in &g.neighbors[u] {
                if !visited[v] {
                    visited[v] = true;
                    queue.push_back(v);
                }
            }
        }
        assert_eq!(count, expected_n, "PSL(2, Z/{m}Z) graph is disconnected!");

        // Verify exact half-cut size |R_comp| == N / 2.
        let cut = composite_cut_ring(&g);
        assert_eq!(cut.m(), expected_half);
        assert_eq!(cut.e_verts.len(), expected_half);

        println!(
            "[PASS] R2-Test 1 (m={m}): |V| = {expected_n}, connected, strict 6-regular, exact Hermiticity, Tr(H)=0, |R_comp| = {expected_half}."
        );
    }

    // Also verify composite-key cut R_comp on PSL(2, F_23).
    let g23 = PslGraph::new(23);
    let cut23 = composite_cut_psl(&g23);
    assert_eq!(cut23.m(), 3036);
    assert_eq!(cut23.e_verts.len(), 3036);
    println!("[PASS] R2-Test 1 (q=23 R_comp): |R_comp| = 3036 = N/2 verified.");
}

#[test]
fn test_r2_2_composite_ring_holonomies() {
    let cycle3 = [GenId::G1, GenId::G2, GenId::G3Inv];
    let cycle6 = [
        GenId::G1,
        GenId::G2Inv,
        GenId::G1,
        GenId::G2Inv,
        GenId::G1,
        GenId::G2Inv,
    ];

    for &(m, _, _) in &COMPOSITE_MODULI {
        let g = CompositeRingGraph::new(m);

        // 3-cycle [g1, g2, g3_inv]: returns to [I] with chiral holonomy +1 (breaks H -> -H).
        let mut cur = g.identity_id;
        let mut prod3 = GaussInt::ONE;
        let mut sl_mat3 = Mat2::identity();
        for &step in &cycle3 {
            sl_mat3 = sl_mat3.mul_mod(composite_gen_matrix(step, m), m);
            let &(next, _) = g.neighbors[cur]
                .iter()
                .find(|&&(_, gen)| gen == step)
                .expect("Step missing");
            prod3 = prod3.mul(g.entry_gauss(cur, next, WeightScheme::Chiral));
            cur = next;
        }
        assert_eq!(sl_mat3, Mat2::identity(), "3-cycle SL matrix != I mod {m}");
        assert_eq!(cur, g.identity_id, "3-cycle did not return to [I] mod {m}");
        assert_eq!(prod3, GaussInt::ONE, "3-cycle holonomy != +1 mod {m}");

        // 6-cycle [g1, g2_inv, g1, g2_inv, g1, g2_inv]: lands on -I == [I] in PSL(2, Z/mZ)
        // with chiral holonomy +i and reverse holonomy -i (breaks H -> H*).
        let mut cur6 = g.identity_id;
        let mut prod6 = GaussInt::ONE;
        let mut sl_mat6 = Mat2::identity();
        let mut path6 = Vec::with_capacity(7);
        path6.push(cur6);
        for &step in &cycle6 {
            sl_mat6 = sl_mat6.mul_mod(composite_gen_matrix(step, m), m);
            let &(next, _) = g.neighbors[cur6]
                .iter()
                .find(|&&(_, gen)| gen == step)
                .expect("Step missing");
            prod6 = prod6.mul(g.entry_gauss(cur6, next, WeightScheme::Chiral));
            cur6 = next;
            path6.push(cur6);
        }
        assert_eq!(
            sl_mat6,
            Mat2::identity().neg_mod(m),
            "6-cycle SL matrix != -I mod {m}"
        );
        assert_eq!(cur6, g.identity_id, "6-cycle did not return to [I] mod {m}");
        assert_eq!(prod6, GaussInt::POS_I, "6-cycle holonomy != +i mod {m}");

        // Reverse 6-cycle along exact reversed path.
        let mut prod6_rev = GaussInt::ONE;
        for step in (0..cycle6.len()).rev() {
            let from = path6[step + 1];
            let to = path6[step];
            prod6_rev = prod6_rev.mul(g.entry_gauss(from, to, WeightScheme::Chiral));
        }
        assert_eq!(prod6_rev, GaussInt::NEG_I, "reverse 6-cycle holonomy != -i mod {m}");

        println!(
            "[PASS] R2-Test 2 (m={m}): 3-cycle -> I (holonomy +1); 6-cycle -> -I == [I] (holonomy +i, reverse -i)."
        );
    }
}

#[test]
fn test_r2_3_curvature_immunity_cauchy_picket_fence() {
    // Deterministic 2,000-level heavy-tailed Cauchy distorted picket fence with 3x scale mismatch
    // and ZERO true fluctuations.
    let n = 2000usize;
    let evals: Vec<f64> = (0..n)
        .map(|j| {
            let arg = 1.35 * (2.0 * (j as f64) - 1999.0) / 1999.0;
            3.0 * arg.tan()
        })
        .collect();
    assert!(evals.windows(2).all(|w| w[0] < w[1]));

    // 1. Verify Round 1's degree-5 polynomial unfolding fails catastrophically on this Cauchy picket fence:
    //    both on the full 2,000-level spectrum AND on the middle 70% bulk (where a spurious slope > GUE 1/pi^2
    //    and > 5-level staircase deviation emerge despite ZERO true spectral fluctuations).
    let nv_p5_full = compute_number_variance(&evals);
    let (i_start, i_end) = bulk_slice_indices(n);
    let bulk = &evals[i_start..=i_end];
    let nv_p5_bulk = compute_number_variance(bulk);
    assert!(
        nv_p5_full.slope > 10.0 && nv_p5_full.unfolding_max_abs_dev > 50.0,
        "Expected catastrophic P_5 blow-up on full Cauchy picket fence, got slope={}, max_dev={}",
        nv_p5_full.slope,
        nv_p5_full.unfolding_max_abs_dev
    );
    assert!(
        nv_p5_bulk.slope > 0.10132 && nv_p5_bulk.unfolding_max_abs_dev > 5.0,
        "Expected spurious P_5 failure on 70% bulk Cauchy picket fence, got slope={}, max_dev={}",
        nv_p5_bulk.slope,
        nv_p5_bulk.unfolding_max_abs_dev
    );

    // 2. Verify Round 2's Cayley-phase W_theta(k) stays < 0.01 across ALL k in 1..=12.
    let rk_b = rk_benchmarks();
    let lr = compute_long_range_stats(&evals, false, &rk_b);
    let max_w_theta = lr
        .w_points
        .iter()
        .map(|p| p.w_theta)
        .fold(0.0f64, f64::max);
    for pt in &lr.w_points {
        assert!(
            pt.w_theta < 0.01,
            "W_theta({}) = {} exceeded 0.01 on zero-fluctuation Cauchy picket fence!",
            pt.k,
            pt.w_theta
        );
    }

    println!(
        "[PASS] R2-Test 3 (Cauchy picket fence, 3x scale mismatch): Round 1 P_5 failed (full: slope={:.3}, max_dev={:.2}, mono={}; 70% bulk: slope={:.4} > GUE 0.1013, max_dev={:.2}); Round 2 max_{{k=1..12}} W_theta(k) = {:.3e} < 0.01 (slope_W = {:.3e}).",
        nv_p5_full.slope,
        nv_p5_full.unfolding_max_abs_dev,
        nv_p5_full.unfolding_monotonic,
        nv_p5_bulk.slope,
        nv_p5_bulk.unfolding_max_abs_dev,
        max_w_theta,
        lr.slope_w
    );
}

#[test]
fn test_r2_4_quadrature_and_w_benchmarks_sanity() {
    let r_poi_1 = quad_r_poi(1);
    let r_poi_2 = quad_r_poi(2);
    assert!(
        (r_poi_1 - R_POISSON).abs() < 1e-7,
        "r_Poi^(1) = {r_poi_1} vs exact {R_POISSON}"
    );
    assert!(
        (r_poi_2 - 0.5).abs() < 1e-7,
        "r_Poi^(2) = {r_poi_2} vs exact 0.5"
    );

    let r_tek_goe_1 = quad_r_tekur(1, 1);
    let r_tek_gue_1 = quad_r_tekur(1, 2);
    assert!((r_tek_goe_1 - 0.53590).abs() < 1e-4, "Tekur GOE k=1 = {r_tek_goe_1}");
    assert!((r_tek_gue_1 - 0.60266).abs() < 1e-4, "Tekur GUE k=1 = {r_tek_gue_1}");

    let rk_b = rk_benchmarks();
    for i in 0..rk_b.len() {
        let pt = &rk_b[i];
        assert!(pt.r_poi.is_finite() && pt.r_tekur_goe.is_finite() && pt.r_tekur_gue.is_finite());
        assert!(
            pt.r_poi < pt.r_tekur_goe && pt.r_tekur_goe < pt.r_tekur_gue && pt.r_tekur_gue < 1.0,
            "Ordering violation at k={}: {:?}",
            pt.k,
            pt
        );
        if i > 0 {
            assert!(pt.r_poi > rk_b[i - 1].r_poi);
            assert!(pt.r_tekur_goe > rk_b[i - 1].r_tekur_goe);
            assert!(pt.r_tekur_gue > rk_b[i - 1].r_tekur_gue);
        }
    }

    let wb = w_benchmarks();
    assert!((w_poi_exact(10) - 900.0 / 155.0).abs() < 1e-14);
    assert!((wb[11].w_poi - 1296.0 / 185.0).abs() < 1e-14);

    println!(
        "[PASS] R2-Test 4 (Benchmarks): r_Poi^(1)={r_poi_1:.8} (err={:.2e}), r_Poi^(2)={r_poi_2:.8} (err={:.2e}), Tekur k=1 GOE={r_tek_goe_1:.5} / GUE={r_tek_gue_1:.5}; all k=1..8 finite & ordered.",
        (r_poi_1 - R_POISSON).abs(),
        (r_poi_2 - 0.5).abs()
    );
}

#[test]
fn test_r2_5_repeatability_and_round1_sha256_integrity() {
    // 1. Bit-identical repeatability on composite ring m = 16 (2^4, zero odd primes).
    let g16 = CompositeRingGraph::new(16);
    let cut16 = composite_cut_ring(&g16);
    let run1 = schur_fold_ring_and_eigenvalues(&g16, &cut16, WeightScheme::Chiral);
    let run2 = schur_fold_ring_and_eigenvalues(&g16, &cut16, WeightScheme::Chiral);
    let max_diff = run1
        .h_eff_eigenvalues
        .iter()
        .zip(run2.h_eff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert_eq!(max_diff, 0.0, "m=16 composite ring run was not bit-identical!");

    // 2. Verify every Round 1 file retains its exact frozen Round 1 SHA-256 checksum.
    let expected_round1_hashes: [(&str, &str); 12] = [
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("src/group.rs", "f8f18b6a3e3fed3534326269a70967b0a855b633622450f4f870555aaca1d50b"),
        ("src/schur.rs", "d85e12addca0d53a9eb1d0422c73a7bcc723377752062005da426f6bbd5f8775"),
        ("src/stats.rs", "12e175d79eac14284822bfcf44c07eeb4aff0c633d156e11ed1de8c582af782b"),
        ("src/main.rs", "020786344d959cf1bbbfc7a97365f1b79a1c6555c54c4ff8ed652c904f47c97d"),
        ("tests/preflight.rs", "37fe6620f79714d8a0beb436515f27e35e5301f7de9e27798e5e618a618044fe"),
        ("results/ablation_metrics.json", "e049dbad3413c99167e9e6f42de681de4577bd85b8ac8f3c74ac4e9acb8fdec0"),
        ("results/ablation_summary.csv", "551e1e0239a79d28c8727ecd284eff073d36c33ae311ddcdab51b1ffe34de672"),
        ("results/number_variance_curves.csv", "d501cc745ee5e94299577a67932897da484919248132babd8d1922d7d1b29d59"),
        ("logs/execution.log", "cf2c4215cddc6279ae81c516744b87701008e76a01ff435435874317e239aa47"),
    ];

    for &(rel_path, expected_hex) in &expected_round1_hashes {
        let out = Command::new("sha256sum")
            .arg(rel_path)
            .output()
            .expect("Failed to run sha256sum");
        assert!(out.status.success(), "sha256sum failed on {rel_path}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let actual_hex = stdout.split_whitespace().next().unwrap_or("");
        assert_eq!(
            actual_hex, expected_hex,
            "Round 1 integrity violation: {rel_path} checksum changed!"
        );
    }

    println!(
        "[PASS] R2-Test 5: m=16 repeat max_diff = {max_diff:.3e} (bit-identical, res={:.3e}); all 12 Round 1 SHA-256 checksums verified UNCHANGED.",
        run1.solver_rel_residual
    );
}
