use std::collections::BTreeSet;
use std::f64::consts::PI;

use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::sparse::{SparseColMat, Triplet};
use faer::{c64, Accum, Mat, MatRef, Par, Side};
use rayon::prelude::*;
use serde::Serialize;

use crate::core::linalg::symmetrize_hermitian_c64;
use crate::core::stats::{
    compute_gap_ratio_stats, compute_subband_gap_ratio_stats, ols_linear_fit, R_GOE, R_GUE,
    R_POISSON,
};
use crate::nt_carry::cooperon::{
    compute_core_wk, compute_i2_stats_from_evd, consume_and_sort_evd,
    evaluate_residue_band_eth_fast, CharSpec, Track6B2EquidistRow, COOPERON_E0, COOPERON_ETA,
    TRACK6B2_MODULI,
};
use crate::nt_carry::graphs::{add_hermitian_edge, canonicalize_and_verify_adj, compute_boundary_telemetry, connected_components_r, GraphTelemetry, NtGraph};
use crate::nt_carry::parity::gcd_usize;
use crate::nt_carry::round2::{compute_core_long_range, extract_core_eigenvalues};
use crate::nt_carry::sparse_schur::SPARSE_SCHUR_TOL;
use crate::part3_eth::eth::{
    analyze_eth_observable, normalize_real_obs, project_real_diag_to_eig, EigenDecomposition,
};
use crate::part4_cech_hodge::hodge::HodgeEngine;
use crate::part4_cech_hodge::wilson::compute_cech_flux_direct_c64;

/// Relative tolerance for strict Track 5C-2 shifted Schur residuals.
pub const IHARA_SCHUR_TOL: f64 = 1e-12;

/// Logarithmic pole-approach grid in units of local level spacing `Delta_loc`.
pub const POLE_EPS_RATIOS: [f64; 8] = [
    1.0,
    0.31622777,
    0.1,
    0.03162278,
    0.01,
    0.00316228,
    0.001,
    0.00031623,
];

/// Fixed Weyl rank-1 perturbation ladder for Track 5A.
pub const WEYL_GAMMAS: [f64; 4] = [0.0, 1.0, 5.0, 20.0];

// ============================================================================
// 1. Single-Unitary Collapse
// ============================================================================

/// Form the unitary collapse `U_z = (eta I - i Δ)(eta I + i Δ)^{-1}` where `Δ = H - e0 I`.
pub fn compute_single_unitary_z(h: MatRef<'_, c64>, e0: f64, eta: f64) -> Mat<c64> {
    assert!(eta != 0.0 && eta.is_finite(), "eta must be finite non-zero");
    let n = h.nrows();
    assert_eq!(n, h.ncols(), "Matrix must be square");

    let mut num = Mat::<c64>::zeros(n, n);
    let mut den = Mat::<c64>::zeros(n, n);
    for j in 0..n {
        for i in 0..n {
            let mut d = h[(i, j)];
            if i == j {
                d.re -= e0;
            }
            // -i * d = (d.im, -d.re); +i * d = (-d.im, d.re)
            let mut a = c64::new(d.im, -d.re);
            let mut b = c64::new(-d.im, d.re);
            if i == j {
                a.re += eta;
                b.re += eta;
            }
            num[(i, j)] = a;
            den[(i, j)] = b;
        }
    }

    let lu = den.partial_piv_lu();
    let mut u_z = num.clone();
    lu.solve_in_place(&mut u_z);
    for _ in 0..2 {
        let mut bx = Mat::<c64>::zeros(n, n);
        matmul(
            bx.as_mut(),
            Accum::Replace,
            den.as_ref(),
            u_z.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut res = &num - &bx;
        drop(bx);
        lu.solve_in_place(&mut res);
        for j in 0..n {
            for i in 0..n {
                u_z[(i, j)] += res[(i, j)];
            }
        }
    }
    u_z
}

/// Extract Cauchy PV resolvent `G_pv = (-i/(4 eta))(U_z^H - U_z)` and Cauchy kernel
/// `C_eta = (1/(4 eta))(2 I + U_z + U_z^H)` simultaneously from `U_z`.
pub fn pv_and_cauchy_from_unitary(u_z: MatRef<'_, c64>, eta: f64) -> (Mat<c64>, Mat<c64>) {
    assert!(eta != 0.0 && eta.is_finite());
    let n = u_z.nrows();
    assert_eq!(n, u_z.ncols());
    let scale = 1.0 / (4.0 * eta);
    let mut g_pv = Mat::<c64>::zeros(n, n);
    let mut c_eta = Mat::<c64>::zeros(n, n);

    for j in 0..n {
        for i in 0..n {
            let uz = u_z[(i, j)];
            let uzh = u_z[(j, i)].conj();
            let diff = uzh - uz;
            // -i * diff = (diff.im, -diff.re)
            g_pv[(i, j)] = c64::new(scale * diff.im, -scale * diff.re);

            let mut sum = uz + uzh;
            if i == j {
                sum.re += 2.0;
            }
            c_eta[(i, j)] = c64::new(scale * sum.re, scale * sum.im);
        }
    }
    let _ = symmetrize_hermitian_c64(&mut g_pv);
    let _ = symmetrize_hermitian_c64(&mut c_eta);
    (g_pv, c_eta)
}

// ============================================================================
// 2. Dart Degrees & Diagonal-Shifted Sparse Schur (Bass-Ihara u0 = 2/5)
// ============================================================================

/// Exact multigraph dart degree `deg[u] = sum_{(v,w) in adj[u]} round(|w|^2)` matching
/// `source_mul_conj_eq_deg` in `BassIhara.lean` (so e.g. merged weight `1 + i` on `(1,2)` has deg `2`).
pub fn dart_degrees(graph: &NtGraph) -> Vec<usize> {
    let n = graph.n_total;
    assert_eq!(graph.adj.len(), n);
    let mut degs = Vec::with_capacity(n);
    for (u, row) in graph.adj.iter().enumerate() {
        let mut d_u = 0usize;
        for &(v, w) in row {
            let sq = w.re * w.re + w.im * w.im;
            let r = sq.round();
            assert!(
                (sq - r).abs() < 1e-9 && r >= 1.0,
                "Expected integer-norm Gaussian edge at ({u}, {v}), got |w|^2={sq}"
            );
            d_u += r as usize;
        }
        degs.push(d_u);
    }
    degs
}

/// Rational Bass-Ihara `u_0 = 2/5` vertex diagonal shift:
/// `K_Ihara(2/5) = H_omega - (2/5)(D_deg - I) - (5/2) I = H_omega + diag(shift)`.
pub fn ihara_twofifths_diag_shift(graph: &NtGraph) -> Vec<f64> {
    let degs = dart_degrees(graph);
    degs.into_iter()
        .map(|d| -0.4 * ((d as f64) - 1.0) - 2.5)
        .collect()
}

/// Sparse-LU Schur-complement result for diagonal-shifted `K = H + diag(shift)`.
pub struct DiagShiftedSchurResult {
    pub m_interior: usize,
    pub n_e: usize,
    pub boundary_size: usize,
    pub sigma_dr: Mat<c64>,
    pub k_eff: Mat<c64>,
    pub solver_rel_residual: f64,
    pub sigma_rel_asym_frob: f64,
}

/// Compute `Sigma_dR = H_{dR, E} (H_{EE} + diag(shift_E))^{-1} H_{E, dR}` and
/// `K_eff = (H_{RR} + diag(shift_R)) - embed(Sigma_dR)` via `faer` sparse LU with 3-step refinement.
pub fn compute_diag_shifted_sparse_schur(
    graph: &NtGraph,
    diag_shift: &[f64],
    rhs_chunk: usize,
) -> DiagShiftedSchurResult {
    let chunk_size = rhs_chunk.max(1);
    let m = graph.m_interior;
    let n_total = graph.n_total;
    let n_e = n_total - m;
    assert_eq!(diag_shift.len(), n_total, "diag_shift length mismatch");
    assert!(n_e < i32::MAX as usize);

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
        triplets.push(Triplet::new(
            i_e as u32,
            i_e as u32,
            c64::new(diag_shift[m + i_e], 0.0),
        ));
        let u = m + i_e;
        for &(v, w) in &graph.adj[u] {
            if v >= m {
                let j_e = v - m;
                h_ee_rows[i_e].push((j_e, w));
                triplets.push(Triplet::new(i_e as u32, j_e as u32, w));
            }
        }
    }

    let a_csc = SparseColMat::<u32, c64>::try_new_from_triplets(n_e, n_e, &triplets)
        .expect("Failed to assemble shifted sparse A_EE CSC matrix");
    drop(triplets);
    let lu = a_csc.sp_lu().expect("Shifted sparse LU factorization failed");
    drop(a_csc);

    let mut sigma_dr = Mat::<c64>::zeros(b_len, b_len);
    let mut res_frob_sq_total = 0.0f64;

    let compute_chunk_residual =
        |x_chunk: &Mat<c64>, rhs_chunk_m: &Mat<c64>, res_out: &mut Mat<c64>| -> f64 {
            let cols = x_chunk.ncols();
            let res_cols: Vec<(Vec<c64>, f64)> = (0..cols)
                .into_par_iter()
                .map(|c_loc| {
                    let mut r_col = vec![c64::new(0.0, 0.0); n_e];
                    let mut sq = 0.0f64;
                    for i_e in 0..n_e {
                        let x_ii = x_chunk[(i_e, c_loc)];
                        let d_ie = diag_shift[m + i_e];
                        let mut ax = c64::new(d_ie * x_ii.re, d_ie * x_ii.im);
                        for &(j_e, w) in &h_ee_rows[i_e] {
                            let x_jj = x_chunk[(j_e, c_loc)];
                            ax.re += w.re * x_jj.re - w.im * x_jj.im;
                            ax.im += w.re * x_jj.im + w.im * x_jj.re;
                        }
                        let b_val = rhs_chunk_m[(i_e, c_loc)];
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

        let mut rhs_m = Mat::<c64>::zeros(n_e, cols);
        let mut chunk_rhs_sq = 0.0f64;
        for (c_loc, row_re) in h_re_bdry_rows[c0..c1].iter().enumerate() {
            for &(j_e, w_re) in row_re {
                let w_er = w_re.conj();
                rhs_m[(j_e, c_loc)] = w_er;
                chunk_rhs_sq += w_er.re * w_er.re + w_er.im * w_er.im;
            }
        }
        let chunk_rhs_norm = chunk_rhs_sq.sqrt().max(1.0);

        let mut x_chunk = rhs_m.clone();
        lu.solve_in_place(x_chunk.as_mut());

        let mut res_chunk = Mat::<c64>::zeros(n_e, cols);
        let mut chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_m, &mut res_chunk);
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
            chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_m, &mut res_chunk);
        }
        res_frob_sq_total += chunk_res_sq;
        drop(res_chunk);
        drop(rhs_m);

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

    let solver_rel_residual = res_frob_sq_total.sqrt() / rhs_frob;
    assert!(
        solver_rel_residual < IHARA_SCHUR_TOL,
        "Diag-shifted Schur residual {solver_rel_residual:.3e} >= {IHARA_SCHUR_TOL:.3e} ({}, M={m})",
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
    let sigma_rel_asym_frob = asym_sq.sqrt() / sigma_frob_sq.sqrt().max(1.0);
    assert!(
        sigma_rel_asym_frob < SPARSE_SCHUR_TOL,
        "Diag-shifted Sigma_dR relative asymmetry {sigma_rel_asym_frob:.3e} >= {SPARSE_SCHUR_TOL:.3e}"
    );
    let _ = symmetrize_hermitian_c64(&mut sigma_dr);

    let mut k_eff = Mat::<c64>::zeros(m, m);
    for u in 0..m {
        k_eff[(u, u)] = c64::new(diag_shift[u], 0.0);
        for &(v, w) in &graph.adj[u] {
            if v < m {
                k_eff[(u, v)] = w;
            }
        }
    }
    for row_b in 0..b_len {
        let i_r = dr_local_indices[row_b];
        for col_b in 0..b_len {
            let j_r = dr_local_indices[col_b];
            k_eff[(i_r, j_r)] -= sigma_dr[(row_b, col_b)];
        }
    }
    let _ = symmetrize_hermitian_c64(&mut k_eff);

    DiagShiftedSchurResult {
        m_interior: m,
        n_e,
        boundary_size: b_len,
        sigma_dr,
        k_eff,
        solver_rel_residual,
        sigma_rel_asym_frob,
    }
}

// ============================================================================
// 3. Track 5C-1: Upper-Half-Plane Sparse Schur & Cut-Rank Holography
// ============================================================================

/// Summary row for Track 5C-1 UHP cut-rank holography.
#[derive(Clone, Debug, Serialize)]
pub struct UhpSchurRankResult {
    pub condition: String,
    pub m_interior: usize,
    pub n_e: usize,
    pub b_len: usize,
    pub e0: f64,
    pub eta: f64,
    pub solver_rel_residual: f64,
    pub rank_g_cut: usize,
    pub null_g_cut: usize,
    pub min_nonzero_sv_w: f64,
    pub max_sv_w: f64,
    pub rank_sigma_1e10: usize,
    pub rank_sigma_1e12: usize,
    pub null_sigma_1e10: usize,
    pub min_nonzero_sv_sigma: f64,
    pub max_sv_sigma: f64,
    pub sigma_rel_asym_frob: f64,
    pub min_im_eig_sigma: f64,
    pub max_im_eig_sigma: f64,
}

/// Core UHP Schur solver allowing optional diagonal values on `E` (needed for `Referee_1x4`).
/// IMPORTANT: Never Hermitian-symmetrizes `Sigma_uhp` when `eta != 0.0`.
pub fn compute_uhp_sparse_schur_with_diag_e(
    graph: &NtGraph,
    diag_e: &[f64],
    e0: f64,
    eta: f64,
    rhs_chunk: usize,
) -> (UhpSchurRankResult, Mat<c64>) {
    let chunk_size = rhs_chunk.max(1);
    let m = graph.m_interior;
    let n_total = graph.n_total;
    let n_e = n_total - m;
    assert_eq!(diag_e.len(), n_e, "diag_e length mismatch");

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

    // Exact rank(G_cut) = rank(W * W^H) = rank(W).
    let (rank_g_cut, null_g_cut, min_nonzero_sv_w, max_sv_w) = if b_len * n_e <= 4_000_000 {
        let mut w_mat = Mat::<c64>::zeros(b_len, n_e);
        for (i, row) in h_re_bdry_rows.iter().enumerate() {
            for &(j_e, val) in row {
                w_mat[(i, j_e)] = val;
            }
        }
        let svs = w_mat.singular_values().expect("W SVD failed");
        drop(w_mat);
        let max_sv = svs.first().copied().unwrap_or(0.0);
        let mut rk = 0usize;
        let mut min_nz = f64::INFINITY;
        for &s in &svs {
            if s > 1e-10 {
                rk += 1;
                if s < min_nz {
                    min_nz = s;
                }
            }
        }
        if rk == 0 {
            min_nz = 0.0;
        }
        (rk, b_len - rk, min_nz, max_sv)
    } else {
        let mut w_dense = Mat::<c64>::zeros(b_len, n_e);
        for (i, row) in h_re_bdry_rows.iter().enumerate() {
            for &(j_e, val) in row {
                w_dense[(i, j_e)] = val;
            }
        }
        let mut g_cut = Mat::<c64>::zeros(b_len, b_len);
        matmul(
            g_cut.as_mut(),
            Accum::Replace,
            w_dense.as_ref(),
            w_dense.adjoint(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        drop(w_dense);
        let _ = symmetrize_hermitian_c64(&mut g_cut);
        let evals = g_cut
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("G_cut EVD failed");
        drop(g_cut);
        let svs: Vec<f64> = evals.iter().map(|&l| l.max(0.0).sqrt()).collect();
        let max_sv = svs.iter().copied().fold(0.0f64, f64::max);
        let mut rk = 0usize;
        let mut min_nz = f64::INFINITY;
        for &s in &svs {
            if s > 1e-10 {
                rk += 1;
                if s < min_nz {
                    min_nz = s;
                }
            }
        }
        if rk == 0 {
            min_nz = 0.0;
        }
        (rk, b_len - rk, min_nz, max_sv)
    };

    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_e];
    let mut triplets: Vec<Triplet<u32, u32, c64>> = Vec::new();
    for i_e in 0..n_e {
        triplets.push(Triplet::new(
            i_e as u32,
            i_e as u32,
            c64::new(diag_e[i_e] - e0, -eta),
        ));
        let u = m + i_e;
        for &(v, w) in &graph.adj[u] {
            if v >= m {
                let j_e = v - m;
                h_ee_rows[i_e].push((j_e, w));
                triplets.push(Triplet::new(i_e as u32, j_e as u32, w));
            }
        }
    }

    let a_csc = SparseColMat::<u32, c64>::try_new_from_triplets(n_e, n_e, &triplets)
        .expect("Failed to assemble UHP sparse A_EE CSC matrix");
    drop(triplets);
    let lu = a_csc.sp_lu().expect("UHP sparse LU factorization failed");
    drop(a_csc);

    let mut sigma_uhp = Mat::<c64>::zeros(b_len, b_len);
    let mut res_frob_sq_total = 0.0f64;

    let compute_chunk_residual =
        |x_chunk: &Mat<c64>, rhs_chunk_m: &Mat<c64>, res_out: &mut Mat<c64>| -> f64 {
            let cols = x_chunk.ncols();
            let res_cols: Vec<(Vec<c64>, f64)> = (0..cols)
                .into_par_iter()
                .map(|c_loc| {
                    let mut r_col = vec![c64::new(0.0, 0.0); n_e];
                    let mut sq = 0.0f64;
                    for i_e in 0..n_e {
                        let x_ii = x_chunk[(i_e, c_loc)];
                        let z_diag = c64::new(diag_e[i_e] - e0, -eta);
                        let mut ax = z_diag * x_ii;
                        for &(j_e, w) in &h_ee_rows[i_e] {
                            ax += w * x_chunk[(j_e, c_loc)];
                        }
                        let diff = rhs_chunk_m[(i_e, c_loc)] - ax;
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

        let mut rhs_m = Mat::<c64>::zeros(n_e, cols);
        let mut chunk_rhs_sq = 0.0f64;
        for (c_loc, row_re) in h_re_bdry_rows[c0..c1].iter().enumerate() {
            for &(j_e, w_re) in row_re {
                let w_er = w_re.conj();
                rhs_m[(j_e, c_loc)] = w_er;
                chunk_rhs_sq += w_er.re * w_er.re + w_er.im * w_er.im;
            }
        }
        let chunk_rhs_norm = chunk_rhs_sq.sqrt().max(1.0);

        let mut x_chunk = rhs_m.clone();
        lu.solve_in_place(x_chunk.as_mut());

        let mut res_chunk = Mat::<c64>::zeros(n_e, cols);
        let mut chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_m, &mut res_chunk);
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
            chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_m, &mut res_chunk);
        }
        res_frob_sq_total += chunk_res_sq;
        drop(res_chunk);
        drop(rhs_m);

        let sigma_cols: Vec<Vec<c64>> = (0..cols)
            .into_par_iter()
            .map(|c_loc| {
                let mut col = vec![c64::new(0.0, 0.0); b_len];
                for (row_b, row_re) in h_re_bdry_rows.iter().enumerate() {
                    let mut acc = c64::new(0.0, 0.0);
                    for &(j_e, w_re) in row_re {
                        acc += w_re * x_chunk[(j_e, c_loc)];
                    }
                    col[row_b] = acc;
                }
                col
            })
            .collect();

        for (c_loc, col) in sigma_cols.into_iter().enumerate() {
            for (row_b, val) in col.into_iter().enumerate() {
                sigma_uhp[(row_b, c0 + c_loc)] = val;
            }
        }
    }
    drop(lu);
    drop(h_ee_rows);

    let solver_rel_residual = res_frob_sq_total.sqrt() / rhs_frob;
    assert!(
        solver_rel_residual < SPARSE_SCHUR_TOL,
        "UHP sparse Schur residual {solver_rel_residual:.3e} >= {SPARSE_SCHUR_TOL:.3e}"
    );

    let mut sigma_frob_sq = 0.0f64;
    let mut asym_sq = 0.0f64;
    for i in 0..b_len {
        let d = sigma_uhp[(i, i)];
        sigma_frob_sq += d.re * d.re + d.im * d.im;
        asym_sq += (2.0 * d.im) * (2.0 * d.im);
        for j in (i + 1)..b_len {
            let a = sigma_uhp[(i, j)];
            let b = sigma_uhp[(j, i)];
            sigma_frob_sq += (a.re * a.re + a.im * a.im) + (b.re * b.re + b.im * b.im);
            let diff = a - b.conj();
            asym_sq += 2.0 * (diff.re * diff.re + diff.im * diff.im);
        }
    }
    let sigma_rel_asym_frob = asym_sq.sqrt() / sigma_frob_sq.sqrt().max(1.0);
    if eta == 0.0 {
        assert!(
            sigma_rel_asym_frob < SPARSE_SCHUR_TOL,
            "At eta=0, Sigma asymmetry {sigma_rel_asym_frob:.3e} >= {SPARSE_SCHUR_TOL:.3e}"
        );
    }

    let sv_sigma = sigma_uhp
        .singular_values()
        .expect("Sigma_uhp SVD failed");
    let max_sv_sigma = sv_sigma.first().copied().unwrap_or(0.0);
    let mut rank_sigma_1e10 = 0usize;
    let mut rank_sigma_1e12 = 0usize;
    let mut min_nonzero_sv_sigma = f64::INFINITY;
    for &s in &sv_sigma {
        if s > 1e-10 {
            rank_sigma_1e10 += 1;
            if s < min_nonzero_sv_sigma {
                min_nonzero_sv_sigma = s;
            }
        }
        if s > 1e-12 {
            rank_sigma_1e12 += 1;
        }
    }
    if rank_sigma_1e10 == 0 {
        min_nonzero_sv_sigma = 0.0;
    }

    let eigs = sigma_uhp
        .eigenvalues()
        .expect("Sigma_uhp general complex EVD failed");
    let min_im_eig_sigma = eigs
        .iter()
        .map(|z| z.im)
        .fold(f64::INFINITY, f64::min);
    let max_im_eig_sigma = eigs
        .iter()
        .map(|z| z.im)
        .fold(f64::NEG_INFINITY, f64::max);
    if eta > 0.0 {
        assert!(
            min_im_eig_sigma >= -1e-11,
            "Expected Im(eig(Sigma_uhp)) >= 0 for eta > 0, got {min_im_eig_sigma:.3e}"
        );
    }

    let rep = UhpSchurRankResult {
        condition: graph.condition.clone(),
        m_interior: m,
        n_e,
        b_len,
        e0,
        eta,
        solver_rel_residual,
        rank_g_cut,
        null_g_cut,
        min_nonzero_sv_w,
        max_sv_w,
        rank_sigma_1e10,
        rank_sigma_1e12,
        null_sigma_1e10: b_len - rank_sigma_1e10,
        min_nonzero_sv_sigma,
        max_sv_sigma,
        sigma_rel_asym_frob,
        min_im_eig_sigma,
        max_im_eig_sigma,
    };
    (rep, sigma_uhp)
}

/// Convenience wrapper for standard `NtGraph` with zero diagonal inside `H_EE`.
pub fn compute_uhp_sparse_schur(
    graph: &NtGraph,
    e0: f64,
    eta: f64,
    rhs_chunk: usize,
) -> UhpSchurRankResult {
    let diag_e = vec![0.0f64; graph.n_total - graph.m_interior];
    let (rep, sigma) = compute_uhp_sparse_schur_with_diag_e(graph, &diag_e, e0, eta, rhs_chunk);
    drop(sigma);
    rep
}

/// Evaluate exact referee `1 x 4` indefinite exterior counterexample:
/// `H_EE = diag(-1, -1, 2, 2)`, `W = [1, 1, 1, i]`, `E_0 = 0.5`.
pub fn evaluate_referee_1x4_uhp_witness(eta: f64) -> (UhpSchurRankResult, Mat<c64>) {
    let m_interior = 1usize;
    let n_total = 5usize;
    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    add_hermitian_edge(&mut raw, 0, 1, c64::new(1.0, 0.0));
    add_hermitian_edge(&mut raw, 0, 2, c64::new(1.0, 0.0));
    add_hermitian_edge(&mut raw, 0, 3, c64::new(1.0, 0.0));
    add_hermitian_edge(&mut raw, 0, 4, c64::new(0.0, 1.0));
    let adj = canonicalize_and_verify_adj(raw);
    let mult_crossing_r = vec![true];
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);

    let graph = NtGraph {
        condition: "Referee_1x4_Indefinite_Witness".to_string(),
        primes: vec![2],
        n_total,
        m_interior,
        adj,
        exps: Vec::new(),
        telemetry: GraphTelemetry {
            condition: "Referee_1x4_Indefinite_Witness".to_string(),
            primes: vec![2],
            n_total,
            m_interior,
            x_m_bits: 1,
            x_m_ln: 0.0,
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime: Vec::new(),
            mean_ord_l1_jump: 0.0,
        },
    };
    let diag_e = [-1.0, -1.0, 2.0, 2.0];
    compute_uhp_sparse_schur_with_diag_e(&graph, &diag_e, COOPERON_E0, eta, 4)
}

// ============================================================================
// 4. Track 5A: Pole-Separated Cech-Hodge Scaling & Weyl Rank-1 Audit
// ============================================================================

/// Single row of Track 5A pole-approach Čech–Hodge scaling sweep.
#[derive(Clone, Debug, Serialize)]
pub struct Track5APolePointRow {
    pub condition: String,
    pub cover_name: String,
    pub m_interior: usize,
    pub idx0: usize,
    pub lambda_0: f64,
    pub delta_loc: f64,
    pub eps_ratio: f64,
    pub eps: f64,
    pub e_probe: f64,
    pub eta: f64,
    pub a0: f64,
    pub var_std_u0_patch: f64,
    pub cv_std_u0_patch: f64,
    pub coex2_rel_std: f64,
    pub coex2_rel_eig: f64,
    pub phi_norm2_std: f64,
    pub bianchi_norm2_std: f64,
    pub f_exact_std: f64,
    pub f_coexact_std: f64,
    pub phi_norm2_eig: f64,
    pub bianchi_norm2_eig: f64,
    pub f_exact_eig: f64,
    pub f_coexact_eig: f64,
}

/// Scaling summary across `POLE_EPS_RATIOS` for one `(condition, cover, M)`.
#[derive(Clone, Debug, Serialize)]
pub struct Track5APoleSweepSummary {
    pub condition: String,
    pub cover_name: String,
    pub m_interior: usize,
    pub lambda_0: f64,
    pub delta_loc: f64,
    pub var_std_u0_patch: f64,
    pub cv_std_u0_patch: f64,
    pub f_coexact_std_at_eps1: f64,
    pub f_coexact_std_at_min_eps: f64,
    pub f_coexact_eig_at_eps1: f64,
    pub f_coexact_eig_at_min_eps: f64,
    pub max_coex2_rel_eig: f64,
    pub slope_log_f_coex_eig_asymptotic: f64,
    pub r2_log_f_coex_eig_asymptotic: f64,
    pub slope_log_f_coex_eig_all8: f64,
    pub r2_log_f_coex_eig_all8: f64,
    pub rows: Vec<Track5APolePointRow>,
}

/// Evaluate exact pole-separated Čech–Hodge decomposition using `G = a_0 |u_0><u_0| + G_perp`
/// for both standard volume mean-balanced patches and eigenstate-balanced patches `P_t^(u_0)`.
pub fn eval_pole_separated_cech_sweep(
    condition: &str,
    cover_name: &str,
    evals: &[f64],
    vecs: MatRef<'_, c64>,
    patches: &[Vec<usize>],
    eps_ratios: &[f64],
) -> Track5APoleSweepSummary {
    let dim = evals.len();
    let k_patches = patches.len();
    assert_eq!(vecs.nrows(), dim);
    assert_eq!(vecs.ncols(), dim);
    assert!(dim >= 4 && !eps_ratios.is_empty());

    // Nearest eigenvalue to E_0 = 0.5 and local level spacing Delta_loc.
    let mut idx0 = 0usize;
    let mut best_dist = f64::INFINITY;
    for (j, &lam) in evals.iter().enumerate() {
        let d = (lam - COOPERON_E0).abs();
        if d < best_dist {
            best_dist = d;
            idx0 = j;
        }
    }
    let lambda_0 = evals[idx0];
    let delta_loc = if idx0 > 0 && idx0 + 1 < dim {
        0.5 * (evals[idx0 + 1] - evals[idx0 - 1])
    } else if idx0 + 1 < dim {
        evals[idx0 + 1] - evals[idx0]
    } else {
        evals[idx0] - evals[idx0 - 1]
    };
    assert!(delta_loc > 1e-12, "Degenerate local spacing at idx0={idx0}");

    let u0: Vec<c64> = (0..dim).map(|i| vecs[(i, idx0)]).collect();
    let u0_sq: Vec<f64> = u0.iter().map(|z| z.re * z.re + z.im * z.im).collect();
    let mut u0_mass = vec![0.0f64; k_patches];
    for (t, patch) in patches.iter().enumerate() {
        let mut s = 0.0f64;
        for &u in patch {
            s += u0_sq[u];
        }
        assert!(
            s > 1e-12,
            "Empty/nodal patch t={t} for pole eigenstate idx0={idx0} in {condition} M={dim}"
        );
        u0_mass[t] = s;
    }

    let s_ref_std = (patches.iter().map(|p| p.len()).sum::<usize>() as f64) / (k_patches as f64);
    let scale_std: Vec<f64> = patches
        .iter()
        .map(|p| s_ref_std / (p.len().max(1) as f64))
        .collect();

    let s_ref_u0 = u0_mass.iter().sum::<f64>() / (k_patches as f64);
    let scale_eig: Vec<f64> = u0_mass.iter().map(|&m_t| s_ref_u0 / m_t).collect();

    // Variance & CV of <u_0 | P_hat_t | u_0> under standard volume balancing.
    let std_u0: Vec<f64> = (0..k_patches).map(|t| scale_std[t] * u0_mass[t]).collect();
    let mu_std_u0 = std_u0.iter().sum::<f64>() / (k_patches as f64);
    let var_std_u0_patch = std_u0
        .iter()
        .map(|&v| (v - mu_std_u0).powi(2))
        .sum::<f64>()
        / ((k_patches - 1).max(1) as f64);
    let cv_std_u0_patch = var_std_u0_patch.sqrt() / mu_std_u0.abs().max(1e-30);

    // Precompute patch indicator vectors p_u0[t] = P_t u_0 (dense length dim per patch).
    let mut p_u0: Vec<Vec<c64>> = vec![vec![c64::new(0.0, 0.0); dim]; k_patches];
    for (t, patch) in patches.iter().enumerate() {
        for &u in patch {
            p_u0[t][u] = u0[u];
        }
    }

    let nerve = crate::part4_cech_hodge::hodge::SimplicialNerve::from_patches(dim, patches);
    let engine = HodgeEngine::new(nerve);
    let n2 = engine.nerve.s2.len();

    let mut rows = Vec::with_capacity(eps_ratios.len());
    let mut max_coex2_rel_eig = 0.0f64;

    for &eps_ratio in eps_ratios {
        let eps = eps_ratio * delta_loc;
        let e_probe = lambda_0 + eps;
        let eta = eps;
        let a0 = -1.0 / (2.0 * eps);

        // Build bounded G_perp = sum_{j != idx0} a_j |u_j><u_j|.
        let mut w_u = Mat::<c64>::zeros(dim, dim);
        let eta2 = eta * eta;
        for (j, &lam) in evals.iter().enumerate() {
            if j == idx0 {
                continue;
            }
            let d = lam - e_probe;
            let aj = d / (d * d + eta2);
            for i in 0..dim {
                let z = vecs[(i, j)];
                w_u[(i, j)] = c64::new(z.re * aj, z.im * aj);
            }
        }
        let mut g_perp = Mat::<c64>::zeros(dim, dim);
        matmul(
            g_perp.as_mut(),
            Accum::Replace,
            w_u.as_ref(),
            vecs.adjoint(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        drop(w_u);
        let _ = symmetrize_hermitian_c64(&mut g_perp);

        // Order-0 unweighted cochain phi_0 from G_perp directly.
        let phi0_raw = compute_cech_flux_direct_c64(&g_perp, patches, &engine.nerve.s2);

        // Compute v_t = G_perp (P_t u_0) in one GEMM: g_perp * P_U0.
        let mut pu0_mat = Mat::<c64>::zeros(dim, k_patches);
        for t in 0..k_patches {
            for i in 0..dim {
                pu0_mat[(i, t)] = p_u0[t][i];
            }
        }
        let mut v_mat = Mat::<c64>::zeros(dim, k_patches);
        matmul(
            v_mat.as_mut(),
            Accum::Replace,
            g_perp.as_ref(),
            pu0_mat.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        drop(pu0_mat);
        drop(g_perp);

        // r[t][s] = <P_t u_0 | G_perp | P_s u_0> = dot(p_u0[t], v_mat[:, s]).
        let mut r_ts = vec![vec![c64::new(0.0, 0.0); k_patches]; k_patches];
        for t in 0..k_patches {
            for s in 0..k_patches {
                let mut acc = c64::new(0.0, 0.0);
                for &u in &patches[t] {
                    acc += p_u0[t][u].conj() * v_mat[(u, s)];
                }
                r_ts[t][s] = acc;
            }
        }

        // s_tuv[t][u][v] = <v_t | P_u | v_v>.
        let mut s_tuv = vec![vec![vec![c64::new(0.0, 0.0); k_patches]; k_patches]; k_patches];
        for (u_patch, patch) in patches.iter().enumerate() {
            for t in 0..k_patches {
                for v in t..k_patches {
                    let mut acc = c64::new(0.0, 0.0);
                    for &node in patch {
                        acc += v_mat[(node, t)].conj() * v_mat[(node, v)];
                    }
                    s_tuv[t][u_patch][v] = acc;
                    if t != v {
                        s_tuv[v][u_patch][t] = acc.conj();
                    }
                }
            }
        }
        drop(v_mat);

        let mut phi2_raw = Vec::with_capacity(n2);
        let mut phi1_raw = Vec::with_capacity(n2);
        for &[a, b, c] in &engine.nerve.s2 {
            let p2 = (u0_mass[b] * r_ts[a][c] + u0_mass[a] * r_ts[c][b] + u0_mass[c] * r_ts[b][a]).im;
            let p1 = (s_tuv[c][b][a] + s_tuv[b][a][c] + s_tuv[a][c][b]).im;
            phi2_raw.push(p2);
            phi1_raw.push(p1);
        }

        let eval_scaled = |sc: &[f64]| -> (f64, f64, f64, f64, f64) {
            let mut p2 = vec![0.0f64; n2];
            let mut p1 = vec![0.0f64; n2];
            let mut p0 = vec![0.0f64; n2];
            for (idx, &[a, b, c]) in engine.nerve.s2.iter().enumerate() {
                let s3 = sc[a] * sc[b] * sc[c];
                p2[idx] = s3 * phi2_raw[idx];
                p1[idx] = s3 * phi1_raw[idx];
                p0[idx] = s3 * phi0_raw[idx];
            }
            let hv2 = engine.decompose(&p2);
            let hv1 = engine.decompose(&p1);
            let hv0 = engine.decompose(&p0);
            let coex2_rel = hv2.report.coexact_norm2 / hv2.report.phi_norm2.max(1e-30);

            let a02 = a0 * a0;
            let mut phi_tot = vec![0.0f64; n2];
            let mut ex_tot = vec![0.0f64; n2];
            let mut co_tot = vec![0.0f64; n2];
            for i in 0..n2 {
                phi_tot[i] = a02 * p2[i] + a0 * p1[i] + p0[i];
                ex_tot[i] =
                    a02 * hv2.phi_exact[i] + a0 * hv1.phi_exact[i] + hv0.phi_exact[i];
                co_tot[i] =
                    a02 * hv2.phi_coexact[i] + a0 * hv1.phi_coexact[i] + hv0.phi_coexact[i];
            }
            let phi_sq: f64 = phi_tot.iter().map(|&x| x * x).sum();
            let ex_sq: f64 = ex_tot.iter().map(|&x| x * x).sum();
            let co_sq: f64 = co_tot.iter().map(|&x| x * x).sum();
            let d2_phi = engine.apply_d2(&phi_tot);
            let bianchi_norm2 = d2_phi.iter().map(|&x| x * x).sum::<f64>().sqrt();
            let phi_norm2 = phi_sq.sqrt();
            let f_exact = if phi_sq > 0.0 { ex_sq / phi_sq } else { 0.0 };
            let f_coexact = if phi_sq > 0.0 { co_sq / phi_sq } else { 0.0 };
            (phi_norm2, bianchi_norm2, f_exact, f_coexact, coex2_rel)
        };

        let (phi_norm2_std, bianchi_norm2_std, f_exact_std, f_coexact_std, coex2_rel_std) =
            eval_scaled(&scale_std);
        let (phi_norm2_eig, bianchi_norm2_eig, f_exact_eig, f_coexact_eig, coex2_rel_eig) =
            eval_scaled(&scale_eig);
        if coex2_rel_eig > max_coex2_rel_eig {
            max_coex2_rel_eig = coex2_rel_eig;
        }

        rows.push(Track5APolePointRow {
            condition: condition.to_string(),
            cover_name: cover_name.to_string(),
            m_interior: dim,
            idx0,
            lambda_0,
            delta_loc,
            eps_ratio,
            eps,
            e_probe,
            eta,
            a0,
            var_std_u0_patch,
            cv_std_u0_patch,
            coex2_rel_std,
            coex2_rel_eig,
            phi_norm2_std,
            bianchi_norm2_std,
            f_exact_std,
            f_coexact_std,
            phi_norm2_eig,
            bianchi_norm2_eig,
            f_exact_eig,
            f_coexact_eig,
        });
    }

    let xs_all: Vec<f64> = rows.iter().map(|r| r.eps_ratio.ln()).collect();
    let ys_all: Vec<f64> = rows
        .iter()
        .map(|r| r.f_coexact_eig.max(1e-30).ln())
        .collect();
    let (slope_all8, _, r2_all8) = ols_linear_fit(&xs_all, &ys_all);

    let xs_asymp: Vec<f64> = rows
        .iter()
        .filter(|r| r.eps_ratio <= 0.100001)
        .map(|r| r.eps_ratio.ln())
        .collect();
    let ys_asymp: Vec<f64> = rows
        .iter()
        .filter(|r| r.eps_ratio <= 0.100001)
        .map(|r| r.f_coexact_eig.max(1e-30).ln())
        .collect();
    let (slope_asymp, _, r2_asymp) = ols_linear_fit(&xs_asymp, &ys_asymp);

    Track5APoleSweepSummary {
        condition: condition.to_string(),
        cover_name: cover_name.to_string(),
        m_interior: dim,
        lambda_0,
        delta_loc,
        var_std_u0_patch,
        cv_std_u0_patch,
        f_coexact_std_at_eps1: rows.first().unwrap().f_coexact_std,
        f_coexact_std_at_min_eps: rows.last().unwrap().f_coexact_std,
        f_coexact_eig_at_eps1: rows.first().unwrap().f_coexact_eig,
        f_coexact_eig_at_min_eps: rows.last().unwrap().f_coexact_eig,
        max_coex2_rel_eig,
        slope_log_f_coex_eig_asymptotic: slope_asymp,
        r2_log_f_coex_eig_asymptotic: r2_asymp,
        slope_log_f_coex_eig_all8: slope_all8,
        r2_log_f_coex_eig_all8: r2_all8,
        rows,
    }
}

/// Weyl Rank-1 Interlacing Audit row (`H_eff + gamma |v_unif><v_unif|` at fixed `(E_0 = 0.5, eta = 0.125)`).
#[derive(Clone, Debug, Serialize)]
pub struct Track5AWeylAuditRow {
    pub condition: String,
    pub cover_name: String,
    pub m_interior: usize,
    pub gamma: f64,
    pub lambda_max: f64,
    pub closest_idx_05: usize,
    pub closest_lam_05: f64,
    pub mean_r_full: f64,
    pub se_r_full: f64,
    pub mean_r_loc50: f64,
    pub se_r_loc50: f64,
    pub w10_core: Option<f64>,
    pub w10_core_se: Option<f64>,
    pub cech_phi_norm2: f64,
    pub cech_bianchi_norm2: f64,
    pub cech_f_exact: f64,
    pub cech_f_coexact: f64,
}

/// Run the Track 5A Weyl Rank-1 interlacing perturbation ladder over `gammas` on `H_eff`.
pub fn run_track5a_weyl_audit(
    condition: &str,
    cover_name: &str,
    h_eff: MatRef<'_, c64>,
    patches: &[Vec<usize>],
    gammas: &[f64],
) -> Vec<Track5AWeylAuditRow> {
    let dim = h_eff.nrows();
    assert_eq!(dim, h_eff.ncols());
    assert!(dim >= 50);

    let k_patches = patches.len();
    let s_ref = (patches.iter().map(|p| p.len()).sum::<usize>() as f64) / (k_patches as f64);
    let scale_std: Vec<f64> = patches
        .iter()
        .map(|p| s_ref / (p.len().max(1) as f64))
        .collect();
    let nerve = crate::part4_cech_hodge::hodge::SimplicialNerve::from_patches(dim, patches);
    let engine = HodgeEngine::new(nerve);

    let rank1_entry = 1.0 / (dim as f64);
    let mut rows = Vec::with_capacity(gammas.len());

    for &gamma in gammas {
        let mut h_gam = Mat::<c64>::zeros(dim, dim);
        let shift = gamma * rank1_entry;
        for j in 0..dim {
            for i in 0..dim {
                let mut z = h_eff[(i, j)];
                z.re += shift;
                h_gam[(i, j)] = z;
            }
        }
        let _ = symmetrize_hermitian_c64(&mut h_gam);

        let evd = consume_and_sort_evd(h_gam, false);
        let (evals, vecs) = match &evd {
            EigenDecomposition::Complex { evals, vecs, .. } => (evals, vecs.as_ref()),
            EigenDecomposition::Real { .. } => unreachable!(),
        };

        let lambda_max = *evals.last().unwrap();
        let (gap_filt, _) = compute_gap_ratio_stats(evals, true);
        let core = compute_core_long_range(evals);

        let mut idx0 = 0usize;
        let mut best_d = f64::INFINITY;
        for (j, &lam) in evals.iter().enumerate() {
            let d = (lam - COOPERON_E0).abs();
            if d < best_d {
                best_d = d;
                idx0 = j;
            }
        }
        let closest_lam_05 = evals[idx0];
        let lo = idx0.saturating_sub(25).min(dim - 50);
        let hi = lo + 50;
        let (mean_r_loc50, se_r_loc50) = compute_subband_gap_ratio_stats(&evals[lo..hi]);

        let g_pv = crate::nt_carry::cooperon::reconstruct_pv_resolvent(
            evals,
            vecs,
            COOPERON_E0,
            COOPERON_ETA,
        );
        let phi_raw = compute_cech_flux_direct_c64(&g_pv, patches, &engine.nerve.s2);
        drop(g_pv);
        let mut phi_std = Vec::with_capacity(engine.nerve.s2.len());
        for (idx, &[a, b, c]) in engine.nerve.s2.iter().enumerate() {
            phi_std.push(scale_std[a] * scale_std[b] * scale_std[c] * phi_raw[idx]);
        }
        let hv = engine.decompose(&phi_std);
        drop(evd);

        rows.push(Track5AWeylAuditRow {
            condition: condition.to_string(),
            cover_name: cover_name.to_string(),
            m_interior: dim,
            gamma,
            lambda_max,
            closest_idx_05: idx0,
            closest_lam_05,
            mean_r_full: gap_filt.mean_r,
            se_r_full: gap_filt.se_jack,
            mean_r_loc50,
            se_r_loc50,
            w10_core: core.w10_theta_core,
            w10_core_se: core.w10_theta_core_se,
            cech_phi_norm2: hv.report.phi_norm2,
            cech_bianchi_norm2: hv.report.bianchi_norm2,
            cech_f_exact: hv.report.f_exact,
            cech_f_coexact: hv.report.f_coexact,
        });
    }
    rows
}

// ============================================================================
// 5. Track 5B: Green-Kubo MSD & Connected Hann-Windowed SFF
// ============================================================================

/// Exact deterministic log-height observable `X_norm` on interior `R_M`.
/// NOTE: On `B1_Beurling2D_Ord`, `graph.primes = [1, 2]` are dummy axis labels, so log-height
/// equals linear generator degree sum `v_0 + v_1` (`ln(1)` would vanish!).
pub fn extract_log_heights(graph: &NtGraph) -> Vec<f64> {
    let m = graph.m_interior;
    assert!(
        graph.exps.len() >= m,
        "Expected exponent vectors for log-height extraction in {}",
        graph.condition
    );
    let raw: Vec<f64> = if graph.condition == "B1_Beurling2D_Ord" {
        (0..m)
            .map(|u| graph.exps[u].iter().map(|&v| v as f64).sum::<f64>())
            .collect()
    } else {
        let ln_p: Vec<f64> = graph.primes.iter().map(|&p| (p as f64).ln()).collect();
        (0..m)
            .map(|u| {
                graph.exps[u]
                    .iter()
                    .zip(ln_p.iter())
                    .map(|(&v, &lp)| (v as f64) * lp)
                    .sum::<f64>()
            })
            .collect()
    };
    normalize_real_obs(&raw)
}

/// Complete Green–Kubo velocity autocorrelation and finite-step MSD diffusion summary.
#[derive(Clone, Debug, Serialize)]
pub struct KuboMsdReport {
    pub dim: usize,
    pub max_gk_sum_rule_err: f64,
    pub cj_0: f64,
    pub cj_1: f64,
    pub cj_2: f64,
    pub cj_norm: Vec<f64>,
    pub msd_1: f64,
    pub msd_5: f64,
    pub msd_15: f64,
    pub msd_25: f64,
    pub d_eff: Vec<f64>,
    pub d_eff_1: f64,
    pub d_eff_15: f64,
    pub d_eff_25: f64,
    pub overshoot_ratio_1_15: f64,
    pub backscatter_cum_1_14: f64,
    pub backscatter_cum_1_24: f64,
    pub min_cj_norm: f64,
}

/// Fast exact eigenbasis Green–Kubo `C_J(m)` (`m = 0..=24`) and `MSD_X(N)` (`N = 1..=25`) with
/// live sum-rule assertion `|MSD_X(N) - (N C_J(0) + 2 sum_{m=1}^{N-1} (N-m) C_J(m))| < 1e-11`.
pub fn compute_kubo_from_evd(evd: &EigenDecomposition, x_norm: &[f64]) -> KuboMsdReport {
    let dim = evd.dim();
    assert_eq!(x_norm.len(), dim);
    let phis = evd.phis();
    let o_eig = project_real_diag_to_eig(evd, x_norm);
    let inv_m = 1.0 / (dim as f64);

    let max_m = 24usize;
    let max_n = 25usize;

    let (cj_sum, msd_sum) = (0..dim)
        .into_par_iter()
        .map(|a| {
            let mut local_cj = [0.0f64; 25];
            let mut local_msd = [0.0f64; 26];
            let phi_a = phis[a];
            for b in (a + 1)..dim {
                let dphi = phis[b] - phi_a;
                let x_ab_sq = o_eig.abs_sq(a, b);
                if x_ab_sq <= 1e-35 {
                    continue;
                }
                let s1 = (0.5 * dphi).sin();
                let j_sq = 4.0 * s1 * s1 * x_ab_sq;

                // Chebyshev recurrence for cos(m * dphi), m = 0..=24:
                let c_step = dphi.cos();
                let mut c_prev = 1.0f64;
                let mut c_cur = c_step;
                local_cj[0] += j_sq;
                local_cj[1] += c_cur * j_sq;
                for m in 2..=max_m {
                    let c_next = 2.0 * c_step * c_cur - c_prev;
                    local_cj[m] += c_next * j_sq;
                    c_prev = c_cur;
                    c_cur = c_next;
                }

                for n in 1..=max_n {
                    let sn = (0.5 * (n as f64) * dphi).sin();
                    local_msd[n] += 4.0 * sn * sn * x_ab_sq;
                }
            }
            (local_cj, local_msd)
        })
        .reduce(
            || ([0.0f64; 25], [0.0f64; 26]),
            |mut acc, item| {
                for m in 0..=max_m {
                    acc.0[m] += item.0[m];
                }
                for n in 1..=max_n {
                    acc.1[n] += item.1[n];
                }
                acc
            },
        );
    drop(o_eig);

    let factor = 2.0 * inv_m;
    let cj: Vec<f64> = cj_sum.iter().map(|&v| factor * v).collect();
    let msd: Vec<f64> = msd_sum.iter().map(|&v| factor * v).collect();

    let mut max_gk_sum_rule_err = 0.0f64;
    for n in 1..=max_n {
        let mut gk = (n as f64) * cj[0];
        for m in 1..n {
            gk += 2.0 * ((n - m) as f64) * cj[m];
        }
        let err = (msd[n] - gk).abs();
        if err > max_gk_sum_rule_err {
            max_gk_sum_rule_err = err;
        }
    }
    assert!(
        max_gk_sum_rule_err < 1e-11,
        "Live Green-Kubo sum rule error {max_gk_sum_rule_err:.3e} >= 1e-11"
    );

    let d_eff: Vec<f64> = (1..=max_n).map(|n| msd[n] / (n as f64)).collect();
    let cj0 = cj[0].max(1e-30);
    let cj_norm: Vec<f64> = cj.iter().map(|&v| v / cj0).collect();
    let backscatter_cum_1_14: f64 = cj_norm[1..=14].iter().sum();
    let backscatter_cum_1_24: f64 = cj_norm[1..=24].iter().sum();
    let min_cj_norm = cj_norm.iter().copied().fold(f64::INFINITY, f64::min);
    let overshoot_ratio_1_15 = d_eff[0] / d_eff[14].max(1e-30);

    KuboMsdReport {
        dim,
        max_gk_sum_rule_err,
        cj_0: cj[0],
        cj_1: cj[1],
        cj_2: cj[2],
        cj_norm,
        msd_1: msd[1],
        msd_5: msd[5],
        msd_15: msd[15],
        msd_25: msd[25],
        d_eff_1: d_eff[0],
        d_eff_15: d_eff[14],
        d_eff_25: d_eff[24],
        d_eff,
        overshoot_ratio_1_15,
        backscatter_cum_1_14,
        backscatter_cum_1_24,
        min_cj_norm,
    }
}

/// Exact connected Hann-windowed SFF + `[25%, 75%]` core `W_theta(1..=12)` report.
#[derive(Clone, Debug, Serialize)]
pub struct CoreSffAndWReport {
    pub k_core: usize,
    pub unfolding_monotonic: bool,
    pub n_non_monotonic_steps: usize,
    pub unfolding_max_abs_dev: f64,
    pub w_core_1_12: Vec<f64>,
    pub w_core_se_1_12: Vec<f64>,
    pub w10_core: Option<f64>,
    pub w10_core_se: Option<f64>,
    pub slope_w_core: Option<f64>,
    pub slope_w_core_se: Option<f64>,
    pub tau_mid_40: Vec<f64>,
    pub k_conn_40: Vec<f64>,
    pub k_gue_40: Vec<f64>,
    pub k_goe_40: Vec<f64>,
    pub mean_k_b1_5: f64,
    pub short_deficit_gue_b1_5: f64,
    pub short_deficit_goe_b1_5: f64,
    pub ramp_ratio_gue_b2_10: f64,
    pub ramp_ratio_goe_b2_10: f64,
    pub plateau_mean_b25_40: f64,
}

#[inline]
pub fn rmt_k_gue(tau: f64) -> f64 {
    tau.abs().min(1.0)
}

#[inline]
pub fn rmt_k_goe(tau: f64) -> f64 {
    let t = tau.abs();
    if t <= 0.0 {
        0.0
    } else if t <= 1.0 {
        2.0 * t - t * (1.0 + 2.0 * t).ln()
    } else {
        2.0 - t * ((2.0 * t + 1.0) / (2.0 * t - 1.0)).ln()
    }
}

/// Compute `[25%, 75%]` core `W_theta(k)` (`k = 1..=12`) + degree-3 rank-unfolded connected Hann SFF
/// over 40 Heisenberg bins on `(0, 2.0]` (32 sub-points per bin).
pub fn compute_core_sff_and_w(sorted_evals: &[f64]) -> CoreSffAndWReport {
    let core_lr = compute_core_long_range(sorted_evals);
    let (_, _, _, k_core, core) = extract_core_eigenvalues(sorted_evals);
    assert!(k_core >= 48, "Need k_core >= 48 for W(1..12) and SFF, got {k_core}");

    let mut w_core_1_12 = Vec::with_capacity(12);
    let mut w_core_se_1_12 = Vec::with_capacity(12);
    for k in 1..=12 {
        let (w_opt, se_opt) = compute_core_wk(sorted_evals, k);
        w_core_1_12.push(w_opt.unwrap_or(f64::NAN));
        w_core_se_1_12.push(se_opt.unwrap_or(f64::NAN));
    }

    // Degree-3 polynomial rank unfolding of theta = 2 * atan(core).
    let theta: Vec<f64> = core.iter().map(|&lam| 2.0 * lam.atan()).collect();
    const DEG: usize = 3;
    const NCOLS: usize = DEG + 1;
    let mid = 0.5 * (theta[0] + theta[k_core - 1]);
    let half_span = 0.5 * (theta[k_core - 1] - theta[0]);
    assert!(half_span > 0.0, "Zero-span core spectrum");

    let mut design = Mat::<f64>::zeros(k_core, NCOLS);
    let mut y_stair = Mat::<f64>::zeros(k_core, 1);
    for j in 0..k_core {
        let t = (theta[j] - mid) / half_span;
        let mut p = 1.0f64;
        for deg in 0..NCOLS {
            design[(j, deg)] = p;
            p *= t;
        }
        y_stair[(j, 0)] = j as f64;
    }
    let coeffs_mat = faer::linalg::solvers::SolveLstsq::solve_lstsq(&design.qr(), &y_stair);
    let mut coeffs = [0.0f64; NCOLS];
    for deg in 0..NCOLS {
        coeffs[deg] = coeffs_mat[(deg, 0)];
    }

    let mut u_unf = Vec::with_capacity(k_core);
    let mut unfolding_max_abs_dev = 0.0f64;
    for j in 0..k_core {
        let t = (theta[j] - mid) / half_span;
        let mut val = coeffs[DEG];
        for deg in (0..DEG).rev() {
            val = val * t + coeffs[deg];
        }
        unfolding_max_abs_dev = unfolding_max_abs_dev.max((val - (j as f64)).abs());
        u_unf.push(val);
    }
    let n_non_monotonic_steps = u_unf.windows(2).filter(|w| w[0] > w[1]).count();
    let unfolding_monotonic = n_non_monotonic_steps == 0;

    let hann: Vec<f64> = (0..k_core)
        .map(|j| 0.5 * (1.0 - (2.0 * PI * ((j as f64) + 0.5) / (k_core as f64)).cos()))
        .collect();
    let norm_w2: f64 = hann.iter().map(|&w| w * w).sum();
    assert!(norm_w2 > 0.0);

    let n_bins = 40usize;
    let d_tau = 2.0 / (n_bins as f64); // 0.05
    let n_sub = 32usize;

    let bin_results: Vec<(f64, f64, f64, f64)> = (0..n_bins)
        .into_par_iter()
        .map(|b| {
            let tau0 = (b as f64) * d_tau;
            let tau_mid = tau0 + 0.5 * d_tau;
            let mut sum_k = 0.0f64;
            let mut sum_gue = 0.0f64;
            let mut sum_goe = 0.0f64;
            for sub in 0..n_sub {
                let tau = tau0 + (((sub as f64) + 0.5) / (n_sub as f64)) * d_tau;
                let omega = 2.0 * PI * tau;
                let mut re = 0.0f64;
                let mut im = 0.0f64;
                for j in 0..k_core {
                    let ang_u = -omega * u_unf[j];
                    let ang_0 = -omega * (j as f64);
                    let wj = hann[j];
                    re += wj * (ang_u.cos() - ang_0.cos());
                    im += wj * (ang_u.sin() - ang_0.sin());
                }
                sum_k += (re * re + im * im) / norm_w2;
                sum_gue += rmt_k_gue(tau);
                sum_goe += rmt_k_goe(tau);
            }
            let nf = n_sub as f64;
            (tau_mid, sum_k / nf, sum_gue / nf, sum_goe / nf)
        })
        .collect();

    let mut tau_mid_40 = Vec::with_capacity(n_bins);
    let mut k_conn_40 = Vec::with_capacity(n_bins);
    let mut k_gue_40 = Vec::with_capacity(n_bins);
    let mut k_goe_40 = Vec::with_capacity(n_bins);
    for (tm, kc, kgue, kgoe) in bin_results {
        tau_mid_40.push(tm);
        k_conn_40.push(kc);
        k_gue_40.push(kgue);
        k_goe_40.push(kgoe);
    }

    let mean_k_b1_5 = k_conn_40[0..5].iter().sum::<f64>() / 5.0;
    let short_deficit_gue_b1_5: f64 = (0..5).map(|b| k_gue_40[b] - k_conn_40[b]).sum();
    let short_deficit_goe_b1_5: f64 = (0..5).map(|b| k_goe_40[b] - k_conn_40[b]).sum();
    let ramp_ratio_gue_b2_10 =
        k_conn_40[1..10].iter().sum::<f64>() / k_gue_40[1..10].iter().sum::<f64>();
    let ramp_ratio_goe_b2_10 =
        k_conn_40[1..10].iter().sum::<f64>() / k_goe_40[1..10].iter().sum::<f64>();
    let plateau_mean_b25_40 = k_conn_40[24..40].iter().sum::<f64>() / 16.0;

    CoreSffAndWReport {
        k_core,
        unfolding_monotonic,
        n_non_monotonic_steps,
        unfolding_max_abs_dev,
        w_core_1_12,
        w_core_se_1_12,
        w10_core: core_lr.w10_theta_core,
        w10_core_se: core_lr.w10_theta_core_se,
        slope_w_core: core_lr.slope_w_core,
        slope_w_core_se: core_lr.slope_w_core_se,
        tau_mid_40,
        k_conn_40,
        k_gue_40,
        k_goe_40,
        mean_k_b1_5,
        short_deficit_gue_b1_5,
        short_deficit_goe_b1_5,
        ramp_ratio_gue_b2_10,
        ramp_ratio_goe_b2_10,
        plateau_mean_b25_40,
    }
}

/// Complete Track 5B spectral + Green–Kubo + connected Hann SFF bundle for one graph.
#[derive(Clone, Debug, Serialize)]
pub struct Track5BBundle {
    pub condition: String,
    pub m_interior: usize,
    pub n_total: usize,
    pub is_real: bool,
    pub schur_rel_residual: f64,
    pub evd_rel_residual: f64,
    pub evd_ortho_err: f64,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub degen_frac_filtered: f64,
    pub mean_r: f64,
    pub se_r: f64,
    pub z_poi: Option<f64>,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
    pub i2_tilde_mean: f64,
    pub i2_tilde_se: f64,
    pub rho_comm_by_prime: Vec<(u32, f64)>,
    pub kubo: KuboMsdReport,
    pub core_sff: CoreSffAndWReport,
}

/// Evaluate all Track 5B spectral, Green–Kubo MSD, and connected SFF diagnostics for a prebuilt `NtGraph`,
/// consuming `graph` promptly so peak RSS stays bounded well below 600 MB.
pub fn evaluate_track5b_graph(graph: NtGraph, is_real: bool) -> Track5BBundle {
    let condition = graph.condition.clone();
    let m_interior = graph.m_interior;
    let n_total = graph.n_total;
    let rho_comm_by_prime = graph.telemetry.rho_comm_by_prime.clone();
    let x_norm = extract_log_heights(&graph);

    let schur = crate::nt_carry::sparse_schur::compute_sparse_schur_with_chunk(
        &graph,
        COOPERON_E0,
        true,
        32,
    );
    drop(graph);
    let solver_rel_residual = schur.solver_rel_residual;
    let sigma_dr = schur.sigma_dr;
    drop(sigma_dr);
    let h_eff = schur.h_eff.expect("h_eff requested");

    let evd = consume_and_sort_evd(h_eff, is_real);
    let evals = evd.evals();
    let (gap_filt, _) = compute_gap_ratio_stats(evals, true);
    let (i2_tilde_mean, i2_tilde_se) = compute_i2_stats_from_evd(&evd);
    let core_sff = compute_core_sff_and_w(evals);
    let kubo = compute_kubo_from_evd(&evd, &x_norm);
    let evd_rel_residual = evd.recon_res();
    let evd_ortho_err = evd.ortho_err();
    drop(evd);

    Track5BBundle {
        condition,
        m_interior,
        n_total,
        is_real,
        schur_rel_residual: solver_rel_residual,
        evd_rel_residual,
        evd_ortho_err,
        d_active: gap_filt.d_active,
        null_kernel_count: gap_filt.null_kernel_count,
        degen_frac_filtered: gap_filt.degeneracy_fraction,
        mean_r: gap_filt.mean_r,
        se_r: gap_filt.se_jack,
        z_poi: gap_filt.z_poi,
        z_goe: gap_filt.z_goe,
        z_gue: gap_filt.z_gue,
        i2_tilde_mean,
        i2_tilde_se,
        rho_comm_by_prime,
        kubo,
        core_sff,
    }
}

// ============================================================================
// 6. Track 5C-2: Bass-Ihara K_{Ihara, eff}(2/5) Spectral & Equidistribution
// ============================================================================

/// Evaluate Track 6B-2 15-modulus ETH + Cauchy LDOS metrics from an existing Hermitian `EVD`
/// at explicit probe `(e0_ldos, eta_ldos)` (for `K_{Ihara, eff}(2/5)` at `e0_ldos = 0.0, eta = 0.125`).
pub fn evaluate_track6b2_from_evd(
    weight_scheme: &str,
    m_interior: usize,
    evd: &EigenDecomposition,
    e0_ldos: f64,
    eta_ldos: f64,
) -> Vec<Track6B2EquidistRow> {
    let n_total = 2 * m_interior;
    let (evals, phis, vecs) = match evd {
        EigenDecomposition::Complex {
            evals, phis, vecs, ..
        } => (evals, phis, vecs.as_ref()),
        EigenDecomposition::Real { .. } => unreachable!("Expected complex Hermitian EVD for Track 5C-2"),
    };

    let eta2 = eta_ldos * eta_ldos;
    let ldos_weights: Vec<f64> = evals
        .iter()
        .map(|&lam| {
            let d = lam - e0_ldos;
            (eta_ldos / PI) / (d * d + eta2)
        })
        .collect();
    let ldos: Vec<f64> = (0..m_interior)
        .into_par_iter()
        .map(|u| {
            let mut acc = 0.0f64;
            for j in 0..m_interior {
                let z = vecs[(u, j)];
                acc += (z.re * z.re + z.im * z.im) * ldos_weights[j];
            }
            acc
        })
        .collect();

    let ldos_all_mean = ldos.iter().sum::<f64>() / (m_interior as f64);
    let ldos_all_var = ldos
        .iter()
        .map(|&v| (v - ldos_all_mean).powi(2))
        .sum::<f64>()
        / ((m_interior - 1) as f64);
    let sqrt_2m = (n_total as f64).sqrt();

    let mut rows = Vec::with_capacity(TRACK6B2_MODULI.len());
    for &q in &TRACK6B2_MODULI {
        let mut by_res: Vec<Vec<usize>> = vec![Vec::new(); q];
        for u in 0..m_interior {
            by_res[(u + 1) % q].push(u);
        }
        let coprime_res: Vec<usize> = (1..q).filter(|&a| gcd_usize(a, q) == 1).collect();
        let phi_q = coprime_res.len();
        assert!(phi_q >= 2);

        let mut f_vals = Vec::with_capacity(phi_q);
        let mut s_vals = Vec::with_capacity(phi_q);
        let mut res_ldos_means = Vec::with_capacity(phi_q);
        let mut f_eth_a1 = 0.0f64;
        let mut sigma_eth_a1 = 0.0f64;
        let mut f_eth_qm1 = 0.0f64;
        let mut interior_f = Vec::new();
        let mut pm1_ldos = Vec::new();
        let mut interior_ldos = Vec::new();

        for &a in &coprime_res {
            let sub = &by_res[a];
            let stats = evaluate_residue_band_eth_fast(vecs, phis, sub);
            f_vals.push(stats.f_eth);
            s_vals.push(stats.sigma_eth_025);

            let mean_l = sub.iter().map(|&u| ldos[u]).sum::<f64>() / (sub.len() as f64);
            res_ldos_means.push(mean_l);

            if a == 1 {
                f_eth_a1 = stats.f_eth;
                sigma_eth_a1 = stats.sigma_eth_025;
                pm1_ldos.push(mean_l);
            } else if a == q - 1 {
                f_eth_qm1 = stats.f_eth;
                pm1_ldos.push(mean_l);
            } else {
                interior_f.push(stats.f_eth);
                interior_ldos.push(mean_l);
            }
        }

        let mean_and_se = |xs: &[f64]| -> (f64, f64) {
            let nf = xs.len() as f64;
            let mu = xs.iter().sum::<f64>() / nf;
            let var = xs.iter().map(|&x| (x - mu).powi(2)).sum::<f64>() / ((xs.len() - 1) as f64);
            (mu, (var / nf).sqrt())
        };
        let (f_eth_mean, f_eth_se) = mean_and_se(&f_vals);
        let (sigma_eth_mean, sigma_eth_se) = mean_and_se(&s_vals);

        let mu_res_ldos = res_ldos_means.iter().sum::<f64>() / (phi_q as f64);
        let var_res_ldos = res_ldos_means
            .iter()
            .map(|&v| (v - mu_res_ldos).powi(2))
            .sum::<f64>()
            / ((phi_q - 1) as f64);
        let null_var_ldos = ldos_all_var / ((m_interior as f64) / (q as f64));
        let r_fg_ldos = if null_var_ldos > 1e-30 {
            var_res_ldos / null_var_ldos
        } else {
            0.0
        };

        let ldos_pm1_mean = pm1_ldos.iter().sum::<f64>() / (pm1_ldos.len() as f64);
        let ldos_interior_mean = (!interior_ldos.is_empty())
            .then(|| interior_ldos.iter().sum::<f64>() / (interior_ldos.len() as f64));
        let f_eth_interior_mean = (!interior_f.is_empty())
            .then(|| interior_f.iter().sum::<f64>() / (interior_f.len() as f64));
        let pm1_excess_norm = ldos_interior_mean.map(|int_mu| {
            let sd = null_var_ldos.max(1e-30).sqrt();
            (ldos_pm1_mean - int_mu) / sd
        });

        rows.push(Track6B2EquidistRow {
            weight_scheme: weight_scheme.to_string(),
            m_interior,
            n_total,
            q,
            phi_q,
            q_le_sqrt_2m: (q as f64) <= sqrt_2m,
            f_eth_mean,
            f_eth_se,
            sigma_eth_mean,
            sigma_eth_se,
            f_eth_a1,
            sigma_eth_a1,
            f_eth_qm1,
            f_eth_interior_mean,
            r_fg_ldos,
            ldos_all_mean,
            ldos_all_var,
            ldos_pm1_mean,
            ldos_interior_mean,
            pm1_excess_norm,
        });
    }
    rows
}

/// Summary row for Track 5C-2 `K_{Ihara, eff}(2/5)` spectral + ETH evaluation.
#[derive(Clone, Debug, Serialize)]
pub struct Track5C2IharaSpecRow {
    pub weight_scheme: String,
    pub m_interior: usize,
    pub n_total: usize,
    pub n_boundary_r: usize,
    pub schur_rel_residual: f64,
    pub sigma_rel_asym_frob: f64,
    pub evd_rel_residual: f64,
    pub evd_ortho_err: f64,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub degen_frac_filtered: f64,
    pub mean_r: f64,
    pub se_r: f64,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
    pub w10_core: Option<f64>,
    pub w10_core_se: Option<f64>,
    pub slope_w_core: Option<f64>,
    pub slope_w_core_se: Option<f64>,
    pub i2_tilde_mean: f64,
    pub i2_tilde_se: f64,
    pub eth_r4_off: Option<f64>,
    pub eth_sigma_025: Option<f64>,
    pub eth_sigma_025_se: Option<f64>,
    pub q5_r_fg: f64,
    pub q5_pm1_z: Option<f64>,
    pub q5_f_eth: f64,
    pub q5_sigma_eth: f64,
}

/// Run Track 5C-2 on `F_Eratosthenes_SqrtN` at `M` under `char_spec` (`K_{Ihara, eff}(2/5)`).
pub fn evaluate_track5c2_ihara(
    char_spec: CharSpec,
    m_interior: usize,
) -> (Track5C2IharaSpecRow, Vec<Track6B2EquidistRow>) {
    let n_total = 2 * m_interior;
    let graph = crate::nt_carry::cooperon::build_character_cut_graph(
        m_interior,
        n_total,
        crate::nt_carry::cooperon::PrimesMode::EratosthenesSqrtN,
        char_spec,
        0.0,
    );
    let diag_shift = ihara_twofifths_diag_shift(&graph);
    let schur = compute_diag_shifted_sparse_schur(&graph, &diag_shift, 32);
    drop(graph);

    let DiagShiftedSchurResult {
        boundary_size,
        sigma_dr,
        k_eff,
        solver_rel_residual,
        sigma_rel_asym_frob,
        ..
    } = schur;
    drop(sigma_dr);

    let evd = consume_and_sort_evd(k_eff, false);
    let evals = evd.evals();
    let (gap_filt, _) = compute_gap_ratio_stats(evals, true);
    let core = compute_core_long_range(evals);
    let (i2_tilde_mean, i2_tilde_se) = compute_i2_stats_from_evd(&evd);

    let o_raw: Vec<f64> = (0..m_interior)
        .map(|u| {
            if u >= m_interior / 4 && u < (3 * m_interior) / 4 {
                1.0
            } else {
                0.0
            }
        })
        .collect();
    let o_norm = normalize_real_obs(&o_raw);
    let o_eig = project_real_diag_to_eig(&evd, &o_norm);
    let eth_rep = analyze_eth_observable("mid50_shell", &o_eig, evd.phis());
    drop(o_eig);

    let label = char_spec.label();
    let ldos_rows = evaluate_track6b2_from_evd(&label, m_interior, &evd, 0.0, COOPERON_ETA);
    let q5_row = ldos_rows
        .iter()
        .find(|r| r.q == 5)
        .expect("Missing q=5 row");
    let evd_rel_residual = evd.recon_res();
    let evd_ortho_err = evd.ortho_err();
    drop(evd);

    let fin = |v: f64| v.is_finite().then_some(v);
    let spec_row = Track5C2IharaSpecRow {
        weight_scheme: label,
        m_interior,
        n_total,
        n_boundary_r: boundary_size,
        schur_rel_residual: solver_rel_residual,
        sigma_rel_asym_frob,
        evd_rel_residual,
        evd_ortho_err,
        d_active: gap_filt.d_active,
        null_kernel_count: gap_filt.null_kernel_count,
        degen_frac_filtered: gap_filt.degeneracy_fraction,
        mean_r: gap_filt.mean_r,
        se_r: gap_filt.se_jack,
        z_goe: gap_filt.z_goe,
        z_gue: gap_filt.z_gue,
        w10_core: core.w10_theta_core,
        w10_core_se: core.w10_theta_core_se,
        slope_w_core: core.slope_w_core,
        slope_w_core_se: core.slope_w_core_se,
        i2_tilde_mean,
        i2_tilde_se,
        eth_r4_off: fin(eth_rep.r4_off),
        eth_sigma_025: fin(eth_rep.sigma_eth_025),
        eth_sigma_025_se: fin(eth_rep.sigma_eth_025_se_jack),
        q5_r_fg: q5_row.r_fg_ldos,
        q5_pm1_z: q5_row.pm1_excess_norm,
        q5_f_eth: q5_row.f_eth_mean,
        q5_sigma_eth: q5_row.sigma_eth_mean,
    };

    (spec_row, ldos_rows)
}

/// Benchmarks reference payload for Round 5 JSON output (timing-free).
#[derive(Clone, Debug, Serialize)]
pub struct BenchmarksRound5 {
    pub e0_shift: f64,
    pub eta_pv: f64,
    pub ihara_u0: f64,
    pub ihara_e0_ldos: f64,
    pub r_poisson: f64,
    pub r_goe: f64,
    pub r_gue: f64,
    pub i2_goe_asymp: f64,
    pub i2_gue_asymp: f64,
    pub r4_goe_asymp: f64,
    pub r4_gue_asymp: f64,
    pub sigma_eth_goe_asymp: f64,
    pub sigma_eth_gue_asymp: f64,
    pub expected_pole_coex_slope_eig: f64,
}

impl BenchmarksRound5 {
    pub fn canonical() -> Self {
        Self {
            e0_shift: COOPERON_E0,
            eta_pv: COOPERON_ETA,
            ihara_u0: 0.4,
            ihara_e0_ldos: 0.0,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            i2_goe_asymp: 3.0,
            i2_gue_asymp: 2.0,
            r4_goe_asymp: 3.0,
            r4_gue_asymp: 2.0,
            sigma_eth_goe_asymp: 2.0,
            sigma_eth_gue_asymp: 1.0,
            expected_pole_coex_slope_eig: 2.0,
        }
    }
}

/// Helper to construct an `BTreeSet` check for patch cover coverage sanity if needed.
#[allow(dead_code)]
pub fn assert_cover_nonempty(patches: &[Vec<usize>]) {
    let covered: BTreeSet<usize> = patches.iter().flat_map(|p| p.iter().copied()).collect();
    assert!(!covered.is_empty());
}
