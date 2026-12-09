use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::sparse::{SparseColMat, Triplet};
use faer::{c64, Mat};
use rayon::prelude::*;

use crate::core::linalg::symmetrize_hermitian_c64;
use crate::nt_carry::graphs::NtGraph;

/// Chunk size for sparse LU RHS solves to keep peak RAM < 400 MB even at `|E| ~ 80,000`.
pub const SCHUR_RHS_CHUNK: usize = 64;

/// Relative residual tolerance for `(H_EE - E_0 I) X = H_{E, dR}` and `||Sigma - Sigma^H||_F`.
pub const SPARSE_SCHUR_TOL: f64 = 1e-11;

/// Exact sparse-LU Schur-complement result for `Sigma_dR(E_0)` and optional `H_eff(E_0)`.
pub struct SparseSchurResult {
    pub m_interior: usize,
    pub n_e: usize,
    pub boundary_size: usize,
    pub dr_local_indices: Vec<usize>,
    pub sigma_dr: Mat<c64>,
    pub h_eff: Option<Mat<c64>>,
    pub solver_rel_residual: f64,
    pub sigma_frob: f64,
    pub sigma_asym_frob: f64,
    pub sigma_rel_asym_frob: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: Option<f64>,
    pub factor_seconds: f64,
    pub solve_seconds: f64,
}

/// Compute `Sigma_dR(e0) = H_{dR, E} (H_{EE} - e0 I)^{-1} H_{E, dR}` via `faer` sparse direct LU
/// on `c64` with `u32` indices, solving `H_{E, dR}` in chunks of `SCHUR_RHS_CHUNK` columns with
/// 3-step iterative refinement.
pub fn compute_sparse_schur(graph: &NtGraph, e0: f64, build_heff: bool) -> SparseSchurResult {
    compute_sparse_schur_with_chunk(graph, e0, build_heff, SCHUR_RHS_CHUNK)
}

/// Configurable-chunk-size variant of [`compute_sparse_schur`] to bound peak RHS memory on huge baths.
pub fn compute_sparse_schur_with_chunk(
    graph: &NtGraph,
    e0: f64,
    build_heff: bool,
    rhs_chunk: usize,
) -> SparseSchurResult {
    let chunk_size = rhs_chunk.max(1);
    let m = graph.m_interior;
    let n_total = graph.n_total;
    let n_e = n_total - m;
    assert!(n_e < i32::MAX as usize, "Exterior size exceeds u32 sparse index bound");

    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut rhs_frob_sq = 0.0f64;

    for u in 0..m {
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, w) in &graph.adj[u] {
            if v >= m {
                to_e.push((v - m, w));
                rhs_frob_sq += w.re * w.re + w.im * w.im;
            }
        }
        if !to_e.is_empty() {
            dr_local_indices.push(u);
            h_re_bdry_rows.push(to_e);
        }
    }
    let b_len = dr_local_indices.len();
    let rhs_frob = rhs_frob_sq.sqrt().max(1.0);

    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_e];
    let mut triplets: Vec<Triplet<u32, u32, c64>> = Vec::new();
    for i_e in 0..n_e {
        triplets.push(Triplet::new(i_e as u32, i_e as u32, c64::new(-e0, 0.0)));
        let u = m + i_e;
        for &(v, w) in &graph.adj[u] {
            if v >= m {
                let j_e = v - m;
                h_ee_rows[i_e].push((j_e, w));
                triplets.push(Triplet::new(i_e as u32, j_e as u32, w));
            }
        }
    }

    let t_fac = Instant::now();
    let a_csc = SparseColMat::<u32, c64>::try_new_from_triplets(n_e, n_e, &triplets)
        .expect("Failed to assemble sparse A_EE CSC matrix");
    drop(triplets);
    let lu = a_csc.sp_lu().expect("Sparse LU factorization of H_EE - e0 I failed");
    drop(a_csc);
    let factor_seconds = t_fac.elapsed().as_secs_f64();

    let t_solve = Instant::now();
    let mut sigma_dr = Mat::<c64>::zeros(b_len, b_len);
    let mut res_frob_sq_total = 0.0f64;

    let compute_chunk_residual = |x_chunk: &Mat<c64>, rhs_chunk: &Mat<c64>, res_out: &mut Mat<c64>| -> f64 {
        let cols = x_chunk.ncols();
        let res_cols: Vec<(Vec<c64>, f64)> = (0..cols)
            .into_par_iter()
            .map(|c_loc| {
                let mut r_col = vec![c64::new(0.0, 0.0); n_e];
                let mut sq = 0.0f64;
                for i_e in 0..n_e {
                    let x_ii = x_chunk[(i_e, c_loc)];
                    let mut ax = c64::new(-e0 * x_ii.re, -e0 * x_ii.im);
                    for &(j_e, w) in &h_ee_rows[i_e] {
                        let x_jj = x_chunk[(j_e, c_loc)];
                        ax.re += w.re * x_jj.re - w.im * x_jj.im;
                        ax.im += w.re * x_jj.im + w.im * x_jj.re;
                    }
                    let b_val = rhs_chunk[(i_e, c_loc)];
                    let diff = c64::new(b_val.re - ax.re, b_val.im - ax.im);
                    sq += diff.re * diff.re + diff.im * diff.im;
                    r_col[i_e] = diff;
                }
                (r_col, sq)
            })
            .collect();

        let mut chunk_sq = 0.0f64;
        for (c_loc, (r_col, sq)) in res_cols.into_iter().enumerate() {
            chunk_sq += sq;
            for (i_e, val) in r_col.into_iter().enumerate() {
                res_out[(i_e, c_loc)] = val;
            }
        }
        chunk_sq
    };

    for c0 in (0..b_len).step_by(chunk_size) {
        let c1 = (c0 + chunk_size).min(b_len);
        let cols = c1 - c0;

        let mut rhs_chunk = Mat::<c64>::zeros(n_e, cols);
        let mut chunk_rhs_sq = 0.0f64;
        for (c_loc, row_re) in h_re_bdry_rows[c0..c1].iter().enumerate() {
            for &(j_e, w_re) in row_re {
                let w_er = w_re.conj();
                rhs_chunk[(j_e, c_loc)] = w_er;
                chunk_rhs_sq += w_er.re * w_er.re + w_er.im * w_er.im;
            }
        }
        let chunk_rhs_norm = chunk_rhs_sq.sqrt().max(1.0);

        let mut x_chunk = rhs_chunk.clone();
        lu.solve_in_place(x_chunk.as_mut());

        let mut res_chunk = Mat::<c64>::zeros(n_e, cols);
        let mut chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_chunk, &mut res_chunk);
        for _ in 0..3 {
            if chunk_res_sq.sqrt() / chunk_rhs_norm < 1e-15 {
                break;
            }
            lu.solve_in_place(res_chunk.as_mut());
            for c_loc in 0..cols {
                for i_e in 0..n_e {
                    x_chunk[(i_e, c_loc)] += res_chunk[(i_e, c_loc)];
                }
            }
            chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_chunk, &mut res_chunk);
        }
        res_frob_sq_total += chunk_res_sq;
        drop(res_chunk);
        drop(rhs_chunk);

        let sigma_cols: Vec<Vec<c64>> = (0..cols)
            .into_par_iter()
            .map(|c_loc| {
                let mut col = vec![c64::new(0.0, 0.0); b_len];
                for (row_b, row_re) in h_re_bdry_rows.iter().enumerate() {
                    let mut acc = c64::new(0.0, 0.0);
                    for &(j_e, w_re) in row_re {
                        let xj = x_chunk[(j_e, c_loc)];
                        acc.re += w_re.re * xj.re - w_re.im * xj.im;
                        acc.im += w_re.re * xj.im + w_re.im * xj.re;
                    }
                    col[row_b] = acc;
                }
                col
            })
            .collect();

        for (c_loc, col) in sigma_cols.into_iter().enumerate() {
            for (row_b, val) in col.into_iter().enumerate() {
                sigma_dr[(row_b, c0 + c_loc)] = val;
            }
        }
    }

    drop(lu);
    drop(h_ee_rows);
    let solve_seconds = t_solve.elapsed().as_secs_f64();

    let solver_rel_residual = res_frob_sq_total.sqrt() / rhs_frob;
    assert!(
        solver_rel_residual < SPARSE_SCHUR_TOL,
        "Sparse Schur residual {solver_rel_residual:.3e} >= {SPARSE_SCHUR_TOL:.3e} ({}, M={m})",
        graph.condition
    );

    let mut sigma_frob_sq = 0.0f64;
    let mut asym_sq = 0.0f64;
    for i in 0..b_len {
        let d = sigma_dr[(i, i)];
        sigma_frob_sq += d.re * d.re + d.im * d.im;
        asym_sq += (2.0 * d.im) * (2.0 * d.im);
        for j in (i + 1)..b_len {
            let a = sigma_dr[(i, j)];
            let b = sigma_dr[(j, i)];
            sigma_frob_sq += (a.re * a.re + a.im * a.im) + (b.re * b.re + b.im * b.im);
            let diff = a - b.conj();
            asym_sq += 2.0 * (diff.re * diff.re + diff.im * diff.im);
        }
    }
    let sigma_frob = sigma_frob_sq.sqrt();
    let sigma_asym_frob = asym_sq.sqrt();
    let sigma_rel_asym_frob = sigma_asym_frob / sigma_frob.max(1.0);
    assert!(
        sigma_rel_asym_frob < SPARSE_SCHUR_TOL,
        "Sigma_dR relative Hermitian asymmetry {sigma_rel_asym_frob:.3e} >= {SPARSE_SCHUR_TOL:.3e} (||Sigma - Sigma^H||_F = {sigma_asym_frob:.3e}, ||Sigma||_F = {sigma_frob:.3e})"
    );

    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);

    let (h_eff, heff_pre_sym_max_asym) = if build_heff {
        let mut h = Mat::<c64>::zeros(m, m);
        for u in 0..m {
            for &(v, w) in &graph.adj[u] {
                if v < m {
                    h[(u, v)] = w;
                }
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

    SparseSchurResult {
        m_interior: m,
        n_e,
        boundary_size: b_len,
        dr_local_indices,
        sigma_dr,
        h_eff,
        solver_rel_residual,
        sigma_frob,
        sigma_asym_frob,
        sigma_rel_asym_frob,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        factor_seconds,
        solve_seconds,
    }
}
