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

#[allow(dead_code)]
#[path = "../src/round6/mod.rs"]
mod round6;

use std::process::Command;

use incommensurate_cut_experiment::group::{GaussInt, GenId, PslGraph, WeightScheme};
use round2::composite::CompositeRingGraph;
use round2::long_range::rk_benchmarks;
use round5::amenable::{verify_cayley_graph_structure, walk_holonomy, Heis3Graph, P3Graph};
use round5::dirichlet::run_dirichlet_subgraph;
use round5::fold_r5::run_round5_schur_fold;
use round6::crystal3d::{
    audit_both_sides, c3_generator, c3_planar_cut, c3_shear_cut, p3_shear_cut, rot3d, C3Elem,
    C3Graph,
};
use round6::odd_trace::{diag_power_gauss_i64, OddTraceAuditRow};

#[test]
fn test_r6_1_c3_3d_crystal_algebra_connectivity_and_holonomies() {
    for m in [8u32, 10, 12] {
        // Verify P^3 == I on all coordinate triples in a deterministic grid.
        for x in (0..m).step_by(2) {
            for y in (0..m).step_by(2) {
                for z in (0..m).step_by(2) {
                    let (x1, y1, z1) = rot3d(x, y, z, 1);
                    let (x2, y2, z2) = rot3d(x1, y1, z1, 1);
                    let (x3, y3, z3) = rot3d(x2, y2, z2, 1);
                    assert_eq!((x3, y3, z3), (x, y, z));
                    assert_eq!(rot3d(x, y, z, 2), (x2, y2, z2));
                }
            }
        }

        // Verify generator inverses & associativity spot-checks.
        for g in GenId::ALL {
            let a = c3_generator(g, m);
            let b = c3_generator(g.inverse(), m);
            assert_eq!(a.mul(b, m), C3Elem::identity());
            assert_eq!(b.mul(a, m), C3Elem::identity());
        }
        let samples = [
            C3Elem::new(1, 2, 3, 1),
            C3Elem::new(m - 1, 4, 2, 2),
            C3Elem::new(3, m - 2, 5, 0),
            C3Elem::new(2, 1, m - 1, 1),
        ];
        for &a in &samples {
            for &b in &samples {
                for &c in &samples {
                    assert_eq!(a.mul(b, m).mul(c, m), a.mul(b.mul(c, m), m));
                }
            }
        }

        let g = C3Graph::new(m);
        let expected_n = 3 * (m as usize) * (m as usize) * (m as usize);
        assert_eq!(g.n(), expected_n);

        let (visited, ecc) = verify_cayley_graph_structure(&g.neighbors, WeightScheme::Chiral);
        assert_eq!(visited, expected_n);
        verify_cayley_graph_structure(&g.neighbors, WeightScheme::Real);

        // Local 3-cycle holonomies at every vertex: [G1, G2, G3Inv] == +1, [G2^3] == -i (rev +i).
        for u in 0..g.n() {
            let (e1, h1) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G1, GenId::G2, GenId::G3Inv],
                WeightScheme::Chiral,
            );
            assert_eq!(e1, u);
            assert_eq!(h1, GaussInt::ONE);

            let (e2, h2) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G2, GenId::G2, GenId::G2],
                WeightScheme::Chiral,
            );
            assert_eq!(e2, u);
            assert_eq!(h2, GaussInt::NEG_I);

            let (e2r, h2r) = walk_holonomy(
                &g.neighbors,
                u,
                &[GenId::G2Inv, GenId::G2Inv, GenId::G2Inv],
                WeightScheme::Chiral,
            );
            assert_eq!(e2r, u);
            assert_eq!(h2r, GaussInt::POS_I);
        }

        // Exact (H^3)_{0,0} == +6 + 0i.
        let (d3_re, d3_im) = diag_power_gauss_i64(&g.neighbors, 0, 3, WeightScheme::Chiral);
        assert_eq!((d3_re, d3_im), (6, 0), "c3_{m}: expected (H^3)_{{0,0}} == +6, got ({d3_re}, {d3_im})");

        println!(
            "[PASS] R6-Test 1 (c3_{m}): N={expected_n}, connected, 6-reg, ecc={ecc}, [G1,G2,G3Inv]=+1, [G2^3]=-i (rev +i), (H^3)_{{0,0}}=+6."
        );
    }
}

#[test]
fn test_r6_2_exact_global_odd_trace_particle_hole_obstruction() {
    // 1. PSL(2, F_q) for q in {13, 17, 19, 23}: assert exact Tr(H^7) != 0 in Z[i].
    for q in [13u32, 17, 19, 23] {
        let g = PslGraph::new(q);
        let row7 = OddTraceAuditRow::compute(
            &format!("PSL(2,F_{q})"),
            q,
            &g.neighbors,
            7,
            WeightScheme::Chiral,
        );
        assert_eq!(row7.diag_im, 0);
        assert_ne!(
            row7.diag_re, 0,
            "PSL(2,F_{q}): Tr(H^7) unexpectedly vanished!"
        );
        // Also verify vertex-transitivity spot-check at vertex 1.
        let (v1_re, v1_im) = diag_power_gauss_i64(&g.neighbors, 1, 7, WeightScheme::Chiral);
        assert_eq!((v1_re, v1_im), (row7.diag_re, 0));
        println!(
            "[PASS] R6-Test 2 (PSL(2,F_{q})): (H^7)_{{0,0}} = {} (Tr(H^7) = {} != 0, global U H U^dag != -H proved).",
            row7.diag_re, row7.trace_re
        );
    }

    // 2. SL(2, Z/mZ)/{+-I} for m in {16, 20, 24, 28}: assert exact Tr(H^3) != 0.
    for m in [16u32, 20, 24, 28] {
        let g = CompositeRingGraph::new(m);
        let row3 = OddTraceAuditRow::compute(
            &format!("SL(2,Z/{m}Z)/{{+-I}}"),
            m,
            &g.neighbors,
            3,
            WeightScheme::Chiral,
        );
        assert_eq!(row3.diag_im, 0);
        assert_ne!(row3.diag_re, 0, "SL(2,Z/{m}Z)/{{+-I}}: Tr(H^3) == 0!");
        println!(
            "[PASS] R6-Test 2 (SL(2,Z/{m}Z)/{{+-I}}): (H^3)_{{0,0}} = {} (Tr(H^3) = {} != 0).",
            row3.diag_re, row3.trace_re
        );
    }

    // 3. c3_m for m in {8, 10, 12}: assert exact Tr(H^3) != 0.
    for m in [8u32, 10, 12] {
        let g = C3Graph::new(m);
        let row3 = OddTraceAuditRow::compute(
            &format!("c3_{m}"),
            m,
            &g.neighbors,
            3,
            WeightScheme::Chiral,
        );
        assert_eq!(row3.diag_re, 6);
        assert_eq!(row3.diag_im, 0);
    }

    // 4. Objective report on Heis_3(Z/12Z) for k = 3, 5, 7 (no assertion forcing non-zero).
    let gh = Heis3Graph::new(12);
    for k in [3usize, 5, 7] {
        let row = OddTraceAuditRow::compute("Heis_3(Z/12Z)", 12, &gh.neighbors, k, WeightScheme::Chiral);
        assert_eq!(row.diag_im, 0);
        println!(
            "[INFO] R6-Test 2 (Heis_3(Z/12Z) k={k}): (H^{k})_{{0,0}} = {} (Tr(H^{k}) = {}).",
            row.diag_re, row.trace_re
        );
    }
}

#[test]
fn test_r6_3_factorial_cuts_topology_and_bit_repeatability() {
    let rk_b = rk_benchmarks();

    // p3_20 sheared cut repeatability.
    let gp = P3Graph::new(20);
    let cut_p = p3_shear_cut(&gp);
    let topo_p = audit_both_sides(&gp.neighbors, &cut_p);
    assert_eq!(topo_p.m, 600);
    assert!(topo_p.b_over_m > 0.70, "Expected volume-law sheared cut on p3_20, got B/M={}", topo_p.b_over_m);

    let sf_p1 = run_round5_schur_fold(&gp.neighbors, &cut_p, WeightScheme::Chiral, true, &rk_b);
    let sf_p2 = run_round5_schur_fold(&gp.neighbors, &cut_p, WeightScheme::Chiral, true, &rk_b);
    assert_eq!(sf_p1.sigma_raw.gap_stats.mean_r, sf_p2.sigma_raw.gap_stats.mean_r);
    assert_eq!(sf_p1.h_eff.eigen_stats.i2_tilde_mean, sf_p2.h_eff.eigen_stats.i2_tilde_mean);

    // c3_8 planar vs sheared cut topology + repeatability.
    let gc = C3Graph::new(8);
    let cut_c_pl = c3_planar_cut(&gc);
    let cut_c_sh = c3_shear_cut(&gc);
    let topo_pl = audit_both_sides(&gc.neighbors, &cut_c_pl);
    let topo_sh = audit_both_sides(&gc.neighbors, &cut_c_sh);
    assert_eq!(topo_pl.m, 768);
    assert_eq!(topo_sh.m, 768);
    assert!(topo_sh.b_over_m > topo_pl.b_over_m);

    let d1 = run_dirichlet_subgraph(
        "H_RR_gc",
        &gc.neighbors,
        &cut_c_sh,
        &topo_sh.r_side.r_gc_indices,
        WeightScheme::Chiral,
        true,
        &rk_b,
    );
    let d2 = run_dirichlet_subgraph(
        "H_RR_gc",
        &gc.neighbors,
        &cut_c_sh,
        &topo_sh.r_side.r_gc_indices,
        WeightScheme::Chiral,
        true,
        &rk_b,
    );
    assert_eq!(d1.gap_stats.mean_r, d2.gap_stats.mean_r);
    assert_eq!(d1.eigen_stats.i2_tilde_mean, d2.eigen_stats.i2_tilde_mean);

    println!(
        "[PASS] R6-Test 3: p3_20 shear B/M={:.1}% (R_gc={}, E_gc={}); c3_8 planar B/M={:.1}% vs shear B/M={:.1}% (R_gc={}, E_gc={}); bit-identical repeat = 0.000e0.",
        100.0 * topo_p.b_over_m, topo_p.r_side.m_gc, topo_p.e_side.m_gc,
        100.0 * topo_pl.b_over_m, 100.0 * topo_sh.b_over_m, topo_sh.r_side.m_gc, topo_sh.e_side.m_gc
    );
}

#[test]
fn test_r6_4_all_55_prior_round12345_sha256_integrity() {
    let expected_hashes: [(&str, &str); 55] = [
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
        // Round 5 (11 files)
        ("src/round5/mod.rs", "6a5e8029b3844ee870109f469fd38f384d294c8461c1b04cf82a43b3dc9f3c44"),
        ("src/round5/amenable.rs", "66e0c867f24ae161d264ef6dfac34dcc1c8363b9627e90b6607ef27a5c39c284"),
        ("src/round5/dirichlet.rs", "2f10334a8979a6d34f054057cd09af2898185d3d8f4ff8c815eee039c5451e74"),
        ("src/round5/fold_r5.rs", "fcf3525beaecaf02bc4e7d63e712a750cf88c833899a945ba3bb6f4af250632c"),
        ("src/bin/round5.rs", "996a8f1a6e40879e5208529887aa36388b2d3a0bf1b763176399916b0a131d4d"),
        ("tests/preflight_round5.rs", "5a02e788878e2f6417cc91fc20e28260cbd435d340bf06c40092f4b96645c804"),
        ("REVIEW_PACKET_ROUND5.md", "f8434967c0e7127c35c384ba5f245a048cd6da1a5f27908f4670c44f66dd9981"),
        ("results/round5_metrics.json", "7665e1eae7241617a780f2b5d1109d23c55103fc85c8313b0b7b2b881e9dec05"),
        ("results/round5_summary.csv", "5683639063063dfb86620c17c808a4fbe5cc899dfa8b8a7b4703ee97b81e81c0"),
        ("results/round5_W_curves.csv", "6dace6f808e09c29882ee6a66934ee26b8f70484a15f98a9baacae8a9a0b8715"),
        ("logs/round5_execution.log", "d994aac68c803a3be816cb7263b9a54606ee5d6aeadac17e04f90db01f96af03"),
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

    println!("[PASS] R6-Test 4: All 55 prior Round 1 (13), Round 2 (11), Round 3 (10), Round 4 (10), and Round 5 (11) files verified UNCHANGED via SHA-256.");
}
