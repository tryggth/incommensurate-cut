use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::{c64, Accum, Mat, Par, Side};
use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};
use rayon::prelude::*;
use serde::Serialize;

use crate::conj2::weyl::InducedSparseGraph;

/// Spectral distance statistics for the 3 closest distinct eigenvalue shells around E_0.
#[derive(Clone, Debug, Serialize)]
pub struct PoleStats {
    pub e0: f64,
    pub delta_1: f64,
    pub mult_1: usize,
    pub delta_2: f64,
    pub mult_2: usize,
    pub delta_3: f64,
    pub mult_3: usize,
}

/// Verified single-shot Hermitian eigendecomposition H = U * diag(evals) * U^H.
pub struct VerifiedHermitianEvd {
    pub dim: usize,
    pub evals: Vec<f64>,
    pub vecs: Mat<c64>,
    pub recon_res: f64,
    pub ortho_err: f64,
}

impl VerifiedHermitianEvd {
    /// Compute and verify full Hermitian EVD from a sparse Hermitian adjacency list.
    pub fn from_sparse_c64(n: usize, adj: &[Vec<(usize, c64)>]) -> Self {
        let mut h = Mat::<c64>::zeros(n, n);
        let mut h_frob_sq = 0.0f64;
        for u in 0..n {
            for &(v, w) in &adj[u] {
                h[(u, v)] = w;
                h_frob_sq += w.re * w.re + w.im * w.im;
            }
        }
        let h_frob = h_frob_sq.sqrt().max(1.0);

        let evd = h
            .self_adjoint_eigen(Side::Lower)
            .expect("Hermitian EVD failed in conj4_r2");
        let s_col = evd.S().column_vector();
        let u_raw = evd.U();

        // Sort eigenpairs ascending by eigenvalue with canonical index tie-break.
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| {
            s_col[a]
                .re
                .total_cmp(&s_col[b].re)
                .then_with(|| a.cmp(&b))
        });

        let mut evals = Vec::with_capacity(n);
        let mut vecs = Mat::<c64>::zeros(n, n);
        for (new_k, &old_k) in order.iter().enumerate() {
            assert!(
                s_col[old_k].im.abs() < 1e-12,
                "Non-real eigenvalue in Hermitian EVD: {:?}",
                s_col[old_k]
            );
            evals.push(s_col[old_k].re);
            for i in 0..n {
                vecs[(i, new_k)] = u_raw[(i, old_k)];
            }
        }
        drop(h);

        // Verify reconstruction ||H U - U diag(evals)||_F / ||H||_F < 1e-11 in deterministic order.
        let recon_col_sq: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|k| {
                let lam = evals[k];
                let mut sq = 0.0f64;
                for i in 0..n {
                    let mut acc = c64::new(0.0, 0.0);
                    for &(j, w) in &adj[i] {
                        acc += w * vecs[(j, k)];
                    }
                    let u_ik = vecs[(i, k)];
                    let dr = acc.re - lam * u_ik.re;
                    let di = acc.im - lam * u_ik.im;
                    sq += dr * dr + di * di;
                }
                sq
            })
            .collect();
        let recon_res = recon_col_sq.iter().sum::<f64>().sqrt() / h_frob;
        assert!(
            recon_res < 1e-11,
            "EVD reconstruction residual = {recon_res:.3e} >= 1e-11"
        );

        // Verify orthogonality ||U^H U - I||_F / sqrt(n) < 1e-11 via fixed-block parallel matmul.
        let gram = deterministic_uh_u(&vecs);
        let ortho_sq: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|j| {
                let mut sq = 0.0f64;
                for i in 0..n {
                    let mut v = gram[(i, j)];
                    if i == j {
                        v.re -= 1.0;
                    }
                    sq += v.re * v.re + v.im * v.im;
                }
                sq
            })
            .collect();
        let ortho_err = (ortho_sq.iter().sum::<f64>() / (n as f64)).sqrt();
        assert!(
            ortho_err < 1e-11,
            "EVD orthogonality error = {ortho_err:.3e} >= 1e-11"
        );

        Self {
            dim: n,
            evals,
            vecs,
            recon_res,
            ortho_err,
        }
    }

    pub fn from_induced(graph: &InducedSparseGraph) -> Self {
        let n = graph.dim;
        let mut adj = vec![Vec::with_capacity(6); n];
        for u in 0..n {
            let d = graph.deg[u] as usize;
            for k in 0..d {
                adj[u].push((graph.adj_idx[u][k], graph.adj_w[u][k]));
            }
        }
        Self::from_sparse_c64(n, &adj)
    }

    pub fn from_psl(graph: &PslGraph, scheme: WeightScheme) -> Self {
        let n = graph.n();
        let mut adj = vec![Vec::with_capacity(6); n];
        for u in 0..n {
            for &(v, gen) in &graph.neighbors[u] {
                adj[u].push((v, scheme.weight_c64(gen)));
            }
        }
        Self::from_sparse_c64(n, &adj)
    }

    /// Compute the 3 closest distinct eigenvalue distance shells around `e0` (1e-9 cluster tol).
    pub fn pole_stats(&self, e0: f64) -> PoleStats {
        let mut dists: Vec<f64> = self.evals.iter().map(|&lam| (lam - e0).abs()).collect();
        dists.sort_by(f64::total_cmp);

        let mut shells: Vec<(f64, usize)> = Vec::new();
        for d in dists {
            if let Some(last) = shells.last_mut() {
                if (d - last.0).abs() <= 1e-9 {
                    last.1 += 1;
                    continue;
                }
            }
            shells.push((d, 1));
            if shells.len() == 4 {
                break;
            }
        }
        let get = |i: usize| shells.get(i).copied().unwrap_or((f64::NAN, 0));
        let (d1, m1) = get(0);
        let (d2, m2) = get(1);
        let (d3, m3) = get(2);
        PoleStats {
            e0,
            delta_1: d1,
            mult_1: m1,
            delta_2: d2,
            mult_2: m2,
            delta_3: d3,
            mult_3: m3,
        }
    }

    /// Reconstruct any spectral Hermitian operator G = U * diag(weights) * U^H
    /// deterministically via fixed-width column strips (`Par::Seq` per rayon strip)
    /// for guaranteed 0.000e0 bit-identical repeatability, then symmetrize exactly.
    pub fn reconstruct_resolvent(&self, weights: &[f64]) -> Mat<c64> {
        let n = self.dim;
        assert_eq!(weights.len(), n);

        // Build W_U = U * diag(weights) (column k scaled by weights[k]).
        let mut w_u = Mat::<c64>::zeros(n, n);
        for k in 0..n {
            let wk = weights[k];
            if wk != 0.0 {
                for i in 0..n {
                    let u_ik = self.vecs[(i, k)];
                    w_u[(i, k)] = c64::new(u_ik.re * wk, u_ik.im * wk);
                }
            }
        }

        // Fixed deterministic strip size (64 columns) so rayon summation order never varies.
        let strip = 64usize;
        let ranges: Vec<(usize, usize)> = (0..n)
            .step_by(strip)
            .map(|c0| (c0, (c0 + strip).min(n)))
            .collect();

        let strips: Vec<Mat<c64>> = ranges
            .par_iter()
            .map(|&(c0, c1)| {
                let ncols = c1 - c0;
                // Extract rows c0..c1 of U, take conjugate transpose -> size n x ncols.
                let mut u_adj_strip = Mat::<c64>::zeros(n, ncols);
                for j_loc in 0..ncols {
                    let row_j = c0 + j_loc;
                    for k in 0..n {
                        u_adj_strip[(k, j_loc)] = self.vecs[(row_j, k)].conj();
                    }
                }
                let mut out_strip = Mat::<c64>::zeros(n, ncols);
                matmul(
                    out_strip.as_mut(),
                    Accum::Replace,
                    w_u.as_ref(),
                    u_adj_strip.as_ref(),
                    c64::new(1.0, 0.0),
                    Par::Seq,
                );
                out_strip
            })
            .collect();

        let mut g = Mat::<c64>::zeros(n, n);
        for (&(c0, c1), s_mat) in ranges.iter().zip(strips.into_iter()) {
            let ncols = c1 - c0;
            for j_loc in 0..ncols {
                for i in 0..n {
                    g[(i, c0 + j_loc)] = s_mat[(i, j_loc)];
                }
            }
        }

        // Exact Hermitian symmetrization G <- 0.5 * (G + G^H).
        for i in 0..n {
            g[(i, i)] = c64::new(g[(i, i)].re, 0.0);
            for j in (i + 1)..n {
                let avg = (g[(i, j)] + g[(j, i)].conj()) * c64::new(0.5, 0.0);
                g[(i, j)] = avg;
                g[(j, i)] = avg.conj();
            }
        }
        g
    }
}

/// Fixed-strip deterministic U^H * U computation.
fn deterministic_uh_u(u: &Mat<c64>) -> Mat<c64> {
    let n = u.nrows();
    let strip = 64usize;
    let ranges: Vec<(usize, usize)> = (0..n)
        .step_by(strip)
        .map(|c0| (c0, (c0 + strip).min(n)))
        .collect();
    let strips: Vec<Mat<c64>> = ranges
        .par_iter()
        .map(|&(c0, c1)| {
            let ncols = c1 - c0;
            let mut u_strip = Mat::<c64>::zeros(n, ncols);
            for j_loc in 0..ncols {
                for i in 0..n {
                    u_strip[(i, j_loc)] = u[(i, c0 + j_loc)];
                }
            }
            let mut out = Mat::<c64>::zeros(n, ncols);
            matmul(
                out.as_mut(),
                Accum::Replace,
                u.adjoint(),
                u_strip.as_ref(),
                c64::new(1.0, 0.0),
                Par::Seq,
            );
            out
        })
        .collect();
    let mut gram = Mat::<c64>::zeros(n, n);
    for (&(c0, c1), s_mat) in ranges.iter().zip(strips.into_iter()) {
        for j_loc in 0..(c1 - c0) {
            for i in 0..n {
                gram[(i, c0 + j_loc)] = s_mat[(i, j_loc)];
            }
        }
    }
    gram
}

/// Bare resolvent spectral weights g_n = 1 / (lam_n - e0).
pub fn weights_bare(evals: &[f64], e0: f64) -> Vec<f64> {
    evals.iter().map(|&lam| 1.0 / (lam - e0)).collect()
}

/// Pole-excised spectral weights at e0: zeroes g_n on the `n_shells` closest distinct
/// distance levels (clustered within 1e-9) around `e0`. Returns (weights, n_excised_states).
pub fn weights_excised(evals: &[f64], e0: f64, n_shells: usize) -> (Vec<f64>, usize) {
    let mut dists: Vec<f64> = evals.iter().map(|&lam| (lam - e0).abs()).collect();
    dists.sort_by(f64::total_cmp);

    let mut cut_shells: Vec<f64> = Vec::new();
    for d in dists {
        if let Some(&last) = cut_shells.last() {
            if (d - last).abs() <= 1e-9 {
                continue;
            }
        }
        cut_shells.push(d);
        if cut_shells.len() == n_shells {
            break;
        }
    }

    let mut excised = 0usize;
    let weights: Vec<f64> = evals
        .iter()
        .map(|&lam| {
            let d = (lam - e0).abs();
            let hit = cut_shells.iter().any(|&cs| (d - cs).abs() <= 1e-9);
            if hit {
                excised += 1;
                0.0
            } else {
                1.0 / (lam - e0)
            }
        })
        .collect();
    (weights, excised)
}

/// Rational Hermitian Cauchy principal-value resolvent weights:
///   g_n = (lam_n - e0) / ((lam_n - e0)^2 + eta^2).
pub fn weights_pv(evals: &[f64], e0: f64, eta: f64) -> Vec<f64> {
    let eta2 = eta * eta;
    evals
        .iter()
        .map(|&lam| {
            let d = lam - e0;
            d / (d * d + eta2)
        })
        .collect()
}

/// Direct linear-algebra solve for G_eta = Delta * (Delta^2 + eta^2 I)^{-1}
/// where Delta = H - e0 * I (used in pre-flight cross-check against EVD reconstruction).
pub fn direct_solve_pv_resolvent_induced(
    graph: &InducedSparseGraph,
    e0: f64,
    eta: f64,
) -> Mat<c64> {
    let n = graph.dim;
    let mut delta = Mat::<c64>::zeros(n, n);
    for u in 0..n {
        delta[(u, u)] = c64::new(-e0, 0.0);
        let d = graph.deg[u] as usize;
        for k in 0..d {
            delta[(u, graph.adj_idx[u][k])] = graph.adj_w[u][k];
        }
    }
    let mut denom = Mat::<c64>::zeros(n, n);
    matmul(
        denom.as_mut(),
        Accum::Replace,
        delta.as_ref(),
        delta.as_ref(),
        c64::new(1.0, 0.0),
        Par::rayon(0),
    );
    let eta2 = eta * eta;
    for i in 0..n {
        denom[(i, i)].re += eta2;
    }
    let factor = denom.lblt(Side::Lower);
    let mut rhs = delta;
    factor.solve_in_place(&mut rhs);
    rhs
}

/// Frobenius norm ||A||_F of a complex matrix.
pub fn frob_norm_c64(a: &Mat<c64>) -> f64 {
    let mut sq = 0.0f64;
    for i in 0..a.nrows() {
        for j in 0..a.ncols() {
            let v = a[(i, j)];
            sq += v.re * v.re + v.im * v.im;
        }
    }
    sq.sqrt()
}

/// Frobenius distance ||A - B||_F between two complex matrices of equal shape.
pub fn frob_diff_c64(a: &Mat<c64>, b: &Mat<c64>) -> f64 {
    assert_eq!(a.nrows(), b.nrows());
    assert_eq!(a.ncols(), b.ncols());
    let mut sq = 0.0f64;
    for i in 0..a.nrows() {
        for j in 0..a.ncols() {
            let d = a[(i, j)] - b[(i, j)];
            sq += d.re * d.re + d.im * d.im;
        }
    }
    sq.sqrt()
}
