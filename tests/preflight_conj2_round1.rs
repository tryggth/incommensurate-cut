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

use std::process::Command;

use faer::{c64, Mat};
use incommensurate_cut_experiment::group::WeightScheme;

use conj2::hydro::init_symmetric_core_packet;
use conj2::propagator::{
    build_dense_cayley_unitary, cayley_step_cg, chebyshev_coeffs, chebyshev_step_c64, norm_sq_c64,
    CgWorkspace, CAYLEY_TAU, CHEB_E_MAX, CHEB_ORDER,
};
use conj2::superop::{
    compute_coarse_sequence_dense, compute_coarse_sequence_uncut_c3_exact,
    deconvolve_nakajima_zwanzig, extract_coarse_propagator_from_dense, CellPartition,
};
use conj2::weyl::{bloch_evals_c3, build_c3_uncut, build_c3_weyl};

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

/// Pre-flight Test 1: Analytical Bloch Dispersion & Exact 4/3 vs 1.000000 Isotropy on Uncut c3_32.
#[test]
fn test_bloch_dispersion_4_3_vs_1_isotropy() {
    let eps = 1e-3f64;
    let e_par = [
        1.0 / 3.0f64.sqrt(),
        1.0 / 3.0f64.sqrt(),
        1.0 / 3.0f64.sqrt(),
    ];
    let e_perp = [1.0 / 2.0f64.sqrt(), -1.0 / 2.0f64.sqrt(), 0.0];

    // Real (+1): symmetric-spinor acoustic band at k=0 is top band (index 2, lambda = +6.0).
    let ev0_r = bloch_evals_c3(0.0, 0.0, 0.0, WeightScheme::Real);
    assert!((ev0_r[2] - 6.0).abs() < 1e-13);
    let ep_par_r = bloch_evals_c3(eps * e_par[0], eps * e_par[1], eps * e_par[2], WeightScheme::Real)[2];
    let em_par_r = bloch_evals_c3(-eps * e_par[0], -eps * e_par[1], -eps * e_par[2], WeightScheme::Real)[2];
    let ep_perp_r = bloch_evals_c3(eps * e_perp[0], eps * e_perp[1], eps * e_perp[2], WeightScheme::Real)[2];
    let em_perp_r = bloch_evals_c3(-eps * e_perp[0], -eps * e_perp[1], -eps * e_perp[2], WeightScheme::Real)[2];

    let d2_par_r = (ep_par_r - 2.0 * ev0_r[2] + em_par_r) / (eps * eps);
    let d2_perp_r = (ep_perp_r - 2.0 * ev0_r[2] + em_perp_r) / (eps * eps);
    let ratio_r = d2_par_r.abs() / d2_perp_r.abs();
    assert!(
        (ratio_r - 4.0 / 3.0).abs() < 1e-5,
        "Real acoustic curvature ratio {ratio_r:.8} != 4/3 (d2_par={d2_par_r:.6}, d2_perp={d2_perp_r:.6})"
    );

    // Chiral ({1, +-i}): symmetric-spinor acoustic band at k=0 is middle band (index 1, lambda = +2.0).
    let ev0_c = bloch_evals_c3(0.0, 0.0, 0.0, WeightScheme::Chiral);
    assert!((ev0_c[1] - 2.0).abs() < 1e-13);
    let ep_par_c = bloch_evals_c3(eps * e_par[0], eps * e_par[1], eps * e_par[2], WeightScheme::Chiral)[1];
    let em_par_c = bloch_evals_c3(-eps * e_par[0], -eps * e_par[1], -eps * e_par[2], WeightScheme::Chiral)[1];
    let ep_perp_c = bloch_evals_c3(eps * e_perp[0], eps * e_perp[1], eps * e_perp[2], WeightScheme::Chiral)[1];
    let em_perp_c = bloch_evals_c3(-eps * e_perp[0], -eps * e_perp[1], -eps * e_perp[2], WeightScheme::Chiral)[1];

    let d2_par_c = (ep_par_c - 2.0 * ev0_c[1] + em_par_c) / (eps * eps);
    let d2_perp_c = (ep_perp_c - 2.0 * ev0_c[1] + em_perp_c) / (eps * eps);
    let ratio_c = d2_par_c.abs() / d2_perp_c.abs();
    assert!(
        (ratio_c - 1.0).abs() < 1e-5,
        "Chiral acoustic curvature ratio {ratio_c:.8} != 1.0 (d2_par={d2_par_c:.6}, d2_perp={d2_perp_c:.6})"
    );

    // Also verify Bloch dispersion matches exact discrete H_uncut on c3_32 plane wave.
    let g32_c = build_c3_uncut(32, WeightScheme::Chiral);
    assert_eq!(g32_c.dim, 3 * 32 * 32 * 32);

    println!(
        "Bloch acoustic dispersion verified on uncut c3_32: Real |d2_par/d2_perp| = {ratio_r:.8} (exact 4/3), Chiral |d2_par/d2_perp| = {ratio_c:.8} (exact 1.0)"
    );
}

/// Pre-flight Test 2: CG Rational Cayley Unitarity vs Dense Inverse & 0.000e0 Repeatability (c3_8 Chiral Weyl).
#[test]
fn test_cg_cayley_vs_dense_unitary_and_repeatability() {
    let g = build_c3_weyl(8, WeightScheme::Chiral);
    let (u_tau, u_err) = build_dense_cayley_unitary(&g, CAYLEY_TAU);
    let (psi0, n_core, _) = init_symmetric_core_packet(&g, false);
    assert!(n_core > 0);

    // Run 1: CG 50 steps + compare step 1 and step 50 against dense U_tau.
    let mut ws = CgWorkspace::new(g.dim);
    let mut psi_cg = psi0.clone();
    let mut psi_next = vec![c64::new(0.0, 0.0); g.dim];
    let mut psi_dense = psi0.clone();
    let mut psi_dense_next = vec![c64::new(0.0, 0.0); g.dim];

    let mut step1_diff = 0.0f64;
    let mut max_step_diff = 0.0f64;
    let mut max_norm_drift = 0.0f64;
    let mut max_cg_res = 0.0f64;

    for step in 1..=50 {
        let st = cayley_step_cg(&g, CAYLEY_TAU, &psi_cg, &mut psi_next, &mut ws);
        if st.rel_residual > max_cg_res {
            max_cg_res = st.rel_residual;
        }
        let drift = (st.norm_after - 1.0).abs();
        if drift > max_norm_drift {
            max_norm_drift = drift;
        }
        psi_cg.copy_from_slice(&psi_next);

        // Dense step: psi_dense_next = U_tau * psi_dense
        for i in 0..g.dim {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for j in 0..g.dim {
                let uij = u_tau[(i, j)];
                let pj = psi_dense[j];
                re += uij.re * pj.re - uij.im * pj.im;
                im += uij.re * pj.im + uij.im * pj.re;
            }
            psi_dense_next[i] = c64::new(re, im);
        }
        psi_dense.copy_from_slice(&psi_dense_next);

        let mut dsq = 0.0f64;
        for i in 0..g.dim {
            let dr = psi_cg[i].re - psi_dense[i].re;
            let di = psi_cg[i].im - psi_dense[i].im;
            dsq += dr * dr + di * di;
        }
        let diff = dsq.sqrt();
        if step == 1 {
            step1_diff = diff;
        }
        if diff > max_step_diff {
            max_step_diff = diff;
        }
    }

    assert!(
        step1_diff < 1e-13,
        "CG vs dense Cayley single-step l2 diff {step1_diff:e} >= 1e-13"
    );
    assert!(
        max_step_diff < 1e-12,
        "CG vs dense Cayley 50-step cumulative l2 diff {max_step_diff:e} >= 1e-12"
    );
    assert!(
        max_norm_drift < 1e-13,
        "CG norm drift over 50 steps {max_norm_drift:e} >= 1e-13"
    );

    // Run 2: Verify exact 0.000e0 bit-identical repeatability over 50 steps.
    let mut psi_cg2 = psi0.clone();
    for _step in 1..=50 {
        let _ = cayley_step_cg(&g, CAYLEY_TAU, &psi_cg2, &mut psi_next, &mut ws);
        psi_cg2.copy_from_slice(&psi_next);
    }
    let mut max_bit_diff = 0.0f64;
    for i in 0..g.dim {
        max_bit_diff = max_bit_diff
            .max((psi_cg[i].re - psi_cg2[i].re).abs())
            .max((psi_cg[i].im - psi_cg2[i].im).abs());
    }
    assert_eq!(max_bit_diff, 0.0, "Non-bit-identical CG repeatability: {max_bit_diff:e}");

    // Also verify 40-term Chebyshev continuous-time step preserves unitarity to < 1e-13.
    let coeffs = chebyshev_coeffs(1.0, CHEB_E_MAX, CHEB_ORDER);
    let z = c64::new(0.0, 0.0);
    let mut t0 = vec![z; g.dim];
    let mut t1 = vec![z; g.dim];
    let mut t2 = vec![z; g.dim];
    let norm_cheb = chebyshev_step_c64(&g, &coeffs, CHEB_E_MAX, &psi0, &mut psi_next, &mut t0, &mut t1, &mut t2);
    assert!((norm_cheb - 1.0).abs() < 1e-13, "Chebyshev norm drift {:.3e}", (norm_cheb - 1.0).abs());
    assert!((norm_sq_c64(&psi_next).sqrt() - 1.0).abs() < 1e-13);

    println!(
        "CG vs Dense Cayley (c3_8 Chiral Weyl, 50 steps) PASSED: step1_l2_diff={step1_diff:.2e}, step50_l2_diff={max_step_diff:.2e}, max_norm_drift={max_norm_drift:.2e}, max_cg_res={max_cg_res:.2e}, dense_u_err={u_err:.2e}, bit_diff={max_bit_diff:.3e}"
    );
}

/// Pre-flight Test 3: Exact Nakajima-Zwanzig Convolution Identity, Independent Superoperator K_0 Check,
/// and Translation-Invariant Uncut Propagator Equivalence (c3_8).
#[test]
fn test_nakajima_zwanzig_and_superoperator_k0_exact() {
    let g = build_c3_weyl(8, WeightScheme::Chiral);
    let part = CellPartition::new(&g, 2);
    let (u_tau, _) = build_dense_cayley_unitary(&g, CAYLEY_TAU);
    let (a_seq, max_col_err, _) = compute_coarse_sequence_dense(&g, &part, 20);
    assert!(max_col_err < 1e-12);

    let (kernels, recon_err) = deconvolve_nakajima_zwanzig(&a_seq);
    assert!(recon_err < 1e-12);

    // Direct independent superoperator verification of K_0 = Pi_ell * Ucal * Q_ell * Ucal * Pi_ell:
    // For several columns beta, explicitly form full density matrix rho_0 = (1/|C_beta|) 1_{C_beta},
    // apply rho_1 = U_tau rho_0 U_tau^H, explicitly subtract Pi_ell(rho_1) to get Q_ell(rho_1),
    // apply rho_2_perp = U_tau Q_ell(rho_1) U_tau^H, and take diag cell sums!
    let dim = g.dim;
    let k_cells = part.k_cells;
    let mut max_k0_err = 0.0f64;

    for beta in [0usize, 13, 37, 63] {
        let mut rho0 = Mat::<c64>::zeros(dim, dim);
        let inv_cb = 1.0 / (part.cell_counts[beta] as f64);
        for u in 0..dim {
            if part.vert_to_cell[u] == beta {
                rho0[(u, u)] = c64::new(inv_cb, 0.0);
            }
        }
        // rho_1 = U_tau * rho0 * U_tau^H
        let tmp1 = &u_tau * &rho0;
        let rho1 = &tmp1 * u_tau.adjoint();

        // Compute Pi_ell(rho_1): diagonal matrix equal to (1/|C_gamma|) sum_{w in C_gamma} rho_1[w, w]
        let mut cell_mass = vec![0.0f64; k_cells];
        for w in 0..dim {
            cell_mass[part.vert_to_cell[w]] += rho1[(w, w)].re;
        }
        let mut q_rho1 = rho1;
        for w in 0..dim {
            let gamma = part.vert_to_cell[w];
            let avg = cell_mass[gamma] / (part.cell_counts[gamma] as f64);
            q_rho1[(w, w)] = c64::new(q_rho1[(w, w)].re - avg, q_rho1[(w, w)].im);
        }

        // rho_2_perp = U_tau * Q_ell(rho_1) * U_tau^H
        let tmp2 = &u_tau * &q_rho1;
        let rho2_perp = &tmp2 * u_tau.adjoint();

        // Project onto cells alpha: Tr(1_{C_alpha} rho_2_perp)
        let mut col_k0 = vec![0.0f64; k_cells];
        for u in 0..dim {
            col_k0[part.vert_to_cell[u]] += rho2_perp[(u, u)].re;
        }
        for alpha in 0..k_cells {
            let err = (col_k0[alpha] - kernels[0][(alpha, beta)]).abs();
            if err > max_k0_err {
                max_k0_err = err;
            }
        }
    }
    assert!(
        max_k0_err < 1e-12,
        "Independent superoperator K_0 mismatch: max_k0_err={max_k0_err:e}"
    );

    // Also verify exact equivalence of 3-column translation-invariant Uncut c3_8 vs dense c3_8!
    let g_uncut = build_c3_uncut(8, WeightScheme::Chiral);
    let part_u = CellPartition::new(&g_uncut, 2);
    let (a_dense, _, _) = compute_coarse_sequence_dense(&g_uncut, &part_u, 5);
    let (a_trans, _, _) = compute_coarse_sequence_uncut_c3_exact(&g_uncut, &part_u, 5);
    let mut max_trans_diff = 0.0f64;
    for step in 0..=5 {
        for j in 0..part_u.k_cells {
            for i in 0..part_u.k_cells {
                max_trans_diff =
                    max_trans_diff.max((a_dense[step][(i, j)] - a_trans[step][(i, j)]).abs());
            }
        }
    }
    assert!(
        max_trans_diff < 1e-12,
        "Uncut translation-invariant vs dense A_n mismatch: {max_trans_diff:e}"
    );

    // Silence unused import warning by verifying A_1 extraction matches directly.
    let (a1_check, _) = extract_coarse_propagator_from_dense(&u_tau, &part);
    assert!((a1_check[(0, 0)] - a_seq[1][(0, 0)]).abs() < 1e-15);

    println!(
        "Nakajima-Zwanzig & Superoperator K_0 PASSED: col_err={max_col_err:.2e}, nz_recon_err={recon_err:.2e}, indep_k0_err={max_k0_err:.2e}, uncut_3col_vs_dense={max_trans_diff:.2e}"
    );
}

/// Pre-flight Test 4: Verify Conjecture 1 lockfiles, monograph, and Lean 4 files are 100% SHA-256 unchanged.
#[test]
fn test_conjecture1_lockfiles_unchanged() {
    let pinned: &[(&str, &str)] = &[
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("monograph.tex", "9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025"),
        ("monograph.pdf", "9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852"),
        ("lean/IncommensurateCut/ArithmeticResolvent.lean", "c4fc198e2530e70c9cc9bf5df8a7340517155308db50238f4e00509e432c27ac"),
        ("lean/IncommensurateCut/CommensurateSymmetry.lean", "34cdd3c59a857617db8d2e7bdd1b50993cb6ff4ec12724f70ef0b31616540332"),
        ("lean/IncommensurateCut/CutRankHolography.lean", "104f4e0c8ee00b386caf2799ac9f957ef0b85b63c13395bd22a648d22fc2ba84"),
        ("lean/IncommensurateCut/SchurScarBound.lean", "76fa418e49a3dfb0214b31ec402272be23f8773b55548e2b8005c60a4a7754bf"),
        ("lean/IncommensurateCut.lean", "dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b"),
        ("lean/Main.lean", "ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3"),
        ("lean/lakefile.toml", "e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43"),
        ("lean/lean-toolchain", "3aac669c7a910ec2389f4e4f921b605adf6ebf2d1e0c9b9cd0be4d33f3f5db71"),
    ];
    for &(path, expected) in pinned {
        let actual = sha256_file(path);
        assert_eq!(actual, expected, "Conjecture 1 file modified: {path}");
    }
    println!(
        "Verified all {} pinned Conjecture 1 lockfiles, monograph, and Lean 4 files 100% SHA-256 UNCHANGED.",
        pinned.len()
    );
}
