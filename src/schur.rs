use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use rayon::prelude::*;

use crate::group::{CutPartition, PslGraph, WeightScheme};

/// Pre-registered rational energy shift E_0 = 1/2 (parameter-free).
pub const E0_SHIFT: f64 = 0.5;

/// Strict residual tolerance for (H_EE - E_0 I) X = H_ER.
pub const MAX_SOLVER_RESIDUAL: f64 = 1e-12;

/// Output of full closed-bulk Hermitian EVD (Condition A).
pub struct FullBulkResult {
    pub eigenvalues: Vec<f64>,
    pub solve_seconds: f64,
}

/// Output of Schur-complement exterior folding (Conditions B, C, D).
pub struct SchurFoldResult {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: f64,
    pub h_eff_eigenvalues: Vec<f64>,
    pub sigma_dr_eigenvalues: Vec<f64>,
    pub factor_solve_seconds: f64,
    pub h_eff_evd_seconds: f64,
    pub sigma_dr_evd_seconds: f64,
}

/// Build the full dense N x N Hermitian matrix H and compute eigenvalues only (Condition A).
pub fn full_bulk_eigenvalues(graph: &PslGraph, scheme: WeightScheme) -> FullBulkResult {
    let t0 = Instant::now();
    let n = graph.n();
    let mut h = Mat::<c64>::zeros(n, n);
    for u in 0..n {
        for &(v, gen) in &graph.neighbors[u] {
            h[(u, v)] = scheme.weight_c64(gen);
        }
    }

    let mut evals = h
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for full bulk H");
    evals.sort_by(f64::total_cmp);
    let solve_seconds = t0.elapsed().as_secs_f64();

    FullBulkResult {
        eigenvalues: evals,
        solve_seconds,
    }
}

/// Perform exact Schur-complement folding at E_0 = 0.5 for a half-cut (R, E),
/// dispatching to exact f64 arithmetic for Real weights (Condition C) and exact c64
/// arithmetic for Chiral weights (Conditions B and D).
pub fn schur_fold_and_eigenvalues(
    graph: &PslGraph,
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    match scheme {
        WeightScheme::Chiral => schur_fold_complex(graph, cut, scheme),
        WeightScheme::Real => schur_fold_real(graph, cut),
    }
}

/// Complex (c64) Schur folding for chiral Gaussian-integer weights (Conditions B and D).
pub fn schur_fold_complex(
    graph: &PslGraph,
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    let t_fold = Instant::now();
    let m = cut.m();

    // Extract sparse block adjacency lists and boundary dR.
    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &graph.neighbors[u] {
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
        for &(v, gen) in &graph.neighbors[u] {
            if !cut.is_in_r[v] {
                let w = scheme.weight_c64(gen);
                h_ee_rows[i_e].push((cut.pos_in_side[v], w));
            }
        }
    }

    let b_len = dr_local_indices.len();

    // 1. Assemble A = H_EE - E_0 * I_M and factorize via Hermitian Bunch-Kaufman (L B L^H).
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    // 2. Assemble nonzero RHS columns H_ER_bdry = H_RE_bdry^dagger (size M x |dR|)
    //    and solve (H_EE - 0.5 I) * X_bdry = H_ER_bdry in-place.
    let mut x_bdry = Mat::<c64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = w.conj();
        }
    }
    factor.solve_in_place(&mut x_bdry);

    // 3. Verify exact relative Frobenius residual ||(H_EE - 0.5 I) X - H_ER||_F / ||H_ER||_F < 1e-12.
    //    Columns outside dR have H_ER[:, j] = 0 and X[:, j] = 0 identically.
    //    If a near-resonance of H_EE near 0.5 yields residual >= 1e-13, apply standard
    //    deterministic iterative refinement (up to 2 steps) using the existing LBLT factor.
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
        // Sequential sum in canonical column order for bit-reproducibility.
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
        "Linear solver relative Frobenius residual {} exceeded threshold {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // 4. Construct boundary self-energy Sigma_dR = H_RE_bdry * X_bdry (size |dR| x |dR|).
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

    // Explicitly symmetrize Sigma_dR <- 0.5 * (Sigma_dR + Sigma_dR^dagger).
    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);

    // 5. Construct effective cut Hamiltonian H_eff = H_RR - embed(Sigma_dR) (size M x M).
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

    // 6. Compute eigenvalues only for Sigma_dR, then drop before H_eff EVD to keep RAM minimal.
    let t_sig = Instant::now();
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);
    let sigma_dr_evd_seconds = t_sig.elapsed().as_secs_f64();
    drop(sigma_dr);

    // 7. Compute eigenvalues only for H_eff.
    let t_heff = Instant::now();
    let mut h_eff_eigenvalues = h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for H_eff");
    h_eff_eigenvalues.sort_by(f64::total_cmp);
    let h_eff_evd_seconds = t_heff.elapsed().as_secs_f64();
    drop(h_eff);

    SchurFoldResult {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        h_eff_eigenvalues,
        sigma_dr_eigenvalues,
        factor_solve_seconds,
        h_eff_evd_seconds,
        sigma_dr_evd_seconds,
    }
}

/// Real (f64) Schur folding for real unoriented weights (Condition C).
/// Mathematically identical to c64 with zero imaginary part.
pub fn schur_fold_real(graph: &PslGraph, cut: &CutPartition) -> SchurFoldResult {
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
        for &(v, _gen) in &graph.neighbors[u] {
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
        for &(v, _gen) in &graph.neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }

    let b_len = dr_local_indices.len();

    // 1. Assemble A = H_EE - 0.5 * I_M and factorize via real symmetric Bunch-Kaufman.
    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -E0_SHIFT;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    // 2. Assemble H_ER_bdry and solve (H_EE - 0.5 I) X_bdry = H_ER_bdry in-place.
    let mut x_bdry = Mat::<f64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &j_e in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = 1.0;
        }
    }
    factor.solve_in_place(&mut x_bdry);

    // 3. Verify exact relative Frobenius residual < 1e-12 (with conditional iterative refinement).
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
        "Real linear solver relative Frobenius residual {} exceeded threshold {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // 4. Construct Sigma_dR = H_RE_bdry * X_bdry.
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

    // 5. Construct H_eff = H_RR - embed(Sigma_dR).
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

    // 6. Compute eigenvalues only for Sigma_dR.
    let t_sig = Instant::now();
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Symmetric EVD failed for Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);
    let sigma_dr_evd_seconds = t_sig.elapsed().as_secs_f64();
    drop(sigma_dr);

    // 7. Compute eigenvalues only for H_eff.
    let t_heff = Instant::now();
    let mut h_eff_eigenvalues = h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Symmetric EVD failed for H_eff");
    h_eff_eigenvalues.sort_by(f64::total_cmp);
    let h_eff_evd_seconds = t_heff.elapsed().as_secs_f64();
    drop(h_eff);

    SchurFoldResult {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        h_eff_eigenvalues,
        sigma_dr_eigenvalues,
        factor_solve_seconds,
        h_eff_evd_seconds,
        sigma_dr_evd_seconds,
    }
}

/// Explicitly symmetrize A <- 0.5 * (A + A^dagger) and return max |A[i,j] - conj(A[j,i])| beforehand.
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

/// Explicitly symmetrize A <- 0.5 * (A + A^T) and return max |A[i,j] - A[j,i]| beforehand.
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
