use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, MatRef, Side};
use incommensurate_cut_experiment::group::{CutPartition, GenId, WeightScheme};
use incommensurate_cut_experiment::schur::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use rayon::prelude::*;

use super::eigen_stats::{
    compute_bath_stats_c64, compute_bath_stats_f64, compute_eigenvector_stats_c64,
    compute_eigenvector_stats_f64, BathColumnStats, EigenVectorStats,
};

/// Strict EVD reconstruction and orthonormality tolerances.
pub const MAX_EVD_RECON_RESIDUAL: f64 = 1e-11;
pub const MAX_EVD_ORTHO_ERROR: f64 = 1e-11;

/// Full output of one Schur-complement fold + E5 bath test + full EVD on Sigma_dR and H_eff.
pub struct Round3FoldOutput {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: f64,
    pub sigma_evd_recon_res: f64,
    pub sigma_evd_ortho_err: f64,
    pub heff_evd_recon_res: f64,
    pub heff_evd_ortho_err: f64,
    pub sigma_eigenvalues: Vec<f64>,
    pub heff_eigenvalues: Vec<f64>,
    pub sigma_stats: EigenVectorStats,
    pub heff_stats: EigenVectorStats,
    pub bath_stats: BathColumnStats,
    pub factor_solve_seconds: f64,
    pub sigma_evd_seconds: f64,
    pub heff_evd_seconds: f64,
}

/// Dispatch Schur fold + E5 bath + full EVD for either PSL(2, F_q) or PSL(2, Z/mZ)
/// given the graph's 6-regular neighbor table, half-cut partition, and weight scheme.
pub fn schur_fold_full_evd(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
    match scheme {
        WeightScheme::Chiral => {
            schur_fold_full_evd_c64(neighbors, cut, scheme, export_sigma_hist)
        }
        WeightScheme::Real => schur_fold_full_evd_f64(neighbors, cut, export_sigma_hist),
    }
}

/// Verify ||A * U - U * diag(lambda)||_F / ||A||_F and ||U^H * U - I||_F for complex Hermitian EVD.
pub fn verify_evd_c64(a: MatRef<'_, c64>, u: MatRef<'_, c64>, evals: &[f64]) -> (f64, f64) {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    assert_eq!(n, u.nrows());
    assert_eq!(n, u.ncols());
    assert_eq!(n, evals.len());

    let mut a_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = a[(i, j)];
            a_frob_sq += z.re * z.re + z.im * z.im;
        }
    }
    let a_frob = a_frob_sq.sqrt();
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_c64");

    let au = a * u;
    let mut recon_sq = 0.0f64;
    for j in 0..n {
        let lam = evals[j];
        for i in 0..n {
            let z = au[(i, j)];
            let uj = u[(i, j)];
            let dr = z.re - uj.re * lam;
            let di = z.im - uj.im * lam;
            recon_sq += dr * dr + di * di;
        }
    }
    drop(au);
    let recon_res = recon_sq.sqrt() / a_frob;

    let uhu = u.adjoint() * u;
    let mut ortho_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = uhu[(i, j)];
            let dr = if i == j { z.re - 1.0 } else { z.re };
            let di = z.im;
            ortho_sq += dr * dr + di * di;
        }
    }
    drop(uhu);
    let ortho_err = ortho_sq.sqrt();

    assert!(
        recon_res < MAX_EVD_RECON_RESIDUAL,
        "Complex EVD reconstruction residual {recon_res:e} >= {MAX_EVD_RECON_RESIDUAL:e}"
    );
    assert!(
        ortho_err < MAX_EVD_ORTHO_ERROR,
        "Complex EVD orthonormality error {ortho_err:e} >= {MAX_EVD_ORTHO_ERROR:e}"
    );
    (recon_res, ortho_err)
}

/// Verify ||A * U - U * diag(lambda)||_F / ||A||_F and ||U^T * U - I||_F for real symmetric EVD.
pub fn verify_evd_f64(a: MatRef<'_, f64>, u: MatRef<'_, f64>, evals: &[f64]) -> (f64, f64) {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    assert_eq!(n, u.nrows());
    assert_eq!(n, u.ncols());
    assert_eq!(n, evals.len());

    let mut a_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let v = a[(i, j)];
            a_frob_sq += v * v;
        }
    }
    let a_frob = a_frob_sq.sqrt();
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_f64");

    let au = a * u;
    let mut recon_sq = 0.0f64;
    for j in 0..n {
        let lam = evals[j];
        for i in 0..n {
            let d = au[(i, j)] - u[(i, j)] * lam;
            recon_sq += d * d;
        }
    }
    drop(au);
    let recon_res = recon_sq.sqrt() / a_frob;

    let utu = u.transpose() * u;
    let mut ortho_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let v = utu[(i, j)];
            let d = if i == j { v - 1.0 } else { v };
            ortho_sq += d * d;
        }
    }
    drop(utu);
    let ortho_err = ortho_sq.sqrt();

    assert!(
        recon_res < MAX_EVD_RECON_RESIDUAL,
        "Real EVD reconstruction residual {recon_res:e} >= {MAX_EVD_RECON_RESIDUAL:e}"
    );
    assert!(
        ortho_err < MAX_EVD_ORTHO_ERROR,
        "Real EVD orthonormality error {ortho_err:e} >= {MAX_EVD_ORTHO_ERROR:e}"
    );
    (recon_res, ortho_err)
}

fn schur_fold_full_evd_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &neighbors[u] {
            let w = scheme.weight_c64(gen);
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push((cut.pos_in_side[v], w));
            } else {
                to_e.push((cut.pos_in_side[v], w));
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push((cut.pos_in_side[v], scheme.weight_c64(gen)));
            }
        }
    }

    let b_len = dr_local_indices.len();

    // 1. Factorize A = H_EE - 0.5 I via Hermitian Bunch-Kaufman.
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    // 2. Solve (H_EE - 0.5 I) * X_bdry = H_ER_bdry with conditional iterative refinement.
    let mut x_bdry = Mat::<c64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = w.conj();
        }
    }
    factor.solve_in_place(&mut x_bdry);

    let h_er_frob_sq: f64 = h_re_bdry_rows
        .iter()
        .flat_map(|row| row.iter())
        .map(|&(_, w)| w.re * w.re + w.im * w.im)
        .sum();
    let compute_rel_res_c64 = |x: &Mat<c64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![c64::new(0.0, 0.0); m];
                for i_e in 0..m {
                    let mut acc = x[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                    for &(j_e, w) in &h_ee_rows[i_e] {
                        acc += w * x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &(j_e, w) in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= w.conj();
                }
                let mut sum_sq = 0.0f64;
                for val in ax_col {
                    sum_sq += val.re * val.re + val.im * val.im;
                }
                sum_sq
            })
            .collect();
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / h_er_frob_sq).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res_c64(&x_bdry);
    for _step in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<c64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
                let mut acc = x_bdry[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                for &(j_e, w) in &h_ee_rows[i_e] {
                    acc += w * x_bdry[(j_e, bi)];
                }
                r_bdry[(i_e, bi)] = -acc;
            }
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                r_bdry[(j_e, bi)] += w.conj();
            }
        }
        factor.solve_in_place(&mut r_bdry);
        for bi in 0..b_len {
            for i_e in 0..m {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_c64(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Chiral linear solver residual {} >= {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // 3. Metric E5: Eigensolver-free exterior bath propagator column stats directly on X_bdry.
    let bath_stats = compute_bath_stats_c64(x_bdry.as_ref());

    // 4. Construct Sigma_dR = H_RE_bdry * X_bdry, then drop X_bdry immediately.
    let mut sigma_dr = Mat::<c64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = c64::new(0.0, 0.0);
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                acc += w * x_bdry[(j_e, bj)];
            }
            sigma_dr[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);
    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);

    // 5. Construct H_eff = H_RR - embed(Sigma_dR).
    let mut h_eff = Mat::<c64>::zeros(m, m);
    for i_r in 0..m {
        for &(j_r, w) in &h_rr_rows[i_r] {
            h_eff[(i_r, j_r)] = w;
        }
    }
    for bj in 0..b_len {
        let j_r = dr_local_indices[bj];
        for bi in 0..b_len {
            let i_r = dr_local_indices[bi];
            h_eff[(i_r, j_r)] -= sigma_dr[(bi, bj)];
        }
    }
    let heff_pre_sym_max_asym = symmetrize_hermitian_c64(&mut h_eff);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    // 6. Full Hermitian EVD on Sigma_dR, verify residuals, extract E1-E4, drop immediately.
    let t_sig = Instant::now();
    let evd_sig = sigma_dr
        .self_adjoint_eigen(Side::Lower)
        .expect("Full Hermitian EVD failed for Sigma_dR");
    let sig_evals_raw: Vec<f64> = evd_sig.S().column_vector().iter().map(|z| z.re).collect();
    let (sigma_evd_recon_res, sigma_evd_ortho_err) =
        verify_evd_c64(sigma_dr.as_ref(), evd_sig.U(), &sig_evals_raw);
    drop(sigma_dr);

    let sigma_stats = compute_eigenvector_stats_c64(
        &sig_evals_raw,
        evd_sig.U(),
        true,
        false,
        export_sigma_hist,
    );
    drop(evd_sig);
    let mut sigma_eigenvalues = sig_evals_raw;
    sigma_eigenvalues.sort_by(f64::total_cmp);
    let sigma_evd_seconds = t_sig.elapsed().as_secs_f64();

    // 7. Full Hermitian EVD on H_eff, verify residuals, extract E1-E4, drop immediately.
    let t_heff = Instant::now();
    let evd_heff = h_eff
        .self_adjoint_eigen(Side::Lower)
        .expect("Full Hermitian EVD failed for H_eff");
    let heff_evals_raw: Vec<f64> = evd_heff.S().column_vector().iter().map(|z| z.re).collect();
    let (heff_evd_recon_res, heff_evd_ortho_err) =
        verify_evd_c64(h_eff.as_ref(), evd_heff.U(), &heff_evals_raw);
    drop(h_eff);

    let heff_stats = compute_eigenvector_stats_c64(
        &heff_evals_raw,
        evd_heff.U(),
        false,
        true,
        false,
    );
    drop(evd_heff);
    let mut heff_eigenvalues = heff_evals_raw;
    heff_eigenvalues.sort_by(f64::total_cmp);
    let heff_evd_seconds = t_heff.elapsed().as_secs_f64();

    Round3FoldOutput {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_evd_recon_res,
        sigma_evd_ortho_err,
        heff_evd_recon_res,
        heff_evd_ortho_err,
        sigma_eigenvalues,
        heff_eigenvalues,
        sigma_stats,
        heff_stats,
        bath_stats,
        factor_solve_seconds,
        sigma_evd_seconds,
        heff_evd_seconds,
    }
}

fn schur_fold_full_evd_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _gen) in &neighbors[u] {
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push(cut.pos_in_side[v]);
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, _gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }

    let b_len = dr_local_indices.len();

    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -E0_SHIFT;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<f64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &j_e in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = 1.0;
        }
    }
    factor.solve_in_place(&mut x_bdry);

    let compute_rel_res_f64 = |x: &Mat<f64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![0.0f64; m];
                for i_e in 0..m {
                    let mut acc = -E0_SHIFT * x[(i_e, bi)];
                    for &j_e in &h_ee_rows[i_e] {
                        acc += x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &j_e in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= 1.0;
                }
                ax_col.iter().map(|&v| v * v).sum::<f64>()
            })
            .collect();
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / (cut_edge_count as f64)).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res_f64(&x_bdry);
    for _step in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<f64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
                let mut acc = -E0_SHIFT * x_bdry[(i_e, bi)];
                for &j_e in &h_ee_rows[i_e] {
                    acc += x_bdry[(j_e, bi)];
                }
                r_bdry[(i_e, bi)] = -acc;
            }
            for &j_e in &h_re_bdry_rows[bi] {
                r_bdry[(j_e, bi)] += 1.0;
            }
        }
        factor.solve_in_place(&mut r_bdry);
        for bi in 0..b_len {
            for i_e in 0..m {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_f64(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Real linear solver residual {} >= {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // Metric E5 directly on X_bdry before dropping.
    let bath_stats = compute_bath_stats_f64(x_bdry.as_ref());

    let mut sigma_dr = Mat::<f64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = 0.0f64;
            for &j_e in &h_re_bdry_rows[bi] {
                acc += x_bdry[(j_e, bj)];
            }
            sigma_dr[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);
    let sigma_pre_sym_max_asym = symmetrize_real_f64(&mut sigma_dr);

    let mut h_eff = Mat::<f64>::zeros(m, m);
    for i_r in 0..m {
        for &j_r in &h_rr_rows[i_r] {
            h_eff[(i_r, j_r)] = 1.0;
        }
    }
    for bj in 0..b_len {
        let j_r = dr_local_indices[bj];
        for bi in 0..b_len {
            let i_r = dr_local_indices[bi];
            h_eff[(i_r, j_r)] -= sigma_dr[(bi, bj)];
        }
    }
    let heff_pre_sym_max_asym = symmetrize_real_f64(&mut h_eff);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    // Full symmetric EVD on Sigma_dR.
    let t_sig = Instant::now();
    let evd_sig = sigma_dr
        .self_adjoint_eigen(Side::Lower)
        .expect("Full symmetric EVD failed for Sigma_dR");
    let sig_evals_raw: Vec<f64> = evd_sig.S().column_vector().iter().copied().collect();
    let (sigma_evd_recon_res, sigma_evd_ortho_err) =
        verify_evd_f64(sigma_dr.as_ref(), evd_sig.U(), &sig_evals_raw);
    drop(sigma_dr);

    let sigma_stats = compute_eigenvector_stats_f64(
        &sig_evals_raw,
        evd_sig.U(),
        true,
        false,
        export_sigma_hist,
    );
    drop(evd_sig);
    let mut sigma_eigenvalues = sig_evals_raw;
    sigma_eigenvalues.sort_by(f64::total_cmp);
    let sigma_evd_seconds = t_sig.elapsed().as_secs_f64();

    // Full symmetric EVD on H_eff.
    let t_heff = Instant::now();
    let evd_heff = h_eff
        .self_adjoint_eigen(Side::Lower)
        .expect("Full symmetric EVD failed for H_eff");
    let heff_evals_raw: Vec<f64> = evd_heff.S().column_vector().iter().copied().collect();
    let (heff_evd_recon_res, heff_evd_ortho_err) =
        verify_evd_f64(h_eff.as_ref(), evd_heff.U(), &heff_evals_raw);
    drop(h_eff);

    let heff_stats = compute_eigenvector_stats_f64(
        &heff_evals_raw,
        evd_heff.U(),
        false,
        true,
        false,
    );
    drop(evd_heff);
    let mut heff_eigenvalues = heff_evals_raw;
    heff_eigenvalues.sort_by(f64::total_cmp);
    let heff_evd_seconds = t_heff.elapsed().as_secs_f64();

    Round3FoldOutput {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_evd_recon_res,
        sigma_evd_ortho_err,
        heff_evd_recon_res,
        heff_evd_ortho_err,
        sigma_eigenvalues,
        heff_eigenvalues,
        sigma_stats,
        heff_stats,
        bath_stats,
        factor_solve_seconds,
        sigma_evd_seconds,
        heff_evd_seconds,
    }
}

fn symmetrize_hermitian_c64(a: &mut Mat<c64>) -> f64 {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        let diag = a[(i, i)];
        max_asym = max_asym.max((2.0 * diag.im).abs());
        a[(i, i)] = c64::new(diag.re, 0.0);
        for j in (i + 1)..n {
            let aij = a[(i, j)];
            let aji_conj = a[(j, i)].conj();
            let diff = aij - aji_conj;
            let mag = (diff.re * diff.re + diff.im * diff.im).sqrt();
            if mag > max_asym {
                max_asym = mag;
            }
            let avg = c64::new(0.5 * (aij.re + aji_conj.re), 0.5 * (aij.im + aji_conj.im));
            a[(i, j)] = avg;
            a[(j, i)] = avg.conj();
        }
    }
    max_asym
}

fn symmetrize_real_f64(a: &mut Mat<f64>) -> f64 {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        for j in (i + 1)..n {
            let aij = a[(i, j)];
            let aji = a[(j, i)];
            let diff = (aij - aji).abs();
            if diff > max_asym {
                max_asym = diff;
            }
            let avg = 0.5 * (aij + aji);
            a[(i, j)] = avg;
            a[(j, i)] = avg;
        }
    }
    max_asym
}
