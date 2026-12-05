#[allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../src/round3/mod.rs"]
mod round3;

#[allow(dead_code)]
#[path = "../src/round4/mod.rs"]
mod round4;

use std::f64::consts::PI;
use std::process::Command;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{
    incommensurate_cut, CutPartition, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::E0_SHIFT;
use incommensurate_cut_experiment::stats::compute_gap_ratio_stats;
use round2::composite::{composite_cut_ring, CompositeRingGraph};
use round2::long_range::{compute_long_range_stats, rk_benchmarks};
use round3::eigen_stats::compute_eigenvector_stats_c64;
use round3::fold_evd::schur_fold_full_evd;
use round4::impedance::{
    build_cut_gram_and_mgram_c64, compute_g_deg_c64, run_round4_boundary_fold,
    symmetrize_hermitian_c64, GRAM_RANK_THRESHOLD,
};

fn extract_bdry_rows_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
) -> (Vec<Vec<(usize, c64)>>, Vec<usize>) {
    let m = cut.m();
    let mut rows = Vec::new();
    let mut d_cut = Vec::new();
    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e = Vec::new();
        for &(v, gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                to_e.push((cut.pos_in_side[v], scheme.weight_c64(gen)));
            }
        }
        if !to_e.is_empty() {
            d_cut.push(to_e.len());
            rows.push(to_e);
        }
    }
    (rows, d_cut)
}

fn frob_norm_diff_c64(a: &Mat<c64>, b: &Mat<c64>) -> f64 {
    assert_eq!(a.nrows(), b.nrows());
    assert_eq!(a.ncols(), b.ncols());
    let mut acc = 0.0f64;
    for j in 0..a.ncols() {
        for i in 0..a.nrows() {
            let d = a[(i, j)] - b[(i, j)];
            acc += d.re * d.re + d.im * d.im;
        }
    }
    acc.sqrt()
}

fn frob_norm_c64(a: &Mat<c64>) -> f64 {
    let mut acc = 0.0f64;
    for j in 0..a.ncols() {
        for i in 0..a.nrows() {
            let z = a[(i, j)];
            acc += z.re * z.re + z.im * z.im;
        }
    }
    acc.sqrt()
}

#[test]
fn test_r4_1_sparse_vs_dense_gcut_and_moore_penrose_projector() {
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let g16 = CompositeRingGraph::new(16);
    let cut16 = composite_cut_ring(&g16);

    let cases: [(&str, &[[(usize, GenId); 6]], &CutPartition); 2] = [
        ("q=13 PSL(2,F_13)", &g13.neighbors, &cut13),
        ("m=16 PSL(2,Z/16Z)", &g16.neighbors, &cut16),
    ];

    for (label, nbrs, cut) in cases {
        let m = cut.m();
        let (rows, d_cut) = extract_bdry_rows_c64(nbrs, cut, WeightScheme::Chiral);
        let b_len = rows.len();

        let (g_sparse, m_gram, u_act, summary) = build_cut_gram_and_mgram_c64(m, &rows, &d_cut);

        // Explicit dense H_{dR, E} * H_{dR, E}^H
        let mut h_re = Mat::<c64>::zeros(b_len, m);
        for bi in 0..b_len {
            for &(j_e, w) in &rows[bi] {
                h_re[(bi, j_e)] = w;
            }
        }
        let g_dense = &h_re * h_re.adjoint();

        let mut max_entry_diff = 0.0f64;
        for j in 0..b_len {
            for i in 0..b_len {
                let d = g_sparse[(i, j)] - g_dense[(i, j)];
                let mag = (d.re * d.re + d.im * d.im).sqrt();
                if mag > max_entry_diff {
                    max_entry_diff = mag;
                }
            }
        }
        assert_eq!(max_entry_diff, 0.0, "{label}: sparse vs dense G_cut diff != 0");

        // Independent EVD check on G_cut to verify PSD (min_gamma >= -1e-13) and matching rank.
        let evd_g = g_sparse.self_adjoint_eigen(Side::Lower).unwrap();
        let gammas_evd: Vec<f64> = evd_g.S().column_vector().iter().map(|z| z.re).collect();
        let min_gamma = gammas_evd.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(min_gamma >= -1e-13, "{label}: min(gamma) = {min_gamma:e}");
        let evd_rank = gammas_evd
            .iter()
            .filter(|&&g| g > GRAM_RANK_THRESHOLD)
            .count();
        assert_eq!(evd_rank, summary.rank_g_cut);

        // Verify P_im_G = U_act * U_act^H equals M_gram * G_cut * M_gram to < 1e-12 relative Frobenius norm.
        let p_im_g = &u_act * u_act.adjoint();
        let prod = &m_gram * &g_sparse * &m_gram;
        let proj_err = frob_norm_diff_c64(&prod, &p_im_g);
        let proj_err_rel = proj_err / frob_norm_c64(&p_im_g);
        assert!(
            proj_err_rel < 1e-12,
            "{label}: ||G^(+/2) G G^(+/2) - P_im_G||_F / ||P_im_G||_F = {proj_err_rel:e} (abs={proj_err:e})"
        );

        println!(
            "[PASS] R4-Test 1 ({label}): B={b_len}, rank(G_cut)={}, gamma_min_pos={:.3e}, gamma_max={:.3e}, sparse-dense diff=0.0, min_gamma_evd={min_gamma:.2e}, ||M G M - P_im_G||_F = {proj_err:.2e} (rel={proj_err_rel:.2e}).",
            summary.rank_g_cut, summary.gamma_min_pos, summary.gamma_max
        );
    }
}

#[test]
fn test_r4_2_polar_isometry_equivalence_q13() {
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let m = cut13.m();
    let (rows, d_cut) = extract_bdry_rows_c64(&g13.neighbors, &cut13, WeightScheme::Chiral);
    let b_len = rows.len();

    let (_g_cut, m_gram, u_act, summary) = build_cut_gram_and_mgram_c64(m, &rows, &d_cut);

    // Dense H_{dR, E} (B x M) and polar coupling matrix Q_W = M_gram * H_{dR, E}.
    let mut h_re = Mat::<c64>::zeros(b_len, m);
    for bi in 0..b_len {
        for &(j_e, w) in &rows[bi] {
            h_re[(bi, j_e)] = w;
        }
    }
    let q_w = &m_gram * &h_re;
    let qw_qwh = &q_w * q_w.adjoint();

    // P_im_G = U_act * U_act^H.
    let p_im_g = &u_act * u_act.adjoint();
    let isom_err = frob_norm_diff_c64(&qw_qwh, &p_im_g);
    let isom_err_rel = isom_err / frob_norm_c64(&p_im_g);
    assert!(
        isom_err_rel < 1e-12,
        "||Q_W Q_W^H - P_im_G||_F / ||P_im_G||_F = {isom_err_rel:e} (abs={isom_err:e})"
    );

    // Explicitly solve (H_EE - 0.5 I) X = H_{E, dR} and (H_EE - 0.5 I) Y = Q_W^H.
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        let u = cut13.e_verts[i_e];
        for &(v, gen) in &g13.neighbors[u] {
            if !cut13.is_in_r[v] {
                a_ee[(i_e, cut13.pos_in_side[v])] = WeightScheme::Chiral.weight_c64(gen);
            }
        }
    }
    let lu = a_ee.partial_piv_lu();
    let h_er = Mat::from_fn(m, b_len, |i, j| h_re[(j, i)].conj());
    let x_raw = lu.solve(&h_er);
    let mut sigma_raw = &h_re * &x_raw;
    symmetrize_hermitian_c64(&mut sigma_raw);
    let mut sigma_gram_via_m = &m_gram * &sigma_raw * &m_gram;
    symmetrize_hermitian_c64(&mut sigma_gram_via_m);

    let q_w_adj = Mat::from_fn(m, b_len, |i, j| q_w[(j, i)].conj());
    let y_polar = lu.solve(&q_w_adj);
    let mut sigma_gram_via_polar = &q_w * &y_polar;
    symmetrize_hermitian_c64(&mut sigma_gram_via_polar);

    let rel_err =
        frob_norm_diff_c64(&sigma_gram_via_m, &sigma_gram_via_polar) / frob_norm_c64(&sigma_gram_via_m);
    assert!(
        rel_err < 1e-12,
        "Polar equivalence relative Frobenius error {rel_err:e} >= 1e-12"
    );

    println!(
        "[PASS] R4-Test 2 (q=13 Polar Isometry): rank={}, ||Q_W Q_W^H - P_im_G||_F = {isom_err:.2e} (rel={isom_err_rel:.2e}), rel ||Q_W (H_EE-0.5)^-1 Q_W^H - M Sigma_raw M||_F = {rel_err:.2e}.",
        summary.rank_g_cut
    );
}

#[test]
fn test_r4_3_synthetic_heterogeneous_port_recovery_control() {
    let dim_b = 180usize;
    let d_cut: Vec<usize> = (0..dim_b).map(|u| (u % 6) + 1).collect();

    // Exact 180 x 180 unitary DFT basis U_dft and positive strictly increasing spectrum lambda_0.
    let inv_sqrt_b = 1.0 / (dim_b as f64).sqrt();
    let mut u_dft = Mat::<c64>::zeros(dim_b, dim_b);
    let lambda_0: Vec<f64> = (0..dim_b).map(|k| 1.0 + 0.05 * (k as f64)).collect();
    for k in 0..dim_b {
        for j in 0..dim_b {
            let ang = 2.0 * PI * ((j * k) as f64) / (dim_b as f64);
            u_dft[(j, k)] = c64::new(ang.cos() * inv_sqrt_b, ang.sin() * inv_sqrt_b);
        }
    }

    // H_base = U_dft * diag(lambda_0) * U_dft^H
    let mut u_scaled = Mat::<c64>::zeros(dim_b, dim_b);
    for k in 0..dim_b {
        let lam = lambda_0[k];
        for j in 0..dim_b {
            let z = u_dft[(j, k)];
            u_scaled[(j, k)] = c64::new(z.re * lam, z.im * lam);
        }
    }
    let mut h_base = &u_scaled * u_dft.adjoint();
    symmetrize_hermitian_c64(&mut h_base);

    // Conjugate by heterogeneous port weights D_cut^{1/2}: Sigma_syn = D_cut^{1/2} * H_base * D_cut^{1/2}.
    let sqrt_d: Vec<f64> = d_cut.iter().map(|&d| (d as f64).sqrt()).collect();
    let mut sigma_syn = Mat::<c64>::zeros(dim_b, dim_b);
    for j in 0..dim_b {
        for i in 0..dim_b {
            let s = sqrt_d[i] * sqrt_d[j];
            let z = h_base[(i, j)];
            sigma_syn[(i, j)] = c64::new(z.re * s, z.im * s);
        }
    }
    symmetrize_hermitian_c64(&mut sigma_syn);

    // Verify raw Sigma_syn has inflated <i2_tilde> > 1.25 and G_deg > 1.25.
    let evd_syn = sigma_syn.self_adjoint_eigen(Side::Lower).unwrap();
    let evals_syn: Vec<f64> = evd_syn.S().column_vector().iter().map(|z| z.re).collect();
    let st_syn = compute_eigenvector_stats_c64(&evals_syn, evd_syn.U(), false, false, false);
    let gd_syn = compute_g_deg_c64(&evals_syn, evd_syn.U(), &d_cut, false);
    assert!(
        st_syn.i2_tilde_mean > 1.25 && gd_syn.g_deg > 1.25,
        "Expected inflated synthetic raw stats > 1.25, got i2={}, G_deg={}",
        st_syn.i2_tilde_mean,
        gd_syn.g_deg
    );

    // Apply D_cut^{-1/2} normalization and verify exact uninflated recovery.
    let mut sigma_rec = Mat::<c64>::zeros(dim_b, dim_b);
    for j in 0..dim_b {
        for i in 0..dim_b {
            let s = 1.0 / (sqrt_d[i] * sqrt_d[j]);
            let z = sigma_syn[(i, j)];
            sigma_rec[(i, j)] = c64::new(z.re * s, z.im * s);
        }
    }
    symmetrize_hermitian_c64(&mut sigma_rec);

    let evd_rec = sigma_rec.self_adjoint_eigen(Side::Lower).unwrap();
    let evals_rec: Vec<f64> = evd_rec.S().column_vector().iter().map(|z| z.re).collect();
    let st_rec = compute_eigenvector_stats_c64(&evals_rec, evd_rec.U(), false, false, false);
    let gd_rec = compute_g_deg_c64(&evals_rec, evd_rec.U(), &d_cut, false);

    let expected_i2_dft = ((dim_b + 1) as f64) / (dim_b as f64);
    assert!(
        (st_rec.i2_tilde_mean - expected_i2_dft).abs() < 1e-12,
        "Recovered <i2_tilde> = {} != {expected_i2_dft}",
        st_rec.i2_tilde_mean
    );
    assert!(
        (gd_rec.g_deg - 1.0).abs() < 1e-12,
        "Recovered G_deg = {} != 1.0",
        gd_rec.g_deg
    );

    println!(
        "[PASS] R4-Test 3 (Synthetic B=180 Port Recovery): raw inflated (<i2>={:.4}, G_deg={:.4}) -> D_cut^(-1/2) recovered (<i2>={:.12} exact 181/180, G_deg={:.12}).",
        st_syn.i2_tilde_mean, gd_syn.g_deg, st_rec.i2_tilde_mean, gd_rec.g_deg
    );
}

#[test]
fn test_r4_4_cross_round_agreement_and_bit_repeatability_q13() {
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let rk_b = rk_benchmarks();

    // Round 3 reference directly from schur_fold_full_evd + Round 2 long_range.
    let r3_ref = schur_fold_full_evd(&g13.neighbors, &cut13, WeightScheme::Chiral, false);
    let r2_lr_ref = compute_long_range_stats(&r3_ref.sigma_eigenvalues, true, &rk_b);

    // Two independent Round 4 runs.
    let run1 = run_round4_boundary_fold(
        "test",
        "PSL(2,F_13)",
        13,
        "D_chiral_inc",
        g13.n(),
        &g13.neighbors,
        &cut13,
        WeightScheme::Chiral,
        true,
        false,
        &rk_b,
    );
    let run2 = run_round4_boundary_fold(
        "test",
        "PSL(2,F_13)",
        13,
        "D_chiral_inc",
        g13.n(),
        &g13.neighbors,
        &cut13,
        WeightScheme::Chiral,
        true,
        false,
        &rk_b,
    );

    // Cross-round exact agreement (< 1e-12) on Sigma_raw.
    let (r1_gap_ref, _) = compute_gap_ratio_stats(&r3_ref.sigma_eigenvalues, true);
    let diff_r = (run1.sigma_raw.gap_stats.mean_r - r1_gap_ref.mean_r).abs();
    let diff_slope = (run1.sigma_raw.long_range.as_ref().unwrap().slope_w - r2_lr_ref.slope_w).abs();
    let diff_i2 = (run1.sigma_raw.eigen_stats.i2_tilde_mean - r3_ref.sigma_stats.i2_tilde_mean).abs();
    let diff_ks = (run1.sigma_raw.eigen_stats.ks_gue - r3_ref.sigma_stats.ks_gue).abs();
    let diff_qt = (run1.sigma_raw.eigen_stats.q_t_mean - r3_ref.sigma_stats.q_t_mean).abs();

    assert!(diff_r < 1e-12, "mean_r mismatch {diff_r:e}");
    assert!(diff_slope < 1e-12, "slope_W mismatch {diff_slope:e}");
    assert!(diff_i2 < 1e-12, "i2_tilde mismatch {diff_i2:e}");
    assert!(diff_ks < 1e-12, "ks_gue mismatch {diff_ks:e}");
    assert!(diff_qt < 1e-12, "q_t mismatch {diff_qt:e}");

    // Bit-identical repeatability across Sigma_raw, Sigma_diag, Sigma_gram.
    for (a, b) in [
        (&run1.sigma_raw, &run2.sigma_raw),
        (&run1.sigma_diag, &run2.sigma_diag),
        (&run1.sigma_gram, &run2.sigma_gram),
    ] {
        assert_eq!(a.gap_stats.mean_r, b.gap_stats.mean_r);
        assert_eq!(
            a.long_range.as_ref().unwrap().slope_w,
            b.long_range.as_ref().unwrap().slope_w
        );
        assert_eq!(a.eigen_stats.i2_tilde_mean, b.eigen_stats.i2_tilde_mean);
        assert_eq!(a.eigen_stats.ks_gue, b.eigen_stats.ks_gue);
        assert_eq!(a.deg_strat.g_deg, b.deg_strat.g_deg);
    }

    println!(
        "[PASS] R4-Test 4 (q=13 Cross-Round & Repeatability): Sigma_raw diffs vs R1/R2/R3: <r>={diff_r:.2e}, slope={diff_slope:.2e}, i2={diff_i2:.2e}, ks={diff_ks:.2e}, Q_T={diff_qt:.2e}; Sigma_raw/diag/gram bit-identical repeat = 0.000e0."
    );
}

#[test]
fn test_r4_5_all_34_prior_round123_sha256_integrity() {
    let expected_hashes: [(&str, &str); 34] = [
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

    println!("[PASS] R4-Test 5: All 34 prior Round 1 (13), Round 2 (11), and Round 3 (10) files verified UNCHANGED via SHA-256.");
}
