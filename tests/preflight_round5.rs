#[allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../src/round3/mod.rs"]
mod round3;

#[allow(dead_code)]
#[path = "../src/round4/mod.rs"]
mod round4;

#[allow(dead_code)]
#[path = "../src/round5/mod.rs"]
mod round5;

use std::process::Command;

use faer::{c64, Mat};
use incommensurate_cut_experiment::group::{
    incommensurate_cut, GaussInt, GenId, PslGraph, WeightScheme,
};
use round2::composite::CompositeRingGraph;
use round2::long_range::rk_benchmarks;
use round5::amenable::{
    p3_cut, p3_generator, rot_c3, verify_cayley_graph_structure, walk_holonomy, Heis3Graph,
    P3Elem, P3Graph,
};
use round5::dirichlet::{
    assemble_dirichlet_submatrix_c64, audit_cut_topology, run_dirichlet_subgraph,
};
use round5::fold_r5::run_round5_schur_fold;

#[test]
fn test_r5_1_p3_wallpaper_group_algebra_and_local_3cycle_holonomies() {
    for m in [20u32, 28, 36, 44] {
        // Verify R^3 == I on all pairs in a deterministic grid.
        for u in 0..m {
            for v in (0..m).step_by(3) {
                let (u1, v1) = rot_c3(u, v, 1, m);
                let (u2, v2) = rot_c3(u1, v1, 1, m);
                let (u3, v3) = rot_c3(u2, v2, 1, m);
                assert_eq!((u3, v3), (u, v), "R^3 != I at m={m}, ({u},{v})");
                assert_eq!(rot_c3(u, v, 2, m), (u2, v2));
            }
        }

        // Verify generator inverses & group associativity spot-checks.
        for g in GenId::ALL {
            let a = p3_generator(g, m);
            let b = p3_generator(g.inverse(), m);
            assert_eq!(a.mul(b, m), P3Elem::identity());
            assert_eq!(b.mul(a, m), P3Elem::identity());
        }
        let samples = [
            P3Elem::new(1, 2, 1),
            P3Elem::new(3, m - 1, 2),
            P3Elem::new(m - 2, 5, 1),
            P3Elem::new(7, 4, 0),
        ];
        for &a in &samples {
            for &b in &samples {
                for &c in &samples {
                    assert_eq!(a.mul(b, m).mul(c, m), a.mul(b.mul(c, m), m));
                }
            }
        }

        let g = P3Graph::new(m);
        let expected_n = 3 * (m as usize) * (m as usize);
        assert_eq!(g.n(), expected_n);

        // Connectivity, 6-regularity, zero self-loops, exact Hermiticity (Chiral & Real).
        let (visited, ecc) = verify_cayley_graph_structure(&g.neighbors, WeightScheme::Chiral);
        assert_eq!(visited, expected_n);
        verify_cayley_graph_structure(&g.neighbors, WeightScheme::Real);

        // Verify Tr(H) == 0 (no self-loops) and exact local 3-cycle holonomies at every vertex.
        let mut tr_h3_re = 0i64;
        let mut tr_h3_im = 0i64;
        for u in 0..g.n() {
            let (end1, hol1) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G1, GenId::G2, GenId::G3Inv],
                WeightScheme::Chiral,
            );
            assert_eq!(end1, u);
            assert_eq!(hol1, GaussInt::ONE);

            let (end2, hol2) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G2, GenId::G2, GenId::G2],
                WeightScheme::Chiral,
            );
            assert_eq!(end2, u);
            assert_eq!(hol2, GaussInt::NEG_I);

            let (end2r, hol2r) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G2Inv, GenId::G2Inv, GenId::G2Inv],
                WeightScheme::Chiral,
            );
            assert_eq!(end2r, u);
            assert_eq!(hol2r, GaussInt::POS_I);

            let (end3, hol3) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G3, GenId::G3, GenId::G3],
                WeightScheme::Chiral,
            );
            assert_eq!(end3, u);
            assert_eq!(hol3, GaussInt::NEG_I);

            let (end3r, hol3r) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G3Inv, GenId::G3Inv, GenId::G3Inv],
                WeightScheme::Chiral,
            );
            assert_eq!(end3r, u);
            assert_eq!(hol3r, GaussInt::POS_I);

            // Spot-accumulate Tr(H^3) at vertex 0 (all vertices are transitive).
            if u == 0 {
                for &(v1, g1) in &g.neighbors[0] {
                    let w1 = WeightScheme::Chiral.weight_gauss(g1);
                    for &(v2, g2) in &g.neighbors[v1] {
                        let w12 = w1.mul(WeightScheme::Chiral.weight_gauss(g2));
                        for &(v3, g3) in &g.neighbors[v2] {
                            if v3 == 0 {
                                let w123 = w12.mul(WeightScheme::Chiral.weight_gauss(g3));
                                tr_h3_re += w123.re as i64;
                                tr_h3_im += w123.im as i64;
                            }
                        }
                    }
                }
            }
        }
        assert!(tr_h3_re > 0 && tr_h3_im == 0, "Expected Tr(H^3) > 0 real, got ({tr_h3_re}, {tr_h3_im})");
        println!(
            "[PASS] R5-Test 1 (p3_{m}): N={expected_n}, connected, 6-reg, ecc={ecc}, (H^3)_{{0,0}}={tr_h3_re} > 0, [G1,G2,G3Inv]=+1, [G2^3]=[G3^3]=-i (rev +i)."
        );
    }
}

#[test]
fn test_r5_2_heisenberg_nilpotent_algebra_and_5plaquette_holonomy() {
    for m in [12u32, 16] {
        let g = Heis3Graph::new(m);
        let expected_n = (m as usize) * (m as usize) * (m as usize);
        assert_eq!(g.n(), expected_n);

        let (visited, ecc) = verify_cayley_graph_structure(&g.neighbors, WeightScheme::Chiral);
        assert_eq!(visited, expected_n);
        verify_cayley_graph_structure(&g.neighbors, WeightScheme::Real);

        // Verify local 5-plaquette [G2, G1, G2, G1, G3Inv] == +i and reverse == -i at every vertex.
        let word_fwd = [GenId::G2, GenId::G1, GenId::G2, GenId::G1, GenId::G3Inv];
        let word_rev = [GenId::G3, GenId::G1Inv, GenId::G2Inv, GenId::G1Inv, GenId::G2Inv];
        for u in 0..g.n() {
            let (end_f, hol_f) =
                walk_holonomy(&g.neighbors, u, &word_fwd, WeightScheme::Chiral);
            assert_eq!(end_f, u);
            assert_eq!(hol_f, GaussInt::POS_I);

            let (end_r, hol_r) =
                walk_holonomy(&g.neighbors, u, &word_rev, WeightScheme::Chiral);
            assert_eq!(end_r, u);
            assert_eq!(hol_r, GaussInt::NEG_I);
        }

        println!(
            "[PASS] R5-Test 2 (Heis_3(Z/{m}Z)): N={expected_n}, connected, 6-reg, ecc={ecc}, 5-plaquette [G2,G1,G2,G1,G3Inv]=+i (rev -i) at all {expected_n} vertices."
        );
    }
}

#[test]
fn test_r5_3_track2_m28_control_e_submatrix_and_bit_repeatability() {
    // 1. SL(2, Z/28Z)/{+-I} exact N = 8064, connected, 6-regular.
    let g28 = CompositeRingGraph::new(28);
    assert_eq!(g28.n(), 8064);
    let (visited28, ecc28) = verify_cayley_graph_structure(&g28.neighbors, WeightScheme::Chiral);
    assert_eq!(visited28, 8064);

    // 2. Control E H_RR_gc exact submatrix match & 2-core invariant at q = 13.
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let m13 = cut13.m();
    let topo13 = audit_cut_topology(&g13.neighbors, &cut13);

    // Build explicit full M x M H_RR.
    let mut h_rr_full = Mat::<c64>::zeros(m13, m13);
    for i_r in 0..m13 {
        let u = cut13.r_verts[i_r];
        for &(v, gen) in &g13.neighbors[u] {
            if cut13.is_in_r[v] {
                h_rr_full[(i_r, cut13.pos_in_side[v])] = WeightScheme::Chiral.weight_c64(gen);
            }
        }
    }

    let h_gc = assemble_dirichlet_submatrix_c64(
        &g13.neighbors,
        &cut13,
        &topo13.r_gc_indices,
        WeightScheme::Chiral,
    );
    let mut max_diff = 0.0f64;
    for (sj, &jr) in topo13.r_gc_indices.iter().enumerate() {
        for (si, &ir) in topo13.r_gc_indices.iter().enumerate() {
            let d = h_gc[(si, sj)] - h_rr_full[(ir, jr)];
            let mag = (d.re * d.re + d.im * d.im).sqrt();
            if mag > max_diff {
                max_diff = mag;
            }
        }
    }
    assert_eq!(max_diff, 0.0, "H_RR_gc submatrix diff != 0.0");

    // Verify every vertex in R_2core has induced degree >= 2 inside R_2core.
    let h_2c = assemble_dirichlet_submatrix_c64(
        &g13.neighbors,
        &cut13,
        &topo13.r_2core_indices,
        WeightScheme::Chiral,
    );
    for i in 0..topo13.m_2core {
        let mut deg = 0usize;
        for j in 0..topo13.m_2core {
            let z = h_2c[(i, j)];
            if z.re * z.re + z.im * z.im > 0.5 {
                deg += 1;
            }
        }
        assert!(deg >= 2, "R_2core vertex {i} has degree {deg} < 2");
    }

    // 3. Bit-identical repeatability on q=13 H_RR_gc and p3_20 full fold.
    let rk_b = rk_benchmarks();
    let run_gc_1 = run_dirichlet_subgraph(
        "H_RR_gc",
        &g13.neighbors,
        &cut13,
        &topo13.r_gc_indices,
        WeightScheme::Chiral,
        true,
        &rk_b,
    );
    let run_gc_2 = run_dirichlet_subgraph(
        "H_RR_gc",
        &g13.neighbors,
        &cut13,
        &topo13.r_gc_indices,
        WeightScheme::Chiral,
        true,
        &rk_b,
    );
    assert_eq!(run_gc_1.gap_stats.mean_r, run_gc_2.gap_stats.mean_r);
    assert_eq!(
        run_gc_1.long_range.as_ref().unwrap().slope_w,
        run_gc_2.long_range.as_ref().unwrap().slope_w
    );
    assert_eq!(
        run_gc_1.eigen_stats.i2_tilde_mean,
        run_gc_2.eigen_stats.i2_tilde_mean
    );

    let g_p3 = P3Graph::new(20);
    let cut_p3 = p3_cut(&g_p3);
    let sf1 = run_round5_schur_fold(&g_p3.neighbors, &cut_p3, WeightScheme::Chiral, true, &rk_b);
    let sf2 = run_round5_schur_fold(&g_p3.neighbors, &cut_p3, WeightScheme::Chiral, true, &rk_b);
    assert_eq!(sf1.sigma_raw.gap_stats.mean_r, sf2.sigma_raw.gap_stats.mean_r);
    assert_eq!(sf1.sigma_diag.gap_stats.mean_r, sf2.sigma_diag.gap_stats.mean_r);
    assert_eq!(sf1.h_eff.gap_stats.mean_r, sf2.h_eff.gap_stats.mean_r);
    assert_eq!(
        sf1.h_eff.eigen_stats.i2_tilde_mean,
        sf2.h_eff.eigen_stats.i2_tilde_mean
    );

    println!(
        "[PASS] R5-Test 3: SL(2,Z/28Z)/{{+-I}} N=8064 connected 6-reg (ecc={ecc28}); q=13 H_RR_gc exact submatrix diff=0.0 (M_gc={}, M_2core={} all deg>=2); bit-identical repeatability = 0.000e0 on q=13 H_RR_gc & p3_20.",
        topo13.m_gc, topo13.m_2core
    );
}

#[test]
fn test_r5_4_all_44_prior_round1234_sha256_integrity() {
    let expected_hashes: [(&str, &str); 44] = [
        // Round 1 (13 files)
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("src/group.rs", "f8f18b6a3e3fed3534326269a70967b0a855b633622450f4f870555aaca1d50b"),
        ("src/schur.rs", "d85e12addca0d53a9eb1d0422c73a7bcc723377752062005da426f6bbd5f8775"),
        ("src/stats.rs", "12e175d79eac14284822bfcf44c07eeb4aff0c633d156e11ed1de8c582af782b"),
        ("src/main.rs", "020786344d959cf1bbbfc7a97365f1b79a1c6555c54c4ff8ed652c904f47c97d"),
        ("tests/preflight.rs", "37fe6620f79714d8a0beb436515f27e35e5301f7de9e27798e5e618a618044fe"),
        ("REVIEW_PACKET.md", "1d48605841af5f097d50dad68b6798e86dd70c6b978926343695b88e68b382d9"),
        ("results/ablation_metrics.json", "e049dbad3413c99167e9e6f42de681de4577bd85b8ac8f3c74ac4e9acb8fdec0"),
        ("results/ablation_summary.csv", "551e1e0239a79d28c8727ecd284eff073d36c33ae311ddcdab51b1ffe34de672"),
        ("results/number_variance_curves.csv", "d501cc745ee5e94299577a67932897da484919248132babd8d1922d7d1b29d59"),
        ("logs/execution.log", "cf2c4215cddc6279ae81c516744b87701008e76a01ff435435874317e239aa47"),
        // Round 2 (11 files)
        ("src/round2/mod.rs", "59dd6c519d3f422523696912845d4a4ff1627f9186250beb2fb60e8f97659150"),
        ("src/round2/long_range.rs", "b7a6a42948117164698c24adae6a7ac7c9da2c72fc55910d4e4da28ed5ee45c8"),
        ("src/round2/composite.rs", "4dc6b0231823552ee19541b515747848cb2cd5d95d916f028915d528822f828e"),
        ("src/bin/round2.rs", "a3d57e7107a3a41ab6d2a3dbc536acf9474ac1eba53856c68e327c7b96f0a21a"),
        ("tests/preflight_round2.rs", "8cc550c514bf677fb5c095d658f844ee6b70e8291f9ce1ee2c1b5256fa99a249"),
        ("REVIEW_PACKET_ROUND2.md", "13a6f087f92efecc5104aec15fa87e8a1bd1a9994b8b6076c85f8483bd2ab8ff"),
        ("results/round2_metrics.json", "05ed62479971ec6fbef972d2fa3873d4e5cb7b9df1e4b00fed445d4e208d5855"),
        ("results/round2_summary.csv", "f9a4eb824fbf0ab327c5ce13a062a8f2b2709f458004c6cdf818481737071924"),
        ("results/round2_W_curves.csv", "d0db55184ddd1f866587617d70675d7cb4f12ba17f012f312c27a393d54cefce"),
        ("results/round2_rk_curves.csv", "3b6c4fbd9bdc96640cd7e3f59f953de533629605d9808fb485991f8030fcf0f6"),
        ("logs/round2_execution.log", "f0626c39bd9b7cba094f8f001034b055379ebf2db220db42a3836486d89471b0"),
        // Round 3 (10 files)
        ("src/round3/mod.rs", "3766016d6294dab350e550ef15378e68c6aeaf4beea2d7e58e9c9fad08bc1958"),
        ("src/round3/eigen_stats.rs", "7b32b1c750c44c0a05c05eb6c4bb13f6532c4543aa95987dbff46db59db9587d"),
        ("src/round3/fold_evd.rs", "8dcfb6d9368b71766b9e1f7fb35174d93345ef38b06efb4a2dfadd02adf9e1a6"),
        ("src/bin/round3.rs", "279519c7a983d5a1dfca70b37878a891085d88ca429f870960fe8985b39dc1b1"),
        ("tests/preflight_round3.rs", "0dec72bb5668301bba712dbc4a2048d7eef85aa4d09a2c483352d40d6ba064f9"),
        ("REVIEW_PACKET_ROUND3.md", "9defc4aa4d4a5ad70eb90aa231a7fe8c8c6f65fa47cef303d3352eeabb5bd17d"),
        ("results/round3_metrics.json", "a3a27de62fb0f963c0eaca8345ff0b04696cb963cd8b1af3a6eb6b925e27347c"),
        ("results/round3_summary.csv", "fc1f6fa2abe90cf3eee4dad787470d21f964135c7be0a858ab13186738575626"),
        ("results/round3_pt_histograms.csv", "9cef693e9779ec2d580b2329537150ab81f19d6914c3170b747e394b93a85674"),
        ("logs/round3_execution.log", "27e1e878ab3c6a8fddc9316627133c8970e2f7e642a293651b3d714073d30b6f"),
        // Round 4 (10 files)
        ("src/round4/mod.rs", "b6311599608c1cbc2f758c46dc4af6d6e9ba7293fade0084508a78108949cc72"),
        ("src/round4/impedance.rs", "b078f73802deec7367baef3bd3788c46cb986e3ffd466b6758fa785ee9534704"),
        ("src/bin/round4.rs", "c4100200b79772533c99485a3310f280b7f9e23a026c25e46b4d43745193c128"),
        ("tests/preflight_round4.rs", "af802a20f3bf9357db949e0b7e7614cb890ef8bc5529150c6834e0f8e8ec1d2d"),
        ("REVIEW_PACKET_ROUND4.md", "73b8dbf47f0369fd1b08575e7625d052f0fb2971f47dfa837ef8d45926f8235a"),
        ("results/round4_metrics.json", "a599c277ece9aba420814afc33c2e7b1a5c5d81e6e408d72614d15d527420252"),
        ("results/round4_summary.csv", "28c93b6622a870051f2caa64c0f19289fbd24f5e8e3b6e58dff6a5f120a00883"),
        ("results/round4_W_curves.csv", "857e03d1651c00429e93eedf2221879b8acc3c6acd6367a97ecf9d0486782132"),
        ("results/round4_pt_histograms.csv", "020a118a6cd439fee0db500ffc7d07ae484b96f440f9de8c776e193964a17a20"),
        ("logs/round4_execution.log", "f5373275173a5eb751b0516c9412ee60cb23b8c9418f11ee44bd18067e750cc9"),
    ];

    for &(rel_path, expected_hex) in &expected_hashes {
        let out = Command::new("sha256sum")
            .arg(rel_path)
            .output()
            .expect("Failed to execute sha256sum");
        assert!(out.status.success(), "sha256sum failed on {rel_path}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let actual_hex = stdout.split_whitespace().next().unwrap_or("");
        assert_eq!(
            actual_hex, expected_hex,
            "Prior round integrity violation: {rel_path} checksum changed!"
        );
    }

    println!("[PASS] R5-Test 4: All 44 prior Round 1 (13), Round 2 (11), Round 3 (10), and Round 4 (10) files verified UNCHANGED via SHA-256.");
}
