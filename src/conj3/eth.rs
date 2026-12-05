use std::f64::consts::PI;

use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{
    algebraic_borel_cut, incommensurate_cut, CutPartition, PslGraph, WeightScheme,
};
use rayon::prelude::*;
use serde::Serialize;

use crate::conj2::propagator::CAYLEY_TAU;
use crate::conj2::superop::CellPartition;
use crate::conj2::weyl::{CutUniformityAudit, InducedSparseGraph, VertexCoord};
use crate::round5::dirichlet::{
    audit_cut_topology, verify_evd_lowmem_c64, verify_evd_lowmem_f64,
};

/// Frozen microcanonical running-mean half-width w = 15 (2w + 1 = 31 states).
pub const DIAG_WINDOW_W: usize = 15;

/// Degeneracy tolerance in Cayley eigenphase |phi_a - phi_b| < 1e-10.
pub const DEGEN_PHI_TOL: f64 = 1e-10;

/// Off-diagonal microcanonical cell grid: 8 energy slices x 20 dphi bins on (0, 0.80].
pub const OFFDIAG_E_BINS: usize = 8;
pub const OFFDIAG_DPHI_BINS: usize = 20;
pub const OFFDIAG_DPHI_MAX: f64 = 0.80;
pub const OFFDIAG_MIN_CELL_PAIRS: usize = 50;

/// Off-diagonal normalized intensity histogram: 50 bins on [0.0, 6.0], dx = 0.12.
pub const OFFDIAG_HIST_BINS: usize = 50;
pub const OFFDIAG_HIST_U_MAX: f64 = 6.0;

/// Primary and sensitivity Thouless-window widths in Cayley eigenphase.
pub const THOULESS_DPHI_PRIMARY: f64 = 0.025;
pub const THOULESS_DPHI_SENS_LO: f64 = 0.015;
pub const THOULESS_DPHI_SENS_HI: f64 = 0.040;
pub const THOULESS_UNRESCALED_DPHI: f64 = 0.030;

/// Maximum permitted EVD reconstruction and orthogonality residuals.
pub const MAX_CONJ3_EVD_RESIDUAL: f64 = 1e-11;

/// Deterministic full-precision (< 1e-15) Gauss error function erf(x) for x >= 0 (and odd for x < 0).
/// Uses Maclaurin series for |x| <= 3.5 and Lentz's continued fraction for erfc(|x|) for |x| > 3.5.
pub fn erf_f64(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let ax = x.abs();
    let val = if ax <= 3.5 {
        // erf(x) = (2 / sqrt(pi)) * exp(-x^2) * sum_{n=0}^\infty (2^n * x^{2n+1}) / (2n+1)!!
        let x2 = ax * ax;
        let mut term = ax;
        let mut sum = term;
        for n in 1..200 {
            term *= (2.0 * x2) / ((2 * n + 1) as f64);
            sum += term;
            if term <= sum * 1e-17 {
                break;
            }
        }
        let two_over_sqrt_pi = 2.0 / PI.sqrt();
        (two_over_sqrt_pi * (-x2).exp() * sum).min(1.0)
    } else if ax >= 6.2 {
        1.0
    } else {
        // erfc(x) = (exp(-x^2) / sqrt(pi)) * [1 / (x + (1/2) / (x + (2/2) / (x + ...)))]
        // Evaluated via modified Lentz algorithm.
        let tiny = 1e-300;
        let mut f = ax;
        let mut c = f;
        let mut d = 0.0f64;
        for n in 1..200 {
            let a_n = 0.5 * (n as f64);
            let b_n = ax;
            d = b_n + a_n * d;
            if d.abs() < tiny {
                d = tiny;
            }
            c = b_n + a_n / c;
            if c.abs() < tiny {
                c = tiny;
            }
            d = 1.0 / d;
            let delta = c * d;
            f *= delta;
            if (delta - 1.0).abs() < 1e-16 {
                break;
            }
        }
        let erfc_val = (-ax * ax).exp() / (PI.sqrt() * f);
        (1.0 - erfc_val).clamp(0.0, 1.0)
    };
    sign * val
}

/// Complete sorted Hermitian eigendecomposition (Real f64 or Complex c64) with Cayley phases.
pub enum EigenDecomposition {
    Real {
        dim: usize,
        evals: Vec<f64>,
        phis: Vec<f64>,
        vecs: Mat<f64>,
        recon_res: f64,
        ortho_err: f64,
    },
    Complex {
        dim: usize,
        evals: Vec<f64>,
        phis: Vec<f64>,
        vecs: Mat<c64>,
        recon_res: f64,
        ortho_err: f64,
    },
}

impl EigenDecomposition {
    pub fn dim(&self) -> usize {
        match self {
            Self::Real { dim, .. } | Self::Complex { dim, .. } => *dim,
        }
    }

    pub fn evals(&self) -> &[f64] {
        match self {
            Self::Real { evals, .. } | Self::Complex { evals, .. } => evals,
        }
    }

    pub fn phis(&self) -> &[f64] {
        match self {
            Self::Real { phis, .. } | Self::Complex { phis, .. } => phis,
        }
    }

    pub fn recon_res(&self) -> f64 {
        match self {
            Self::Real { recon_res, .. } | Self::Complex { recon_res, .. } => *recon_res,
        }
    }

    pub fn ortho_err(&self) -> f64 {
        match self {
            Self::Real { ortho_err, .. } | Self::Complex { ortho_err, .. } => *ortho_err,
        }
    }
}

/// Permute columns of a matrix in-place according to `perm[new_col] = old_col` using O(nrows) RAM.
fn permute_cols_in_place_f64(mat: &mut Mat<f64>, perm: &[usize]) {
    let nrows = mat.nrows();
    let ncols = mat.ncols();
    let mut visited = vec![false; ncols];
    let mut tmp = vec![0.0f64; nrows];
    for start in 0..ncols {
        if visited[start] || perm[start] == start {
            visited[start] = true;
            continue;
        }
        for i in 0..nrows {
            tmp[i] = mat[(i, start)];
        }
        let mut cur = start;
        loop {
            visited[cur] = true;
            let next = perm[cur];
            if next == start {
                for i in 0..nrows {
                    mat[(i, cur)] = tmp[i];
                }
                break;
            }
            for i in 0..nrows {
                mat[(i, cur)] = mat[(i, next)];
            }
            cur = next;
        }
    }
}

fn permute_cols_in_place_c64(mat: &mut Mat<c64>, perm: &[usize]) {
    let nrows = mat.nrows();
    let ncols = mat.ncols();
    let mut visited = vec![false; ncols];
    let mut tmp = vec![c64::new(0.0, 0.0); nrows];
    for start in 0..ncols {
        if visited[start] || perm[start] == start {
            visited[start] = true;
            continue;
        }
        for i in 0..nrows {
            tmp[i] = mat[(i, start)];
        }
        let mut cur = start;
        loop {
            visited[cur] = true;
            let next = perm[cur];
            if next == start {
                for i in 0..nrows {
                    mat[(i, cur)] = tmp[i];
                }
                break;
            }
            for i in 0..nrows {
                mat[(i, cur)] = mat[(i, next)];
            }
            cur = next;
        }
    }
}

/// Compute verified, ascending-sorted full Hermitian EVD of an InducedSparseGraph with minimal RAM.
pub fn compute_verified_evd(graph: &InducedSparseGraph) -> EigenDecomposition {
    let dim = graph.dim;
    match graph.scheme {
        WeightScheme::Real => {
            let mat = graph.to_dense_f64();
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Real symmetric EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
            let (recon_res, ortho_err) = verify_evd_lowmem_f64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);
            assert!(
                recon_res < MAX_CONJ3_EVD_RESIDUAL && ortho_err < MAX_CONJ3_EVD_RESIDUAL,
                "Real EVD residual exceeded 1e-11: recon={recon_res:e}, ortho={ortho_err:e}"
            );

            let mut vecs = evd.U().to_owned();
            drop(evd);

            let mut evals = evals_raw;
            let is_sorted = evals.windows(2).all(|w| w[0] <= w[1]);
            if !is_sorted {
                let mut perm: Vec<usize> = (0..dim).collect();
                perm.sort_by(|&i, &j| evals[i].total_cmp(&evals[j]));
                evals = perm.iter().map(|&i| evals[i]).collect();
                permute_cols_in_place_f64(&mut vecs, &perm);
            }
            let phis: Vec<f64> = evals
                .iter()
                .map(|&e| 2.0 * (CAYLEY_TAU * e).atan())
                .collect();
            EigenDecomposition::Real {
                dim,
                evals,
                phis,
                vecs,
                recon_res,
                ortho_err,
            }
        }
        WeightScheme::Chiral => {
            let mat = graph.to_dense_c64();
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Complex Hermitian EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
            let (recon_res, ortho_err) = verify_evd_lowmem_c64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);
            assert!(
                recon_res < MAX_CONJ3_EVD_RESIDUAL && ortho_err < MAX_CONJ3_EVD_RESIDUAL,
                "Complex EVD residual exceeded 1e-11: recon={recon_res:e}, ortho={ortho_err:e}"
            );

            let mut vecs = evd.U().to_owned();
            drop(evd);

            let mut evals = evals_raw;
            let is_sorted = evals.windows(2).all(|w| w[0] <= w[1]);
            if !is_sorted {
                let mut perm: Vec<usize> = (0..dim).collect();
                perm.sort_by(|&i, &j| evals[i].total_cmp(&evals[j]));
                evals = perm.iter().map(|&i| evals[i]).collect();
                permute_cols_in_place_c64(&mut vecs, &perm);
            }
            let phis: Vec<f64> = evals
                .iter()
                .map(|&e| 2.0 * (CAYLEY_TAU * e).atan())
                .collect();
            EigenDecomposition::Complex {
                dim,
                evals,
                phis,
                vecs,
                recon_res,
                ortho_err,
            }
        }
    }
}

/// Build bare Dirichlet giant-component subgraph H_RR_gc on PSL(2, F_q) for Borel (R_alg) or
/// Archimedean (R_inc) cut, returning the graph plus per-vertex (rho, s_arch) metadata.
pub fn build_psl_cut_gc(
    q: u32,
    borel: bool,
    scheme: WeightScheme,
) -> (InducedSparseGraph, Vec<u32>, Vec<u64>) {
    let psl = PslGraph::new(q);
    let cut: CutPartition = if borel {
        algebraic_borel_cut(&psl)
    } else {
        incommensurate_cut(&psl)
    };
    let topo = audit_cut_topology(&psl.neighbors, &cut);
    let m_gc = topo.m_gc;
    let m_cut = cut.m();

    let mut orig_to_gc = vec![usize::MAX; psl.n()];
    let mut gc_orig_verts = Vec::with_capacity(m_gc);
    for (gc_i, &i_r) in topo.r_gc_indices.iter().enumerate() {
        let orig_u = cut.r_verts[i_r];
        orig_to_gc[orig_u] = gc_i;
        gc_orig_verts.push(orig_u);
    }

    let mut deg = vec![0u8; m_gc];
    let mut adj_idx = vec![[0usize; 6]; m_gc];
    let mut adj_w = vec![[c64::new(0.0, 0.0); 6]; m_gc];
    let mut coords = Vec::with_capacity(m_gc);
    let mut rhos = Vec::with_capacity(m_gc);
    let mut s_archs = Vec::with_capacity(m_gc);
    let mut total_deg = 0usize;

    for (gc_i, &orig_u) in gc_orig_verts.iter().enumerate() {
        let mat2 = psl.vertices[orig_u];
        rhos.push(mat2.rho(q));
        s_archs.push(mat2.s_arch());
        coords.push(VertexCoord {
            x: mat2.a,
            y: mat2.b,
            z: mat2.c,
            r: mat2.d,
            orig_id: orig_u,
        });
        let mut d = 0usize;
        for &(orig_v, gen) in &psl.neighbors[orig_u] {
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

    let cut_label = if borel {
        "borel_R_alg".to_string()
    } else {
        "arch_R_inc".to_string()
    };
    let group_label = format!("PSL(2,F_{q})");
    let audit = CutUniformityAudit {
        group_label: group_label.clone(),
        cut_label: cut_label.clone(),
        spatial_dim: 0,
        m: q,
        n_total: psl.n(),
        m_cut,
        m_gc,
        gc_fraction_of_cut: (m_gc as f64) / (m_cut as f64),
        n_components: topo.n_components,
        mean_degree: (total_deg as f64) / (m_gc as f64),
        cell4_min_count: None,
        cell4_max_count: None,
        cell4_target_count: None,
        cell4_min_frac_of_cell: None,
        cell4_max_frac_of_cell: None,
    };

    let ig = InducedSparseGraph {
        group_label,
        cut_label,
        spatial_dim: 0,
        m: q,
        scheme,
        dim: m_gc,
        deg,
        adj_idx,
        adj_w,
        coords,
        audit,
    };
    ig.verify_hermitian_and_connected();
    (ig, rhos, s_archs)
}

/// Normalize any real diagonal observable to exact zero mean and exact unit variance (||O||_F^2 = M).
pub fn normalize_real_obs(raw: &[f64]) -> Vec<f64> {
    let m = raw.len() as f64;
    assert!(raw.len() >= 2);
    let mu = raw.iter().sum::<f64>() / m;
    let var = raw.iter().map(|&x| (x - mu) * (x - mu)).sum::<f64>() / m;
    assert!(
        var > 1e-12,
        "Degenerate observable with near-zero variance {var:e}"
    );
    let inv_std = 1.0 / var.sqrt();
    let out: Vec<f64> = raw.iter().map(|&x| (x - mu) * inv_std).collect();
    let check_mu = out.iter().sum::<f64>() / m;
    let check_var = out.iter().map(|&x| x * x).sum::<f64>() / m;
    assert!(check_mu.abs() < 1e-12, "Observable mean={check_mu:e}");
    assert!(
        (check_var - 1.0).abs() < 1e-12,
        "Observable var={check_var:.15}"
    );
    out
}

/// Build normalized real cosine cell-mode observable O_q directly from graph coordinates and cell side ell:
/// r_u = cos(q . R_{alpha(u)}) with R_alpha = ell * floor(x / ell) (falling back to cos(q . R + pi/4) if Var < 0.1),
/// then shifted to exact zero mean and scaled to exact unit variance.
/// Does not require every macro-cell to be non-empty (supports sparse f_R = 5/8 cuts such as p3_16).
pub fn build_normalized_cosine_obs_from_graph(
    graph: &InducedSparseGraph,
    ell: u32,
    qi: [i32; 3],
) -> (Vec<f64>, bool) {
    assert_eq!(graph.m % ell, 0);
    let m_f = graph.m as f64;
    let ell_f = ell as f64;
    let q = [
        2.0 * PI * (qi[0] as f64) / m_f,
        2.0 * PI * (qi[1] as f64) / m_f,
        2.0 * PI * (qi[2] as f64) / m_f,
    ];
    let dim = graph.dim;
    let dots: Vec<f64> = graph
        .coords
        .iter()
        .map(|c| {
            let cx = (c.x / ell) as f64;
            let cy = (c.y / ell) as f64;
            let cz = if graph.spatial_dim == 3 {
                (c.z / ell) as f64
            } else {
                0.0
            };
            q[0] * cx * ell_f + q[1] * cy * ell_f + q[2] * cz * ell_f
        })
        .collect();

    let raw_cos: Vec<f64> = dots.iter().map(|&d| d.cos()).collect();
    let mu0 = raw_cos.iter().sum::<f64>() / (dim as f64);
    let var0 = raw_cos.iter().map(|&x| (x - mu0).powi(2)).sum::<f64>() / (dim as f64);
    if var0 >= 0.1 {
        (normalize_real_obs(&raw_cos), false)
    } else {
        let raw_shifted: Vec<f64> = dots.iter().map(|&d| (d + 0.25 * PI).cos()).collect();
        (normalize_real_obs(&raw_shifted), true)
    }
}

/// Build complex unit-modulus cell-Fourier diagonal f_u = exp(i * q . R_{alpha(u)}) directly from
/// graph coordinates and cell side ell, returning (f_diag, q_cont^2, q_eff^2).
pub fn build_cell_fourier_diag_from_graph(
    graph: &InducedSparseGraph,
    ell: u32,
    qi: [i32; 3],
) -> (Vec<c64>, f64, f64) {
    assert_eq!(graph.m % ell, 0);
    let m_f = graph.m as f64;
    let ell_f = ell as f64;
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

    let f_diag: Vec<c64> = graph
        .coords
        .iter()
        .map(|c| {
            let cx = (c.x / ell) as f64;
            let cy = (c.y / ell) as f64;
            let cz = if graph.spatial_dim == 3 {
                (c.z / ell) as f64
            } else {
                0.0
            };
            let dot = q[0] * cx * ell_f + q[1] * cy * ell_f + q[2] * cz * ell_f;
            c64::new(dot.cos(), dot.sin())
        })
        .collect();
    (f_diag, q_cont_sq, q_eff_sq)
}

/// Build normalized real cosine cell-mode observable O_q on a lattice CellPartition:
/// r_u = cos(q . R_{alpha(u)}) (falling back to cos(q . R + pi/4) if raw Var < 0.1),
/// then shifted to exact zero mean and scaled to exact unit variance.
pub fn build_normalized_cosine_obs(part: &CellPartition, qi: [i32; 3]) -> (Vec<f64>, bool) {
    let m_f = part.m as f64;
    let ell_f = part.ell as f64;
    let q = [
        2.0 * PI * (qi[0] as f64) / m_f,
        2.0 * PI * (qi[1] as f64) / m_f,
        2.0 * PI * (qi[2] as f64) / m_f,
    ];
    let dim = part.vert_to_cell.len();
    let dots: Vec<f64> = (0..dim)
        .map(|u| {
            let c = part.cell_coords[part.vert_to_cell[u]];
            q[0] * (c[0] as f64) * ell_f
                + q[1] * (c[1] as f64) * ell_f
                + q[2] * (c[2] as f64) * ell_f
        })
        .collect();

    let raw_cos: Vec<f64> = dots.iter().map(|&d| d.cos()).collect();
    let mu0 = raw_cos.iter().sum::<f64>() / (dim as f64);
    let var0 = raw_cos.iter().map(|&x| (x - mu0).powi(2)).sum::<f64>() / (dim as f64);
    if var0 >= 0.1 {
        (normalize_real_obs(&raw_cos), false)
    } else {
        let raw_shifted: Vec<f64> = dots.iter().map(|&d| (d + 0.25 * PI).cos()).collect();
        (normalize_real_obs(&raw_shifted), true)
    }
}

/// Build complex unit-modulus cell-Fourier diagonal f_u = exp(i * q . R_{alpha(u)}) plus (q_cont^2, q_eff^2).
pub fn build_cell_fourier_diag(part: &CellPartition, qi: [i32; 3]) -> (Vec<c64>, f64, f64) {
    let m_f = part.m as f64;
    let ell_f = part.ell as f64;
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

    let dim = part.vert_to_cell.len();
    let f_diag: Vec<c64> = (0..dim)
        .map(|u| {
            let c = part.cell_coords[part.vert_to_cell[u]];
            let dot = q[0] * (c[0] as f64) * ell_f
                + q[1] * (c[1] as f64) * ell_f
                + q[2] * (c[2] as f64) * ell_f;
            c64::new(dot.cos(), dot.sin())
        })
        .collect();
    (f_diag, q_cont_sq, q_eff_sq)
}

/// Real or Complex Hermitian projected matrix O_eig = V^H * diag(o) * V.
pub enum ProjectedHermitian {
    Real(Mat<f64>),
    Complex(Mat<c64>),
}

impl ProjectedHermitian {
    #[inline]
    pub fn dim(&self) -> usize {
        match self {
            Self::Real(m) => m.nrows(),
            Self::Complex(m) => m.nrows(),
        }
    }

    #[inline]
    pub fn diag_re(&self, a: usize) -> f64 {
        match self {
            Self::Real(m) => m[(a, a)],
            Self::Complex(m) => m[(a, a)].re,
        }
    }

    #[inline]
    pub fn abs_sq(&self, a: usize, b: usize) -> f64 {
        match self {
            Self::Real(m) => {
                let v = m[(a, b)];
                v * v
            }
            Self::Complex(m) => {
                let z = m[(a, b)];
                z.re * z.re + z.im * z.im
            }
        }
    }
}

/// Fast O(M^3) projection O_eig = V^H * diag(o) * V using a single faer GEMM (dropping W immediately).
pub fn project_real_diag_to_eig(evd: &EigenDecomposition, o_diag: &[f64]) -> ProjectedHermitian {
    let dim = evd.dim();
    assert_eq!(o_diag.len(), dim);
    match evd {
        EigenDecomposition::Real { vecs, .. } => {
            let mut w = Mat::<f64>::zeros(dim, dim);
            for j in 0..dim {
                for i in 0..dim {
                    w[(i, j)] = o_diag[i] * vecs[(i, j)];
                }
            }
            let o_eig = vecs.transpose() * &w;
            drop(w);
            ProjectedHermitian::Real(o_eig)
        }
        EigenDecomposition::Complex { vecs, .. } => {
            let mut w = Mat::<c64>::zeros(dim, dim);
            for j in 0..dim {
                for i in 0..dim {
                    let oi = o_diag[i];
                    let v = vecs[(i, j)];
                    w[(i, j)] = c64::new(oi * v.re, oi * v.im);
                }
            }
            let o_eig = vecs.adjoint() * &w;
            drop(w);
            ProjectedHermitian::Complex(o_eig)
        }
    }
}

/// Fast O(M^3) projection of a complex diagonal observable f_u -> real intensity matrix P[a, b] = |F_eig[a, b]|^2.
pub fn project_complex_diag_intensity_sq(evd: &EigenDecomposition, f_diag: &[c64]) -> Mat<f64> {
    let dim = evd.dim();
    assert_eq!(f_diag.len(), dim);
    match evd {
        EigenDecomposition::Real { vecs, .. } => {
            // F_eig = (V^T diag(re) V) + i (V^T diag(im) V) using two pure real GEMMs.
            let mut p = Mat::<f64>::zeros(dim, dim);
            {
                let mut w_re = Mat::<f64>::zeros(dim, dim);
                for j in 0..dim {
                    for i in 0..dim {
                        w_re[(i, j)] = f_diag[i].re * vecs[(i, j)];
                    }
                }
                let f_re = vecs.transpose() * &w_re;
                drop(w_re);
                for j in 0..dim {
                    for i in 0..dim {
                        let v = f_re[(i, j)];
                        p[(i, j)] = v * v;
                    }
                }
            }
            {
                let mut w_im = Mat::<f64>::zeros(dim, dim);
                for j in 0..dim {
                    for i in 0..dim {
                        w_im[(i, j)] = f_diag[i].im * vecs[(i, j)];
                    }
                }
                let f_im = vecs.transpose() * &w_im;
                drop(w_im);
                for j in 0..dim {
                    for i in 0..dim {
                        let v = f_im[(i, j)];
                        p[(i, j)] += v * v;
                    }
                }
            }
            p
        }
        EigenDecomposition::Complex { vecs, .. } => {
            let mut w = Mat::<c64>::zeros(dim, dim);
            for j in 0..dim {
                for i in 0..dim {
                    w[(i, j)] = f_diag[i] * vecs[(i, j)];
                }
            }
            let f_eig = vecs.adjoint() * &w;
            drop(w);
            let mut p = Mat::<f64>::zeros(dim, dim);
            for j in 0..dim {
                for i in 0..dim {
                    let z = f_eig[(i, j)];
                    p[(i, j)] = z.re * z.re + z.im * z.im;
                }
            }
            p
        }
    }
}

/// One histogram bin for pooled normalized off-diagonal intensities u = |O_{ab}|^2 / m2_c.
#[derive(Clone, Debug, Serialize)]
pub struct OffDiagHistBin {
    pub bin_idx: usize,
    pub u_lo: f64,
    pub u_hi: f64,
    pub u_mid: f64,
    pub count: usize,
    pub pdf_emp: f64,
    pub pdf_gue_exp: f64,
    pub pdf_goe_chi2: f64,
}

/// Complete ETH Diagnostics 1–3 report for a single normalized real Hermitian observable O.
#[derive(Clone, Debug, Serialize)]
pub struct EthObservableReport {
    pub obs_label: String,
    pub dim_gc: usize,
    pub bulk_start: usize,
    pub bulk_end: usize,
    pub k_bulk: usize,
    pub parseval_sum_rule_err: f64,
    pub degen_offdiag_pair_count: usize,
    pub degen_offdiag_pair_frac: f64,

    // Diagnostic 1: Diagonal ETH fluctuation scaling & Mazur plateau
    pub sigma_diag_sq: f64,
    pub sigma_diag_sq_unbiased: f64,
    pub sigma_diag_raw_sq: f64,
    pub max_diag_dev: f64,
    pub m_diag_o: f64,
    pub m_inf_o: f64,

    // Diagnostic 2: Off-diagonal Gaussianity (GUE R4=2.0, R1=4/pi vs GOE R4=3.0, R1=pi/2)
    pub n_cells_used: usize,
    pub n_pairs_used: usize,
    pub r4_off: f64,
    pub r1_off: f64,
    pub ks_exp: f64,
    pub ks_chi2_1: f64,
    pub r4_thouless_unrescaled: f64,
    pub r1_thouless_unrescaled: f64,
    pub n_pairs_thouless_unrescaled: usize,

    // Diagnostic 3: Universal Diagonal-to-Thouless-Plateau Variance Ratio (1.0 GUE vs 2.0 GOE)
    pub sigma_off_th_sq_025: f64,
    pub sigma_eth_025: f64,
    pub sigma_eth_025_unbiased: f64,
    pub sigma_eth_025_se_jack: f64,
    pub n_pairs_th_025: usize,

    pub sigma_off_th_sq_015: f64,
    pub sigma_eth_015: f64,
    pub n_pairs_th_015: usize,

    pub sigma_off_th_sq_040: f64,
    pub sigma_eth_040: f64,
    pub n_pairs_th_040: usize,

    pub offdiag_hist: Vec<OffDiagHistBin>,
}

/// Evaluate Diagnostics 1, 2, and 3 on a normalized Hermitian observable O_eig.
pub fn analyze_eth_observable(
    obs_label: &str,
    o_eig: &ProjectedHermitian,
    phis: &[f64],
) -> EthObservableReport {
    let dim = o_eig.dim();
    assert_eq!(phis.len(), dim);
    let dim_f = dim as f64;

    // 0. Exact Parseval sum rule (1/M) * sum_{a,b} |O_eig[a,b]|^2 == 1.0, plus M_diag and M_inf.
    // Deterministic per-row map + sequential reduction eliminates rayon floating-point order jitter.
    let row_stats: Vec<(f64, f64, f64, usize)> = (0..dim)
        .into_par_iter()
        .map(|a| {
            let phi_a = phis[a];
            let mut tot = 0.0f64;
            let mut inf_acc = 0.0f64;
            let mut deg_cnt = 0usize;
            for b in 0..dim {
                let v2 = o_eig.abs_sq(a, b);
                tot += v2;
                if (phi_a - phis[b]).abs() < DEGEN_PHI_TOL {
                    inf_acc += v2;
                    if a != b {
                        deg_cnt += 1;
                    }
                }
            }
            let d2 = o_eig.abs_sq(a, a);
            (tot, d2, inf_acc, deg_cnt)
        })
        .collect();
    let (mut total_sq, mut diag_sq, mut inf_sq, mut degen_off_pairs) = (0.0, 0.0, 0.0, 0usize);
    for (t, d, inf, deg) in row_stats {
        total_sq += t;
        diag_sq += d;
        inf_sq += inf;
        degen_off_pairs += deg;
    }

    let parseval_sum_rule_err = (total_sq / dim_f - 1.0).abs();
    assert!(
        parseval_sum_rule_err < 1e-11,
        "Parseval sum rule failed on {obs_label}: err={parseval_sum_rule_err:e}"
    );
    let m_diag_o = diag_sq / dim_f;
    let m_inf_o = inf_sq / dim_f;
    let total_off_pairs = dim * (dim - 1);
    let degen_offdiag_pair_frac = (degen_off_pairs as f64) / (total_off_pairs.max(1) as f64);

    // 1. Diagnostic 1: Diagonal ETH in middle-50% bulk window [M/4 .. 3M/4).
    let bulk_start = dim / 4;
    let bulk_end = (3 * dim) / 4;
    let k_bulk = bulk_end - bulk_start;
    assert!(k_bulk >= 20, "Bulk window too small: k_bulk={k_bulk}");

    let diags: Vec<f64> = (0..dim).map(|a| o_eig.diag_re(a)).collect();
    let mut delta_o = Vec::with_capacity(k_bulk);
    let mut sum_delta_sq = 0.0f64;
    let mut sum_delta_sq_unbiased = 0.0f64;
    let mut max_diag_dev = 0.0f64;
    let mut bulk_diag_sum = 0.0f64;

    for a in bulk_start..bulk_end {
        let lo = a.saturating_sub(DIAG_WINDOW_W);
        let hi = (a + DIAG_WINDOW_W).min(dim - 1);
        let win_len = (hi - lo + 1) as f64;
        let mut win_sum = 0.0f64;
        for b in lo..=hi {
            win_sum += diags[b];
        }
        let o_bar = win_sum / win_len;
        let d = diags[a] - o_bar;
        delta_o.push(d);
        let d2 = d * d;
        sum_delta_sq += d2;
        sum_delta_sq_unbiased += d2 * (win_len / (win_len - 1.0));
        if d.abs() > max_diag_dev {
            max_diag_dev = d.abs();
        }
        bulk_diag_sum += diags[a];
    }
    let sigma_diag_sq = sum_delta_sq / (k_bulk as f64);
    let sigma_diag_sq_unbiased = sum_delta_sq_unbiased / (k_bulk as f64);
    let bulk_diag_mean = bulk_diag_sum / (k_bulk as f64);
    let sigma_diag_raw_sq = (bulk_start..bulk_end)
        .map(|a| (diags[a] - bulk_diag_mean).powi(2))
        .sum::<f64>()
        / (k_bulk as f64);

    // 2. Diagnostic 2: Narrow (phi_bar, dphi) microcanonical cell off-diagonal Gaussianity.
    let phi_min = phis[bulk_start];
    let phi_max = phis[bulk_end - 1];
    let phi_span = (phi_max - phi_min).max(1e-12);
    let n_cells = OFFDIAG_E_BINS * OFFDIAG_DPHI_BINS;
    let dphi_w = OFFDIAG_DPHI_MAX / (OFFDIAG_DPHI_BINS as f64);

    // Pass 1: accumulate per-cell counts & mean |O_ab|^2, plus narrow un-rescaled Thouless slice
    // and 10-block spectral jackknife accumulators for Sigma_ETH.
    let c20_lo = (40 * dim) / 100;
    let c20_hi = (60 * dim) / 100;

    // 10 contiguous bulk blocks for jackknife SE of Sigma_ETH.
    const N_BLOCKS: usize = 10;
    let block_of = |idx: usize| -> usize {
        (((idx - bulk_start) * N_BLOCKS) / k_bulk).min(N_BLOCKS - 1)
    };

    #[derive(Clone)]
    struct Pass1Acc {
        cell_cnt: Vec<usize>,
        cell_sum: Vec<f64>,
        // Un-rescaled central 20% Thouless slice (0 < dphi < 0.03)
        th_unres_cnt: usize,
        th_unres_sum1: f64,
        th_unres_sum2: f64,
        th_unres_sum4: f64,
        // Thouless plateau means at 0.015, 0.025, 0.040
        th015_cnt: usize,
        th015_sum: f64,
        th025_cnt: usize,
        th025_sum: f64,
        th040_cnt: usize,
        th040_sum: f64,
        // Per-block pair counts & sums touching block k for 0.025 jackknife:
        // Leave-one-out fold k removes pairs with block(a)==k OR block(b)==k.
        th025_touch_cnt: [usize; N_BLOCKS],
        th025_touch_sum: [f64; N_BLOCKS],
    }

    impl Pass1Acc {
        fn new(n_cells: usize) -> Self {
            Self {
                cell_cnt: vec![0; n_cells],
                cell_sum: vec![0.0; n_cells],
                th_unres_cnt: 0,
                th_unres_sum1: 0.0,
                th_unres_sum2: 0.0,
                th_unres_sum4: 0.0,
                th015_cnt: 0,
                th015_sum: 0.0,
                th025_cnt: 0,
                th025_sum: 0.0,
                th040_cnt: 0,
                th040_sum: 0.0,
                th025_touch_cnt: [0; N_BLOCKS],
                th025_touch_sum: [0.0; N_BLOCKS],
            }
        }
        fn merge(mut self, other: Self) -> Self {
            for i in 0..self.cell_cnt.len() {
                self.cell_cnt[i] += other.cell_cnt[i];
                self.cell_sum[i] += other.cell_sum[i];
            }
            self.th_unres_cnt += other.th_unres_cnt;
            self.th_unres_sum1 += other.th_unres_sum1;
            self.th_unres_sum2 += other.th_unres_sum2;
            self.th_unres_sum4 += other.th_unres_sum4;
            self.th015_cnt += other.th015_cnt;
            self.th015_sum += other.th015_sum;
            self.th025_cnt += other.th025_cnt;
            self.th025_sum += other.th025_sum;
            self.th040_cnt += other.th040_cnt;
            self.th040_sum += other.th040_sum;
            for k in 0..N_BLOCKS {
                self.th025_touch_cnt[k] += other.th025_touch_cnt[k];
                self.th025_touch_sum[k] += other.th025_touch_sum[k];
            }
            self
        }
    }

    // Deterministic fixed-chunk parallel scan + ordered sequential merge (zero thread-order ULP jitter).
    const N_CHUNKS: usize = 64;
    let chunk_accs: Vec<Pass1Acc> = (0..N_CHUNKS)
        .into_par_iter()
        .map(|cid| {
            let mut acc = Pass1Acc::new(n_cells);
            let a_lo = bulk_start + (cid * k_bulk) / N_CHUNKS;
            let a_hi = bulk_start + ((cid + 1) * k_bulk) / N_CHUNKS;
            for a in a_lo..a_hi {
                let phi_a = phis[a];
                let ba = block_of(a);
                let in_c20_a = a >= c20_lo && a < c20_hi;
                for b in (a + 1)..bulk_end {
                    let dphi = phis[b] - phi_a;
                    if dphi > OFFDIAG_DPHI_MAX {
                        break;
                    }
                    if dphi < DEGEN_PHI_TOL {
                        continue;
                    }
                    let v2 = o_eig.abs_sq(a, b);
                    let phi_bar = 0.5 * (phi_a + phis[b]);
                    let e_bin = ((((phi_bar - phi_min) / phi_span) * (OFFDIAG_E_BINS as f64))
                        .floor() as usize)
                        .min(OFFDIAG_E_BINS - 1);
                    let d_bin = ((dphi / dphi_w).floor() as usize).min(OFFDIAG_DPHI_BINS - 1);
                    let cell = e_bin * OFFDIAG_DPHI_BINS + d_bin;
                    acc.cell_cnt[cell] += 1;
                    acc.cell_sum[cell] += v2;

                    if dphi < THOULESS_DPHI_SENS_HI {
                        acc.th040_cnt += 1;
                        acc.th040_sum += v2;
                        if dphi < THOULESS_UNRESCALED_DPHI && in_c20_a && b < c20_hi {
                            acc.th_unres_cnt += 1;
                            acc.th_unres_sum1 += v2.sqrt();
                            acc.th_unres_sum2 += v2;
                            acc.th_unres_sum4 += v2 * v2;
                        }
                        if dphi < THOULESS_DPHI_PRIMARY {
                            acc.th025_cnt += 1;
                            acc.th025_sum += v2;
                            let bb = block_of(b);
                            acc.th025_touch_cnt[ba] += 1;
                            acc.th025_touch_sum[ba] += v2;
                            if bb != ba {
                                acc.th025_touch_cnt[bb] += 1;
                                acc.th025_touch_sum[bb] += v2;
                            }
                            if dphi < THOULESS_DPHI_SENS_LO {
                                acc.th015_cnt += 1;
                                acc.th015_sum += v2;
                            }
                        }
                    }
                }
            }
            acc
        })
        .collect();
    let mut p1 = Pass1Acc::new(n_cells);
    for c_acc in chunk_accs {
        p1 = p1.merge(c_acc);
    }

    let mut cell_m2 = vec![0.0f64; n_cells];
    let mut cell_ok = vec![false; n_cells];
    let mut n_cells_used = 0usize;
    let mut n_pairs_used = 0usize;
    for c in 0..n_cells {
        if p1.cell_cnt[c] >= OFFDIAG_MIN_CELL_PAIRS {
            let m2 = p1.cell_sum[c] / (p1.cell_cnt[c] as f64);
            if m2 > 1e-30 {
                cell_m2[c] = m2;
                cell_ok[c] = true;
                n_cells_used += 1;
                n_pairs_used += p1.cell_cnt[c];
            }
        }
    }

    // Pass 2: collect normalized u = |O_ab|^2 / m2_c for exact moments, histogram, and exact KS.
    let mut u_vals: Vec<f64> = (bulk_start..bulk_end)
        .into_par_iter()
        .map(|a| {
            let phi_a = phis[a];
            let mut local = Vec::new();
            for b in (a + 1)..bulk_end {
                let dphi = phis[b] - phi_a;
                if dphi > OFFDIAG_DPHI_MAX {
                    break;
                }
                if dphi < DEGEN_PHI_TOL {
                    continue;
                }
                let phi_bar = 0.5 * (phi_a + phis[b]);
                let e_bin = ((((phi_bar - phi_min) / phi_span) * (OFFDIAG_E_BINS as f64)).floor()
                    as usize)
                    .min(OFFDIAG_E_BINS - 1);
                let d_bin = ((dphi / dphi_w).floor() as usize).min(OFFDIAG_DPHI_BINS - 1);
                let cell = e_bin * OFFDIAG_DPHI_BINS + d_bin;
                if cell_ok[cell] {
                    local.push(o_eig.abs_sq(a, b) / cell_m2[cell]);
                }
            }
            local
        })
        .reduce(Vec::new, |mut a, mut b| {
            a.append(&mut b);
            a
        });

    assert_eq!(u_vals.len(), n_pairs_used);
    let (r4_off, r1_off, ks_exp, ks_chi2_1, offdiag_hist) = if n_pairs_used > 0 {
        let nf = n_pairs_used as f64;
        // Sort u_vals first so both moments and exact KS are 100% bit-deterministic (0.000e0).
        u_vals.par_sort_unstable_by(f64::total_cmp);
        let mut sum_u2 = 0.0f64;
        let mut sum_sqrt_u = 0.0f64;
        for &u in &u_vals {
            sum_u2 += u * u;
            sum_sqrt_u += u.sqrt();
        }
        let r4 = sum_u2 / nf;
        let mean_sqrt = sum_sqrt_u / nf;
        let r1 = if mean_sqrt > 1e-30 {
            1.0 / (mean_sqrt * mean_sqrt)
        } else {
            f64::NAN
        };

        // 50-bin PDF histogram on [0, 6.0], dx = 0.12.
        let du = OFFDIAG_HIST_U_MAX / (OFFDIAG_HIST_BINS as f64);
        let mut hist_counts = vec![0usize; OFFDIAG_HIST_BINS];
        for &u in &u_vals {
            if u >= 0.0 && u < OFFDIAG_HIST_U_MAX {
                let idx = ((u / du).floor() as usize).min(OFFDIAG_HIST_BINS - 1);
                hist_counts[idx] += 1;
            }
        }
        let hist: Vec<OffDiagHistBin> = (0..OFFDIAG_HIST_BINS)
            .map(|k| {
                let u_lo = (k as f64) * du;
                let u_hi = ((k + 1) as f64) * du;
                let u_mid = 0.5 * (u_lo + u_hi);
                let pdf_emp = (hist_counts[k] as f64) / (nf * du);
                let pdf_gue_exp = (-u_mid).exp();
                let pdf_goe_chi2 = (-0.5 * u_mid).exp() / (2.0 * PI * u_mid).sqrt();
                OffDiagHistBin {
                    bin_idx: k,
                    u_lo,
                    u_hi,
                    u_mid,
                    count: hist_counts[k],
                    pdf_emp,
                    pdf_gue_exp,
                    pdf_goe_chi2,
                }
            })
            .collect();

        // Exact KS statistics against Exp(1) and chi^2_1 (max is strictly associative).
        let (ks_e, ks_c) = u_vals
            .par_iter()
            .enumerate()
            .fold(
                || (0.0f64, 0.0f64),
                |(ke, kc), (i, &u)| {
                    let f_hi = ((i + 1) as f64) / nf;
                    let f_lo = (i as f64) / nf;
                    let cdf_exp = 1.0 - (-u).exp();
                    let cdf_chi2 = erf_f64((0.5 * u).sqrt());
                    let de = (f_hi - cdf_exp).abs().max((f_lo - cdf_exp).abs());
                    let dc = (f_hi - cdf_chi2).abs().max((f_lo - cdf_chi2).abs());
                    (ke.max(de), kc.max(dc))
                },
            )
            .reduce(|| (0.0, 0.0), |a, b| (a.0.max(b.0), a.1.max(b.1)));

        (r4, r1, ks_e, ks_c, hist)
    } else {
        (f64::NAN, f64::NAN, f64::NAN, f64::NAN, Vec::new())
    };

    // Un-rescaled narrow Thouless slice statistics.
    let (r4_thouless_unrescaled, r1_thouless_unrescaled) = if p1.th_unres_cnt >= 10 {
        let nf = p1.th_unres_cnt as f64;
        let m1 = p1.th_unres_sum1 / nf;
        let m2 = p1.th_unres_sum2 / nf;
        let m4 = p1.th_unres_sum4 / nf;
        let r4 = if m2 > 1e-30 { m4 / (m2 * m2) } else { f64::NAN };
        let r1 = if m1 > 1e-30 { m2 / (m1 * m1) } else { f64::NAN };
        (r4, r1)
    } else {
        (f64::NAN, f64::NAN)
    };

    // 3. Diagnostic 3: Sigma_ETH = sigma_diag_sq / sigma_off_th_sq + 10-block spectral jackknife.
    let sigma_off_th_sq_025 = if p1.th025_cnt > 0 {
        p1.th025_sum / (p1.th025_cnt as f64)
    } else {
        f64::NAN
    };
    let sigma_off_th_sq_015 = if p1.th015_cnt > 0 {
        p1.th015_sum / (p1.th015_cnt as f64)
    } else {
        f64::NAN
    };
    let sigma_off_th_sq_040 = if p1.th040_cnt > 0 {
        p1.th040_sum / (p1.th040_cnt as f64)
    } else {
        f64::NAN
    };

    let ratio_or_nan = |num: f64, den: f64| -> f64 {
        if den.is_finite() && den > 1e-30 {
            num / den
        } else {
            f64::NAN
        }
    };
    let sigma_eth_025 = ratio_or_nan(sigma_diag_sq, sigma_off_th_sq_025);
    let sigma_eth_025_unbiased = ratio_or_nan(sigma_diag_sq_unbiased, sigma_off_th_sq_025);
    let sigma_eth_015 = ratio_or_nan(sigma_diag_sq, sigma_off_th_sq_015);
    let sigma_eth_040 = ratio_or_nan(sigma_diag_sq, sigma_off_th_sq_040);

    // 10-block delete-1 spectral jackknife SE for Sigma_ETH at dphi_th = 0.025.
    let mut diag_block_cnt = [0usize; N_BLOCKS];
    let mut diag_block_sum = [0.0f64; N_BLOCKS];
    for (offset, &d) in delta_o.iter().enumerate() {
        let blk = block_of(bulk_start + offset);
        diag_block_cnt[blk] += 1;
        diag_block_sum[blk] += d * d;
    }
    let mut jack_vals = Vec::with_capacity(N_BLOCKS);
    for k in 0..N_BLOCKS {
        let d_cnt = k_bulk - diag_block_cnt[k];
        let o_cnt = p1.th025_cnt.saturating_sub(p1.th025_touch_cnt[k]);
        if d_cnt > 0 && o_cnt > 0 {
            let d_var = (sum_delta_sq - diag_block_sum[k]) / (d_cnt as f64);
            let o_var = (p1.th025_sum - p1.th025_touch_sum[k]) / (o_cnt as f64);
            if o_var > 1e-30 {
                jack_vals.push(d_var / o_var);
            }
        }
    }
    let sigma_eth_025_se_jack = if jack_vals.len() >= 2 {
        let m = jack_vals.len() as f64;
        let mean_j = jack_vals.iter().sum::<f64>() / m;
        let ss = jack_vals.iter().map(|&v| (v - mean_j).powi(2)).sum::<f64>();
        (((m - 1.0) / m) * ss).sqrt()
    } else {
        f64::NAN
    };

    EthObservableReport {
        obs_label: obs_label.to_string(),
        dim_gc: dim,
        bulk_start,
        bulk_end,
        k_bulk,
        parseval_sum_rule_err,
        degen_offdiag_pair_count: degen_off_pairs,
        degen_offdiag_pair_frac,
        sigma_diag_sq,
        sigma_diag_sq_unbiased,
        sigma_diag_raw_sq,
        max_diag_dev,
        m_diag_o,
        m_inf_o,
        n_cells_used,
        n_pairs_used,
        r4_off,
        r1_off,
        ks_exp,
        ks_chi2_1,
        r4_thouless_unrescaled,
        r1_thouless_unrescaled,
        n_pairs_thouless_unrescaled: p1.th_unres_cnt,
        sigma_off_th_sq_025,
        sigma_eth_025,
        sigma_eth_025_unbiased,
        sigma_eth_025_se_jack,
        n_pairs_th_025: p1.th025_cnt,
        sigma_off_th_sq_015,
        sigma_eth_015,
        n_pairs_th_015: p1.th015_cnt,
        sigma_off_th_sq_040,
        sigma_eth_040,
        n_pairs_th_040: p1.th040_cnt,
        offdiag_hist,
    }
}
