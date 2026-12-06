use std::collections::VecDeque;
use std::time::Instant;

use faer::{c64, Mat, Side};
use serde::Serialize;

use crate::core::crystal::{c3_planar_cut, C3Elem, C3Graph, Heis3Graph, HeisElem, P3Elem, P3Graph};
use crate::core::group::{GenId, WeightScheme};
use crate::core::linalg::{verify_evd_c64, verify_evd_f64};
use crate::core::stats::{bulk_slice_indices, compute_gap_ratio_stats, GapRatioStats};
use crate::part1_spectral::dirichlet::MIN_K_EV_FOR_LONG_RANGE;
use crate::part1_spectral::eigen_stats::{
    compute_eigenvector_stats_c64, compute_eigenvector_stats_f64, EigenVectorStats,
};
use crate::part1_spectral::long_range::{
    compute_long_range_stats, LongRangeStats, RkBenchmarkPoint,
};

/// Six prime-free composite Weyl weights (5^2, 5*7, 7^2, 5*11, 7*11, 7*13),
/// all coprime to m = 2^a * 3^b.
pub const WEYL_C: [u64; 6] = [25, 35, 49, 55, 77, 91];

/// 3D homogeneous aperiodic Weyl key on c3_m.
#[inline]
pub const fn w3d_c3(e: C3Elem, m: u32) -> u64 {
    let x = e.x as u64;
    let y = e.y as u64;
    let z = e.z as u64;
    let r = e.r as u64;
    let m64 = m as u64;
    (25 * x * x
        + 35 * y * y
        + 49 * z * z
        + 55 * x * y
        + 77 * y * z
        + 91 * z * x
        + 25 * x
        + 35 * y
        + 49 * z
        + 55 * r)
        % m64
}

/// 2D homogeneous aperiodic Weyl key on p3_m.
#[inline]
pub const fn w2d_p3(e: P3Elem, m: u32) -> u64 {
    let x = e.x as u64;
    let y = e.y as u64;
    let r = e.r as u64;
    let m64 = m as u64;
    (25 * x * x + 35 * y * y + 55 * x * y + 25 * x + 35 * y + 49 * r) % m64
}

/// 3D homogeneous aperiodic Weyl key on Heis_3(Z/mZ).
#[inline]
pub const fn w3d_heis(e: HeisElem, m: u32) -> u64 {
    let x = e.x as u64;
    let y = e.y as u64;
    let z = e.z as u64;
    let m64 = m as u64;
    (25 * x * x
        + 35 * y * y
        + 49 * z * z
        + 55 * x * y
        + 77 * y * z
        + 91 * z * x
        + 25 * x
        + 35 * y
        + 49 * z)
        % m64
}

/// Spatial geometry metadata for a vertex in an induced sparse graph.
#[derive(Clone, Copy, Debug)]
pub struct VertexCoord {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub r: u32,
    pub orig_id: usize,
}

/// Uniformity and percolation audit of an induced Weyl (or planar / uncut) graph.
#[derive(Clone, Debug, Serialize)]
pub struct CutUniformityAudit {
    pub group_label: String,
    pub cut_label: String,
    pub spatial_dim: usize,
    pub m: u32,
    pub n_total: usize,
    pub m_cut: usize,
    pub m_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub n_components: usize,
    pub mean_degree: f64,
    pub cell4_min_count: Option<usize>,
    pub cell4_max_count: Option<usize>,
    pub cell4_target_count: Option<f64>,
    pub cell4_min_frac_of_cell: Option<f64>,
    pub cell4_max_frac_of_cell: Option<f64>,
}

/// Compact deterministic sparse representation of an induced Hermitian graph (deg <= 6).
#[derive(Clone)]
pub struct InducedSparseGraph {
    pub group_label: String,
    pub cut_label: String,
    pub spatial_dim: usize,
    pub m: u32,
    pub scheme: WeightScheme,
    pub dim: usize,
    pub deg: Vec<u8>,
    pub adj_idx: Vec<[usize; 6]>,
    pub adj_w: Vec<[c64; 6]>,
    pub coords: Vec<VertexCoord>,
    pub audit: CutUniformityAudit,
}

impl InducedSparseGraph {
    /// Assemble dense complex Hermitian matrix.
    pub fn to_dense_c64(&self) -> Mat<c64> {
        let mut mat = Mat::<c64>::zeros(self.dim, self.dim);
        for u in 0..self.dim {
            let d = self.deg[u] as usize;
            for k in 0..d {
                mat[(u, self.adj_idx[u][k])] = self.adj_w[u][k];
            }
        }
        mat
    }

    /// Assemble dense real symmetric matrix.
    pub fn to_dense_f64(&self) -> Mat<f64> {
        assert_eq!(self.scheme, WeightScheme::Real);
        let mut mat = Mat::<f64>::zeros(self.dim, self.dim);
        for u in 0..self.dim {
            let d = self.deg[u] as usize;
            for k in 0..d {
                mat[(u, self.adj_idx[u][k])] = self.adj_w[u][k].re;
            }
        }
        mat
    }

    /// Verify strict Hermitian symmetry, zero self-loops, and connectivity.
    pub fn verify_hermitian_and_connected(&self) {
        assert!(self.dim > 0);
        for u in 0..self.dim {
            let d = self.deg[u] as usize;
            assert!(d <= 6);
            for k in 0..d {
                let v = self.adj_idx[u][k];
                let w = self.adj_w[u][k];
                assert_ne!(u, v, "Self-loop at u={u}");
                assert!(v < self.dim);
                let dv = self.deg[v] as usize;
                let mut found = false;
                for j in 0..dv {
                    if self.adj_idx[v][j] == u {
                        let w_rev = self.adj_w[v][j];
                        assert!(
                            (w_rev.re - w.re).abs() < 1e-15 && (w_rev.im + w.im).abs() < 1e-15,
                            "Non-Hermitian edge ({u}, {v})"
                        );
                        found = true;
                        break;
                    }
                }
                assert!(found, "Missing reverse edge ({v}, {u})");
            }
        }
        let mut vis = vec![false; self.dim];
        let mut q = VecDeque::new();
        vis[0] = true;
        q.push_back(0usize);
        let mut seen = 0usize;
        while let Some(u) = q.pop_front() {
            seen += 1;
            let d = self.deg[u] as usize;
            for k in 0..d {
                let v = self.adj_idx[u][k];
                if !vis[v] {
                    vis[v] = true;
                    q.push_back(v);
                }
            }
        }
        assert_eq!(seen, self.dim, "InducedSparseGraph is not connected");
    }
}

/// Extract the giant connected component of an arbitrary retained vertex mask on a 6-regular graph.
#[allow(clippy::too_many_arguments)]
pub fn extract_induced_gc(
    group_label: &str,
    cut_label: &str,
    spatial_dim: usize,
    m: u32,
    neighbors: &[[(usize, GenId); 6]],
    all_coords: &[VertexCoord],
    retained_mask: &[bool],
    scheme: WeightScheme,
    check_4x4x4: bool,
    sites_per_point: usize,
    target_retention: f64,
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
        gc_frac >= min_gc_frac,
        "{group_label} ({cut_label}): M_gc/M_cut = {gc_frac:.4} < {min_gc_frac:.4}"
    );

    let (c4_min, c4_max, c4_target, c4_min_f, c4_max_f) =
        if check_4x4x4 && spatial_dim == 3 && m >= 16 && m % 4 == 0 {
            let nb = (m / 4) as usize;
            let mut counts = vec![0usize; nb * nb * nb];
            for c in &coords {
                let bx = (c.x / 4) as usize;
                let by = (c.y / 4) as usize;
                let bz = (c.z / 4) as usize;
                counts[(bx * nb + by) * nb + bz] += 1;
            }
            let min_c = *counts.iter().min().unwrap();
            let max_c = *counts.iter().max().unwrap();
            let full_cell = (64 * sites_per_point) as f64;
            let target = full_cell * target_retention;
            (
                Some(min_c),
                Some(max_c),
                Some(target),
                Some((min_c as f64) / full_cell),
                Some((max_c as f64) / full_cell),
            )
        } else {
            (None, None, None, None, None)
        };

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
        cell4_min_count: c4_min,
        cell4_max_count: c4_max,
        cell4_target_count: c4_target,
        cell4_min_frac_of_cell: c4_min_f,
        cell4_max_frac_of_cell: c4_max_f,
    };

    let g = InducedSparseGraph {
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
    g.verify_hermitian_and_connected();
    g
}

/// Build Uncut 3D crystal c3_m (Control A, 100% occupancy).
pub fn build_c3_uncut(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let n = g.n();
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
    let mask = vec![true; n];
    extract_induced_gc(
        &format!("c3_{m}"),
        "uncut",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
        1.0,
        0.99,
    )
}

/// Build 3D homogeneous aperiodic Weyl cut on c3_m (f_R = 3/4, giant component R_gc).
pub fn build_c3_weyl(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let n = g.n();
    let m_cut = (3 * n) / 4;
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
    let ig = extract_induced_gc(
        &format!("c3_{m}"),
        "weyl_3d_f34",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        true,
        3,
        0.75,
        0.98,
    );
    if let (Some(fmin), Some(fmax)) = (
        ig.audit.cell4_min_frac_of_cell,
        ig.audit.cell4_max_frac_of_cell,
    ) {
        assert!(
            fmin >= 0.50 && fmax <= 0.95,
            "c3_{m} 4x4x4 uniformity violated: [{fmin:.4}, {fmax:.4}]"
        );
    }
    ig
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
    extract_induced_gc(
        &format!("c3_{m}"),
        &format!("weyl_3d_f{num}_{den}"),
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
        (num as f64) / (den as f64),
        0.80,
    )
}

/// Build 3D planar Folner half-cut on c3_m (Test D1 Knudsen control, f_R = 1/2).
pub fn build_c3_planar(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let cut = c3_planar_cut(&g);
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
    extract_induced_gc(
        &format!("c3_{m}"),
        "planar_f12",
        3,
        m,
        &g.neighbors,
        &coords,
        &cut.is_in_r,
        scheme,
        false,
        3,
        0.5,
        0.0,
    )
}

/// Build 2D homogeneous aperiodic Weyl cut on p3_m (Control B, f_R = 3/4, giant component R_gc).
pub fn build_p3_weyl(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = P3Graph::new(m);
    let n = g.n();
    let m_cut = (3 * n) / 4;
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
    extract_induced_gc(
        &format!("p3_{m}"),
        "weyl_2d_f34",
        2,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
        0.75,
        0.95,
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
    extract_induced_gc(
        &format!("p3_{m}"),
        &format!("weyl_2d_f{num}_{den}"),
        2,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
        (num as f64) / (den as f64),
        0.80,
    )
}

/// Build Uncut 2D crystal p3_m (100% occupancy).
pub fn build_p3_uncut(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = P3Graph::new(m);
    let n = g.n();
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
    let mask = vec![true; n];
    extract_induced_gc(
        &format!("p3_{m}"),
        "uncut",
        2,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
        1.0,
        0.99,
    )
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
    extract_induced_gc(
        &format!("Heis_3(Z/{m}Z)"),
        "uncut",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        1,
        1.0,
        0.99,
    )
}

/// Build 3D homogeneous aperiodic Weyl cut on Heis_3(Z/mZ) (f_R = 3/4, giant component R_gc).
pub fn build_heis_weyl(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = Heis3Graph::new(m);
    let n = g.n();
    let m_cut = (3 * n) / 4;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = g.vertices[u];
        (w3d_heis(e, m), e.idx(m))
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
            r: 0,
            orig_id: i,
        })
        .collect();
    extract_induced_gc(
        &format!("Heis_3(Z/{m}Z)"),
        "weyl_heis_f34",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        true,
        1,
        0.75,
        0.98,
    )
}

/// Exact 3x3 Bloch Hamiltonian H(k) of uncut c3_m at wavevector k = (kx, ky, kz).
pub fn bloch_matrix_c3(kx: f64, ky: f64, kz: f64, scheme: WeightScheme) -> Mat<c64> {
    let w2 = scheme.weight_c64(GenId::G2);
    let w3 = scheme.weight_c64(GenId::G3);
    let e_kx = c64::new(kx.cos(), kx.sin());
    let e_ky = c64::new(ky.cos(), ky.sin());
    let e_kz = c64::new(kz.cos(), kz.sin());

    let h01 = w2 + w3 * e_kx;
    let h12 = w2 + w3 * e_ky;
    let h20 = w2 + w3 * e_kz;

    let mut h = Mat::<c64>::zeros(3, 3);
    h[(0, 0)] = c64::new(2.0 * kx.cos(), 0.0);
    h[(1, 1)] = c64::new(2.0 * ky.cos(), 0.0);
    h[(2, 2)] = c64::new(2.0 * kz.cos(), 0.0);
    h[(0, 1)] = h01;
    h[(1, 0)] = h01.conj();
    h[(1, 2)] = h12;
    h[(2, 1)] = h12.conj();
    h[(2, 0)] = h20;
    h[(0, 2)] = h20.conj();
    h
}

/// Return sorted eigenvalues of the 3x3 Bloch Hamiltonian H(k) of uncut c3_m.
pub fn bloch_evals_c3(kx: f64, ky: f64, kz: f64, scheme: WeightScheme) -> [f64; 3] {
    let h = bloch_matrix_c3(kx, ky, kz, scheme);
    let evd = h
        .self_adjoint_eigen(Side::Lower)
        .expect("3x3 Bloch EVD failed");
    let mut vals = [
        evd.S().column_vector()[0].re,
        evd.S().column_vector()[1].re,
        evd.S().column_vector()[2].re,
    ];
    vals.sort_by(f64::total_cmp);
    vals
}

/// Stage 0 spectral + eigenvector certification record for H_RR_gc on a Weyl cut.
#[derive(Clone, Debug, Serialize)]
pub struct Stage0SpectralCert {
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub m: u32,
    pub dim_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub gap_stats: GapRatioStats,
    pub nonnull_gap_stats: GapRatioStats,
    pub long_range: Option<LongRangeStats>,
    pub eigen_stats: EigenVectorStats,
}

/// Run exact Conjecture 1 spectral + eigenvector diagnostics on an InducedSparseGraph (H_RR_gc),
/// returning `(cert, elapsed_seconds)`.
pub fn certify_stage0_spectral(
    graph: &InducedSparseGraph,
    condition: &str,
    rk_bench: &[RkBenchmarkPoint],
) -> (Stage0SpectralCert, f64) {
    let t0 = Instant::now();
    let (evd_recon_res, evd_ortho_err, evals_sorted, eigen_stats) = match graph.scheme {
        WeightScheme::Chiral => {
            let mat = graph.to_dense_c64();
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Stage 0 complex EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
            let (recon, ortho) = verify_evd_c64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);
            let mut sorted = evals_raw.clone();
            sorted.sort_by(f64::total_cmp);
            let eig = compute_eigenvector_stats_c64(&evals_raw, evd.U(), false, false, false);
            (recon, ortho, sorted, eig)
        }
        WeightScheme::Real => {
            let mat = graph.to_dense_f64();
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Stage 0 real EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
            let (recon, ortho) = verify_evd_f64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);
            let mut sorted = evals_raw.clone();
            sorted.sort_by(f64::total_cmp);
            let eig = compute_eigenvector_stats_f64(&evals_raw, evd.U(), false, false, false);
            (recon, ortho, sorted, eig)
        }
    };

    let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, false);
    let (nonnull_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, true);
    let (i_start, i_end) = bulk_slice_indices(evals_sorted.len());
    let k_ev = i_end - i_start + 1;
    let long_range = if k_ev >= MIN_K_EV_FOR_LONG_RANGE {
        Some(compute_long_range_stats(&evals_sorted, false, rk_bench))
    } else {
        None
    };

    (
        Stage0SpectralCert {
            group_label: graph.group_label.clone(),
            cut_label: graph.cut_label.clone(),
            condition: condition.to_string(),
            m: graph.m,
            dim_gc: graph.dim,
            gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
            evd_recon_res,
            evd_ortho_err,
            gap_stats,
            nonnull_gap_stats,
            long_range,
            eigen_stats,
        },
        t0.elapsed().as_secs_f64(),
    )
}
