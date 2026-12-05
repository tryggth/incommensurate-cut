use faer::c64;
use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};

use crate::conj2::weyl::{CutUniformityAudit, InducedSparseGraph, VertexCoord};
use crate::conj4::hodge::{HodgeEngine, SimplicialNerve};
use crate::round5::amenable::P3Graph;

/// Build Uncut 2D crystal p3_m (100% occupancy) without modifying prior modules.
pub fn build_p3_uncut(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = P3Graph::new(m);
    let n = g.n();
    let mut deg = vec![6u8; n];
    let mut adj_idx = vec![[0usize; 6]; n];
    let mut adj_w = vec![[c64::new(0.0, 0.0); 6]; n];
    let mut coords = Vec::with_capacity(n);
    for u in 0..n {
        let e = g.vertices[u];
        coords.push(VertexCoord {
            x: e.x,
            y: e.y,
            z: 0,
            r: e.r,
            orig_id: u,
        });
        for (k, &(v, gen)) in g.neighbors[u].iter().enumerate() {
            adj_idx[u][k] = v;
            adj_w[u][k] = scheme.weight_c64(gen);
        }
        deg[u] = 6;
    }
    let audit = CutUniformityAudit {
        group_label: format!("p3_{m}"),
        cut_label: "uncut".to_string(),
        spatial_dim: 2,
        m,
        n_total: n,
        m_cut: n,
        m_gc: n,
        gc_fraction_of_cut: 1.0,
        n_components: 1,
        mean_degree: 6.0,
        cell4_min_count: None,
        cell4_max_count: None,
        cell4_target_count: None,
        cell4_min_frac_of_cell: None,
        cell4_max_frac_of_cell: None,
    };
    let ig = InducedSparseGraph {
        group_label: format!("p3_{m}"),
        cut_label: "uncut".to_string(),
        spatial_dim: 2,
        m,
        scheme,
        dim: n,
        deg,
        adj_idx,
        adj_w,
        coords,
        audit,
    };
    ig.verify_hermitian_and_connected();
    ig
}

/// Convert an ordered triple [p, q, r] into sorted 2-simplex [a, b, c] and permutation sign (+1/-1).
pub fn orient_triangle(tri: [usize; 3]) -> ([usize; 3], f64) {
    let [mut x, mut y, mut z] = tri;
    let mut sign = 1.0f64;
    if x > y {
        std::mem::swap(&mut x, &mut y);
        sign = -sign;
    }
    if y > z {
        std::mem::swap(&mut y, &mut z);
        sign = -sign;
    }
    if x > y {
        std::mem::swap(&mut x, &mut y);
        sign = -sign;
    }
    assert!(x < y && y < z, "Degenerate triangle {tri:?}");
    ([x, y, z], sign)
}

/// Half-torus overlapping interval membership for 1D coordinate c in 0..m with L patches:
/// I_k = { (k * (m / L) + j) % m : j in 0..(m / 2) }.
fn build_1d_intervals(m: usize, l: usize) -> Vec<Vec<bool>> {
    assert_eq!(m % l, 0, "m={m} must be divisible by L={l}");
    assert_eq!(m % 2, 0, "m={m} must be even");
    let step = m / l;
    let half = m / 2;
    let mut intervals = vec![vec![false; m]; l];
    for k in 0..l {
        for j in 0..half {
            intervals[k][(k * step + j) % m] = true;
        }
    }
    intervals
}

/// 3D Leray torus cover (K = L^3 patches) with optional exact atomic blocks (when L = 4).
pub struct LerayCover3D {
    pub l: usize,
    pub patches: Vec<Vec<usize>>,
    /// Exact disjoint L^3 atomic blocks (populated when L = 4, where each patch is 2x2x2 blocks).
    pub atomic_blocks: Option<(Vec<Vec<usize>>, Vec<Vec<usize>>)>,
}

/// Build the 3D Leray half-torus cover on an `InducedSparseGraph` (c3_m or Heis_3(Z/mZ)).
pub fn build_leray_cover_3d(graph: &InducedSparseGraph, l: usize) -> LerayCover3D {
    assert_eq!(graph.spatial_dim, 3);
    let m = graph.m as usize;
    let intervals = build_1d_intervals(m, l);
    let k_tot = l * l * l;
    let mut patches = vec![Vec::new(); k_tot];

    for (u, c) in graph.coords.iter().enumerate() {
        let x = c.x as usize;
        let y = c.y as usize;
        let z = c.z as usize;
        for i in 0..l {
            if !intervals[i][x] {
                continue;
            }
            for j in 0..l {
                if !intervals[j][y] {
                    continue;
                }
                for k in 0..l {
                    if intervals[k][z] {
                        patches[(i * l + j) * l + k].push(u);
                    }
                }
            }
        }
    }

    let atomic_blocks = if l == 4 {
        let step = m / 4;
        let mut blocks = vec![Vec::new(); 64];
        for (u, c) in graph.coords.iter().enumerate() {
            let bx = (c.x as usize) / step;
            let by = (c.y as usize) / step;
            let bz = (c.z as usize) / step;
            blocks[(bx * 4 + by) * 4 + bz].push(u);
        }
        let mut patch_blocks = vec![Vec::with_capacity(8); 64];
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    let pid = (i * 4 + j) * 4 + k;
                    for dx in 0..2 {
                        for dy in 0..2 {
                            for dz in 0..2 {
                                let bid = (((i + dx) % 4) * 4 + ((j + dy) % 4)) * 4 + ((k + dz) % 4);
                                patch_blocks[pid].push(bid);
                            }
                        }
                    }
                }
            }
        }
        Some((blocks, patch_blocks))
    } else {
        None
    };

    LerayCover3D {
        l,
        patches,
        atomic_blocks,
    }
}

/// Build the 2D Leray half-torus cover (K = L^2 patches) on p3_m.
pub struct LerayCover2D {
    pub l: usize,
    pub patches: Vec<Vec<usize>>,
    pub atomic_blocks: Option<(Vec<Vec<usize>>, Vec<Vec<usize>>)>,
}

pub fn build_leray_cover_2d(graph: &InducedSparseGraph, l: usize) -> LerayCover2D {
    assert_eq!(graph.spatial_dim, 2);
    let m = graph.m as usize;
    let intervals = build_1d_intervals(m, l);
    let k_tot = l * l;
    let mut patches = vec![Vec::new(); k_tot];

    for (u, c) in graph.coords.iter().enumerate() {
        let x = c.x as usize;
        let y = c.y as usize;
        for i in 0..l {
            if !intervals[i][x] {
                continue;
            }
            for j in 0..l {
                if intervals[j][y] {
                    patches[i * l + j].push(u);
                }
            }
        }
    }

    let atomic_blocks = if l == 4 {
        let step = m / 4;
        let mut blocks = vec![Vec::new(); 16];
        for (u, c) in graph.coords.iter().enumerate() {
            let bx = (c.x as usize) / step;
            let by = (c.y as usize) / step;
            blocks[bx * 4 + by].push(u);
        }
        let mut patch_blocks = vec![Vec::with_capacity(4); 16];
        for i in 0..4 {
            for j in 0..4 {
                let pid = i * 4 + j;
                for dx in 0..2 {
                    for dy in 0..2 {
                        let bid = ((i + dx) % 4) * 4 + ((j + dy) % 4);
                        patch_blocks[pid].push(bid);
                    }
                }
            }
        }
        Some((blocks, patch_blocks))
    } else {
        None
    };

    LerayCover2D {
        l,
        patches,
        atomic_blocks,
    }
}

/// Construct a closed oriented 2-torus simplicial cycle Z in R^{N_2} for plane:
///   plane = 0 -> yz plane at fixed i0 (right-handed normal +x)
///   plane = 1 -> zx plane at fixed j0 (right-handed normal +y)
///   plane = 2 -> xy plane at fixed k0 (right-handed normal +z)
pub fn build_3d_torus_2cycle(
    engine: &HodgeEngine,
    l: usize,
    plane: usize,
    slice_idx: usize,
) -> Vec<f64> {
    let pid = |i: usize, j: usize, k: usize| -> usize { ((i % l) * l + (j % l)) * l + (k % l) };
    let mut z = vec![0.0f64; engine.nerve.s2.len()];
    for a in 0..l {
        for b in 0..l {
            let (v00, v10, v11, v01) = match plane {
                0 => (
                    pid(slice_idx, a, b),
                    pid(slice_idx, a + 1, b),
                    pid(slice_idx, a + 1, b + 1),
                    pid(slice_idx, a, b + 1),
                ),
                1 => (
                    pid(b, slice_idx, a),
                    pid(b, slice_idx, a + 1),
                    pid(b + 1, slice_idx, a + 1),
                    pid(b + 1, slice_idx, a),
                ),
                2 => (
                    pid(a, b, slice_idx),
                    pid(a + 1, b, slice_idx),
                    pid(a + 1, b + 1, slice_idx),
                    pid(a, b + 1, slice_idx),
                ),
                _ => panic!("Invalid plane index {plane}"),
            };
            for tri in [[v00, v10, v11], [v00, v11, v01]] {
                let (sorted, sign) = orient_triangle(tri);
                let idx = engine
                    .nerve
                    .index_of_2simplex(sorted)
                    .expect("Torus 2-cycle simplex missing from nerve");
                z[idx] += sign;
            }
        }
    }
    // Hard-assert exact closed 2-cycle: ||d_1^T * Z||_max == 0.0.
    let bdry = engine.apply_d1_transpose(&z);
    let bdry_max = bdry.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
    assert_eq!(
        bdry_max, 0.0,
        "3D torus 2-cycle (plane={plane}, slice={slice_idx}) not closed: max={bdry_max}"
    );
    z
}

/// Construct the closed oriented 2-torus fundamental 2-cycle Z_xy on 2D Leray cover (K = L^2).
pub fn build_2d_torus_2cycle(engine: &HodgeEngine, l: usize) -> Vec<f64> {
    let pid = |i: usize, j: usize| -> usize { (i % l) * l + (j % l) };
    let mut z = vec![0.0f64; engine.nerve.s2.len()];
    for i in 0..l {
        for j in 0..l {
            let v00 = pid(i, j);
            let v10 = pid(i + 1, j);
            let v11 = pid(i + 1, j + 1);
            let v01 = pid(i, j + 1);
            for tri in [[v00, v10, v11], [v00, v11, v01]] {
                let (sorted, sign) = orient_triangle(tri);
                let idx = engine
                    .nerve
                    .index_of_2simplex(sorted)
                    .expect("2D torus 2-cycle simplex missing from nerve");
                z[idx] += sign;
            }
        }
    }
    let bdry = engine.apply_d1_transpose(&z);
    let bdry_max = bdry.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
    assert_eq!(bdry_max, 0.0, "2D torus 2-cycle not closed: max={bdry_max}");
    z
}

/// Exact 4-fold Incommensurate algebraic cover (K = 8 half-cuts, sum_a P_a = 4 I) on PSL(2, F_q).
pub fn build_psl_4fold_inc_cover(graph: &PslGraph) -> Vec<Vec<usize>> {
    let n = graph.n();
    let q = graph.q as u64;
    assert_eq!(n % 2, 0);
    let half = n / 2;
    let mut patches = Vec::with_capacity(8);

    for j in 0..4 {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&u| {
            let x = graph.vertices[u];
            let a = x.a as u64;
            let b = x.b as u64;
            let c = x.c as u64;
            let d = x.d as u64;
            let key = match j {
                0 => 4 * a + 6 * b + 8 * c + 9 * d,
                1 => 9 * a + 4 * b + 6 * c + 8 * d,
                2 => 8 * a + 9 * b + 4 * c + 6 * d,
                3 => 6 * a + 8 * b + 9 * c + 4 * d + 12 * ((a * b + c * d) % q),
                _ => unreachable!(),
            };
            (key, x.idx(graph.q))
        });
        let mut r0 = order[..half].to_vec();
        let mut r1 = order[half..].to_vec();
        r0.sort_unstable();
        r1.sort_unstable();
        patches.push(r0);
        patches.push(r1);
    }
    verify_uniform_cover(n, &patches, 4);
    patches
}

/// Exact 4-fold Commensurate Borel cover (K = 8 shifted Borel coset half-cuts, sum_a P_a = 4 I).
pub fn build_psl_4fold_borel_cover(graph: &PslGraph) -> Vec<Vec<usize>> {
    let n = graph.n();
    let q = graph.q;
    let half = n / 2;
    let mod_c = q + 1;
    let half_c = mod_c / 2;
    let step = q / 4;
    let mut patches = Vec::with_capacity(8);

    for j in 0..4u32 {
        let shift = j * step;
        let mut r0 = Vec::with_capacity(half);
        let mut r1 = Vec::with_capacity(half);
        for u in 0..n {
            let rho = graph.vertices[u].rho(q);
            if (rho + shift) % mod_c < half_c {
                r0.push(u);
            } else {
                r1.push(u);
            }
        }
        assert_eq!(r0.len(), half, "Borel half-cut {j} size mismatch");
        assert_eq!(r1.len(), half, "Borel complement {j} size mismatch");
        patches.push(r0);
        patches.push(r1);
    }
    verify_uniform_cover(n, &patches, 4);
    patches
}

/// Hard-assert that sum_a P_a = k_fold * I_V pointwise on every vertex u in 0..n.
pub fn verify_uniform_cover(n: usize, patches: &[Vec<usize>], k_fold: usize) {
    let mut counts = vec![0usize; n];
    for p in patches {
        for &u in p {
            counts[u] += 1;
        }
    }
    for (u, &c) in counts.iter().enumerate() {
        assert_eq!(c, k_fold, "Uniform {k_fold}-fold cover violated at vertex {u}: got {c}");
    }
}

/// Dot product of two cochain/cycle vectors in canonical index order.
pub fn dot_f64(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut acc = 0.0f64;
    for i in 0..a.len() {
        acc += a[i] * b[i];
    }
    acc
}

/// Build the exact 3-vertex chiral triangle witness H_tri (H_{01} = H_{12} = H_{20} = +i)
/// and singleton patch projectors P_0, P_1, P_2 matching Lean `ChiralTriangleFlux.lean`.
pub fn chiral_triangle_adj() -> Vec<Vec<(usize, c64)>> {
    vec![
        vec![(1, c64::new(0.0, 1.0)), (2, c64::new(0.0, -1.0))],
        vec![(0, c64::new(0.0, -1.0)), (2, c64::new(0.0, 1.0))],
        vec![(0, c64::new(0.0, 1.0)), (1, c64::new(0.0, -1.0))],
    ]
}

/// Check exact Leray nerve helper (re-exported for convenience).
pub fn build_nerve_and_verify(n_verts: usize, patches: &[Vec<usize>]) -> SimplicialNerve {
    SimplicialNerve::from_patches(n_verts, patches)
}
