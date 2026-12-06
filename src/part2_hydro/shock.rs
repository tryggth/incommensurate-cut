use std::time::Instant;

use faer::linalg::matmul::matmul;
use faer::{c64, Accum, Mat, Par};
use serde::Serialize;

use crate::core::group::WeightScheme;
use crate::part2_hydro::propagator::{
    build_dense_cayley_unitary, cayley_step_cg, norm_sq_c64, CgWorkspace, CAYLEY_TAU,
    MAX_UNITARITY_DRIFT,
};
use crate::part2_hydro::weyl::{build_c3_uncut, build_c3_weyl, InducedSparseGraph};

/// Step-by-step measurement along a Track 1A many-fermion Riemann step-shock run.
#[derive(Clone, Debug, Serialize)]
pub struct ShockStepPoint {
    pub step: usize,
    pub n_slab: f64,
    pub n_slab_next: f64,
    pub j_out_slab: f64,
    pub continuity_err: f64,
    pub slab_flux_utilization: f64,
    pub j_left: f64,
    pub left_flux_utilization: f64,
    pub j_bond_left: f64,
    pub rho_left_in: f64,
    pub rho_left_out: f64,
    pub grad_rho_left: f64,
    pub rho_layers: Vec<f64>,
}

/// Complete deterministic Track 1A many-fermion Riemann step-shock & Fick's-law summary.
#[derive(Clone, Debug, Serialize)]
pub struct ShockReport {
    pub run_id: String,
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub method: String,
    pub m: u32,
    pub dim_gc: usize,
    pub k_occ: usize,
    pub cap_slab: f64,
    pub cap_left: f64,
    pub n_steps: usize,
    pub unitarity_err: f64,
    pub max_continuity_err: f64,
    pub max_slab_flux_utilization: f64,
    pub max_left_flux_utilization: f64,
    pub peak_util_step_slab: usize,
    pub peak_util_step_left: usize,
    pub kappa_fick_prop: f64,
    pub r2_fick_prop: f64,
    pub kappa_fick_ols: f64,
    pub r2_fick_ols: f64,
    pub fick_fit_points: usize,
    pub uphill_reversals_4_40: usize,
    pub uphill_reversals_0_59: usize,
    pub n_slab_0: f64,
    pub n_slab_20: f64,
    pub n_slab_60: f64,
    pub grad_rho_0: f64,
    pub grad_rho_20: f64,
    pub grad_rho_59: f64,
    pub trajectory: Vec<ShockStepPoint>,
}

/// Step-by-step measurement along a Track 1B 3D coherent phase-focused implosion run.
#[derive(Clone, Debug, Serialize)]
pub struct FocusStepPoint {
    pub step: usize,
    pub p_core: f64,
    pub max_site_prob: f64,
    pub msd: f64,
    pub j_out_core: Option<f64>,
    pub core_flux_utilization: Option<f64>,
    pub continuity_err: Option<f64>,
    pub cg_iters: usize,
    pub cg_rel_res: f64,
    pub norm_drift: f64,
}

/// Complete deterministic Track 1B 3D coherent phase-focused wavepacket implosion report.
#[derive(Clone, Debug, Serialize)]
pub struct FocusReport {
    pub run_id: String,
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub m: u32,
    pub dim_gc: usize,
    pub n_core_active: usize,
    pub cap_core_boundary: f64,
    pub n_focus_target: usize,
    pub n_steps: usize,
    pub p_core_0: f64,
    pub p_core_focus: f64,
    pub p_core_peak: f64,
    pub step_peak_core: usize,
    pub max_site_0: f64,
    pub max_site_focus: f64,
    pub max_site_peak: f64,
    pub msd_0: f64,
    pub msd_focus: f64,
    pub msd_end: f64,
    pub max_core_flux_utilization: f64,
    pub max_continuity_err: f64,
    pub max_cg_iters: usize,
    pub max_cg_rel_res: f64,
    pub max_unitarity_drift: f64,
    pub trajectory: Vec<FocusStepPoint>,
}

/// Summary of the Track 1B implosion comparison (Chiral-shell and Real-matched-shell controls).
#[derive(Clone, Debug, Serialize)]
pub struct FocusComparisonSummary {
    pub m: u32,
    pub n_focus: usize,
    pub shell_p_core_uncut: f64,
    pub shell_msd_uncut: f64,
    pub shell_p_core_uncut_real: f64,
    pub shell_msd_uncut_real: f64,
    pub runs: Vec<FocusReport>,
    pub suppression_p_core_chiral: f64,
    pub suppression_max_site_chiral: f64,
    pub suppression_p_core_real: f64,
    pub suppression_max_site_real: f64,
    pub suppression_p_core_real_matched: f64,
    pub suppression_max_site_real_matched: f64,
}

fn fit_fick_constitutive(gs: &[f64], js: &[f64]) -> (f64, f64, f64, f64) {
    if gs.len() < 2 {
        return (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    }
    let n = gs.len() as f64;
    let sum_gg: f64 = gs.iter().map(|&g| g * g).sum();
    let sum_gj: f64 = gs.iter().zip(js.iter()).map(|(&g, &j)| g * j).sum();
    let kappa_prop = if sum_gg > 1e-30 { sum_gj / sum_gg } else { 0.0 };

    let mean_j = js.iter().sum::<f64>() / n;
    let mean_g = gs.iter().sum::<f64>() / n;
    let ss_tot: f64 = js.iter().map(|&j| (j - mean_j) * (j - mean_j)).sum();
    let ss_res_prop: f64 = gs
        .iter()
        .zip(js.iter())
        .map(|(&g, &j)| {
            let e = j - kappa_prop * g;
            e * e
        })
        .sum();
    let r2_prop = if ss_tot > 1e-30 {
        1.0 - ss_res_prop / ss_tot
    } else {
        0.0
    };

    let mut sxx = 0.0f64;
    let mut sxy = 0.0f64;
    for (&g, &j) in gs.iter().zip(js.iter()) {
        sxx += (g - mean_g) * (g - mean_g);
        sxy += (g - mean_g) * (j - mean_j);
    }
    let kappa_ols = if sxx > 1e-30 { sxy / sxx } else { 0.0 };
    let r2_ols = if sxx > 1e-30 && ss_tot > 1e-30 {
        (sxy * sxy) / (sxx * ss_tot)
    } else {
        0.0
    };
    (kappa_prop, r2_prop, kappa_ols, r2_ols)
}

struct SlabCutGeometry {
    in_slab: Vec<bool>,
    slab_verts: Vec<usize>,
    layer_counts: Vec<usize>,
    slab_edges: Vec<(usize, usize, c64)>,
    left_edges: Vec<(usize, usize, c64)>,
    cap_slab: f64,
    cap_left: f64,
}

fn build_slab_geometry(graph: &InducedSparseGraph) -> SlabCutGeometry {
    let m = graph.m;
    assert_eq!(graph.spatial_dim, 3);
    assert!(m >= 8 && m % 4 == 0, "m={m} must be a multiple of 4 >= 8");
    let x_lo = m / 4;
    let x_hi = (3 * m) / 4;
    let dim = graph.dim;

    let mut in_slab = vec![false; dim];
    let mut slab_verts = Vec::new();
    let mut layer_counts = vec![0usize; m as usize];
    for (u, c) in graph.coords.iter().enumerate() {
        layer_counts[c.x as usize] += 1;
        if c.x >= x_lo && c.x < x_hi {
            in_slab[u] = true;
            slab_verts.push(u);
        }
    }

    let mut slab_edges = Vec::new();
    let mut left_edges = Vec::new();
    let mut cap_slab = 0.0f64;
    let mut cap_left = 0.0f64;

    for u in 0..dim {
        if !in_slab[u] {
            continue;
        }
        let xu = graph.coords[u].x;
        let d = graph.deg[u] as usize;
        for k in 0..d {
            let v = graph.adj_idx[u][k];
            if !in_slab[v] {
                let w = graph.adj_w[u][k];
                let wn = (w.re * w.re + w.im * w.im).sqrt();
                slab_edges.push((u, v, w));
                cap_slab += wn;
                if xu == x_lo && graph.coords[v].x == x_lo - 1 {
                    left_edges.push((u, v, w));
                    cap_left += wn;
                }
            }
        }
    }
    assert!(cap_slab > 0.0 && cap_left > 0.0);

    SlabCutGeometry {
        in_slab,
        slab_verts,
        layer_counts,
        slab_edges,
        left_edges,
        cap_slab,
        cap_left,
    }
}

#[inline]
fn row_inner_vu(psi: &Mat<c64>, v: usize, u: usize, k_occ: usize) -> c64 {
    let mut re = 0.0f64;
    let mut im = 0.0f64;
    for k in 0..k_occ {
        let pv = psi[(v, k)];
        let pu = psi[(u, k)];
        re += pv.re * pu.re + pv.im * pu.im;
        im += pv.im * pu.re - pv.re * pu.im;
    }
    c64::new(re, im)
}

/// Exact Track 1A dense many-fermion Riemann step shock using U_tau, returning `(report, elapsed_seconds)`.
pub fn run_riemann_shock_dense(
    graph: &InducedSparseGraph,
    run_id: &str,
    condition: &str,
    n_steps: usize,
) -> (ShockReport, f64) {
    let t0 = Instant::now();
    let m = graph.m;
    let x_lo = (m / 4) as usize;
    let dim = graph.dim;
    let geom = build_slab_geometry(graph);
    let k_occ = geom.slab_verts.len();

    let (u_tau, unitarity_err) = build_dense_cayley_unitary(graph, CAYLEY_TAU);

    let mut psi_cur = Mat::<c64>::zeros(dim, k_occ);
    for (col_idx, &u) in geom.slab_verts.iter().enumerate() {
        psi_cur[(u, col_idx)] = c64::new(1.0, 0.0);
    }
    let mut psi_next = Mat::<c64>::zeros(dim, k_occ);
    let mut psi_mid = Mat::<c64>::zeros(dim, k_occ);

    let mut trajectory = Vec::with_capacity(n_steps);
    let mut max_continuity_err = 0.0f64;
    let mut max_slab_util = 0.0f64;
    let mut max_left_util = 0.0f64;
    let mut peak_util_step_slab = 0usize;
    let mut peak_util_step_left = 0usize;

    let compute_layer_and_slab = |psi: &Mat<c64>| -> (f64, Vec<f64>) {
        let mut n_slab = 0.0f64;
        let mut layer_sums = vec![0.0f64; m as usize];
        for u in 0..dim {
            let mut occ = 0.0f64;
            for k in 0..k_occ {
                let z = psi[(u, k)];
                occ += z.re * z.re + z.im * z.im;
            }
            if geom.in_slab[u] {
                n_slab += occ;
            }
            layer_sums[graph.coords[u].x as usize] += occ;
        }
        for x in 0..(m as usize) {
            layer_sums[x] /= geom.layer_counts[x] as f64;
        }
        (n_slab, layer_sums)
    };

    let (mut n_slab_cur, mut layers_cur) = compute_layer_and_slab(&psi_cur);
    let n_slab_0 = n_slab_cur;
    let mut n_slab_20 = 0.0f64;
    let mut n_slab_60 = 0.0f64;

    for step in 0..n_steps {
        matmul(
            psi_next.as_mut(),
            Accum::Replace,
            u_tau.as_ref(),
            psi_cur.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );

        for col in 0..k_occ {
            for row in 0..dim {
                let a = psi_cur[(row, col)];
                let b = psi_next[(row, col)];
                psi_mid[(row, col)] = c64::new(0.5 * (a.re + b.re), 0.5 * (a.im + b.im));
            }
        }

        let (n_slab_next, layers_next) = compute_layer_and_slab(&psi_next);

        let mut j_out_slab = 0.0f64;
        for &(u, v, w_uv) in &geom.slab_edges {
            let rho_vu = row_inner_vu(&psi_mid, v, u, k_occ);
            let prod_im = w_uv.re * rho_vu.im + w_uv.im * rho_vu.re;
            j_out_slab += -2.0 * prod_im;
        }

        let mut j_left = 0.0f64;
        for &(u, v, w_uv) in &geom.left_edges {
            let rho_vu = row_inner_vu(&psi_mid, v, u, k_occ);
            let prod_im = w_uv.re * rho_vu.im + w_uv.im * rho_vu.re;
            j_left += -2.0 * prod_im;
        }

        let lhs_cont = (n_slab_cur - n_slab_next) / (2.0 * CAYLEY_TAU);
        let cont_err = (lhs_cont - j_out_slab).abs();
        assert!(
            cont_err < 1e-10,
            "Exact discrete Cayley continuity violated on {run_id} step {step}: lhs={lhs_cont:.12e} rhs={j_out_slab:.12e} err={cont_err:.3e}"
        );
        if cont_err > max_continuity_err {
            max_continuity_err = cont_err;
        }

        let slab_util = j_out_slab.abs() / geom.cap_slab;
        let left_util = j_left.abs() / geom.cap_left;
        assert!(
            slab_util <= 1.0 + 1e-11 && left_util <= 1.0 + 1e-11,
            "Pauli min-cut flux bound violated on {run_id} step {step}: slab_util={slab_util:.12}, left_util={left_util:.12}"
        );
        if slab_util > max_slab_util {
            max_slab_util = slab_util;
            peak_util_step_slab = step;
        }
        if left_util > max_left_util {
            max_left_util = left_util;
            peak_util_step_left = step;
        }

        let rho_left_in = 0.5 * (layers_cur[x_lo] + layers_next[x_lo]);
        let rho_left_out = 0.5 * (layers_cur[x_lo - 1] + layers_next[x_lo - 1]);
        let grad_rho_left = rho_left_in - rho_left_out;
        let j_bond_left = j_left / geom.cap_left;

        trajectory.push(ShockStepPoint {
            step,
            n_slab: n_slab_cur,
            n_slab_next,
            j_out_slab,
            continuity_err: cont_err,
            slab_flux_utilization: slab_util,
            j_left,
            left_flux_utilization: left_util,
            j_bond_left,
            rho_left_in,
            rho_left_out,
            grad_rho_left,
            rho_layers: layers_cur.clone(),
        });

        if step + 1 == 20 {
            n_slab_20 = n_slab_next;
        }
        if step + 1 == n_steps {
            n_slab_60 = n_slab_next;
        }

        std::mem::swap(&mut psi_cur, &mut psi_next);
        n_slab_cur = n_slab_next;
        layers_cur = layers_next;
    }

    (
        finalize_shock_report(
            run_id,
            graph,
            condition,
            "dense_gemm",
            k_occ,
            geom.cap_slab,
            geom.cap_left,
            n_steps,
            unitarity_err,
            max_continuity_err,
            max_slab_util,
            max_left_util,
            peak_util_step_slab,
            peak_util_step_left,
            n_slab_0,
            n_slab_20,
            n_slab_60,
            trajectory,
        ),
        t0.elapsed().as_secs_f64(),
    )
}

/// Exact translation-invariant 3-column CG Track 1A solver for Uncut c3_m, returning `(report, elapsed_seconds)`.
pub fn run_riemann_shock_uncut_c3_exact(
    graph: &InducedSparseGraph,
    run_id: &str,
    condition: &str,
    n_steps: usize,
) -> (ShockReport, f64) {
    let t0 = Instant::now();
    assert_eq!(graph.cut_label, "uncut");
    assert_eq!(graph.spatial_dim, 3);
    let m = graph.m as usize;
    let x_lo = m / 4;
    let x_hi = (3 * m) / 4;
    let dim = graph.dim;
    assert_eq!(dim, 3 * m * m * m);
    let geom = build_slab_geometry(graph);
    let k_occ = geom.slab_verts.len();

    for u in 0..dim {
        let c = graph.coords[u];
        let expected =
            (((c.x as usize) * m + (c.y as usize)) * m + (c.z as usize)) * 3 + (c.r as usize);
        assert_eq!(u, expected, "Uncut c3 vertex ordering mismatch at u={u}");
    }

    let mut cols_cur = vec![vec![c64::new(0.0, 0.0); dim]; 3];
    let mut cols_next = vec![vec![c64::new(0.0, 0.0); dim]; 3];
    let mut cols_mid = vec![vec![c64::new(0.0, 0.0); dim]; 3];
    for (r0, col) in cols_cur.iter_mut().enumerate() {
        col[r0] = c64::new(1.0, 0.0);
    }

    let mut ws = CgWorkspace::new(dim);
    let mut max_unitarity_err = 0.0f64;

    let mut rep_slab_edges = Vec::new();
    let mut rep_left_edges = Vec::new();
    for x in x_lo..x_hi {
        for r_u in 0..3 {
            let u = (x * m * m) * 3 + r_u;
            let d = graph.deg[u] as usize;
            for k in 0..d {
                let v = graph.adj_idx[u][k];
                if !geom.in_slab[v] {
                    let cv = graph.coords[v];
                    let w = graph.adj_w[u][k];
                    rep_slab_edges.push((
                        x,
                        r_u,
                        cv.x as usize,
                        cv.y as usize,
                        cv.z as usize,
                        cv.r as usize,
                        w,
                    ));
                    if x == x_lo && (cv.x as usize) == x_lo - 1 {
                        rep_left_edges.push((
                            x,
                            r_u,
                            cv.x as usize,
                            cv.y as usize,
                            cv.z as usize,
                            cv.r as usize,
                            w,
                        ));
                    }
                }
            }
        }
    }
    let yz_mult = (m * m) as f64;

    let compute_layers_from_cols = |cols: &[Vec<c64>]| -> (f64, Vec<f64>) {
        let mut p_dx = vec![0.0f64; m];
        for col in cols.iter().take(3) {
            for (dx, slot) in p_dx.iter_mut().enumerate() {
                let mut s = 0.0f64;
                let base_x = dx * m * m * 3;
                for off in 0..(m * m * 3) {
                    let z = col[base_x + off];
                    s += z.re * z.re + z.im * z.im;
                }
                *slot += s;
            }
        }
        let mut layers = vec![0.0f64; m];
        let mut n_slab = 0.0f64;
        for (xu, layer_slot) in layers.iter_mut().enumerate() {
            let mut sum_r1 = 0.0f64;
            for xw in x_lo..x_hi {
                let dx = (xu + m - xw) % m;
                sum_r1 += p_dx[dx];
            }
            *layer_slot = sum_r1 / 3.0;
            if xu >= x_lo && xu < x_hi {
                n_slab += sum_r1 * yz_mult;
            }
        }
        (n_slab, layers)
    };

    let edge_rho_vu = |cols_m: &[Vec<c64>],
                       xu: usize,
                       ru: usize,
                       xv: usize,
                       yv: usize,
                       zv: usize,
                       rv: usize|
     -> c64 {
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        for col in cols_m.iter().take(3) {
            for xw in x_lo..x_hi {
                let dx_u = (xu + m - xw) % m;
                let dx_v = (xv + m - xw) % m;
                let base_u = dx_u * m * m * 3;
                let base_v = dx_v * m * m * 3;
                for dy in 0..m {
                    let dy_v = (dy + yv) % m;
                    for dz in 0..m {
                        let dz_v = (dz + zv) % m;
                        let pu = col[base_u + (dy * m + dz) * 3 + ru];
                        let pv = col[base_v + (dy_v * m + dz_v) * 3 + rv];
                        re += pv.re * pu.re + pv.im * pu.im;
                        im += pv.im * pu.re - pv.re * pu.im;
                    }
                }
            }
        }
        c64::new(re, im)
    };

    let (mut n_slab_cur, mut layers_cur) = compute_layers_from_cols(&cols_cur);
    let n_slab_0 = n_slab_cur;
    let mut n_slab_20 = 0.0f64;
    let mut n_slab_60 = 0.0f64;

    let mut trajectory = Vec::with_capacity(n_steps);
    let mut max_continuity_err = 0.0f64;
    let mut max_slab_util = 0.0f64;
    let mut max_left_util = 0.0f64;
    let mut peak_util_step_slab = 0usize;
    let mut peak_util_step_left = 0usize;

    for step in 0..n_steps {
        for r0 in 0..3 {
            let st = cayley_step_cg(graph, CAYLEY_TAU, &cols_cur[r0], &mut cols_next[r0], &mut ws);
            let drift = (st.norm_after - 1.0).abs();
            if drift > max_unitarity_err {
                max_unitarity_err = drift;
            }
            for i in 0..dim {
                let a = cols_cur[r0][i];
                let b = cols_next[r0][i];
                cols_mid[r0][i] = c64::new(0.5 * (a.re + b.re), 0.5 * (a.im + b.im));
            }
        }

        let (n_slab_next, layers_next) = compute_layers_from_cols(&cols_next);

        let mut j_out_slab = 0.0f64;
        for &(xu, ru, xv, yv, zv, rv, w_uv) in &rep_slab_edges {
            let rho_vu = edge_rho_vu(&cols_mid, xu, ru, xv, yv, zv, rv);
            let prod_im = w_uv.re * rho_vu.im + w_uv.im * rho_vu.re;
            j_out_slab += -2.0 * prod_im * yz_mult;
        }

        let mut j_left = 0.0f64;
        for &(xu, ru, xv, yv, zv, rv, w_uv) in &rep_left_edges {
            let rho_vu = edge_rho_vu(&cols_mid, xu, ru, xv, yv, zv, rv);
            let prod_im = w_uv.re * rho_vu.im + w_uv.im * rho_vu.re;
            j_left += -2.0 * prod_im * yz_mult;
        }

        let lhs_cont = (n_slab_cur - n_slab_next) / (2.0 * CAYLEY_TAU);
        let cont_err = (lhs_cont - j_out_slab).abs();
        assert!(
            cont_err < 1e-10,
            "Exact discrete Cayley continuity violated on {run_id} step {step}: lhs={lhs_cont:.12e} rhs={j_out_slab:.12e} err={cont_err:.3e}"
        );
        if cont_err > max_continuity_err {
            max_continuity_err = cont_err;
        }

        let slab_util = j_out_slab.abs() / geom.cap_slab;
        let left_util = j_left.abs() / geom.cap_left;
        assert!(slab_util <= 1.0 + 1e-11 && left_util <= 1.0 + 1e-11);
        if slab_util > max_slab_util {
            max_slab_util = slab_util;
            peak_util_step_slab = step;
        }
        if left_util > max_left_util {
            max_left_util = left_util;
            peak_util_step_left = step;
        }

        let rho_left_in = 0.5 * (layers_cur[x_lo] + layers_next[x_lo]);
        let rho_left_out = 0.5 * (layers_cur[x_lo - 1] + layers_next[x_lo - 1]);
        let grad_rho_left = rho_left_in - rho_left_out;
        let j_bond_left = j_left / geom.cap_left;

        trajectory.push(ShockStepPoint {
            step,
            n_slab: n_slab_cur,
            n_slab_next,
            j_out_slab,
            continuity_err: cont_err,
            slab_flux_utilization: slab_util,
            j_left,
            left_flux_utilization: left_util,
            j_bond_left,
            rho_left_in,
            rho_left_out,
            grad_rho_left,
            rho_layers: layers_cur.clone(),
        });

        if step + 1 == 20 {
            n_slab_20 = n_slab_next;
        }
        if step + 1 == n_steps {
            n_slab_60 = n_slab_next;
        }

        std::mem::swap(&mut cols_cur, &mut cols_next);
        n_slab_cur = n_slab_next;
        layers_cur = layers_next;
    }

    (
        finalize_shock_report(
            run_id,
            graph,
            condition,
            "exact_3col_translation_cg",
            k_occ,
            geom.cap_slab,
            geom.cap_left,
            n_steps,
            max_unitarity_err,
            max_continuity_err,
            max_slab_util,
            max_left_util,
            peak_util_step_slab,
            peak_util_step_left,
            n_slab_0,
            n_slab_20,
            n_slab_60,
            trajectory,
        ),
        t0.elapsed().as_secs_f64(),
    )
}

#[allow(clippy::too_many_arguments)]
fn finalize_shock_report(
    run_id: &str,
    graph: &InducedSparseGraph,
    condition: &str,
    method: &str,
    k_occ: usize,
    cap_slab: f64,
    cap_left: f64,
    n_steps: usize,
    unitarity_err: f64,
    max_continuity_err: f64,
    max_slab_flux_utilization: f64,
    max_left_flux_utilization: f64,
    peak_util_step_slab: usize,
    peak_util_step_left: usize,
    n_slab_0: f64,
    n_slab_20: f64,
    n_slab_60: f64,
    trajectory: Vec<ShockStepPoint>,
) -> ShockReport {
    let mut gs = Vec::new();
    let mut js = Vec::new();
    let mut uphill_reversals_4_40 = 0usize;
    let mut uphill_reversals_0_59 = 0usize;
    for pt in &trajectory {
        if pt.grad_rho_left > 0.02 && pt.j_left < 0.0 {
            uphill_reversals_0_59 += 1;
            if (4..=40).contains(&pt.step) {
                uphill_reversals_4_40 += 1;
            }
        }
        if (4..=40).contains(&pt.step) && pt.grad_rho_left > 0.05 {
            gs.push(pt.grad_rho_left);
            js.push(pt.j_bond_left);
        }
    }
    let (kappa_fick_prop, r2_fick_prop, kappa_fick_ols, r2_fick_ols) =
        fit_fick_constitutive(&gs, &js);
    let grad_rho_0 = trajectory[0].grad_rho_left;
    let grad_rho_20 = trajectory[20.min(trajectory.len() - 1)].grad_rho_left;
    let grad_rho_59 = trajectory[trajectory.len() - 1].grad_rho_left;

    ShockReport {
        run_id: run_id.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        method: method.to_string(),
        m: graph.m,
        dim_gc: graph.dim,
        k_occ,
        cap_slab,
        cap_left,
        n_steps,
        unitarity_err,
        max_continuity_err,
        max_slab_flux_utilization,
        max_left_flux_utilization,
        peak_util_step_slab,
        peak_util_step_left,
        kappa_fick_prop,
        r2_fick_prop,
        kappa_fick_ols,
        r2_fick_ols,
        fick_fit_points: gs.len(),
        uphill_reversals_4_40,
        uphill_reversals_0_59,
        n_slab_0,
        n_slab_20,
        n_slab_60,
        grad_rho_0,
        grad_rho_20,
        grad_rho_59,
        trajectory,
    }
}

fn measure_focus_state(graph: &InducedSparseGraph, psi: &[c64], in_core: &[bool]) -> (f64, f64, f64) {
    let mut total_p = 0.0f64;
    let mut p_core = 0.0f64;
    let mut max_p = 0.0f64;
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    let mut sz = 0.0f64;
    for (u, c) in graph.coords.iter().enumerate() {
        let z = psi[u];
        let p = z.re * z.re + z.im * z.im;
        total_p += p;
        if in_core[u] {
            p_core += p;
        }
        if p > max_p {
            max_p = p;
        }
        sx += p * (c.x as f64);
        sy += p * (c.y as f64);
        sz += p * (c.z as f64);
    }
    let inv = 1.0 / total_p;
    let cx = sx * inv;
    let cy = sy * inv;
    let cz = sz * inv;
    let mut msd = 0.0f64;
    for (u, c) in graph.coords.iter().enumerate() {
        let z = psi[u];
        let p = z.re * z.re + z.im * z.im;
        let dx = (c.x as f64) - cx;
        let dy = (c.y as f64) - cy;
        let dz = (c.z as f64) - cz;
        msd += p * (dx * dx + dy * dy + dz * dz);
    }
    (p_core, max_p, msd * inv)
}

/// Build the backward-propagated inward-phase-locked shell on Uncut `c3_m`:
///   psi_shell = (U_tau^uncut)^{-n_focus} |core>
pub fn prepare_inward_focusing_shell(
    g_uncut: &InducedSparseGraph,
    n_focus: usize,
) -> (Vec<c64>, f64, f64) {
    let m = g_uncut.m;
    let lo = m / 2 - 1;
    let hi = m / 2;
    let dim = g_uncut.dim;
    let mut in_core = vec![false; dim];
    let mut core_verts = Vec::new();
    for (u, c) in g_uncut.coords.iter().enumerate() {
        if (c.x == lo || c.x == hi) && (c.y == lo || c.y == hi) && (c.z == lo || c.z == hi) {
            in_core[u] = true;
            core_verts.push(u);
        }
    }
    assert_eq!(core_verts.len(), 24, "Expected 24 core vertices on uncut c3_{m}");
    let amp = 1.0 / (core_verts.len() as f64).sqrt();
    let mut psi_cur = vec![c64::new(0.0, 0.0); dim];
    for &u in &core_verts {
        psi_cur[u] = c64::new(amp, 0.0);
    }
    let mut psi_next = vec![c64::new(0.0, 0.0); dim];
    let mut ws = CgWorkspace::new(dim);

    for _ in 0..n_focus {
        let st = cayley_step_cg(g_uncut, -CAYLEY_TAU, &psi_cur, &mut psi_next, &mut ws);
        assert!((st.norm_after - 1.0).abs() < MAX_UNITARITY_DRIFT);
        std::mem::swap(&mut psi_cur, &mut psi_next);
    }
    let (p_core_shell, _, msd_shell) = measure_focus_state(g_uncut, &psi_cur, &in_core);
    (psi_cur, p_core_shell, msd_shell)
}

/// Forward-evolve an initial state on `graph` for `n_steps` steps (`tau = +0.5`) and measure
/// core focusing + exact discrete Cayley flux bound across `dB_core`, returning `(report, elapsed_seconds)`.
pub fn run_focusing_trajectory(
    graph: &InducedSparseGraph,
    run_id: &str,
    condition: &str,
    psi_init: &[c64],
    n_focus_target: usize,
    n_steps: usize,
) -> (FocusReport, f64) {
    let t0 = Instant::now();
    let m = graph.m;
    let lo = m / 2 - 1;
    let hi = m / 2;
    let dim = graph.dim;
    assert_eq!(psi_init.len(), dim);

    let mut in_core = vec![false; dim];
    let mut n_core_active = 0usize;
    for (u, c) in graph.coords.iter().enumerate() {
        if (c.x == lo || c.x == hi) && (c.y == lo || c.y == hi) && (c.z == lo || c.z == hi) {
            in_core[u] = true;
            n_core_active += 1;
        }
    }
    assert!(n_core_active > 0);

    let mut core_edges = Vec::new();
    let mut cap_core = 0.0f64;
    for u in 0..dim {
        if !in_core[u] {
            continue;
        }
        let d = graph.deg[u] as usize;
        for k in 0..d {
            let v = graph.adj_idx[u][k];
            if !in_core[v] {
                let w = graph.adj_w[u][k];
                core_edges.push((u, v, w));
                cap_core += (w.re * w.re + w.im * w.im).sqrt();
            }
        }
    }
    assert!(cap_core > 0.0);

    let mut psi_cur = psi_init.to_vec();
    let mut psi_next = vec![c64::new(0.0, 0.0); dim];
    let mut ws = CgWorkspace::new(dim);

    let mut trajectory = Vec::with_capacity(n_steps + 1);
    let mut max_core_flux_util = 0.0f64;
    let mut max_cont_err = 0.0f64;
    let mut max_cg_iters = 0usize;
    let mut max_cg_res = 0.0f64;
    let mut max_drift = 0.0f64;

    let (mut p_core_cur, mut max_p_cur, mut msd_cur) = measure_focus_state(graph, &psi_cur, &in_core);
    let p_core_0 = p_core_cur;
    let max_site_0 = max_p_cur;
    let msd_0 = msd_cur;

    let mut p_core_peak = p_core_cur;
    let mut step_peak_core = 0usize;
    let mut max_site_peak = max_p_cur;

    for step in 0..n_steps {
        let st = cayley_step_cg(graph, CAYLEY_TAU, &psi_cur, &mut psi_next, &mut ws);
        let drift = (st.norm_after - 1.0).abs();
        assert!(
            drift < MAX_UNITARITY_DRIFT,
            "Unitarity drift {drift:e} on {run_id} step {}",
            step + 1
        );
        if st.iters > max_cg_iters {
            max_cg_iters = st.iters;
        }
        if st.rel_residual > max_cg_res {
            max_cg_res = st.rel_residual;
        }
        if drift > max_drift {
            max_drift = drift;
        }

        let (p_core_next, max_p_next, msd_next) = measure_focus_state(graph, &psi_next, &in_core);

        let mut j_out_core = 0.0f64;
        for &(u, v, w_uv) in &core_edges {
            let mu = c64::new(
                0.5 * (psi_cur[u].re + psi_next[u].re),
                0.5 * (psi_cur[u].im + psi_next[u].im),
            );
            let mv = c64::new(
                0.5 * (psi_cur[v].re + psi_next[v].re),
                0.5 * (psi_cur[v].im + psi_next[v].im),
            );
            let rho_re = mv.re * mu.re + mv.im * mu.im;
            let rho_im = mv.im * mu.re - mv.re * mu.im;
            let prod_im = w_uv.re * rho_im + w_uv.im * rho_re;
            j_out_core += -2.0 * prod_im;
        }

        let lhs = (p_core_cur - p_core_next) / (2.0 * CAYLEY_TAU);
        let cont_err = (lhs - j_out_core).abs();
        assert!(
            cont_err < 1e-11,
            "Focus continuity violated on {run_id} step {step}: lhs={lhs:.12e} rhs={j_out_core:.12e} err={cont_err:.3e}"
        );
        let flux_util = j_out_core.abs() / cap_core;
        assert!(
            flux_util <= 1.0 + 1e-12,
            "Focus Pauli min-cut flux bound violated on {run_id} step {step}: util={flux_util:.12}"
        );
        if cont_err > max_cont_err {
            max_cont_err = cont_err;
        }
        if flux_util > max_core_flux_util {
            max_core_flux_util = flux_util;
        }

        trajectory.push(FocusStepPoint {
            step,
            p_core: p_core_cur,
            max_site_prob: max_p_cur,
            msd: msd_cur,
            j_out_core: Some(j_out_core),
            core_flux_utilization: Some(flux_util),
            continuity_err: Some(cont_err),
            cg_iters: st.iters,
            cg_rel_res: st.rel_residual,
            norm_drift: drift,
        });

        if p_core_next > p_core_peak {
            p_core_peak = p_core_next;
            step_peak_core = step + 1;
        }
        if max_p_next > max_site_peak {
            max_site_peak = max_p_next;
        }

        std::mem::swap(&mut psi_cur, &mut psi_next);
        p_core_cur = p_core_next;
        max_p_cur = max_p_next;
        msd_cur = msd_next;
    }

    trajectory.push(FocusStepPoint {
        step: n_steps,
        p_core: p_core_cur,
        max_site_prob: max_p_cur,
        msd: msd_cur,
        j_out_core: None,
        core_flux_utilization: None,
        continuity_err: None,
        cg_iters: 0,
        cg_rel_res: 0.0,
        norm_drift: max_drift,
    });

    let p_core_focus = trajectory[n_focus_target].p_core;
    let max_site_focus = trajectory[n_focus_target].max_site_prob;
    let msd_focus = trajectory[n_focus_target].msd;
    let msd_end = trajectory[n_steps].msd;

    (
        FocusReport {
            run_id: run_id.to_string(),
            group_label: graph.group_label.clone(),
            cut_label: graph.cut_label.clone(),
            condition: condition.to_string(),
            m,
            dim_gc: dim,
            n_core_active,
            cap_core_boundary: cap_core,
            n_focus_target,
            n_steps,
            p_core_0,
            p_core_focus,
            p_core_peak,
            step_peak_core,
            max_site_0,
            max_site_focus,
            max_site_peak,
            msd_0,
            msd_focus,
            msd_end,
            max_core_flux_utilization: max_core_flux_util,
            max_continuity_err: max_cont_err,
            max_cg_iters,
            max_cg_rel_res: max_cg_res,
            max_unitarity_drift: max_drift,
            trajectory,
        },
        t0.elapsed().as_secs_f64(),
    )
}

fn restrict_and_norm_shell(psi_shell: &[c64], g_weyl: &InducedSparseGraph) -> Vec<c64> {
    let mut psi = vec![c64::new(0.0, 0.0); g_weyl.dim];
    for (gc_u, c) in g_weyl.coords.iter().enumerate() {
        psi[gc_u] = psi_shell[c.orig_id];
    }
    let nrm = norm_sq_c64(&psi).sqrt();
    assert!(nrm > 0.1, "Restricted shell norm too small: {nrm}");
    let inv = 1.0 / nrm;
    for z in &mut psi {
        *z = c64::new(z.re * inv, z.im * inv);
    }
    psi
}

/// Run the full Track 1B 3D coherent phase-focused implosion comparison on c3_24 (n_focus = 12, n_steps = 30),
/// including both the Chiral-shell protocol AND the matched Real-shell protocol (`[MINOR-6]`).
pub fn run_track1b_focusing_c3_24() -> (FocusComparisonSummary, f64) {
    let t0 = Instant::now();
    let m = 24u32;
    let n_focus = 12usize;
    let n_steps = 30usize;

    let g_uncut = build_c3_uncut(m, WeightScheme::Chiral);
    let g_uncut_real = build_c3_uncut(m, WeightScheme::Real);
    let g_weyl_chiral = build_c3_weyl(m, WeightScheme::Chiral);
    let g_weyl_real = build_c3_weyl(m, WeightScheme::Real);

    let (psi_shell_uncut, shell_p_core_uncut, shell_msd_uncut) =
        prepare_inward_focusing_shell(&g_uncut, n_focus);
    let (psi_shell_uncut_real, shell_p_core_uncut_real, shell_msd_uncut_real) =
        prepare_inward_focusing_shell(&g_uncut_real, n_focus);

    let psi_weyl_chiral = restrict_and_norm_shell(&psi_shell_uncut, &g_weyl_chiral);
    let psi_weyl_real = restrict_and_norm_shell(&psi_shell_uncut, &g_weyl_real);
    let psi_weyl_real_matched = restrict_and_norm_shell(&psi_shell_uncut_real, &g_weyl_real);

    let (r_uncut, _) = run_focusing_trajectory(
        &g_uncut,
        "Focus_c3_24_uncut_chiral",
        "A_uncut_chiral",
        &psi_shell_uncut,
        n_focus,
        n_steps,
    );
    let (r_chiral, _) = run_focusing_trajectory(
        &g_weyl_chiral,
        "Focus_c3_24_weyl_chiral",
        "D_chiral_weyl_3d",
        &psi_weyl_chiral,
        n_focus,
        n_steps,
    );
    let (r_real, _) = run_focusing_trajectory(
        &g_weyl_real,
        "Focus_c3_24_weyl_real",
        "C_real_weyl_3d",
        &psi_weyl_real,
        n_focus,
        n_steps,
    );
    let (r_uncut_real, _) = run_focusing_trajectory(
        &g_uncut_real,
        "Focus_c3_24_uncut_real",
        "A_uncut_real",
        &psi_shell_uncut_real,
        n_focus,
        n_steps,
    );
    let (r_real_matched, _) = run_focusing_trajectory(
        &g_weyl_real,
        "Focus_c3_24_weyl_real_matched",
        "C_real_weyl_3d_matched",
        &psi_weyl_real_matched,
        n_focus,
        n_steps,
    );

    assert!(
        (r_uncut.p_core_focus - 1.0).abs() < 1e-11,
        "Uncut Chiral Loschmidt refocusing failed: p_core(12) = {:.12}",
        r_uncut.p_core_focus
    );
    assert!(
        (r_uncut_real.p_core_focus - 1.0).abs() < 1e-11,
        "Uncut Real Loschmidt refocusing failed: p_core(12) = {:.12}",
        r_uncut_real.p_core_focus
    );

    let suppression_p_core_chiral = r_uncut.p_core_focus / r_chiral.p_core_focus;
    let suppression_max_site_chiral = r_uncut.max_site_focus / r_chiral.max_site_focus;
    let suppression_p_core_real = r_uncut.p_core_focus / r_real.p_core_focus;
    let suppression_max_site_real = r_uncut.max_site_focus / r_real.max_site_focus;
    let suppression_p_core_real_matched = r_uncut_real.p_core_focus / r_real_matched.p_core_focus;
    let suppression_max_site_real_matched =
        r_uncut_real.max_site_focus / r_real_matched.max_site_focus;

    (
        FocusComparisonSummary {
            m,
            n_focus,
            shell_p_core_uncut,
            shell_msd_uncut,
            shell_p_core_uncut_real,
            shell_msd_uncut_real,
            runs: vec![r_uncut, r_chiral, r_real, r_uncut_real, r_real_matched],
            suppression_p_core_chiral,
            suppression_max_site_chiral,
            suppression_p_core_real,
            suppression_max_site_real,
            suppression_p_core_real_matched,
            suppression_max_site_real_matched,
        },
        t0.elapsed().as_secs_f64(),
    )
}
