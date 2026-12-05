#![allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;
#[path = "../src/round3/mod.rs"]
mod round3;
#[path = "../src/round4/mod.rs"]
mod round4;
#[path = "../src/round5/mod.rs"]
mod round5;
#[path = "../src/round6/mod.rs"]
mod round6;
#[path = "../src/conj2/mod.rs"]
mod conj2;
#[path = "../src/conj2_r2/mod.rs"]
mod conj2_r2;
#[path = "../src/conj4/mod.rs"]
mod conj4;
#[path = "../src/conj4_r2/mod.rs"]
mod conj4_r2;

use std::process::Command;

use faer::{c64, Mat};
use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};

use conj2::weyl::build_c3_weyl;
use conj4::covers::{build_leray_cover_3d, build_psl_4fold_inc_cover};
use conj4::hodge::{HodgeEngine, SimplicialNerve};
use conj4::wilson::{
    compute_cech_flux_block_exact_c64, compute_cech_flux_direct_c64, compute_resolvent_induced,
    BareResolvent,
};
use conj4_r2::spectral::{
    direct_solve_pv_resolvent_induced, frob_diff_c64, frob_norm_c64, weights_bare, weights_pv,
    VerifiedHermitianEvd,
};

fn sha256_file(path: &str) -> String {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .expect("Failed to invoke sha256sum");
    assert!(out.status.success(), "sha256sum failed for {path}");
    let stdout = String::from_utf8(out.stdout).expect("Invalid UTF-8 from sha256sum");
    stdout
        .split_whitespace()
        .next()
        .expect("Empty sha256sum output")
        .to_string()
}

/// Pre-flight Test C4R2-1:
/// 1) On c3_8 Chiral Weyl, verify EVD-reconstructed G_eta(0.5) (eta = 0.25) and G(-6.5) match
///    direct `faer` linear solves to < 1e-13 Frobenius norm.
/// 2) Verify scalar-shift invariance Phi(G + 3.7 I) == Phi(G) to < 1e-12 across all 2816 triangles.
/// 3) Verify rank-2 uniform-patch coboundary theorem numerically: ||d_2 Phi||_2 < 1e-14.
#[test]
fn test_c4r2_1_evd_vs_direct_pv_offspec_shift_and_rank2_bianchi() {
    let g_c3_8 = build_c3_weyl(8, WeightScheme::Chiral);
    let n = g_c3_8.dim;
    let evd = VerifiedHermitianEvd::from_induced(&g_c3_8);

    // 1a. G_eta(0.5) at eta = 0.25: EVD vs direct ((H - 0.5 I)^2 + eta^2 I)^{-1} (H - 0.5 I).
    let g_pv_evd = evd.reconstruct_resolvent(&weights_pv(&evd.evals, 0.5, 0.25));
    let g_pv_dir = direct_solve_pv_resolvent_induced(&g_c3_8, 0.5, 0.25);
    let pv_abs_frob = frob_diff_c64(&g_pv_evd, &g_pv_dir);
    let pv_rel_frob = pv_abs_frob / frob_norm_c64(&g_pv_dir);
    assert!(
        pv_rel_frob < 1e-13 && pv_abs_frob < 1e-12,
        "EVD vs direct G_eta(0.5, eta=0.25) rel_frob={pv_rel_frob:.3e}, abs_frob={pv_abs_frob:.3e}"
    );

    // 1b. G(-6.5): EVD vs direct (H + 6.5 I)^{-1}.
    let g_off_evd = evd.reconstruct_resolvent(&weights_bare(&evd.evals, -6.5));
    let g_off_dir = match compute_resolvent_induced(&g_c3_8, -6.5) {
        BareResolvent::Complex { g, .. } => g,
        _ => unreachable!(),
    };
    let off_abs_frob = frob_diff_c64(&g_off_evd, &g_off_dir);
    let off_rel_frob = off_abs_frob / frob_norm_c64(&g_off_dir);
    assert!(
        off_rel_frob < 1e-13 && off_abs_frob < 1e-13,
        "EVD vs direct G(-6.5) rel_frob={off_rel_frob:.3e}, abs_frob={off_abs_frob:.3e}"
    );

    // 2. Scalar-shift invariance Phi(G + 3.7 I) == Phi(G) on c3_8 L=4 Leray cover.
    let cov = build_leray_cover_3d(&g_c3_8, 4);
    let nerve = SimplicialNerve::from_patches(n, &cov.patches);
    let engine = HodgeEngine::new(nerve);
    let (blocks, patch_blocks) = cov.atomic_blocks.as_ref().unwrap();

    let phi_base = compute_cech_flux_block_exact_c64(
        &g_pv_evd,
        &cov.patches,
        blocks,
        patch_blocks,
        &engine.nerve.s2,
    );
    let mut g_shifted = g_pv_evd.clone();
    for i in 0..n {
        g_shifted[(i, i)].re += 3.7;
    }
    let phi_shifted = compute_cech_flux_block_exact_c64(
        &g_shifted,
        &cov.patches,
        blocks,
        patch_blocks,
        &engine.nerve.s2,
    );
    let shift_max_err = phi_base
        .iter()
        .zip(phi_shifted.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert!(
        shift_max_err < 1e-12,
        "Scalar-shift invariance err = {shift_max_err:.3e} >= 1e-12"
    );

    // 3. Rank-2 uniform-patch coboundary theorem: construct two complex unit-modulus vectors u, v
    //    on PSL(2, F_13) 4-fold cover (every patch has exact size N/2 = 546, so <u|P_a|u> = 546/N = 1/2
    //    is strictly uniform across all 8 patches!) and verify ||d_2 Phi||_2 < 1e-14 while ||Phi||_2 > 0!
    let psl13 = PslGraph::new(13);
    let np = psl13.n();
    let inc_patches = build_psl_4fold_inc_cover(&psl13);
    let psl_nerve = SimplicialNerve::from_patches(np, &inc_patches);
    let psl_eng = HodgeEngine::new(psl_nerve);

    let inv_sqrt_n = 1.0 / (np as f64).sqrt();
    let mut u_vec = Vec::with_capacity(np);
    let mut v_vec = Vec::with_capacity(np);
    for i in 0..np {
        let th_u = 0.37 * (i as f64);
        let th_v = 1.13 * (i as f64) + 0.21 * ((i % 17) as f64);
        u_vec.push(c64::new(th_u.cos() * inv_sqrt_n, th_u.sin() * inv_sqrt_n));
        v_vec.push(c64::new(th_v.cos() * inv_sqrt_n, th_v.sin() * inv_sqrt_n));
    }
    let alpha = 2.5f64;
    let beta = -1.7f64;
    let mut g_rank2 = Mat::<c64>::zeros(np, np);
    for i in 0..np {
        for j in 0..np {
            let uv = u_vec[i] * u_vec[j].conj() * c64::new(alpha, 0.0)
                + v_vec[i] * v_vec[j].conj() * c64::new(beta, 0.0);
            g_rank2[(i, j)] = uv;
        }
    }
    let phi_r2 = compute_cech_flux_direct_c64(&g_rank2, &inc_patches, &psl_eng.nerve.s2);
    let hv_r2 = psl_eng.decompose(&phi_r2);
    assert!(
        hv_r2.report.phi_norm2 > 1e-4,
        "Rank-2 test flux should be non-trivial, got {:.3e}",
        hv_r2.report.phi_norm2
    );
    assert!(
        hv_r2.report.bianchi_norm2 < 1e-14,
        "Rank-2 uniform-patch ||d_2 Phi||_2 = {:.3e} >= 1e-14",
        hv_r2.report.bianchi_norm2
    );

    println!(
        "Pre-flight C4R2-1 PASSED: pv_rel_frob={:.2e} (abs={:.2e}), offspec_rel_frob={:.2e} (abs={:.2e}), shift_err={:.2e}, rank2 ||Phi||={:.4e} with ||d_2 Phi||={:.2e} (<1e-14)",
        pv_rel_frob, pv_abs_frob, off_rel_frob, off_abs_frob, shift_max_err, hv_r2.report.phi_norm2, hv_r2.report.bianchi_norm2
    );
}

/// Pre-flight Test C4R2-2:
/// Verify exact 0.000e0 bit-identical repeatability on PSL(2, F_17) G_eta(0.5) (eta = 0.125).
#[test]
fn test_c4r2_2_bit_repeatability_psl17_pv_eta_0125() {
    let run_once = || {
        let psl17 = PslGraph::new(17);
        let patches = build_psl_4fold_inc_cover(&psl17);
        let nerve = SimplicialNerve::from_patches(psl17.n(), &patches);
        let eng = HodgeEngine::new(nerve);
        let evd = VerifiedHermitianEvd::from_psl(&psl17, WeightScheme::Chiral);
        let g_pv = evd.reconstruct_resolvent(&weights_pv(&evd.evals, 0.5, 0.125));
        let phi = compute_cech_flux_direct_c64(&g_pv, &patches, &eng.nerve.s2);
        let hv = eng.decompose(&phi);
        (phi, hv.report)
    };
    let (phi1, rep1) = run_once();
    let (phi2, rep2) = run_once();
    for (a, b) in phi1.iter().zip(phi2.iter()) {
        assert_eq!(a.to_bits(), b.to_bits(), "Bit repeatability violation on PSL(2,F_17) PV Phi");
    }
    assert_eq!(rep1.f_exact.to_bits(), rep2.f_exact.to_bits());
    assert_eq!(rep1.f_coexact.to_bits(), rep2.f_coexact.to_bits());
    assert_eq!(rep1.bianchi_norm2.to_bits(), rep2.bianchi_norm2.to_bits());
    println!(
        "Pre-flight C4R2-2 PASSED: PSL(2,F_17) G_eta(0.5, eta=0.125) bit-repeat=0.000e0 (||Phi||={:.4e}, f_coexact={:.4}, B_rel={:.4})",
        rep1.phi_norm2, rep1.f_coexact, rep1.bianchi_rel
    );
}

/// Pre-flight Test C4R2-3:
/// Verify ALL 57 prior Conjecture 1-3 pinned files AND ALL 17 Conjecture 4 Round 1 files
/// (74 pinned files total) remain 100% bit-for-bit SHA-256 untouched.
#[test]
fn test_c4r2_3_all_74_prior_conj1_to_conj4_r1_sha256_unchanged() {
    let pinned: &[(&str, &str)] = &[
        // 57 prior Conjecture 1-3, Lean 4 (Parts I-III), and Figures 1-11 files
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("monograph.tex", "9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025"),
        ("monograph.pdf", "9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852"),
        ("figures/fig1_hyperuniform_rigidity.pdf", "0cae92ab813b4be360ab3478edfecd6ae7c076dbc4a3bad4a61e1462fe2c6b87"),
        ("figures/fig2_bulk_boundary_scar.pdf", "82dae847560cd58595915c701e9ed648841d5e14b1fe20a292bb9cd1ae9f2ec9"),
        ("figures/fig3_porter_thomas_and_whitening.pdf", "1b1258067c857e7edddf3647eea35243af4437cfab9d1cb40471295d6ec97aaa"),
        ("figures/fig4_scaling_and_dimensional_transition.pdf", "8ac0be3e23e3ceb16662095d72dc7b3d85b9b642be41781e5969d757dc90fd54"),
        ("figures/fig5_lax_memory_and_modes.pdf", "88aa01cedae929cf3d076df74df13af9f7c8a2e5cb67a11af0ef3cf297699f12"),
        ("figures/fig6_hydro_isotropy_and_2d.pdf", "d42393c0827b6debfad3f84b00242dc684904dea6df31921f3014ff1e40e02ee"),
        ("figures/fig7_shocks_and_focusing.pdf", "6736cd0714b4c1f2681bbbc80674597212c48adcef95a3a39e2a7b728cba2525"),
        ("figures/fig8_subriemannian_heis.pdf", "80d8b523833368e34d637330a479d8ec33877f9f180884b55667ece660d3a738"),
        ("scripts/build_figures.py", "b686418e5c40dc4d1f16ea12e3d81386d5dc41863d1513b5fcf008f4bb33ba65"),
        ("scripts/build_conj2_figures.py", "820151f582e878784a178fddede685c2ce3c9f691539ebf3e09596a7a53af2f6"),
        ("src/conj2/mod.rs", "06eaaa8135cc3242d283a4e93a471f3a1156b145fa59fa79a118ab045d79e0a0"),
        ("src/conj2/weyl.rs", "61fb6abfdaaa69476bc73f16905ebd680ebf555c587fdc00f5911e255d7a93b8"),
        ("src/conj2/propagator.rs", "d9a7b8a336f3fd502f10b35ee3c75365b9d7671c4bd1e29822962a830cef91ca"),
        ("src/conj2/superop.rs", "a584b109df7d1a14854cbadc8904e2eac8e81545b346c62560d7b8e173ebde21"),
        ("src/conj2/hydro.rs", "93b7601276363834955400f4dedb8a68314ecc6503e845c97233bd831a34bb77"),
        ("src/conj2_r2/mod.rs", "92946430fa5efe13aa0f95879576615fbcfb25c7844801c4b1e55ea1a11a72d7"),
        ("src/conj2_r2/shock.rs", "4a0fcc341017285cdd7596fc378f3166b5ddb34f488bed60999402b1e9776fec"),
        ("src/conj2_r2/subriem.rs", "ff95420925b7920519f45ed84941edfe51ee4c47b278411f52da3a6c24845781"),
        ("src/bin/conj2_round1.rs", "7127f64b58af103bf24ab5e4fc1a7a679d53241dbafc4c64f2259439affd0e02"),
        ("src/bin/conj2_round2.rs", "bc3452e3df4ae02951c2c3d0e153aa568e0f7d00956afa8f8ed4a1f76a2cb97f"),
        ("tests/preflight_conj2_round1.rs", "9797ffe69d053a46e8172b965d24bd86f8af205f971d10c0e97d4b548f911ad5"),
        ("tests/preflight_conj2_round2.rs", "fd8afe1a4a7377938ce4ff2938254be2da0f61b2777b40a5550e0c10bde4d1e7"),
        ("results/conj2_round1_metrics.json", "fca09ec2688ce6e1f18c2110324e57807a0b63b033d45714bed3e823c192a520"),
        ("results/conj2_round2_metrics.json", "465816d653fc79b5a7b0a0aeb7469e14eb6fee8c0d84788fa76d72b6cb04705b"),
        ("lean/lakefile.toml", "e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43"),
        ("lean/IncommensurateCut.lean", "dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b"),
        ("lean/Main.lean", "ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3"),
        ("lean/IncommensurateCut/Conjecture2.lean", "e12aab34c056fcc4076569b337fa9085e5bc7f985dd3502242b4bf97c998dbf4"),
        ("lean/IncommensurateCut/Conjecture2/CayleyUnitary.lean", "e465b1d6feb94fa1975cda40d1e299f8af87245e3791466ef7f3365c331b3921"),
        ("lean/IncommensurateCut/Conjecture2/LaxMoriZwanzig.lean", "2965a7dfa3047d8314b0a217495767300777f1b6f777844927e465e0612ff571"),
        ("lean/IncommensurateCut/Conjecture2/CutFluxBound.lean", "231ddfed80726e1580c726ff4b943031d54c1c5b28f41923892c6ab87a135729"),
        ("lean/IncommensurateCut/Conjecture2/ChiralIsotropy.lean", "9d2563ebbd59320c5abb01e58fbac7eefccdcf583abacec5de28a90ba729b296"),
        ("src/conj3/mod.rs", "5426bb08ab401ccd4fd80e1618f4585bdf9ddfea99b73c490d1669ffb50311bb"),
        ("src/conj3/eth.rs", "3b2a2372be1364261c3dbb6ce4fe73fa23a94b221989623b209383266a6667ea"),
        ("src/conj3/kubo.rs", "e21f69d326a52ba2786e0af56a5fcf4ea9603eed53b20febde0152f1f439fad4"),
        ("src/bin/conj3_round1.rs", "8dafd1de77aca7e4e353c16b524a3b4ef2d8dc3012876166dbf6c0d30e384009"),
        ("tests/preflight_conj3_round1.rs", "4222f5008aa40d4ef79e48912a5053763bdbea59a259d7adf37132aa9d0408a8"),
        ("results/conj3_round1_metrics.json", "9854fb67a008585d8e47e4d84fdb56b5d51862c5faf6e71874ee2a46206dabc4"),
        ("results/conj3_round1_summary.csv", "3811a4cc5de780666bece46006168837154161f63ddf80ce86939a54d9ca115c"),
        ("results/conj3_round1_distributions.csv", "f06f2cb2771f168c788dd1ade75e6a071ead014a0121a24ddd349db7ed105c24"),
        ("results/conj3_round1_spectral_functions.csv", "652c9d27f10410296cec03810395770bc94738cddcd7423822bc3cc8ddaccd59"),
        ("lean/IncommensurateCut/Conjecture3.lean", "e0eeb7bc6fa7b4b2cbb9405b6b70436ef2b90f21ba35dbddc37bb609426657d0"),
        ("lean/IncommensurateCut/Conjecture3/SpectralBridge.lean", "cdc922144bb74fb913c5822202292d080099117a32b52c9f6b8da709d39c766e"),
        ("lean/IncommensurateCut/Conjecture3/MazurBound.lean", "4c5181aab1d52ebfccd79763c23f36ef305657ed53e758444872a992180927db"),
        ("lean/IncommensurateCut/Conjecture3/CoarseCellBridge.lean", "fd0650f34d938487f00700eece350ad97c4b034d311551bd56a3bb32879202bc"),
        ("lean/IncommensurateCut/Conjecture3/PoissonKuboKernel.lean", "26b4157d9d9edbe81be6b2b3c241bfd10ce053900eebad98b7d2a57e9ab3e1ea"),
        ("scripts/build_conj3_figures.py", "ecbabef314bab2176f30acd02425f7f811174771f2f4cd3210afd8b84d259282"),
        ("figures/fig9_eth_diagonal_and_mazur.pdf", "d438c519a3bfc406e1b0494589a9a7945d7c9216127d002b7b804b1b06420e1d"),
        ("figures/fig10_offdiag_gaussianity_and_cooperon.pdf", "1183392741986a14da1a8d6c9a2e168465feac7bd35048e860482bd607f12b2f"),
        ("figures/fig11_kubo_poisson_bridge_and_isotropy.pdf", "c7ecbdbd6956c895dbec9deda6ea7949cad41a702e8112230b6d6aa87370a12a"),
        ("REVIEW_PACKET_CONJ3_ROUND1_LEAN.md", "7503a8b504d5378545e92b84504d5fd56b20360c98af2bd3f2a7f9ee404ccf73"),
        ("REVIEW_PACKET_MONOGRAPH_MASTER_V3.md", "07669102899fc6a37380a80821c45583bc24d9a1727659f3639a463989f07141"),
        // 17 Conjecture 4 Round 1 files
        ("src/conj4/mod.rs", "24130badfc361da2740fb2efb63d0b2092721bb80203209719c153d6352df153"),
        ("src/conj4/hodge.rs", "675ebb7e3c7ab341619652431b161515a8bf895d14b2ee8c26118d0ed2f56d6a"),
        ("src/conj4/wilson.rs", "f71d3a7cfa46fd8955802445f4458a6970a64022a14744aaf2c62a390a0bd2cd"),
        ("src/conj4/covers.rs", "eac6958e621bf6996f95995ddeb64a2d33360df4b331584e2c23812ec6402e3c"),
        ("src/bin/conj4_round1.rs", "2e961c1d9601ba333642b5a1789476b52a87930b91fb20df1ba87889d7aa82c3"),
        ("tests/preflight_conj4_round1.rs", "96b57e113ff348adcdceca65502189a0e3424299be9c75f50b7609fa704d4b13"),
        ("lean/IncommensurateCut/Conjecture4.lean", "4b0b417896daa2740b10011efe68e75d25a4143ece781f165bd06cce688f717b"),
        ("lean/IncommensurateCut/Conjecture4/CechCurvature.lean", "d3432ac2a6a8b7f475cf33a1da332a03bec64421739d2bf7c496d476830cf581"),
        ("lean/IncommensurateCut/Conjecture4/UniformCoverDivergence.lean", "2454bd5b7e71de4d9e19789e92c6301ca41259acfbf3f42e6ea3c942c20760ab"),
        ("lean/IncommensurateCut/Conjecture4/CombinatorialHodge.lean", "f180cdffdb7ba71e275cdb1dfcb4fa6be4b0ae1b5b01b2598026b68d38912ec3"),
        ("lean/IncommensurateCut/Conjecture4/ChiralTriangleFlux.lean", "cefca7848556444d168dd895b1e171b6db367e9d0d7704d5c5965b5bfa4e8a3b"),
        ("results/conj4_round1_metrics.json", "0b94c615a8b0734131e0fedd855155e235dc7107882fe85a57a4d696a8bd130d"),
        ("results/conj4_round1_summary.csv", "05924460ce7963f6db5847b9804bde11416bb1e892028e5cb1a375b42e6a1836"),
        ("results/conj4_round1_hodge_cochains.csv", "903b44a64ef7f4cd12cd8ceffc799a9e3f1247e75d291b52c25f8ebb56105af5"),
        ("results/conj4_round1_gauge_invariance.csv", "e854c3a20fd2df3091518ff2bdbae0cb52152e0369609af12848e4fc16b33749"),
        ("logs/conj4_round1_lean_execution.log", "439e2c61180ded80c0943e2a0e2f2afb548e19528de84e848f8e36db1c255350"),
        ("REVIEW_PACKET_CONJ4_ROUND1_LEAN.md", "3719ba7f944119466ffe32d6aeff49c440c515fe1930a6ae9484c681c7fae140"),
    ];
    assert_eq!(pinned.len(), 74);
    for &(path, expected) in pinned {
        let actual = sha256_file(path);
        assert_eq!(
            actual, expected,
            "Immutability violation on pinned file {path}!"
        );
    }

    let tex_len = std::fs::metadata("monograph_master.tex")
        .expect("monograph_master.tex missing")
        .len();
    let pdf_len = std::fs::metadata("monograph_master.pdf")
        .expect("monograph_master.pdf missing")
        .len();
    assert!(tex_len > 100_000 && pdf_len > 500_000);
    println!(
        "Pre-flight C4R2-3 PASSED: All {} pinned Conjecture 1-3 + Conjecture 4 Round 1 files are bit-for-bit unchanged; living monograph_master.tex ({} B) and monograph_master.pdf ({} B) verified.",
        pinned.len(),
        tex_len,
        pdf_len
    );
}
