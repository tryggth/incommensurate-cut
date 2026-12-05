use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{CutPartition, GenId, WeightScheme};
use incommensurate_cut_experiment::schur::MAX_SOLVER_RESIDUAL;
use incommensurate_cut_experiment::stats::{
    bulk_slice_indices, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use rayon::prelude::*;
use serde::Serialize;

use crate::round2::long_range::{
    WScalePoint, JACKKNIFE_BLOCKS, W_FIT_K_MAX, W_FIT_K_MIN, W_K_MAX,
};

/// Output of exact Schur folding at an arbitrary rational shift `E_0`.
pub struct SchurShiftOutput {
    pub e0: f64,
    pub m: usize,
    pub boundary_dr: usize,
    pub cut_edges: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub sigma_diag_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: Option<f64>,
    pub sigma_dr_eigenvalues: Vec<f64>,
    pub sigma_diag_eigenvalues: Vec<f64>,
    pub h_eff_eigenvalues: Option<Vec<f64>>,
    pub factor_solve_seconds: f64,
    pub evd_seconds: f64,
}

/// Unfolding-free `W_theta(k)` statistics on a contiguous sub-band (no secondary trimming).
#[derive(Clone, Debug, Serialize)]
pub struct SubBandWStats {
    pub k_ev: usize,
    pub lam_min: f64,
    pub lam_max: f64,
    pub w_points: Vec<WScalePoint>,
    pub slope_w: f64,
    pub intercept_w: f64,
    pub r2_w: f64,
    pub se_jack_slope_w: f64,
    pub z_slope_goe: Option<f64>,
    pub z_slope_gue: Option<f64>,
    pub slope_w_raw: f64,
    pub se_jack_slope_w_raw: f64,
}

/// Pooled stencil-count-weighted split-band `W_theta(k)` statistics excising stencils that cross `E_0`.
#[derive(Clone, Debug, Serialize)]
pub struct CombinedSplitWStats {
    pub k_ev_lower: usize,
    pub k_ev_upper: usize,
    pub k_ev_total: usize,
    pub w_points: Vec<WScalePoint>,
    pub slope_w: f64,
    pub intercept_w: f64,
    pub r2_w: f64,
    pub se_jack_slope_w: f64,
    pub z_slope_goe: Option<f64>,
    pub z_slope_gue: Option<f64>,
    pub slope_w_raw: f64,
    pub se_jack_slope_w_raw: f64,
}

/// Exact closed-bulk Hermitian EVD from a 6-regular Cayley adjacency table.
/// Dispatches to exact `f64` for Real weights and exact `c64` for Chiral weights.
pub fn full_bulk_eigenvalues_neighbors(
    neighbors: &[[(usize, GenId); 6]],
    scheme: WeightScheme,
) -> (Vec<f64>, f64) {
    let t0 = Instant::now();
    let n = neighbors.len();
    let mut evals = match scheme {
        WeightScheme::Real => {
            let mut h = Mat::<f64>::zeros(n, n);
            for u in 0..n {
                for &(v, _) in &neighbors[u] {
                    h[(u, v)] = 1.0;
                }
            }
            h.self_adjoint_eigenvalues(Side::Lower)
                .expect("Real symmetric EVD failed for closed bulk H")
        }
        WeightScheme::Chiral => {
            let mut h = Mat::<c64>::zeros(n, n);
            for u in 0..n {
                for &(v, gen) in &neighbors[u] {
                    h[(u, v)] = scheme.weight_c64(gen);
                }
            }
            h.self_adjoint_eigenvalues(Side::Lower)
                .expect("Complex Hermitian EVD failed for closed bulk H")
        }
    };
    evals.sort_by(f64::total_cmp);
    (evals, t0.elapsed().as_secs_f64())
}

fn symmetrize_hermitian_c64(mat: &mut Mat<c64>) -> f64 {
    let n = mat.nrows();
    assert_eq!(n, mat.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        let diag = mat[(i, i)];
        max_asym = max_asym.max(diag.im.abs());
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

fn symmetrize_real_f64(mat: &mut Mat<f64>) -> f64 {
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

/// Exact Schur-complement folding at an arbitrary rational shift `e0` (parameter-free Bunch-Kaufman LBLT),
/// returning sorted eigenvalues of `Sigma_dR`, `Sigma_diag = D_cut^{-1/2} Sigma_dR D_cut^{-1/2}`,
/// and optionally `H_eff = H_RR - embed(Sigma_dR)`.
pub fn schur_fold_at_e0(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    e0: f64,
    compute_heff: bool,
) -> SchurShiftOutput {
    match scheme {
        WeightScheme::Chiral => schur_fold_at_e0_c64(neighbors, cut, scheme, e0, compute_heff),
        WeightScheme::Real => schur_fold_at_e0_f64(neighbors, cut, e0, compute_heff),
    }
}

fn schur_fold_at_e0_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    e0: f64,
    compute_heff: bool,
) -> SchurShiftOutput {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut cut_edges: usize = 0;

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
            cut_edges += to_e.len();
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
    let inv_sqrt_d: Vec<f64> = h_re_bdry_rows
        .iter()
        .map(|row| 1.0 / (row.len() as f64).sqrt())
        .collect();

    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-e0, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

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

    let compute_rel_res = |x: &Mat<c64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![c64::new(0.0, 0.0); m];
                for i_e in 0..m {
                    let mut acc = x[(i_e, bi)] * c64::new(-e0, 0.0);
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

    let mut solver_rel_residual = compute_rel_res(&x_bdry);
    for _ in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<c64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
                let mut acc = x_bdry[(i_e, bi)] * c64::new(-e0, 0.0);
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
        solver_rel_residual = compute_rel_res(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Linear solver residual {} >= {} at E_0={}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL,
        e0
    );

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
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    let t_evd = Instant::now();

    // Build H_eff before dropping sigma_dr if requested.
    let (h_eff_eigenvalues, heff_pre_sym_max_asym) = if compute_heff {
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
        let asym = symmetrize_hermitian_c64(&mut h_eff);
        let mut evals = h_eff
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("Hermitian EVD failed for H_eff");
        evals.sort_by(f64::total_cmp);
        (Some(evals), Some(asym))
    } else {
        (None, None)
    };

    // EVD of Sigma_dR.
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);

    // Rescale in-place to Sigma_diag = D_cut^{-1/2} Sigma_dR D_cut^{-1/2}.
    for bj in 0..b_len {
        let sj = inv_sqrt_d[bj];
        for bi in 0..b_len {
            let scale = inv_sqrt_d[bi] * sj;
            let v = sigma_dr[(bi, bj)];
            sigma_dr[(bi, bj)] = c64::new(v.re * scale, v.im * scale);
        }
    }
    let sigma_diag_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);
    let mut sigma_diag_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for Sigma_diag");
    sigma_diag_eigenvalues.sort_by(f64::total_cmp);

    let evd_seconds = t_evd.elapsed().as_secs_f64();

    SchurShiftOutput {
        e0,
        m,
        boundary_dr: b_len,
        cut_edges,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        sigma_diag_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_dr_eigenvalues,
        sigma_diag_eigenvalues,
        h_eff_eigenvalues,
        factor_solve_seconds,
        evd_seconds,
    }
}

fn schur_fold_at_e0_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    e0: f64,
    compute_heff: bool,
) -> SchurShiftOutput {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut cut_edges: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _) in &neighbors[u] {
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push(cut.pos_in_side[v]);
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            cut_edges += to_e.len();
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
    let inv_sqrt_d: Vec<f64> = h_re_bdry_rows
        .iter()
        .map(|row| 1.0 / (row.len() as f64).sqrt())
        .collect();

    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -e0;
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

    let h_er_frob_sq = cut_edges as f64;
    let compute_rel_res = |x: &Mat<f64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![0.0f64; m];
                for i_e in 0..m {
                    let mut acc = -e0 * x[(i_e, bi)];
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
        (total_res_sq / h_er_frob_sq).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res(&x_bdry);
    for _ in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<f64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
                let mut acc = -e0 * x_bdry[(i_e, bi)];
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
        solver_rel_residual = compute_rel_res(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Real linear solver residual {} >= {} at E_0={}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL,
        e0
    );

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
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    let t_evd = Instant::now();

    let (h_eff_eigenvalues, heff_pre_sym_max_asym) = if compute_heff {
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
        let asym = symmetrize_real_f64(&mut h_eff);
        let mut evals = h_eff
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("Real EVD failed for H_eff");
        evals.sort_by(f64::total_cmp);
        (Some(evals), Some(asym))
    } else {
        (None, None)
    };

    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Real EVD failed for Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);

    for bj in 0..b_len {
        let sj = inv_sqrt_d[bj];
        for bi in 0..b_len {
            sigma_dr[(bi, bj)] *= inv_sqrt_d[bi] * sj;
        }
    }
    let sigma_diag_pre_sym_max_asym = symmetrize_real_f64(&mut sigma_dr);
    let mut sigma_diag_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Real EVD failed for Sigma_diag");
    sigma_diag_eigenvalues.sort_by(f64::total_cmp);

    let evd_seconds = t_evd.elapsed().as_secs_f64();

    SchurShiftOutput {
        e0,
        m,
        boundary_dr: b_len,
        cut_edges,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        sigma_diag_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_dr_eigenvalues,
        sigma_diag_eigenvalues,
        h_eff_eigenvalues,
        factor_solve_seconds,
        evd_seconds,
    }
}

fn ols_linear_fit(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    assert_eq!(xs.len(), ys.len());
    let n = xs.len() as f64;
    let x_bar = xs.iter().sum::<f64>() / n;
    let y_bar = ys.iter().sum::<f64>() / n;
    let mut s_xx = 0.0f64;
    let mut s_xy = 0.0f64;
    let mut s_yy = 0.0f64;
    for i in 0..xs.len() {
        let dx = xs[i] - x_bar;
        let dy = ys[i] - y_bar;
        s_xx += dx * dx;
        s_xy += dx * dy;
        s_yy += dy * dy;
    }
    let slope = s_xy / s_xx;
    let intercept = y_bar - slope * x_bar;
    let r2 = if s_yy > 0.0 {
        (s_xy * s_xy) / (s_xx * s_yy)
    } else {
        1.0
    };
    (slope, intercept, r2)
}

fn jackknife_se_from_loo(loo: &[f64]) -> f64 {
    let b = loo.len();
    assert!(b >= 2);
    let mean = loo.iter().sum::<f64>() / (b as f64);
    let sum_sq: f64 = loo
        .iter()
        .map(|&v| {
            let d = v - mean;
            d * d
        })
        .sum();
    (((b - 1) as f64 / (b as f64)) * sum_sq).sqrt()
}

fn stencil_eta_sq(coords: &[f64], k: usize) -> Vec<f64> {
    let k_ev = coords.len();
    assert!(k_ev > 3 * k, "Need K_ev > 3*k, got K_ev={k_ev}, k={k}");
    let n_stencils = k_ev - 3 * k;
    let mut out = Vec::with_capacity(n_stencils);
    for n in 0..n_stencils {
        let s1 = coords[n + k] - coords[n];
        let s2 = coords[n + 2 * k] - coords[n + k];
        let s3 = coords[n + 3 * k] - coords[n + 2 * k];
        let sum = s1 + s2 + s3;
        let eta = if sum < 1e-15 {
            0.0
        } else {
            (s3 - 2.0 * s2 + s1) / (sum / 3.0)
        };
        out.push(eta * eta);
    }
    out
}

fn non_straddling_loo_means(stencil_vals: &[f64], k_ev: usize, span: usize) -> [f64; JACKKNIFE_BLOCKS] {
    let n_stencils = stencil_vals.len();
    assert_eq!(n_stencils + span, k_ev);
    let mut prefix = vec![0.0f64; n_stencils + 1];
    for i in 0..n_stencils {
        prefix[i + 1] = prefix[i] + stencil_vals[i];
    }
    let mut loo = [0.0f64; JACKKNIFE_BLOCKS];
    for b in 0..JACKKNIFE_BLOCKS {
        let start_b = (b * k_ev) / JACKKNIFE_BLOCKS;
        let end_b = ((b + 1) * k_ev) / JACKKNIFE_BLOCKS;
        let left_end = start_b.saturating_sub(span).min(n_stencils);
        let right_start = end_b.min(n_stencils);
        let left_sum = prefix[left_end];
        let right_sum = prefix[n_stencils] - prefix[right_start];
        let count = left_end + (n_stencils - right_start);
        assert!(
            count > 0,
            "No non-straddling stencils for block {b} (K_ev={k_ev}, span={span})"
        );
        loo[b] = (left_sum + right_sum) / (count as f64);
    }
    loo
}

/// Compute unfolding-free `W_theta(k)` and `slope_W` directly on an already-trimmed sub-band.
pub fn compute_subband_w_stats(sub_lam: &[f64]) -> SubBandWStats {
    let k_ev = sub_lam.len();
    assert!(
        k_ev > 3 * W_K_MAX,
        "Sub-band too small for W_K_MAX={W_K_MAX}: got {k_ev}"
    );
    assert!(sub_lam.windows(2).all(|w| w[0] <= w[1]));

    let theta: Vec<f64> = sub_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();

    let mut w_points = Vec::with_capacity(W_K_MAX);
    let mut fit_ln_k = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_theta = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_raw = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut loo_fit_w_theta: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));
    let mut loo_fit_w_raw: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));

    for k in 1..=W_K_MAX {
        let scale = ((k * k) as f64) / 10.0;
        let eta_sq_theta = stencil_eta_sq(&theta, k);
        let eta_sq_raw = stencil_eta_sq(sub_lam, k);
        let n_stencils = eta_sq_theta.len();

        let w_theta = scale * (eta_sq_theta.iter().sum::<f64>() / (n_stencils as f64));
        let w_raw = scale * (eta_sq_raw.iter().sum::<f64>() / (n_stencils as f64));

        let loo_theta: Vec<f64> = non_straddling_loo_means(&eta_sq_theta, k_ev, 3 * k)
            .iter()
            .map(|&m| scale * m)
            .collect();
        let loo_raw: Vec<f64> = non_straddling_loo_means(&eta_sq_raw, k_ev, 3 * k)
            .iter()
            .map(|&m| scale * m)
            .collect();

        let se_jack_w_theta = jackknife_se_from_loo(&loo_theta);
        let se_jack_w_raw = jackknife_se_from_loo(&loo_raw);

        w_points.push(WScalePoint {
            k,
            n_stencils,
            w_theta,
            se_jack_w_theta,
            w_raw,
            se_jack_w_raw,
        });

        if k >= W_FIT_K_MIN && k <= W_FIT_K_MAX {
            fit_ln_k.push((k as f64).ln());
            fit_w_theta.push(w_theta);
            fit_w_raw.push(w_raw);
            for b in 0..JACKKNIFE_BLOCKS {
                loo_fit_w_theta[b].push(loo_theta[b]);
                loo_fit_w_raw[b].push(loo_raw[b]);
            }
        }
    }

    let (slope_w, intercept_w, r2_w) = ols_linear_fit(&fit_ln_k, &fit_w_theta);
    let (slope_w_raw, _, _) = ols_linear_fit(&fit_ln_k, &fit_w_raw);
    let loo_slopes_theta: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_theta[b]).0)
        .collect();
    let loo_slopes_raw: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_raw[b]).0)
        .collect();
    let se_jack_slope_w = jackknife_se_from_loo(&loo_slopes_theta);
    let se_jack_slope_w_raw = jackknife_se_from_loo(&loo_slopes_raw);
    let (z_slope_goe, z_slope_gue) = if se_jack_slope_w > 1e-15 {
        (
            Some((slope_w - SIGMA2_SLOPE_GOE) / se_jack_slope_w),
            Some((slope_w - SIGMA2_SLOPE_GUE) / se_jack_slope_w),
        )
    } else {
        (None, None)
    };

    SubBandWStats {
        k_ev,
        lam_min: sub_lam[0],
        lam_max: *sub_lam.last().unwrap(),
        w_points,
        slope_w,
        intercept_w,
        r2_w,
        se_jack_slope_w,
        z_slope_goe,
        z_slope_gue,
        slope_w_raw,
        se_jack_slope_w_raw,
    }
}

/// Compute pooled (stencil-count / inverse-variance weighted) split-band `W_theta_split(k)`
/// and `slope_W_split` across `lower_lam` and `upper_lam`, excluding only stencils that cross `E_0`.
pub fn compute_combined_split_w_stats(lower_lam: &[f64], upper_lam: &[f64]) -> CombinedSplitWStats {
    let k_lo = lower_lam.len();
    let k_hi = upper_lam.len();
    let k_tot = k_lo + k_hi;
    assert!(k_lo > 3 * W_K_MAX && k_hi > 3 * W_K_MAX);

    let theta_lo: Vec<f64> = lower_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();
    let theta_hi: Vec<f64> = upper_lam.iter().map(|&lam| 2.0 * lam.atan()).collect();

    let mut w_points = Vec::with_capacity(W_K_MAX);
    let mut fit_ln_k = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_theta = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut fit_w_raw = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
    let mut loo_fit_w_theta: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));
    let mut loo_fit_w_raw: [Vec<f64>; JACKKNIFE_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));

    for k in 1..=W_K_MAX {
        let span = 3 * k;
        let scale = ((k * k) as f64) / 10.0;
        let eta_th_lo = stencil_eta_sq(&theta_lo, k);
        let eta_th_hi = stencil_eta_sq(&theta_hi, k);
        let eta_rw_lo = stencil_eta_sq(lower_lam, k);
        let eta_rw_hi = stencil_eta_sq(upper_lam, k);

        let n_lo = eta_th_lo.len();
        let n_hi = eta_th_hi.len();
        let n_stencils = n_lo + n_hi;

        let w_theta = scale
            * ((eta_th_lo.iter().sum::<f64>() + eta_th_hi.iter().sum::<f64>())
                / (n_stencils as f64));
        let w_raw = scale
            * ((eta_rw_lo.iter().sum::<f64>() + eta_rw_hi.iter().sum::<f64>())
                / (n_stencils as f64));

        // 10-block non-straddling jackknife over the concatenated index range [0, k_lo + k_hi).
        let mut loo_theta = Vec::with_capacity(JACKKNIFE_BLOCKS);
        let mut loo_raw = Vec::with_capacity(JACKKNIFE_BLOCKS);
        for b in 0..JACKKNIFE_BLOCKS {
            let start_b = (b * k_tot) / JACKKNIFE_BLOCKS;
            let end_b = ((b + 1) * k_tot) / JACKKNIFE_BLOCKS;

            let mut sum_th = 0.0f64;
            let mut sum_rw = 0.0f64;
            let mut cnt = 0usize;

            for n in 0..n_lo {
                let s0 = n;
                let s1 = n + span;
                if s1 < start_b || s0 >= end_b {
                    sum_th += eta_th_lo[n];
                    sum_rw += eta_rw_lo[n];
                    cnt += 1;
                }
            }
            for n in 0..n_hi {
                let s0 = k_lo + n;
                let s1 = k_lo + n + span;
                if s1 < start_b || s0 >= end_b {
                    sum_th += eta_th_hi[n];
                    sum_rw += eta_rw_hi[n];
                    cnt += 1;
                }
            }
            assert!(cnt > 0, "Empty combined split jackknife block {b}");
            loo_theta.push(scale * (sum_th / (cnt as f64)));
            loo_raw.push(scale * (sum_rw / (cnt as f64)));
        }

        let se_jack_w_theta = jackknife_se_from_loo(&loo_theta);
        let se_jack_w_raw = jackknife_se_from_loo(&loo_raw);

        w_points.push(WScalePoint {
            k,
            n_stencils,
            w_theta,
            se_jack_w_theta,
            w_raw,
            se_jack_w_raw,
        });

        if k >= W_FIT_K_MIN && k <= W_FIT_K_MAX {
            fit_ln_k.push((k as f64).ln());
            fit_w_theta.push(w_theta);
            fit_w_raw.push(w_raw);
            for b in 0..JACKKNIFE_BLOCKS {
                loo_fit_w_theta[b].push(loo_theta[b]);
                loo_fit_w_raw[b].push(loo_raw[b]);
            }
        }
    }

    let (slope_w, intercept_w, r2_w) = ols_linear_fit(&fit_ln_k, &fit_w_theta);
    let (slope_w_raw, _, _) = ols_linear_fit(&fit_ln_k, &fit_w_raw);
    let loo_slopes_theta: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_theta[b]).0)
        .collect();
    let loo_slopes_raw: Vec<f64> = (0..JACKKNIFE_BLOCKS)
        .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit_w_raw[b]).0)
        .collect();
    let se_jack_slope_w = jackknife_se_from_loo(&loo_slopes_theta);
    let se_jack_slope_w_raw = jackknife_se_from_loo(&loo_slopes_raw);
    let (z_slope_goe, z_slope_gue) = if se_jack_slope_w > 1e-15 {
        (
            Some((slope_w - SIGMA2_SLOPE_GOE) / se_jack_slope_w),
            Some((slope_w - SIGMA2_SLOPE_GUE) / se_jack_slope_w),
        )
    } else {
        (None, None)
    };

    CombinedSplitWStats {
        k_ev_lower: k_lo,
        k_ev_upper: k_hi,
        k_ev_total: k_tot,
        w_points,
        slope_w,
        intercept_w,
        r2_w,
        se_jack_slope_w,
        z_slope_goe,
        z_slope_gue,
        slope_w_raw,
        se_jack_slope_w_raw,
    }
}

/// Split the frozen `[15%, 85%]` bulk slice of `H_eff` strictly at `e0`.
pub fn split_heff_bulk_at_e0(h_eff_evals: &[f64], e0: f64) -> (Vec<f64>, Vec<f64>) {
    let (i_start, i_end) = bulk_slice_indices(h_eff_evals.len());
    let bulk_lam = &h_eff_evals[i_start..=i_end];
    let lower: Vec<f64> = bulk_lam.iter().copied().filter(|&x| x < e0).collect();
    let upper: Vec<f64> = bulk_lam.iter().copied().filter(|&x| x > e0).collect();
    (lower, upper)
}

/// Build `H_eff(E_0)` matrix for `c64` (Chiral) to compute full eigenvectors (for Porter-Thomas histogram).
pub fn build_heff_matrix_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    e0: f64,
) -> (Mat<c64>, f64) {
    let m = cut.m();
    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();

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
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-e0, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<c64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = w.conj();
        }
    }
    factor.solve_in_place(&mut x_bdry);
    drop(factor);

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
    symmetrize_hermitian_c64(&mut sigma_dr);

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
    let asym = symmetrize_hermitian_c64(&mut h_eff);
    (h_eff, asym)
}

/// Build `H_eff(E_0)` matrix for `f64` (Real) to compute full eigenvectors (for Porter-Thomas histogram).
pub fn build_heff_matrix_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    e0: f64,
) -> (Mat<f64>, f64) {
    let m = cut.m();
    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _) in &neighbors[u] {
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push(cut.pos_in_side[v]);
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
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

    let mut x_bdry = Mat::<f64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &j_e in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = 1.0;
        }
    }
    factor.solve_in_place(&mut x_bdry);
    drop(factor);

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
    symmetrize_real_f64(&mut sigma_dr);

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
    let asym = symmetrize_real_f64(&mut h_eff);
    (h_eff, asym)
}

/// Minimum spectral distance `min_i |lam_i - e0|`.
pub fn min_dist_to_e0(evals: &[f64], e0: f64) -> f64 {
    evals
        .iter()
        .map(|&lam| (lam - e0).abs())
        .fold(f64::INFINITY, f64::min)
}
