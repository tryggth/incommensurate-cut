use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::{c64, Accum, Mat, Par, Side};
use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};
use rayon::prelude::*;
use serde::Serialize;

use crate::conj2::weyl::InducedSparseGraph;
use crate::conj4::hodge::SimplicialNerve;

/// Exact bare resolvent G = (H - E_0 * I)^{-1} with verified residual and Hermiticity.
pub enum BareResolvent {
    Complex {
        g: Mat<c64>,
        inv_rel_res: f64,
        herm_err: f64,
    },
    Real {
        g: Mat<f64>,
        inv_rel_res: f64,
        herm_err: f64,
    },
}

impl BareResolvent {
    pub fn inv_rel_res(&self) -> f64 {
        match self {
            BareResolvent::Complex { inv_rel_res, .. } => *inv_rel_res,
            BareResolvent::Real { inv_rel_res, .. } => *inv_rel_res,
        }
    }

    pub fn herm_err(&self) -> f64 {
        match self {
            BareResolvent::Complex { herm_err, .. } => *herm_err,
            BareResolvent::Real { herm_err, .. } => *herm_err,
        }
    }

    pub fn dim(&self) -> usize {
        match self {
            BareResolvent::Complex { g, .. } => g.nrows(),
            BareResolvent::Real { g, .. } => g.nrows(),
        }
    }
}

/// Compute bare resolvent G = (H - E_0 I)^{-1} from a sparse adjacency list of Hermitian H.
pub fn compute_resolvent_sparse_c64(
    n: usize,
    adj: &[Vec<(usize, c64)>],
    e0: f64,
) -> (Mat<c64>, f64, f64) {
    let mut a = Mat::<c64>::zeros(n, n);
    for i in 0..n {
        a[(i, i)] = c64::new(-e0, 0.0);
        for &(j, w) in &adj[i] {
            a[(i, j)] = w;
        }
    }
    let factor = a.lblt(Side::Lower);
    drop(a);

    let mut g = Mat::<c64>::zeros(n, n);
    for i in 0..n {
        g[(i, i)] = c64::new(1.0, 0.0);
    }
    factor.solve_in_place(&mut g);

    let compute_res = |g_mat: &Mat<c64>| -> f64 {
        let col_sq: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut sq = 0.0f64;
                for i in 0..n {
                    let mut acc = g_mat[(i, col)] * c64::new(-e0, 0.0);
                    for &(j, w) in &adj[i] {
                        acc += w * g_mat[(j, col)];
                    }
                    if i == col {
                        acc.re -= 1.0;
                    }
                    sq += acc.re * acc.re + acc.im * acc.im;
                }
                sq
            })
            .collect();
        let total_sq: f64 = col_sq.iter().sum();
        (total_sq / (n as f64)).sqrt()
    };

    let compute_herm = |g_mat: &Mat<c64>| -> (f64, f64) {
        let (h_sq, g_sq): (f64, f64) = (0..n)
            .into_par_iter()
            .map(|i| {
                let mut hs = 0.0f64;
                let mut gs = 0.0f64;
                for j in 0..n {
                    let gij = g_mat[(i, j)];
                    gs += gij.re * gij.re + gij.im * gij.im;
                    let d = gij - g_mat[(j, i)].conj();
                    hs += d.re * d.re + d.im * d.im;
                }
                (hs, gs)
            })
            .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        (h_sq.sqrt(), g_sq.sqrt())
    };

    let mut inv_rel_res = compute_res(&g);
    let (mut herm_err, mut g_frob) = compute_herm(&g);
    for _ in 0..2 {
        if inv_rel_res < 1e-14 && herm_err < 5e-13 {
            break;
        }
        // Deterministic iterative refinement using existing LBLT factor.
        let mut r_mat = Mat::<c64>::zeros(n, n);
        let cols: Vec<Vec<c64>> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut rcol = vec![c64::new(0.0, 0.0); n];
                for i in 0..n {
                    let mut acc = g[(i, col)] * c64::new(-e0, 0.0);
                    for &(j, w) in &adj[i] {
                        acc += w * g[(j, col)];
                    }
                    let rhs = if i == col {
                        c64::new(1.0, 0.0)
                    } else {
                        c64::new(0.0, 0.0)
                    };
                    rcol[i] = rhs - acc;
                }
                rcol
            })
            .collect();
        for (col, rcol) in cols.into_iter().enumerate() {
            for i in 0..n {
                r_mat[(i, col)] = rcol[i];
            }
        }
        factor.solve_in_place(&mut r_mat);
        for j in 0..n {
            for i in 0..n {
                g[(i, j)] += r_mat[(i, j)];
            }
        }
        inv_rel_res = compute_res(&g);
        let (he, gf) = compute_herm(&g);
        herm_err = he;
        g_frob = gf;
    }
    assert!(
        inv_rel_res < 1e-12,
        "Complex resolvent inverse residual = {inv_rel_res:.3e} >= 1e-12"
    );
    let herm_rel_err = herm_err / g_frob.max(1.0);
    assert!(
        herm_rel_err < 1e-12,
        "Complex resolvent relative Hermiticity error = {herm_rel_err:.3e} (abs={herm_err:.3e}, ||G||_F={g_frob:.3e}) >= 1e-12"
    );

    // Symmetrize exactly: G <- 0.5 * (G + G^H).
    for i in 0..n {
        g[(i, i)] = c64::new(g[(i, i)].re, 0.0);
        for j in (i + 1)..n {
            let avg = (g[(i, j)] + g[(j, i)].conj()) * c64::new(0.5, 0.0);
            g[(i, j)] = avg;
            g[(j, i)] = avg.conj();
        }
    }

    (g, inv_rel_res, herm_err)
}

/// Compute bare real symmetric resolvent G = (H - E_0 I)^{-1} in f64 for T-symmetric Real weights.
pub fn compute_resolvent_sparse_f64(
    n: usize,
    adj: &[Vec<(usize, f64)>],
    e0: f64,
) -> (Mat<f64>, f64, f64) {
    let mut a = Mat::<f64>::zeros(n, n);
    for i in 0..n {
        a[(i, i)] = -e0;
        for &(j, w) in &adj[i] {
            a[(i, j)] = w;
        }
    }
    let factor = a.lblt(Side::Lower);
    drop(a);

    let mut g = Mat::<f64>::zeros(n, n);
    for i in 0..n {
        g[(i, i)] = 1.0;
    }
    factor.solve_in_place(&mut g);

    let compute_res = |g_mat: &Mat<f64>| -> f64 {
        let col_sq: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut sq = 0.0f64;
                for i in 0..n {
                    let mut acc = -e0 * g_mat[(i, col)];
                    for &(j, w) in &adj[i] {
                        acc += w * g_mat[(j, col)];
                    }
                    if i == col {
                        acc -= 1.0;
                    }
                    sq += acc * acc;
                }
                sq
            })
            .collect();
        let total_sq: f64 = col_sq.iter().sum();
        (total_sq / (n as f64)).sqrt()
    };

    let compute_herm = |g_mat: &Mat<f64>| -> (f64, f64) {
        let (h_sq, g_sq): (f64, f64) = (0..n)
            .into_par_iter()
            .map(|i| {
                let mut hs = 0.0f64;
                let mut gs = 0.0f64;
                for j in 0..n {
                    let gij = g_mat[(i, j)];
                    gs += gij * gij;
                    let d = gij - g_mat[(j, i)];
                    hs += d * d;
                }
                (hs, gs)
            })
            .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        (h_sq.sqrt(), g_sq.sqrt())
    };

    let mut inv_rel_res = compute_res(&g);
    let (mut herm_err, mut g_frob) = compute_herm(&g);
    for _ in 0..2 {
        if inv_rel_res < 1e-14 && herm_err < 5e-13 {
            break;
        }
        let mut r_mat = Mat::<f64>::zeros(n, n);
        let cols: Vec<Vec<f64>> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut rcol = vec![0.0f64; n];
                for i in 0..n {
                    let mut acc = -e0 * g[(i, col)];
                    for &(j, w) in &adj[i] {
                        acc += w * g[(j, col)];
                    }
                    rcol[i] = (if i == col { 1.0 } else { 0.0 }) - acc;
                }
                rcol
            })
            .collect();
        for (col, rcol) in cols.into_iter().enumerate() {
            for i in 0..n {
                r_mat[(i, col)] = rcol[i];
            }
        }
        factor.solve_in_place(&mut r_mat);
        for j in 0..n {
            for i in 0..n {
                g[(i, j)] += r_mat[(i, j)];
            }
        }
        inv_rel_res = compute_res(&g);
        let (he, gf) = compute_herm(&g);
        herm_err = he;
        g_frob = gf;
    }
    assert!(
        inv_rel_res < 1e-12,
        "Real resolvent inverse residual = {inv_rel_res:.3e} >= 1e-12"
    );
    let herm_rel_err = herm_err / g_frob.max(1.0);
    assert!(
        herm_rel_err < 1e-12,
        "Real resolvent relative symmetry error = {herm_rel_err:.3e} (abs={herm_err:.3e}, ||G||_F={g_frob:.3e}) >= 1e-12"
    );

    for i in 0..n {
        for j in (i + 1)..n {
            let avg = 0.5 * (g[(i, j)] + g[(j, i)]);
            g[(i, j)] = avg;
            g[(j, i)] = avg;
        }
    }

    (g, inv_rel_res, herm_err)
}

/// Build verified bare resolvent for any `InducedSparseGraph` (Chiral c64 or Real f64).
pub fn compute_resolvent_induced(graph: &InducedSparseGraph, e0: f64) -> BareResolvent {
    let n = graph.dim;
    match graph.scheme {
        WeightScheme::Chiral => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                let d = graph.deg[u] as usize;
                for k in 0..d {
                    adj[u].push((graph.adj_idx[u][k], graph.adj_w[u][k]));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_c64(n, &adj, e0);
            BareResolvent::Complex {
                g,
                inv_rel_res,
                herm_err,
            }
        }
        WeightScheme::Real => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                let d = graph.deg[u] as usize;
                for k in 0..d {
                    adj[u].push((graph.adj_idx[u][k], graph.adj_w[u][k].re));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_f64(n, &adj, e0);
            BareResolvent::Real {
                g,
                inv_rel_res,
                herm_err,
            }
        }
    }
}

/// Build verified bare resolvent for closed `PslGraph` (Chiral c64 or Real f64).
pub fn compute_resolvent_psl(graph: &PslGraph, scheme: WeightScheme, e0: f64) -> BareResolvent {
    let n = graph.n();
    match scheme {
        WeightScheme::Chiral => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                for &(v, gen) in &graph.neighbors[u] {
                    adj[u].push((v, scheme.weight_c64(gen)));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_c64(n, &adj, e0);
            BareResolvent::Complex {
                g,
                inv_rel_res,
                herm_err,
            }
        }
        WeightScheme::Real => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                for &(v, gen) in &graph.neighbors[u] {
                    adj[u].push((v, scheme.weight_c64(gen).re));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_f64(n, &adj, e0);
            BareResolvent::Real {
                g,
                inv_rel_res,
                herm_err,
            }
        }
    }
}

/// Direct triangle Wilson loop flux evaluator:
/// Phi_{abc} = Im(Tr(P_a * G * P_c * G * P_b * G)) = Im(Tr(G_{ac} * G_{cb} * G_{ba})).
/// Parallelized deterministically via rayon `.collect::<Vec<f64>>()` preserving exact index order.
pub fn compute_cech_flux_direct(
    res: &BareResolvent,
    patches: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    match res {
        BareResolvent::Real { .. } => vec![0.0; s2.len()],
        BareResolvent::Complex { g, .. } => compute_cech_flux_direct_c64(g, patches, s2),
    }
}

/// Direct c64 triangle flux evaluator for any complex Hermitian resolvent G.
pub fn compute_cech_flux_direct_c64(
    g: &Mat<c64>,
    patches: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    s2.par_iter()
        .map(|&[a, b, c]| compute_single_triangle_flux_c64(g, &patches[a], &patches[b], &patches[c]))
        .collect()
}

/// Single ordered triangle flux Phi(a, b, c) = Im(Tr(G_{ac} * G_{cb} * G_{ba})).
pub fn compute_single_triangle_flux_c64(
    g: &Mat<c64>,
    ra: &[usize],
    rb: &[usize],
    rc: &[usize],
) -> f64 {
    let ma = ra.len();
    let mb = rb.len();
    let mc = rc.len();
    if ma == 0 || mb == 0 || mc == 0 {
        return 0.0;
    }

    let mut g_ac = Mat::<c64>::zeros(ma, mc);
    for (i, &u) in ra.iter().enumerate() {
        for (k, &w) in rc.iter().enumerate() {
            g_ac[(i, k)] = g[(u, w)];
        }
    }
    let mut g_cb = Mat::<c64>::zeros(mc, mb);
    for (k, &w) in rc.iter().enumerate() {
        for (j, &v) in rb.iter().enumerate() {
            g_cb[(k, j)] = g[(w, v)];
        }
    }
    let mut q = Mat::<c64>::zeros(ma, mb);
    matmul(
        q.as_mut(),
        Accum::Replace,
        g_ac.as_ref(),
        g_cb.as_ref(),
        c64::new(1.0, 0.0),
        Par::Seq,
    );

    let mut im_sum = 0.0f64;
    for (i, &u) in ra.iter().enumerate() {
        for (j, &v) in rb.iter().enumerate() {
            let q_uv = q[(i, j)];
            let g_vu = g[(v, u)];
            im_sum += q_uv.re * g_vu.im + q_uv.im * g_vu.re;
        }
    }
    im_sum
}

/// Exact algebraic atomic-block accelerated triangle flux evaluator for product covers
/// where each patch R_a is an exact disjoint union of elementary blocks B_p (e.g., 64 blocks
/// for 3D L=4 or 16 blocks for 2D L=4).
///
/// Uses the exact trilinear identity:
///   Phi_{abc} = sum_{p in blks(a)} sum_{q in blks(c)} sum_{r in blks(b)} Im(Tr(G_{pq} G_{qr} G_{rp}))
/// exploiting strict alternating symmetry of T(p, q, r) = Im(Tr(G_{pq} G_{qr} G_{rp})).
/// Zero approximation; verified < 1e-13 against `compute_cech_flux_direct_c64` in preflight.
pub fn compute_cech_flux_block_exact(
    res: &BareResolvent,
    patches: &[Vec<usize>],
    blocks: &[Vec<usize>],
    patch_blocks: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    match res {
        BareResolvent::Real { .. } => vec![0.0; s2.len()],
        BareResolvent::Complex { g, .. } => {
            compute_cech_flux_block_exact_c64(g, patches, blocks, patch_blocks, s2)
        }
    }
}

pub fn compute_cech_flux_block_exact_c64(
    g: &Mat<c64>,
    patches: &[Vec<usize>],
    blocks: &[Vec<usize>],
    patch_blocks: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    let nb = blocks.len();
    // Verify exact disjoint union coverage for every patch.
    assert_eq!(patches.len(), patch_blocks.len());
    for (a, p_blks) in patch_blocks.iter().enumerate() {
        let tot: usize = p_blks.iter().map(|&b| blocks[b].len()).sum();
        assert_eq!(tot, patches[a].len(), "Block partition size mismatch on patch {a}");
    }

    // Build all ordered pairs (p < q) with q < nb - 1 and compute T(p, q, r) for all r > q
    // using one BLAS-3 GEMM per (p, q) pair across rayon threads in deterministic order.
    let mut pq_pairs: Vec<(usize, usize)> = Vec::new();
    for p in 0..nb {
        for q in (p + 1)..nb {
            if q + 1 < nb {
                pq_pairs.push((p, q));
            }
        }
    }

    let pair_results: Vec<Vec<(usize, f64)>> = pq_pairs
        .par_iter()
        .map(|&(p, q)| {
            let bp = &blocks[p];
            let bq = &blocks[q];
            let sp = bp.len();
            let sq = bq.len();
            if sp == 0 || sq == 0 {
                return ((q + 1)..nb).map(|r| (r, 0.0)).collect();
            }

            // Stack all r > q horizontally into g_q_rest (size sq x total_r).
            let mut offsets = Vec::with_capacity(nb - q);
            let mut total_r = 0usize;
            for r in (q + 1)..nb {
                offsets.push(total_r);
                total_r += blocks[r].len();
            }
            if total_r == 0 {
                return ((q + 1)..nb).map(|r| (r, 0.0)).collect();
            }

            let mut g_pq = Mat::<c64>::zeros(sp, sq);
            for (i, &u) in bp.iter().enumerate() {
                for (k, &w) in bq.iter().enumerate() {
                    g_pq[(i, k)] = g[(u, w)];
                }
            }
            let mut g_q_rest = Mat::<c64>::zeros(sq, total_r);
            for (idx_r, r) in ((q + 1)..nb).enumerate() {
                let col0 = offsets[idx_r];
                let br = &blocks[r];
                for (j, &v) in br.iter().enumerate() {
                    for (k, &w) in bq.iter().enumerate() {
                        g_q_rest[(k, col0 + j)] = g[(w, v)];
                    }
                }
            }

            let mut prod = Mat::<c64>::zeros(sp, total_r);
            matmul(
                prod.as_mut(),
                Accum::Replace,
                g_pq.as_ref(),
                g_q_rest.as_ref(),
                c64::new(1.0, 0.0),
                Par::Seq,
            );

            let mut out = Vec::with_capacity(nb - q - 1);
            for (idx_r, r) in ((q + 1)..nb).enumerate() {
                let col0 = offsets[idx_r];
                let br = &blocks[r];
                let mut im_sum = 0.0f64;
                for (i, &u) in bp.iter().enumerate() {
                    for (j, &v) in br.iter().enumerate() {
                        let q_uv = prod[(i, col0 + j)];
                        let g_vu = g[(v, u)];
                        im_sum += q_uv.re * g_vu.im + q_uv.im * g_vu.re;
                    }
                }
                out.push((r, im_sum));
            }
            out
        })
        .collect();

    // Populate flat strictly-alternating lookup table T[p * nb * nb + q * nb + r] (size nb^3).
    let mut t_table = vec![0.0f64; nb * nb * nb];
    for (&(p, q), r_vals) in pq_pairs.iter().zip(pair_results.into_iter()) {
        for (r, val) in r_vals {
            // Even permutations: (p,q,r), (q,r,p), (r,p,q) -> +val
            t_table[(p * nb + q) * nb + r] = val;
            t_table[(q * nb + r) * nb + p] = val;
            t_table[(r * nb + p) * nb + q] = val;
            // Odd permutations: (p,r,q), (r,q,p), (q,p,r) -> -val
            t_table[(p * nb + r) * nb + q] = -val;
            t_table[(r * nb + q) * nb + p] = -val;
            t_table[(q * nb + p) * nb + r] = -val;
        }
    }

    // Sum deterministically over (p in blks(a), q in blks(c), r in blks(b)) for each (a, b, c) in s2.
    s2.par_iter()
        .map(|&[a, b, c]| {
            let mut acc = 0.0f64;
            for &p in &patch_blocks[a] {
                let p_off = p * nb;
                for &q in &patch_blocks[c] {
                    let pq_off = (p_off + q) * nb;
                    for &r in &patch_blocks[b] {
                        acc += t_table[pq_off + r];
                    }
                }
            }
            acc
        })
        .collect()
}

/// Verify exact complete-nerve k-fold uniform cover divergence identity:
///   (d_1^T Phi_complete)_{(b,c)} = k * Im(Tr(P_c * G * P_b * G^2))
/// Returns the maximum absolute discrepancy across all pairs b < c.
pub fn verify_uniform_cover_divergence(
    res: &BareResolvent,
    patches: &[Vec<usize>],
    k_fold: f64,
    complete_nerve: &SimplicialNerve,
    phi_complete: &[f64],
    d1t_phi_complete: &[f64],
) -> (f64, f64) {
    assert_eq!(phi_complete.len(), complete_nerve.s2.len());
    assert_eq!(d1t_phi_complete.len(), complete_nerve.s1.len());

    match res {
        BareResolvent::Real { .. } => {
            let max_err = d1t_phi_complete
                .iter()
                .map(|x| x.abs())
                .fold(0.0f64, f64::max);
            (max_err, 0.0)
        }
        BareResolvent::Complex { g, .. } => {
            let n = g.nrows();
            // Compute G^2 once via BLAS-3 matmul.
            let mut g2 = Mat::<c64>::zeros(n, n);
            matmul(
                g2.as_mut(),
                Accum::Replace,
                g.as_ref(),
                g.as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );

            let mut max_err = 0.0f64;
            let mut max_rhs = 0.0f64;
            for (e_idx, &[b, c]) in complete_nerve.s1.iter().enumerate() {
                // Tr(P_c * G * P_b * G^2) = sum_{u in R_c, v in R_b} G[u, v] * G^2[v, u].
                let mut im_sum = 0.0f64;
                for &u in &patches[c] {
                    for &v in &patches[b] {
                        let g_uv = g[(u, v)];
                        let g2_vu = g2[(v, u)];
                        im_sum += g_uv.re * g2_vu.im + g_uv.im * g2_vu.re;
                    }
                }
                let rhs = k_fold * im_sum;
                let err = (d1t_phi_complete[e_idx] - rhs).abs();
                if err > max_err {
                    max_err = err;
                }
                if rhs.abs() > max_rhs {
                    max_rhs = rhs.abs();
                }
            }
            (max_err, max_rhs)
        }
    }
}

/// Report for a single triangle in the Track 2 Non-Abelian U(M_a) gauge-invariance audit.
#[derive(Clone, Debug, Serialize)]
pub struct GaugeInvarianceTriangleReport {
    pub group_label: String,
    pub triangle: [usize; 3],
    pub patch_dim: usize,
    pub max_omega_unitarity_err: f64,
    pub phi_orig: f64,
    pub phi_rot: f64,
    pub phi_abs_err: f64,
    pub holonomy_conj_frob_err: f64,
    pub spec_max_abs_err: f64,
    pub f_frob_norm: f64,
    pub f_min_eig: f64,
    pub f_max_eig: f64,
}

/// Build a deterministic, dense, non-Abelian complex unitary Omega_a = (I - i A_a)(I + i A_a)^{-1}
/// of size m x m with zero PRNGs and verify ||Omega_a^H Omega_a - I||_F < 1e-12.
fn deterministic_dense_unitary(m: usize, seed_idx: usize) -> (Mat<c64>, f64) {
    let mut lhs = Mat::<c64>::zeros(m, m);
    let mut rhs = Mat::<c64>::zeros(m, m);
    let s1 = 0.13 * ((seed_idx + 1) as f64);
    let s2 = 0.17 * ((seed_idx + 2) as f64);

    for i in 0..m {
        let d_val = 0.15 * (((seed_idx + 1 + (i % 7)) as f64) - 3.0);
        // (I + i A)_{ii} = 1 + i d_val, (I - i A)_{ii} = 1 - i d_val
        lhs[(i, i)] = c64::new(1.0, d_val);
        rhs[(i, i)] = c64::new(1.0, -d_val);
        for j in (i + 1)..m {
            let decay = 1.0 / (1.0 + ((j - i) as f64));
            let a_re = (s1 * ((i + j + 1) as f64)).cos() * decay;
            let a_im = (s2 * ((j - i) as f64)).sin() * decay;
            let a_ij = c64::new(a_re, a_im);
            let a_ji = a_ij.conj();
            // i * A_{ij} = (-a_im, a_re)
            let ia_ij = c64::new(-a_ij.im, a_ij.re);
            let ia_ji = c64::new(-a_ji.im, a_ji.re);
            lhs[(i, j)] = ia_ij;
            lhs[(j, i)] = ia_ji;
            rhs[(i, j)] = c64::new(-ia_ij.re, -ia_ij.im);
            rhs[(j, i)] = c64::new(-ia_ji.re, -ia_ji.im);
        }
    }

    // Solve (I + i A) * Omega = (I - i A).
    let lu = lhs.partial_piv_lu();
    let mut omega = rhs;
    lu.solve_in_place(&mut omega);

    // Verify exact unitarity ||Omega^H Omega - I||_F < 1e-12.
    let mut gram = Mat::<c64>::zeros(m, m);
    matmul(
        gram.as_mut(),
        Accum::Replace,
        omega.adjoint(),
        omega.as_ref(),
        c64::new(1.0, 0.0),
        Par::rayon(0),
    );
    let mut err_sq = 0.0f64;
    for i in 0..m {
        for j in 0..m {
            let mut v = gram[(i, j)];
            if i == j {
                v.re -= 1.0;
            }
            err_sq += v.re * v.re + v.im * v.im;
        }
    }
    let u_err = err_sq.sqrt();
    assert!(
        u_err < 1e-12,
        "Dense unitary Omega_{seed_idx} error = {u_err:.3e} >= 1e-12"
    );
    (omega, u_err)
}

/// Direct Non-Abelian U(M_a) local gauge-invariance audit on K patches and specified triangles.
/// Explicitly forms V_a' = V_a * Omega_a, computes full M_a x M_a skew-Hermitian curvature
/// operators F_{abc} and F'_{abc} = (W - W^H)/(2i), and verifies both |Phi' - Phi| < 1e-12
/// and max_k |eig_k(F') - eig_k(F)| < 1e-12 across all M_a eigenvalues.
pub fn audit_nonabelian_gauge_invariance(
    group_label: &str,
    g: &Mat<c64>,
    patches: &[Vec<usize>],
    triangles: &[[usize; 3]],
) -> Vec<GaugeInvarianceTriangleReport> {
    let n = g.nrows();
    let k = patches.len();
    let mut omegas: Vec<Mat<c64>> = Vec::with_capacity(k);
    let mut max_omega_err = 0.0f64;
    for a in 0..k {
        let (om, err) = deterministic_dense_unitary(patches[a].len(), a);
        if err > max_omega_err {
            max_omega_err = err;
        }
        omegas.push(om);
    }

    // Explicitly form dense rotated isometric frames V'_a = V_a * Omega_a (size N x M_a).
    let mut v_rot: Vec<Mat<c64>> = Vec::with_capacity(k);
    for a in 0..k {
        let ma = patches[a].len();
        let mut vr = Mat::<c64>::zeros(n, ma);
        for (r, &u) in patches[a].iter().enumerate() {
            for c in 0..ma {
                vr[(u, c)] = omegas[a][(r, c)];
            }
        }
        v_rot.push(vr);
    }

    let mut reports = Vec::with_capacity(triangles.len());
    for &[a, b, c] in triangles {
        let ma = patches[a].len();
        let mb = patches[b].len();
        let mc = patches[c].len();

        // Bare links S_{ac}, S_{cb}, S_{ba}
        let extract = |r_rows: &[usize], r_cols: &[usize]| -> Mat<c64> {
            let mut m = Mat::<c64>::zeros(r_rows.len(), r_cols.len());
            for (i, &u) in r_rows.iter().enumerate() {
                for (j, &v) in r_cols.iter().enumerate() {
                    m[(i, j)] = g[(u, v)];
                }
            }
            m
        };
        let s_ac = extract(&patches[a], &patches[c]);
        let s_cb = extract(&patches[c], &patches[b]);
        let s_ba = extract(&patches[b], &patches[a]);

        let mut tmp = Mat::<c64>::zeros(ma, mb);
        matmul(
            tmp.as_mut(),
            Accum::Replace,
            s_ac.as_ref(),
            s_cb.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut w_orig = Mat::<c64>::zeros(ma, ma);
        matmul(
            w_orig.as_mut(),
            Accum::Replace,
            tmp.as_ref(),
            s_ba.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );

        // Rotated links S'_{xy} = (V'_x)^H * G * V'_y directly from rotated frames.
        let rot_link = |x: usize, y: usize| -> Mat<c64> {
            let mut g_vy = Mat::<c64>::zeros(n, patches[y].len());
            matmul(
                g_vy.as_mut(),
                Accum::Replace,
                g.as_ref(),
                v_rot[y].as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );
            let mut s_xy = Mat::<c64>::zeros(patches[x].len(), patches[y].len());
            matmul(
                s_xy.as_mut(),
                Accum::Replace,
                v_rot[x].adjoint(),
                g_vy.as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );
            s_xy
        };
        let sp_ac = rot_link(a, c);
        let sp_cb = rot_link(c, b);
        let sp_ba = rot_link(b, a);

        let mut tmpp = Mat::<c64>::zeros(ma, mb);
        matmul(
            tmpp.as_mut(),
            Accum::Replace,
            sp_ac.as_ref(),
            sp_cb.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut w_rot = Mat::<c64>::zeros(ma, ma);
        matmul(
            w_rot.as_mut(),
            Accum::Replace,
            tmpp.as_ref(),
            sp_ba.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );

        // Check exact conjugation W'_{abc} = Omega_a^H * W_{abc} * Omega_a.
        let mut w_om = Mat::<c64>::zeros(ma, ma);
        matmul(
            w_om.as_mut(),
            Accum::Replace,
            w_orig.as_ref(),
            omegas[a].as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut conj_w = Mat::<c64>::zeros(ma, ma);
        matmul(
            conj_w.as_mut(),
            Accum::Replace,
            omegas[a].adjoint(),
            w_om.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut conj_sq = 0.0f64;
        let mut w_frob_sq = 0.0f64;
        for i in 0..ma {
            for j in 0..ma {
                let wij = w_orig[(i, j)];
                w_frob_sq += wij.re * wij.re + wij.im * wij.im;
                let d = w_rot[(i, j)] - conj_w[(i, j)];
                conj_sq += d.re * d.re + d.im * d.im;
            }
        }
        let holonomy_conj_frob_err = conj_sq.sqrt();
        let w_frob = w_frob_sq.sqrt().max(1.0);
        assert!(
            holonomy_conj_frob_err / w_frob < 1e-12,
            "Gauge conjugation rel err = {:.3e} (abs={holonomy_conj_frob_err:.3e}, ||W||_F={w_frob:.3e}) >= 1e-12",
            holonomy_conj_frob_err / w_frob
        );

        // Scalar traces Phi = Im(Tr(W)) and Hermitian curvature operators F = (W - W^H)/(2i).
        let mut phi_orig = 0.0f64;
        let mut phi_rot = 0.0f64;
        let mut f_orig = Mat::<c64>::zeros(ma, ma);
        let mut f_rot = Mat::<c64>::zeros(ma, ma);
        let mut f_frob_sq = 0.0f64;
        for i in 0..ma {
            phi_orig += w_orig[(i, i)].im;
            phi_rot += w_rot[(i, i)].im;
            for j in 0..ma {
                // (z - w*) / (2i) = ((z.im + w.im)/2, -(z.re - w.re)/2)
                let d0 = w_orig[(i, j)] - w_orig[(j, i)].conj();
                let f0 = c64::new(0.5 * d0.im, -0.5 * d0.re);
                f_orig[(i, j)] = f0;
                f_frob_sq += f0.re * f0.re + f0.im * f0.im;

                let d1 = w_rot[(i, j)] - w_rot[(j, i)].conj();
                f_rot[(i, j)] = c64::new(0.5 * d1.im, -0.5 * d1.re);
            }
        }
        let phi_abs_err = (phi_rot - phi_orig).abs();
        assert!(
            phi_abs_err < 1e-12,
            "Gauge scalar flux err = {phi_abs_err:.3e} >= 1e-12"
        );

        let mut e0 = f_orig
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("EVD of F_orig failed");
        let mut e1 = f_rot
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("EVD of F_rot failed");
        e0.sort_by(f64::total_cmp);
        e1.sort_by(f64::total_cmp);
        let spec_max_abs_err = e0
            .iter()
            .zip(e1.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max);
        assert!(
            spec_max_abs_err < 1e-12,
            "Gauge spectrum err = {spec_max_abs_err:.3e} >= 1e-12"
        );

        let _ = mc;
        reports.push(GaugeInvarianceTriangleReport {
            group_label: group_label.to_string(),
            triangle: [a, b, c],
            patch_dim: ma,
            max_omega_unitarity_err: max_omega_err,
            phi_orig,
            phi_rot,
            phi_abs_err,
            holonomy_conj_frob_err,
            spec_max_abs_err,
            f_frob_norm: f_frob_sq.sqrt(),
            f_min_eig: e0[0],
            f_max_eig: e0[ma - 1],
        });
    }
    reports
}
