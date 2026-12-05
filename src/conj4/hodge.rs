use std::collections::{BTreeMap, BTreeSet, HashMap};

use faer::{Mat, Side};
use rayon::prelude::*;
use serde::Serialize;

/// Exact combinatorial Cech nerve N(R) up to dimension 4 (s4 included solely for exact b_3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SimplicialNerve {
    pub k_patches: usize,
    pub s0: Vec<usize>,
    pub s1: Vec<[usize; 2]>,
    pub s2: Vec<[usize; 3]>,
    pub s3: Vec<[usize; 4]>,
    pub s4: Vec<[usize; 5]>,
}

impl SimplicialNerve {
    /// Build the exact Cech nerve N(R) from K sorted vertex subsets over 0..n_verts.
    pub fn from_patches(n_verts: usize, patches: &[Vec<usize>]) -> Self {
        let k_patches = patches.len();
        let mut v_patches: Vec<Vec<usize>> = vec![Vec::new(); n_verts];
        let mut s0 = Vec::new();
        for (a, p) in patches.iter().enumerate() {
            if !p.is_empty() {
                s0.push(a);
                for &u in p {
                    assert!(u < n_verts, "Vertex {u} out of bounds {n_verts}");
                    v_patches[u].push(a);
                }
            }
        }
        // Deduplicate vertex patch-membership signatures before enumerating subsets.
        let mut unique_sigs: BTreeSet<Vec<usize>> = BTreeSet::new();
        for list in v_patches {
            if list.len() >= 2 {
                unique_sigs.insert(list);
            }
        }

        let mut set1: BTreeSet<[usize; 2]> = BTreeSet::new();
        let mut set2: BTreeSet<[usize; 3]> = BTreeSet::new();
        let mut set3: BTreeSet<[usize; 4]> = BTreeSet::new();
        let mut set4: BTreeSet<[usize; 5]> = BTreeSet::new();

        for sig in &unique_sigs {
            let m = sig.len();
            for i in 0..m {
                for j in (i + 1)..m {
                    set1.insert([sig[i], sig[j]]);
                    for k in (j + 1)..m {
                        set2.insert([sig[i], sig[j], sig[k]]);
                        for l in (k + 1)..m {
                            set3.insert([sig[i], sig[j], sig[k], sig[l]]);
                            for r in (l + 1)..m {
                                set4.insert([sig[i], sig[j], sig[k], sig[l], sig[r]]);
                            }
                        }
                    }
                }
            }
        }

        Self {
            k_patches,
            s0,
            s1: set1.into_iter().collect(),
            s2: set2.into_iter().collect(),
            s3: set3.into_iter().collect(),
            s4: set4.into_iter().collect(),
        }
    }

    /// Build the complete simplicial complex on K vertices up to dimension 4 (for Track 2 K_8 audit).
    pub fn complete(k_patches: usize) -> Self {
        let s0: Vec<usize> = (0..k_patches).collect();
        let mut s1 = Vec::new();
        let mut s2 = Vec::new();
        let mut s3 = Vec::new();
        let mut s4 = Vec::new();
        for a in 0..k_patches {
            for b in (a + 1)..k_patches {
                s1.push([a, b]);
                for c in (b + 1)..k_patches {
                    s2.push([a, b, c]);
                    for d in (c + 1)..k_patches {
                        s3.push([a, b, c, d]);
                        for e in (d + 1)..k_patches {
                            s4.push([a, b, c, d, e]);
                        }
                    }
                }
            }
        }
        Self {
            k_patches,
            s0,
            s1,
            s2,
            s3,
            s4,
        }
    }

    pub fn index_of_2simplex(&self, tri: [usize; 3]) -> Option<usize> {
        self.s2.binary_search(&tri).ok()
    }

    pub fn index_of_1simplex(&self, edge: [usize; 2]) -> Option<usize> {
        self.s1.binary_search(&edge).ok()
    }
}

/// Exact modular Gaussian elimination rank of a sparse integer coboundary matrix over F_p.
fn sparse_rank_mod(rows: &[Vec<(usize, i64)>], prime: i64) -> usize {
    let mut pivots: HashMap<usize, BTreeMap<usize, i64>> = HashMap::new();
    for row in rows {
        let mut cur: BTreeMap<usize, i64> = BTreeMap::new();
        for &(col, val) in row {
            let v = val.rem_euclid(prime);
            if v != 0 {
                cur.insert(col, v);
            }
        }
        while let Some((&c, &v)) = cur.iter().next() {
            if v == 0 {
                cur.remove(&c);
                continue;
            }
            if let Some(prow) = pivots.get(&c) {
                for (&pc, &pv) in prow {
                    let nv = (cur.get(&pc).copied().unwrap_or(0) - v * pv).rem_euclid(prime);
                    if nv != 0 {
                        cur.insert(pc, nv);
                    } else {
                        cur.remove(&pc);
                    }
                }
            } else {
                let inv = mod_pow(v, prime - 2, prime);
                let mut norm_row = BTreeMap::new();
                for (pc, pv) in cur {
                    let nv = (pv * inv).rem_euclid(prime);
                    if nv != 0 {
                        norm_row.insert(pc, nv);
                    }
                }
                pivots.insert(c, norm_row);
                break;
            }
        }
    }
    pivots.len()
}

fn mod_pow(mut base: i64, mut exp: i64, prime: i64) -> i64 {
    let mut acc = 1i64;
    base = base.rem_euclid(prime);
    while exp > 0 {
        if exp & 1 == 1 {
            acc = ((acc as i128 * base as i128) % (prime as i128)) as i64;
        }
        base = ((base as i128 * base as i128) % (prime as i128)) as i64;
        exp >>= 1;
    }
    acc
}

/// Exact coboundary operator & Eckmann combinatorial 2-Hodge spectral engine.
pub struct HodgeEngine {
    pub nerve: SimplicialNerve,
    pub d0_rows: Vec<[(usize, f64); 2]>,
    pub d1_rows: Vec<[(usize, f64); 3]>,
    pub d2_rows: Vec<[(usize, f64); 4]>,
    pub d3_rows: Vec<[(usize, f64); 5]>,
    pub betti: [usize; 4],
    pub rank_d0: usize,
    pub rank_d1: usize,
    pub rank_d2: usize,
    pub rank_d3: usize,
    pub delta2_spectral_gap: f64,
    pub ldown_lup_frob_err: f64,
    pub d1d0_max_err: f64,
    pub d2d1_max_err: f64,
    pub d3d2_max_err: f64,
    /// Orthonormal basis of im(d_1) (size N_2 x rank_d1).
    pub u_exact: Mat<f64>,
    /// Orthonormal basis of im(d_2^T) (size N_2 x rank_d2).
    pub u_coexact: Mat<f64>,
}

/// Complete verified orthogonal 2-Hodge decomposition of a 2-cochain Phi in R^{N_2}.
#[derive(Clone, Debug, Serialize)]
pub struct HodgeDecompositionReport {
    pub n0: usize,
    pub n1: usize,
    pub n2: usize,
    pub n3: usize,
    pub n4: usize,
    pub betti: [usize; 4],
    pub delta2_spectral_gap: f64,
    pub phi_norm2: f64,
    pub exact_norm2: f64,
    pub coexact_norm2: f64,
    pub harm_norm2: f64,
    pub f_exact: f64,
    pub f_coexact: f64,
    pub f_harm: f64,
    pub bianchi_norm2: f64,
    pub bianchi_rel: f64,
    pub div_norm2: f64,
    pub harm_div_err: f64,
    pub harm_curl_err: f64,
    pub pythag_err: f64,
    pub ldown_lup_frob_err: f64,
}

pub struct HodgeVectors {
    pub phi_exact: Vec<f64>,
    pub phi_coexact: Vec<f64>,
    pub phi_harm: Vec<f64>,
    pub report: HodgeDecompositionReport,
}

impl HodgeEngine {
    /// Construct and verify exact coboundaries, Betti numbers (b_0..b_3), and 2-Hodge projectors.
    pub fn new(nerve: SimplicialNerve) -> Self {
        let n0 = nerve.s0.len();
        let n1 = nerve.s1.len();
        let n2 = nerve.s2.len();
        let n3 = nerve.s3.len();
        let n4 = nerve.s4.len();

        let idx0: HashMap<usize, usize> = nerve
            .s0
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let idx1: HashMap<[usize; 2], usize> = nerve
            .s1
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let idx2: HashMap<[usize; 3], usize> = nerve
            .s2
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let idx3: HashMap<[usize; 4], usize> = nerve
            .s3
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();

        // Assemble exact coboundary matrices d_0, d_1, d_2, d_3 with entries in {-1, 0, +1}.
        let mut d0_rows = Vec::with_capacity(n1);
        for &[a, b] in &nerve.s1 {
            d0_rows.push([(idx0[&a], -1.0), (idx0[&b], 1.0)]);
        }

        let mut d1_rows = Vec::with_capacity(n2);
        for &[a, b, c] in &nerve.s2 {
            d1_rows.push([
                (idx1[&[b, c]], 1.0),
                (idx1[&[a, c]], -1.0),
                (idx1[&[a, b]], 1.0),
            ]);
        }

        let mut d2_rows = Vec::with_capacity(n3);
        for &[a, b, c, d] in &nerve.s3 {
            d2_rows.push([
                (idx2[&[b, c, d]], 1.0),
                (idx2[&[a, c, d]], -1.0),
                (idx2[&[a, b, d]], 1.0),
                (idx2[&[a, b, c]], -1.0),
            ]);
        }

        let mut d3_rows = Vec::with_capacity(n4);
        for &[a, b, c, d, e] in &nerve.s4 {
            d3_rows.push([
                (idx3[&[b, c, d, e]], 1.0),
                (idx3[&[a, c, d, e]], -1.0),
                (idx3[&[a, b, d, e]], 1.0),
                (idx3[&[a, b, c, e]], -1.0),
                (idx3[&[a, b, c, d]], 1.0),
            ]);
        }

        // Hard-assert exact cochain complex identities: ||d_1 d_0||_max == 0, ||d_2 d_1||_max == 0, ||d_3 d_2||_max == 0.
        let mut d1d0_max_err = 0.0f64;
        for row in &d1_rows {
            let mut acc: HashMap<usize, f64> = HashMap::new();
            for &(e_idx, w1) in row {
                for &(v_idx, w0) in &d0_rows[e_idx] {
                    *acc.entry(v_idx).or_insert(0.0) += w1 * w0;
                }
            }
            for &val in acc.values() {
                d1d0_max_err = d1d0_max_err.max(val.abs());
            }
        }
        assert_eq!(d1d0_max_err, 0.0, "d_1 * d_0 != 0 (max={d1d0_max_err})");

        let mut d2d1_max_err = 0.0f64;
        for row in &d2_rows {
            let mut acc: HashMap<usize, f64> = HashMap::new();
            for &(t_idx, w2) in row {
                for &(e_idx, w1) in &d1_rows[t_idx] {
                    *acc.entry(e_idx).or_insert(0.0) += w2 * w1;
                }
            }
            for &val in acc.values() {
                d2d1_max_err = d2d1_max_err.max(val.abs());
            }
        }
        assert_eq!(d2d1_max_err, 0.0, "d_2 * d_1 != 0 (max={d2d1_max_err})");

        let mut d3d2_max_err = 0.0f64;
        for row in &d3_rows {
            let mut acc: HashMap<usize, f64> = HashMap::new();
            for &(q_idx, w3) in row {
                for &(t_idx, w2) in &d2_rows[q_idx] {
                    *acc.entry(t_idx).or_insert(0.0) += w3 * w2;
                }
            }
            for &val in acc.values() {
                d3d2_max_err = d3d2_max_err.max(val.abs());
            }
        }
        assert_eq!(d3d2_max_err, 0.0, "d_3 * d_2 != 0 (max={d3d2_max_err})");

        // 1. Delta_0 = d_0^T d_0 (N_0 x N_0) -> exact b_0 & rank_d0.
        let mut delta0 = Mat::<f64>::zeros(n0, n0);
        for row in &d0_rows {
            for &(i, wi) in row {
                for &(j, wj) in row {
                    delta0[(i, j)] += wi * wj;
                }
            }
        }
        let evals0 = if n0 > 0 {
            delta0
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Delta_0 EVD failed")
        } else {
            Vec::new()
        };
        let b0 = evals0.iter().filter(|&&lam| lam.abs() < 1e-9).count();
        let rank_d0 = n0 - b0;

        // 2. Delta_1 = d_0 d_0^T + d_1^T d_1 (N_1 x N_1) -> exact b_1.
        let mut delta1 = Mat::<f64>::zeros(n1, n1);
        // d_0 d_0^T via column adjacency on 0-simplices
        let mut d0_cols: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n0];
        for (r, row) in d0_rows.iter().enumerate() {
            for &(c, w) in row {
                d0_cols[c].push((r, w));
            }
        }
        for col in &d0_cols {
            for &(i, wi) in col {
                for &(j, wj) in col {
                    delta1[(i, j)] += wi * wj;
                }
            }
        }
        for row in &d1_rows {
            for &(i, wi) in row {
                for &(j, wj) in row {
                    delta1[(i, j)] += wi * wj;
                }
            }
        }
        let evals1 = if n1 > 0 {
            delta1
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Delta_1 EVD failed")
        } else {
            Vec::new()
        };
        let b1 = evals1.iter().filter(|&&lam| lam.abs() < 1e-9).count();

        // 3. L_down = d_1 d_1^T (N_2 x N_2) and L_up = d_2^T d_2 (N_2 x N_2).
        let mut l_down = Mat::<f64>::zeros(n2, n2);
        let mut d1_cols: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n1];
        for (r, row) in d1_rows.iter().enumerate() {
            for &(c, w) in row {
                d1_cols[c].push((r, w));
            }
        }
        for col in &d1_cols {
            for &(i, wi) in col {
                for &(j, wj) in col {
                    l_down[(i, j)] += wi * wj;
                }
            }
        }

        let mut l_up = Mat::<f64>::zeros(n2, n2);
        for row in &d2_rows {
            for &(i, wi) in row {
                for &(j, wj) in row {
                    l_up[(i, j)] += wi * wj;
                }
            }
        }

        // Hard-assert ||L_down * L_up||_F < 1e-12 using exact sparse-dense product.
        let mut lup_rows_nz: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n2];
        for i in 0..n2 {
            for j in 0..n2 {
                let v = l_up[(i, j)];
                if v != 0.0 {
                    lup_rows_nz[i].push((j, v));
                }
            }
        }
        let mut ldown_rows_nz: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n2];
        for i in 0..n2 {
            for j in 0..n2 {
                let v = l_down[(i, j)];
                if v != 0.0 {
                    ldown_rows_nz[i].push((j, v));
                }
            }
        }
        let ldown_lup_sq: f64 = (0..n2)
            .into_par_iter()
            .map(|i| {
                let mut acc: HashMap<usize, f64> = HashMap::new();
                for &(k, v1) in &ldown_rows_nz[i] {
                    for &(j, v2) in &lup_rows_nz[k] {
                        *acc.entry(j).or_insert(0.0) += v1 * v2;
                    }
                }
                acc.values().map(|&v| v * v).sum::<f64>()
            })
            .sum();
        let ldown_lup_frob_err = ldown_lup_sq.sqrt();
        assert!(
            ldown_lup_frob_err < 1e-12,
            "||L_down * L_up||_F = {ldown_lup_frob_err:.3e} >= 1e-12"
        );

        // Eigendecompose L_down and L_up to obtain exact orthonormal active bases U_exact and U_coexact.
        let (u_exact, rank_d1, min_pos_down) = if n2 > 0 {
            let evd = l_down
                .self_adjoint_eigen(Side::Lower)
                .expect("L_down EVD failed");
            let s = evd.S().column_vector();
            let u = evd.U();
            let mut active_cols = Vec::new();
            let mut min_pos = f64::INFINITY;
            for j in 0..n2 {
                let lam = s[j];
                if lam > 1e-8 {
                    active_cols.push(j);
                    if lam < min_pos {
                        min_pos = lam;
                    }
                }
            }
            let r = active_cols.len();
            let mut u_act = Mat::<f64>::zeros(n2, r);
            for (k, &col_j) in active_cols.iter().enumerate() {
                for i in 0..n2 {
                    u_act[(i, k)] = u[(i, col_j)];
                }
            }
            (u_act, r, min_pos)
        } else {
            (Mat::<f64>::zeros(0, 0), 0, f64::INFINITY)
        };

        let (u_coexact, rank_d2, min_pos_up) = if n2 > 0 {
            let evd = l_up
                .self_adjoint_eigen(Side::Lower)
                .expect("L_up EVD failed");
            let s = evd.S().column_vector();
            let u = evd.U();
            let mut active_cols = Vec::new();
            let mut min_pos = f64::INFINITY;
            for j in 0..n2 {
                let lam = s[j];
                if lam > 1e-8 {
                    active_cols.push(j);
                    if lam < min_pos {
                        min_pos = lam;
                    }
                }
            }
            let r = active_cols.len();
            let mut u_act = Mat::<f64>::zeros(n2, r);
            for (k, &col_j) in active_cols.iter().enumerate() {
                for i in 0..n2 {
                    u_act[(i, k)] = u[(i, col_j)];
                }
            }
            (u_act, r, min_pos)
        } else {
            (Mat::<f64>::zeros(0, 0), 0, f64::INFINITY)
        };

        // Cross-check b_1 = n1 - rank_d0 - rank_d1 and b_2 = n2 - rank_d1 - rank_d2.
        assert_eq!(
            b1,
            n1 - rank_d0 - rank_d1,
            "b1 rank consistency mismatch: evd={b1}, formula={}",
            n1 - rank_d0 - rank_d1
        );
        let b2 = n2 - rank_d1 - rank_d2;
        let delta2_spectral_gap = min_pos_down.min(min_pos_up);

        // Compute exact rank_d3 (via dual-prime exact modular Gaussian elimination when N_4 > 0) for true b_3.
        let rank_d3 = if n4 == 0 {
            0
        } else {
            let sparse_d3: Vec<Vec<(usize, i64)>> = d3_rows
                .iter()
                .map(|row| row.iter().map(|&(c, w)| (c, w as i64)).collect())
                .collect();
            let r_p1 = sparse_rank_mod(&sparse_d3, 1_000_000_007);
            let r_p2 = sparse_rank_mod(&sparse_d3, 1_000_000_009);
            assert_eq!(r_p1, r_p2, "Dual-prime rank_d3 mismatch: {r_p1} vs {r_p2}");
            r_p1
        };
        let b3 = n3 - rank_d2 - rank_d3;

        Self {
            nerve,
            d0_rows,
            d1_rows,
            d2_rows,
            d3_rows,
            betti: [b0, b1, b2, b3],
            rank_d0,
            rank_d1,
            rank_d2,
            rank_d3,
            delta2_spectral_gap,
            ldown_lup_frob_err,
            d1d0_max_err,
            d2d1_max_err,
            d3d2_max_err,
            u_exact,
            u_coexact,
        }
    }

    /// Apply d_1^T : R^{N_2} -> R^{N_1} (combinatorial divergence of a 2-cochain).
    pub fn apply_d1_transpose(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.nerve.s2.len());
        let mut out = vec![0.0f64; self.nerve.s1.len()];
        for (t, row) in self.d1_rows.iter().enumerate() {
            let xt = x[t];
            if xt != 0.0 {
                for &(e_idx, w) in row {
                    out[e_idx] += w * xt;
                }
            }
        }
        out
    }

    /// Apply d_2 : R^{N_2} -> R^{N_3} (Cech-Bianchi coboundary curl of a 2-cochain).
    pub fn apply_d2(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.nerve.s2.len());
        let mut out = vec![0.0f64; self.nerve.s3.len()];
        for (q, row) in self.d2_rows.iter().enumerate() {
            let mut acc = 0.0f64;
            for &(t_idx, w) in row {
                acc += w * x[t_idx];
            }
            out[q] = acc;
        }
        out
    }

    /// Compute the verified orthogonal 2-Hodge decomposition Phi = Phi_exact + Phi_coexact + Phi_harm.
    pub fn decompose(&self, phi: &[f64]) -> HodgeVectors {
        let n2 = self.nerve.s2.len();
        assert_eq!(phi.len(), n2);

        // Helper to project onto orthonormal basis U (size n2 x r).
        let proj = |u_mat: &Mat<f64>, v: &[f64]| -> Vec<f64> {
            let r = u_mat.ncols();
            let mut coeffs = vec![0.0f64; r];
            for k in 0..r {
                let mut s = 0.0f64;
                for i in 0..n2 {
                    s += u_mat[(i, k)] * v[i];
                }
                coeffs[k] = s;
            }
            let mut out = vec![0.0f64; n2];
            for i in 0..n2 {
                let mut s = 0.0f64;
                for k in 0..r {
                    s += u_mat[(i, k)] * coeffs[k];
                }
                out[i] = s;
            }
            out
        };

        // Pass 1: orthogonal projection onto im(d_1) and im(d_2^T).
        let mut phi_exact = proj(&self.u_exact, phi);
        let mut phi_coexact = proj(&self.u_coexact, phi);
        let mut phi_harm = vec![0.0f64; n2];
        for i in 0..n2 {
            phi_harm[i] = phi[i] - phi_exact[i] - phi_coexact[i];
        }

        // Pass 2 (DGKS re-orthogonalization): removes O(eps * ||phi||) cancellation leakage
        // from phi_harm so ||d_1^T phi_harm|| and ||d_2 phi_harm|| scale with eps * ||phi_harm||.
        let corr_ex = proj(&self.u_exact, &phi_harm);
        let corr_co = proj(&self.u_coexact, &phi_harm);
        for i in 0..n2 {
            phi_exact[i] += corr_ex[i];
            phi_coexact[i] += corr_co[i];
            phi_harm[i] -= corr_ex[i] + corr_co[i];
        }

        let norm2_sq = |v: &[f64]| -> f64 { v.iter().map(|&x| x * x).sum() };
        let phi_sq = norm2_sq(phi);
        let ex_sq = norm2_sq(&phi_exact);
        let co_sq = norm2_sq(&phi_coexact);
        let ha_sq = norm2_sq(&phi_harm);

        let phi_norm2 = phi_sq.sqrt();
        let exact_norm2 = ex_sq.sqrt();
        let coexact_norm2 = co_sq.sqrt();
        let harm_norm2 = ha_sq.sqrt();

        let (f_exact, f_coexact, f_harm) = if phi_sq > 0.0 {
            (ex_sq / phi_sq, co_sq / phi_sq, ha_sq / phi_sq)
        } else {
            (0.0, 0.0, 0.0)
        };

        let d2_phi = self.apply_d2(phi);
        let bianchi_norm2 = norm2_sq(&d2_phi).sqrt();
        let bianchi_rel = if phi_norm2 > 0.0 {
            bianchi_norm2 / phi_norm2
        } else {
            0.0
        };

        let d1t_phi = self.apply_d1_transpose(phi);
        let div_norm2 = norm2_sq(&d1t_phi).sqrt();

        let d1t_harm = self.apply_d1_transpose(&phi_harm);
        let harm_div_err = norm2_sq(&d1t_harm).sqrt();
        let d2_harm = self.apply_d2(&phi_harm);
        let harm_curl_err = norm2_sq(&d2_harm).sqrt();
        let pythag_err = (phi_sq - (ex_sq + co_sq + ha_sq)).abs();

        // Mandatory exact Hodge assertions.
        assert!(
            harm_div_err <= 1e-11 * (phi_norm2 + 1e-15),
            "||d_1^T Phi_harm||_2 = {harm_div_err:.3e} > 1e-11 * ({phi_norm2:.3e} + 1e-15)"
        );
        assert!(
            harm_curl_err <= 1e-11 * (phi_norm2 + 1e-15),
            "||d_2 Phi_harm||_2 = {harm_curl_err:.3e} > 1e-11 * ({phi_norm2:.3e} + 1e-15)"
        );
        assert!(
            pythag_err <= 1e-11 * (phi_sq + 1e-15),
            "Pythagorean orthogonality err = {pythag_err:.3e} > 1e-11 * ({phi_sq:.3e} + 1e-15)"
        );

        let report = HodgeDecompositionReport {
            n0: self.nerve.s0.len(),
            n1: self.nerve.s1.len(),
            n2: self.nerve.s2.len(),
            n3: self.nerve.s3.len(),
            n4: self.nerve.s4.len(),
            betti: self.betti,
            delta2_spectral_gap: self.delta2_spectral_gap,
            phi_norm2,
            exact_norm2,
            coexact_norm2,
            harm_norm2,
            f_exact,
            f_coexact,
            f_harm,
            bianchi_norm2,
            bianchi_rel,
            div_norm2,
            harm_div_err,
            harm_curl_err,
            pythag_err,
            ldown_lup_frob_err: self.ldown_lup_frob_err,
        };

        HodgeVectors {
            phi_exact,
            phi_coexact,
            phi_harm,
            report,
        }
    }
}

/// Exact cache keyed by identical simplicial nerve topology so shared L=4 3D nerves
/// compute their 2816 x 2816 Hodge EVD only once after verifying exact nerve equality.
#[derive(Default)]
pub struct HodgeCache {
    engines: HashMap<SimplicialNerve, HodgeEngine>,
}

impl HodgeCache {
    pub fn new() -> Self {
        Self {
            engines: HashMap::new(),
        }
    }

    pub fn get_or_build(&mut self, nerve: SimplicialNerve) -> &HodgeEngine {
        self.engines
            .entry(nerve.clone())
            .or_insert_with(|| HodgeEngine::new(nerve))
    }
}
