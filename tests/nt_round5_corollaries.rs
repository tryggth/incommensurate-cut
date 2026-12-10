use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::{c64, Accum, Mat, Par, Scale, Side};
use incommensurate_cut_experiment::core::linalg::symmetrize_hermitian_c64;
use incommensurate_cut_experiment::nt_carry::cooperon::{
    build_character_cut_graph, consume_and_sort_evd, reconstruct_pv_resolvent, CharSpec,
    PrimesMode, COOPERON_E0, COOPERON_ETA,
};
use incommensurate_cut_experiment::nt_carry::corollaries::{
    compute_diag_shifted_sparse_schur, compute_kubo_from_evd, compute_single_unitary_z,
    compute_uhp_sparse_schur, dart_degrees, eval_pole_separated_cech_sweep,
    evaluate_referee_1x4_uhp_witness, extract_log_heights, ihara_twofifths_diag_shift,
    pv_and_cauchy_from_unitary,
};
use incommensurate_cut_experiment::nt_carry::graphs::{build_smooth_graph_with_mult_weight, SmoothOrdMode};
use incommensurate_cut_experiment::nt_carry::parity::{build_eratosthenes_sqrtn, build_s3_mod60_cover};
use incommensurate_cut_experiment::nt_carry::sparse_schur::compute_sparse_schur;
use incommensurate_cut_experiment::part3_eth::eth::EigenDecomposition;
use incommensurate_cut_experiment::part4_cech_hodge::hodge::{HodgeEngine, SimplicialNerve};
use incommensurate_cut_experiment::part4_cech_hodge::wilson::compute_cech_flux_direct_c64;

fn frob_norm(a: &Mat<c64>) -> f64 {
    let mut sq = 0.0f64;
    for j in 0..a.ncols() {
        for i in 0..a.nrows() {
            let z = a[(i, j)];
            sq += z.re * z.re + z.im * z.im;
        }
    }
    sq.sqrt()
}

fn frob_diff(a: &Mat<c64>, b: &Mat<c64>) -> f64 {
    assert_eq!(a.nrows(), b.nrows());
    assert_eq!(a.ncols(), b.ncols());
    let mut sq = 0.0f64;
    for j in 0..a.ncols() {
        for i in 0..a.nrows() {
            let d = a[(i, j)] - b[(i, j)];
            sq += d.re * d.re + d.im * d.im;
        }
    }
    sq.sqrt()
}

#[test]
fn test_single_unitary_collapse_identities() {
    let graph = build_smooth_graph_with_mult_weight(
        "Test_S3_64",
        &[2, 3, 5],
        64,
        SmoothOrdMode::GlobalArchimedean,
        c64::new(0.0, 1.0),
    );
    let schur = compute_sparse_schur(&graph, COOPERON_E0, true);
    let h_eff = schur.h_eff.expect("h_eff requested");
    let dim = h_eff.nrows();

    let u_z = compute_single_unitary_z(h_eff.as_ref(), COOPERON_E0, COOPERON_ETA);
    let mut uh_u = Mat::<c64>::zeros(dim, dim);
    matmul(
        uh_u.as_mut(),
        Accum::Replace,
        u_z.adjoint(),
        u_z.as_ref(),
        c64::new(1.0, 0.0),
        Par::Seq,
    );
    let mut u_uh = Mat::<c64>::zeros(dim, dim);
    matmul(
        u_uh.as_mut(),
        Accum::Replace,
        u_z.as_ref(),
        u_z.adjoint(),
        c64::new(1.0, 0.0),
        Par::Seq,
    );
    let id = Mat::<c64>::identity(dim, dim);
    let err_unit1 = frob_diff(&uh_u, &id);
    let err_unit2 = frob_diff(&u_uh, &id);
    let rel_unit1 = err_unit1 / frob_norm(&id).max(1.0);
    let rel_unit2 = err_unit2 / frob_norm(&id).max(1.0);
    assert!(
        err_unit1 < 1e-12 && rel_unit1 < 1e-13,
        "U_z^H U_z != I: abs={err_unit1:.3e}, rel={rel_unit1:.3e}"
    );
    assert!(
        err_unit2 < 1e-12 && rel_unit2 < 1e-13,
        "U_z U_z^H != I: abs={err_unit2:.3e}, rel={rel_unit2:.3e}"
    );

    let (g_pv_u, c_eta_u) = pv_and_cauchy_from_unitary(u_z.as_ref(), COOPERON_ETA);

    // Independent EVD spectral reference for G_pv and C_eta.
    let evd = consume_and_sort_evd(h_eff, false);
    let (evals, vecs) = match &evd {
        EigenDecomposition::Complex { evals, vecs, .. } => (evals, vecs.as_ref()),
        EigenDecomposition::Real { .. } => unreachable!(),
    };
    let g_pv_ref = reconstruct_pv_resolvent(evals, vecs, COOPERON_E0, COOPERON_ETA);

    let eta2 = COOPERON_ETA * COOPERON_ETA;
    let mut w_c = Mat::<c64>::zeros(dim, dim);
    for (k, &lam) in evals.iter().enumerate() {
        let d = lam - COOPERON_E0;
        let wk = COOPERON_ETA / (d * d + eta2);
        for i in 0..dim {
            let z = vecs[(i, k)];
            w_c[(i, k)] = c64::new(z.re * wk, z.im * wk);
        }
    }
    let mut c_eta_ref = Mat::<c64>::zeros(dim, dim);
    matmul(
        c_eta_ref.as_mut(),
        Accum::Replace,
        w_c.as_ref(),
        vecs.adjoint(),
        c64::new(1.0, 0.0),
        Par::Seq,
    );
    let _ = symmetrize_hermitian_c64(&mut c_eta_ref);

    let err_gpv = frob_diff(&g_pv_u, &g_pv_ref);
    let err_ceta = frob_diff(&c_eta_u, &c_eta_ref);
    let rel_gpv = err_gpv / frob_norm(&g_pv_ref).max(1.0);
    let rel_ceta = err_ceta / frob_norm(&c_eta_ref).max(1.0);
    assert!(
        err_gpv < 1e-12 && rel_gpv < 1e-13,
        "G_pv mismatch: abs={err_gpv:.3e}, rel={rel_gpv:.3e}"
    );
    assert!(
        err_ceta < 1e-12 && rel_ceta < 1e-13,
        "C_eta mismatch: abs={err_ceta:.3e}, rel={rel_ceta:.3e}"
    );
}

#[test]
fn test_twisted_bass_ihara_det_irregular_chiral() {
    // Sanity-check faer complex determinant sign on 2x2 swap matrix [[0, 1], [1, 0]].
    let mut swap2 = Mat::<c64>::zeros(2, 2);
    swap2[(0, 1)] = c64::new(1.0, 0.0);
    swap2[(1, 0)] = c64::new(1.0, 0.0);
    let det_swap = swap2.determinant();
    assert!((det_swap + c64::new(1.0, 0.0)).norm() < 1e-14);

    // Build an irregular V = 5 multigraph with mixed {1, -1, +i, -i} edges AND parallel edge (0, 1)
    // carrying weights +1 and +i (merged weight 1 + i, dart deg = 2).
    let n_v = 5usize;
    let undirected_edges: Vec<(usize, usize, c64)> = vec![
        (0, 1, c64::new(1.0, 0.0)),
        (0, 1, c64::new(0.0, 1.0)),
        (1, 2, c64::new(-1.0, 0.0)),
        (2, 3, c64::new(0.0, 1.0)),
        (3, 4, c64::new(1.0, 0.0)),
        (4, 0, c64::new(0.0, 1.0)),
        (0, 2, c64::new(0.0, -1.0)),
        (1, 3, c64::new(1.0, 0.0)),
    ];
    let n_d = 2 * undirected_edges.len();
    let mut src = vec![0usize; n_d];
    let mut dst = vec![0usize; n_d];
    let mut rev = vec![0usize; n_d];
    let mut wt = vec![c64::new(0.0, 0.0); n_d];

    for (e_idx, &(u, v, w)) in undirected_edges.iter().enumerate() {
        let d_fwd = 2 * e_idx;
        let d_rev = 2 * e_idx + 1;
        src[d_fwd] = u;
        dst[d_fwd] = v;
        rev[d_fwd] = d_rev;
        wt[d_fwd] = w;

        src[d_rev] = v;
        dst[d_rev] = u;
        rev[d_rev] = d_fwd;
        wt[d_rev] = w.conj();
    }

    let mut h_omega = Mat::<c64>::zeros(n_v, n_v);
    let mut deg_vec = vec![0usize; n_v];
    for d in 0..n_d {
        deg_vec[src[d]] += 1;
        // (H_omega)_{v1, v2} = sum_{s(d)=v2, t(d)=v1} omega(d) matching BassIhara.lean
        h_omega[(dst[d], src[d])] += wt[d];
    }
    let mut deg_mat = Mat::<c64>::zeros(n_v, n_v);
    for v in 0..n_v {
        deg_mat[(v, v)] = c64::new(deg_vec[v] as f64, 0.0);
    }

    let mut b_omega = Mat::<c64>::zeros(n_d, n_d);
    let mut j_omega = Mat::<c64>::zeros(n_d, n_d);
    for d1 in 0..n_d {
        for d2 in 0..n_d {
            if src[d1] == dst[d2] && d1 != rev[d2] {
                b_omega[(d1, d2)] = wt[d2];
            }
            if d1 == rev[d2] {
                j_omega[(d1, d2)] = wt[d2];
            }
        }
    }

    let u = c64::new(0.23, 0.17);
    let one_m_u2 = c64::new(1.0, 0.0) - u * u;
    let id_d = Mat::<c64>::identity(n_d, n_d);
    let id_v = Mat::<c64>::identity(n_v, n_v);

    let m_b = &id_d - Scale(u) * &b_omega;
    let m_j = &id_d - Scale(u) * &j_omega;
    let lhs = one_m_u2.powi(n_v as i32) * m_b.determinant() * m_j.determinant();

    let pencil = &id_v - Scale(u) * &h_omega + Scale(u * u) * (&deg_mat - &id_v);
    let rhs = one_m_u2.powi(n_d as i32) * pencil.determinant();

    let rel_err = (lhs - rhs).norm() / lhs.norm().max(rhs.norm()).max(1e-30);
    assert!(
        rel_err < 1e-11,
        "Twisted Bass-Ihara determinant identity mismatch: rel_err={rel_err:.3e}"
    );

    // Check u_0 = 0.4 (2/5) non-singularity on this multigraph AND F_Eratosthenes_SqrtN (M = 128).
    let u0 = c64::new(0.4, 0.0);
    let pencil_25 = &id_v - Scale(u0) * &h_omega + Scale(u0 * u0) * (&deg_mat - &id_v);
    assert!(pencil_25.determinant().norm() > 1e-6);

    for &spec in &[CharSpec::ChiralStandardI, CharSpec::Quartic(5, false)] {
        let g = build_character_cut_graph(128, 256, PrimesMode::EratosthenesSqrtN, spec, 0.0);
        let degs = dart_degrees(&g);
        assert!(degs[0] >= 2 && degs.iter().all(|&d| d >= 1));
        let shift = ihara_twofifths_diag_shift(&g);
        let schur = compute_diag_shifted_sparse_schur(&g, &shift, 32);
        assert!(schur.solver_rel_residual < 1e-12);
        let evals = schur
            .k_eff
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("K_eff EVD failed");
        let min_abs = evals.iter().map(|&z| z.abs()).fold(f64::INFINITY, f64::min);
        assert!(min_abs > 1e-10, "Unexpected zero mode in K_eff(2/5): min_abs={min_abs:.3e}");
    }
}

#[test]
fn test_discrete_green_kubo_msd_identity() {
    let graph = build_smooth_graph_with_mult_weight(
        "Test_Kubo_S3_64",
        &[2, 3, 5],
        64,
        SmoothOrdMode::GlobalArchimedean,
        c64::new(0.0, 1.0),
    );
    let x_norm = extract_log_heights(&graph);
    let schur = compute_sparse_schur(&graph, COOPERON_E0, true);
    let h_eff = schur.h_eff.expect("h_eff requested");
    let dim = h_eff.nrows();

    // Exact Cayley unitary U_{1/2} = (2I - i H_eff)(2I + i H_eff)^{-1}.
    let u = compute_single_unitary_z(h_eff.as_ref(), 0.0, 2.0);
    let mut x_mat = Mat::<c64>::zeros(dim, dim);
    for (i, &xi) in x_norm.iter().enumerate() {
        x_mat[(i, i)] = c64::new(xi, 0.0);
    }

    let uh = u.adjoint().to_owned();
    let mut x_steps: Vec<Mat<c64>> = Vec::with_capacity(16);
    x_steps.push(x_mat.clone());
    for k in 0..15 {
        let mut tmp = Mat::<c64>::zeros(dim, dim);
        matmul(
            tmp.as_mut(),
            Accum::Replace,
            uh.as_ref(),
            x_steps[k].as_ref(),
            c64::new(1.0, 0.0),
            Par::Seq,
        );
        let mut nxt = Mat::<c64>::zeros(dim, dim);
        matmul(
            nxt.as_mut(),
            Accum::Replace,
            tmp.as_ref(),
            u.as_ref(),
            c64::new(1.0, 0.0),
            Par::Seq,
        );
        x_steps.push(nxt);
    }

    let j_mat = &x_steps[1] - &x_steps[0];
    let inv_m = 1.0 / (dim as f64);

    let evd = consume_and_sort_evd(h_eff, false);
    let kubo = compute_kubo_from_evd(&evd, &x_norm);
    assert!(
        kubo.max_gk_sum_rule_err < 1e-12,
        "Green-Kubo sum rule err={:.3e}",
        kubo.max_gk_sum_rule_err
    );

    let mut j_step = j_mat.clone();
    let mut cj_mat = Vec::with_capacity(15);
    for m in 0..=14 {
        if m > 0 {
            let mut tmp = Mat::<c64>::zeros(dim, dim);
            matmul(
                tmp.as_mut(),
                Accum::Replace,
                uh.as_ref(),
                j_step.as_ref(),
                c64::new(1.0, 0.0),
                Par::Seq,
            );
            matmul(
                j_step.as_mut(),
                Accum::Replace,
                tmp.as_ref(),
                u.as_ref(),
                c64::new(1.0, 0.0),
                Par::Seq,
            );
        }
        let mut prod = Mat::<c64>::zeros(dim, dim);
        matmul(
            prod.as_mut(),
            Accum::Replace,
            j_mat.as_ref(),
            j_step.as_ref(),
            c64::new(1.0, 0.0),
            Par::Seq,
        );
        let mut tr = 0.0f64;
        for i in 0..dim {
            tr += prod[(i, i)].re;
        }
        cj_mat.push(tr * inv_m);
    }

    let mut cj_evd = Vec::with_capacity(15);
    for m in 0..=14 {
        cj_evd.push(kubo.cj_0 * kubo.cj_norm[m]);
    }
    for m in 0..=14 {
        let diff = (cj_evd[m] - cj_mat[m]).abs();
        assert!(
            diff < 1e-12,
            "C_J({m}) eigenbasis vs matrix mismatch: diff={diff:.3e}"
        );
    }

    for n in 1..=15 {
        let dx = &x_steps[n] - &x_steps[0];
        let mut dx2 = Mat::<c64>::zeros(dim, dim);
        matmul(
            dx2.as_mut(),
            Accum::Replace,
            dx.as_ref(),
            dx.as_ref(),
            c64::new(1.0, 0.0),
            Par::Seq,
        );
        let mut tr = 0.0f64;
        for i in 0..dim {
            tr += dx2[(i, i)].re;
        }
        let msd_mat = tr * inv_m;
        let msd_evd = (n as f64) * kubo.d_eff[n - 1];
        let diff = (msd_evd - msd_mat).abs();
        assert!(
            diff < 1e-12,
            "MSD({n}) eigenbasis vs matrix mismatch: diff={diff:.3e}"
        );
    }
}

#[test]
fn test_referee_1x4_uhp_cut_rank_healing() {
    let (rep0, sig0) = evaluate_referee_1x4_uhp_witness(0.0);
    assert_eq!(rep0.rank_g_cut, 1);
    assert_eq!(rep0.rank_sigma_1e10, 0);
    assert!(sig0[(0, 0)].norm() < 1e-14);

    for &eta in &[1e-7, 1e-3, 0.125] {
        let (rep, sig) = evaluate_referee_1x4_uhp_witness(eta);
        assert_eq!(rep.rank_g_cut, 1);
        assert_eq!(rep.rank_sigma_1e10, 1);
        assert_eq!(rep.rank_sigma_1e12, 1);
        let exact = c64::new(0.0, 4.0 * eta / (2.25 + eta * eta));
        let err = (sig[(0, 0)] - exact).norm();
        assert!(
            err < 1e-14,
            "Referee 1x4 UHP mismatch at eta={eta}: err={err:.3e}"
        );
    }
}

#[test]
fn test_pole_separated_cech_and_diag_shifted_schur_exactness() {
    // Part A: Pole-separated Cech-Hodge vs direct full-G Cech-Hodge at M = 96.
    let m = 96usize;
    let graph = build_eratosthenes_sqrtn(m);
    let schur = compute_sparse_schur(&graph, COOPERON_E0, true);
    let evd = consume_and_sort_evd(schur.h_eff.unwrap(), false);
    let (evals, vecs) = match &evd {
        EigenDecomposition::Complex { evals, vecs, .. } => (evals, vecs.as_ref()),
        _ => unreachable!(),
    };
    let patches = build_s3_mod60_cover(m);
    let eps_ratios = [1.0, 0.01];
    let summary = eval_pole_separated_cech_sweep(
        "F_Eratosthenes_SqrtN",
        "S3_mod60",
        evals,
        vecs,
        &patches,
        &eps_ratios,
    );
    assert!(
        summary.max_coex2_rel_eig < 1e-13,
        "Eigenstate-balanced coex2 should vanish: {:.3e}",
        summary.max_coex2_rel_eig
    );

    let nerve = SimplicialNerve::from_patches(m, &patches);
    let engine = HodgeEngine::new(nerve);
    let k_patches = patches.len();
    let s_ref_std = (patches.iter().map(|p| p.len()).sum::<usize>() as f64) / (k_patches as f64);
    let scale_std: Vec<f64> = patches.iter().map(|p| s_ref_std / (p.len() as f64)).collect();

    // Reconstruct u0_mass for direct eigenstate-balanced check.
    let idx0 = summary.rows[0].idx0;
    let mut u0_mass = vec![0.0f64; k_patches];
    for (t, patch) in patches.iter().enumerate() {
        for &u in patch {
            let z = vecs[(u, idx0)];
            u0_mass[t] += z.re * z.re + z.im * z.im;
        }
    }
    let s_ref_u0 = u0_mass.iter().sum::<f64>() / (k_patches as f64);
    let scale_eig: Vec<f64> = u0_mass.iter().map(|&mt| s_ref_u0 / mt).collect();

    for row in &summary.rows {
        let g_full = reconstruct_pv_resolvent(evals, vecs, row.e_probe, row.eta);
        let phi_raw = compute_cech_flux_direct_c64(&g_full, &patches, &engine.nerve.s2);

        let phi_std: Vec<f64> = engine
            .nerve
            .s2
            .iter()
            .enumerate()
            .map(|(i, &[a, b, c])| scale_std[a] * scale_std[b] * scale_std[c] * phi_raw[i])
            .collect();
        let hv_std = engine.decompose(&phi_std);

        let phi_eig: Vec<f64> = engine
            .nerve
            .s2
            .iter()
            .enumerate()
            .map(|(i, &[a, b, c])| scale_eig[a] * scale_eig[b] * scale_eig[c] * phi_raw[i])
            .collect();
        let hv_eig = engine.decompose(&phi_eig);

        let check_rel = |got: f64, exp: f64, label: &str| {
            let err = (got - exp).abs() / exp.abs().max(1e-12);
            assert!(
                err < 1e-11,
                "Pole-separated mismatch on {label} at eps_ratio={}: got={got:.12e}, exp={exp:.12e}, rel={err:.3e}",
                row.eps_ratio
            );
        };
        check_rel(row.phi_norm2_std, hv_std.report.phi_norm2, "phi_std");
        check_rel(row.bianchi_norm2_std, hv_std.report.bianchi_norm2, "d2_std");
        check_rel(row.f_exact_std, hv_std.report.f_exact, "f_ex_std");
        check_rel(row.f_coexact_std, hv_std.report.f_coexact, "f_coex_std");
        check_rel(row.phi_norm2_eig, hv_eig.report.phi_norm2, "phi_eig");
        check_rel(row.bianchi_norm2_eig, hv_eig.report.bianchi_norm2, "d2_eig");
        check_rel(row.f_exact_eig, hv_eig.report.f_exact, "f_ex_eig");
        check_rel(row.f_coexact_eig, hv_eig.report.f_coexact, "f_coex_eig");
    }

    // Part B: Diagonal-shifted sparse Schur vs dense reference LU at M = 64.
    let g_small = build_character_cut_graph(
        64,
        128,
        PrimesMode::EratosthenesSqrtN,
        CharSpec::Quartic(5, false),
        0.0,
    );
    let shift = ihara_twofifths_diag_shift(&g_small);
    let sp_res = compute_diag_shifted_sparse_schur(&g_small, &shift, 16);

    let m_s = g_small.m_interior;
    let n_e = g_small.n_total - m_s;
    let mut k_rr = Mat::<c64>::zeros(m_s, m_s);
    let mut k_re = Mat::<c64>::zeros(m_s, n_e);
    let mut k_er = Mat::<c64>::zeros(n_e, m_s);
    let mut k_ee = Mat::<c64>::zeros(n_e, n_e);
    for u in 0..g_small.n_total {
        if u < m_s {
            k_rr[(u, u)] = c64::new(shift[u], 0.0);
        } else {
            k_ee[(u - m_s, u - m_s)] = c64::new(shift[u], 0.0);
        }
        for &(v, w) in &g_small.adj[u] {
            match (u < m_s, v < m_s) {
                (true, true) => k_rr[(u, v)] = w,
                (true, false) => k_re[(u, v - m_s)] = w,
                (false, true) => k_er[(u - m_s, v)] = w,
                (false, false) => k_ee[(u - m_s, v - m_s)] = w,
            }
        }
    }
    let mut x = k_er;
    k_ee.partial_piv_lu().solve_in_place(&mut x);
    let mut sigma_dense = Mat::<c64>::zeros(m_s, m_s);
    matmul(
        sigma_dense.as_mut(),
        Accum::Replace,
        k_re.as_ref(),
        x.as_ref(),
        c64::new(1.0, 0.0),
        Par::Seq,
    );
    let mut k_eff_dense = &k_rr - &sigma_dense;
    let _ = symmetrize_hermitian_c64(&mut k_eff_dense);

    let err_k = frob_diff(&sp_res.k_eff, &k_eff_dense);
    assert!(err_k < 1e-12, "Diag-shifted Schur mismatch: {err_k:.3e}");

    // Smoke-check compute_uhp_sparse_schur wrapper runs cleanly too.
    let uhp_rep = compute_uhp_sparse_schur(&g_small, COOPERON_E0, COOPERON_ETA, 16);
    assert!(uhp_rep.rank_g_cut > 0 && uhp_rep.solver_rel_residual < 1e-11);
}
