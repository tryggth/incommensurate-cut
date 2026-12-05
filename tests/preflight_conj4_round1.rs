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

use std::process::Command;

use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};

use conj2::weyl::build_c3_weyl;
use conj4::covers::{
    build_3d_torus_2cycle, build_leray_cover_3d, build_psl_4fold_inc_cover, chiral_triangle_adj,
    dot_f64,
};
use conj4::hodge::{HodgeEngine, SimplicialNerve};
use conj4::wilson::{
    audit_nonabelian_gauge_invariance, compute_cech_flux_block_exact,
    compute_cech_flux_direct, compute_cech_flux_direct_c64, compute_resolvent_induced,
    compute_resolvent_psl, compute_resolvent_sparse_c64, compute_single_triangle_flux_c64,
    verify_uniform_cover_divergence, BareResolvent,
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

/// Pre-flight Test C4-1:
/// 1) Exact -64/121 flux on the 3-vertex chiral triangle witness at E_0 = 1/2 (< 1e-15).
/// 2) Exact alternating cochain symmetries (cyclic invariance, swap negation, diagonal vanishing).
/// 3) Exact Leray Betti numbers b = (1, 3, 3, 1) on c3_8 (L = 4), exact block-vs-direct flux
///    equivalence (< 1e-13 across all 2816 triangles), and homological slice independence
///    |<Phi_harm, Z_xy(k0)> - C_xy| < 1e-13.
#[test]
fn test_c4_1_triangle_flux_alternating_betti_and_slice_invariance() {
    // 1. Exact -64/121 on 3-vertex chiral triangle witness H_tri at E_0 = 1/2.
    let adj = chiral_triangle_adj();
    let (g_tri, inv_res, herm_err) = compute_resolvent_sparse_c64(3, &adj, 0.5);
    assert!(inv_res < 1e-14 && herm_err < 1e-14);
    let p_tri = vec![vec![0usize], vec![1usize], vec![2usize]];
    let phi_012 = compute_single_triangle_flux_c64(&g_tri, &p_tri[0], &p_tri[1], &p_tri[2]);
    let expected = -64.0 / 121.0;
    let tri_err = (phi_012 - expected).abs();
    assert!(
        tri_err < 1e-15,
        "Chiral triangle flux = {phi_012:.16}, expected {expected:.16}, err = {tri_err:.3e}"
    );

    // 2. Exact alternating cochain symmetries on all 27 ordered triples of (0, 1, 2).
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                let val = compute_single_triangle_flux_c64(&g_tri, &p_tri[a], &p_tri[b], &p_tri[c]);
                if a == b || b == c || a == c {
                    assert!(val.abs() < 1e-15, "Diagonal flux ({a},{b},{c}) = {val:.3e} != 0");
                } else {
                    let cyc =
                        compute_single_triangle_flux_c64(&g_tri, &p_tri[b], &p_tri[c], &p_tri[a]);
                    let swp =
                        compute_single_triangle_flux_c64(&g_tri, &p_tri[a], &p_tri[c], &p_tri[b]);
                    assert!((cyc - val).abs() < 1e-15);
                    assert!((swp + val).abs() < 1e-15);
                }
            }
        }
    }

    // 3. c3_8 Chiral Weyl (f_R = 3/4, L = 4): Betti (1, 3, 3, 1), block vs direct < 1e-13, slice drift < 1e-13.
    let g_c3_8 = build_c3_weyl(8, WeightScheme::Chiral);
    let cov = build_leray_cover_3d(&g_c3_8, 4);
    let nerve = SimplicialNerve::from_patches(g_c3_8.dim, &cov.patches);
    assert_eq!(nerve.s0.len(), 64);
    assert_eq!(nerve.s1.len(), 832);
    assert_eq!(nerve.s2.len(), 2816);
    assert_eq!(nerve.s3.len(), 4288);

    let engine = HodgeEngine::new(nerve);
    assert_eq!(engine.betti, [1, 3, 3, 1]);

    let res = compute_resolvent_induced(&g_c3_8, 0.5);
    let (blocks, patch_blocks) = cov.atomic_blocks.as_ref().unwrap();
    let phi_block =
        compute_cech_flux_block_exact(&res, &cov.patches, blocks, patch_blocks, &engine.nerve.s2);
    let phi_direct = compute_cech_flux_direct(&res, &cov.patches, &engine.nerve.s2);
    let phi_norm2 = phi_direct.iter().map(|x| x * x).sum::<f64>().sqrt();
    let max_blk_abs = phi_block
        .iter()
        .zip(phi_direct.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    let blk_rel = phi_block
        .iter()
        .zip(phi_direct.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
        / phi_norm2.max(1.0);
    assert!(
        blk_rel < 1e-13,
        "Block vs direct relative flux diff = {blk_rel:.3e} (max_abs={max_blk_abs:.3e}, ||Phi||={phi_norm2:.3e}) >= 1e-13"
    );

    let hv = engine.decompose(&phi_block);
    let mut max_slice_drift = 0.0f64;
    let mut c_periods = [0.0f64; 3];
    for plane in 0..3 {
        let z0 = build_3d_torus_2cycle(&engine, 4, plane, 0);
        let p0 = dot_f64(&hv.phi_harm, &z0);
        c_periods[plane] = p0;
        for s0 in 1..4 {
            let zs = build_3d_torus_2cycle(&engine, 4, plane, s0);
            let ps = dot_f64(&hv.phi_harm, &zs);
            max_slice_drift = max_slice_drift.max((ps - p0).abs());
            // Also verify <Phi_exact, Z> == 0 to < 1e-13 relative to ||Phi_exact||_2 * ||Z||_2.
            let ex_pair = dot_f64(&hv.phi_exact, &zs).abs();
            let z_norm = zs.iter().map(|x| x * x).sum::<f64>().sqrt();
            let ex_rel = ex_pair / (hv.report.exact_norm2 * z_norm).max(1.0);
            assert!(
                ex_rel < 1e-13,
                "<Phi_exact, Z> rel = {ex_rel:.3e} (abs={ex_pair:.3e}) >= 1e-13"
            );
        }
    }
    let c_norm = (c_periods[0].powi(2) + c_periods[1].powi(2) + c_periods[2].powi(2)).sqrt();
    let slice_rel_drift = max_slice_drift / c_norm.max(1.0);
    assert!(
        slice_rel_drift < 1e-13,
        "Homological slice rel drift = {slice_rel_drift:.3e} (abs={max_slice_drift:.3e}, |C|={c_norm:.3e}) >= 1e-13"
    );

    println!(
        "Pre-flight C4-1 PASSED: tri_err={:.2e} (-64/121), Betti={:?}, block_vs_direct_rel={:.2e} (abs={:.2e}, ||Phi||={:.3e}), slice_drift_rel={:.2e} (abs={:.2e}), C=({:+.4e}, {:+.4e}, {:+.4e})",
        tri_err, engine.betti, blk_rel, max_blk_abs, phi_norm2, slice_rel_drift, max_slice_drift, c_periods[0], c_periods[1], c_periods[2]
    );
}

/// Pre-flight Test C4-2:
/// 1) Non-Abelian local U(546) gauge invariance of Phi_{abc} and full 546-eigenvalue spectrum
///    spec(F_{abc}) on PSL(2, F_13) (< 1e-13).
/// 2) Exact 4-fold uniform cover divergence identity on complete nerve K_8 (< 1e-13).
/// 3) Exact 0.000e0 bit-for-bit repeatability on c3_8 Chiral Weyl (L = 4).
#[test]
fn test_c4_2_nonabelian_gauge_invariance_divergence_and_repeatability() {
    // 1 & 2. PSL(2, F_13) 4-fold Incommensurate cover: gauge invariance + divergence identity.
    let psl13 = PslGraph::new(13);
    let inc_patches = build_psl_4fold_inc_cover(&psl13);
    let res_chiral = compute_resolvent_psl(&psl13, WeightScheme::Chiral, 0.5);
    let g_c64 = match res_chiral {
        BareResolvent::Complex { ref g, .. } => g,
        _ => unreachable!(),
    };

    let tris = [[0, 1, 2], [0, 2, 4], [1, 3, 5]];
    let gauge_reps =
        audit_nonabelian_gauge_invariance("PSL(2,F_13)_preflight", g_c64, &inc_patches, &tris);
    let mut max_phi_err = 0.0f64;
    let mut max_spec_err = 0.0f64;
    for r in &gauge_reps {
        let phi_scale = r.phi_orig.abs().max(1.0);
        assert!(
            r.phi_abs_err / phi_scale < 1e-13,
            "Gauge |dPhi|/scale = {:.3e} (abs={:.3e}) >= 1e-13 on {:?}",
            r.phi_abs_err / phi_scale,
            r.phi_abs_err,
            r.triangle
        );
        let spec_scale = r.f_max_eig.abs().max(r.f_min_eig.abs()).max(1.0);
        assert!(
            r.spec_max_abs_err / spec_scale < 1e-13,
            "Gauge max|dEig(F)|/scale = {:.3e} (abs={:.3e}) >= 1e-13 on {:?}",
            r.spec_max_abs_err / spec_scale,
            r.spec_max_abs_err,
            r.triangle
        );
        max_phi_err = max_phi_err.max(r.phi_abs_err);
        max_spec_err = max_spec_err.max(r.spec_max_abs_err);
    }

    let comp_nerve = SimplicialNerve::complete(inc_patches.len());
    let comp_engine = HodgeEngine::new(comp_nerve);
    assert_eq!(comp_engine.betti, [1, 0, 0, 0]);
    let phi_comp = compute_cech_flux_direct_c64(g_c64, &inc_patches, &comp_engine.nerve.s2);
    let d1t_comp = comp_engine.apply_d1_transpose(&phi_comp);
    let (div_err, div_rhs_max) = verify_uniform_cover_divergence(
        &res_chiral,
        &inc_patches,
        4.0,
        &comp_engine.nerve,
        &phi_comp,
        &d1t_comp,
    );
    assert!(
        div_err / div_rhs_max.max(1.0) < 1e-13,
        "4-fold uniform cover divergence rel err = {:.3e} (abs={div_err:.3e}, max_rhs={div_rhs_max:.3e}) >= 1e-13",
        div_err / div_rhs_max.max(1.0)
    );
    assert!(div_rhs_max > 1.0, "Non-trivial divergence expected, got {div_rhs_max:.3e}");

    // 3. Exact 0.000e0 bit-identical repeatability on c3_8 Chiral Weyl (L = 4).
    let run_once = || {
        let g = build_c3_weyl(8, WeightScheme::Chiral);
        let cov = build_leray_cover_3d(&g, 4);
        let nerve = SimplicialNerve::from_patches(g.dim, &cov.patches);
        let eng = HodgeEngine::new(nerve);
        let res = compute_resolvent_induced(&g, 0.5);
        let (blks, pblks) = cov.atomic_blocks.as_ref().unwrap();
        let phi = compute_cech_flux_block_exact(&res, &cov.patches, blks, pblks, &eng.nerve.s2);
        let hv = eng.decompose(&phi);
        (phi, hv.report)
    };
    let (phi1, rep1) = run_once();
    let (phi2, rep2) = run_once();
    for (a, b) in phi1.iter().zip(phi2.iter()) {
        assert_eq!(a.to_bits(), b.to_bits(), "Bit repeatability violation in Phi");
    }
    assert_eq!(rep1.f_exact.to_bits(), rep2.f_exact.to_bits());
    assert_eq!(rep1.f_coexact.to_bits(), rep2.f_coexact.to_bits());
    assert_eq!(rep1.f_harm.to_bits(), rep2.f_harm.to_bits());
    assert_eq!(rep1.bianchi_norm2.to_bits(), rep2.bianchi_norm2.to_bits());

    println!(
        "Pre-flight C4-2 PASSED: gauge |dPhi|={:.2e}, max|dEig(F)|={:.2e} (<1e-13), 4-fold div_err={:.2e} (max_rhs={:.3e}), c3_8 bit-repeat=0.000e0",
        max_phi_err, max_spec_err, div_err, div_rhs_max
    );
}

/// Pre-flight Test C4-3:
/// Verify ALL 57 pinned Conjecture 1, Conjecture 2, Conjecture 3, Lean 4 (Parts I-III),
/// and Figures 1-11 files remain bit-for-bit unchanged, and verify living `monograph_master.{tex,pdf}`
/// exist with substantial archival sizes (> 100 KB / > 500 KB) without pinning their SHA-256.
#[test]
fn test_c4_3_all_57_prior_conj1_conj2_conj3_lean_fig_sha256_and_master_nonempty() {
    let pinned: &[(&str, &str)] = &[
        // Core lockfiles, frozen Part I monograph, Figures 1-8, Conj 2 sources/results/Lean (37 files)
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
        // Conjecture 3 sources, results, Lean 4 Part III, Figures 9-11 & review packets (20 files)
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
    ];
    assert_eq!(pinned.len(), 57);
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
    assert!(tex_len > 100_000, "monograph_master.tex too small: {tex_len}");
    assert!(pdf_len > 500_000, "monograph_master.pdf too small: {pdf_len}");
    println!(
        "Pre-flight C4-3 PASSED: All {} pinned Conjecture 1-3, Lean 4 (Parts I-III), and Figures 1-11 files are bit-for-bit unchanged; living monograph_master.tex ({} B) and monograph_master.pdf ({} B) verified.",
        pinned.len(),
        tex_len,
        pdf_len
    );
}
