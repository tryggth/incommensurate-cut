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

use std::process::Command;

use incommensurate_cut_experiment::group::WeightScheme;

use conj2::weyl::{build_c3_uncut, build_c3_weyl, build_heis_weyl};
use conj2_r2::shock::{
    prepare_inward_focusing_shell, run_focusing_trajectory, run_riemann_shock_dense,
    run_riemann_shock_uncut_c3_exact,
};
use conj2_r2::subriem::run_subriemannian_heis;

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

/// Pre-flight Test 1: Exact discrete Cayley continuity (< 1e-13), Pauli min-cut flux ceiling
/// (|J_out| <= cap_slab), and exact agreement of 3-column translation-invariant uncut shock
/// against full dense GEMM shock on c3_8 across 20 steps.
#[test]
fn test_r2_1_exact_cayley_continuity_pauli_bound_and_uncut_equivalence() {
    let g_weyl = build_c3_weyl(8, WeightScheme::Chiral);
    let r_weyl = run_riemann_shock_dense(&g_weyl, "PF_c3_8_weyl", "D_chiral_weyl_3d", 20);
    assert!(
        r_weyl.max_continuity_err < 1e-12,
        "Weyl continuity err = {:e} >= 1e-12",
        r_weyl.max_continuity_err
    );
    assert!(
        r_weyl.max_slab_flux_utilization <= 1.0 + 1e-12
            && r_weyl.max_left_flux_utilization <= 1.0 + 1e-12,
        "Pauli bound violated: slab={:.8}, left={:.8}",
        r_weyl.max_slab_flux_utilization,
        r_weyl.max_left_flux_utilization
    );

    // Compare dense vs 3-column translation-invariant solver on Uncut c3_8.
    let g_uncut = build_c3_uncut(8, WeightScheme::Chiral);
    let r_dense = run_riemann_shock_dense(&g_uncut, "PF_c3_8_uncut_dense", "A_uncut_chiral", 20);
    let r_3col =
        run_riemann_shock_uncut_c3_exact(&g_uncut, "PF_c3_8_uncut_3col", "A_uncut_chiral", 20);

    assert!(
        r_dense.max_continuity_err < 1e-11 && r_dense.max_continuity_err / (r_dense.k_occ as f64) < 1e-13,
        "Dense uncut continuity err = {:e} (per-particle {:e})",
        r_dense.max_continuity_err,
        r_dense.max_continuity_err / (r_dense.k_occ as f64)
    );
    assert!(
        r_3col.max_continuity_err < 1e-11 && r_3col.max_continuity_err / (r_3col.k_occ as f64) < 1e-13,
        "3-col uncut continuity err = {:e} (per-particle {:e})",
        r_3col.max_continuity_err,
        r_3col.max_continuity_err / (r_3col.k_occ as f64)
    );
    assert!(r_dense.max_slab_flux_utilization <= 1.0 + 1e-12);

    let mut max_j_diff = 0.0f64;
    let mut max_n_diff = 0.0f64;
    for (pd, p3) in r_dense.trajectory.iter().zip(r_3col.trajectory.iter()) {
        let dj = (pd.j_out_slab - p3.j_out_slab)
            .abs()
            .max((pd.j_left - p3.j_left).abs());
        let dn = (pd.n_slab_next - p3.n_slab_next).abs();
        if dj > max_j_diff {
            max_j_diff = dj;
        }
        if dn > max_n_diff {
            max_n_diff = dn;
        }
    }
    assert!(
        max_j_diff < 1e-11 && max_n_diff < 1e-11,
        "Dense vs 3-col uncut shock mismatch: max_j_diff={max_j_diff:e}, max_n_diff={max_n_diff:e}"
    );
    println!(
        "Track 1A Continuity & Pauli Bound PASSED (c3_8, 20 steps): weyl_cont={:.2e} ({:.2e}/ptcl), dense_uncut_cont={:.2e} ({:.2e}/ptcl), 3col_uncut_cont={:.2e} ({:.2e}/ptcl), peak_util={:.4}, dense_vs_3col_j={:.2e}, dense_vs_3col_n={:.2e}",
        r_weyl.max_continuity_err,
        r_weyl.max_continuity_err / (r_weyl.k_occ as f64),
        r_dense.max_continuity_err,
        r_dense.max_continuity_err / (r_dense.k_occ as f64),
        r_3col.max_continuity_err,
        r_3col.max_continuity_err / (r_3col.k_occ as f64),
        r_weyl.max_slab_flux_utilization,
        max_j_diff,
        max_n_diff,
    );
}

/// Pre-flight Test 2: Backward-then-forward Loschmidt refocusing on Uncut c3_8 recovers
/// p_core(6) == 1.0 to < 1e-12, and identity-centered Heis_3(Z/24Z) is 0.000e0 bit-repeatable.
#[test]
fn test_r2_2_loschmidt_refocusing_and_heis_bit_repeatability() {
    let g_uncut = build_c3_uncut(8, WeightScheme::Chiral);
    let (psi_shell, p_core_shell, msd_shell) = prepare_inward_focusing_shell(&g_uncut, 6);
    assert!(
        p_core_shell < 0.25,
        "Shell did not expand during backward evolution: p_core_shell={p_core_shell:.4}"
    );
    let r_focus = run_focusing_trajectory(
        &g_uncut,
        "PF_Focus_c3_8_uncut",
        "A_uncut_chiral",
        &psi_shell,
        6,
        12,
    );
    let loschmidt_err = (r_focus.p_core_focus - 1.0).abs();
    assert!(
        loschmidt_err < 1e-12,
        "Loschmidt refocusing failed: p_core(6)={:.15}, err={loschmidt_err:e}",
        r_focus.p_core_focus
    );
    assert!(r_focus.max_continuity_err < 1e-12);
    assert!(r_focus.max_core_flux_utilization <= 1.0 + 1e-12);

    // Bit-identical repeatability on identity-centered Heis_3(Z/24Z).
    let g_heis = build_heis_weyl(24, WeightScheme::Chiral);
    let h1 = run_subriemannian_heis(&g_heis, "PF_Heis_24_a", "D_chiral_weyl_heis", 20);
    let h2 = run_subriemannian_heis(&g_heis, "PF_Heis_24_b", "D_chiral_weyl_heis", 20);
    let mut max_bit_diff = 0.0f64;
    for (p1, p2) in h1.trajectory.iter().zip(h2.trajectory.iter()) {
        let d = (p1.msd_horiz - p2.msd_horiz)
            .abs()
            .max((p1.var_z - p2.var_z).abs())
            .max((p1.cc_msd - p2.cc_msd).abs());
        if d > max_bit_diff {
            max_bit_diff = d;
        }
    }
    assert_eq!(max_bit_diff, 0.0, "Non-deterministic bit diff: {max_bit_diff:e}");
    println!(
        "Loschmidt Refocusing & Heis_3 Bit-Repeatability PASSED: shell_p={p_core_shell:.4} (msd={msd_shell:.2}), loschmidt_err={loschmidt_err:.2e}, focus_cont={:.2e}, heis24_bit_diff={max_bit_diff:.3e}",
        r_focus.max_continuity_err
    );
}

/// Pre-flight Test 3: Verify ALL 13 pinned Conjecture 1 lockfiles AND ALL 13 Conjecture 2 Round 1
/// files retain their exact SHA-256 digests (zero mutations allowed).
#[test]
fn test_r2_3_all_26_prior_conj1_and_conj2_r1_files_unchanged() {
    let pinned: &[(&str, &str)] = &[
        // 13 Conjecture 1 lockfiles, monograph, and Lean 4 files
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("monograph.tex", "9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025"),
        ("monograph.pdf", "9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852"),
        (
            "lean/IncommensurateCut/ArithmeticResolvent.lean",
            "c4fc198e2530e70c9cc9bf5df8a7340517155308db50238f4e00509e432c27ac",
        ),
        (
            "lean/IncommensurateCut/CommensurateSymmetry.lean",
            "34cdd3c59a857617db8d2e7bdd1b50993cb6ff4ec12724f70ef0b31616540332",
        ),
        (
            "lean/IncommensurateCut/CutRankHolography.lean",
            "104f4e0c8ee00b386caf2799ac9f957ef0b85b63c13395bd22a648d22fc2ba84",
        ),
        (
            "lean/IncommensurateCut/SchurScarBound.lean",
            "76fa418e49a3dfb0214b31ec402272be23f8773b55548e2b8005c60a4a7754bf",
        ),
        (
            "lean/IncommensurateCut.lean",
            "dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b",
        ),
        (
            "lean/Main.lean",
            "ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3",
        ),
        (
            "lean/lakefile.toml",
            "e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43",
        ),
        (
            "lean/lean-toolchain",
            "3aac669c7a910ec2389f4e4f921b605adf6ebf2d1e0c9b9cd0be4d33f3f5db71",
        ),
        // 13 Conjecture 2 Round 1 source, test, review packet, result & log files
        ("src/conj2/mod.rs", "06eaaa8135cc3242d283a4e93a471f3a1156b145fa59fa79a118ab045d79e0a0"),
        ("src/conj2/weyl.rs", "61fb6abfdaaa69476bc73f16905ebd680ebf555c587fdc00f5911e255d7a93b8"),
        (
            "src/conj2/propagator.rs",
            "d9a7b8a336f3fd502f10b35ee3c75365b9d7671c4bd1e29822962a830cef91ca",
        ),
        (
            "src/conj2/superop.rs",
            "a584b109df7d1a14854cbadc8904e2eac8e81545b346c62560d7b8e173ebde21",
        ),
        ("src/conj2/hydro.rs", "93b7601276363834955400f4dedb8a68314ecc6503e845c97233bd831a34bb77"),
        (
            "src/bin/conj2_round1.rs",
            "7127f64b58af103bf24ab5e4fc1a7a679d53241dbafc4c64f2259439affd0e02",
        ),
        (
            "tests/preflight_conj2_round1.rs",
            "9797ffe69d053a46e8172b965d24bd86f8af205f971d10c0e97d4b548f911ad5",
        ),
        (
            "REVIEW_PACKET_CONJ2_ROUND1.md",
            "e11d7d2ce199c96fabc60768ab36ecc3ae52834f0e33d54e01c02d7f2aba59eb",
        ),
        (
            "results/conj2_round1_metrics.json",
            "fca09ec2688ce6e1f18c2110324e57807a0b63b033d45714bed3e823c192a520",
        ),
        (
            "results/conj2_round1_summary.csv",
            "8deb521822619fd29ab3e0da2b2e896a2a203e43157dd7a66e1539955a8088f0",
        ),
        (
            "results/conj2_round1_trajectories.csv",
            "ee497cddc1a40432157e239dd1d5636db155ce31ed407eb123cf169dfdfa05ae",
        ),
        (
            "results/conj2_round1_memory_kernels.csv",
            "de1858a9308f85010bff5d538a98ce247b08032deed1e0fd1e1d6170fb92246e",
        ),
        (
            "logs/conj2_round1_execution.log",
            "9af2c9be82dc5ee74f8bda64c197bb883151b16882e6bf0e584de101cd63ffa7",
        ),
    ];
    for &(path, expected) in pinned {
        let actual = sha256_file(path);
        assert_eq!(
            actual, expected,
            "Prior file {path} modified! expected={expected}, actual={actual}"
        );
    }
    println!(
        "Verified all {} pinned Conjecture 1 & Conjecture 2 Round 1 files 100% SHA-256 UNCHANGED.",
        pinned.len()
    );
}
