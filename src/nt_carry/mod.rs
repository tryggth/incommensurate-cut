pub mod cooperon;
pub mod corollaries;
pub mod graphs;
pub mod parity;
pub mod round2;
pub mod sparse_schur;
pub mod u1024;

use faer::{c64, Mat, MatRef, Side};
use serde::Serialize;

use crate::core::linalg::{symmetrize_hermitian_c64, verify_evd_c64};
use crate::core::stats::compute_gap_ratio_stats;
use crate::nt_carry::graphs::NtGraph;
use crate::part1_spectral::eigen_stats::compute_eigenvector_stats_c64;
use crate::part1_spectral::long_range::{compute_long_range_stats, RkBenchmarkPoint};

/// Minimum active eigenvalues required for 10-block jackknife long-range `W_theta(k)` stats.
pub const MIN_K_EV_FOR_LONG_RANGE: usize = 75;

/// Timing-free spectral diagnostics for a Hermitian matrix operator (`H_RR_gcc`, `H_eff`, `Sigma_dR`).
#[derive(Clone, Debug, Serialize)]
pub struct OperatorSpectralReport {
    pub operator: String,
    pub dim: usize,
    pub evd_rel_residual: f64,
    pub evd_ortho_err: f64,
    pub k_ev: usize,
    pub null_kernel_count: usize,
    pub d_active: usize,
    pub degeneracy_fraction_filtered: f64,
    pub degeneracy_fraction_raw: f64,
    pub mean_r: f64,
    pub se_r: f64,
    pub z_poi: Option<f64>,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
    pub w10_theta: Option<f64>,
    pub w10_theta_se: Option<f64>,
    pub slope_w: Option<f64>,
    pub slope_w_se: Option<f64>,
    pub i2_tilde_mean: Option<f64>,
    pub i2_tilde_se: Option<f64>,
    pub ipr_raw_mean: Option<f64>,
    pub ds_tilde_mean: Option<f64>,
    pub ks_goe: Option<f64>,
    pub ks_gue: Option<f64>,
    pub q_t_mean: Option<f64>,
}

/// Assemble the giant connected component interior Dirichlet Hamiltonian `H_{RR, gcc}` as a dense
/// Hermitian matrix, returning `(H_RR_gcc, num_components_r, gcc_size_r)`.
pub fn assemble_dirichlet_gcc_c64(graph: &NtGraph) -> (Mat<c64>, usize, usize) {
    let m = graph.m_interior;
    let (num_comp, gcc_nodes) = graphs::connected_components_r(m, &graph.adj);
    let k = gcc_nodes.len();
    let mut g2l = vec![usize::MAX; m];
    for (loc, &glob) in gcc_nodes.iter().enumerate() {
        g2l[glob] = loc;
    }

    let mut h_rr = Mat::<c64>::zeros(k, k);
    for (i_loc, &u) in gcc_nodes.iter().enumerate() {
        for &(v, w) in &graph.adj[u] {
            if v < m {
                let j_loc = g2l[v];
                if j_loc != usize::MAX {
                    h_rr[(i_loc, j_loc)] = w;
                }
            }
        }
    }
    let asym = symmetrize_hermitian_c64(&mut h_rr);
    assert!(
        asym < 1e-12,
        "Dirichlet H_RR Hermitian asymmetry {asym:.3e} >= 1e-12 ({})",
        graph.condition
    );
    (h_rr, num_comp, k)
}

/// Full EVD + spectral gap-ratio + long-range `W_theta(10)` + Porter-Thomas eigenvector analysis
/// for a Hermitian `dim x dim` matrix, verified against `verify_evd_c64`.
pub fn analyze_hermitian_operator(
    op_name: &str,
    mat: MatRef<'_, c64>,
    rk_bench: &[RkBenchmarkPoint],
) -> OperatorSpectralReport {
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

    let mut evals_sorted = evals_raw.clone();
    evals_sorted.sort_by(|a, b| a.total_cmp(b));

    let (gap_filt, _) = compute_gap_ratio_stats(&evals_sorted, true);
    let (gap_raw, _) = compute_gap_ratio_stats(&evals_sorted, false);

    let (w10_theta, w10_theta_se, slope_w, slope_w_se) = if gap_filt.k_ev >= MIN_K_EV_FOR_LONG_RANGE {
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
            let es = compute_eigenvector_stats_c64(&evals_raw, evd.U(), true, false, false);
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

    OperatorSpectralReport {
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
    }
}
