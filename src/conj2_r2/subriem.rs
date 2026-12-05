use std::collections::VecDeque;
use std::time::Instant;

use faer::c64;
use incommensurate_cut_experiment::group::{GenId, WeightScheme};
use serde::Serialize;

use crate::conj2::hydro::{run_track_b_hydro, PropagatorKind, TrackBHydroReport};
use crate::conj2::propagator::{
    cayley_step_cg, CgWorkspace, CAYLEY_TAU, MAX_UNITARITY_DRIFT,
};
use crate::conj2::weyl::{
    w2d_p3, w3d_c3, CutUniformityAudit, InducedSparseGraph, VertexCoord,
};
use crate::round5::amenable::{Heis3Graph, P3Graph};
use crate::round6::crystal3d::C3Graph;

/// Local helper mirroring `conj2::weyl::extract_induced_gc` without touching `src/conj2/weyl.rs`.
#[allow(clippy::too_many_arguments)]
fn extract_induced_gc_r2(
    group_label: &str,
    cut_label: &str,
    spatial_dim: usize,
    m: u32,
    neighbors: &[[(usize, GenId); 6]],
    all_coords: &[VertexCoord],
    retained_mask: &[bool],
    scheme: WeightScheme,
    min_gc_frac: f64,
) -> InducedSparseGraph {
    let n_total = neighbors.len();
    assert_eq!(all_coords.len(), n_total);
    assert_eq!(retained_mask.len(), n_total);

    let m_cut = retained_mask.iter().filter(|&&b| b).count();
    let mut visited = vec![false; n_total];
    let mut best_comp: Vec<usize> = Vec::new();
    let mut n_components = 0usize;
    let mut q = VecDeque::new();

    for start in 0..n_total {
        if !retained_mask[start] || visited[start] {
            continue;
        }
        n_components += 1;
        let mut comp = Vec::new();
        visited[start] = true;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for &(v, _) in &neighbors[u] {
                if retained_mask[v] && !visited[v] {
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

    let mut orig_to_gc = vec![usize::MAX; n_total];
    for (gc_i, &orig_u) in best_comp.iter().enumerate() {
        orig_to_gc[orig_u] = gc_i;
    }

    let mut deg = vec![0u8; m_gc];
    let mut adj_idx = vec![[0usize; 6]; m_gc];
    let mut adj_w = vec![[c64::new(0.0, 0.0); 6]; m_gc];
    let mut coords = Vec::with_capacity(m_gc);
    let mut total_deg = 0usize;

    for (gc_i, &orig_u) in best_comp.iter().enumerate() {
        coords.push(all_coords[orig_u]);
        let mut d = 0usize;
        for &(orig_v, gen) in &neighbors[orig_u] {
            let gc_v = orig_to_gc[orig_v];
            if gc_v != usize::MAX {
                adj_idx[gc_i][d] = gc_v;
                adj_w[gc_i][d] = scheme.weight_c64(gen);
                d += 1;
            }
        }
        deg[gc_i] = d as u8;
        total_deg += d;
    }

    let gc_frac = (m_gc as f64) / (m_cut as f64);
    assert!(
        gc_frac > min_gc_frac,
        "{group_label} ({cut_label}): M_gc/M_cut = {gc_frac:.4} <= {min_gc_frac:.4}"
    );

    let audit = CutUniformityAudit {
        group_label: group_label.to_string(),
        cut_label: cut_label.to_string(),
        spatial_dim,
        m,
        n_total,
        m_cut,
        m_gc,
        gc_fraction_of_cut: gc_frac,
        n_components,
        mean_degree: (total_deg as f64) / (m_gc as f64),
        cell4_min_count: None,
        cell4_max_count: None,
        cell4_target_count: None,
        cell4_min_frac_of_cell: None,
        cell4_max_frac_of_cell: None,
    };

    let ig = InducedSparseGraph {
        group_label: group_label.to_string(),
        cut_label: cut_label.to_string(),
        spatial_dim,
        m,
        scheme,
        dim: m_gc,
        deg,
        adj_idx,
        adj_w,
        coords,
        audit,
    };
    ig.verify_hermitian_and_connected();
    ig
}

/// Build Uncut Heis_3(Z/mZ) (100% occupancy).
pub fn build_heis_uncut(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = Heis3Graph::new(m);
    let n = g.n();
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: e.z,
            r: 0,
            orig_id: i,
        })
        .collect();
    let mask = vec![true; n];
    extract_induced_gc_r2(
        &format!("Heis_3(Z/{m}Z)"),
        "uncut",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        0.99,
    )
}

/// Build 2D homogeneous composite Weyl cut on p3_m with exact rational retention num / den.
pub fn build_p3_weyl_frac(
    m: u32,
    num: usize,
    den: usize,
    scheme: WeightScheme,
) -> InducedSparseGraph {
    let g = P3Graph::new(m);
    let n = g.n();
    let m_cut = (num * n) / den;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = g.vertices[u];
        (w2d_p3(e, m), e.idx(m))
    });
    let mut mask = vec![false; n];
    for &u in &order[..m_cut] {
        mask[u] = true;
    }
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: 0,
            r: e.r,
            orig_id: i,
        })
        .collect();
    extract_induced_gc_r2(
        &format!("p3_{m}"),
        &format!("weyl_2d_f{num}_{den}"),
        2,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        0.80,
    )
}

/// Build 3D homogeneous composite Weyl cut on c3_m with exact rational retention num / den.
pub fn build_c3_weyl_frac(
    m: u32,
    num: usize,
    den: usize,
    scheme: WeightScheme,
) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let n = g.n();
    let m_cut = (num * n) / den;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = g.vertices[u];
        (w3d_c3(e, m), e.idx(m))
    });
    let mut mask = vec![false; n];
    for &u in &order[..m_cut] {
        mask[u] = true;
    }
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: e.z,
            r: e.r,
            orig_id: i,
        })
        .collect();
    extract_induced_gc_r2(
        &format!("c3_{m}"),
        &format!("weyl_3d_f{num}_{den}"),
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        0.80,
    )
}

#[inline]
fn signed_coord(c: u32, m: u32) -> i32 {
    if c < m / 2 {
        c as i32
    } else {
        (c as i32) - (m as i32)
    }
}

fn fit_ols(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    if xs.len() < 2 {
        return (f64::NAN, f64::NAN);
    }
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut sxx = 0.0f64;
    let mut sxy = 0.0f64;
    let mut syy = 0.0f64;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx <= 1e-30 {
        return (0.0, 0.0);
    }
    let slope = sxy / sxx;
    let r2 = if syy > 1e-30 {
        (sxy * sxy) / (sxx * syy)
    } else {
        1.0
    };
    (slope, r2)
}

fn fit_loglog_exponent(pts: &[(usize, f64)]) -> (f64, f64) {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for &(n, y) in pts {
        if n > 0 && y > 1e-12 {
            xs.push((n as f64).ln());
            ys.push(y.ln());
        }
    }
    fit_ols(&xs, &ys)
}

/// Single time-step measurement along an intrinsic sub-Riemannian Heis_3(Z/mZ) run.
#[derive(Clone, Debug, Serialize)]
pub struct SubRiemStepPoint {
    pub step: usize,
    pub mean_sx: f64,
    pub mean_sy: f64,
    pub mean_sz: f64,
    pub var_x: f64,
    pub var_y: f64,
    pub msd_horiz: f64,
    pub var_z: f64,
    pub mean_abs_z: f64,
    pub cc_msd: f64,
    pub seam_xy: f64,
    pub seam_z: f64,
    pub seam_total: f64,
    pub s_ell2: f64,
    pub cg_iters: usize,
    pub cg_rel_res: f64,
    pub norm_drift: f64,
}

/// Complete Track 2 intrinsic sub-Riemannian Carnot-Caratheodory report on Heis_3(Z/mZ).
#[derive(Clone, Debug, Serialize)]
pub struct SubRiemReport {
    pub run_id: String,
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub m: u32,
    pub dim_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub n_core_init: usize,
    pub n_steps: usize,
    pub alpha_horiz_10_40: f64,
    pub r2_log_horiz_10_40: f64,
    pub d_horiz_10_40: f64,
    pub r2_lin_horiz_10_40: f64,
    pub alpha_var_z_5_25: f64,
    pub r2_log_var_z_5_25: f64,
    pub alpha_abs_z_5_25: f64,
    pub r2_log_abs_z_5_25: f64,
    pub alpha_cc_10_40: f64,
    pub r2_log_cc_10_40: f64,
    pub d_cc_10_40: f64,
    pub r2_lin_cc_10_40: f64,
    pub msd_horiz_n1: f64,
    pub msd_horiz_n25: f64,
    pub msd_horiz_n40: f64,
    pub msd_horiz_end: f64,
    pub var_z_n1: f64,
    pub var_z_n25: f64,
    pub var_z_n40: f64,
    pub var_z_end: f64,
    pub mean_abs_z_n25: f64,
    pub cc_msd_n40: f64,
    pub seam_xy_n40: f64,
    pub seam_z_n25: f64,
    pub seam_z_n40: f64,
    pub seam_total_n40: f64,
    pub s_ell2_0: f64,
    pub s_ell2_20: f64,
    pub s_ell2_60: f64,
    pub n_entropy_drops_ell2_1_60: usize,
    pub max_cg_iters: usize,
    pub max_cg_rel_res: f64,
    pub max_unitarity_drift: f64,
    pub trajectory: Vec<SubRiemStepPoint>,
    pub elapsed_seconds: f64,
}

/// Run identity-centered intrinsic sub-Riemannian Carnot-Caratheodory evolution on Heis_3(Z/mZ).
pub fn run_subriemannian_heis(
    graph: &InducedSparseGraph,
    run_id: &str,
    condition: &str,
    n_steps: usize,
) -> SubRiemReport {
    let t0 = Instant::now();
    let m = graph.m;
    assert_eq!(graph.spatial_dim, 3);
    assert!(m % 2 == 0);
    let dim = graph.dim;
    let half_neg = -((m / 2) as i32);

    // Precompute signed coordinates in [-m/2, m/2).
    let mut sx_arr = Vec::with_capacity(dim);
    let mut sy_arr = Vec::with_capacity(dim);
    let mut sz_arr = Vec::with_capacity(dim);
    let mut core_verts = Vec::new();
    for (u, c) in graph.coords.iter().enumerate() {
        let sx = signed_coord(c.x, m);
        let sy = signed_coord(c.y, m);
        let sz = signed_coord(c.z, m);
        sx_arr.push(sx);
        sy_arr.push(sy);
        sz_arr.push(sz);
        if (sx == -1 || sx == 0) && (sy == -1 || sy == 0) && (sz == -1 || sz == 0) {
            core_verts.push(u);
        }
    }
    assert!(
        !core_verts.is_empty(),
        "Empty identity core on {run_id} (m={m})"
    );
    let n_core_init = core_verts.len();
    let amp = 1.0 / (n_core_init as f64).sqrt();
    let mut psi_cur = vec![c64::new(0.0, 0.0); dim];
    for &u in &core_verts {
        psi_cur[u] = c64::new(amp, 0.0);
    }
    let mut psi_next = vec![c64::new(0.0, 0.0); dim];
    let mut ws = CgWorkspace::new(dim);

    let gs2 = (m / 2) as usize;
    let mut cell2_buf = vec![0.0f64; gs2 * gs2 * gs2];
    let mut probs_buf = vec![0.0f64; dim];

    let measure = |psi: &[c64],
                   step: usize,
                   cg_iters: usize,
                   cg_rel_res: f64,
                   norm_drift: f64,
                   probs: &mut [f64],
                   c2: &mut [f64]|
     -> SubRiemStepPoint {
        let mut total_p = 0.0f64;
        let mut mx = 0.0f64;
        let mut my = 0.0f64;
        let mut mz = 0.0f64;
        let mut seam_xy = 0.0f64;
        let mut seam_z = 0.0f64;
        let mut seam_total = 0.0f64;

        c2.fill(0.0);
        for u in 0..dim {
            let z = psi[u];
            let p = z.re * z.re + z.im * z.im;
            probs[u] = p;
            total_p += p;
            let sx = sx_arr[u];
            let sy = sy_arr[u];
            let sz = sz_arr[u];
            mx += p * (sx as f64);
            my += p * (sy as f64);
            mz += p * (sz as f64);
            let on_xy = sx == half_neg || sy == half_neg;
            let on_z = sz == half_neg;
            if on_xy {
                seam_xy += p;
            }
            if on_z {
                seam_z += p;
            }
            if on_xy || on_z {
                seam_total += p;
            }
            let c = graph.coords[u];
            let bx = (c.x / 2) as usize;
            let by = (c.y / 2) as usize;
            let bz = (c.z / 2) as usize;
            c2[(bx * gs2 + by) * gs2 + bz] += p;
        }
        let inv = 1.0 / total_p;
        mx *= inv;
        my *= inv;
        mz *= inv;

        let mut vx = 0.0f64;
        let mut vy = 0.0f64;
        let mut vz = 0.0f64;
        let mut abs_z = 0.0f64;
        for u in 0..dim {
            let p = probs[u] * inv;
            let dx = (sx_arr[u] as f64) - mx;
            let dy = (sy_arr[u] as f64) - my;
            let dz = (sz_arr[u] as f64) - mz;
            vx += p * dx * dx;
            vy += p * dy * dy;
            vz += p * dz * dz;
            abs_z += p * dz.abs();
        }
        let mut s_ell2 = 0.0f64;
        for &pc in c2.iter() {
            if pc > 1e-30 {
                s_ell2 -= pc * pc.ln();
            }
        }
        let msd_horiz = vx + vy;
        let cc_msd = msd_horiz + abs_z;

        SubRiemStepPoint {
            step,
            mean_sx: mx,
            mean_sy: my,
            mean_sz: mz,
            var_x: vx,
            var_y: vy,
            msd_horiz,
            var_z: vz,
            mean_abs_z: abs_z,
            cc_msd,
            seam_xy,
            seam_z,
            seam_total,
            s_ell2,
            cg_iters,
            cg_rel_res,
            norm_drift,
        }
    };

    let mut trajectory = Vec::with_capacity(n_steps + 1);
    trajectory.push(measure(&psi_cur, 0, 0, 0.0, 0.0, &mut probs_buf, &mut cell2_buf));

    let mut max_cg_iters = 0usize;
    let mut max_cg_res = 0.0f64;
    let mut max_drift = 0.0f64;

    for step in 1..=n_steps {
        let st = cayley_step_cg(graph, CAYLEY_TAU, &psi_cur, &mut psi_next, &mut ws);
        let drift = (st.norm_after - 1.0).abs();
        assert!(
            drift < MAX_UNITARITY_DRIFT,
            "Unitarity drift {drift:e} on {run_id} step {step}"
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
        std::mem::swap(&mut psi_cur, &mut psi_next);
        trajectory.push(measure(
            &psi_cur,
            step,
            st.iters,
            st.rel_residual,
            drift,
            &mut probs_buf,
            &mut cell2_buf,
        ));
    }

    let pts_horiz_10_40: Vec<(usize, f64)> = trajectory
        .iter()
        .filter(|p| p.step >= 10 && p.step <= 40)
        .map(|p| (p.step, p.msd_horiz))
        .collect();
    let (alpha_horiz_10_40, r2_log_horiz_10_40) = fit_loglog_exponent(&pts_horiz_10_40);
    let xs_10_40: Vec<f64> = pts_horiz_10_40.iter().map(|&(n, _)| n as f64).collect();
    let ys_h_10_40: Vec<f64> = pts_horiz_10_40.iter().map(|&(_, y)| y).collect();
    let (slope_h, r2_lin_horiz_10_40) = fit_ols(&xs_10_40, &ys_h_10_40);
    let d_horiz_10_40 = slope_h / 4.0;

    let pts_vz_5_25: Vec<(usize, f64)> = trajectory
        .iter()
        .filter(|p| p.step >= 5 && p.step <= 25)
        .map(|p| (p.step, p.var_z))
        .collect();
    let (alpha_var_z_5_25, r2_log_var_z_5_25) = fit_loglog_exponent(&pts_vz_5_25);

    let pts_az_5_25: Vec<(usize, f64)> = trajectory
        .iter()
        .filter(|p| p.step >= 5 && p.step <= 25)
        .map(|p| (p.step, p.mean_abs_z))
        .collect();
    let (alpha_abs_z_5_25, r2_log_abs_z_5_25) = fit_loglog_exponent(&pts_az_5_25);

    let pts_cc_10_40: Vec<(usize, f64)> = trajectory
        .iter()
        .filter(|p| p.step >= 10 && p.step <= 40)
        .map(|p| (p.step, p.cc_msd))
        .collect();
    let (alpha_cc_10_40, r2_log_cc_10_40) = fit_loglog_exponent(&pts_cc_10_40);
    let ys_cc_10_40: Vec<f64> = pts_cc_10_40.iter().map(|&(_, y)| y).collect();
    let (slope_cc, r2_lin_cc_10_40) = fit_ols(&xs_10_40, &ys_cc_10_40);
    let d_cc_10_40 = slope_cc / 6.0;

    let mut drops = 0usize;
    for w in trajectory[1..=60.min(n_steps)].windows(2) {
        if w[1].s_ell2 < w[0].s_ell2 - 1e-12 {
            drops += 1;
        }
    }

    let p1 = &trajectory[1];
    let p20 = &trajectory[20.min(n_steps)];
    let p25 = &trajectory[25.min(n_steps)];
    let p40 = &trajectory[40.min(n_steps)];
    let pend = &trajectory[n_steps];

    SubRiemReport {
        run_id: run_id.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        m,
        dim_gc: dim,
        gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
        n_core_init,
        n_steps,
        alpha_horiz_10_40,
        r2_log_horiz_10_40,
        d_horiz_10_40,
        r2_lin_horiz_10_40,
        alpha_var_z_5_25,
        r2_log_var_z_5_25,
        alpha_abs_z_5_25,
        r2_log_abs_z_5_25,
        alpha_cc_10_40,
        r2_log_cc_10_40,
        d_cc_10_40,
        r2_lin_cc_10_40,
        msd_horiz_n1: p1.msd_horiz,
        msd_horiz_n25: p25.msd_horiz,
        msd_horiz_n40: p40.msd_horiz,
        msd_horiz_end: pend.msd_horiz,
        var_z_n1: p1.var_z,
        var_z_n25: p25.var_z,
        var_z_n40: p40.var_z,
        var_z_end: pend.var_z,
        mean_abs_z_n25: p25.mean_abs_z,
        cc_msd_n40: p40.cc_msd,
        seam_xy_n40: p40.seam_xy,
        seam_z_n25: p25.seam_z,
        seam_z_n40: p40.seam_z,
        seam_total_n40: p40.seam_total,
        s_ell2_0: trajectory[0].s_ell2,
        s_ell2_20: p20.s_ell2,
        s_ell2_60: trajectory[60.min(n_steps)].s_ell2,
        n_entropy_drops_ell2_1_60: drops,
        max_cg_iters,
        max_cg_rel_res: max_cg_res,
        max_unitarity_drift: max_drift,
        trajectory,
        elapsed_seconds: t0.elapsed().as_secs_f64(),
    }
}

/// Wrapper around Round 1's `TrackBHydroReport` for Track 3 (`f_R = 5/8`) adding late `80..240` fits.
#[derive(Clone, Debug, Serialize)]
pub struct Track3DisorderReport {
    pub hydro: TrackBHydroReport,
    pub mean_degree: f64,
    pub n_components: usize,
    pub alpha_10_40: f64,
    pub d_eff_10_40: f64,
    pub r2_msd_10_40: f64,
    pub alpha_80_240: Option<f64>,
    pub d_eff_80_240: Option<f64>,
    pub r2_msd_80_240: Option<f64>,
    pub msd_n80: f64,
    pub msd_n160: Option<f64>,
    pub msd_n240: Option<f64>,
    pub seam_n240: Option<f64>,
}

/// Run a single Track 3 stronger-disorder (`f_R = 5/8`) hydrodynamic trajectory.
pub fn run_track3_disorder(
    graph: &InducedSparseGraph,
    run_id: &str,
    condition: &str,
    n_steps: usize,
) -> Track3DisorderReport {
    let hydro = run_track_b_hydro(
        run_id,
        graph,
        condition,
        n_steps,
        false,
        PropagatorKind::RationalCayley,
    );
    let dim_f = graph.spatial_dim as f64;

    let pts_10_40: Vec<(usize, f64)> = hydro
        .trajectory
        .iter()
        .filter(|p| p.step >= 10 && p.step <= 40)
        .map(|p| (p.step, p.msd))
        .collect();
    let (alpha_10_40, _) = fit_loglog_exponent(&pts_10_40);
    let xs_10_40: Vec<f64> = pts_10_40.iter().map(|&(n, _)| n as f64).collect();
    let ys_10_40: Vec<f64> = pts_10_40.iter().map(|&(_, y)| y).collect();
    let (sl_10_40, r2_msd_10_40) = fit_ols(&xs_10_40, &ys_10_40);
    let d_eff_10_40 = sl_10_40 / (2.0 * dim_f);

    let (alpha_80_240, d_eff_80_240, r2_msd_80_240) = if n_steps >= 240 {
        let pts: Vec<(usize, f64)> = hydro
            .trajectory
            .iter()
            .filter(|p| p.step >= 80 && p.step <= 240)
            .map(|p| (p.step, p.msd))
            .collect();
        let (a, _) = fit_loglog_exponent(&pts);
        let xs: Vec<f64> = pts.iter().map(|&(n, _)| n as f64).collect();
        let ys: Vec<f64> = pts.iter().map(|&(_, y)| y).collect();
        let (sl, r2) = fit_ols(&xs, &ys);
        (Some(a), Some(sl / (2.0 * dim_f)), Some(r2))
    } else {
        (None, None, None)
    };

    let msd_n80 = hydro.trajectory[80.min(n_steps)].msd;
    let msd_n160 = if n_steps >= 160 {
        Some(hydro.trajectory[160].msd)
    } else {
        None
    };
    let msd_n240 = if n_steps >= 240 {
        Some(hydro.trajectory[240].msd)
    } else {
        None
    };
    let seam_n240 = if n_steps >= 240 {
        Some(hydro.trajectory[240].seam_weight)
    } else {
        None
    };

    Track3DisorderReport {
        mean_degree: graph.audit.mean_degree,
        n_components: graph.audit.n_components,
        hydro,
        alpha_10_40,
        d_eff_10_40,
        r2_msd_10_40,
        alpha_80_240,
        d_eff_80_240,
        r2_msd_80_240,
        msd_n80,
        msd_n160,
        msd_n240,
        seam_n240,
    }
}
