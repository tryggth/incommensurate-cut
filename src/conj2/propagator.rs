use faer::linalg::solvers::Solve;
use faer::{c64, Mat};
use rayon::prelude::*;

use crate::conj2::weyl::InducedSparseGraph;

/// Pre-registered rational Cayley step parameter tau = 1/2 (exact Q(i) dynamics).
pub const CAYLEY_TAU: f64 = 0.5;
/// CG stopping tolerance (relative residual < 2e-15 -> < 1e-14 true residual, hard assert < 1e-13).
pub const CG_REL_TOL: f64 = 2e-15;
pub const CG_HARD_ASSERT_TOL: f64 = 1e-13;
pub const CG_MAX_ITERS: usize = 250;
/// Maximum allowed unitarity drift | ||psi_n||_2 - 1.0 | over entire trajectory.
pub const MAX_UNITARITY_DRIFT: f64 = 1e-12;
/// Chebyshev expansion order for continuous-time exp(-i * dt * H) cross-check (dt = 1.0, E_max = 6.0).
pub const CHEB_ORDER: usize = 40;
pub const CHEB_E_MAX: f64 = 6.0;

/// Diagnostics returned by one CG rational Cayley step.
#[derive(Clone, Copy, Debug)]
pub struct CgStepStats {
    pub iters: usize,
    pub rel_residual: f64,
    pub norm_after: f64,
}

/// Deterministic, bit-reproducible sparse Hermitian matrix-vector product y = H * x.
/// Parallelized over disjoint output chunks so floating-point summation order is 100% deterministic.
pub fn apply_h_c64(graph: &InducedSparseGraph, x: &[c64], y: &mut [c64]) {
    let n = graph.dim;
    assert_eq!(x.len(), n);
    assert_eq!(y.len(), n);

    if n < 4096 {
        for u in 0..n {
            let d = graph.deg[u] as usize;
            let idx = &graph.adj_idx[u];
            let w = &graph.adj_w[u];
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for k in 0..d {
                let xv = x[idx[k]];
                let wk = w[k];
                re += wk.re * xv.re - wk.im * xv.im;
                im += wk.re * xv.im + wk.im * xv.re;
            }
            y[u] = c64::new(re, im);
        }
    } else {
        let deg = &graph.deg;
        let adj_idx = &graph.adj_idx;
        let adj_w = &graph.adj_w;
        y.par_chunks_mut(512).enumerate().for_each(|(chunk_id, y_chunk)| {
            let base = chunk_id * 512;
            for (offset, y_slot) in y_chunk.iter_mut().enumerate() {
                let u = base + offset;
                let d = deg[u] as usize;
                let idx = &adj_idx[u];
                let w = &adj_w[u];
                let mut re = 0.0f64;
                let mut im = 0.0f64;
                for k in 0..d {
                    let xv = x[idx[k]];
                    let wk = w[k];
                    re += wk.re * xv.re - wk.im * xv.im;
                    im += wk.re * xv.im + wk.im * xv.re;
                }
                *y_slot = c64::new(re, im);
            }
        });
    }
}

/// Apply Hermitian positive-definite normal operator A * x = (I + tau^2 * H^2) * x.
#[inline]
pub fn apply_normal_hpd(
    graph: &InducedSparseGraph,
    tau2: f64,
    x: &[c64],
    tmp: &mut [c64],
    out: &mut [c64],
) {
    apply_h_c64(graph, x, tmp);
    apply_h_c64(graph, tmp, out);
    for u in 0..graph.dim {
        out[u] = c64::new(x[u].re + tau2 * out[u].re, x[u].im + tau2 * out[u].im);
    }
}

/// Deterministic sequential squared l2 norm sum_u |v_u|^2 (bit-identical across runs).
#[inline]
pub fn norm_sq_c64(v: &[c64]) -> f64 {
    let mut s = 0.0f64;
    for z in v {
        s += z.re * z.re + z.im * z.im;
    }
    s
}

/// Deterministic sequential Hermitian inner product <a, b> = sum_u a_u^* * b_u.
#[inline]
pub fn dot_hermitian(a: &[c64], b: &[c64]) -> c64 {
    let mut re = 0.0f64;
    let mut im = 0.0f64;
    for (za, zb) in a.iter().zip(b.iter()) {
        re += za.re * zb.re + za.im * zb.im;
        im += za.re * zb.im - za.im * zb.re;
    }
    c64::new(re, im)
}

/// Reusable workspace for zero-allocation matrix-free CG Cayley stepping.
pub struct CgWorkspace {
    pub b: Vec<c64>,
    pub h1: Vec<c64>,
    pub h2: Vec<c64>,
    pub r: Vec<c64>,
    pub p: Vec<c64>,
    pub ap: Vec<c64>,
    pub tmp: Vec<c64>,
}

impl CgWorkspace {
    pub fn new(dim: usize) -> Self {
        let z = c64::new(0.0, 0.0);
        Self {
            b: vec![z; dim],
            h1: vec![z; dim],
            h2: vec![z; dim],
            r: vec![z; dim],
            p: vec![z; dim],
            ap: vec![z; dim],
            tmp: vec![z; dim],
        }
    }
}

/// Exact rational Q(i) Cayley unitary step:
///   psi_{n+1} = (I - i*tau*H)(I + i*tau*H)^{-1} psi_n
/// solved via Hermitian positive-definite normal equation:
///   (I + tau^2 * H^2) psi_{n+1} = (I - i*tau*H)^2 psi_n
/// with ZERO transcendental functions.
pub fn cayley_step_cg(
    graph: &InducedSparseGraph,
    tau: f64,
    psi_in: &[c64],
    psi_out: &mut [c64],
    ws: &mut CgWorkspace,
) -> CgStepStats {
    let n = graph.dim;
    let tau2 = tau * tau;

    // RHS: b = (I - i*tau*H)^2 psi_in = psi_in - 2*i*tau*(H*psi_in) - tau^2*(H^2*psi_in)
    apply_h_c64(graph, psi_in, &mut ws.h1);
    apply_h_c64(graph, &ws.h1, &mut ws.h2);
    for u in 0..n {
        let p0 = psi_in[u];
        let p1 = ws.h1[u];
        let p2 = ws.h2[u];
        // -i * (a + i b) = b - i a
        ws.b[u] = c64::new(
            p0.re + 2.0 * tau * p1.im - tau2 * p2.re,
            p0.im - 2.0 * tau * p1.re - tau2 * p2.im,
        );
    }

    let b_norm = norm_sq_c64(&ws.b).sqrt();
    assert!(b_norm > 0.0, "Zero RHS vector in cayley_step_cg");

    // Deterministic warm start: x_0 = psi_in; A * x_0 = psi_in + tau^2 * h2 (already computed!)
    psi_out.copy_from_slice(psi_in);
    for u in 0..n {
        let ax0 = c64::new(
            psi_in[u].re + tau2 * ws.h2[u].re,
            psi_in[u].im + tau2 * ws.h2[u].im,
        );
        let ru = c64::new(ws.b[u].re - ax0.re, ws.b[u].im - ax0.im);
        ws.r[u] = ru;
        ws.p[u] = ru;
    }

    let mut rz_old = norm_sq_c64(&ws.r);
    let mut iters = 0usize;
    let mut rel_res = rz_old.sqrt() / b_norm;

    while rel_res >= CG_REL_TOL && iters < CG_MAX_ITERS {
        apply_normal_hpd(graph, tau2, &ws.p, &mut ws.tmp, &mut ws.ap);
        let p_ap = dot_hermitian(&ws.p, &ws.ap);
        debug_assert!(
            p_ap.im.abs() <= 1e-10 * p_ap.re.abs().max(1.0),
            "Non-real <p, Ap> = ({}, {})",
            p_ap.re,
            p_ap.im
        );
        let alpha = rz_old / p_ap.re;

        for u in 0..n {
            psi_out[u] = c64::new(
                psi_out[u].re + alpha * ws.p[u].re,
                psi_out[u].im + alpha * ws.p[u].im,
            );
            ws.r[u] = c64::new(
                ws.r[u].re - alpha * ws.ap[u].re,
                ws.r[u].im - alpha * ws.ap[u].im,
            );
        }

        let rz_new = norm_sq_c64(&ws.r);
        iters += 1;
        rel_res = rz_new.sqrt() / b_norm;
        if rel_res < CG_REL_TOL {
            break;
        }
        let beta = rz_new / rz_old;
        for u in 0..n {
            ws.p[u] = c64::new(
                ws.r[u].re + beta * ws.p[u].re,
                ws.r[u].im + beta * ws.p[u].im,
            );
        }
        rz_old = rz_new;
    }

    // Recompute exact true residual ||A * psi_out - b||_2 / ||b||_2 to rule out CG drift.
    apply_normal_hpd(graph, tau2, psi_out, &mut ws.tmp, &mut ws.ap);
    let mut true_res_sq = 0.0f64;
    for u in 0..n {
        let dr = ws.ap[u].re - ws.b[u].re;
        let di = ws.ap[u].im - ws.b[u].im;
        true_res_sq += dr * dr + di * di;
    }
    let true_rel_res = true_res_sq.sqrt() / b_norm;
    assert!(
        true_rel_res < CG_HARD_ASSERT_TOL,
        "CG rational Cayley step failed tolerance: rel_res={true_rel_res:e} after {iters} iters"
    );

    let norm_after = norm_sq_c64(psi_out).sqrt();
    CgStepStats {
        iters,
        rel_residual: true_rel_res,
        norm_after,
    }
}

/// Build the exact dense M x M rational Cayley unitary matrix:
///   U_tau = (I - i*tau*H) * (I + i*tau*H)^{-1} = (I + i*tau*H)^{-1} * (I - i*tau*H)
/// via faer partial-pivoting LU solve, returning (U_tau, unitarity_err_frob).
pub fn build_dense_cayley_unitary(graph: &InducedSparseGraph, tau: f64) -> (Mat<c64>, f64) {
    let n = graph.dim;
    let mut lhs = Mat::<c64>::zeros(n, n);
    let mut rhs = Mat::<c64>::zeros(n, n);
    for u in 0..n {
        lhs[(u, u)] = c64::new(1.0, 0.0);
        rhs[(u, u)] = c64::new(1.0, 0.0);
        let d = graph.deg[u] as usize;
        for k in 0..d {
            let v = graph.adj_idx[u][k];
            let w = graph.adj_w[u][k];
            // i * tau * (a + i b) = -tau*b + i*(tau*a)
            let itw = c64::new(-tau * w.im, tau * w.re);
            lhs[(u, v)] = itw;
            rhs[(u, v)] = c64::new(-itw.re, -itw.im);
        }
    }

    let lu = lhs.partial_piv_lu();
    lu.solve_in_place(&mut rhs);
    let u_tau = rhs;

    // Verify exact unitarity ||U^H * U - I||_F < 1e-12.
    let uhu = u_tau.adjoint() * &u_tau;
    let mut err_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = uhu[(i, j)];
            let dr = if i == j { z.re - 1.0 } else { z.re };
            let di = z.im;
            err_sq += dr * dr + di * di;
        }
    }
    let unitarity_err = err_sq.sqrt();
    assert!(
        unitarity_err < 1e-12,
        "Dense Cayley unitary error {unitarity_err:e} >= 1e-12"
    );
    (u_tau, unitarity_err)
}

/// Exact Bessel function of the first kind J_k(z) via convergent alternating series.
/// Accurate to full f64 precision for z <= 10.0 and k = 0..=CHEB_ORDER.
pub fn bessel_j_series(k: usize, z: f64) -> f64 {
    let half_z = 0.5 * z;
    // Start with term m = 0: (z/2)^k / k!
    let mut term = 1.0f64;
    for j in 1..=k {
        term *= half_z / (j as f64);
    }
    let mut sum = term;
    let neg_hz2 = -(half_z * half_z);
    for m in 1..=80usize {
        term *= neg_hz2 / ((m as f64) * ((m + k) as f64));
        sum += term;
        if term.abs() <= 1e-17 * sum.abs().max(1e-300) {
            break;
        }
    }
    sum
}

/// Precomputed coefficients c_k = (2 - delta_{k,0}) * (-i)^k * J_k(E_max * dt) for Chebyshev exp(-i*dt*H).
pub fn chebyshev_coeffs(dt: f64, e_max: f64, order: usize) -> Vec<c64> {
    let z = e_max * dt;
    let mut coeffs = Vec::with_capacity(order + 1);
    for k in 0..=order {
        let weight = if k == 0 { 1.0 } else { 2.0 };
        let jv = weight * bessel_j_series(k, z);
        // (-i)^k cycles: 1, -i, -1, +i
        let phase = match k % 4 {
            0 => c64::new(jv, 0.0),
            1 => c64::new(0.0, -jv),
            2 => c64::new(-jv, 0.0),
            3 => c64::new(0.0, jv),
            _ => unreachable!(),
        };
        coeffs.push(phase);
    }
    coeffs
}

/// Exact K-term Chebyshev continuous-time step: psi_out = exp(-i * dt * H) psi_in.
pub fn chebyshev_step_c64(
    graph: &InducedSparseGraph,
    coeffs: &[c64],
    e_max: f64,
    psi_in: &[c64],
    psi_out: &mut [c64],
    t_prev: &mut [c64],
    t_curr: &mut [c64],
    t_next: &mut [c64],
) -> f64 {
    let n = graph.dim;
    let inv_e = 1.0 / e_max;

    // T_0 = psi_in
    t_prev.copy_from_slice(psi_in);
    let c0 = coeffs[0];
    for u in 0..n {
        psi_out[u] = c64::new(
            c0.re * t_prev[u].re - c0.im * t_prev[u].im,
            c0.re * t_prev[u].im + c0.im * t_prev[u].re,
        );
    }

    if coeffs.len() == 1 {
        return norm_sq_c64(psi_out).sqrt();
    }

    // T_1 = (H / E_max) psi_in
    apply_h_c64(graph, t_prev, t_curr);
    for u in 0..n {
        t_curr[u] = c64::new(t_curr[u].re * inv_e, t_curr[u].im * inv_e);
    }
    let c1 = coeffs[1];
    for u in 0..n {
        let z = t_curr[u];
        psi_out[u] = c64::new(
            psi_out[u].re + c1.re * z.re - c1.im * z.im,
            psi_out[u].im + c1.re * z.im + c1.im * z.re,
        );
    }

    let two_inv_e = 2.0 * inv_e;
    for &ck in &coeffs[2..] {
        // T_{k} = 2 * H_tilde * T_{k-1} - T_{k-2}
        apply_h_c64(graph, t_curr, t_next);
        for u in 0..n {
            let z = c64::new(
                two_inv_e * t_next[u].re - t_prev[u].re,
                two_inv_e * t_next[u].im - t_prev[u].im,
            );
            t_next[u] = z;
            psi_out[u] = c64::new(
                psi_out[u].re + ck.re * z.re - ck.im * z.im,
                psi_out[u].im + ck.re * z.im + ck.im * z.re,
            );
        }
        t_prev.copy_from_slice(t_curr);
        t_curr.copy_from_slice(t_next);
    }

    norm_sq_c64(psi_out).sqrt()
}
