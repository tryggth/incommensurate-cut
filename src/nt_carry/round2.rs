use std::collections::{HashMap, VecDeque};

use faer::linalg::solvers::SolveLstsq;
use faer::{c64, Mat, MatRef, Side};
use serde::Serialize;

use crate::core::linalg::{verify_evd_c64, verify_evd_f64};
use crate::core::stats::{
    compute_gap_ratio_stats, compute_subband_gap_ratio_stats, jackknife_se_from_loo,
    non_straddling_loo_means, ols_linear_fit, JACKKNIFE_BLOCKS,
};
use crate::nt_carry::graphs::{
    add_hermitian_edge, build_smooth_graph_with_mult_weight, canonicalize_and_verify_adj,
    compute_boundary_telemetry, connected_components_r, exp_l1_dist, GraphTelemetry, NtGraph,
    SmoothOrdMode,
};
use crate::nt_carry::{OperatorSpectralReport, MIN_K_EV_FOR_LONG_RANGE};
use crate::part1_spectral::eigen_stats::compute_eigenvector_stats_c64;
use crate::part1_spectral::long_range::{
    compute_long_range_stats, stencil_eta_sq, RkBenchmarkPoint, W_FIT_K_MAX, W_FIT_K_MIN, W_K_MAX,
};
use crate::part2_hydro::propagator::CAYLEY_TAU;
use crate::part3_eth::eth::{
    analyze_eth_observable, normalize_real_obs, project_real_diag_to_eig, EigenDecomposition,
    EthObservableReport,
};
use crate::part4_cech_hodge::covers::verify_uniform_cover;
use crate::part4_cech_hodge::hodge::{HodgeDecompositionReport, HodgeEngine, SimplicialNerve};
use crate::part4_cech_hodge::spectral::{weights_pv, PoleStats, VerifiedHermitianEvd};
use crate::part4_cech_hodge::wilson::compute_cech_flux_direct_c64;

/// Number of evenly spaced window centers and jackknife blocks for unfolded Sigma^2(L).
pub const UNFOLDED_CENTERS: usize = 200;
pub const UNFOLDED_BLOCKS: usize = 10;

/// Halo-free `[25%, 75%]` core spectral long-range summary.
#[derive(Clone, Debug, Serialize)]
pub struct CoreLongRangeReport {
    pub d_active: usize,
    pub c_start: usize,
    pub c_end: usize,
    pub k_core: usize,
    pub mean_r_core: Option<f64>,
    pub se_r_core: Option<f64>,
    pub w10_theta_core: Option<f64>,
    pub w10_theta_core_se: Option<f64>,
    pub slope_w_core: Option<f64>,
    pub slope_w_core_se: Option<f64>,
    pub r2_w_core: Option<f64>,
}

/// Degree-3 polynomial rank-unfolded number variance on the `[25%, 75%]` `2 * atan(lambda)` core.
#[derive(Clone, Debug, Serialize)]
pub struct UnfoldedSigma2Point {
    pub l: f64,
    pub mean_n: f64,
    pub sigma2: f64,
    pub se_jack: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct UnfoldedSigma2Report {
    pub k_core: usize,
    pub poly_degree: usize,
    pub unfolding_monotonic: bool,
    pub n_non_monotonic_steps: usize,
    pub unfolding_max_abs_dev: f64,
    pub sigma2_l2: f64,
    pub sigma2_l2_se: f64,
    pub sigma2_l5: f64,
    pub sigma2_l5_se: f64,
    pub sigma2_l10: f64,
    pub sigma2_l10_se: f64,
    pub slope_sigma2: f64,
    pub slope_sigma2_se: f64,
    pub r2_sigma2: f64,
    pub points: Vec<UnfoldedSigma2Point>,
}

/// Compact Track IV bulk ETH summary extracted from `part3_eth::eth::EthObservableReport`.
#[derive(Clone, Debug, Serialize)]
pub struct Track4EthSummary {
    pub condition: String,
    pub operator: String,
    pub dim: usize,
    pub is_real: bool,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub obs_label: String,
    pub k_bulk: usize,
    pub parseval_sum_rule_err: f64,
    pub degen_offdiag_pair_frac: f64,
    pub sigma_diag_sq: f64,
    pub sigma_diag_sq_unbiased: f64,
    pub n_cells_used: usize,
    pub n_pairs_used: usize,
    pub r4_off: Option<f64>,
    pub r1_off: Option<f64>,
    pub ks_exp: Option<f64>,
    pub ks_chi2_1: Option<f64>,
    pub sigma_eth_025: Option<f64>,
    pub sigma_eth_025_unbiased: Option<f64>,
    pub sigma_eth_025_se_jack: Option<f64>,
    pub n_pairs_th_025: usize,
}

impl Track4EthSummary {
    fn from_report(
        condition: &str,
        operator: &str,
        is_real: bool,
        recon: f64,
        ortho: f64,
        r: EthObservableReport,
    ) -> Self {
        let fin = |v: f64| v.is_finite().then_some(v);
        Self {
            condition: condition.to_string(),
            operator: operator.to_string(),
            dim: r.dim_gc,
            is_real,
            evd_recon_res: recon,
            evd_ortho_err: ortho,
            obs_label: r.obs_label,
            k_bulk: r.k_bulk,
            parseval_sum_rule_err: r.parseval_sum_rule_err,
            degen_offdiag_pair_frac: r.degen_offdiag_pair_frac,
            sigma_diag_sq: r.sigma_diag_sq,
            sigma_diag_sq_unbiased: r.sigma_diag_sq_unbiased,
            n_cells_used: r.n_cells_used,
            n_pairs_used: r.n_pairs_used,
            r4_off: fin(r.r4_off),
            r1_off: fin(r.r1_off),
            ks_exp: fin(r.ks_exp),
            ks_chi2_1: fin(r.ks_chi2_1),
            sigma_eth_025: fin(r.sigma_eth_025),
            sigma_eth_025_unbiased: fin(r.sigma_eth_025_unbiased),
            sigma_eth_025_se_jack: fin(r.sigma_eth_025_se_jack),
            n_pairs_th_025: r.n_pairs_th_025,
        }
    }
}

/// Compact Track IV Cech-Hodge PV summary.
#[derive(Clone, Debug, Serialize)]
pub struct Track4HodgeSummary {
    pub condition: String,
    pub operator: String,
    pub cover_name: String,
    pub dim: usize,
    pub e0: f64,
    pub eta: f64,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub pole_delta_1: f64,
    pub pole_mult_1: usize,
    pub hodge: HodgeDecompositionReport,
}

/// Build `S0_Rank1_P2` (`S = {2}`, `M < 1024`): vertex `k` has `2^k`, edge `(k, k + 1)` carries `(1 + i)`.
pub fn build_rank1_p2(m_interior: usize) -> NtGraph {
    assert!(
        m_interior >= 4 && m_interior < 1024,
        "S0_Rank1_P2 expects 4 <= M < 1024, got {m_interior}"
    );
    let n_total = 2 * m_interior;
    let primes = [2u32];
    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    let mut mult_crossing_r = vec![false; m_interior];
    let mut exps: Vec<Vec<u32>> = Vec::with_capacity(n_total);

    for k in 0..n_total {
        exps.push(vec![k as u32]);
        if k + 1 < n_total {
            add_hermitian_edge(&mut raw, k, k + 1, c64::new(0.0, 1.0));
            add_hermitian_edge(&mut raw, k, k + 1, c64::new(1.0, 0.0));
            if k < m_interior && k + 1 >= m_interior {
                mult_crossing_r[k] = true;
            }
        }
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);

    NtGraph {
        condition: "S0_Rank1_P2".to_string(),
        primes: primes.to_vec(),
        n_total,
        m_interior,
        adj,
        exps,
        telemetry: GraphTelemetry {
            condition: "S0_Rank1_P2".to_string(),
            primes: primes.to_vec(),
            n_total,
            m_interior,
            x_m_bits: m_interior as u32,
            x_m_ln: ((m_interior - 1) as f64) * std::f64::consts::LN_2,
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime: vec![(2, 0.0)],
            mean_ord_l1_jump: 1.0,
        },
    }
}

/// Build equal-norm Beurling lattice `N_0^d` (`d ∈ {2, 3}`) sorted by `(sum v_j, v_0, ..., v_{d-2})`
/// with `+i/-i` lattice edges and optional `+1` order-successor chain, obeying Zero-Amputation.
pub fn build_beurling_equal_norm(
    cond_name: &str,
    dim_d: usize,
    m_interior: usize,
    with_ord: bool,
) -> NtGraph {
    assert!(dim_d == 2 || dim_d == 3, "dim_d must be 2 or 3, got {dim_d}");
    assert!(m_interior >= 4);

    let mut tuples: Vec<Vec<u32>> = Vec::new();
    let mut s_max_opt: Option<u32> = None;
    let mut s = 0u32;
    loop {
        if dim_d == 2 {
            for v0 in 0..=s {
                tuples.push(vec![v0, s - v0]);
                if s_max_opt.is_none() && tuples.len() == m_interior {
                    s_max_opt = Some(s);
                }
            }
        } else {
            for v0 in 0..=s {
                for v1 in 0..=(s - v0) {
                    tuples.push(vec![v0, v1, s - v0 - v1]);
                    if s_max_opt.is_none() && tuples.len() == m_interior {
                        s_max_opt = Some(s);
                    }
                }
            }
        }
        if let Some(s_max) = s_max_opt {
            if s >= s_max + 1 && tuples.len() >= 2 * m_interior {
                break;
            }
        }
        s += 1;
    }

    let n_total = tuples.len();
    let s_max = s_max_opt.expect("s_max found");
    let mut lookup: HashMap<Vec<u32>, usize> = HashMap::with_capacity(n_total * 2);
    for (idx, v) in tuples.iter().enumerate() {
        lookup.insert(v.clone(), idx);
    }

    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    let mut mult_crossing_r = vec![false; m_interior];

    for u in 0..n_total {
        for ax in 0..dim_d {
            let mut nxt = tuples[u].clone();
            nxt[ax] += 1;
            if let Some(&v) = lookup.get(&nxt) {
                add_hermitian_edge(&mut raw, u, v, c64::new(0.0, 1.0));
                if u < m_interior && v >= m_interior {
                    mult_crossing_r[u] = true;
                }
            } else {
                assert!(
                    u >= m_interior,
                    "Beurling Zero-Amputation violated for {cond_name}: u={u}, ax={ax}"
                );
            }
        }
    }

    let primes: Vec<u32> = (1..=dim_d as u32).collect();
    let mut rho_comm_by_prime: Vec<(u32, f64)> = Vec::with_capacity(dim_d);
    let mut l1_sum = 0usize;
    let mut l1_count = 0usize;

    if with_ord {
        for k in 0..(n_total - 1) {
            add_hermitian_edge(&mut raw, k, k + 1, c64::new(1.0, 0.0));
            if k + 1 < m_interior {
                l1_sum += exp_l1_dist(&tuples[k], &tuples[k + 1]);
                l1_count += 1;
            }
        }
        for ax in 0..dim_d {
            let mut defect = 0usize;
            for k in 0..m_interior {
                let mut vk_p = tuples[k].clone();
                vk_p[ax] += 1;
                let mut vk1_p = tuples[k + 1].clone();
                vk1_p[ax] += 1;
                let idx_k = lookup[&vk_p];
                let commutes = lookup
                    .get(&vk1_p)
                    .is_some_and(|&idx_k1| idx_k + 1 == idx_k1);
                if !commutes {
                    defect += 1;
                }
            }
            rho_comm_by_prime.push((primes[ax], (defect as f64) / (m_interior as f64)));
        }
    } else {
        for &p in &primes {
            rho_comm_by_prime.push((p, 0.0));
        }
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
    let mean_ord_l1_jump = if l1_count == 0 {
        0.0
    } else {
        (l1_sum as f64) / (l1_count as f64)
    };

    NtGraph {
        condition: cond_name.to_string(),
        primes: primes.clone(),
        n_total,
        m_interior,
        adj,
        exps: tuples,
        telemetry: GraphTelemetry {
            condition: cond_name.to_string(),
            primes,
            n_total,
            m_interior,
            x_m_bits: s_max + 1,
            x_m_ln: s_max as f64,
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime,
            mean_ord_l1_jump,
        },
    }
}

/// Build an S-smooth Archimedean graph with purely real (`+1`) multiplicative & order edges.
pub fn build_smooth_real_graph(cond_name: &str, primes: &[u32], m_interior: usize) -> NtGraph {
    build_smooth_graph_with_mult_weight(
        cond_name,
        primes,
        m_interior,
        SmoothOrdMode::GlobalArchimedean,
        c64::new(1.0, 0.0),
    )
}

/// Exact cumulative BFS ball volumes `[|B(M/2, 0)|, ..., |B(M/2, max_r)|]` inside `R_M = 0..m_interior`.
pub fn interior_midpoint_bfs_balls(graph: &NtGraph, max_r: usize) -> Vec<usize> {
    let m = graph.m_interior;
    let src = m / 2;
    let mut dist = vec![usize::MAX; m];
    let mut q = VecDeque::new();
    dist[src] = 0;
    q.push_back(src);

    let mut counts = vec![0usize; max_r + 1];
    counts[0] = 1;

    while let Some(u) = q.pop_front() {
        let d = dist[u];
        if d >= max_r {
            continue;
        }
        for &(v, _) in &graph.adj[u] {
            if v < m && dist[v] == usize::MAX {
                dist[v] = d + 1;
                counts[d + 1] += 1;
                q.push_back(v);
            }
        }
    }

    let mut cum = Vec::with_capacity(max_r + 1);
    let mut running = 0usize;
    for c in counts {
        running += c;
        cum.push(running);
    }
    cum
}

/// Extract active eigenvalues (`|lambda| >= 1e-10`) on the exact `[25%, 75%]` halo-free core.
pub fn extract_core_eigenvalues(sorted_evals: &[f64]) -> (usize, usize, usize, usize, Vec<f64>) {
    assert!(
        sorted_evals.windows(2).all(|w| w[0] <= w[1]),
        "Eigenvalues must be sorted ascending"
    );
    let active: Vec<f64> = sorted_evals
        .iter()
        .copied()
        .filter(|&lam| lam.abs() >= 1e-10)
        .collect();
    let d_active = active.len();
    let c_start = d_active / 4;
    let c_end = (3 * d_active) / 4;
    let core = active[c_start..c_end].to_vec();
    let k_core = core.len();
    (d_active, c_start, c_end, k_core, core)
}

/// Compute halo-free `[25%, 75%]` core `<r>` and `W_theta(10)` + `slope_W` (`k = 2..=10`).
pub fn compute_core_long_range(sorted_evals: &[f64]) -> CoreLongRangeReport {
    let (d_active, c_start, c_end, k_core, core) = extract_core_eigenvalues(sorted_evals);

    let (mean_r_core, se_r_core) = if k_core >= 12 {
        let (mr, sr) = compute_subband_gap_ratio_stats(&core);
        (Some(mr), Some(sr))
    } else {
        (None, None)
    };

    let (w10_theta_core, w10_theta_core_se, slope_w_core, slope_w_core_se, r2_w_core) =
        if k_core >= 75 {
            let theta: Vec<f64> = core.iter().map(|&lam| 2.0 * lam.atan()).collect();
            let mut fit_ln_k = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
            let mut fit_w = Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1);
            let mut loo_fit: [Vec<f64>; JACKKNIFE_BLOCKS] =
                std::array::from_fn(|_| Vec::with_capacity(W_FIT_K_MAX - W_FIT_K_MIN + 1));

            let mut w10 = 0.0f64;
            let mut w10_se = 0.0f64;
            for k in 1..=W_K_MAX {
                let scale = ((k * k) as f64) / 10.0;
                let eta_sq = stencil_eta_sq(&theta, k);
                let n_st = eta_sq.len();
                let w_val = scale * (eta_sq.iter().sum::<f64>() / (n_st as f64));
                let loo_means = non_straddling_loo_means(&eta_sq, k_core, 3 * k);
                let loo_w: Vec<f64> = loo_means.iter().map(|&m| scale * m).collect();
                let se_k = jackknife_se_from_loo(&loo_w);
                if k == 10 {
                    w10 = w_val;
                    w10_se = se_k;
                }
                if (W_FIT_K_MIN..=W_FIT_K_MAX).contains(&k) {
                    fit_ln_k.push((k as f64).ln());
                    fit_w.push(w_val);
                    for b in 0..JACKKNIFE_BLOCKS {
                        loo_fit[b].push(loo_w[b]);
                    }
                }
            }
            let (slope, _, r2) = ols_linear_fit(&fit_ln_k, &fit_w);
            let loo_slopes: Vec<f64> = (0..JACKKNIFE_BLOCKS)
                .map(|b| ols_linear_fit(&fit_ln_k, &loo_fit[b]).0)
                .collect();
            let slope_se = jackknife_se_from_loo(&loo_slopes);
            (Some(w10), Some(w10_se), Some(slope), Some(slope_se), Some(r2))
        } else {
            (None, None, None, None, None)
        };

    CoreLongRangeReport {
        d_active,
        c_start,
        c_end,
        k_core,
        mean_r_core,
        se_r_core,
        w10_theta_core,
        w10_theta_core_se,
        slope_w_core,
        slope_w_core_se,
        r2_w_core,
    }
}

/// Degree-3 polynomial rank unfolding of `theta = 2 * atan(lambda)` on the `[25%, 75%]` core,
/// computing `Sigma^2(L) ± se_jack` over `L ∈ {2.0, 2.5, ..., 10.0}` via 200 window centers.
pub fn compute_unfolded_sigma2_core(sorted_evals: &[f64]) -> UnfoldedSigma2Report {
    let (_, _, _, k_core, core) = extract_core_eigenvalues(sorted_evals);
    assert!(
        k_core >= 30,
        "Need at least 30 core eigenvalues for unfolded Sigma^2(L), got {k_core}"
    );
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

    let coeffs_mat = design.qr().solve_lstsq(&y_stair);
    let mut coeffs = [0.0f64; NCOLS];
    for deg in 0..NCOLS {
        coeffs[deg] = coeffs_mat[(deg, 0)];
    }

    let mut u = Vec::with_capacity(k_core);
    let mut max_dev = 0.0f64;
    for j in 0..k_core {
        let t = (theta[j] - mid) / half_span;
        let mut val = coeffs[DEG];
        for deg in (0..DEG).rev() {
            val = val * t + coeffs[deg];
        }
        max_dev = max_dev.max((val - (j as f64)).abs());
        u.push(val);
    }

    let n_non_monotonic_steps = u.windows(2).filter(|w| w[0] > w[1]).count();
    let monotonic = n_non_monotonic_steps == 0;
    let u_first = u.iter().copied().fold(f64::INFINITY, f64::min);
    let u_last = u.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    let mut points = Vec::with_capacity(17);
    let mut loo_curves: [Vec<f64>; UNFOLDED_BLOCKS] =
        std::array::from_fn(|_| Vec::with_capacity(17));
    let block_sz = UNFOLDED_CENTERS / UNFOLDED_BLOCKS;

    for idx in 0..=16 {
        let l = 2.0 + 0.5 * (idx as f64);
        let c_min = u_first + 0.5 * l;
        let c_max = u_last - 0.5 * l;
        assert!(
            c_max > c_min,
            "Unfolded core span [{u_first}, {u_last}] too short for L={l}"
        );

        let mut counts = Vec::with_capacity(UNFOLDED_CENTERS);
        for m in 0..UNFOLDED_CENTERS {
            let c = c_min + (c_max - c_min) * (m as f64) / ((UNFOLDED_CENTERS - 1) as f64);
            let lo = c - 0.5 * l;
            let hi = c + 0.5 * l;
            let cnt = if monotonic {
                let left = u.partition_point(|&val| val < lo);
                let right = u.partition_point(|&val| val <= hi);
                right - left
            } else {
                u.iter().filter(|&&val| val >= lo && val <= hi).count()
            };
            counts.push(cnt as f64);
        }

        let mean_n = counts.iter().sum::<f64>() / (UNFOLDED_CENTERS as f64);
        let sigma2 = counts
            .iter()
            .map(|&v| {
                let d = v - mean_n;
                d * d
            })
            .sum::<f64>()
            / ((UNFOLDED_CENTERS - 1) as f64);

        let mut loo_s2 = Vec::with_capacity(UNFOLDED_BLOCKS);
        let total_sum: f64 = counts.iter().sum();
        let total_sq: f64 = counts.iter().map(|&v| v * v).sum();
        for b in 0..UNFOLDED_BLOCKS {
            let b0 = b * block_sz;
            let b1 = b0 + block_sz;
            let b_sum: f64 = counts[b0..b1].iter().sum();
            let b_sq: f64 = counts[b0..b1].iter().map(|&v| v * v).sum();
            let keep_n = (UNFOLDED_CENTERS - block_sz) as f64;
            let keep_mean = (total_sum - b_sum) / keep_n;
            let keep_var = ((total_sq - b_sq) - keep_n * keep_mean * keep_mean).max(0.0)
                / (keep_n - 1.0);
            loo_s2.push(keep_var);
            loo_curves[b].push(keep_var);
        }
        let se_jack = jackknife_se_from_loo(&loo_s2);
        points.push(UnfoldedSigma2Point {
            l,
            mean_n,
            sigma2,
            se_jack,
        });
    }

    let xs: Vec<f64> = points.iter().map(|p| p.l.ln()).collect();
    let ys: Vec<f64> = points.iter().map(|p| p.sigma2).collect();
    let (slope, _, r2) = ols_linear_fit(&xs, &ys);
    let loo_slopes: Vec<f64> = (0..UNFOLDED_BLOCKS)
        .map(|b| ols_linear_fit(&xs, &loo_curves[b]).0)
        .collect();
    let slope_se = jackknife_se_from_loo(&loo_slopes);

    let pt_l2 = &points[0];
    let pt_l5 = &points[6];
    let pt_l10 = &points[16];

    UnfoldedSigma2Report {
        k_core,
        poly_degree: DEG,
        unfolding_monotonic: monotonic,
        n_non_monotonic_steps,
        unfolding_max_abs_dev: max_dev,
        sigma2_l2: pt_l2.sigma2,
        sigma2_l2_se: pt_l2.se_jack,
        sigma2_l5: pt_l5.sigma2,
        sigma2_l5_se: pt_l5.se_jack,
        sigma2_l10: pt_l10.sigma2,
        sigma2_l10_se: pt_l10.se_jack,
        slope_sigma2: slope,
        slope_sigma2_se: slope_se,
        r2_sigma2: r2,
        points,
    }
}

fn sorted_real_evd_from_c64(mat: MatRef<'_, c64>) -> EigenDecomposition {
    let dim = mat.nrows();
    assert_eq!(dim, mat.ncols());
    let mut rmat = Mat::<f64>::zeros(dim, dim);
    let mut im_sq = 0.0f64;
    for j in 0..dim {
        for i in 0..dim {
            let z = mat[(i, j)];
            rmat[(i, j)] = z.re;
            im_sq += z.im * z.im;
        }
    }
    assert!(
        im_sq.sqrt() < 1e-11,
        "Expected real matrix for Real ETH path, got ||Im||_F = {:.3e}",
        im_sq.sqrt()
    );
    let evd = rmat
        .self_adjoint_eigen(Side::Lower)
        .expect("Real symmetric EVD failed");
    let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
    let (recon_res, ortho_err) = verify_evd_f64(rmat.as_ref(), evd.U(), &evals_raw);
    drop(rmat);

    let mut perm: Vec<usize> = (0..dim).collect();
    perm.sort_by(|&i, &j| evals_raw[i].total_cmp(&evals_raw[j]).then_with(|| i.cmp(&j)));
    let evals: Vec<f64> = perm.iter().map(|&k| evals_raw[k]).collect();
    let u_raw = evd.U();
    let mut vecs = Mat::<f64>::zeros(dim, dim);
    for (new_j, &old_j) in perm.iter().enumerate() {
        for i in 0..dim {
            vecs[(i, new_j)] = u_raw[(i, old_j)];
        }
    }
    let phis: Vec<f64> = evals.iter().map(|&e| 2.0 * (CAYLEY_TAU * e).atan()).collect();
    EigenDecomposition::Real {
        dim,
        evals,
        phis,
        vecs,
        recon_res,
        ortho_err,
    }
}

fn sorted_complex_evd_from_c64(mat: MatRef<'_, c64>) -> EigenDecomposition {
    let dim = mat.nrows();
    assert_eq!(dim, mat.ncols());
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Complex Hermitian EVD failed");
    let s_col = evd.S().column_vector();
    let evals_raw: Vec<f64> = (0..dim).map(|i| s_col[i].re).collect();
    let (recon_res, ortho_err) = verify_evd_c64(mat, evd.U(), &evals_raw);

    let mut perm: Vec<usize> = (0..dim).collect();
    perm.sort_by(|&i, &j| evals_raw[i].total_cmp(&evals_raw[j]).then_with(|| i.cmp(&j)));
    let evals: Vec<f64> = perm.iter().map(|&k| evals_raw[k]).collect();
    let u_raw = evd.U();
    let mut vecs = Mat::<c64>::zeros(dim, dim);
    for (new_j, &old_j) in perm.iter().enumerate() {
        for i in 0..dim {
            vecs[(i, new_j)] = u_raw[(i, old_j)];
        }
    }
    let phis: Vec<f64> = evals.iter().map(|&e| 2.0 * (CAYLEY_TAU * e).atan()).collect();
    EigenDecomposition::Complex {
        dim,
        evals,
        phis,
        vecs,
        recon_res,
        ortho_err,
    }
}

/// Evaluate bulk ETH `(R_4, Sigma_ETH, ks_exp, ks_chi2_1)` on the deterministic middle-50% shell indicator.
pub fn run_bulk_eth_shell(
    condition: &str,
    operator: &str,
    mat: MatRef<'_, c64>,
    is_real: bool,
) -> Track4EthSummary {
    let evd = if is_real {
        sorted_real_evd_from_c64(mat)
    } else {
        sorted_complex_evd_from_c64(mat)
    };
    let dim = evd.dim();
    let recon = evd.recon_res();
    let ortho = evd.ortho_err();

    let o_raw: Vec<f64> = (0..dim)
        .map(|u| {
            if u >= dim / 4 && u < (3 * dim) / 4 {
                1.0
            } else {
                0.0
            }
        })
        .collect();
    let o_norm = normalize_real_obs(&o_raw);
    let o_eig = project_real_diag_to_eig(&evd, &o_norm);
    let rep = analyze_eth_observable("mid50_shell", &o_eig, evd.phis());
    Track4EthSummary::from_report(condition, operator, is_real, recon, ortho, rep)
}

/// Build an exact 4-fold `S^3` cross-polytope cover (`8` half-cut patches, `Betti = [1, 0, 0, 1]`)
/// from 16 contiguous rank strata `s = (u * 16) / dim` (`dim >= 16`).
pub fn build_s3_4fold_cover(dim: usize) -> Vec<Vec<usize>> {
    assert!(dim >= 16, "Need dim >= 16 for 16-stratum S^3 cover, got {dim}");
    let mut patches = vec![Vec::new(); 8];
    for u in 0..dim {
        let s = (u * 16) / dim;
        for bit in 0..4usize {
            let p_idx = 2 * bit + ((s >> bit) & 1);
            patches[p_idx].push(u);
        }
    }
    verify_uniform_cover(dim, &patches, 4);
    patches
}

/// Build an overlapping 4-patch `K_4` tetrahedron cover (`Betti = [1, 0, 0, 0]`) where strata
/// `0..4` lie in all 4 patches and strata `4..16` omit patch `(s - 4) / 3` (`dim >= 16`).
pub fn build_k4_4patch_cover(dim: usize) -> Vec<Vec<usize>> {
    assert!(dim >= 16, "Need dim >= 16 for 16-stratum K_4 cover, got {dim}");
    let mut patches = vec![Vec::new(); 4];
    for u in 0..dim {
        let s = (u * 16) / dim;
        if s < 4 {
            for patch in &mut patches {
                patch.push(u);
            }
        } else {
            let omit = (s - 4) / 3;
            for (p_idx, patch) in patches.iter_mut().enumerate() {
                if p_idx != omit {
                    patch.push(u);
                }
            }
        }
    }
    patches
}

fn build_operator_report_from_evd(
    op_name: &str,
    dim: usize,
    evals_raw: &[f64],
    vecs_ref: MatRef<'_, c64>,
    evd_rel_residual: f64,
    evd_ortho_err: f64,
    rk_bench: &[RkBenchmarkPoint],
    with_unfolded_sigma2: bool,
) -> (
    OperatorSpectralReport,
    CoreLongRangeReport,
    Option<UnfoldedSigma2Report>,
) {
    let mut evals_sorted = evals_raw.to_vec();
    evals_sorted.sort_by(|a, b| a.total_cmp(b));

    let (gap_filt, _) = compute_gap_ratio_stats(&evals_sorted, true);
    let (gap_raw, _) = compute_gap_ratio_stats(&evals_sorted, false);

    let (w10_theta, w10_theta_se, slope_w, slope_w_se) =
        if gap_filt.k_ev >= MIN_K_EV_FOR_LONG_RANGE {
            let lr = compute_long_range_stats(&evals_sorted, true, rk_bench);
            let wp10 = lr
                .w_points
                .iter()
                .find(|pt| pt.k == 10)
                .expect("Missing k=10 point in w_points");
            (
                Some(wp10.w_theta),
                Some(wp10.se_jack_w_theta),
                Some(lr.slope_w),
                Some(lr.se_jack_slope_w),
            )
        } else {
            (None, None, None, None)
        };

    let (i2_tilde_mean, i2_tilde_se, ipr_raw_mean, ds_tilde_mean, ks_goe, ks_gue, q_t_mean) =
        if gap_filt.d_active >= 4 {
            let es = compute_eigenvector_stats_c64(evals_raw, vecs_ref, true, false, false);
            (
                Some(es.i2_tilde_mean),
                Some(es.i2_tilde_se_jack),
                Some(es.ipr_raw_mean),
                Some(es.ds_tilde_mean),
                Some(es.ks_goe),
                Some(es.ks_gue),
                Some(es.q_t_mean),
            )
        } else {
            (None, None, None, None, None, None, None)
        };

    let spec = OperatorSpectralReport {
        operator: op_name.to_string(),
        dim,
        evd_rel_residual,
        evd_ortho_err,
        k_ev: gap_filt.k_ev,
        null_kernel_count: gap_filt.null_kernel_count,
        d_active: gap_filt.d_active,
        degeneracy_fraction_filtered: gap_filt.degeneracy_fraction,
        degeneracy_fraction_raw: gap_raw.degeneracy_fraction,
        mean_r: gap_filt.mean_r,
        se_r: gap_filt.se_jack,
        z_poi: gap_filt.z_poi,
        z_goe: gap_filt.z_goe,
        z_gue: gap_filt.z_gue,
        w10_theta,
        w10_theta_se,
        slope_w,
        slope_w_se,
        i2_tilde_mean,
        i2_tilde_se,
        ipr_raw_mean,
        ds_tilde_mean,
        ks_goe,
        ks_gue,
        q_t_mean,
    };

    let core = compute_core_long_range(&evals_sorted);
    let unfolded = if with_unfolded_sigma2 {
        Some(compute_unfolded_sigma2_core(&evals_sorted))
    } else {
        None
    };

    (spec, core, unfolded)
}

/// Analyze an already-verified Hermitian EVD without performing a second dense diagonalization.
pub fn analyze_verified_evd_with_core(
    op_name: &str,
    evd: &VerifiedHermitianEvd,
    rk_bench: &[RkBenchmarkPoint],
) -> (OperatorSpectralReport, CoreLongRangeReport) {
    let (spec, core, _) = build_operator_report_from_evd(
        op_name,
        evd.dim,
        &evd.evals,
        evd.vecs.as_ref(),
        evd.recon_res,
        evd.ortho_err,
        rk_bench,
        false,
    );
    (spec, core)
}

/// Single-EVD analyzer computing standard `[15%, 85%]` diagnostics, `[25%, 75%]` core
/// long-range diagnostics, and optional degree-3 rank-unfolded `Sigma^2(L)` on the core.
pub fn analyze_operator_with_core(
    op_name: &str,
    mat: MatRef<'_, c64>,
    rk_bench: &[RkBenchmarkPoint],
    with_unfolded_sigma2: bool,
) -> (
    OperatorSpectralReport,
    CoreLongRangeReport,
    Option<UnfoldedSigma2Report>,
) {
    let dim = mat.nrows();
    assert_eq!(dim, mat.ncols(), "Operator {op_name} must be square");
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Hermitian EVD failed");
    let s_col = evd.S().column_vector();
    let evals_raw: Vec<f64> = (0..dim).map(|i| s_col[i].re).collect();

    let (evd_rel_residual, evd_ortho_err) = verify_evd_c64(mat, evd.U(), &evals_raw);
    assert!(
        evd_rel_residual < 1e-9 && evd_ortho_err < 1e-9,
        "EVD verification failed for {op_name}: res={evd_rel_residual:.3e}, ortho={evd_ortho_err:.3e}"
    );

    let out = build_operator_report_from_evd(
        op_name,
        dim,
        &evals_raw,
        evd.U(),
        evd_rel_residual,
        evd_ortho_err,
        rk_bench,
        with_unfolded_sigma2,
    );
    drop(evd);
    out
}

pub fn verified_evd_from_dense_c64(mat: MatRef<'_, c64>) -> VerifiedHermitianEvd {
    let dim = mat.nrows();
    assert_eq!(dim, mat.ncols());
    let evd = mat
        .self_adjoint_eigen(Side::Lower)
        .expect("Hermitian EVD failed in run_cech_hodge_pv_multi");
    let s_col = evd.S().column_vector();
    let evals_raw: Vec<f64> = (0..dim)
        .map(|i| {
            assert!(
                s_col[i].im.abs() < 1e-12,
                "Non-real eigenvalue in dense Cech-Hodge EVD: {:?}",
                s_col[i]
            );
            s_col[i].re
        })
        .collect();
    let (recon_res, ortho_err) = verify_evd_c64(mat, evd.U(), &evals_raw);
    assert!(
        recon_res < 1e-11 && ortho_err < 1e-11,
        "Dense Cech-Hodge EVD verification failed: res={recon_res:.3e}, ortho={ortho_err:.3e}"
    );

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

    VerifiedHermitianEvd {
        dim,
        evals,
        vecs,
        recon_res,
        ortho_err,
    }
}

/// Evaluate Cech-Wilson 2-Hodge cohomology using Cauchy PV resolvent `G_eta(e0)` from a dense
/// Hermitian matrix across multiple overlapping covers, reusing a single dense EVD and resolvent.
pub fn run_cech_hodge_pv_multi(
    condition: &str,
    operator: &str,
    mat: MatRef<'_, c64>,
    e0: f64,
    eta: f64,
    covers: &[(&str, Vec<Vec<usize>>)],
) -> Vec<Track4HodgeSummary> {
    let dim = mat.nrows();
    assert_eq!(dim, mat.ncols());

    let mut im_sq = 0.0f64;
    for j in 0..dim {
        for i in 0..dim {
            let im = mat[(i, j)].im;
            im_sq += im * im;
        }
    }
    if im_sq.sqrt() < 1e-11 {
        let mut rmat = Mat::<f64>::zeros(dim, dim);
        for j in 0..dim {
            for i in 0..dim {
                rmat[(i, j)] = mat[(i, j)].re;
            }
        }
        let evd = rmat
            .self_adjoint_eigen(Side::Lower)
            .expect("Real symmetric EVD failed in run_cech_hodge_pv_multi");
        let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
        let (evd_recon_res, evd_ortho_err) = verify_evd_f64(rmat.as_ref(), evd.U(), &evals_raw);
        assert!(
            evd_recon_res < 1e-11 && evd_ortho_err < 1e-11,
            "Real Cech-Hodge EVD verification failed: res={evd_recon_res:.3e}, ortho={evd_ortho_err:.3e}"
        );
        drop(rmat);
        drop(evd);

        let mut sorted_evals = evals_raw;
        sorted_evals.sort_by(f64::total_cmp);
        let dummy_evd = VerifiedHermitianEvd {
            dim,
            evals: sorted_evals,
            vecs: Mat::<c64>::zeros(0, 0),
            recon_res: evd_recon_res,
            ortho_err: evd_ortho_err,
        };
        let poles: PoleStats = dummy_evd.pole_stats(e0);

        return covers
            .iter()
            .map(|(cover_name, patches)| {
                let nerve = SimplicialNerve::from_patches(dim, patches);
                let engine = HodgeEngine::new(nerve);
                let phi = vec![0.0f64; engine.nerve.s2.len()];
                let hv = engine.decompose(&phi);
                Track4HodgeSummary {
                    condition: condition.to_string(),
                    operator: operator.to_string(),
                    cover_name: (*cover_name).to_string(),
                    dim,
                    e0,
                    eta,
                    evd_recon_res,
                    evd_ortho_err,
                    pole_delta_1: poles.delta_1,
                    pole_mult_1: poles.mult_1,
                    hodge: hv.report,
                }
            })
            .collect();
    }

    let evd = verified_evd_from_dense_c64(mat);
    let poles: PoleStats = evd.pole_stats(e0);
    let w_pv = weights_pv(&evd.evals, e0, eta);
    let g_pv = evd.reconstruct_resolvent(&w_pv);
    let evd_recon_res = evd.recon_res;
    let evd_ortho_err = evd.ortho_err;
    drop(evd);

    covers
        .iter()
        .map(|(cover_name, patches)| {
            let nerve = SimplicialNerve::from_patches(dim, patches);
            let engine = HodgeEngine::new(nerve);
            let phi = compute_cech_flux_direct_c64(&g_pv, patches, &engine.nerve.s2);
            let hv = engine.decompose(&phi);

            Track4HodgeSummary {
                condition: condition.to_string(),
                operator: operator.to_string(),
                cover_name: (*cover_name).to_string(),
                dim,
                e0,
                eta,
                evd_recon_res,
                evd_ortho_err,
                pole_delta_1: poles.delta_1,
                pole_mult_1: poles.mult_1,
                hodge: hv.report,
            }
        })
        .collect()
}

/// Single-cover wrapper around [`run_cech_hodge_pv_multi`].
pub fn run_cech_hodge_pv(
    condition: &str,
    operator: &str,
    mat: MatRef<'_, c64>,
    e0: f64,
    eta: f64,
    cover_name: &str,
    patches: &[Vec<usize>],
) -> Track4HodgeSummary {
    let mut res = run_cech_hodge_pv_multi(
        condition,
        operator,
        mat,
        e0,
        eta,
        &[(cover_name, patches.to_vec())],
    );
    res.pop()
        .expect("run_cech_hodge_pv_multi must return one summary")
}
