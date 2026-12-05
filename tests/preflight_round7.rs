#[allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../src/round7/mod.rs"]
mod round7;

use std::fs;
use std::process::Command;

use incommensurate_cut_experiment::group::{incommensurate_cut, PslGraph, WeightScheme};
use incommensurate_cut_experiment::schur::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use incommensurate_cut_experiment::stats::compute_gap_ratio_stats;
use round2::composite::{composite_cut_ring, CompositeRingGraph};
use round2::long_range::{compute_long_range_stats, rk_benchmarks};
use round7::diagnostics::{
    compute_combined_split_w_stats, compute_subband_w_stats, full_bulk_eigenvalues_neighbors,
    min_dist_to_e0, schur_fold_at_e0, split_heff_bulk_at_e0,
};

const FROZEN_75_FILES: [(&str, &str); 75] = [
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
    ("src/round6/mod.rs", "fb657b07ec61d3cabb775aea640da57b0b5282b5c937c39320c9005619005263"),
    ("src/round6/crystal3d.rs", "57ca6cccf4f0455d10b78d6a776d1b392a3e55bf653c85e84e3800c48fddf9a6"),
    ("src/round6/odd_trace.rs", "cc1c98546e2624a9498b8794b79cc814b09e1e46a4723b61abb5c288edb6224c"),
    ("src/bin/round6.rs", "9e7d2cc10f7dcf5436f8de0450c06aa75abc6ef3d07a0766ddcf3967270ede59"),
    ("tests/preflight_round6.rs", "dad481eb2eab19fc86676a3d9ea4c0b2a4a31e4014521bbf554b3126c3600353"),
    ("results/round6_metrics.json", "a7e48c7b9078cf0e056e8075359090cda7afd3d16300748fa182baad5b8662f3"),
    ("results/round6_summary.csv", "18700e34a10574dc52a477b2d01fff1bb822a34090726be2763f4cabb1ca10e2"),
    ("results/round6_W_curves.csv", "f745d5f1f6498fc967b841159f9093be900d1d2dac0a57af244a8a81ea6ecc45"),
    ("logs/round6_lean_execution.log", "6ada60a176c23e596e6d4e7304ff34072928bb6f6987238f8f42ada93732dde6"),
    ("REVIEW_PACKET_ROUND6_LEAN.md", "70a43a9a8e0a7218c53b9f7f3b7ab535114b6137725a071c2c5e908bc44545e9"),
    ("lean/lean-toolchain", "3aac669c7a910ec2389f4e4f921b605adf6ebf2d1e0c9b9cd0be4d33f3f5db71"),
    ("lean/lakefile.toml", "e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43"),
    ("lean/IncommensurateCut.lean", "dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b"),
    ("lean/IncommensurateCut/ArithmeticResolvent.lean", "c4fc198e2530e70c9cc9bf5df8a7340517155308db50238f4e00509e432c27ac"),
    ("lean/IncommensurateCut/SchurScarBound.lean", "76fa418e49a3dfb0214b31ec402272be23f8773b55548e2b8005c60a4a7754bf"),
    ("lean/IncommensurateCut/CutRankHolography.lean", "104f4e0c8ee00b386caf2799ac9f957ef0b85b63c13395bd22a648d22fc2ba84"),
    ("lean/IncommensurateCut/CommensurateSymmetry.lean", "34cdd3c59a857617db8d2e7bdd1b50993cb6ff4ec12724f70ef0b31616540332"),
    ("lean/Main.lean", "ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3"),
    ("lean/.gitignore", "21dc845fc2cb9493ccfe6b8714a37e9830f775ba3f49272fdd05ebeb712815a4"),
    ("lean/lake-manifest.json", "b5f51a15b8317b5d37dab2365f33f9eb3670135db56ac5b69ac2225519fc4a67"),
];

#[test]
fn test_scar_bound_and_split_band_sanity() {
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    for scheme in [WeightScheme::Real, WeightScheme::Chiral] {
        let (h_evals, _) = full_bulk_eigenvalues_neighbors(&g13.neighbors, scheme);
        let d_h = min_dist_to_e0(&h_evals, E0_SHIFT);
        let fold = schur_fold_at_e0(&g13.neighbors, &cut13, scheme, E0_SHIFT, true);
        assert!(fold.solver_rel_residual < MAX_SOLVER_RESIDUAL);
        let heff_evals = fold.h_eff_eigenvalues.as_ref().unwrap();
        let d_heff = min_dist_to_e0(heff_evals, E0_SHIFT);
        assert!(
            d_heff + 1e-12 >= d_h,
            "Scar bound violated on PSL(2,F_13) {:?}: d_heff={} < d_h={}",
            scheme,
            d_heff,
            d_h
        );
        let (lo, hi) = split_heff_bulk_at_e0(heff_evals, E0_SHIFT);
        let s_lo = compute_subband_w_stats(&lo);
        let s_hi = compute_subband_w_stats(&hi);
        let s_comb = compute_combined_split_w_stats(&lo, &hi);
        assert!(s_lo.slope_w.is_finite() && s_hi.slope_w.is_finite() && s_comb.slope_w.is_finite());
        println!(
            "PSL(2,F_13) {:?}: d_H={:.6}, d_Heff={:.6}, split slope={:.4}±{:.4}",
            scheme, d_h, d_heff, s_comb.slope_w, s_comb.se_jack_slope_w
        );
    }

    let g16 = CompositeRingGraph::new(16);
    let cut16 = composite_cut_ring(&g16);
    let (h16, _) = full_bulk_eigenvalues_neighbors(&g16.neighbors, WeightScheme::Chiral);
    let d_h16 = min_dist_to_e0(&h16, E0_SHIFT);
    let fold16 = schur_fold_at_e0(&g16.neighbors, &cut16, WeightScheme::Chiral, E0_SHIFT, true);
    let d_heff16 = min_dist_to_e0(fold16.h_eff_eigenvalues.as_ref().unwrap(), E0_SHIFT);
    assert!(d_heff16 + 1e-12 >= d_h16);
    println!(
        "SL(2,Z/16Z)/{{+-I}} Chiral: d_H={:.6}, d_Heff={:.6}",
        d_h16, d_heff16
    );
}

#[test]
fn test_bit_identical_repeatability_neg_third() {
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let e0 = -1.0 / 3.0;
    let run1 = schur_fold_at_e0(&g13.neighbors, &cut13, WeightScheme::Chiral, e0, false);
    let run2 = schur_fold_at_e0(&g13.neighbors, &cut13, WeightScheme::Chiral, e0, false);
    assert!(run1.solver_rel_residual < MAX_SOLVER_RESIDUAL);
    let max_diff_sig = run1
        .sigma_dr_eigenvalues
        .iter()
        .zip(run2.sigma_dr_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    let max_diff_diag = run1
        .sigma_diag_eigenvalues
        .iter()
        .zip(run2.sigma_diag_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert_eq!(max_diff_sig, 0.0, "Non-zero diff on Sigma_dR at E0=-1/3");
    assert_eq!(max_diff_diag, 0.0, "Non-zero diff on Sigma_diag at E0=-1/3");
    println!(
        "Bit-identical repeatability at E_0=-1/3 on PSL(2,F_13): max_diff_sig={:.3e}, max_diff_diag={:.3e}, res={:.2e}",
        max_diff_sig, max_diff_diag, run1.solver_rel_residual
    );
}

#[test]
fn test_exact_agreement_at_half_with_rounds_2_and_4() {
    let rk_bench = rk_benchmarks();

    // Parse frozen Round 2 and Round 4 JSON outputs to verify < 1e-12 agreement at E_0 = 0.5.
    let r2: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("results/round2_metrics.json").unwrap()).unwrap();
    let r4: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("results/round4_metrics.json").unwrap()).unwrap();

    // Check PSL(2, F_13) D_chiral_inc
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let fold13 = schur_fold_at_e0(&g13.neighbors, &cut13, WeightScheme::Chiral, E0_SHIFT, true);
    let (sig13_gap, _) = compute_gap_ratio_stats(&fold13.sigma_dr_eigenvalues, true);
    let sig13_lr = compute_long_range_stats(&fold13.sigma_dr_eigenvalues, true, &rk_bench);
    let (diag13_gap, _) = compute_gap_ratio_stats(&fold13.sigma_diag_eigenvalues, true);
    let diag13_lr = compute_long_range_stats(&fold13.sigma_diag_eigenvalues, true, &rk_bench);

    let r2_rec = r2["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| {
            x["group_label"] == "PSL(2,F_13)"
                && x["condition"] == "D_chiral_inc"
                && x["observable"] == "Sigma_dR"
        })
        .expect("Missing PSL(2,F_13) D_chiral_inc Sigma_dR in round2_metrics.json");

    let r2_slope = r2_rec["long_range"]["slope_w"].as_f64().unwrap();
    let r2_r = r2_rec["gap_stats_raw"]["mean_r"].as_f64().unwrap();
    assert!(
        (sig13_lr.slope_w - r2_slope).abs() < 1e-12,
        "PSL(2,F_13) Sigma_dR slope mismatch vs Round 2: {} vs {}",
        sig13_lr.slope_w,
        r2_slope
    );
    assert!(
        (sig13_gap.mean_r - r2_r).abs() < 1e-12,
        "PSL(2,F_13) Sigma_dR <r> mismatch vs Round 2: {} vs {}",
        sig13_gap.mean_r,
        r2_r
    );

    let r4_fold = r4["folds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["group_label"] == "PSL(2,F_13)" && x["condition"] == "D_chiral_inc")
        .expect("Missing PSL(2,F_13) D_chiral_inc in round4_metrics.json");
    let r4_diag_slope = r4_fold["sigma_diag"]["long_range"]["slope_w"].as_f64().unwrap();
    let r4_diag_r = r4_fold["sigma_diag"]["gap_stats"]["mean_r"].as_f64().unwrap();
    assert!(
        (diag13_lr.slope_w - r4_diag_slope).abs() < 1e-12,
        "PSL(2,F_13) Sigma_diag slope mismatch vs Round 4: {} vs {}",
        diag13_lr.slope_w,
        r4_diag_slope
    );
    assert!(
        (diag13_gap.mean_r - r4_diag_r).abs() < 1e-12,
        "PSL(2,F_13) Sigma_diag <r> mismatch vs Round 4: {} vs {}",
        diag13_gap.mean_r,
        r4_diag_r
    );

    // Check SL(2, Z/16Z)/{+-I} D_comp_ring
    let g16 = CompositeRingGraph::new(16);
    let cut16 = composite_cut_ring(&g16);
    let fold16 = schur_fold_at_e0(&g16.neighbors, &cut16, WeightScheme::Chiral, E0_SHIFT, false);
    let (sig16_gap, _) = compute_gap_ratio_stats(&fold16.sigma_dr_eigenvalues, true);
    let sig16_lr = compute_long_range_stats(&fold16.sigma_dr_eigenvalues, true, &rk_bench);

    let r4_16 = r4["folds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["modulus"] == 16 && x["condition"] == "D_comp_ring")
        .expect("Missing m=16 D_comp_ring in round4_metrics.json");
    let r4_16_slope = r4_16["sigma_raw"]["long_range"]["slope_w"].as_f64().unwrap();
    let r4_16_r = r4_16["sigma_raw"]["gap_stats"]["mean_r"].as_f64().unwrap();
    assert!((sig16_lr.slope_w - r4_16_slope).abs() < 1e-12);
    assert!((sig16_gap.mean_r - r4_16_r).abs() < 1e-12);

    println!(
        "Exact E_0=0.5 agreement vs Rounds 2 & 4 PASSED (< 1e-12): PSL13 |d_sl|={:.2e}, diag |d_sl|={:.2e}, m16 |d_sl|={:.2e}",
        (sig13_lr.slope_w - r2_slope).abs(),
        (diag13_lr.slope_w - r4_diag_slope).abs(),
        (sig16_lr.slope_w - r4_16_slope).abs(),
    );
}

#[test]
fn test_all_75_prior_round1_to_6_and_lean_files_unchanged() {
    for &(rel, expected) in &FROZEN_75_FILES {
        let out = Command::new("sha256sum")
            .arg(rel)
            .output()
            .unwrap_or_else(|e| panic!("Failed to run sha256sum on {rel}: {e}"));
        assert!(out.status.success(), "sha256sum failed on {rel}");
        let stdout = String::from_utf8(out.stdout).unwrap();
        let actual = stdout.split_whitespace().next().unwrap();
        assert_eq!(
            actual, expected,
            "INTEGRITY VIOLATION: {rel} changed (actual={actual}, expected={expected})"
        );
    }
    println!(
        "Verified all {} frozen Round 1-6 + Lean 4 files 100% SHA-256 UNCHANGED.",
        FROZEN_75_FILES.len()
    );
}
