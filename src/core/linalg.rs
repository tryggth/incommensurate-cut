use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, MatRef, Side};
use rayon::prelude::*;

use crate::core::group::{GenId, WeightScheme};
use crate::core::partition::CutPartition;

/// Pre-registered rational energy shift `E_0 = 1/2` (parameter-free).
pub const E0_SHIFT: f64 = 0.5;

/// Strict residual tolerance for `(H_EE - E_0 I) X = H_ER`.
pub const MAX_SOLVER_RESIDUAL: f64 = 1e-12;

/// Strict EVD reconstruction and orthonormality tolerances.
pub const MAX_EVD_RECON_RESIDUAL: f64 = 1e-11;
pub const MAX_EVD_ORTHO_ERROR: f64 = 1e-11;

/// Output of full closed-bulk Hermitian EVD (Control A).
pub struct FullBulkResult {
    pub eigenvalues: Vec<f64>,
    pub solve_seconds: f64,
}

/// Output of exact Schur-complement folding returning assembled Hermitian matrices.
pub struct SchurFoldMatricesC64 {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub dr_local_indices: Vec<usize>,
    pub d_cut: Vec<usize>,
    pub h_re_bdry_rows: Vec<Vec<(usize, c64)>>,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: Option<f64>,
    pub sigma_dr: Mat<c64>,
    pub h_eff: Option<Mat<c64>>,
    pub factor_solve_seconds: f64,
}

/// Output of exact Schur-complement folding returning assembled real symmetric matrices.
pub struct SchurFoldMatricesF64 {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub dr_local_indices: Vec<usize>,
    pub d_cut: Vec<usize>,
    pub h_re_bdry_rows: Vec<Vec<usize>>,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: Option<f64>,
    pub sigma_dr: Mat<f64>,
    pub h_eff: Option<Mat<f64>>,
    pub factor_solve_seconds: f64,
}

/// Output of Schur-complement exterior folding (eigenvalues only, Conditions B, C, D).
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

/// Symmetrize a complex Hermitian matrix in-place (`0.5 * (A + A^H)`), returning the
/// maximum entrywise anti-Hermitian defect `max |A_ij - conj(A_ji)|` (including `2 * |Im A_ii|`).
pub fn symmetrize_hermitian_c64(mat: &mut Mat<c64>) -> f64 {
    let n = mat.nrows();
    assert_eq!(n, mat.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        let diag = mat[(i, i)];
        let diag_err = (2.0 * diag.im).abs();
        if diag_err > max_asym {
            max_asym = diag_err;
        }
        mat[(i, i)] = c64::new(diag.re, 0.0);
        for j in (i + 1)..n {
            let a = mat[(i, j)];
            let b = mat[(j, i)];
            let diff = a - b.conj();
            let err = (diff.re * diff.re + diff.im * diff.im).sqrt();
            if err > max_asym {
                max_asym = err;
            }
            let avg = c64::new(0.5 * (a.re + b.re), 0.5 * (a.im - b.im));
            mat[(i, j)] = avg;
            mat[(j, i)] = avg.conj();
        }
    }
    max_asym
}

/// Symmetrize a real symmetric matrix in-place (`0.5 * (A + A^T)`), returning `max |A_ij - A_ji|`.
pub fn symmetrize_real_f64(mat: &mut Mat<f64>) -> f64 {
    let n = mat.nrows();
    assert_eq!(n, mat.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        for j in (i + 1)..n {
            let a = mat[(i, j)];
            let b = mat[(j, i)];
            let err = (a - b).abs();
            if err > max_asym {
                max_asym = err;
            }
            let avg = 0.5 * (a + b);
            mat[(i, j)] = avg;
            mat[(j, i)] = avg;
        }
    }
    max_asym
}

/// Exact closed-bulk Hermitian/real-symmetric EVD from any 6-regular Cayley adjacency table.
pub fn full_bulk_eigenvalues_neighbors(
    neighbors: &[[(usize, GenId); 6]],
    scheme: WeightScheme,
) -> FullBulkResult {
    let t0 = Instant::now();
    let n = neighbors.len();
    let mut eigenvalues = match scheme {
        WeightScheme::Chiral => {
            let mut h = Mat::<c64>::zeros(n, n);
            for u in 0..n {
                for &(v, gen) in &neighbors[u] {
                    h[(u, v)] = scheme.weight_c64(gen);
                }
            }
            h.self_adjoint_eigenvalues(Side::Lower)
                .expect("Hermitian EVD failed for closed bulk H")
        }
        WeightScheme::Real => {
            let mut h = Mat::<f64>::zeros(n, n);
            for u in 0..n {
                for &(v, _) in &neighbors[u] {
                    h[(u, v)] = 1.0;
                }
            }
            h.self_adjoint_eigenvalues(Side::Lower)
                .expect("Symmetric EVD failed for closed bulk H")
        }
    };
    eigenvalues.sort_by(f64::total_cmp);
    FullBulkResult {
        eigenvalues,
        solve_seconds: t0.elapsed().as_secs_f64(),
    }
}

/// Low-peak-memory BLAS-accelerated verification of `||A U - U diag(evals)||_F / ||A||_F`
/// and `||U^H U - I||_F` for complex Hermitian EVD (drops `A*U` before allocating `U^H*U`).
pub fn verify_evd_c64(a: MatRef<'_, c64>, u: MatRef<'_, c64>, evals: &[f64]) -> (f64, f64) {
    let n = a.nrows();
    assert_eq!(a.ncols(), n);
    assert_eq!(u.nrows(), n);
    assert_eq!(u.ncols(), n);
    assert_eq!(evals.len(), n);

    let mut a_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = a[(i, j)];
            a_frob_sq += z.re * z.re + z.im * z.im;
        }
    }
    let a_frob = a_frob_sq.sqrt();
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_c64");

    let recon_res = {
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
        recon_sq.sqrt() / a_frob
    };

    let ortho_err = {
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
        ortho_sq.sqrt()
    };

    assert!(
        recon_res < MAX_EVD_RECON_RESIDUAL,
        "Complex EVD recon residual {recon_res:e} >= {MAX_EVD_RECON_RESIDUAL:e}"
    );
    assert!(
        ortho_err < MAX_EVD_ORTHO_ERROR,
        "Complex EVD ortho error {ortho_err:e} >= {MAX_EVD_ORTHO_ERROR:e}"
    );
    (recon_res, ortho_err)
}

/// Low-peak-memory BLAS-accelerated verification of `||A U - U diag(evals)||_F / ||A||_F`
/// and `||U^T U - I||_F` for real symmetric EVD (drops `A*U` before allocating `U^T*U`).
pub fn verify_evd_f64(a: MatRef<'_, f64>, u: MatRef<'_, f64>, evals: &[f64]) -> (f64, f64) {
    let n = a.nrows();
    assert_eq!(a.ncols(), n);
    assert_eq!(u.nrows(), n);
    assert_eq!(u.ncols(), n);
    assert_eq!(evals.len(), n);

    let mut a_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let v = a[(i, j)];
            a_frob_sq += v * v;
        }
    }
    let a_frob = a_frob_sq.sqrt();
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_f64");

    let recon_res = {
        let au = a * u;
        let mut recon_sq = 0.0f64;
        for j in 0..n {
            let lam = evals[j];
            for i in 0..n {
                let d = au[(i, j)] - u[(i, j)] * lam;
                recon_sq += d * d;
            }
        }
        recon_sq.sqrt() / a_frob
    };

    let ortho_err = {
        let utu = u.transpose() * u;
        let mut ortho_sq = 0.0f64;
        for j in 0..n {
            for i in 0..n {
                let v = utu[(i, j)];
                let d = if i == j { v - 1.0 } else { v };
                ortho_sq += d * d;
            }
        }
        ortho_sq.sqrt()
    };

    assert!(
        recon_res < MAX_EVD_RECON_RESIDUAL,
        "Real EVD recon residual {recon_res:e} >= {MAX_EVD_RECON_RESIDUAL:e}"
    );
    assert!(
        ortho_err < MAX_EVD_ORTHO_ERROR,
        "Real EVD ortho error {ortho_err:e} >= {MAX_EVD_ORTHO_ERROR:e}"
    );
    (recon_res, ortho_err)
}

/// Unified complex Bunch-Kaufman (`LBL^H`) Schur-complement folding with 2-step iterative refinement.
/// Optional `on_x_bdry` hook inspects `X_bdry = (H_EE - E_0 I)^{-1} H_{E, dR}` before it is dropped.
pub fn schur_fold_matrices_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    e0: f64,
    build_heff: bool,
    on_x_bdry: Option<&mut dyn FnMut(MatRef<'_, c64>)>,
) -> SchurFoldMatricesC64 {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut d_cut: Vec<usize> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &neighbors[u] {
            let w = scheme.weight_c64(gen);
            if cut.is_in_r[v] {
                if build_heff {
                    h_rr_rows[i_r].push((cut.pos_in_side[v], w));
                }
            } else {
                to_e.push((cut.pos_in_side[v], w));
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            d_cut.push(to_e.len());
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                let w = scheme.weight_c64(gen);
                h_ee_rows[i_e].push((cut.pos_in_side[v], w));
            }
        }
    }

    let b_len = dr_local_indices.len();

    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-e0, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut h_er_bdry = Mat::<c64>::zeros(m, b_len);
    for (col_b, row_re) in h_re_bdry_rows.iter().enumerate() {
        for &(j_e, w_re) in row_re {
            h_er_bdry[(j_e, col_b)] = w_re.conj();
        }
    }

    let mut x = h_er_bdry.clone();
    factor.solve_in_place(x.as_mut());

    let compute_residual = |x_mat: &Mat<c64>, r_out: &mut Mat<c64>| -> f64 {
        let mut r_cols: Vec<Vec<c64>> = (0..b_len)
            .into_par_iter()
            .map(|col_b| {
                let mut col = vec![c64::new(0.0, 0.0); m];
                for i_e in 0..m {
                    let x_ii = x_mat[(i_e, col_b)];
                    let mut acc = c64::new(-e0 * x_ii.re, -e0 * x_ii.im);
                    for &(j_e, w) in &h_ee_rows[i_e] {
                        let xj = x_mat[(j_e, col_b)];
                        acc.re += w.re * xj.re - w.im * xj.im;
                        acc.im += w.re * xj.im + w.im * xj.re;
                    }
                    let rhs = h_er_bdry[(i_e, col_b)];
                    col[i_e] = c64::new(rhs.re - acc.re, rhs.im - acc.im);
                }
                col
            })
            .collect();

        let mut res_norm_sq = 0.0f64;
        for (col_b, col) in r_cols.drain(..).enumerate() {
            for (i_e, val) in col.into_iter().enumerate() {
                res_norm_sq += val.re * val.re + val.im * val.im;
                r_out[(i_e, col_b)] = val;
            }
        }
        res_norm_sq.sqrt() / (cut_edge_count as f64).sqrt().max(1.0)
    };

    let mut resid = Mat::<c64>::zeros(m, b_len);
    let mut rel_res = compute_residual(&x, &mut resid);
    for _ in 0..2 {
        if rel_res < 1e-14 {
            break;
        }
        factor.solve_in_place(resid.as_mut());
        for col_b in 0..b_len {
            for i_e in 0..m {
                x[(i_e, col_b)] += resid[(i_e, col_b)];
            }
        }
        rel_res = compute_residual(&x, &mut resid);
    }
    drop(resid);
    drop(factor);
    drop(h_er_bdry);

    assert!(
        rel_res < MAX_SOLVER_RESIDUAL,
        "Complex Schur solver residual {rel_res:.3e} >= {MAX_SOLVER_RESIDUAL:.3e} (e0={e0})"
    );

    if let Some(cb) = on_x_bdry {
        cb(x.as_ref());
    }

    let mut sigma_dr = Mat::<c64>::zeros(b_len, b_len);
    let sigma_cols: Vec<Vec<c64>> = (0..b_len)
        .into_par_iter()
        .map(|col_b| {
            let mut col = vec![c64::new(0.0, 0.0); b_len];
            for row_b in 0..b_len {
                let mut acc = c64::new(0.0, 0.0);
                for &(j_e, w_re) in &h_re_bdry_rows[row_b] {
                    let xj = x[(j_e, col_b)];
                    acc.re += w_re.re * xj.re - w_re.im * xj.im;
                    acc.im += w_re.re * xj.im + w_re.im * xj.re;
                }
                col[row_b] = acc;
            }
            col
        })
        .collect();
    for (col_b, col) in sigma_cols.into_iter().enumerate() {
        for (row_b, val) in col.into_iter().enumerate() {
            sigma_dr[(row_b, col_b)] = val;
        }
    }
    drop(x);

    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);
    assert!(
        sigma_pre_sym_max_asym < 1e-8,
        "Sigma_dR anti-Hermitian defect {sigma_pre_sym_max_asym:.3e} too large"
    );

    let (h_eff, heff_pre_sym_max_asym) = if build_heff {
        let mut h = Mat::<c64>::zeros(m, m);
        for i_r in 0..m {
            for &(j_r, w) in &h_rr_rows[i_r] {
                h[(i_r, j_r)] = w;
            }
        }
        for row_b in 0..b_len {
            let i_r = dr_local_indices[row_b];
            for col_b in 0..b_len {
                let j_r = dr_local_indices[col_b];
                h[(i_r, j_r)] -= sigma_dr[(row_b, col_b)];
            }
        }
        let asym = symmetrize_hermitian_c64(&mut h);
        (Some(h), Some(asym))
    } else {
        (None, None)
    };

    SchurFoldMatricesC64 {
        m,
        boundary_size: b_len,
        cut_edge_count,
        dr_local_indices,
        d_cut,
        h_re_bdry_rows,
        solver_rel_residual: rel_res,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_dr,
        h_eff,
        factor_solve_seconds: t_fold.elapsed().as_secs_f64(),
    }
}

/// Unified real symmetric Bunch-Kaufman (`LBL^T`) Schur-complement folding with 2-step iterative refinement.
/// Optional `on_x_bdry` hook inspects `X_bdry = (H_EE - E_0 I)^{-1} H_{E, dR}` before it is dropped.
pub fn schur_fold_matrices_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    e0: f64,
    build_heff: bool,
    on_x_bdry: Option<&mut dyn FnMut(MatRef<'_, f64>)>,
) -> SchurFoldMatricesF64 {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut d_cut: Vec<usize> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _) in &neighbors[u] {
            if cut.is_in_r[v] {
                if build_heff {
                    h_rr_rows[i_r].push(cut.pos_in_side[v]);
                }
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            d_cut.push(to_e.len());
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, _) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }

    let b_len = dr_local_indices.len();

    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -e0;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut h_er_bdry = Mat::<f64>::zeros(m, b_len);
    for (col_b, row_re) in h_re_bdry_rows.iter().enumerate() {
        for &j_e in row_re {
            h_er_bdry[(j_e, col_b)] = 1.0;
        }
    }

    let mut x = h_er_bdry.clone();
    factor.solve_in_place(x.as_mut());

    let compute_residual = |x_mat: &Mat<f64>, r_out: &mut Mat<f64>| -> f64 {
        let mut r_cols: Vec<Vec<f64>> = (0..b_len)
            .into_par_iter()
            .map(|col_b| {
                let mut col = vec![0.0f64; m];
                for i_e in 0..m {
                    let mut acc = -e0 * x_mat[(i_e, col_b)];
                    for &j_e in &h_ee_rows[i_e] {
                        acc += x_mat[(j_e, col_b)];
                    }
                    col[i_e] = h_er_bdry[(i_e, col_b)] - acc;
                }
                col
            })
            .collect();

        let mut res_norm_sq = 0.0f64;
        for (col_b, col) in r_cols.drain(..).enumerate() {
            for (i_e, val) in col.into_iter().enumerate() {
                res_norm_sq += val * val;
                r_out[(i_e, col_b)] = val;
            }
        }
        res_norm_sq.sqrt() / (cut_edge_count as f64).sqrt().max(1.0)
    };

    let mut resid = Mat::<f64>::zeros(m, b_len);
    let mut rel_res = compute_residual(&x, &mut resid);
    for _ in 0..2 {
        if rel_res < 1e-14 {
            break;
        }
        factor.solve_in_place(resid.as_mut());
        for col_b in 0..b_len {
            for i_e in 0..m {
                x[(i_e, col_b)] += resid[(i_e, col_b)];
            }
        }
        rel_res = compute_residual(&x, &mut resid);
    }
    drop(resid);
    drop(factor);
    drop(h_er_bdry);

    assert!(
        rel_res < MAX_SOLVER_RESIDUAL,
        "Real Schur solver residual {rel_res:.3e} >= {MAX_SOLVER_RESIDUAL:.3e} (e0={e0})"
    );

    if let Some(cb) = on_x_bdry {
        cb(x.as_ref());
    }

    let mut sigma_dr = Mat::<f64>::zeros(b_len, b_len);
    let sigma_cols: Vec<Vec<f64>> = (0..b_len)
        .into_par_iter()
        .map(|col_b| {
            let mut col = vec![0.0f64; b_len];
            for row_b in 0..b_len {
                let mut acc = 0.0f64;
                for &j_e in &h_re_bdry_rows[row_b] {
                    acc += x[(j_e, col_b)];
                }
                col[row_b] = acc;
            }
            col
        })
        .collect();
    for (col_b, col) in sigma_cols.into_iter().enumerate() {
        for (row_b, val) in col.into_iter().enumerate() {
            sigma_dr[(row_b, col_b)] = val;
        }
    }
    drop(x);

    let sigma_pre_sym_max_asym = symmetrize_real_f64(&mut sigma_dr);
    assert!(
        sigma_pre_sym_max_asym < 1e-8,
        "Real Sigma_dR asymmetry {sigma_pre_sym_max_asym:.3e} too large"
    );

    let (h_eff, heff_pre_sym_max_asym) = if build_heff {
        let mut h = Mat::<f64>::zeros(m, m);
        for i_r in 0..m {
            for &j_r in &h_rr_rows[i_r] {
                h[(i_r, j_r)] = 1.0;
            }
        }
        for row_b in 0..b_len {
            let i_r = dr_local_indices[row_b];
            for col_b in 0..b_len {
                let j_r = dr_local_indices[col_b];
                h[(i_r, j_r)] -= sigma_dr[(row_b, col_b)];
            }
        }
        let asym = symmetrize_real_f64(&mut h);
        (Some(h), Some(asym))
    } else {
        (None, None)
    };

    SchurFoldMatricesF64 {
        m,
        boundary_size: b_len,
        cut_edge_count,
        dr_local_indices,
        d_cut,
        h_re_bdry_rows,
        solver_rel_residual: rel_res,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_dr,
        h_eff,
        factor_solve_seconds: t_fold.elapsed().as_secs_f64(),
    }
}

/// Perform exact Schur-complement folding at `E_0 = 0.5` returning sorted eigenvalues of `H_eff` and `Sigma_dR`.
pub fn schur_fold_eigenvalues_neighbors(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    match scheme {
        WeightScheme::Chiral => {
            let f = schur_fold_matrices_c64(neighbors, cut, scheme, E0_SHIFT, true, None);
            let t_s = Instant::now();
            let mut sigma_evals = f
                .sigma_dr
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Complex Sigma_dR EVD failed");
            sigma_evals.sort_by(f64::total_cmp);
            let sigma_dr_evd_seconds = t_s.elapsed().as_secs_f64();

            let t_h = Instant::now();
            let mut heff_evals = f
                .h_eff
                .as_ref()
                .unwrap()
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Complex H_eff EVD failed");
            heff_evals.sort_by(f64::total_cmp);
            let h_eff_evd_seconds = t_h.elapsed().as_secs_f64();

            SchurFoldResult {
                m: f.m,
                boundary_size: f.boundary_size,
                cut_edge_count: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                sigma_pre_sym_max_asym: f.sigma_pre_sym_max_asym,
                heff_pre_sym_max_asym: f.heff_pre_sym_max_asym.unwrap(),
                h_eff_eigenvalues: heff_evals,
                sigma_dr_eigenvalues: sigma_evals,
                factor_solve_seconds: f.factor_solve_seconds,
                h_eff_evd_seconds,
                sigma_dr_evd_seconds,
            }
        }
        WeightScheme::Real => {
            let f = schur_fold_matrices_f64(neighbors, cut, E0_SHIFT, true, None);
            let t_s = Instant::now();
            let mut sigma_evals = f
                .sigma_dr
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Real Sigma_dR EVD failed");
            sigma_evals.sort_by(f64::total_cmp);
            let sigma_dr_evd_seconds = t_s.elapsed().as_secs_f64();

            let t_h = Instant::now();
            let mut heff_evals = f
                .h_eff
                .as_ref()
                .unwrap()
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Real H_eff EVD failed");
            heff_evals.sort_by(f64::total_cmp);
            let h_eff_evd_seconds = t_h.elapsed().as_secs_f64();

            SchurFoldResult {
                m: f.m,
                boundary_size: f.boundary_size,
                cut_edge_count: f.cut_edge_count,
                solver_rel_residual: f.solver_rel_residual,
                sigma_pre_sym_max_asym: f.sigma_pre_sym_max_asym,
                heff_pre_sym_max_asym: f.heff_pre_sym_max_asym.unwrap(),
                h_eff_eigenvalues: heff_evals,
                sigma_dr_eigenvalues: sigma_evals,
                factor_solve_seconds: f.factor_solve_seconds,
                h_eff_evd_seconds,
                sigma_dr_evd_seconds,
            }
        }
    }
}
