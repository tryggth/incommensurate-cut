use std::f64::consts::PI;
use std::time::Instant;

use faer::{c64, Mat};
use serde::Serialize;

use crate::conj2::propagator::{build_dense_cayley_unitary, cayley_step_cg, CgWorkspace, CAYLEY_TAU};
use crate::conj2::weyl::InducedSparseGraph;

/// Cell partition of the periodic torus into cubic/square macro-cells of side ell.
#[derive(Clone, Debug)]
pub struct CellPartition {
    pub spatial_dim: usize,
    pub m: u32,
    pub ell: u32,
    pub grid_side: usize,
    pub k_cells: usize,
    /// Map vertex index u in 0..dim -> cell index alpha in 0..k_cells.
    pub vert_to_cell: Vec<usize>,
    /// Active vertex count |C_alpha| in each cell.
    pub cell_counts: Vec<usize>,
    /// Integer cell coordinates (cx, cy, cz) for each cell alpha.
    pub cell_coords: Vec<[u32; 3]>,
}

impl CellPartition {
    pub fn new(graph: &InducedSparseGraph, ell: u32) -> Self {
        assert_eq!(
            graph.m % ell,
            0,
            "Grid side m={} must be divisible by cell side ell={ell}",
            graph.m
        );
        let grid_side = (graph.m / ell) as usize;
        let k_cells = if graph.spatial_dim == 3 {
            grid_side * grid_side * grid_side
        } else {
            grid_side * grid_side
        };

        let mut cell_coords = Vec::with_capacity(k_cells);
        if graph.spatial_dim == 3 {
            for cx in 0..grid_side as u32 {
                for cy in 0..grid_side as u32 {
                    for cz in 0..grid_side as u32 {
                        cell_coords.push([cx, cy, cz]);
                    }
                }
            }
        } else {
            for cx in 0..grid_side as u32 {
                for cy in 0..grid_side as u32 {
                    cell_coords.push([cx, cy, 0]);
                }
            }
        }

        let mut vert_to_cell = Vec::with_capacity(graph.dim);
        let mut cell_counts = vec![0usize; k_cells];
        for c in &graph.coords {
            let cx = (c.x / ell) as usize;
            let cy = (c.y / ell) as usize;
            let cz = if graph.spatial_dim == 3 {
                (c.z / ell) as usize
            } else {
                0usize
            };
            let alpha = if graph.spatial_dim == 3 {
                (cx * grid_side + cy) * grid_side + cz
            } else {
                cx * grid_side + cy
            };
            vert_to_cell.push(alpha);
            cell_counts[alpha] += 1;
        }
        for (alpha, &cnt) in cell_counts.iter().enumerate() {
            assert!(
                cnt >= 1,
                "Empty macro-cell alpha={alpha} on {} (ell={ell})",
                graph.group_label
            );
        }

        Self {
            spatial_dim: graph.spatial_dim,
            m: graph.m,
            ell,
            grid_side,
            k_cells,
            vert_to_cell,
            cell_counts,
            cell_coords,
        }
    }
}

/// Extract exact K_cells x K_cells coarse-grained Liouville propagator A_n from dense U_n:
///   A_n[alpha, beta] = (1 / |C_beta|) * sum_{u in C_alpha, v in C_beta} |U_n[u, v]|^2
/// and assert exact column probability conservation |sum_alpha A_n[alpha, beta] - 1.0| < 1e-11.
pub fn extract_coarse_propagator_from_dense(
    u_n: &Mat<c64>,
    part: &CellPartition,
) -> (Mat<f64>, f64) {
    let dim = u_n.nrows();
    assert_eq!(dim, u_n.ncols());
    assert_eq!(dim, part.vert_to_cell.len());
    let k = part.k_cells;
    let mut a_n = Mat::<f64>::zeros(k, k);

    for v in 0..dim {
        let beta = part.vert_to_cell[v];
        for u in 0..dim {
            let alpha = part.vert_to_cell[u];
            let z = u_n[(u, v)];
            a_n[(alpha, beta)] += z.re * z.re + z.im * z.im;
        }
    }

    let mut max_col_err = 0.0f64;
    for beta in 0..k {
        let inv_cb = 1.0 / (part.cell_counts[beta] as f64);
        let mut col_sum = 0.0f64;
        for alpha in 0..k {
            a_n[(alpha, beta)] *= inv_cb;
            col_sum += a_n[(alpha, beta)];
        }
        let err = (col_sum - 1.0).abs();
        if err > max_col_err {
            max_col_err = err;
        }
    }
    assert!(
        max_col_err < 1e-11,
        "Column probability conservation violated: max_col_err={max_col_err:e}"
    );
    (a_n, max_col_err)
}

/// Exact 3-column translation-invariant propagator extraction for Uncut c3_m!
/// Because left translation by (dx, dy, dz; 0) commutes with every right generator of c3_m,
/// U_n[(x+ax, y+ay, z+az; r1), (ax, ay, az; r2)] == U_n[(x, y, z; r1), (0, 0, 0; r2)] identically.
/// Propagating just the 3 basis vectors (0,0,0; r=0,1,2) via exact CG yields the 100% exact
/// coarse-grained matrix A_n[alpha, beta] to < 1e-13 without dense N x N GEMMs.
pub fn compute_coarse_sequence_uncut_c3_exact(
    graph: &InducedSparseGraph,
    part: &CellPartition,
    n_max: usize,
) -> (Vec<Mat<f64>>, f64, f64) {
    assert_eq!(graph.cut_label, "uncut");
    assert_eq!(graph.spatial_dim, 3);
    let m = graph.m as usize;
    let dim = graph.dim;
    assert_eq!(dim, 3 * m * m * m);

    let mut ws = CgWorkspace::new(dim);
    let mut cols_cur: [Vec<c64>; 3] = std::array::from_fn(|r| {
        let mut v = vec![c64::new(0.0, 0.0); dim];
        v[r] = c64::new(1.0, 0.0);
        v
    });
    let mut cols_next: [Vec<c64>; 3] = std::array::from_fn(|_| vec![c64::new(0.0, 0.0); dim]);

    let k = part.k_cells;
    let ell = part.ell as usize;
    let gs = part.grid_side;

    let mut a_seq = Vec::with_capacity(n_max + 1);
    let mut a0 = Mat::<f64>::zeros(k, k);
    for i in 0..k {
        a0[(i, i)] = 1.0;
    }
    a_seq.push(a0);

    let mut max_col_err = 0.0f64;
    let mut max_unitarity_drift = 0.0f64;

    for _step in 1..=n_max {
        for r in 0..3 {
            let st = cayley_step_cg(graph, CAYLEY_TAU, &cols_cur[r], &mut cols_next[r], &mut ws);
            let drift = (st.norm_after - 1.0).abs();
            if drift > max_unitarity_drift {
                max_unitarity_drift = drift;
            }
            cols_cur[r].copy_from_slice(&cols_next[r]);
        }

        // Pre-sum |U_n[(dx, dy, dz; r1), (0, 0, 0; r2)]|^2 over r1, r2 -> P_shift(dx, dy, dz).
        let mut p_shift = vec![0.0f64; m * m * m];
        for r2 in 0..3 {
            let col = &cols_cur[r2];
            for dx in 0..m {
                for dy in 0..m {
                    for dz in 0..m {
                        let base = ((dx * m + dy) * m + dz) * 3;
                        let mut s = 0.0f64;
                        for r1 in 0..3 {
                            let z = col[base + r1];
                            s += z.re * z.re + z.im * z.im;
                        }
                        p_shift[(dx * m + dy) * m + dz] += s;
                    }
                }
            }
        }

        // For cell beta = (bx, by, bz) and alpha = (ax, ay, az), by cell translation invariance
        // A_n[alpha, beta] depends ONLY on (d_cx, d_cy, d_cz) = (ax - bx, ay - by, az - bz) mod gs!
        let mut a_block = vec![0.0f64; gs * gs * gs];
        let inv_cb = 1.0 / ((3 * ell * ell * ell) as f64);
        for ox in 0..ell {
            for oy in 0..ell {
                for oz in 0..ell {
                    for tx in 0..m {
                        let dx = (tx + m - ox) % m;
                        let acx = tx / ell;
                        for ty in 0..m {
                            let dy = (ty + m - oy) % m;
                            let acy = ty / ell;
                            for tz in 0..m {
                                let dz = (tz + m - oz) % m;
                                let acz = tz / ell;
                                a_block[(acx * gs + acy) * gs + acz] +=
                                    p_shift[(dx * m + dy) * m + dz];
                            }
                        }
                    }
                }
            }
        }
        for v in &mut a_block {
            *v *= inv_cb;
        }

        let mut a_n = Mat::<f64>::zeros(k, k);
        for beta in 0..k {
            let [bx, by, bz] = part.cell_coords[beta];
            let mut col_sum = 0.0f64;
            for alpha in 0..k {
                let [ax, ay, az] = part.cell_coords[alpha];
                let dcx = ((ax as usize) + gs - (bx as usize)) % gs;
                let dcy = ((ay as usize) + gs - (by as usize)) % gs;
                let dcz = ((az as usize) + gs - (bz as usize)) % gs;
                let val = a_block[(dcx * gs + dcy) * gs + dcz];
                a_n[(alpha, beta)] = val;
                col_sum += val;
            }
            let err = (col_sum - 1.0).abs();
            if err > max_col_err {
                max_col_err = err;
            }
        }
        assert!(
            max_col_err < 1e-11,
            "Uncut c3 column conservation violated: {max_col_err:e}"
        );
        a_seq.push(a_n);
    }

    (a_seq, max_col_err, max_unitarity_drift)
}

/// Exact dense sequence A_0..=A_{n_max} via faer LU U_tau and dense GEMM U_n = U_tau * U_{n-1}.
pub fn compute_coarse_sequence_dense(
    graph: &InducedSparseGraph,
    part: &CellPartition,
    n_max: usize,
) -> (Vec<Mat<f64>>, f64, f64) {
    let (u_tau, unitarity_err) = build_dense_cayley_unitary(graph, CAYLEY_TAU);
    let k = part.k_cells;
    let mut a_seq = Vec::with_capacity(n_max + 1);
    let mut a0 = Mat::<f64>::zeros(k, k);
    for i in 0..k {
        a0[(i, i)] = 1.0;
    }
    a_seq.push(a0);

    let mut max_col_err = 0.0f64;
    let mut u_cur = u_tau.clone();
    for step in 1..=n_max {
        if step > 1 {
            u_cur = &u_tau * &u_cur;
        }
        let (a_n, err) = extract_coarse_propagator_from_dense(&u_cur, part);
        if err > max_col_err {
            max_col_err = err;
        }
        a_seq.push(a_n);
    }
    (a_seq, max_col_err, unitarity_err)
}

/// Frobenius norm of a real K x K matrix.
#[inline]
pub fn frob_norm_f64(m: &Mat<f64>) -> f64 {
    let mut s = 0.0f64;
    for j in 0..m.ncols() {
        for i in 0..m.nrows() {
            let v = m[(i, j)];
            s += v * v;
        }
    }
    s.sqrt()
}

/// Deconvolve the exact Nakajima-Zwanzig memory kernel K_j (j = 0..n_max-1) from A_0..=A_{n_max}:
///   A_{n+1} - A_1 * A_n = sum_{j=0..n-1} K_j * A_{n-1-j}
///   => K_{n-1} = (A_{n+1} - A_1 * A_n) - sum_{j=0..n-2} K_j * A_{n-1-j}
/// Also returns max reconstruction residual across n = 1..n_max.
pub fn deconvolve_nakajima_zwanzig(a_seq: &[Mat<f64>]) -> (Vec<Mat<f64>>, f64) {
    let n_max = a_seq.len() - 1;
    assert!(n_max >= 2);
    let k = a_seq[0].nrows();
    let a1 = &a_seq[1];
    let mut kernels: Vec<Mat<f64>> = Vec::with_capacity(n_max - 1);

    for n in 1..n_max {
        // K_{n-1} = A_{n+1} - A_1 * A_n - sum_{j=0..n-2} K_j * A_{n-1-j}
        let a1_an = a1 * &a_seq[n];
        let mut knm1 = Mat::<f64>::zeros(k, k);
        for j in 0..k {
            for i in 0..k {
                knm1[(i, j)] = a_seq[n + 1][(i, j)] - a1_an[(i, j)];
            }
        }
        for j_lag in 0..(n - 1) {
            let prod = &kernels[j_lag] * &a_seq[n - 1 - j_lag];
            for col in 0..k {
                for row in 0..k {
                    knm1[(row, col)] -= prod[(row, col)];
                }
            }
        }
        kernels.push(knm1);
    }

    // Verify exact convolution identity back across all n = 1..n_max.
    let mut max_recon_err = 0.0f64;
    for n in 1..n_max {
        let mut rhs = a1 * &a_seq[n];
        for j_lag in 0..n {
            let prod = &kernels[j_lag] * &a_seq[n - 1 - j_lag];
            for col in 0..k {
                for row in 0..k {
                    rhs[(row, col)] += prod[(row, col)];
                }
            }
        }
        let mut diff_sq = 0.0f64;
        for col in 0..k {
            for row in 0..k {
                let d = rhs[(row, col)] - a_seq[n + 1][(row, col)];
                diff_sq += d * d;
            }
        }
        let err = diff_sq.sqrt();
        if err > max_recon_err {
            max_recon_err = err;
        }
    }
    assert!(
        max_recon_err < 1e-11,
        "Nakajima-Zwanzig convolution verification failed: max_recon_err={max_recon_err:e}"
    );
    (kernels, max_recon_err)
}

/// Hydrodynamic Fourier mode decay summary extracted directly from A_n.
#[derive(Clone, Debug, Serialize)]
pub struct ModeDecaySummary {
    pub mode_label: String,
    pub q_int: [i32; 3],
    pub q_cont_sq: f64,
    pub q_eff_sq: f64,
    pub s_n10: f64,
    pub s_n20: f64,
    pub s_n40: f64,
    pub s_n60: f64,
    pub gamma_fit: f64,
    pub r2_exp_fit: f64,
    pub d_mode_cont: f64,
    pub d_mode_eff: f64,
    pub fit_n_points: usize,
}

/// Time-step point for Lax defect and Nakajima-Zwanzig memory kernel curves.
#[derive(Clone, Debug, Serialize)]
pub struct MemoryStepPoint {
    pub step: usize,
    pub lax_defect_1: Option<f64>,
    pub semigroup_defect_10: Option<f64>,
    pub mem_norm: Option<f64>,
    pub m_cum: Option<f64>,
}

/// Complete Track A exact superoperator report for one system.
#[derive(Clone, Debug, Serialize)]
pub struct TrackASuperopReport {
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub m: u32,
    pub dim_gc: usize,
    pub ell: u32,
    pub k_cells: usize,
    pub n_max: usize,
    pub unitarity_err: f64,
    pub max_col_prob_err: f64,
    pub nz_recon_err: f64,
    pub lax_defect_1_n1: f64,
    pub lax_defect_1_n10: f64,
    pub lax_defect_1_n30: f64,
    pub lax_defect_1_n59: f64,
    pub semigroup_defect_10_n10: f64,
    pub semigroup_defect_10_n30: f64,
    pub semigroup_defect_10_n50: f64,
    pub mem_norm_j0: f64,
    pub mem_norm_j5: f64,
    pub mem_norm_j10: f64,
    pub mem_norm_j20: f64,
    pub mem_norm_j40: f64,
    pub mem_norm_j58: f64,
    pub m_cum_10: f64,
    pub m_cum_30: f64,
    pub m_cum_58: f64,
    pub mem_decay_ratio_j20_over_j0: f64,
    pub mem_decay_ratio_j40_over_j0: f64,
    pub mode_decays: Vec<ModeDecaySummary>,
    pub mode_aniso_par_over_perp: Option<f64>,
    pub curve: Vec<MemoryStepPoint>,
    pub elapsed_seconds: f64,
}

fn fit_ols_slope(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    let n = xs.len() as f64;
    if xs.len() < 2 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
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
        return (0.0, my, 0.0);
    }
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let r2 = if syy > 1e-30 {
        (sxy * sxy) / (sxx * syy)
    } else {
        1.0
    };
    (slope, intercept, r2)
}

/// Project exact coarse-grained propagators A_0..=A_{n_max} onto cell-Fourier modes
/// S(q, n) = sum_{alpha, beta} exp(-i q . (R_alpha - R_beta)) A_n[alpha, beta] pi_beta.
pub fn compute_mode_decays(a_seq: &[Mat<f64>], part: &CellPartition) -> Vec<ModeDecaySummary> {
    let k = part.k_cells;
    let m_f = part.m as f64;
    let ell_f = part.ell as f64;
    let total_sites: f64 = part.cell_counts.iter().sum::<usize>() as f64;
    let pi_vec: Vec<f64> = part
        .cell_counts
        .iter()
        .map(|&c| (c as f64) / total_sites)
        .collect();

    let modes: Vec<(&str, [i32; 3])> = if part.spatial_dim == 3 {
        vec![
            ("q_100", [1, 0, 0]),
            ("q_110", [1, 1, 0]),
            ("q_1m10", [1, -1, 0]),
            ("q_111", [1, 1, 1]),
        ]
    } else {
        vec![
            ("q_10", [1, 0, 0]),
            ("q_01", [0, 1, 0]),
            ("q_11", [1, 1, 0]),
            ("q_1m1", [1, -1, 0]),
        ]
    };

    let mut summaries = Vec::with_capacity(modes.len());
    for (label, qi) in modes {
        let q = [
            2.0 * PI * (qi[0] as f64) / m_f,
            2.0 * PI * (qi[1] as f64) / m_f,
            2.0 * PI * (qi[2] as f64) / m_f,
        ];
        let q_cont_sq = q[0] * q[0] + q[1] * q[1] + q[2] * q[2];
        let q_eff_sq = (2.0 * (1.0 - (q[0] * ell_f).cos())
            + 2.0 * (1.0 - (q[1] * ell_f).cos())
            + 2.0 * (1.0 - (q[2] * ell_f).cos()))
            / (ell_f * ell_f);

        let phases: Vec<c64> = (0..k)
            .map(|alpha| {
                let c = part.cell_coords[alpha];
                let dot = q[0] * (c[0] as f64) * ell_f
                    + q[1] * (c[1] as f64) * ell_f
                    + q[2] * (c[2] as f64) * ell_f;
                c64::new(dot.cos(), dot.sin())
            })
            .collect();

        // Evaluate S(q, n) = <phases, A_n * (pi * phases)>
        let mut s_vals = Vec::with_capacity(a_seq.len());
        let mut init_vec = vec![c64::new(0.0, 0.0); k];
        for beta in 0..k {
            init_vec[beta] = c64::new(phases[beta].re * pi_vec[beta], phases[beta].im * pi_vec[beta]);
        }

        for a_n in a_seq {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for alpha in 0..k {
                let mut row_re = 0.0f64;
                let mut row_im = 0.0f64;
                for beta in 0..k {
                    let a_ab = a_n[(alpha, beta)];
                    row_re += a_ab * init_vec[beta].re;
                    row_im += a_ab * init_vec[beta].im;
                }
                let p_conj = phases[alpha].conj();
                re += p_conj.re * row_re - p_conj.im * row_im;
                im += p_conj.re * row_im + p_conj.im * row_re;
            }
            let mag = (re * re + im * im).sqrt();
            s_vals.push(mag);
        }

        // Fit exponential decay ln(S(q, n)) ~ -Gamma * n over hydrodynamic steps n >= 5 while S > 0.05.
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for n in 5..s_vals.len().min(41) {
            if s_vals[n] > 0.05 {
                xs.push(n as f64);
                ys.push(s_vals[n].ln());
            } else {
                break;
            }
        }
        if xs.len() < 4 {
            xs.clear();
            ys.clear();
            for n in 1..s_vals.len().min(21) {
                if s_vals[n] > 0.02 {
                    xs.push(n as f64);
                    ys.push(s_vals[n].ln());
                } else {
                    break;
                }
            }
        }
        let (slope, _, r2) = fit_ols_slope(&xs, &ys);
        let gamma_fit = -slope;

        let get_s = |idx: usize| s_vals.get(idx).copied().unwrap_or(f64::NAN);
        summaries.push(ModeDecaySummary {
            mode_label: label.to_string(),
            q_int: qi,
            q_cont_sq,
            q_eff_sq,
            s_n10: get_s(10),
            s_n20: get_s(20),
            s_n40: get_s(40),
            s_n60: get_s(60),
            gamma_fit,
            r2_exp_fit: r2,
            d_mode_cont: gamma_fit / q_cont_sq,
            d_mode_eff: gamma_fit / q_eff_sq,
            fit_n_points: xs.len(),
        });
    }
    summaries
}

/// Run complete Track A superoperator Lax defect & Nakajima-Zwanzig memory-kernel analysis.
pub fn run_track_a_superop(
    graph: &InducedSparseGraph,
    condition: &str,
    ell: u32,
    n_max: usize,
) -> TrackASuperopReport {
    let t0 = Instant::now();
    let part = CellPartition::new(graph, ell);
    let k = part.k_cells;
    let inv_sqrt_k = 1.0 / (k as f64).sqrt();

    let (a_seq, max_col_prob_err, unitarity_err) =
        if graph.cut_label == "uncut" && graph.spatial_dim == 3 && graph.dim > 2000 {
            compute_coarse_sequence_uncut_c3_exact(graph, &part, n_max)
        } else {
            compute_coarse_sequence_dense(graph, &part, n_max)
        };

    let (kernels, nz_recon_err) = deconvolve_nakajima_zwanzig(&a_seq);

    let mut lax1 = vec![None; n_max + 1];
    for n in 1..n_max {
        let prod = &a_seq[1] * &a_seq[n];
        let mut diff = Mat::<f64>::zeros(k, k);
        for j in 0..k {
            for i in 0..k {
                diff[(i, j)] = a_seq[n + 1][(i, j)] - prod[(i, j)];
            }
        }
        lax1[n] = Some(frob_norm_f64(&diff) * inv_sqrt_k);
    }

    let mut semi10 = vec![None; n_max + 1];
    if n_max >= 20 {
        for n in 1..=(n_max - 10) {
            let prod = &a_seq[10] * &a_seq[n];
            let mut diff = Mat::<f64>::zeros(k, k);
            for j in 0..k {
                for i in 0..k {
                    diff[(i, j)] = a_seq[n + 10][(i, j)] - prod[(i, j)];
                }
            }
            semi10[n] = Some(frob_norm_f64(&diff) * inv_sqrt_k);
        }
    }

    let mut mem_norm = vec![None; n_max + 1];
    let mut m_cum = vec![None; n_max + 1];
    let mut running_cum = 0.0f64;
    for (j, kj) in kernels.iter().enumerate() {
        let nm = frob_norm_f64(kj) * inv_sqrt_k;
        running_cum += nm;
        mem_norm[j] = Some(nm);
        m_cum[j] = Some(running_cum);
    }

    let curve: Vec<MemoryStepPoint> = (0..=n_max)
        .map(|s| MemoryStepPoint {
            step: s,
            lax_defect_1: lax1[s],
            semigroup_defect_10: semi10[s],
            mem_norm: mem_norm[s],
            m_cum: m_cum[s],
        })
        .collect();

    let mode_decays = compute_mode_decays(&a_seq, &part);
    let mode_aniso_par_over_perp = if part.spatial_dim == 3 {
        let d_par = mode_decays
            .iter()
            .find(|m| m.mode_label == "q_111")
            .map(|m| m.d_mode_eff);
        let d_perp = mode_decays
            .iter()
            .find(|m| m.mode_label == "q_1m10")
            .map(|m| m.d_mode_eff);
        match (d_par, d_perp) {
            (Some(dp), Some(dq)) if dq.abs() > 1e-12 => Some(dp / dq),
            _ => None,
        }
    } else {
        None
    };

    let get_opt = |v: &[Option<f64>], i: usize| v.get(i).and_then(|&x| x).unwrap_or(f64::NAN);
    let m0 = get_opt(&mem_norm, 0);
    let m20 = get_opt(&mem_norm, 20);
    let m40 = get_opt(&mem_norm, 40);

    TrackASuperopReport {
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        m: graph.m,
        dim_gc: graph.dim,
        ell,
        k_cells: k,
        n_max,
        unitarity_err,
        max_col_prob_err,
        nz_recon_err,
        lax_defect_1_n1: get_opt(&lax1, 1),
        lax_defect_1_n10: get_opt(&lax1, 10),
        lax_defect_1_n30: get_opt(&lax1, 30),
        lax_defect_1_n59: get_opt(&lax1, 59),
        semigroup_defect_10_n10: get_opt(&semi10, 10),
        semigroup_defect_10_n30: get_opt(&semi10, 30),
        semigroup_defect_10_n50: get_opt(&semi10, 50),
        mem_norm_j0: m0,
        mem_norm_j5: get_opt(&mem_norm, 5),
        mem_norm_j10: get_opt(&mem_norm, 10),
        mem_norm_j20: m20,
        mem_norm_j40: m40,
        mem_norm_j58: get_opt(&mem_norm, 58),
        m_cum_10: get_opt(&m_cum, 10),
        m_cum_30: get_opt(&m_cum, 30),
        m_cum_58: get_opt(&m_cum, 58),
        mem_decay_ratio_j20_over_j0: if m0 > 0.0 { m20 / m0 } else { f64::NAN },
        mem_decay_ratio_j40_over_j0: if m0 > 0.0 { m40 / m0 } else { f64::NAN },
        mode_decays,
        mode_aniso_par_over_perp,
        curve,
        elapsed_seconds: t0.elapsed().as_secs_f64(),
    }
}
