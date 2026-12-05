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
#[path = "../src/conj3/mod.rs"]
mod conj3;

use std::f64::consts::PI;
use std::process::Command;

use faer::c64;
use incommensurate_cut_experiment::group::WeightScheme;

use conj2::superop::{compute_coarse_sequence_dense, CellPartition};
use conj2::weyl::build_c3_weyl;
use conj3::eth::{
    analyze_eth_observable, build_cell_fourier_diag, build_normalized_cosine_obs,
    compute_verified_evd, erf_f64, project_complex_diag_intensity_sq, project_real_diag_to_eig,
};
use conj3::kubo::{
    analyze_kubo_mode, compute_s_eig_trajectory, poisson_density_bin_avg, poisson_kernel,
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

/// Pre-flight Test 1:
/// 1) Verify on c3_8 Chiral Weyl that eigenbasis S_eig(q, n) matches exact Track A S_TrackA(q, n)
///    from `compute_coarse_sequence_dense` to < 1e-13 across ALL 4 modes and ALL n = 0..=20.
/// 2) Verify exact Parseval sum rule (1/M_gc) * sum_{a,b} |O_eig[a,b]|^2 == 1.0 to < 1e-13.
/// 3) Verify deterministic `erf_f64` accuracy < 1e-14 against exact mathematical references.
#[test]
fn test_c3_1_eigenbasis_track_a_bridge_and_parseval_c3_8() {
    // Verify erf_f64 precision across both Taylor (|x| <= 3.5) and Lentz CF (|x| > 3.5) regimes.
    let erf_refs = [
        (0.0, 0.0),
        (0.5, 0.5204998778130465),
        (1.0, 0.8427007929497149),
        (2.0, 0.9953222650189527),
        (3.0, 0.9999779095030014),
        (3.6, 0.9999996441370085),
        (4.0, 0.9999999845827421),
    ];
    for (x, expected) in erf_refs {
        let got = erf_f64(x);
        assert!(
            (got - expected).abs() < 1e-14,
            "erf_f64({x}) = {got:.16}, expected {expected:.16}"
        );
    }

    let graph = build_c3_weyl(8, WeightScheme::Chiral);
    let part = CellPartition::new(&graph, 2);
    let n_max = 20usize;

    // Exact Track A dense propagator sequence A_0..=A_20.
    let (a_seq, col_err, u_err) = compute_coarse_sequence_dense(&graph, &part, n_max);
    assert!(col_err < 1e-13 && u_err < 1e-13);

    // Exact Hermitian EVD of H_RR_gc.
    let evd = compute_verified_evd(&graph);
    let phis = evd.phis();
    let k = part.k_cells;
    let m_f = part.m as f64;
    let ell_f = part.ell as f64;
    let total_sites = graph.dim as f64;
    let pi_vec: Vec<f64> = part
        .cell_counts
        .iter()
        .map(|&c| (c as f64) / total_sites)
        .collect();

    let modes = [
        ("q_100", [1, 0, 0]),
        ("q_110", [1, 1, 0]),
        ("q_1m10", [1, -1, 0]),
        ("q_111", [1, 1, 1]),
    ];

    let mut global_max_diff = 0.0f64;
    for (label, qi) in modes {
        // Compute S_TrackA(q, 0..=20) directly from A_n using superop.rs formula.
        let q = [
            2.0 * PI * (qi[0] as f64) / m_f,
            2.0 * PI * (qi[1] as f64) / m_f,
            2.0 * PI * (qi[2] as f64) / m_f,
        ];
        let phases: Vec<c64> = (0..k)
            .map(|alpha| {
                let c = part.cell_coords[alpha];
                let dot = q[0] * (c[0] as f64) * ell_f
                    + q[1] * (c[1] as f64) * ell_f
                    + q[2] * (c[2] as f64) * ell_f;
                c64::new(dot.cos(), dot.sin())
            })
            .collect();
        let init_vec: Vec<c64> = (0..k)
            .map(|b| c64::new(phases[b].re * pi_vec[b], phases[b].im * pi_vec[b]))
            .collect();

        let mut s_track_a = Vec::with_capacity(n_max + 1);
        for a_n in &a_seq {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for alpha in 0..k {
                let mut row_re = 0.0f64;
                let mut row_im = 0.0f64;
                for beta in 0..k {
                    let a_ab = a_n[(alpha, beta)];
                    row_re += a_ab * init_vec[beta].re;
                    row_im += a_ab * init_vec[beta].im;
                }
                let pc = phases[alpha].conj();
                re += pc.re * row_re - pc.im * row_im;
                im += pc.re * row_im + pc.im * row_re;
            }
            s_track_a.push((re * re + im * im).sqrt());
        }

        // Compute S_eig(q, 0..=20) purely from eigenbasis F_eig.
        let (f_diag, _, _) = build_cell_fourier_diag(&part, qi);
        let p_mat = project_complex_diag_intensity_sq(&evd, &f_diag);
        let s_eig = compute_s_eig_trajectory(&p_mat, phis, n_max);

        for n in 0..=n_max {
            let diff = (s_eig[n] - s_track_a[n]).abs();
            if diff > global_max_diff {
                global_max_diff = diff;
            }
            assert!(
                diff < 1e-13,
                "Bridge mismatch on {label} n={n}: S_eig={:.16}, S_TrackA={:.16}, diff={diff:e}",
                s_eig[n],
                s_track_a[n]
            );
        }
    }

    // Verify exact Parseval sum rule (1/M_gc) * sum_{a,b} |O_eig[a,b]|^2 == 1.0 to < 1e-13.
    let mut max_parseval_err = 0.0f64;
    for (label, qi) in [("O_q100", [1, 0, 0]), ("O_q111", [1, 1, 1])] {
        let (o_diag, _) = build_normalized_cosine_obs(&part, qi);
        let o_eig = project_real_diag_to_eig(&evd, &o_diag);
        let rep = analyze_eth_observable(label, &o_eig, phis);
        assert!(
            rep.parseval_sum_rule_err < 1e-13,
            "Parseval err on {label} = {:e} >= 1e-13",
            rep.parseval_sum_rule_err
        );
        if rep.parseval_sum_rule_err > max_parseval_err {
            max_parseval_err = rep.parseval_sum_rule_err;
        }
    }

    println!(
        "Pre-flight C3-1 PASSED (c3_8, 4 modes x 21 steps): max|S_eig - S_TrackA| = {:.2e} < 1e-13, max_parseval_err = {:.2e} < 1e-13",
        global_max_diff, max_parseval_err
    );
}

/// Pre-flight Test 2:
/// 1) Verify discrete Wiener-Khinchin Poisson-Lorentzian cosine series at N = 200, r = 0.85
///    matches (1 - r^2) / (1 - 2*r*cos(phi) + r^2) to < 1e-12, and verify exact bin-average formula.
/// 2) Verify 0.000e0 bit-identical repeatability of the complete ETH + Kubo pipeline on c3_6.
#[test]
fn test_c3_2_poisson_kernel_wiener_khinchin_and_c3_6_repeatability() {
    let r = 0.85f64;
    let n_terms = 200usize;
    let test_phis = [0.0, 0.05, 0.25, 1.0, 2.5, PI];
    let mut max_series_err = 0.0f64;
    for &phi in &test_phis {
        let mut partial = 1.0f64;
        let mut r_pow = 1.0f64;
        for k in 1..=n_terms {
            r_pow *= r;
            partial += 2.0 * r_pow * ((k as f64) * phi).cos();
        }
        let exact = poisson_kernel(r, phi);
        let err = (partial - exact).abs();
        if err > max_series_err {
            max_series_err = err;
        }
        assert!(
            err < 1e-12,
            "Poisson series mismatch at phi={phi}: partial={partial:.16}, exact={exact:.16}, err={err:e}"
        );
    }

    // Verify exact closed-form bin average against 10,000-panel Simpson quadrature.
    let lo = 0.01f64;
    let hi = 0.17f64;
    let panels = 10_000usize;
    let h = (hi - lo) / (panels as f64);
    let mut simp = 0.0f64;
    for i in 0..panels {
        let x0 = lo + (i as f64) * h;
        let xm = x0 + 0.5 * h;
        let x1 = x0 + h;
        simp += (h / 6.0)
            * (poisson_kernel(r, x0) + 4.0 * poisson_kernel(r, xm) + poisson_kernel(r, x1));
    }
    let simp_avg = simp / (2.0 * PI * (hi - lo));
    let exact_avg = poisson_density_bin_avg(r, lo, hi);
    assert!(
        (simp_avg - exact_avg).abs() < 1e-13,
        "Bin-average integral mismatch: simp={simp_avg:.16}, exact={exact_avg:.16}"
    );

    // Bit-identical repeatability of the complete ETH + Kubo pipeline on c3_6 Chiral Weyl.
    let run_once = || {
        let g = build_c3_weyl(6, WeightScheme::Chiral);
        let part = CellPartition::new(&g, 2);
        let evd = compute_verified_evd(&g);
        let phis = evd.phis();
        let (o_diag, _) = build_normalized_cosine_obs(&part, [1, 0, 0]);
        let o_eig = project_real_diag_to_eig(&evd, &o_diag);
        let eth = analyze_eth_observable("O_q100", &o_eig, phis);
        let (f_diag, qc, qe) = build_cell_fourier_diag(&part, [1, 0, 0]);
        let p_mat = project_complex_diag_intensity_sq(&evd, &f_diag);
        let kubo = analyze_kubo_mode(&p_mat, phis, &f_diag, "q_100", [1, 0, 0], qc, qe, None, false);
        (eth, kubo)
    };

    let (e1, k1) = run_once();
    let (e2, k2) = run_once();

    assert_eq!(e1.sigma_diag_sq.to_bits(), e2.sigma_diag_sq.to_bits());
    assert_eq!(e1.m_inf_o.to_bits(), e2.m_inf_o.to_bits());
    assert_eq!(e1.r4_off.to_bits(), e2.r4_off.to_bits());
    assert_eq!(e1.r1_off.to_bits(), e2.r1_off.to_bits());
    assert_eq!(e1.ks_exp.to_bits(), e2.ks_exp.to_bits());
    assert_eq!(e1.ks_chi2_1.to_bits(), e2.ks_chi2_1.to_bits());
    assert_eq!(e1.sigma_eth_025.to_bits(), e2.sigma_eth_025.to_bits());
    assert_eq!(k1.gamma_eth.to_bits(), k2.gamma_eth.to_bits());
    assert_eq!(k1.z_fit_eth.to_bits(), k2.z_fit_eth.to_bits());
    assert_eq!(k1.r2_eth_fit.to_bits(), k2.r2_eth_fit.to_bits());
    assert_eq!(k1.m_inf_conn.to_bits(), k2.m_inf_conn.to_bits());

    println!(
        "Pre-flight C3-2 PASSED: Poisson series max_err = {:.2e} < 1e-12, bin-avg err = {:.2e}, c3_6 repeatability = 0.000e0 (sig2={:.4e}, R4={:.4}, SigETH={:.4}, Gam_ETH={:.5})",
        max_series_err,
        (simp_avg - exact_avg).abs(),
        e1.sigma_diag_sq,
        e1.r4_off,
        e1.sigma_eth_025,
        k1.gamma_eth
    );
}

/// Pre-flight Test 3:
/// Verify ALL 37 pinned Conjecture 1, Conjecture 2 Rounds 1 & 2, Lean 4 Parts I & II,
/// and Figures 1-8 files retain their exact SHA-256 digests, and verify that the living
/// unified manuscript (`monograph_master.tex` and `monograph_master.pdf`) exists and is non-empty.
#[test]
fn test_c3_3_all_37_prior_conj1_conj2_lean_fig_sha256_and_master_nonempty() {
    let pinned: &[(&str, &str)] = &[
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
    ];
    assert_eq!(pinned.len(), 37);
    for &(path, expected) in pinned {
        let actual = sha256_file(path);
        assert_eq!(
            actual, expected,
            "Immutability violation on pinned file {path}!"
        );
    }

    // Living master monograph files are versioned via Git tags (v2.0-conjecture2, v3.0-conjecture3, ...);
    // verify they exist and remain substantial archival builds.
    let tex_len = std::fs::metadata("monograph_master.tex")
        .expect("monograph_master.tex missing")
        .len();
    let pdf_len = std::fs::metadata("monograph_master.pdf")
        .expect("monograph_master.pdf missing")
        .len();
    assert!(
        tex_len > 100_000,
        "monograph_master.tex unexpectedly small: {tex_len} bytes"
    );
    assert!(
        pdf_len > 500_000,
        "monograph_master.pdf unexpectedly small: {pdf_len} bytes"
    );
    println!(
        "Pre-flight C3-3 PASSED: All {} pinned Conjecture 1, Conjecture 2, Lean 4, and Figure 1-8 files are bit-for-bit unchanged; living monograph_master.tex ({} B) and monograph_master.pdf ({} B) verified.",
        pinned.len(),
        tex_len,
        pdf_len
    );
}
