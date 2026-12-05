#[allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../src/round3/mod.rs"]
mod round3;

use std::f64::consts::PI;
use std::process::Command;

use faer::{c64, Mat};
use incommensurate_cut_experiment::group::{incommensurate_cut, PslGraph, WeightScheme};
use incommensurate_cut_experiment::schur::schur_fold_and_eigenvalues;
use round2::composite::{
    composite_cut_ring, schur_fold_ring_and_eigenvalues, CompositeRingGraph,
};
use round3::eigen_stats::{
    compute_eigenvector_stats_c64, ds_goe_exact, ds_gue_exact, f_gue_exact, s_haar_goe_exact,
    GoeCdfTable,
};
use round3::fold_evd::schur_fold_full_evd;

#[test]
fn test_r3_1_exact_finite_d_analytical_formulas_and_beta_quadrature() {
    // Exact analytical values for D = 4 and D = 5.
    let s4 = s_haar_goe_exact(4);
    let ds4 = ds_goe_exact(4);
    assert!((s4 - (2.0 * 2.0_f64.ln() - 0.5)).abs() < 1e-15);
    assert!((ds4 - 0.5).abs() < 1e-15);

    let s5 = s_haar_goe_exact(5);
    let ds5 = ds_goe_exact(5);
    assert!((s5 - 16.0 / 15.0).abs() < 1e-15);
    assert!((ds5 - (5.0_f64.ln() - 16.0 / 15.0)).abs() < 1e-15);

    // Check GUE entropy deficit at D = 4 and asymptotic check.
    let ds4_gue = ds_gue_exact(4);
    let expected_ds4_gue = 4.0_f64.ln() - (1.0 + 0.5 + 1.0 / 3.0 + 0.25 - 1.0);
    assert!((ds4_gue - expected_ds4_gue).abs() < 1e-15);

    // Independent 50,000-point midpoint Beta(1/2, (D - 1)/2) quadrature in s = sqrt(x) in [0, sqrt(D)].
    const N_QUAD: usize = 50_000;
    for &d in &[4usize, 5usize, 100usize] {
        let df = d as f64;
        let sqrt_d = df.sqrt();
        let ds_step = sqrt_d / (N_QUAD as f64);

        let mut total_w = 0.0f64;
        let mut entropy_num = 0.0f64;
        let mut weights = Vec::with_capacity(N_QUAD);
        let mut s_mids = Vec::with_capacity(N_QUAD);

        for i in 0..N_QUAD {
            let s = ((i as f64) + 0.5) * ds_step;
            let y = (s * s) / df;
            let w = (0.5 * ((d - 3) as f64) * (-y).ln_1p()).exp() * ds_step;
            total_w += w;
            if y > 0.0 {
                entropy_num += (-df * y * y.ln()) * w;
            }
            weights.push(w);
            s_mids.push(s);
        }

        let s_haar_quad = entropy_num / total_w;
        let s_haar_exact = s_haar_goe_exact(d);
        let ent_err = (s_haar_quad - s_haar_exact).abs();
        assert!(
            ent_err < 1e-7,
            "GOE Haar entropy mismatch at D={d}: quad={s_haar_quad}, exact={s_haar_exact}, err={ent_err:e}"
        );

        let cdf_table = GoeCdfTable::new(d);
        let mut max_cdf_err = 0.0f64;
        for &x in &[0.01f64, 0.05, 0.25, 1.0, 2.0, 3.5] {
            if x >= df {
                continue;
            }
            let s_cut = x.sqrt();
            // Independent midpoint CDF over [0, s_cut] with 50,000 points.
            let ds_sub = s_cut / (N_QUAD as f64);
            let mut sub_int = 0.0f64;
            for i in 0..N_QUAD {
                let s = ((i as f64) + 0.5) * ds_sub;
                let y = (s * s) / df;
                sub_int += (0.5 * ((d - 3) as f64) * (-y).ln_1p()).exp() * ds_sub;
            }
            let cdf_quad = sub_int / total_w;
            let cdf_simpson = cdf_table.eval(x);
            let err = (cdf_simpson - cdf_quad).abs();
            if err > max_cdf_err {
                max_cdf_err = err;
            }
            assert!(
                err < 1e-8,
                "F_GOE_{d}({x}) mismatch: simpson={cdf_simpson}, quad={cdf_quad}, err={err:e}"
            );
            // Also cross-check against exact closed-form at D = 4, x = 1: 1/3 + sqrt(3)/(2*pi).
            if d == 4 && (x - 1.0).abs() < 1e-12 {
                let exact_d4_x1 = (1.0 / 3.0) + 3.0_f64.sqrt() / (2.0 * PI);
                assert!(
                    (cdf_simpson - exact_d4_x1).abs() < 1e-12,
                    "F_GOE_4(1) exact mismatch: simpson={cdf_simpson}, exact={exact_d4_x1}"
                );
            }
        }

        // Verify F_GUE_D(x) in [0, 1] and matches 1 - (1 - x/D)^(D-1) exactly.
        let fg05 = f_gue_exact(0.05, d);
        let expected_fg05 = 1.0 - (1.0 - 0.05 / df).powi((d - 1) as i32);
        assert!((fg05 - expected_fg05).abs() < 1e-14);

        println!(
            "[PASS] R3-Test 1 (D={d:>3}): S_haar_GOE={s_haar_exact:.8} (dS={:.8}, quad_err={ent_err:.2e}); max F_GOE_D err = {max_cdf_err:.2e} < 1e-8.",
            ds_goe_exact(d)
        );
    }
}

#[test]
fn test_r3_2_flat_unitary_dft_bloch_control() {
    let d = 256usize;
    let inv_sqrt_d = 1.0 / (d as f64).sqrt();
    let mut u_dft = Mat::<c64>::zeros(d, d);
    let evals: Vec<f64> = (0..d).map(|k| (k as f64) + 1.0).collect();

    for k in 0..d {
        for j in 0..d {
            let angle = 2.0 * PI * ((j * k) as f64) / (d as f64);
            u_dft[(j, k)] = c64::new(angle.cos() * inv_sqrt_d, angle.sin() * inv_sqrt_d);
        }
    }

    let stats = compute_eigenvector_stats_c64(&evals, u_dft.as_ref(), false, false, false);
    // Exact finite-D flat plane-wave values:
    //   IPR_raw = 1.0 exactly;
    //   I2_tilde = (D + 1) / D = 257 / 256 (Weingarten finite-D normalization);
    //   I3_tilde = (D + 1)(D + 2) / D^2 = (257 * 258) / 256^2.
    let expected_i2 = ((d + 1) as f64) / (d as f64);
    let expected_i3 = (((d + 1) * (d + 2)) as f64) / ((d * d) as f64);
    assert!(
        (stats.ipr_raw_mean - 1.0).abs() < 1e-12,
        "DFT <ipr_raw> = {} != 1.0",
        stats.ipr_raw_mean
    );
    assert!(
        (stats.i2_tilde_mean - expected_i2).abs() < 1e-12,
        "DFT <i2_tilde> = {} != {expected_i2}",
        stats.i2_tilde_mean
    );
    assert!(
        (stats.i3_tilde_mean - expected_i3).abs() < 1e-12,
        "DFT <i3_tilde> = {} != {expected_i3}",
        stats.i3_tilde_mean
    );
    assert!(
        stats.ds_tilde_mean.abs() < 1e-12,
        "DFT <dS_tilde> = {} != 0.0",
        stats.ds_tilde_mean
    );
    assert_eq!(stats.f_nodal, 0.0, "DFT f_nodal != 0.0");
    assert_eq!(stats.f_tail, 0.0, "DFT f_tail != 0.0");
    assert!((stats.pool_x_mean - 1.0).abs() < 1e-12);

    println!(
        "[PASS] R3-Test 2 (256x256 Unitary DFT): <ipr_raw>={:.12}, <i2_tilde>={:.12} (exact 257/256), <i3_tilde>={:.12} (exact 257*258/256^2), <dS_tilde>={:.3e}, f_nodal={}, f_tail={}.",
        stats.ipr_raw_mean, stats.i2_tilde_mean, stats.i3_tilde_mean, stats.ds_tilde_mean, stats.f_nodal, stats.f_tail
    );
}

#[test]
fn test_r3_3_subspace_null_kernel_invariance() {
    // Embed D_act = 32 active vectors into ambient dimension B = 64 with non-uniform weights p_u < 1
    // and complex phase structure (so P_A != conj(P_A)).
    let d_act = 32usize;
    let dim_b = 64usize;

    let mut u_base = Mat::<c64>::zeros(dim_b, dim_b);
    let mut evals = vec![0.0f64; dim_b];

    // First 32 columns: active subspace (eigenvalues 1..=32).
    // - j in 0..16: (e_{2j} + e_{2j+1}) / sqrt(2) -> p_u = 0.5
    // - j in 16..32: cos(theta_j)*e_{2j} + i*sin(theta_j)*e_{2j+1} -> non-uniform p_u & complex P_A
    let inv_sqrt2 = 1.0 / 2.0_f64.sqrt();
    for j in 0..16 {
        evals[j] = (j as f64) + 1.0;
        u_base[(2 * j, j)] = c64::new(inv_sqrt2, 0.0);
        u_base[(2 * j + 1, j)] = c64::new(inv_sqrt2, 0.0);
        // Orthogonal null vector in column 32 + j
        u_base[(2 * j, d_act + j)] = c64::new(inv_sqrt2, 0.0);
        u_base[(2 * j + 1, d_act + j)] = c64::new(-inv_sqrt2, 0.0);
    }
    for j in 16..32 {
        let th = 0.3 + 0.04 * ((j - 16) as f64);
        let (s, c) = th.sin_cos();
        evals[j] = (j as f64) + 1.0;
        u_base[(2 * j, j)] = c64::new(c, 0.0);
        u_base[(2 * j + 1, j)] = c64::new(0.0, s);
        // Orthogonal null vector: -i*sin(th)*e_{2j} + cos(th)*e_{2j+1} (check <act, null> = -i*c*s + (-i*s)*c? wait:
        // <a, b> = conj(a_0)*b_0 + conj(a_1)*b_1 = c*(i*s) + (-i*s)*c = 0!)
        u_base[(2 * j, d_act + j)] = c64::new(0.0, s);
        u_base[(2 * j + 1, d_act + j)] = c64::new(c, 0.0);
    }

    // Build an arbitrary deterministic 32x32 complex unitary rotation W = DFT_32 * diag(exp(i * 0.7 * k^2)).
    let mut w_rot = Mat::<c64>::zeros(d_act, d_act);
    let inv_sqrt_d = 1.0 / (d_act as f64).sqrt();
    for k in 0..d_act {
        let phase = 0.7 * ((k * k) as f64);
        for j in 0..d_act {
            let ang = 2.0 * PI * ((j * k) as f64) / (d_act as f64) + phase;
            w_rot[(j, k)] = c64::new(ang.cos() * inv_sqrt_d, ang.sin() * inv_sqrt_d);
        }
    }

    // Rotate active block U_act' = U_act * W_rot; keep null block unchanged.
    let mut u_act_orig = Mat::<c64>::zeros(dim_b, d_act);
    for j in 0..d_act {
        for i in 0..dim_b {
            u_act_orig[(i, j)] = u_base[(i, j)];
        }
    }
    let u_act_rot = &u_act_orig * &w_rot;
    let mut u_rotated = u_base.clone();
    for j in 0..d_act {
        for i in 0..dim_b {
            u_rotated[(i, j)] = u_act_rot[(i, j)];
        }
    }

    let s1 = compute_eigenvector_stats_c64(&evals, u_base.as_ref(), true, false, false);
    let s2 = compute_eigenvector_stats_c64(&evals, u_rotated.as_ref(), true, false, false);

    assert_eq!(s1.d_active, d_act);
    assert_eq!(s2.d_active, d_act);
    assert!((s1.p2_sum - s2.p2_sum).abs() < 1e-12);
    assert!((s1.p3_sum - s2.p3_sum).abs() < 1e-12);
    assert!((s1.s_geom - s2.s_geom).abs() < 1e-12);
    assert!((s1.tr_pa_pa_conj - s2.tr_pa_pa_conj).abs() < 1e-12);

    // Direct explicit verification against Tr(P_A * conj(P_A)) using B x B matrix P_A = U_act * U_act^H.
    let p_a = &u_act_orig * u_act_orig.adjoint();
    let mut explicit_tr = c64::new(0.0, 0.0);
    for i in 0..dim_b {
        for j in 0..dim_b {
            explicit_tr += p_a[(i, j)] * p_a[(j, i)].conj();
        }
    }
    assert!(explicit_tr.im.abs() < 1e-12);
    assert!(
        (explicit_tr.re - s1.tr_pa_pa_conj).abs() < 1e-12,
        "Tr(P_A * conj(P_A)) mismatch: explicit={} vs ||U_act^T U_act||_F^2={}",
        explicit_tr.re,
        s1.tr_pa_pa_conj
    );

    println!(
        "[PASS] R3-Test 3 (Subspace Invariance, B=64, D_act=32): p2_sum={:.6} (diff={:.2e}), s_geom={:.6} (diff={:.2e}), Tr(P_A conj(P_A))={:.6} (rot_diff={:.2e}, direct_diff={:.2e}).",
        s1.p2_sum,
        (s1.p2_sum - s2.p2_sum).abs(),
        s1.s_geom,
        (s1.s_geom - s2.s_geom).abs(),
        s1.tr_pa_pa_conj,
        (s1.tr_pa_pa_conj - s2.tr_pa_pa_conj).abs(),
        (explicit_tr.re - s1.tr_pa_pa_conj).abs()
    );
}

#[test]
fn test_r3_4_evd_accuracy_eigenvalue_match_and_bit_repeatability() {
    // 1. q = 13 PSL(2, F_13) Chiral R_inc
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let r1_fold = schur_fold_and_eigenvalues(&g13, &cut13, WeightScheme::Chiral);
    let r3_a = schur_fold_full_evd(&g13.neighbors, &cut13, WeightScheme::Chiral, false);
    let r3_b = schur_fold_full_evd(&g13.neighbors, &cut13, WeightScheme::Chiral, false);

    assert!(r3_a.sigma_evd_recon_res < 1e-12);
    assert!(r3_a.sigma_evd_ortho_err < 1e-12);
    assert!(r3_a.heff_evd_recon_res < 1e-12);
    assert!(r3_a.heff_evd_ortho_err < 1e-12);

    let rel_match_sig = r1_fold
        .sigma_dr_eigenvalues
        .iter()
        .zip(r3_a.sigma_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / a.abs().max(1.0))
        .fold(0.0f64, f64::max);
    let rel_match_heff = r1_fold
        .h_eff_eigenvalues
        .iter()
        .zip(r3_a.heff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / a.abs().max(1.0))
        .fold(0.0f64, f64::max);
    assert!(rel_match_sig < 1e-12, "q=13 Sigma_dR eval mismatch {rel_match_sig:e}");
    assert!(rel_match_heff < 1e-12, "q=13 H_eff eval mismatch {rel_match_heff:e}");

    let rep_eval_diff = r3_a
        .sigma_eigenvalues
        .iter()
        .zip(r3_b.sigma_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert_eq!(rep_eval_diff, 0.0, "q=13 EVD not bit-identical");
    assert_eq!(r3_a.sigma_stats.i2_tilde_mean, r3_b.sigma_stats.i2_tilde_mean);
    assert_eq!(r3_a.sigma_stats.ks_gue, r3_b.sigma_stats.ks_gue);
    assert_eq!(r3_a.bath_stats.bath_i2_mean, r3_b.bath_stats.bath_i2_mean);

    // 2. m = 16 PSL(2, Z/16Z) Chiral R_comp
    let g16 = CompositeRingGraph::new(16);
    let cut16 = composite_cut_ring(&g16);
    let r2_fold = schur_fold_ring_and_eigenvalues(&g16, &cut16, WeightScheme::Chiral);
    let r3_16a = schur_fold_full_evd(&g16.neighbors, &cut16, WeightScheme::Chiral, false);
    let r3_16b = schur_fold_full_evd(&g16.neighbors, &cut16, WeightScheme::Chiral, false);

    assert!(r3_16a.sigma_evd_recon_res < 1e-12);
    assert!(r3_16a.sigma_evd_ortho_err < 1e-12);
    assert!(r3_16a.heff_evd_recon_res < 1e-12);
    assert!(r3_16a.heff_evd_ortho_err < 1e-12);

    let rel_match_16 = r2_fold
        .sigma_dr_eigenvalues
        .iter()
        .zip(r3_16a.sigma_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / a.abs().max(1.0))
        .fold(0.0f64, f64::max);
    assert!(rel_match_16 < 1e-12, "m=16 Sigma_dR eval mismatch {rel_match_16:e}");
    assert_eq!(r3_16a.sigma_stats.i2_tilde_mean, r3_16b.sigma_stats.i2_tilde_mean);
    assert_eq!(r3_16a.bath_stats.bath_i2_mean, r3_16b.bath_stats.bath_i2_mean);

    println!(
        "[PASS] R3-Test 4 (q=13 & m=16 EVD): q=13 recon=({:.2e},{:.2e}), ortho=({:.2e},{:.2e}), R1_match=({rel_match_sig:.2e},{rel_match_heff:.2e}); m=16 recon=({:.2e},{:.2e}), ortho=({:.2e},{:.2e}), R2_match={rel_match_16:.2e}; bit-identical repeat=0.000e0.",
        r3_a.sigma_evd_recon_res,
        r3_a.heff_evd_recon_res,
        r3_a.sigma_evd_ortho_err,
        r3_a.heff_evd_ortho_err,
        r3_16a.sigma_evd_recon_res,
        r3_16a.heff_evd_recon_res,
        r3_16a.sigma_evd_ortho_err,
        r3_16a.heff_evd_ortho_err
    );
}

#[test]
fn test_r3_5_round1_and_round2_sha256_integrity() {
    let expected_hashes: [(&str, &str); 24] = [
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

    println!("[PASS] R3-Test 5: All 13 Round 1 files and all 11 Round 2 files verified UNCHANGED via SHA-256.");
}
