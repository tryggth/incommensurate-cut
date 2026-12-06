use std::time::Instant;

use faer::c64;
use serde::Serialize;

use crate::core::stats::ols_linear_fit;
use crate::part2_hydro::propagator::{
    cayley_step_cg, chebyshev_coeffs, chebyshev_step_c64, CgWorkspace, CAYLEY_TAU, CHEB_E_MAX,
    CHEB_ORDER, MAX_UNITARITY_DRIFT,
};
use crate::part2_hydro::weyl::InducedSparseGraph;

/// Single time-step measurement along a matrix-free wavepacket trajectory.
#[derive(Clone, Debug, Serialize)]
pub struct HydroStepPoint {
    pub step: usize,
    pub com_x: f64,
    pub com_y: f64,
    pub com_z: f64,
    pub msd: f64,
    pub var_par: f64,
    pub var_perp1: f64,
    pub var_perp2: f64,
    pub var_perp: f64,
    pub inst_aniso: f64,
    /// Intrinsic 120-degree hexagonal metric MSD `C_xx - C_xy + C_yy` (2D p3_m only).
    pub msd_hex: Option<f64>,
    /// Intrinsic 120-degree hexagonal metric eigenvalue ratio `lam_max / lam_min` (1.000 on C_3-symmetric p3_m).
    pub inst_hex_aniso: Option<f64>,
    pub seam_weight: f64,
    pub s_ell2: f64,
    pub s_ell4: f64,
    pub cg_iters: usize,
    pub cg_rel_res: f64,
    pub norm_drift: f64,
}

/// Complete deterministic Track B large-N wavepacket hydrodynamic summary.
#[derive(Clone, Debug, Serialize)]
pub struct TrackBHydroReport {
    pub run_id: String,
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub propagator_kind: String,
    pub spatial_dim: usize,
    pub m: u32,
    pub n_total: usize,
    pub dim_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub n_core_init: usize,
    pub init_center: [u32; 3],
    pub n_steps: usize,
    pub max_cg_iters: usize,
    pub max_cg_rel_res: f64,
    pub max_unitarity_drift: f64,
    pub msd_n5: f64,
    pub msd_n20: f64,
    pub msd_n60: f64,
    pub msd_end: f64,
    pub seam_weight_n20: f64,
    pub seam_weight_n60: f64,
    pub seam_weight_end: f64,
    pub alpha_early_2_10: f64,
    pub alpha_hydro_20_60: f64,
    pub alpha_late_60_end: Option<f64>,
    pub d_eff_20_60: f64,
    pub r2_msd_20_60: f64,
    pub d_par_20_60: f64,
    pub d_perp_20_60: f64,
    pub aniso_ratio_20_60: f64,
    /// Intrinsic hexagonal metric effective diffusivity `slope(msd_hex) / 4` over n in 20..=60 (2D p3_m only).
    pub d_hex_eff_20_60: Option<f64>,
    /// Intrinsic hexagonal metric diffusivity-tensor eigenvalue ratio `lam_max / lam_min` over n in 20..=60 (2D p3_m only).
    pub hex_aniso_ratio_20_60: Option<f64>,
    pub inst_aniso_n5: f64,
    pub inst_aniso_n20: f64,
    pub inst_aniso_n50: f64,
    pub inst_hex_aniso_n20: Option<f64>,
    pub inst_hex_aniso_n50: Option<f64>,
    pub com_drift_par_n20: f64,
    pub com_drift_par_n60: f64,
    pub s_ell2_0: f64,
    pub s_ell2_20: f64,
    pub s_ell2_60: f64,
    pub s_ell2_end: f64,
    pub s_ell4_0: f64,
    pub s_ell4_20: f64,
    pub s_ell4_60: f64,
    pub s_ell4_end: f64,
    pub n_entropy_drops_ell2_1_60: usize,
    pub n_entropy_drops_ell4_1_60: usize,
    pub trajectory: Vec<HydroStepPoint>,
}

/// Eigenvalue ratio `lam_max / lam_min` of a symmetric 2x2 matrix `[[a, b], [b, c]]`.
#[inline]
fn sym2_eig_ratio(a: f64, b: f64, c: f64) -> f64 {
    let tr = a + c;
    let diff = a - c;
    let disc = (diff * diff + 4.0 * b * b).sqrt();
    let lam_max = 0.5 * (tr + disc);
    let lam_min = 0.5 * (tr - disc);
    if lam_min > 1e-15 {
        lam_max / lam_min
    } else {
        f64::NAN
    }
}

/// Transform 2D lattice-basis covariance `(cxx, cxy, cyy)` on 120-degree hexagonal `p3_m`
/// into physical orthonormal coordinates `(xi, eta) = (dx - 0.5*dy, (sqrt(3)/2)*dy)`.
#[inline]
pub fn hex_cov_2d(cxx: f64, cxy: f64, cyy: f64) -> (f64, f64, f64) {
    let c_xx_h = cxx - cxy + 0.25 * cyy;
    let c_yy_h = 0.75 * cyy;
    let c_xy_h = (0.5 * 3.0_f64.sqrt()) * (cxy - 0.5 * cyy);
    (c_xx_h, c_xy_h, c_yy_h)
}

/// Build deterministic symmetric-spinor core initial wavepacket psi_0.
pub fn init_symmetric_core_packet(
    graph: &InducedSparseGraph,
    use_centroid: bool,
) -> (Vec<c64>, usize, [u32; 3]) {
    let m = graph.m;
    let center = if use_centroid {
        let mut sx = 0.0f64;
        let mut sy = 0.0f64;
        let mut sz = 0.0f64;
        for c in &graph.coords {
            sx += c.x as f64;
            sy += c.y as f64;
            sz += c.z as f64;
        }
        let inv = 1.0 / (graph.dim as f64);
        let cx = (sx * inv).round().clamp(1.0, (m - 1) as f64) as u32;
        let cy = (sy * inv).round().clamp(1.0, (m - 1) as f64) as u32;
        let cz = if graph.spatial_dim == 3 {
            (sz * inv).round().clamp(1.0, (m - 1) as f64) as u32
        } else {
            0
        };
        [cx, cy, cz]
    } else if graph.spatial_dim == 3 {
        [m / 2, m / 2, m / 2]
    } else {
        [m / 2, m / 2, 0]
    };

    let mut active_core = Vec::new();
    for (u, c) in graph.coords.iter().enumerate() {
        let in_x = c.x == center[0] - 1 || c.x == center[0];
        let in_y = c.y == center[1] - 1 || c.y == center[1];
        let in_z = if graph.spatial_dim == 3 {
            c.z == center[2] - 1 || c.z == center[2]
        } else {
            true
        };
        if in_x && in_y && in_z {
            active_core.push(u);
        }
    }
    assert!(
        !active_core.is_empty(),
        "Empty core packet on {} ({}) at center {:?}",
        graph.group_label,
        graph.cut_label,
        center
    );

    let amp = 1.0 / (active_core.len() as f64).sqrt();
    let mut psi = vec![c64::new(0.0, 0.0); graph.dim];
    for &u in &active_core {
        psi[u] = c64::new(amp, 0.0);
    }
    (psi, active_core.len(), center)
}

fn coarse_entropy(graph: &InducedSparseGraph, probs: &[f64], ell: u32, buf: &mut [f64]) -> f64 {
    let gs = (graph.m / ell) as usize;
    buf.fill(0.0);
    if graph.spatial_dim == 3 {
        for (u, c) in graph.coords.iter().enumerate() {
            let cx = (c.x / ell) as usize;
            let cy = (c.y / ell) as usize;
            let cz = (c.z / ell) as usize;
            buf[(cx * gs + cy) * gs + cz] += probs[u];
        }
    } else {
        for (u, c) in graph.coords.iter().enumerate() {
            let cx = (c.x / ell) as usize;
            let cy = (c.y / ell) as usize;
            buf[cx * gs + cy] += probs[u];
        }
    }
    let mut s = 0.0f64;
    for &p in buf.iter() {
        if p > 1e-30 {
            s -= p * p.ln();
        }
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn measure_step(
    graph: &InducedSparseGraph,
    psi: &[c64],
    step: usize,
    cg_iters: usize,
    cg_rel_res: f64,
    norm_drift: f64,
    probs_buf: &mut [f64],
    cell2_buf: &mut [f64],
    cell4_buf: &mut [f64],
) -> (HydroStepPoint, Option<[f64; 3]>) {
    let mut total_p = 0.0f64;
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    let mut sz = 0.0f64;
    let mut seam_weight = 0.0f64;

    for (u, c) in graph.coords.iter().enumerate() {
        let z = psi[u];
        let p = z.re * z.re + z.im * z.im;
        probs_buf[u] = p;
        total_p += p;
        sx += p * (c.x as f64);
        sy += p * (c.y as f64);
        sz += p * (c.z as f64);
        let on_seam = if graph.spatial_dim == 3 {
            c.x == 0 || c.y == 0 || c.z == 0
        } else {
            c.x == 0 || c.y == 0
        };
        if on_seam {
            seam_weight += p;
        }
    }

    let inv_p = 1.0 / total_p;
    let com_x = sx * inv_p;
    let com_y = sy * inv_p;
    let com_z = sz * inv_p;

    let mut cxx = 0.0f64;
    let mut cyy = 0.0f64;
    let mut czz = 0.0f64;
    let mut cxy = 0.0f64;
    let mut cyz = 0.0f64;
    let mut czx = 0.0f64;

    for (u, c) in graph.coords.iter().enumerate() {
        let p = probs_buf[u] * inv_p;
        let dx = (c.x as f64) - com_x;
        let dy = (c.y as f64) - com_y;
        let dz = (c.z as f64) - com_z;
        cxx += p * dx * dx;
        cyy += p * dy * dy;
        czz += p * dz * dz;
        cxy += p * dx * dy;
        cyz += p * dy * dz;
        czx += p * dz * dx;
    }

    let msd = cxx + cyy + czz;

    let (var_par, var_perp1, var_perp2, var_perp) = if graph.spatial_dim == 3 {
        let vp = (cxx + cyy + czz + 2.0 * (cxy + cyz + czx)) / 3.0;
        let vp1 = (cxx + cyy - 2.0 * cxy) / 2.0;
        let vp2 = (cxx + cyy + 4.0 * czz + 2.0 * cxy - 4.0 * cyz - 4.0 * czx) / 6.0;
        (vp, vp1, vp2, 0.5 * (vp1 + vp2))
    } else {
        let vp = (cxx + cyy + 2.0 * cxy) / 2.0;
        let vp1 = (cxx + cyy - 2.0 * cxy) / 2.0;
        (vp, vp1, vp1, vp1)
    };
    let inst_aniso = if var_perp > 1e-15 {
        var_par / var_perp
    } else {
        1.0
    };

    let (msd_hex, inst_hex_aniso, hex_cov_opt) = if graph.spatial_dim == 2 {
        let (hx, hxy, hy) = hex_cov_2d(cxx, cxy, cyy);
        let ratio = sym2_eig_ratio(hx, hxy, hy);
        (Some(hx + hy), Some(ratio), Some([hx, hxy, hy]))
    } else {
        (None, None, None)
    };

    let s_ell2 = coarse_entropy(graph, probs_buf, 2, cell2_buf);
    let s_ell4 = coarse_entropy(graph, probs_buf, 4, cell4_buf);

    (
        HydroStepPoint {
            step,
            com_x,
            com_y,
            com_z,
            msd,
            var_par,
            var_perp1,
            var_perp2,
            var_perp,
            inst_aniso,
            msd_hex,
            inst_hex_aniso,
            seam_weight,
            s_ell2,
            s_ell4,
            cg_iters,
            cg_rel_res,
            norm_drift,
        },
        hex_cov_opt,
    )
}

/// Propagator selector for Track B wavepacket runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropagatorKind {
    RationalCayley,
    ChebyshevContinuous,
}

impl PropagatorKind {
    pub fn label(self) -> &'static str {
        match self {
            PropagatorKind::RationalCayley => "cayley_tau0.5",
            PropagatorKind::ChebyshevContinuous => "chebyshev_dt1.0_K40",
        }
    }
}

/// Run a complete Track B matrix-free wavepacket hydrodynamic trajectory,
/// returning `(report, elapsed_seconds)`.
pub fn run_track_b_hydro(
    run_id: &str,
    graph: &InducedSparseGraph,
    condition: &str,
    n_steps: usize,
    use_centroid: bool,
    prop_kind: PropagatorKind,
) -> (TrackBHydroReport, f64) {
    let t0 = Instant::now();
    assert_eq!(graph.m % 4, 0, "Track B requires m divisible by 4 for ell=2,4 entropy");
    let (mut psi_cur, n_core_init, init_center) = init_symmetric_core_packet(graph, use_centroid);
    let mut psi_next = vec![c64::new(0.0, 0.0); graph.dim];

    let mut probs_buf = vec![0.0f64; graph.dim];
    let n_c2 = if graph.spatial_dim == 3 {
        let g = (graph.m / 2) as usize;
        g * g * g
    } else {
        let g = (graph.m / 2) as usize;
        g * g
    };
    let n_c4 = if graph.spatial_dim == 3 {
        let g = (graph.m / 4) as usize;
        g * g * g
    } else {
        let g = (graph.m / 4) as usize;
        g * g
    };
    let mut cell2_buf = vec![0.0f64; n_c2];
    let mut cell4_buf = vec![0.0f64; n_c4];

    let mut trajectory = Vec::with_capacity(n_steps + 1);
    let mut hex_covs: Vec<Option<[f64; 3]>> = Vec::with_capacity(n_steps + 1);
    let (p0, hc0) = measure_step(
        graph,
        &psi_cur,
        0,
        0,
        0.0,
        0.0,
        &mut probs_buf,
        &mut cell2_buf,
        &mut cell4_buf,
    );
    trajectory.push(p0);
    hex_covs.push(hc0);

    let mut max_cg_iters = 0usize;
    let mut max_cg_rel_res = 0.0f64;
    let mut max_unitarity_drift = 0.0f64;

    match prop_kind {
        PropagatorKind::RationalCayley => {
            let mut ws = CgWorkspace::new(graph.dim);
            for step in 1..=n_steps {
                let st = cayley_step_cg(graph, CAYLEY_TAU, &psi_cur, &mut psi_next, &mut ws);
                let drift = (st.norm_after - 1.0).abs();
                assert!(
                    drift < MAX_UNITARITY_DRIFT,
                    "Unitarity drift {drift:e} >= {MAX_UNITARITY_DRIFT:e} at step {step} on {run_id}"
                );
                if st.iters > max_cg_iters {
                    max_cg_iters = st.iters;
                }
                if st.rel_residual > max_cg_rel_res {
                    max_cg_rel_res = st.rel_residual;
                }
                if drift > max_unitarity_drift {
                    max_unitarity_drift = drift;
                }
                std::mem::swap(&mut psi_cur, &mut psi_next);
                let (pt, hc) = measure_step(
                    graph,
                    &psi_cur,
                    step,
                    st.iters,
                    st.rel_residual,
                    drift,
                    &mut probs_buf,
                    &mut cell2_buf,
                    &mut cell4_buf,
                );
                trajectory.push(pt);
                hex_covs.push(hc);
            }
        }
        PropagatorKind::ChebyshevContinuous => {
            let coeffs = chebyshev_coeffs(1.0, CHEB_E_MAX, CHEB_ORDER);
            let z = c64::new(0.0, 0.0);
            let mut t_prev = vec![z; graph.dim];
            let mut t_curr = vec![z; graph.dim];
            let mut t_next = vec![z; graph.dim];
            for step in 1..=n_steps {
                let norm_after = chebyshev_step_c64(
                    graph,
                    &coeffs,
                    CHEB_E_MAX,
                    &psi_cur,
                    &mut psi_next,
                    &mut t_prev,
                    &mut t_curr,
                    &mut t_next,
                );
                let drift = (norm_after - 1.0).abs();
                assert!(
                    drift < MAX_UNITARITY_DRIFT,
                    "Chebyshev unitarity drift {drift:e} >= {MAX_UNITARITY_DRIFT:e} at step {step} on {run_id}"
                );
                if drift > max_unitarity_drift {
                    max_unitarity_drift = drift;
                }
                std::mem::swap(&mut psi_cur, &mut psi_next);
                let (pt, hc) = measure_step(
                    graph,
                    &psi_cur,
                    step,
                    CHEB_ORDER,
                    0.0,
                    drift,
                    &mut probs_buf,
                    &mut cell2_buf,
                    &mut cell4_buf,
                );
                trajectory.push(pt);
                hex_covs.push(hc);
            }
        }
    }

    let fit_alpha = |t_lo: usize, t_hi: usize| -> f64 {
        let hi = t_hi.min(n_steps);
        if hi <= t_lo + 1 {
            return f64::NAN;
        }
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for pt in &trajectory[t_lo..=hi] {
            if pt.msd > 1e-12 {
                xs.push((pt.step as f64).ln());
                ys.push(pt.msd.ln());
            }
        }
        ols_linear_fit(&xs, &ys).0
    };

    let alpha_early_2_10 = fit_alpha(2, 10);
    let hydro_hi = 60.min(n_steps);
    let alpha_hydro_20_60 = fit_alpha(20, hydro_hi);
    let alpha_late_60_end = if n_steps > 80 {
        Some(fit_alpha(60, n_steps))
    } else {
        None
    };

    let ts: Vec<f64> = (20..=hydro_hi).map(|t| t as f64).collect();
    let msds: Vec<f64> = (20..=hydro_hi).map(|t| trajectory[t].msd).collect();
    let vpars: Vec<f64> = (20..=hydro_hi).map(|t| trajectory[t].var_par).collect();
    let vperps: Vec<f64> = (20..=hydro_hi).map(|t| trajectory[t].var_perp).collect();

    let (slope_msd, _, r2_msd_20_60) = ols_linear_fit(&ts, &msds);
    let (slope_par, _, _) = ols_linear_fit(&ts, &vpars);
    let (slope_perp, _, _) = ols_linear_fit(&ts, &vperps);

    let d_eff_20_60 = slope_msd / (2.0 * (graph.spatial_dim as f64));
    let d_par_20_60 = 0.5 * slope_par;
    let d_perp_20_60 = 0.5 * slope_perp;
    let aniso_ratio_20_60 = if d_perp_20_60.abs() > 1e-12 {
        d_par_20_60 / d_perp_20_60
    } else {
        f64::NAN
    };

    let (d_hex_eff_20_60, hex_aniso_ratio_20_60) = if graph.spatial_dim == 2 && hydro_hi >= 21 {
        let hxs: Vec<f64> = (20..=hydro_hi).map(|t| hex_covs[t].unwrap()[0]).collect();
        let hxys: Vec<f64> = (20..=hydro_hi).map(|t| hex_covs[t].unwrap()[1]).collect();
        let hys: Vec<f64> = (20..=hydro_hi).map(|t| hex_covs[t].unwrap()[2]).collect();
        let (sl_xx, _, _) = ols_linear_fit(&ts, &hxs);
        let (sl_xy, _, _) = ols_linear_fit(&ts, &hxys);
        let (sl_yy, _, _) = ols_linear_fit(&ts, &hys);
        let d_xx = 0.5 * sl_xx;
        let d_xy = 0.5 * sl_xy;
        let d_yy = 0.5 * sl_yy;
        (Some(0.5 * (d_xx + d_yy)), Some(sym2_eig_ratio(d_xx, d_xy, d_yy)))
    } else {
        (None, None)
    };

    let com0 = (trajectory[0].com_x, trajectory[0].com_y, trajectory[0].com_z);
    let proj_par = |step: usize| -> f64 {
        let p = &trajectory[step.min(n_steps)];
        let dx = p.com_x - com0.0;
        let dy = p.com_y - com0.1;
        let dz = p.com_z - com0.2;
        if graph.spatial_dim == 3 {
            (dx + dy + dz) / 3.0f64.sqrt()
        } else {
            (dx + dy) / 2.0f64.sqrt()
        }
    };

    let mut n_drops_2 = 0usize;
    let mut n_drops_4 = 0usize;
    for t in 1..=hydro_hi {
        if trajectory[t].s_ell2 + 1e-12 < trajectory[t - 1].s_ell2 {
            n_drops_2 += 1;
        }
        if trajectory[t].s_ell4 + 1e-12 < trajectory[t - 1].s_ell4 {
            n_drops_4 += 1;
        }
    }

    let pt = |s: usize| &trajectory[s.min(n_steps)];

    (
        TrackBHydroReport {
            run_id: run_id.to_string(),
            group_label: graph.group_label.clone(),
            cut_label: graph.cut_label.clone(),
            condition: condition.to_string(),
            propagator_kind: prop_kind.label().to_string(),
            spatial_dim: graph.spatial_dim,
            m: graph.m,
            n_total: graph.audit.n_total,
            dim_gc: graph.dim,
            gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
            n_core_init,
            init_center,
            n_steps,
            max_cg_iters,
            max_cg_rel_res,
            max_unitarity_drift,
            msd_n5: pt(5).msd,
            msd_n20: pt(20).msd,
            msd_n60: pt(60).msd,
            msd_end: pt(n_steps).msd,
            seam_weight_n20: pt(20).seam_weight,
            seam_weight_n60: pt(60).seam_weight,
            seam_weight_end: pt(n_steps).seam_weight,
            alpha_early_2_10,
            alpha_hydro_20_60,
            alpha_late_60_end,
            d_eff_20_60,
            r2_msd_20_60,
            d_par_20_60,
            d_perp_20_60,
            aniso_ratio_20_60,
            d_hex_eff_20_60,
            hex_aniso_ratio_20_60,
            inst_aniso_n5: pt(5).inst_aniso,
            inst_aniso_n20: pt(20).inst_aniso,
            inst_aniso_n50: pt(50).inst_aniso,
            inst_hex_aniso_n20: pt(20).inst_hex_aniso,
            inst_hex_aniso_n50: pt(50).inst_hex_aniso,
            com_drift_par_n20: proj_par(20),
            com_drift_par_n60: proj_par(60),
            s_ell2_0: pt(0).s_ell2,
            s_ell2_20: pt(20).s_ell2,
            s_ell2_60: pt(60).s_ell2,
            s_ell2_end: pt(n_steps).s_ell2,
            s_ell4_0: pt(0).s_ell4,
            s_ell4_20: pt(20).s_ell4,
            s_ell4_60: pt(60).s_ell4,
            s_ell4_end: pt(n_steps).s_ell4,
            n_entropy_drops_ell2_1_60: n_drops_2,
            n_entropy_drops_ell4_1_60: n_drops_4,
            trajectory,
        },
        t0.elapsed().as_secs_f64(),
    )
}
