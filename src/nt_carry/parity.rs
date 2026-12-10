use std::collections::{BTreeSet, HashMap};

use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::{c64, Accum, Mat, MatRef, Par, Side};
use rayon::prelude::*;
use serde::Serialize;

use crate::core::linalg::{symmetrize_hermitian_c64, verify_evd_c64, verify_evd_f64};
use crate::nt_carry::graphs::{
    add_hermitian_edge, canonicalize_and_verify_adj, compute_boundary_telemetry,
    connected_components_r, GraphTelemetry, NtGraph,
};
use crate::nt_carry::round2::verified_evd_from_dense_c64;
use crate::part4_cech_hodge::covers::{dot_f64, verify_uniform_cover};
use crate::part4_cech_hodge::hodge::{HodgeDecompositionReport, HodgeEngine, HodgeVectors};
use crate::part4_cech_hodge::spectral::{weights_pv, PoleStats, VerifiedHermitianEvd};

/// Canonical 8-prime divisibility cover `R_div` over `{2, 3, 5, 7, 11, 13, 17, 19}`.
pub const DIVISIBILITY_COVER_PRIMES: [usize; 8] = [2, 3, 5, 7, 11, 13, 17, 19];

/// Four primes strictly above `z_max = floor(6144^{1/3}) = 18` for `S3_crt_hi`.
pub const CRT_HI_PRIMES: [usize; 4] = [19, 23, 29, 31];

/// Exact integer arithmetic sieve computing `spf`, `Ω`, `μ`, `φ`, and sorted primes up to `limit`.
#[derive(Clone, Debug)]
pub struct ArithSieve {
    pub limit: usize,
    pub spf: Vec<usize>,
    pub omega: Vec<usize>,
    pub mu: Vec<i8>,
    pub phi: Vec<usize>,
    pub primes: Vec<usize>,
}

impl ArithSieve {
    pub fn new(limit: usize) -> Self {
        let mut spf = vec![0usize; limit + 1];
        let mut omega = vec![0usize; limit + 1];
        let mut mu = vec![0i8; limit + 1];
        let mut phi = vec![0usize; limit + 1];
        let mut primes = Vec::new();

        if limit >= 1 {
            mu[1] = 1;
            phi[1] = 1;
        }
        for i in 2..=limit {
            if spf[i] == 0 {
                spf[i] = i;
                primes.push(i);
                omega[i] = 1;
                mu[i] = -1;
                phi[i] = i - 1;
            }
            for &p in &primes {
                let prod = i.saturating_mul(p);
                if prod > limit || p > spf[i] {
                    break;
                }
                spf[prod] = p;
                omega[prod] = omega[i] + 1;
                if i % p == 0 {
                    mu[prod] = 0;
                    phi[prod] = phi[i] * p;
                    break;
                } else {
                    mu[prod] = -mu[i];
                    phi[prod] = phi[i] * (p - 1);
                }
            }
        }

        Self {
            limit,
            spf,
            omega,
            mu,
            phi,
            primes,
        }
    }
}

/// Exact Mertens function `M(X) = sum_{n=1}^X mu(n)`.
pub fn mertens_sum(sieve: &ArithSieve, x: usize) -> i64 {
    assert!(x <= sieve.limit, "x={x} exceeds sieve limit {}", sieve.limit);
    (1..=x).map(|n| sieve.mu[n] as i64).sum()
}

/// Exact combinatorial reduced Euler characteristic `1 - chi(N_div(X))` computed directly by
/// enumerating all non-empty squarefree prime simplices `sigma` with `prod_{p in sigma} p <= X`.
pub fn exact_divisibility_nerve_reduced_euler(sieve: &ArithSieve, x: usize) -> i64 {
    assert!(x >= 1 && x <= sieve.limit, "Invalid x={x}");
    let primes: Vec<usize> = sieve.primes.iter().copied().filter(|&p| p <= x).collect();
    fn dfs(idx: usize, cur_prod: usize, depth: usize, x: usize, primes: &[usize]) -> i64 {
        let mut acc = 0i64;
        for j in idx..primes.len() {
            let p = primes[j];
            if cur_prod > x / p {
                break;
            }
            let next_prod = cur_prod * p;
            let next_depth = depth + 1;
            // Contribution (-1)^{|sigma| - 1} for this non-empty simplex.
            let sign = if (next_depth - 1) % 2 == 0 { 1 } else { -1 };
            acc += sign;
            acc += dfs(j + 1, next_prod, next_depth, x, primes);
        }
        acc
    }
    let chi = dfs(0, 1, 0, x, &primes);
    1 - chi
}

#[inline]
pub fn gcd_usize(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

#[inline]
pub fn lcm_usize(a: usize, b: usize) -> usize {
    (a / gcd_usize(a, b)) * b
}

/// Build `F_Eratosthenes_SqrtN`: vertices `V = {1..=2M}`, interior `R_M = {1..=M}`,
/// additive edges `n <-> n+1` (`+1`), and chiral prime edges `n -> p * n` (`+i/-i`) for all primes
/// `p <= floor(sqrt(2M))` with `p * n <= 2M`.
pub fn build_eratosthenes_sqrtn(m_interior: usize) -> NtGraph {
    assert!(m_interior >= 4, "M must be >= 4, got {m_interior}");
    let n_total = 2 * m_interior;
    let sieve = ArithSieve::new(n_total);
    let mut p_max = (n_total as f64).sqrt().floor() as usize;
    while (p_max + 1) * (p_max + 1) <= n_total {
        p_max += 1;
    }
    while p_max * p_max > n_total {
        p_max -= 1;
    }
    let primes_u32: Vec<u32> = sieve
        .primes
        .iter()
        .copied()
        .filter(|&p| p <= p_max)
        .map(|p| p as u32)
        .collect();

    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    let mut mult_crossing_r = vec![false; m_interior];

    for n in 1..=n_total {
        let u = n - 1;
        if n < n_total {
            add_hermitian_edge(&mut raw, u, n, c64::new(1.0, 0.0));
        }
        for &p_u32 in &primes_u32 {
            let p = p_u32 as usize;
            let pn = n * p;
            if pn <= n_total {
                let v = pn - 1;
                add_hermitian_edge(&mut raw, u, v, c64::new(0.0, 1.0));
                if u < m_interior && v >= m_interior {
                    mult_crossing_r[u] = true;
                }
            }
        }
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
    let x_m_bits = 64 - (m_interior as u64).leading_zeros();

    NtGraph {
        condition: "F_Eratosthenes_SqrtN".to_string(),
        primes: primes_u32.clone(),
        n_total,
        m_interior,
        adj,
        exps: Vec::new(),
        telemetry: GraphTelemetry {
            condition: "F_Eratosthenes_SqrtN".to_string(),
            primes: primes_u32,
            n_total,
            m_interior,
            x_m_bits,
            x_m_ln: (m_interior as f64).ln(),
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime: Vec::new(),
            mean_ord_l1_jump: 0.0,
        },
    }
}

/// Exact total prime multiplicity `Omega(x)` per vertex `u in 0..n_total`.
pub fn omega_for_graph(graph: &NtGraph) -> Vec<usize> {
    if graph.condition.starts_with("F_Eratosthenes") {
        let sieve = ArithSieve::new(graph.n_total);
        (1..=graph.n_total).map(|n| sieve.omega[n]).collect()
    } else {
        assert_eq!(
            graph.exps.len(),
            graph.n_total,
            "Missing exponent vectors for {}",
            graph.condition
        );
        graph
            .exps
            .iter()
            .map(|e| e.iter().map(|&x| x as usize).sum())
            .collect()
    }
}

/// Bulk Chowla equal-parity bridge fraction `#{k < M-1 : lambda(x_k) == lambda(x_{k+1})} / (M - 1)`.
pub fn rho_chowla_bulk(omega: &[usize], m_interior: usize) -> f64 {
    assert!(m_interior >= 2 && omega.len() >= m_interior);
    let mut same = 0usize;
    for k in 0..(m_interior - 1) {
        if omega[k] % 2 == omega[k + 1] % 2 {
            same += 1;
        }
    }
    (same as f64) / ((m_interior - 1) as f64)
}

/// Build Chowla equal-parity dialed graph `H(kappa) = H_- + kappa * H_+`, where `H_-` flips
/// `Omega(v) mod 2` and `H_+` preserves `Omega(v) mod 2`.
pub fn build_chowla_dial_graph(base: &NtGraph, omega: &[usize], kappa: f64) -> NtGraph {
    let n = base.n_total;
    let m = base.m_interior;
    assert_eq!(omega.len(), n);

    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n];
    let mut mult_crossing_r = vec![false; m];

    for u in 0..n {
        for &(v, w) in &base.adj[u] {
            let scaled = if omega[u] % 2 != omega[v] % 2 {
                w
            } else {
                c64::new(w.re * kappa, w.im * kappa)
            };
            if scaled.re.abs() > 1e-15 || scaled.im.abs() > 1e-15 {
                raw[u].push((v, scaled));
                if u < m && v >= m && scaled.im.abs() > 1e-12 {
                    mult_crossing_r[u] = true;
                }
            }
        }
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m, n, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m, &adj);
    let cond = format!("{}_kappa_{:.2}", base.condition, kappa);
    let mut telemetry = base.telemetry.clone();
    telemetry.condition = cond.clone();
    telemetry.d_boundary_r = d_boundary_r;
    telemetry.d_mult_boundary_r = d_mult_boundary_r;
    telemetry.d_boundary_e = d_boundary_e;
    telemetry.cut_edges = cut_edges;
    telemetry.num_components_r = num_components_r;
    telemetry.gcc_size_r = gcc_r.len();

    NtGraph {
        condition: cond,
        primes: base.primes.clone(),
        n_total: n,
        m_interior: m,
        adj,
        exps: base.exps.clone(),
        telemetry,
    }
}

/// Exact integer cube root `z = floor(M^{1/3})`.
pub fn selberg_sieve_level(m_interior: usize) -> usize {
    let mut z = (m_interior as f64).cbrt().floor() as usize;
    while (z + 1) * (z + 1) * (z + 1) <= m_interior {
        z += 1;
    }
    while z * z * z > m_interior {
        z -= 1;
    }
    z
}

/// Exact deterministic Selberg upper-bound sieve data at level `z = floor(M^{1/3})`.
#[derive(Clone, Debug, Serialize)]
pub struct SelbergSieveData {
    pub m_interior: usize,
    pub z: usize,
    pub j_z: f64,
    pub rho: Vec<f64>,
    pub weights: Vec<f64>,
}

/// Compute KKT-optimal Selberg upper-bound sieve weights `w_n^{Sel} = (sum_{d|n, d<=z} rho_d)^2`
/// where `rho_d = mu(d) * (d / phi(d)) / J(z) * sum_{r <= z/d, gcd(r,d)=1} mu(r)^2 / phi(r)`.
pub fn compute_selberg_sieve(m_interior: usize, sieve: &ArithSieve) -> SelbergSieveData {
    assert!(m_interior <= sieve.limit);
    let z = selberg_sieve_level(m_interior);
    let mut j_z = 0.0f64;
    for m in 1..=z {
        if sieve.mu[m] != 0 {
            j_z += 1.0 / (sieve.phi[m] as f64);
        }
    }

    let mut rho = vec![0.0f64; z + 1];
    for d in 1..=z {
        if sieve.mu[d] == 0 {
            continue;
        }
        let mut sum_r = 0.0f64;
        for r in 1..=(z / d) {
            if sieve.mu[r] != 0 && gcd_usize(r, d) == 1 {
                sum_r += 1.0 / (sieve.phi[r] as f64);
            }
        }
        rho[d] = (sieve.mu[d] as f64) * ((d as f64) / (sieve.phi[d] as f64)) * sum_r / j_z;
    }

    let mut weights = Vec::with_capacity(m_interior);
    for n in 1..=m_interior {
        let mut s = 0.0f64;
        for d in 1..=z.min(n) {
            if n % d == 0 {
                s += rho[d];
            }
        }
        weights.push(s * s);
    }

    SelbergSieveData {
        m_interior,
        z,
        j_z,
        rho,
        weights,
    }
}

/// Deterministic 4-fold `S^3` mod-60 residue cover on `{1..=M}` (`u = n - 1`), coprime to sieve structure.
pub fn build_s3_mod60_cover(m_interior: usize) -> Vec<Vec<usize>> {
    assert!(m_interior >= 16);
    let mut patches = vec![Vec::new(); 8];
    for u in 0..m_interior {
        let n = u + 1;
        let b0 = usize::from((n % 4) >= 2);
        let b1 = usize::from((n % 6) >= 3);
        let m5 = if n % 5 == 0 {
            (n / 5) % 4
        } else {
            (n % 5) - 1
        };
        let s = b0 | (b1 << 1) | (m5 << 2);
        for bit in 0..4usize {
            let p_idx = 2 * bit + ((s >> bit) & 1);
            patches[p_idx].push(u);
        }
    }
    verify_uniform_cover(m_interior, &patches, 4);
    patches
}

/// Build the 8-prime divisibility cover `R_div` (`p in {2, 3, 5, 7, 11, 13, 17, 19}`) on `{1..=M}`.
pub fn build_divisibility_cover_8primes(m_interior: usize) -> Vec<Vec<usize>> {
    let mut patches = vec![Vec::new(); DIVISIBILITY_COVER_PRIMES.len()];
    for (p_idx, &p) in DIVISIBILITY_COVER_PRIMES.iter().enumerate() {
        for u in 0..m_interior {
            let n = u + 1;
            if n % p == 0 {
                patches[p_idx].push(u);
            }
        }
    }
    patches
}

/// Deterministic 4-fold `S^3` CRT half-residue cover on `{1..=M}` using `[19, 23, 29, 31]`,
/// strictly coprime to all sieve primes `p <= 18`.
pub fn build_s3_crt_hi_cover(m_interior: usize) -> Vec<Vec<usize>> {
    let mut patches = vec![Vec::new(); 8];
    for u in 0..m_interior {
        let n = u + 1;
        for (axis, &q) in CRT_HI_PRIMES.iter().enumerate() {
            let r = n % q;
            if r <= (q - 1) / 2 {
                patches[2 * axis].push(u);
            } else {
                patches[2 * axis + 1].push(u);
            }
        }
    }
    verify_uniform_cover(m_interior, &patches, 4);
    patches
}

/// Shifted 8-prime divisibility cover `R_div_shift`: `R_p^{(+1)} = {n in 1..=M : p | (n + 1)}`
/// for `p in {2, 3, 5, 7, 11, 13, 17, 19}`.
pub fn build_divisibility_cover_shifted_8primes(m_interior: usize) -> Vec<Vec<usize>> {
    let mut patches = vec![Vec::new(); DIVISIBILITY_COVER_PRIMES.len()];
    for (p_idx, &p) in DIVISIBILITY_COVER_PRIMES.iter().enumerate() {
        for u in 0..m_interior {
            let n = u + 1;
            if (n + 1) % p == 0 {
                patches[p_idx].push(u);
            }
        }
    }
    patches
}

/// Track C arithmetic observable weighting kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WeightingKind {
    Uniform,
    SelbergSieve,
    PrimesOmega1,
    SemiprimesOmega2,
    LiouvilleSigned,
    PrimesOmega1Matched,
    PrimesEvenRank,
    PrimesOddRank,
}

impl WeightingKind {
    pub fn label(&self) -> &'static str {
        match self {
            WeightingKind::Uniform => "Uniform",
            WeightingKind::SelbergSieve => "Selberg_Sieve",
            WeightingKind::PrimesOmega1 => "Primes_Omega1",
            WeightingKind::SemiprimesOmega2 => "Semiprimes_Omega2",
            WeightingKind::LiouvilleSigned => "Liouville_Signed",
            WeightingKind::PrimesOmega1Matched => "Primes_Omega1_Matched",
            WeightingKind::PrimesEvenRank => "Primes_EvenRank",
            WeightingKind::PrimesOddRank => "Primes_OddRank",
        }
    }

    pub fn is_signed(&self) -> bool {
        matches!(self, WeightingKind::LiouvilleSigned)
    }
}

/// Deterministic vertex weights `(w_0..w_{M-1}, support_count)` on `{1..=M}`.
pub fn vertex_weights_for_kind(
    kind: WeightingKind,
    m_interior: usize,
    sieve: &ArithSieve,
    selberg: &SelbergSieveData,
) -> (Vec<f64>, usize) {
    assert!(m_interior <= sieve.limit && selberg.m_interior == m_interior);
    let mut weights = Vec::with_capacity(m_interior);
    let mut support_count = 0usize;

    match kind {
        WeightingKind::Uniform => {
            weights.resize(m_interior, 1.0);
            support_count = m_interior;
        }
        WeightingKind::SelbergSieve => {
            for &w in &selberg.weights {
                if w.abs() > 1e-12 {
                    support_count += 1;
                }
                weights.push(w);
            }
        }
        WeightingKind::PrimesOmega1 => {
            for n in 1..=m_interior {
                let w = if sieve.omega[n] == 1 && n > selberg.z {
                    support_count += 1;
                    1.0
                } else {
                    0.0
                };
                weights.push(w);
            }
        }
        WeightingKind::SemiprimesOmega2 => {
            for n in 1..=m_interior {
                let w = if sieve.omega[n] == 2 && sieve.spf[n] > selberg.z {
                    support_count += 1;
                    1.0
                } else {
                    0.0
                };
                weights.push(w);
            }
        }
        WeightingKind::LiouvilleSigned => {
            for n in 1..=m_interior {
                let w = if sieve.omega[n] % 2 == 0 { 1.0 } else { -1.0 };
                weights.push(w);
            }
            support_count = m_interior;
        }
        WeightingKind::PrimesOmega1Matched => {
            let om1: Vec<usize> = (1..=m_interior)
                .filter(|&n| sieve.omega[n] == 1 && n > selberg.z)
                .collect();
            let om2: Vec<usize> = (1..=m_interior)
                .filter(|&n| sieve.omega[n] == 2 && sieve.spf[n] > selberg.z)
                .collect();
            let mut used = vec![false; om1.len()];
            weights.resize(m_interior, 0.0);
            for &s in &om2 {
                let mut best: Option<(usize, usize, usize)> = None;
                for (idx, &p) in om1.iter().enumerate() {
                    if used[idx] {
                        continue;
                    }
                    let cand = (p.abs_diff(s), p, idx);
                    if best.is_none_or(|b| cand < b) {
                        best = Some(cand);
                    }
                }
                let (_, p, best_idx) = best.expect("Insufficient Primes_Omega1 to match Semiprimes_Omega2");
                used[best_idx] = true;
                weights[p - 1] = 1.0;
                support_count += 1;
            }
            assert_eq!(support_count, om2.len());
        }
        WeightingKind::PrimesEvenRank | WeightingKind::PrimesOddRank => {
            let parity = usize::from(matches!(kind, WeightingKind::PrimesOddRank));
            weights.resize(m_interior, 0.0);
            let mut rank = 0usize;
            for n in 1..=m_interior {
                if sieve.omega[n] == 1 && n > selberg.z {
                    if rank % 2 == parity {
                        weights[n - 1] = 1.0;
                        support_count += 1;
                    }
                    rank += 1;
                }
            }
        }
    }

    (weights, support_count)
}

/// Assemble weighted diagonal patch matrix `P_mat` (`dim x K`), per-patch scale factors, and
/// active patch count. Uses mean-balancing `s_ref / tr_a` (guarded by `tr_a > 1e-12`), and for
/// signed parity observables normalizes patch volume by `s_ref / |R_a|` (never dividing by a signed trace).
pub fn build_weighted_patch_matrix(
    dim: usize,
    patches: &[Vec<usize>],
    vertex_weights: &[f64],
    balanced: bool,
    is_signed: bool,
) -> (Mat<f64>, Vec<f64>, usize) {
    assert_eq!(vertex_weights.len(), dim);
    let k = patches.len();
    let s_ref = (patches.iter().map(|p| p.len()).sum::<usize>() as f64) / (k.max(1) as f64);

    let mut p_mat = Mat::<f64>::zeros(dim, k);
    let mut scales = vec![0.0f64; k];
    let mut active_patches = 0usize;

    for (a, patch) in patches.iter().enumerate() {
        let mut l1_mass = 0.0f64;
        for &u in patch {
            l1_mass += vertex_weights[u].abs();
        }
        let scale = if !balanced {
            1.0
        } else if is_signed {
            if patch.is_empty() {
                0.0
            } else {
                s_ref / (patch.len() as f64)
            }
        } else if l1_mass > 1e-12 {
            let mut tr_a = 0.0f64;
            for &u in patch {
                tr_a += vertex_weights[u];
            }
            if tr_a > 1e-12 {
                s_ref / tr_a
            } else {
                0.0
            }
        } else {
            0.0
        };
        scales[a] = scale;
        if scale != 0.0 && l1_mass > 1e-12 {
            active_patches += 1;
            for &u in patch {
                p_mat[(u, a)] = scale * vertex_weights[u];
            }
        }
    }

    (p_mat, scales, active_patches)
}

/// Check if a Hermitian matrix has negligible imaginary part (`< 1e-11` Frobenius norm).
pub fn is_real_hermitian(mat: MatRef<'_, c64>) -> bool {
    let dim = mat.nrows();
    let mut im_sq = 0.0f64;
    for j in 0..dim {
        for i in 0..dim {
            let im = mat[(i, j)].im;
            im_sq += im * im;
        }
    }
    im_sq.sqrt() < 1e-11
}

/// Reusable single-EVD Cauchy PV resolvent workspace for Čech–Hodge cluster decompositions.
pub enum PrecomputedResolvent {
    Real {
        dim: usize,
        pole_stats: PoleStats,
        evd_recon_res: f64,
        evd_ortho_err: f64,
        g_abs_sq: Mat<f64>,
    },
    Complex {
        evd: VerifiedHermitianEvd,
        pole_stats: PoleStats,
        a_weights: Vec<f64>,
        g_pv: Mat<c64>,
        g_abs_sq: Mat<f64>,
        u_abs_sq: Mat<f64>,
    },
}

impl PrecomputedResolvent {
    pub fn dim(&self) -> usize {
        match self {
            PrecomputedResolvent::Real { dim, .. } => *dim,
            PrecomputedResolvent::Complex { evd, .. } => evd.dim,
        }
    }

    pub fn evd_recon_res(&self) -> f64 {
        match self {
            PrecomputedResolvent::Real { evd_recon_res, .. } => *evd_recon_res,
            PrecomputedResolvent::Complex { evd, .. } => evd.recon_res,
        }
    }

    pub fn evd_ortho_err(&self) -> f64 {
        match self {
            PrecomputedResolvent::Real { evd_ortho_err, .. } => *evd_ortho_err,
            PrecomputedResolvent::Complex { evd, .. } => evd.ortho_err,
        }
    }

    pub fn pole_stats(&self) -> &PoleStats {
        match self {
            PrecomputedResolvent::Real { pole_stats, .. } => pole_stats,
            PrecomputedResolvent::Complex { pole_stats, .. } => pole_stats,
        }
    }

    /// Build a reusable verified PV resolvent `G_eta(e0)` from a dense Hermitian matrix.
    pub fn from_dense_c64(mat: MatRef<'_, c64>, e0: f64, eta: f64) -> Self {
        let dim = mat.nrows();
        assert_eq!(dim, mat.ncols());
        assert!(eta != 0.0);

        if is_real_hermitian(mat) {
            let mut rmat = Mat::<f64>::zeros(dim, dim);
            for j in 0..dim {
                for i in 0..dim {
                    rmat[(i, j)] = mat[(i, j)].re;
                }
            }
            let evd = rmat
                .self_adjoint_eigen(Side::Lower)
                .expect("Real symmetric EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
            let (evd_recon_res, evd_ortho_err) = verify_evd_f64(rmat.as_ref(), evd.U(), &evals_raw);
            assert!(
                evd_recon_res < 1e-11 && evd_ortho_err < 1e-11,
                "Real EVD failed: res={evd_recon_res:.3e}, ortho={evd_ortho_err:.3e}"
            );
            drop(rmat);

            let mut sorted = evals_raw.clone();
            sorted.sort_by(f64::total_cmp);
            let dummy = VerifiedHermitianEvd {
                dim,
                evals: sorted,
                vecs: Mat::<c64>::zeros(0, 0),
                recon_res: evd_recon_res,
                ortho_err: evd_ortho_err,
            };
            let pole_stats = dummy.pole_stats(e0);
            let w_pv = weights_pv(&evals_raw, e0, eta);
            let u = evd.U();
            let mut w_u = Mat::<f64>::zeros(dim, dim);
            for (k, &wk) in w_pv.iter().enumerate() {
                for i in 0..dim {
                    w_u[(i, k)] = u[(i, k)] * wk;
                }
            }
            let mut g_real = Mat::<f64>::zeros(dim, dim);
            matmul(
                g_real.as_mut(),
                Accum::Replace,
                w_u.as_ref(),
                u.transpose(),
                1.0,
                Par::rayon(0),
            );
            let mut g_abs_sq = Mat::<f64>::zeros(dim, dim);
            for j in 0..dim {
                for i in 0..dim {
                    let v = g_real[(i, j)];
                    g_abs_sq[(i, j)] = v * v;
                }
            }
            return Self::Real {
                dim,
                pole_stats,
                evd_recon_res,
                evd_ortho_err,
                g_abs_sq,
            };
        }

        let evd = verified_evd_from_dense_c64(mat);
        let pole_stats = evd.pole_stats(e0);
        let a_weights = weights_pv(&evd.evals, e0, eta);
        let g_pv = evd.reconstruct_resolvent(&a_weights);

        let mut g_abs_sq = Mat::<f64>::zeros(dim, dim);
        for j in 0..dim {
            for i in 0..dim {
                let g = g_pv[(i, j)];
                g_abs_sq[(i, j)] = g.re * g.re + g.im * g.im;
            }
        }

        let mut u_abs_sq = Mat::<f64>::zeros(dim, dim);
        for j in 0..dim {
            for i in 0..dim {
                let z = evd.vecs[(i, j)];
                u_abs_sq[(i, j)] = z.re * z.re + z.im * z.im;
            }
        }

        Self::Complex {
            evd,
            pole_stats,
            a_weights,
            g_pv,
            g_abs_sq,
            u_abs_sq,
        }
    }

    /// Compute the bare resolvent `(H - e0 I)^{-1}` directly when `e0` is off the spectrum
    /// (intended only for exact algebraic tests at `E_0 = 0` or finite witnesses).
    pub fn from_bare_resolvent_c64(mat: MatRef<'_, c64>, e0: f64) -> Self {
        let dim = mat.nrows();
        let evd = verified_evd_from_dense_c64(mat);
        let pole_stats = evd.pole_stats(e0);
        let a_weights: Vec<f64> = evd.evals.iter().map(|&lam| 1.0 / (lam - e0)).collect();
        let g_pv = evd.reconstruct_resolvent(&a_weights);

        let mut a_mat = Mat::<c64>::zeros(dim, dim);
        for j in 0..dim {
            for i in 0..dim {
                a_mat[(i, j)] = mat[(i, j)];
            }
            a_mat[(j, j)] -= c64::new(e0, 0.0);
        }
        let mut g_solve = Mat::<c64>::zeros(dim, dim);
        for i in 0..dim {
            g_solve[(i, i)] = c64::new(1.0, 0.0);
        }
        let lu = a_mat.full_piv_lu();
        lu.solve_in_place(&mut g_solve);
        for j in 0..dim {
            for i in 0..dim {
                let d = g_solve[(i, j)] - g_pv[(i, j)];
                assert!(
                    (d.re * d.re + d.im * d.im).sqrt() < 1e-10,
                    "Bare resolvent EVD mismatch at ({i},{j})"
                );
            }
        }

        let mut g_abs_sq = Mat::<f64>::zeros(dim, dim);
        let mut u_abs_sq = Mat::<f64>::zeros(dim, dim);
        for j in 0..dim {
            for i in 0..dim {
                let g = g_pv[(i, j)];
                g_abs_sq[(i, j)] = g.re * g.re + g.im * g.im;
                let z = evd.vecs[(i, j)];
                u_abs_sq[(i, j)] = z.re * z.re + z.im * z.im;
            }
        }
        Self::Complex {
            evd,
            pole_stats,
            a_weights,
            g_pv,
            g_abs_sq,
            u_abs_sq,
        }
    }
}

/// Safe cosine similarity in `[-1, 1]` returning `None` if either vector has negligible norm (`< 1e-30`).
pub fn safe_cosine(x: &[f64], y: &[f64]) -> Option<f64> {
    assert_eq!(x.len(), y.len());
    let nx = dot_f64(x, x).sqrt();
    let ny = dot_f64(y, y).sqrt();
    if nx * ny < 1e-30 {
        None
    } else {
        Some((dot_f64(x, y) / (nx * ny)).clamp(-1.0, 1.0))
    }
}

/// Flatten all `K^2` entries and strictly upper off-diagonal `K(K-1)/2` entries of `B`.
pub fn flatten_bilinear_matrix(b: &Mat<f64>) -> (Vec<f64>, Vec<f64>, f64) {
    let k = b.nrows();
    assert_eq!(k, b.ncols());
    let mut full = Vec::with_capacity(k * k);
    let mut offdiag = Vec::with_capacity(k * k / 2);
    let mut sq = 0.0f64;
    for i in 0..k {
        for j in 0..k {
            let v = b[(i, j)];
            full.push(v);
            sq += v * v;
            if i < j {
                offdiag.push(v);
            }
        }
    }
    (full, offdiag, sq.sqrt())
}

/// Complete `O(M^2)` Čech–Hodge + pair-cluster decomposition output for one cover & weighting.
pub struct ClusterEvalOutput {
    pub b_mat: Mat<f64>,
    pub b_full: Vec<f64>,
    pub b_offdiag: Vec<f64>,
    pub b_frob_norm: f64,
    pub phi: Vec<f64>,
    pub phi2: Vec<f64>,
    pub phi3: Vec<f64>,
    pub d2_phi: Vec<f64>,
    pub d2_phi2: Vec<f64>,
    pub d2_phi3: Vec<f64>,
    pub hodge_phi: HodgeVectors,
    pub hodge_phi2: HodgeVectors,
    pub hodge_phi3: HodgeVectors,
}

impl ClusterEvalOutput {
    pub fn report_phi(&self) -> &HodgeDecompositionReport {
        &self.hodge_phi.report
    }
    pub fn report_phi2(&self) -> &HodgeDecompositionReport {
        &self.hodge_phi2.report
    }
    pub fn report_phi3(&self) -> &HodgeDecompositionReport {
        &self.hodge_phi3.report
    }
}

/// Compute `P_mat^T * M_mat * P_mat` (`K x K`) cleanly via two real BLAS multiplications.
fn sandwich_real(p_mat: &Mat<f64>, m_mat: &Mat<f64>) -> Mat<f64> {
    let dim = p_mat.nrows();
    let k = p_mat.ncols();
    let mut tmp = Mat::<f64>::zeros(dim, k);
    matmul(
        tmp.as_mut(),
        Accum::Replace,
        m_mat.as_ref(),
        p_mat.as_ref(),
        1.0,
        Par::rayon(0),
    );
    let mut out = Mat::<f64>::zeros(k, k);
    matmul(
        out.as_mut(),
        Accum::Replace,
        p_mat.transpose(),
        tmp.as_ref(),
        1.0,
        Par::rayon(0),
    );
    out
}

/// Fast `O(K * M^2.37)` evaluator for `B_{ab}`, full `Phi`, exact `O(M^2)` closed-form `Phi^{(2)}`,
/// 3-body sector `Phi^{(3)} = Phi - Phi^{(2)}`, `d_2` Bianchi curls, and full 2-Hodge projections.
pub fn evaluate_weighted_cech_cluster(
    res: &PrecomputedResolvent,
    engine: &HodgeEngine,
    p_mat: &Mat<f64>,
) -> ClusterEvalOutput {
    let dim = res.dim();
    let k_patches = p_mat.ncols();
    assert_eq!(p_mat.nrows(), dim);
    assert_eq!(engine.nerve.k_patches, k_patches);

    let n2 = engine.nerve.s2.len();
    let mut phi = vec![0.0f64; n2];
    let mut phi2 = vec![0.0f64; n2];

    let b_mat = match res {
        PrecomputedResolvent::Real { g_abs_sq, .. } => sandwich_real(p_mat, g_abs_sq),
        PrecomputedResolvent::Complex {
            evd,
            a_weights,
            g_pv,
            g_abs_sq,
            u_abs_sq,
            ..
        } => {
            let mut active_col = vec![false; k_patches];
            for a in 0..k_patches {
                for u in 0..dim {
                    if p_mat[(u, a)].abs() > 1e-30 {
                        active_col[a] = true;
                        break;
                    }
                }
            }

            // 1. Full 3-point Cech-Wilson flux Phi([a, b, c]) = Im Tr(P_a G P_c G P_b G).
            let mut needed_c = vec![false; k_patches];
            for &tri in &engine.nerve.s2 {
                needed_c[tri[2]] = true;
            }
            let mut t_full_by_c: Vec<Option<Mat<f64>>> = vec![None; k_patches];
            for c in 0..k_patches {
                if !needed_c[c] || !active_col[c] {
                    continue;
                }
                let mut pc_g = Mat::<c64>::zeros(dim, dim);
                for v in 0..dim {
                    for u in 0..dim {
                        let w = p_mat[(u, c)];
                        if w != 0.0 {
                            let g_uv = g_pv[(u, v)];
                            pc_g[(u, v)] = c64::new(w * g_uv.re, w * g_uv.im);
                        }
                    }
                }
                let mut m_c = Mat::<c64>::zeros(dim, dim);
                matmul(
                    m_c.as_mut(),
                    Accum::Replace,
                    g_pv.as_ref(),
                    pc_g.as_ref(),
                    c64::new(1.0, 0.0),
                    Par::rayon(0),
                );
                drop(pc_g);

                let mut a_c = Mat::<f64>::zeros(dim, dim);
                for v in 0..dim {
                    for u in 0..dim {
                        let m_uv = m_c[(u, v)];
                        let g_vu = g_pv[(v, u)];
                        a_c[(u, v)] = m_uv.re * g_vu.im + m_uv.im * g_vu.re;
                    }
                }
                drop(m_c);
                t_full_by_c[c] = Some(sandwich_real(p_mat, &a_c));
            }
            for (t_idx, &[a, b, c]) in engine.nerve.s2.iter().enumerate() {
                if let Some(ref tf) = t_full_by_c[c] {
                    phi[t_idx] = tf[(a, b)];
                }
            }

            // 2. Exact O(M^2) pair-cluster flux Phi^{(2)}.
            // alpha = P_mat^T * u_abs_sq : K x dim
            let mut alpha = Mat::<f64>::zeros(k_patches, dim);
            matmul(
                alpha.as_mut(),
                Accum::Replace,
                p_mat.transpose(),
                u_abs_sq.as_ref(),
                1.0,
                Par::rayon(0),
            );

            let mut t_pair_by_a: Vec<Option<Mat<f64>>> = vec![None; k_patches];
            let mut needed_a = vec![false; k_patches];
            for &[a, b, c] in &engine.nerve.s2 {
                needed_a[a] = true;
                needed_a[b] = true;
                needed_a[c] = true;
            }
            for a in 0..k_patches {
                if !needed_a[a] || !active_col[a] {
                    continue;
                }
                let mut w_a = vec![0.0f64; dim];
                for j in 0..dim {
                    let aw = a_weights[j];
                    w_a[j] = aw * aw * alpha[(a, j)];
                }
                let q_a = evd.reconstruct_resolvent(&w_a);
                let mut s_a = Mat::<f64>::zeros(dim, dim);
                for v in 0..dim {
                    for u in 0..dim {
                        let q_uv = q_a[(u, v)];
                        let g_vu = g_pv[(v, u)];
                        s_a[(u, v)] = q_uv.re * g_vu.im + q_uv.im * g_vu.re;
                    }
                }
                drop(q_a);
                t_pair_by_a[a] = Some(sandwich_real(p_mat, &s_a));
            }

            for (t_idx, &[a, b, c]) in engine.nerve.s2.iter().enumerate() {
                let mut val = 0.0f64;
                if let Some(ref ta) = t_pair_by_a[a] {
                    val += ta[(b, c)];
                }
                if let Some(ref tb) = t_pair_by_a[b] {
                    val += tb[(c, a)];
                }
                if let Some(ref tc) = t_pair_by_a[c] {
                    val += tc[(a, b)];
                }
                phi2[t_idx] = val;
            }

            sandwich_real(p_mat, g_abs_sq)
        }
    };

    let mut phi3 = Vec::with_capacity(n2);
    for i in 0..n2 {
        phi3.push(phi[i] - phi2[i]);
    }

    let d2_phi = engine.apply_d2(&phi);
    let d2_phi2 = engine.apply_d2(&phi2);
    let d2_phi3 = engine.apply_d2(&phi3);

    let hodge_phi = engine.decompose(&phi);
    let hodge_phi2 = engine.decompose(&phi2);
    let hodge_phi3 = engine.decompose(&phi3);

    let (b_full, b_offdiag, b_frob_norm) = flatten_bilinear_matrix(&b_mat);

    ClusterEvalOutput {
        b_mat,
        b_full,
        b_offdiag,
        b_frob_norm,
        phi,
        phi2,
        phi3,
        d2_phi,
        d2_phi2,
        d2_phi3,
        hodge_phi,
        hodge_phi2,
        hodge_phi3,
    }
}

/// Brute-force `O(M^3)` reference evaluator for `Phi^{(2)}` over all triples with `card {j1, j2, j3} = 2`.
/// Intended exclusively for small-`M` (`M <= 64`) algebraic validation in `tests/nt_conj3_parity.rs`.
pub fn reference_triple_pair_cluster_flux(
    evd: &VerifiedHermitianEvd,
    a_weights: &[f64],
    p_mat: &Mat<f64>,
    s2: &[[usize; 3]],
) -> Vec<f64> {
    let dim = evd.dim;
    let k_patches = p_mat.ncols();
    assert_eq!(a_weights.len(), dim);
    assert_eq!(p_mat.nrows(), dim);

    // Precompute complex overlaps ov[t][(j, l)] = <u_j | P_t | u_l>.
    let mut ov: Vec<Mat<c64>> = Vec::with_capacity(k_patches);
    for t in 0..k_patches {
        let mut p_u = Mat::<c64>::zeros(dim, dim);
        for l in 0..dim {
            for r in 0..dim {
                let w = p_mat[(r, t)];
                if w != 0.0 {
                    let z = evd.vecs[(r, l)];
                    p_u[(r, l)] = c64::new(w * z.re, w * z.im);
                }
            }
        }
        let mut mat = Mat::<c64>::zeros(dim, dim);
        matmul(
            mat.as_mut(),
            Accum::Replace,
            evd.vecs.adjoint(),
            p_u.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        ov.push(mat);
    }

    s2.par_iter()
        .map(|&[a, b, c]| {
            let mut acc = 0.0f64;
            for j in 0..dim {
                for l in 0..dim {
                    if j == l {
                        continue;
                    }
                    let aj = a_weights[j];
                    let al = a_weights[l];
                    let w_jjl = aj * aj * al;
                    // (j, l, j)
                    let t1 = ov[a][(j, j)] * ov[c][(j, l)] * ov[b][(l, j)];
                    // (j, j, l)
                    let t2 = ov[a][(l, j)] * ov[c][(j, j)] * ov[b][(j, l)];
                    // (l, j, j)
                    let t3 = ov[a][(j, l)] * ov[c][(l, j)] * ov[b][(j, j)];
                    acc += w_jjl * (t1 + t2 + t3).im;
                }
            }
            acc
        })
        .collect()
}

/// L2 norm of an `f64` slice.
#[inline]
pub fn l2_norm(v: &[f64]) -> f64 {
    dot_f64(v, v).sqrt()
}

/// Low-peak-memory verified Hermitian EVD taking ownership of `h_eff` (`dim x dim c64`)
/// and dropping it immediately after verifying `H_eff = U diag(lambda) U^H`.
pub fn verified_evd_owned_c64(h_eff: Mat<c64>) -> VerifiedHermitianEvd {
    let dim = h_eff.nrows();
    assert_eq!(dim, h_eff.ncols());
    let evd = h_eff
        .self_adjoint_eigen(Side::Lower)
        .expect("Hermitian EVD failed in verified_evd_owned_c64");
    let s_col = evd.S().column_vector();
    let evals_raw: Vec<f64> = (0..dim)
        .map(|i| {
            assert!(
                s_col[i].im.abs() < 1e-12,
                "Non-real eigenvalue in verified_evd_owned_c64: {:?}",
                s_col[i]
            );
            s_col[i].re
        })
        .collect();
    let (recon_res, ortho_err) = verify_evd_c64(h_eff.as_ref(), evd.U(), &evals_raw);
    assert!(
        recon_res < 1e-11 && ortho_err < 1e-11,
        "Owned EVD verification failed: res={recon_res:.3e}, ortho={ortho_err:.3e}"
    );
    drop(h_eff);

    let mut order: Vec<usize> = (0..dim).collect();
    order.sort_by(|&a, &b| {
        evals_raw[a]
            .total_cmp(&evals_raw[b])
            .then_with(|| a.cmp(&b))
    });

    let evals: Vec<f64> = order.iter().map(|&k| evals_raw[k]).collect();
    let u_raw = evd.U();
    let mut vecs = Mat::<c64>::zeros(dim, dim);
    for (new_k, &old_k) in order.iter().enumerate() {
        for i in 0..dim {
            vecs[(i, new_k)] = u_raw[(i, old_k)];
        }
    }
    drop(evd);

    VerifiedHermitianEvd {
        dim,
        evals,
        vecs,
        recon_res,
        ortho_err,
    }
}

/// Low-memory reusable PV resolvent workspace omitting redundant `M x M` real scratch matrices.
pub struct DeciderResolvent {
    pub evd: VerifiedHermitianEvd,
    pub pole_stats: PoleStats,
    pub a_weights: Vec<f64>,
    pub g_pv: Mat<c64>,
}

impl DeciderResolvent {
    #[inline]
    pub fn dim(&self) -> usize {
        self.evd.dim
    }

    /// Reconstruct `G_eta(e0)` from an already-verified EVD using 256-column strip tiling.
    pub fn from_verified_evd(evd: VerifiedHermitianEvd, e0: f64, eta: f64) -> Self {
        assert!(eta != 0.0);
        let dim = evd.dim;
        let pole_stats = evd.pole_stats(e0);
        let a_weights = weights_pv(&evd.evals, e0, eta);

        let mut g_pv = Mat::<c64>::zeros(dim, dim);
        let strip = 256usize.min(dim.max(1));
        for c0 in (0..dim).step_by(strip) {
            let ncols = (dim - c0).min(strip);
            let mut u_w_adj = Mat::<c64>::zeros(dim, ncols);
            for j_loc in 0..ncols {
                let row_j = c0 + j_loc;
                for k in 0..dim {
                    let z = evd.vecs[(row_j, k)];
                    let w = a_weights[k];
                    u_w_adj[(k, j_loc)] = c64::new(w * z.re, -w * z.im);
                }
            }
            let mut out_strip = Mat::<c64>::zeros(dim, ncols);
            matmul(
                out_strip.as_mut(),
                Accum::Replace,
                evd.vecs.as_ref(),
                u_w_adj.as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );
            for j_loc in 0..ncols {
                for i in 0..dim {
                    g_pv[(i, c0 + j_loc)] = out_strip[(i, j_loc)];
                }
            }
        }
        symmetrize_hermitian_c64(&mut g_pv);

        Self {
            evd,
            pole_stats,
            a_weights,
            g_pv,
        }
    }

    /// Take ownership of `h_eff`, compute and verify its EVD, drop `h_eff`, and build `G_eta(e0)`.
    pub fn from_heff_owned(h_eff: Mat<c64>, e0: f64, eta: f64) -> Self {
        let evd = verified_evd_owned_c64(h_eff);
        Self::from_verified_evd(evd, e0, eta)
    }
}

enum MatRefOrOwned<'a> {
    Borrowed(MatRef<'a, c64>),
    Owned(Mat<c64>),
}

impl<'a> MatRefOrOwned<'a> {
    #[inline]
    fn as_ref(&self) -> MatRef<'_, c64> {
        match self {
            MatRefOrOwned::Borrowed(r) => *r,
            MatRefOrOwned::Owned(m) => m.as_ref(),
        }
    }
}

/// Exact strip-tiled and support-restricted `O(K * |supp|^2)` / minimal vertex-cover evaluator
/// matching [`evaluate_weighted_cech_cluster`] to `< 1e-12` while keeping peak RAM < 1.8 GB at `M = 6144`.
pub fn evaluate_weighted_cech_cluster_fast(
    res: &DeciderResolvent,
    engine: &HodgeEngine,
    p_mat: &Mat<f64>,
) -> ClusterEvalOutput {
    let dim = res.dim();
    let k_patches = p_mat.ncols();
    assert_eq!(p_mat.nrows(), dim);
    assert_eq!(engine.nerve.k_patches, k_patches);
    assert!(k_patches <= 16, "Patch mask expects k_patches <= 16");

    let n2 = engine.nerve.s2.len();
    let mut s_idx = Vec::new();
    for u in 0..dim {
        let mut active = false;
        for a in 0..k_patches {
            if p_mat[(u, a)].abs() > 1e-30 {
                active = true;
                break;
            }
        }
        if active {
            s_idx.push(u);
        }
    }
    let s = s_idx.len();

    if s == 0 {
        let b_mat = Mat::<f64>::zeros(k_patches, k_patches);
        let (b_full, b_offdiag, b_frob_norm) = flatten_bilinear_matrix(&b_mat);
        let phi = vec![0.0f64; n2];
        let phi2 = vec![0.0f64; n2];
        let phi3 = vec![0.0f64; n2];
        let d2_phi = engine.apply_d2(&phi);
        let d2_phi2 = engine.apply_d2(&phi2);
        let d2_phi3 = engine.apply_d2(&phi3);
        let hodge_phi = engine.decompose(&phi);
        let hodge_phi2 = engine.decompose(&phi2);
        let hodge_phi3 = engine.decompose(&phi3);
        return ClusterEvalOutput {
            b_mat,
            b_full,
            b_offdiag,
            b_frob_norm,
            phi,
            phi2,
            phi3,
            d2_phi,
            d2_phi2,
            d2_phi3,
            hodge_phi,
            hodge_phi2,
            hodge_phi3,
        };
    }

    let mut p_s = Mat::<f64>::zeros(s, k_patches);
    let mut r_lists: Vec<Vec<usize>> = vec![Vec::new(); k_patches];
    for (iu, &u_glob) in s_idx.iter().enumerate() {
        for a in 0..k_patches {
            let w = p_mat[(u_glob, a)];
            p_s[(iu, a)] = w;
            if w.abs() > 1e-30 {
                r_lists[a].push(iu);
            }
        }
    }

    let g_holder = if s < dim {
        let mut g_sub = Mat::<c64>::zeros(s, s);
        for (iv, &v_glob) in s_idx.iter().enumerate() {
            for (iu, &u_glob) in s_idx.iter().enumerate() {
                g_sub[(iu, iv)] = res.g_pv[(u_glob, v_glob)];
            }
        }
        MatRefOrOwned::Owned(g_sub)
    } else {
        MatRefOrOwned::Borrowed(res.g_pv.as_ref())
    };

    let u_holder = if s < dim {
        let mut u_sub = Mat::<c64>::zeros(s, dim);
        for j in 0..dim {
            for (iu, &u_glob) in s_idx.iter().enumerate() {
                u_sub[(iu, j)] = res.evd.vecs[(u_glob, j)];
            }
        }
        MatRefOrOwned::Owned(u_sub)
    } else {
        MatRefOrOwned::Borrowed(res.evd.vecs.as_ref())
    };

    let g_ref = g_holder.as_ref();
    let u_ref = u_holder.as_ref();
    let tile_s = 512usize.min(s.max(1));

    // 1. Strip-tiled bilinear 2-point matrix B = P_s^T |G_s|^2 P_s.
    let mut tmp_sk = Mat::<f64>::zeros(s, k_patches);
    for v0 in (0..s).step_by(tile_s) {
        let ncols = (s - v0).min(tile_s);
        let cols_data: Vec<Vec<f64>> = (0..ncols)
            .into_par_iter()
            .map(|v_loc| {
                let iv = v0 + v_loc;
                let mut col = vec![0.0f64; s];
                for iu in 0..s {
                    let g = g_ref[(iu, iv)];
                    col[iu] = g.re * g.re + g.im * g.im;
                }
                col
            })
            .collect();
        let mut g2_strip = Mat::<f64>::zeros(s, ncols);
        for (v_loc, col) in cols_data.into_iter().enumerate() {
            for (iu, val) in col.into_iter().enumerate() {
                g2_strip[(iu, v_loc)] = val;
            }
        }
        let mut p_right = Mat::<f64>::zeros(ncols, k_patches);
        for a in 0..k_patches {
            for v_loc in 0..ncols {
                p_right[(v_loc, a)] = p_s[(v0 + v_loc, a)];
            }
        }
        matmul(
            tmp_sk.as_mut(),
            Accum::Add,
            g2_strip.as_ref(),
            p_right.as_ref(),
            1.0,
            Par::rayon(0),
        );
    }
    let mut b_mat = Mat::<f64>::zeros(k_patches, k_patches);
    matmul(
        b_mat.as_mut(),
        Accum::Replace,
        p_s.transpose(),
        tmp_sk.as_ref(),
        1.0,
        Par::rayon(0),
    );
    drop(tmp_sk);

    // 2. Exact Phi via minimum-cardinality hitting set over active triangles.
    let mut phi = vec![0.0f64; n2];
    let mut active_tris: Vec<(usize, [usize; 3])> = Vec::new();
    for (t_idx, &tri) in engine.nerve.s2.iter().enumerate() {
        if !r_lists[tri[0]].is_empty() && !r_lists[tri[1]].is_empty() && !r_lists[tri[2]].is_empty() {
            active_tris.push((t_idx, tri));
        }
    }

    if !active_tris.is_empty() {
        let mut best_mask = (1usize << k_patches) - 1;
        let mut best_cost = (usize::MAX, u32::MAX, usize::MAX);
        for mask in 1usize..(1usize << k_patches) {
            let mut covers_all = true;
            for &(_, [a, b, c]) in &active_tris {
                if (mask & ((1usize << a) | (1usize << b) | (1usize << c))) == 0 {
                    covers_all = false;
                    break;
                }
            }
            if covers_all {
                let w: usize = (0..k_patches)
                    .filter(|&m| (mask & (1usize << m)) != 0)
                    .map(|m| r_lists[m].len())
                    .sum();
                let cand = (w, mask.count_ones(), mask);
                if cand < best_cost {
                    best_cost = cand;
                    best_mask = mask;
                }
            }
        }

        let mut t_full_by_m: Vec<Option<Mat<f64>>> = vec![None; k_patches];
        for m in 0..k_patches {
            if (best_mask & (1usize << m)) == 0 {
                continue;
            }
            let r_m = &r_lists[m];
            let rm_len = r_m.len();
            let mut l_m = Mat::<c64>::zeros(s, rm_len);
            for (kx, &ix) in r_m.iter().enumerate() {
                for iu in 0..s {
                    l_m[(iu, kx)] = g_ref[(iu, ix)];
                }
            }

            let mut t_m_sk = Mat::<f64>::zeros(s, k_patches);
            for v0 in (0..s).step_by(tile_s) {
                let ncols = (s - v0).min(tile_s);
                let mut r_strip = Mat::<c64>::zeros(rm_len, ncols);
                for v_loc in 0..ncols {
                    let iv = v0 + v_loc;
                    for (kx, &ix) in r_m.iter().enumerate() {
                        let w = p_s[(ix, m)];
                        let g = g_ref[(ix, iv)];
                        r_strip[(kx, v_loc)] = c64::new(w * g.re, w * g.im);
                    }
                }
                let mut m_strip = Mat::<c64>::zeros(s, ncols);
                matmul(
                    m_strip.as_mut(),
                    Accum::Replace,
                    l_m.as_ref(),
                    r_strip.as_ref(),
                    c64::new(1.0, 0.0),
                    Par::rayon(0),
                );
                drop(r_strip);

                let a_cols: Vec<Vec<f64>> = (0..ncols)
                    .into_par_iter()
                    .map(|v_loc| {
                        let iv = v0 + v_loc;
                        let mut col = vec![0.0f64; s];
                        for iu in 0..s {
                            let m_uv = m_strip[(iu, v_loc)];
                            let g_vu = g_ref[(iv, iu)];
                            col[iu] = m_uv.re * g_vu.im + m_uv.im * g_vu.re;
                        }
                        col
                    })
                    .collect();
                drop(m_strip);

                let mut a_strip = Mat::<f64>::zeros(s, ncols);
                for (v_loc, col) in a_cols.into_iter().enumerate() {
                    for (iu, val) in col.into_iter().enumerate() {
                        a_strip[(iu, v_loc)] = val;
                    }
                }
                let mut p_right = Mat::<f64>::zeros(ncols, k_patches);
                for a in 0..k_patches {
                    for v_loc in 0..ncols {
                        p_right[(v_loc, a)] = p_s[(v0 + v_loc, a)];
                    }
                }
                matmul(
                    t_m_sk.as_mut(),
                    Accum::Add,
                    a_strip.as_ref(),
                    p_right.as_ref(),
                    1.0,
                    Par::rayon(0),
                );
            }
            drop(l_m);

            let mut t_m = Mat::<f64>::zeros(k_patches, k_patches);
            matmul(
                t_m.as_mut(),
                Accum::Replace,
                p_s.transpose(),
                t_m_sk.as_ref(),
                1.0,
                Par::rayon(0),
            );
            t_full_by_m[m] = Some(t_m);
        }

        for &(t_idx, [a, b, c]) in &active_tris {
            if let Some(ref tc) = t_full_by_m[c] {
                phi[t_idx] = tc[(a, b)];
            } else if let Some(ref ta) = t_full_by_m[a] {
                phi[t_idx] = ta[(b, c)];
            } else if let Some(ref tb) = t_full_by_m[b] {
                phi[t_idx] = tb[(c, a)];
            } else {
                unreachable!("Hitting set did not cover active triangle ({a}, {b}, {c})");
            }
        }
    }

    // 3. Exact O(M * |supp|) pair-cluster flux Phi^{(2)} using minimal vertex cover and
    //    exact full-support complement symmetry P_b = c1 * I - c0 * P_{b0}.
    let mut phi2 = vec![0.0f64; n2];
    if !active_tris.is_empty() {
        let alpha_cols: Vec<Vec<f64>> = (0..dim)
            .into_par_iter()
            .map(|j| {
                let mut col = vec![0.0f64; k_patches];
                for a in 0..k_patches {
                    if r_lists[a].is_empty() {
                        continue;
                    }
                    let mut sum = 0.0f64;
                    for &iu in &r_lists[a] {
                        let u = u_ref[(iu, j)];
                        sum += p_s[(iu, a)] * (u.re * u.re + u.im * u.im);
                    }
                    col[a] = sum;
                }
                col
            })
            .collect();

        let mut w_vecs: Vec<Vec<f64>> = vec![vec![0.0f64; dim]; k_patches];
        for (j, col) in alpha_cols.iter().enumerate() {
            let aw2 = res.a_weights[j] * res.a_weights[j];
            for a in 0..k_patches {
                w_vecs[a][j] = aw2 * col[a];
            }
        }

        // Exact complement reduction P_b = c1 * I + sx * P_{bx} (only valid when s == dim).
        let mut rep: Vec<(usize, f64)> = (0..k_patches).map(|a| (a, 1.0)).collect();
        let mut base_patches: Vec<usize> = Vec::new();
        for b in 0..k_patches {
            if r_lists[b].is_empty() {
                continue;
            }
            let mut matched = None;
            if s == dim {
                for &b0 in &base_patches {
                    let mut u_min = 0usize;
                    let mut u_max = 0usize;
                    for u in 1..dim {
                        if p_s[(u, b0)] < p_s[(u_min, b0)] {
                            u_min = u;
                        }
                        if p_s[(u, b0)] > p_s[(u_max, b0)] {
                            u_max = u;
                        }
                    }
                    let dx = p_s[(u_max, b0)] - p_s[(u_min, b0)];
                    if dx.abs() > 1e-12 {
                        let c0 = -(p_s[(u_max, b)] - p_s[(u_min, b)]) / dx;
                        let c1 = p_s[(u_min, b)] + c0 * p_s[(u_min, b0)];
                        let mut ok = true;
                        for u in 0..dim {
                            if (p_s[(u, b)] + c0 * p_s[(u, b0)] - c1).abs() >= 1e-11 {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            matched = Some((b0, -c0));
                            break;
                        }
                    }
                }
            }
            if let Some(m_rep) = matched {
                rep[b] = m_rep;
            } else {
                base_patches.push(b);
            }
        }

        let mut active_base_pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
        for &(_, [a, b, c]) in &active_tris {
            for [x, y] in [[b, c], [c, a], [a, b]] {
                let bx = rep[x].0;
                let by = rep[y].0;
                if bx != by {
                    active_base_pairs.insert((bx.min(by), bx.max(by)));
                }
            }
        }

        let mut m_base: HashMap<(usize, usize), Vec<f64>> = HashMap::new();
        if !active_base_pairs.is_empty() {
            let mut v_mask = (1usize << k_patches) - 1;
            let mut best_vc = (usize::MAX, u32::MAX, usize::MAX);
            for mask in 1usize..(1usize << k_patches) {
                let mut ok = true;
                for &(bx, by) in &active_base_pairs {
                    if (mask & ((1usize << bx) | (1usize << by))) == 0 {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    let w: usize = (0..k_patches)
                        .filter(|&b| (mask & (1usize << b)) != 0)
                        .map(|b| r_lists[b].len())
                        .sum();
                    let cand = (w, mask.count_ones(), mask);
                    if cand < best_vc {
                        best_vc = cand;
                        v_mask = mask;
                    }
                }
            }

            let tile_j = 512usize.min(dim.max(1));
            for b in 0..k_patches {
                if (v_mask & (1usize << b)) == 0 {
                    continue;
                }
                let mut targets_c: Vec<usize> = Vec::new();
                for &(bx, by) in &active_base_pairs {
                    let c = if bx == b {
                        by
                    } else if by == b {
                        bx
                    } else {
                        continue;
                    };
                    if !m_base.contains_key(&(b, c)) {
                        targets_c.push(c);
                    }
                }
                if targets_c.is_empty() {
                    continue;
                }

                let r_b = &r_lists[b];
                let rb_len = r_b.len();
                let mut g_b = Mat::<c64>::zeros(s, rb_len);
                for (kx, &ix) in r_b.iter().enumerate() {
                    for iv in 0..s {
                        g_b[(iv, kx)] = g_ref[(iv, ix)];
                    }
                }

                let mut accum_c: Vec<Vec<f64>> = vec![Vec::with_capacity(dim); targets_c.len()];
                for j0 in (0..dim).step_by(tile_j) {
                    let ncols = (dim - j0).min(tile_j);
                    let mut u_strip = Mat::<c64>::zeros(rb_len, ncols);
                    for j_loc in 0..ncols {
                        let j = j0 + j_loc;
                        for (kx, &ix) in r_b.iter().enumerate() {
                            let w = p_s[(ix, b)];
                            let u = u_ref[(ix, j)];
                            u_strip[(kx, j_loc)] = c64::new(w * u.re, w * u.im);
                        }
                    }
                    let mut v_strip = Mat::<c64>::zeros(s, ncols);
                    matmul(
                        v_strip.as_mut(),
                        Accum::Replace,
                        g_b.as_ref(),
                        u_strip.as_ref(),
                        c64::new(1.0, 0.0),
                        Par::rayon(0),
                    );
                    drop(u_strip);

                    for (tc_idx, &c) in targets_c.iter().enumerate() {
                        let r_c = &r_lists[c];
                        let chunk: Vec<f64> = (0..ncols)
                            .into_par_iter()
                            .map(|j_loc| {
                                let j = j0 + j_loc;
                                let mut acc = 0.0f64;
                                for &iv in r_c {
                                    let u = u_ref[(iv, j)];
                                    let v = v_strip[(iv, j_loc)];
                                    acc += p_s[(iv, c)] * (u.re * v.im - u.im * v.re);
                                }
                                acc
                            })
                            .collect();
                        accum_c[tc_idx].extend(chunk);
                    }
                }
                drop(g_b);

                for (tc_idx, c) in targets_c.into_iter().enumerate() {
                    let m_bc = std::mem::take(&mut accum_c[tc_idx]);
                    let m_cb: Vec<f64> = m_bc.iter().map(|&val| -val).collect();
                    m_base.insert((b, c), m_bc);
                    m_base.insert((c, b), m_cb);
                }
            }
        }

        for &(t_idx, [a, b, c]) in &active_tris {
            let mut val = 0.0f64;
            for (weight_vec, x, y) in [(&w_vecs[a], b, c), (&w_vecs[b], c, a), (&w_vecs[c], a, b)] {
                let (bx, sx) = rep[x];
                let (by, sy) = rep[y];
                if bx != by {
                    let m_xy = &m_base[&(bx, by)];
                    let scale = sx * sy;
                    val += scale * dot_f64(weight_vec, m_xy);
                }
            }
            phi2[t_idx] = val;
        }
    }

    let mut phi3 = Vec::with_capacity(n2);
    for i in 0..n2 {
        phi3.push(phi[i] - phi2[i]);
    }

    let d2_phi = engine.apply_d2(&phi);
    let d2_phi2 = engine.apply_d2(&phi2);
    let d2_phi3 = engine.apply_d2(&phi3);

    let hodge_phi = engine.decompose(&phi);
    let hodge_phi2 = engine.decompose(&phi2);
    let hodge_phi3 = engine.decompose(&phi3);

    let (b_full, b_offdiag, b_frob_norm) = flatten_bilinear_matrix(&b_mat);

    ClusterEvalOutput {
        b_mat,
        b_full,
        b_offdiag,
        b_frob_norm,
        phi,
        phi2,
        phi3,
        d2_phi,
        d2_phi2,
        d2_phi3,
        hodge_phi,
        hodge_phi2,
        hodge_phi3,
    }
}
