use std::collections::VecDeque;
use std::time::Instant;

use faer::{c64, Mat, MatRef, Side};
use incommensurate_cut_experiment::group::{CutPartition, GenId, WeightScheme};
use incommensurate_cut_experiment::stats::{
    bulk_slice_indices, compute_gap_ratio_stats, GapRatioStats,
};
use serde::Serialize;

use crate::round2::long_range::{compute_long_range_stats, LongRangeStats, RkBenchmarkPoint};
use crate::round3::eigen_stats::{
    compute_eigenvector_stats_c64, compute_eigenvector_stats_f64, EigenVectorStats,
};
use crate::round3::fold_evd::{MAX_EVD_ORTHO_ERROR, MAX_EVD_RECON_RESIDUAL};

/// Minimum bulk count required for 10-block non-straddling jackknife at k_max = 12 (span = 36).
pub const MIN_K_EV_FOR_LONG_RANGE: usize = 75;

/// Combinatorial topology audit of the induced interior subgraph on R (H_RR).
#[derive(Clone, Debug, Serialize)]
pub struct CutTopologyAudit {
    pub m: usize,
    pub n_components: usize,
    pub isolated_deg0_count: usize,
    pub deg1_leaf_count: usize,
    pub m_gc: usize,
    pub m_2core: usize,
    #[serde(skip_serializing)]
    pub r_gc_indices: Vec<usize>,
    #[serde(skip_serializing)]
    pub r_2core_indices: Vec<usize>,
}

/// Complete spectral + eigenvector report for a bare Dirichlet subgraph (H_RR_gc or H_RR_2core).
#[derive(Clone, Debug, Serialize)]
pub struct DirichletOperatorReport {
    pub operator_name: String,
    pub dim: usize,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub gap_stats: GapRatioStats,
    pub nonnull_gap_stats: GapRatioStats,
    pub long_range: Option<LongRangeStats>,
    pub eigen_stats: EigenVectorStats,
    pub evd_and_analysis_seconds: f64,
}

/// Low-peak-memory verification of ||A * U - U * diag(lambda)||_F / ||A||_F and ||U^H * U - I||_F
/// for complex Hermitian EVD (drops A*U before allocating U^H*U).
pub fn verify_evd_lowmem_c64(a: MatRef<'_, c64>, u: MatRef<'_, c64>, evals: &[f64]) -> (f64, f64) {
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
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_lowmem_c64");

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

/// Low-peak-memory verification of ||A * U - U * diag(lambda)||_F / ||A||_F and ||U^T * U - I||_F
/// for real symmetric EVD (drops A*U before allocating U^T*U).
pub fn verify_evd_lowmem_f64(a: MatRef<'_, f64>, u: MatRef<'_, f64>, evals: &[f64]) -> (f64, f64) {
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
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_lowmem_f64");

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

/// Deterministic combinatorial topology audit of the induced interior subgraph on R:
/// extracts connected components, deg-0/deg-1 counts, giant component R_gc, and 2-core R_2core.
pub fn audit_cut_topology(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
) -> CutTopologyAudit {
    let m = cut.m();
    let mut r_adj: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut d_int = vec![0usize; m];

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut d_cut_u = 0usize;
        for &(v, _) in &neighbors[u] {
            if cut.is_in_r[v] {
                r_adj[i_r].push(cut.pos_in_side[v]);
            } else {
                d_cut_u += 1;
            }
        }
        d_int[i_r] = r_adj[i_r].len();
        assert_eq!(d_int[i_r] + d_cut_u, 6);
    }

    let isolated_deg0_count = d_int.iter().filter(|&&d| d == 0).count();
    let deg1_leaf_count = d_int.iter().filter(|&&d| d == 1).count();

    // Deterministic BFS connected components in ascending i_r order.
    let mut visited = vec![false; m];
    let mut n_components = 0usize;
    let mut best_comp: Vec<usize> = Vec::new();
    let mut q = VecDeque::new();

    for start in 0..m {
        if visited[start] {
            continue;
        }
        n_components += 1;
        let mut comp = Vec::new();
        visited[start] = true;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for &v in &r_adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    q.push_back(v);
                }
            }
        }
        if comp.len() > best_comp.len() {
            best_comp = comp;
        }
    }
    best_comp.sort_unstable();
    let m_gc = best_comp.len();

    // Iterative 2-core peeling: remove vertices with surviving interior degree < 2 until fixed point.
    let mut alive = vec![true; m];
    let mut cur_deg = d_int.clone();
    let mut in_queue = vec![false; m];
    let mut peel_q = VecDeque::new();
    for i_r in 0..m {
        if cur_deg[i_r] < 2 {
            in_queue[i_r] = true;
            peel_q.push_back(i_r);
        }
    }
    while let Some(u) = peel_q.pop_front() {
        if !alive[u] {
            continue;
        }
        alive[u] = false;
        for &v in &r_adj[u] {
            if alive[v] {
                cur_deg[v] -= 1;
                if cur_deg[v] < 2 && !in_queue[v] {
                    in_queue[v] = true;
                    peel_q.push_back(v);
                }
            }
        }
    }

    // Verify exact 2-core property on every surviving vertex.
    for u in 0..m {
        if alive[u] {
            let deg_alive = r_adj[u].iter().filter(|&&v| alive[v]).count();
            assert!(
                deg_alive >= 2,
                "2-core invariant violated at i_r={u}: deg_alive={deg_alive}"
            );
        }
    }

    // Largest connected component of the surviving 2-core in canonical ascending order.
    let mut vis2 = vec![false; m];
    let mut best_2core: Vec<usize> = Vec::new();
    for start in 0..m {
        if !alive[start] || vis2[start] {
            continue;
        }
        let mut comp = Vec::new();
        vis2[start] = true;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for &v in &r_adj[u] {
                if alive[v] && !vis2[v] {
                    vis2[v] = true;
                    q.push_back(v);
                }
            }
        }
        if comp.len() > best_2core.len() {
            best_2core = comp;
        }
    }
    best_2core.sort_unstable();
    let m_2core = best_2core.len();

    CutTopologyAudit {
        m,
        n_components,
        isolated_deg0_count,
        deg1_leaf_count,
        m_gc,
        m_2core,
        r_gc_indices: best_comp,
        r_2core_indices: best_2core,
    }
}

/// Assemble the exact induced dense Hermitian Dirichlet matrix on `subset_r_indices` (complex).
pub fn assemble_dirichlet_submatrix_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    subset_r_indices: &[usize],
    scheme: WeightScheme,
) -> Mat<c64> {
    let m = cut.m();
    let dim = subset_r_indices.len();
    let mut r_to_sub = vec![usize::MAX; m];
    for (sub_i, &i_r) in subset_r_indices.iter().enumerate() {
        r_to_sub[i_r] = sub_i;
    }

    let mut mat = Mat::<c64>::zeros(dim, dim);
    for (sub_i, &i_r) in subset_r_indices.iter().enumerate() {
        let u = cut.r_verts[i_r];
        for &(v, gen) in &neighbors[u] {
            if cut.is_in_r[v] {
                let j_r = cut.pos_in_side[v];
                let sub_j = r_to_sub[j_r];
                if sub_j != usize::MAX {
                    mat[(sub_i, sub_j)] = scheme.weight_c64(gen);
                }
            }
        }
    }
    mat
}

/// Assemble the exact induced dense real symmetric Dirichlet matrix on `subset_r_indices` (real).
pub fn assemble_dirichlet_submatrix_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    subset_r_indices: &[usize],
) -> Mat<f64> {
    let m = cut.m();
    let dim = subset_r_indices.len();
    let mut r_to_sub = vec![usize::MAX; m];
    for (sub_i, &i_r) in subset_r_indices.iter().enumerate() {
        r_to_sub[i_r] = sub_i;
    }

    let mut mat = Mat::<f64>::zeros(dim, dim);
    for (sub_i, &i_r) in subset_r_indices.iter().enumerate() {
        let u = cut.r_verts[i_r];
        for &(v, _) in &neighbors[u] {
            if cut.is_in_r[v] {
                let j_r = cut.pos_in_side[v];
                let sub_j = r_to_sub[j_r];
                if sub_j != usize::MAX {
                    mat[(sub_i, sub_j)] = 1.0;
                }
            }
        }
    }
    mat
}

/// Run full EVD + Rounds 1–3 spectral & eigenvector diagnostics on a bare Dirichlet subgraph
/// (H_RR_gc or H_RR_2core) with `filter_null_kernel = false` (plus `nonnull_gap_stats` log).
pub fn run_dirichlet_subgraph(
    operator_name: &str,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    subset_r_indices: &[usize],
    scheme: WeightScheme,
    compute_long_range: bool,
    rk_bench: &[RkBenchmarkPoint],
) -> DirichletOperatorReport {
    let t0 = Instant::now();
    let dim = subset_r_indices.len();
    assert!(dim >= 20, "Dirichlet subgraph too small: dim={dim}");

    match scheme {
        WeightScheme::Chiral => {
            let mat = assemble_dirichlet_submatrix_c64(neighbors, cut, subset_r_indices, scheme);
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Complex Hermitian EVD failed for Dirichlet subgraph");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
            let (evd_recon_res, evd_ortho_err) =
                verify_evd_lowmem_c64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);

            let mut evals_sorted = evals_raw.clone();
            evals_sorted.sort_by(f64::total_cmp);

            let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, false);
            let (nonnull_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, true);
            let (i_start, i_end) = bulk_slice_indices(evals_sorted.len());
            let k_ev = i_end - i_start + 1;
            let long_range = if compute_long_range && k_ev >= MIN_K_EV_FOR_LONG_RANGE {
                Some(compute_long_range_stats(&evals_sorted, false, rk_bench))
            } else {
                None
            };

            let eigen_stats =
                compute_eigenvector_stats_c64(&evals_raw, evd.U(), false, false, false);
            drop(evd);

            DirichletOperatorReport {
                operator_name: operator_name.to_string(),
                dim,
                evd_recon_res,
                evd_ortho_err,
                gap_stats,
                nonnull_gap_stats,
                long_range,
                eigen_stats,
                evd_and_analysis_seconds: t0.elapsed().as_secs_f64(),
            }
        }
        WeightScheme::Real => {
            let mat = assemble_dirichlet_submatrix_f64(neighbors, cut, subset_r_indices);
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Real symmetric EVD failed for Dirichlet subgraph");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
            let (evd_recon_res, evd_ortho_err) =
                verify_evd_lowmem_f64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);

            let mut evals_sorted = evals_raw.clone();
            evals_sorted.sort_by(f64::total_cmp);

            let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, false);
            let (nonnull_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, true);
            let (i_start, i_end) = bulk_slice_indices(evals_sorted.len());
            let k_ev = i_end - i_start + 1;
            let long_range = if compute_long_range && k_ev >= MIN_K_EV_FOR_LONG_RANGE {
                Some(compute_long_range_stats(&evals_sorted, false, rk_bench))
            } else {
                None
            };

            let eigen_stats =
                compute_eigenvector_stats_f64(&evals_raw, evd.U(), false, false, false);
            drop(evd);

            DirichletOperatorReport {
                operator_name: operator_name.to_string(),
                dim,
                evd_recon_res,
                evd_ortho_err,
                gap_stats,
                nonnull_gap_stats,
                long_range,
                eigen_stats,
                evd_and_analysis_seconds: t0.elapsed().as_secs_f64(),
            }
        }
    }
}
