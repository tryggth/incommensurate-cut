use std::collections::VecDeque;
use std::f64::consts::PI;

use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::sparse::{SparseColMat, Triplet};
use faer::{c64, Accum, Mat, MatRef, Par, Side};
use rayon::prelude::*;
use serde::Serialize;

use crate::core::linalg::{symmetrize_hermitian_c64, verify_evd_c64, verify_evd_f64};
use crate::core::stats::{
    bulk_slice_indices, compute_gap_ratio_stats, jackknife_se_contiguous, jackknife_se_from_loo,
    non_straddling_loo_means, ols_linear_fit, JACKKNIFE_BLOCKS,
};
use crate::nt_carry::graphs::{
    add_hermitian_edge, canonicalize_and_verify_adj, compute_boundary_telemetry,
    connected_components_r, exp_l1_dist, GraphTelemetry, NtGraph,
};
use crate::nt_carry::parity::{gcd_usize, ArithSieve};
use crate::nt_carry::round2::{
    build_s3_4fold_cover, compute_core_long_range, extract_core_eigenvalues, CoreLongRangeReport,
};
use crate::nt_carry::sparse_schur::SPARSE_SCHUR_TOL;
use crate::nt_carry::u1024::{count_smooth_le, generate_smooth_exact};
use crate::part1_spectral::long_range::stencil_eta_sq;
use crate::part2_hydro::propagator::CAYLEY_TAU;
use crate::part3_eth::eth::{
    analyze_eth_observable, normalize_real_obs, project_real_diag_to_eig, EigenDecomposition,
    DEGEN_PHI_TOL, DIAG_WINDOW_W, THOULESS_DPHI_PRIMARY,
};
use crate::part4_cech_hodge::hodge::{HodgeEngine, SimplicialNerve};
use crate::part4_cech_hodge::spectral::weights_pv;
use crate::part4_cech_hodge::wilson::compute_cech_flux_direct_c64;

/// Fixed energy shift `E_0 = 1/2` and Cauchy PV width `eta = 1/8` (0 tuned parameters).
pub const COOPERON_E0: f64 = 0.5;
pub const COOPERON_ETA: f64 = 0.125;

/// Track 6B-2 test moduli spanning primes, composites, and smoothness regimes.
pub const TRACK6B2_MODULI: [usize; 15] =
    [3, 4, 5, 7, 8, 11, 12, 13, 24, 30, 47, 60, 97, 120, 199];

/// Canonical exact `Z[i]` Dirichlet characters and standard `+i` chiral baseline.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CharSpec {
    Principal(u32),
    Quadratic(u32),
    Quartic(u32, bool),
    ChiralStandardI,
}

impl CharSpec {
    pub fn modulus(self) -> u32 {
        match self {
            CharSpec::Principal(q) | CharSpec::Quadratic(q) | CharSpec::Quartic(q, _) => q,
            CharSpec::ChiralStandardI => 1,
        }
    }

    pub fn label(self) -> String {
        match self {
            CharSpec::Principal(1) => "chi_0^(1)".to_string(),
            CharSpec::Principal(q) => format!("chi_0^({q})"),
            CharSpec::Quadratic(q) => format!("chi_2^({q})"),
            CharSpec::Quartic(q, false) => format!("chi_4^({q})"),
            CharSpec::Quartic(q, true) => format!("chi_4bar^({q})"),
            CharSpec::ChiralStandardI => "chiral_i".to_string(),
        }
    }

    pub fn family_order(self) -> usize {
        match self {
            CharSpec::Principal(_) => 1,
            CharSpec::Quadratic(_) => 2,
            CharSpec::Quartic(_, _) => 4,
            CharSpec::ChiralStandardI => 4,
        }
    }

    pub fn is_real_at(self, t_height: f64) -> bool {
        t_height == 0.0 && matches!(self, CharSpec::Principal(_) | CharSpec::Quadratic(_))
    }

    /// Verify and return the exact primitive root `g` and discrete-log lookup table for `q ∈ {5, 13, 17}`.
    pub fn dlog_table(q: u32) -> (u32, Vec<usize>) {
        let g = match q {
            5 => 2u32,
            13 => 2u32,
            17 => 3u32,
            _ => panic!("Unsupported primitive-root prime modulus q={q}"),
        };
        let qu = q as usize;
        let mut table = vec![usize::MAX; qu];
        let mut cur = 1u32;
        for d in 0..(qu - 1) {
            assert_eq!(
                table[cur as usize], usize::MAX,
                "Generator g={g} is not primitive modulo q={q}"
            );
            table[cur as usize] = d;
            cur = (cur * g) % q;
        }
        assert_eq!(cur, 1, "Order mismatch for g={g} mod q={q}");
        for (a, &val) in table.iter().enumerate().skip(1) {
            assert_ne!(val, usize::MAX, "Missing residue {a} in dlog mod {q}");
        }
        (g, table)
    }

    /// Exact Gaussian-integer evaluation `(re, im) ∈ {(0,0), (±1,0), (0,±1)}` with zero floats.
    pub fn eval_zi(self, n: u32) -> (i8, i8) {
        match self {
            CharSpec::ChiralStandardI => (0, 1),
            CharSpec::Principal(1) => (1, 0),
            CharSpec::Principal(q) => {
                if n % q == 0 {
                    (0, 0)
                } else {
                    (1, 0)
                }
            }
            CharSpec::Quadratic(4) => match n % 4 {
                1 => (1, 0),
                3 => (-1, 0),
                _ => (0, 0),
            },
            CharSpec::Quadratic(q) => {
                let r = (n % q) as usize;
                if r == 0 {
                    return (0, 0);
                }
                let (_, dlog) = Self::dlog_table(q);
                if dlog[r] % 2 == 0 {
                    (1, 0)
                } else {
                    (-1, 0)
                }
            }
            CharSpec::Quartic(q, conj) => {
                let r = (n % q) as usize;
                if r == 0 {
                    return (0, 0);
                }
                let (_, dlog) = Self::dlog_table(q);
                let step = dlog[r] % 4;
                let base = match step {
                    0 => (1, 0),
                    1 => (0, 1),
                    2 => (-1, 0),
                    3 => (0, -1),
                    _ => unreachable!(),
                };
                if conj {
                    (base.0, -base.1)
                } else {
                    base
                }
            }
        }
    }

    /// Evaluate exact complex multiplicative hop weight `χ(p) * p^{-i t}`.
    pub fn eval_weight(self, p: u32, t_height: f64) -> c64 {
        let (re, im) = self.eval_zi(p);
        if re == 0 && im == 0 {
            return c64::new(0.0, 0.0);
        }
        let chi = c64::new(re as f64, im as f64);
        if t_height == 0.0 {
            chi
        } else {
            let phase = -t_height * (p as f64).ln();
            chi * c64::new(phase.cos(), phase.sin())
        }
    }
}

/// Prime-edge generator mode for character cut graphs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PrimesMode {
    EratosthenesSqrtN,
    FourPrimeS4,
}

impl PrimesMode {
    pub fn label(self) -> &'static str {
        match self {
            PrimesMode::EratosthenesSqrtN => "F_Eratosthenes_SqrtN",
            PrimesMode::FourPrimeS4 => "D3_FourPrime_S4",
        }
    }
}

/// Build an arithmetic cut graph (`V = R ⊔ E`, `M = m_interior`, `N = n_total`) with `+1`
/// order-successor wires and Dirichlet-weighted prime hops `w_p = χ(p) * p^{-i t}`.
pub fn build_character_cut_graph(
    m_interior: usize,
    n_total: usize,
    primes_mode: PrimesMode,
    char_spec: CharSpec,
    t_height: f64,
) -> NtGraph {
    assert!(m_interior >= 4 && n_total >= 2 * m_interior);

    match primes_mode {
        PrimesMode::EratosthenesSqrtN => {
            let sieve = ArithSieve::new(n_total);
            let mut p_max = (n_total as f64).sqrt().floor() as usize;
            while (p_max + 1) * (p_max + 1) <= n_total {
                p_max += 1;
            }
            while p_max * p_max > n_total {
                p_max -= 1;
            }
            let primes_u32: Vec<u32> = sieve
                .primes
                .iter()
                .copied()
                .filter(|&p| p <= p_max)
                .map(|p| p as u32)
                .collect();

            let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
            let mut mult_crossing_r = vec![false; m_interior];

            for n in 1..=n_total {
                let u = n - 1;
                if n < n_total {
                    add_hermitian_edge(&mut raw, u, n, c64::new(1.0, 0.0));
                }
                for &p_u32 in &primes_u32 {
                    let w = char_spec.eval_weight(p_u32, t_height);
                    if w.re.abs() <= 1e-15 && w.im.abs() <= 1e-15 {
                        continue;
                    }
                    let p = p_u32 as usize;
                    let pn = n * p;
                    if pn <= n_total {
                        let v = pn - 1;
                        add_hermitian_edge(&mut raw, u, v, w);
                        if u < m_interior && v >= m_interior {
                            mult_crossing_r[u] = true;
                        }
                    }
                }
            }

            let adj = canonicalize_and_verify_adj(raw);
            let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
                compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
            let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
            let x_m_bits = 64 - (m_interior as u64).leading_zeros();
            let cond = format!("{}_{}", primes_mode.label(), char_spec.label());

            NtGraph {
                condition: cond.clone(),
                primes: primes_u32.clone(),
                n_total,
                m_interior,
                adj,
                exps: Vec::new(),
                telemetry: GraphTelemetry {
                    condition: cond,
                    primes: primes_u32,
                    n_total,
                    m_interior,
                    x_m_bits,
                    x_m_ln: (m_interior as f64).ln(),
                    d_boundary_r,
                    d_mult_boundary_r,
                    d_boundary_e,
                    cut_edges,
                    num_components_r,
                    gcc_size_r: gcc_r.len(),
                    rho_comm_by_prime: Vec::new(),
                    mean_ord_l1_jump: 0.0,
                },
            }
        }
        PrimesMode::FourPrimeS4 => {
            let primes = [2u32, 3u32, 5u32, 7u32];
            let p_max = *primes.last().unwrap();
            let prefix = generate_smooth_exact(&primes, m_interior);
            let x_m = prefix[m_interior - 1].0;
            let x_m_bits = x_m.bit_len();
            let x_m_ln = x_m.approx_ln();

            let limit_pmax = x_m.checked_mul_u32(p_max).expect("p_max * x_M fits U1024");
            let c_pmax = count_smooth_le(&primes, limit_pmax);
            let eff_n_total = n_total.max(c_pmax);
            let smooth = generate_smooth_exact(&primes, eff_n_total);
            let max_val = smooth[eff_n_total - 1].0;

            let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); eff_n_total];
            let mut mult_crossing_r = vec![false; m_interior];

            for (u, (val, _)) in smooth.iter().enumerate() {
                for &p in &primes {
                    let w = char_spec.eval_weight(p, t_height);
                    if w.re.abs() <= 1e-15 && w.im.abs() <= 1e-15 {
                        continue;
                    }
                    if let Some(target) = val.checked_mul_u32(p) {
                        if target <= max_val {
                            let v = smooth
                                .binary_search_by_key(&target, |(x, _)| *x)
                                .expect("Missing smooth multiple");
                            add_hermitian_edge(&mut raw, u, v, w);
                            if u < m_interior && v >= m_interior {
                                mult_crossing_r[u] = true;
                            }
                        } else {
                            assert!(
                                u >= m_interior,
                                "Zero-amputation violated on D3 at u={u}, p={p}"
                            );
                        }
                    } else {
                        assert!(u >= m_interior, "U1024 overflow inside R_M on D3");
                    }
                }
            }

            let mut l1_sum = 0usize;
            let mut l1_count = 0usize;
            for k in 0..(eff_n_total - 1) {
                add_hermitian_edge(&mut raw, k, k + 1, c64::new(1.0, 0.0));
                if k + 1 < m_interior {
                    l1_sum += exp_l1_dist(&smooth[k].1, &smooth[k + 1].1);
                    l1_count += 1;
                }
            }

            let adj = canonicalize_and_verify_adj(raw);
            let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
                compute_boundary_telemetry(m_interior, eff_n_total, &adj, &mult_crossing_r);
            let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
            let exps: Vec<Vec<u32>> = smooth.into_iter().map(|(_, e)| e).collect();
            let cond = format!("{}_{}", primes_mode.label(), char_spec.label());

            NtGraph {
                condition: cond.clone(),
                primes: primes.to_vec(),
                n_total: eff_n_total,
                m_interior,
                adj,
                exps,
                telemetry: GraphTelemetry {
                    condition: cond,
                    primes: primes.to_vec(),
                    n_total: eff_n_total,
                    m_interior,
                    x_m_bits,
                    x_m_ln,
                    d_boundary_r,
                    d_mult_boundary_r,
                    d_boundary_e,
                    cut_edges,
                    num_components_r,
                    gcc_size_r: gcc_r.len(),
                    rho_comm_by_prime: Vec::new(),
                    mean_ord_l1_jump: if l1_count > 0 {
                        (l1_sum as f64) / (l1_count as f64)
                    } else {
                        0.0
                    },
                },
            }
        }
    }
}

/// Schur-folded progression-slice output `H_eff^{(S)}(E_0) = H_{SS} - H_{SC}(H_{CC} - E_0 I)^{-1}H_{CS}`.
pub struct SubsetSparseSchurResult {
    pub k_slice: usize,
    pub n_c: usize,
    pub h_ss_edge_count: usize,
    pub h_ss_add_edge_count: usize,
    pub h_ss_mult_edge_count: usize,
    pub h_ss_num_components: usize,
    pub h_ss_gcc_size: usize,
    pub h_eff: Mat<c64>,
    pub solver_rel_residual: f64,
    pub sigma_rel_asym_frob: f64,
}

/// General arbitrary-subset sparse-LU Schur folder (`S` vs `C = V \ S`).
pub fn compute_subset_sparse_schur(
    graph: &NtGraph,
    slice_nodes: &[usize],
    e0: f64,
    rhs_chunk: usize,
) -> SubsetSparseSchurResult {
    let chunk_size = rhs_chunk.max(1);
    let n_total = graph.n_total;
    let k_slice = slice_nodes.len();
    assert!(k_slice >= 2 && k_slice < n_total);

    let mut global_to_s = vec![usize::MAX; n_total];
    for (s_idx, &u) in slice_nodes.iter().enumerate() {
        assert!(u < n_total, "Slice vertex {u} >= {n_total}");
        assert_eq!(
            global_to_s[u], usize::MAX,
            "Duplicate slice vertex {u}"
        );
        global_to_s[u] = s_idx;
    }

    let mut c_nodes = Vec::with_capacity(n_total - k_slice);
    let mut global_to_c = vec![usize::MAX; n_total];
    for u in 0..n_total {
        if global_to_s[u] == usize::MAX {
            global_to_c[u] = c_nodes.len();
            c_nodes.push(u);
        }
    }
    let n_c = c_nodes.len();

    let mut h_eff = Mat::<c64>::zeros(k_slice, k_slice);
    let mut h_sc_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); k_slice];
    let mut h_ss_adj: Vec<Vec<usize>> = vec![Vec::new(); k_slice];
    let mut h_ss_edge_count = 0usize;
    let mut h_ss_add_edge_count = 0usize;
    let mut h_ss_mult_edge_count = 0usize;
    let mut rhs_frob_sq = 0.0f64;

    for (i_s, &u) in slice_nodes.iter().enumerate() {
        for &(v, w) in &graph.adj[u] {
            let j_s = global_to_s[v];
            if j_s != usize::MAX {
                h_eff[(i_s, j_s)] = w;
                h_ss_adj[i_s].push(j_s);
                if u < v {
                    h_ss_edge_count += 1;
                    if v == u + 1 {
                        h_ss_add_edge_count += 1;
                    } else {
                        h_ss_mult_edge_count += 1;
                    }
                }
            } else {
                let j_c = global_to_c[v];
                h_sc_rows[i_s].push((j_c, w));
                rhs_frob_sq += w.re * w.re + w.im * w.im;
            }
        }
    }
    let rhs_frob = rhs_frob_sq.sqrt().max(1.0);

    // Connected components of hard-cut H_{SS}.
    let mut visited = vec![false; k_slice];
    let mut h_ss_num_components = 0usize;
    let mut h_ss_gcc_size = 0usize;
    let mut q = VecDeque::new();
    for start in 0..k_slice {
        if visited[start] {
            continue;
        }
        h_ss_num_components += 1;
        let mut sz = 0usize;
        visited[start] = true;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            sz += 1;
            for &v in &h_ss_adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    q.push_back(v);
                }
            }
        }
        if sz > h_ss_gcc_size {
            h_ss_gcc_size = sz;
        }
    }
    drop(h_ss_adj);

    let mut h_cc_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_c];
    let mut triplets: Vec<Triplet<u32, u32, c64>> = Vec::new();
    for (i_c, &u) in c_nodes.iter().enumerate() {
        triplets.push(Triplet::new(i_c as u32, i_c as u32, c64::new(-e0, 0.0)));
        for &(v, w) in &graph.adj[u] {
            let j_c = global_to_c[v];
            if j_c != usize::MAX {
                h_cc_rows[i_c].push((j_c, w));
                triplets.push(Triplet::new(i_c as u32, j_c as u32, w));
            }
        }
    }

    let a_csc = SparseColMat::<u32, c64>::try_new_from_triplets(n_c, n_c, &triplets)
        .expect("Failed to assemble A_CC");
    drop(triplets);
    let lu = a_csc.sp_lu().expect("Sparse LU on H_CC - e0 I failed");
    drop(a_csc);

    let mut sigma_s = Mat::<c64>::zeros(k_slice, k_slice);
    let mut res_frob_sq_total = 0.0f64;

    let compute_chunk_residual = |x_chunk: &Mat<c64>, rhs_mat: &Mat<c64>, res_out: &mut Mat<c64>| -> f64 {
        let cols = x_chunk.ncols();
        let res_cols: Vec<(Vec<c64>, f64)> = (0..cols)
            .into_par_iter()
            .map(|c_loc| {
                let mut r_col = vec![c64::new(0.0, 0.0); n_c];
                let mut sq = 0.0f64;
                for i_c in 0..n_c {
                    let x_ii = x_chunk[(i_c, c_loc)];
                    let mut ax = c64::new(-e0 * x_ii.re, -e0 * x_ii.im);
                    for &(j_c, w) in &h_cc_rows[i_c] {
                        let x_jj = x_chunk[(j_c, c_loc)];
                        ax.re += w.re * x_jj.re - w.im * x_jj.im;
                        ax.im += w.re * x_jj.im + w.im * x_jj.re;
                    }
                    let b_val = rhs_mat[(i_c, c_loc)];
                    let diff = c64::new(b_val.re - ax.re, b_val.im - ax.im);
                    sq += diff.re * diff.re + diff.im * diff.im;
                    r_col[i_c] = diff;
                }
                (r_col, sq)
            })
            .collect();

        let mut chunk_sq = 0.0f64;
        for (c_loc, (r_col, sq)) in res_cols.into_iter().enumerate() {
            chunk_sq += sq;
            for (i_c, val) in r_col.into_iter().enumerate() {
                res_out[(i_c, c_loc)] = val;
            }
        }
        chunk_sq
    };

    for c0 in (0..k_slice).step_by(chunk_size) {
        let c1 = (c0 + chunk_size).min(k_slice);
        let cols = c1 - c0;

        let mut rhs_mat = Mat::<c64>::zeros(n_c, cols);
        let mut chunk_rhs_sq = 0.0f64;
        for (c_loc, row_sc) in h_sc_rows[c0..c1].iter().enumerate() {
            for &(j_c, w_sc) in row_sc {
                let w_cs = w_sc.conj();
                rhs_mat[(j_c, c_loc)] = w_cs;
                chunk_rhs_sq += w_cs.re * w_cs.re + w_cs.im * w_cs.im;
            }
        }
        let chunk_rhs_norm = chunk_rhs_sq.sqrt().max(1.0);

        let mut x_chunk = rhs_mat.clone();
        lu.solve_in_place(x_chunk.as_mut());

        let mut res_chunk = Mat::<c64>::zeros(n_c, cols);
        let mut chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_mat, &mut res_chunk);
        for _ in 0..3 {
            if chunk_res_sq.sqrt() / chunk_rhs_norm < 1e-15 {
                break;
            }
            lu.solve_in_place(res_chunk.as_mut());
            for c_loc in 0..cols {
                for i_c in 0..n_c {
                    x_chunk[(i_c, c_loc)] += res_chunk[(i_c, c_loc)];
                }
            }
            chunk_res_sq = compute_chunk_residual(&x_chunk, &rhs_mat, &mut res_chunk);
        }
        res_frob_sq_total += chunk_res_sq;
        drop(res_chunk);
        drop(rhs_mat);

        let sigma_cols: Vec<Vec<c64>> = (0..cols)
            .into_par_iter()
            .map(|c_loc| {
                let mut col = vec![c64::new(0.0, 0.0); k_slice];
                for (row_s, row_sc) in h_sc_rows.iter().enumerate() {
                    let mut acc = c64::new(0.0, 0.0);
                    for &(j_c, w_sc) in row_sc {
                        let xj = x_chunk[(j_c, c_loc)];
                        acc.re += w_sc.re * xj.re - w_sc.im * xj.im;
                        acc.im += w_sc.re * xj.im + w_sc.im * xj.re;
                    }
                    col[row_s] = acc;
                }
                col
            })
            .collect();

        for (c_loc, col) in sigma_cols.into_iter().enumerate() {
            for (row_s, val) in col.into_iter().enumerate() {
                sigma_s[(row_s, c0 + c_loc)] = val;
            }
        }
    }

    drop(lu);
    drop(h_cc_rows);

    let solver_rel_residual = res_frob_sq_total.sqrt() / rhs_frob;
    assert!(
        solver_rel_residual < SPARSE_SCHUR_TOL,
        "Subset sparse Schur residual {solver_rel_residual:.3e} >= {SPARSE_SCHUR_TOL:.3e}"
    );

    let mut sigma_frob_sq = 0.0f64;
    let mut asym_sq = 0.0f64;
    for i in 0..k_slice {
        let d = sigma_s[(i, i)];
        sigma_frob_sq += d.re * d.re + d.im * d.im;
        asym_sq += (2.0 * d.im) * (2.0 * d.im);
        for j in (i + 1)..k_slice {
            let a = sigma_s[(i, j)];
            let b = sigma_s[(j, i)];
            sigma_frob_sq += (a.re * a.re + a.im * a.im) + (b.re * b.re + b.im * b.im);
            let diff = a - b.conj();
            asym_sq += 2.0 * (diff.re * diff.re + diff.im * diff.im);
        }
    }
    let sigma_rel_asym_frob = asym_sq.sqrt() / sigma_frob_sq.sqrt().max(1.0);
    assert!(
        sigma_rel_asym_frob < SPARSE_SCHUR_TOL,
        "Subset Sigma_S asymmetry {sigma_rel_asym_frob:.3e} >= {SPARSE_SCHUR_TOL:.3e}"
    );

    for j in 0..k_slice {
        for i in 0..k_slice {
            h_eff[(i, j)] -= sigma_s[(i, j)];
        }
    }
    let _ = symmetrize_hermitian_c64(&mut h_eff);

    SubsetSparseSchurResult {
        k_slice,
        n_c,
        h_ss_edge_count,
        h_ss_add_edge_count,
        h_ss_mult_edge_count,
        h_ss_num_components,
        h_ss_gcc_size,
        h_eff,
        solver_rel_residual,
        sigma_rel_asym_frob,
    }
}

/// Sorted real or complex Hermitian EVD consuming `h_eff` cleanly to minimize peak RSS (`< 500 MB` at M=3072).
pub fn consume_and_sort_evd(h_eff: Mat<c64>, is_real: bool) -> EigenDecomposition {
    let dim = h_eff.nrows();
    assert_eq!(dim, h_eff.ncols());
    if is_real {
        let mut rmat = Mat::<f64>::zeros(dim, dim);
        let mut im_sq = 0.0f64;
        for j in 0..dim {
            for i in 0..dim {
                let z = h_eff[(i, j)];
                rmat[(i, j)] = z.re;
                im_sq += z.im * z.im;
            }
        }
        assert!(
            im_sq.sqrt() < 1e-11,
            "Expected real H_eff, got ||Im||_F = {:.3e}",
            im_sq.sqrt()
        );
        drop(h_eff);

        let evd = rmat
            .self_adjoint_eigen(Side::Lower)
            .expect("Real symmetric EVD failed");
        let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
        let (recon_res, ortho_err) = verify_evd_f64(rmat.as_ref(), evd.U(), &evals_raw);
        drop(rmat);
        assert!(
            recon_res < 1e-10 && ortho_err < 1e-10,
            "Real EVD failed verification: res={recon_res:.3e}, ortho={ortho_err:.3e}"
        );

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
        drop(evd);
        let phis: Vec<f64> = evals.iter().map(|&e| 2.0 * (CAYLEY_TAU * e).atan()).collect();
        EigenDecomposition::Real {
            dim,
            evals,
            phis,
            vecs,
            recon_res,
            ortho_err,
        }
    } else {
        let evd = h_eff
            .self_adjoint_eigen(Side::Lower)
            .expect("Complex Hermitian EVD failed");
        let s_col = evd.S().column_vector();
        let evals_raw: Vec<f64> = (0..dim).map(|i| s_col[i].re).collect();
        let (recon_res, ortho_err) = verify_evd_c64(h_eff.as_ref(), evd.U(), &evals_raw);
        drop(h_eff);
        assert!(
            recon_res < 1e-10 && ortho_err < 1e-10,
            "Complex EVD failed verification: res={recon_res:.3e}, ortho={ortho_err:.3e}"
        );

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
        drop(evd);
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
}

/// Exact `[15%, 85%]` active normalized IPR `<I_2> ± SE` matching `part1_spectral::eigen_stats`
/// without allocating the histogram/KS pool.
pub fn compute_i2_stats_from_evd(evd: &EigenDecomposition) -> (f64, f64) {
    let dim = evd.dim();
    let evals = evd.evals();
    let active_cols: Vec<usize> = (0..dim)
        .filter(|&c| evals[c].abs() >= 1e-10)
        .collect();
    let d_active = active_cols.len();
    assert!(d_active >= 4, "Need at least 4 active eigenstates, got {d_active}");

    let mut p_u = vec![0.0f64; dim];
    match evd {
        EigenDecomposition::Real { vecs, .. } => {
            for &col in &active_cols {
                for u in 0..dim {
                    let v = vecs[(u, col)];
                    p_u[u] += v * v;
                }
            }
        }
        EigenDecomposition::Complex { vecs, .. } => {
            for &col in &active_cols {
                for u in 0..dim {
                    let z = vecs[(u, col)];
                    p_u[u] += z.re * z.re + z.im * z.im;
                }
            }
        }
    }

    let p2_sum: f64 = p_u.iter().map(|&p| p * p).sum();
    let da_f = d_active as f64;
    let c2_norm = (da_f * (da_f + 1.0)) / p2_sum;
    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];

    let mut i2_vals = Vec::with_capacity(bulk_cols.len());
    match evd {
        EigenDecomposition::Real { vecs, .. } => {
            for &col in bulk_cols {
                let mut m4 = 0.0f64;
                for u in 0..dim {
                    let v = vecs[(u, col)];
                    let w = v * v;
                    m4 += w * w;
                }
                i2_vals.push(c2_norm * m4);
            }
        }
        EigenDecomposition::Complex { vecs, .. } => {
            for &col in bulk_cols {
                let mut m4 = 0.0f64;
                for u in 0..dim {
                    let z = vecs[(u, col)];
                    let w = z.re * z.re + z.im * z.im;
                    m4 += w * w;
                }
                i2_vals.push(c2_norm * m4);
            }
        }
    }

    let mean = i2_vals.iter().sum::<f64>() / (i2_vals.len() as f64);
    let se = if i2_vals.len() >= JACKKNIFE_BLOCKS {
        jackknife_se_contiguous(&i2_vals, JACKKNIFE_BLOCKS)
    } else {
        0.0
    };
    (mean, se)
}

/// Core `[25%, 75%]` spectral compressibility `W_theta(k_lag) ± SE`, returning `(None, None)`
/// safely on small slices (`k_core < k_lag + 12`).
pub fn compute_core_wk(sorted_evals: &[f64], k_lag: usize) -> (Option<f64>, Option<f64>) {
    let (_, _, _, k_core, core) = extract_core_eigenvalues(sorted_evals);
    if k_core < (3 * k_lag).max(k_lag + 15).max(30) {
        return (None, None);
    }
    let theta: Vec<f64> = core.iter().map(|&lam| 2.0 * lam.atan()).collect();
    let scale = ((k_lag * k_lag) as f64) / 10.0;
    let eta_sq = stencil_eta_sq(&theta, k_lag);
    let w_val = scale * (eta_sq.iter().sum::<f64>() / (eta_sq.len() as f64));
    let loo_means = non_straddling_loo_means(&eta_sq, k_core, 3 * k_lag);
    let loo_w: Vec<f64> = loo_means.iter().map(|&m| scale * m).collect();
    let se_k = jackknife_se_from_loo(&loo_w);
    (Some(w_val), Some(se_k))
}

/// Direct complex `c64` Cauchy PV Čech-Wilson flux evaluator without real-matrix short-circuit
/// (quarantined test helper verifying exact `||Phi||_2 < 1e-14` for real characters).
pub fn compute_cech_flux_direct_from_mat(
    mat: MatRef<'_, c64>,
    e0: f64,
    eta: f64,
    patches: &[Vec<usize>],
) -> (Vec<f64>, f64, f64, f64, f64) {
    let dim = mat.nrows();
    let evd = mat.self_adjoint_eigen(Side::Lower).expect("EVD failed");
    let s_col = evd.S().column_vector();
    let evals_raw: Vec<f64> = (0..dim).map(|i| s_col[i].re).collect();
    let (recon, ortho) = verify_evd_c64(mat, evd.U(), &evals_raw);
    assert!(recon < 1e-10 && ortho < 1e-10);

    let mut perm: Vec<usize> = (0..dim).collect();
    perm.sort_by(|&a, &b| evals_raw[a].total_cmp(&evals_raw[b]).then_with(|| a.cmp(&b)));
    let evals: Vec<f64> = perm.iter().map(|&k| evals_raw[k]).collect();
    let u_raw = evd.U();
    let mut vecs = Mat::<c64>::zeros(dim, dim);
    for (new_k, &old_k) in perm.iter().enumerate() {
        for i in 0..dim {
            vecs[(i, new_k)] = u_raw[(i, old_k)];
        }
    }
    let g_pv = reconstruct_pv_resolvent(&evals, vecs.as_ref(), e0, eta);
    let nerve = SimplicialNerve::from_patches(dim, patches);
    let engine = HodgeEngine::new(nerve);
    let phi = compute_cech_flux_direct_c64(&g_pv, patches, &engine.nerve.s2);
    let hv = engine.decompose(&phi);
    (
        phi,
        hv.report.phi_norm2,
        hv.report.bianchi_norm2,
        hv.report.f_exact,
        hv.report.f_coexact,
    )
}

/// Reconstruct Cauchy PV resolvent `G_eta(E_0) = U diag(a) U^H` without cloning `U`.
pub fn reconstruct_pv_resolvent(evals: &[f64], vecs: MatRef<'_, c64>, e0: f64, eta: f64) -> Mat<c64> {
    let n = evals.len();
    assert_eq!(vecs.nrows(), n);
    assert_eq!(vecs.ncols(), n);
    let weights = weights_pv(evals, e0, eta);
    let mut w_u = Mat::<c64>::zeros(n, n);
    for (k, &wk) in weights.iter().enumerate() {
        for i in 0..n {
            let u_ik = vecs[(i, k)];
            w_u[(i, k)] = c64::new(u_ik.re * wk, u_ik.im * wk);
        }
    }
    let mut g = Mat::<c64>::zeros(n, n);
    matmul(
        g.as_mut(),
        Accum::Replace,
        w_u.as_ref(),
        vecs.adjoint(),
        c64::new(1.0, 0.0),
        Par::rayon(0),
    );
    drop(w_u);
    let _ = symmetrize_hermitian_c64(&mut g);
    g
}

/// Evaluate Čech-Hodge `S3_4fold` directly from an already-verified EVD (reusing zero-cost real flatness).
pub fn eval_s3_4fold_cech_hodge_from_evd(
    evd: &EigenDecomposition,
    e0: f64,
    eta: f64,
) -> (f64, f64, f64, f64) {
    let dim = evd.dim();
    let patches = build_s3_4fold_cover(dim);
    match evd {
        EigenDecomposition::Real { .. } => (0.0, 0.0, 0.0, 0.0),
        EigenDecomposition::Complex { evals, vecs, .. } => {
            let g_pv = reconstruct_pv_resolvent(evals, vecs.as_ref(), e0, eta);
            let nerve = SimplicialNerve::from_patches(dim, &patches);
            let engine = HodgeEngine::new(nerve);
            let phi = compute_cech_flux_direct_c64(&g_pv, &patches, &engine.nerve.s2);
            drop(g_pv);
            let hv = engine.decompose(&phi);
            (
                hv.report.phi_norm2,
                hv.report.bianchi_norm2,
                hv.report.f_exact,
                hv.report.f_coexact,
            )
        }
    }
}

/// Rational Cayley `U_{1/2}^n` late-time Kubo transport metrics on `D3_FourPrime_S4` (`n = 6..=12`).
#[derive(Clone, Debug, Serialize)]
pub struct D3KuboReport {
    pub n_sources: usize,
    pub max_unitarity_drift: f64,
    pub msd_4d_n6: f64,
    pub msd_4d_n12: f64,
    pub msd_4d_slope_6_12: f64,
    pub d_kubo_4d_6_12: f64,
    pub r2_msd_4d_6_12: f64,
    pub msd_lnx_slope_6_12: f64,
    pub p_ret_scaled_mean_6_12: f64,
}

/// Evaluate rational Cayley `U_{1/2}^n` wavepacket diffusion (`n = 0..=12`, OLS slope over `6..=12`)
/// across 16 deterministic bulk sources using 4D exponent coords and `ln x` directly from an EVD.
pub fn compute_d3_cayley_kubo_from_evd(
    evd: &EigenDecomposition,
    exps_r: &[Vec<u32>],
) -> D3KuboReport {
    let dim = evd.dim();
    assert_eq!(exps_r.len(), dim);
    assert_eq!(exps_r[0].len(), 4);
    let evals = evd.evals();

    let u_eigs: Vec<c64> = evals
        .iter()
        .map(|&lam| {
            let num = c64::new(1.0, -0.5 * lam);
            let den = c64::new(1.0, 0.5 * lam);
            num / den
        })
        .collect();

    let ln_primes = [2.0f64.ln(), 3.0f64.ln(), 5.0f64.ln(), 7.0f64.ln()];
    let mut coords = Vec::with_capacity(dim);
    let mut lnx_vals = Vec::with_capacity(dim);
    for e in exps_r {
        coords.push([e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64]);
        let lnx = (e[0] as f64) * ln_primes[0]
            + (e[1] as f64) * ln_primes[1]
            + (e[2] as f64) * ln_primes[2]
            + (e[3] as f64) * ln_primes[3];
        lnx_vals.push(lnx);
    }

    let n_sources = 16usize;
    let step_src = (dim / 32).max(1);
    let sources: Vec<usize> = (0..n_sources)
        .map(|s| ((dim / 4) + s * step_src).min(dim - 1))
        .collect();

    let n_max = 12usize;
    let mut msd_4d_avg = vec![0.0f64; n_max + 1];
    let mut msd_lnx_avg = vec![0.0f64; n_max + 1];
    let mut pret_scaled_avg = vec![0.0f64; n_max + 1];
    let mut max_unitarity_drift = 0.0f64;

    let per_source: Vec<(Vec<f64>, Vec<f64>, Vec<f64>, f64)> = sources
        .par_iter()
        .map(|&u0| {
            let mut c = vec![c64::new(0.0, 0.0); dim];
            match evd {
                EigenDecomposition::Real { vecs, .. } => {
                    for j in 0..dim {
                        c[j] = c64::new(vecs[(u0, j)], 0.0);
                    }
                }
                EigenDecomposition::Complex { vecs, .. } => {
                    for j in 0..dim {
                        c[j] = vecs[(u0, j)].conj();
                    }
                }
            }

            let mut m4 = Vec::with_capacity(n_max + 1);
            let mut mlx = Vec::with_capacity(n_max + 1);
            let mut prs = Vec::with_capacity(n_max + 1);
            let mut max_drift = 0.0f64;

            for step in 0..=n_max {
                if step > 0 {
                    for j in 0..dim {
                        c[j] *= u_eigs[j];
                    }
                }
                let mut norm_sq = 0.0f64;
                let mut mean_4d = [0.0f64; 4];
                let mut m2_4d = [0.0f64; 4];
                let mut mean_lnx = 0.0f64;
                let mut m2_lnx = 0.0f64;
                let mut pret_u0 = 0.0f64;

                match evd {
                    EigenDecomposition::Real { vecs, .. } => {
                        for u in 0..dim {
                            let mut psi = c64::new(0.0, 0.0);
                            for j in 0..dim {
                                let v = vecs[(u, j)];
                                psi.re += v * c[j].re;
                                psi.im += v * c[j].im;
                            }
                            let p = psi.re * psi.re + psi.im * psi.im;
                            norm_sq += p;
                            if u == u0 {
                                pret_u0 = p;
                            }
                            let cu = coords[u];
                            for ax in 0..4 {
                                mean_4d[ax] += p * cu[ax];
                                m2_4d[ax] += p * cu[ax] * cu[ax];
                            }
                            let lx = lnx_vals[u];
                            mean_lnx += p * lx;
                            m2_lnx += p * lx * lx;
                        }
                    }
                    EigenDecomposition::Complex { vecs, .. } => {
                        for u in 0..dim {
                            let mut psi = c64::new(0.0, 0.0);
                            for j in 0..dim {
                                psi += vecs[(u, j)] * c[j];
                            }
                            let p = psi.re * psi.re + psi.im * psi.im;
                            norm_sq += p;
                            if u == u0 {
                                pret_u0 = p;
                            }
                            let cu = coords[u];
                            for ax in 0..4 {
                                mean_4d[ax] += p * cu[ax];
                                m2_4d[ax] += p * cu[ax] * cu[ax];
                            }
                            let lx = lnx_vals[u];
                            mean_lnx += p * lx;
                            m2_lnx += p * lx * lx;
                        }
                    }
                }
                let drift = (norm_sq.sqrt() - 1.0).abs();
                if drift > max_drift {
                    max_drift = drift;
                }
                let inv_p = 1.0 / norm_sq;
                let mut var4 = 0.0f64;
                for ax in 0..4 {
                    let mu = mean_4d[ax] * inv_p;
                    var4 += (m2_4d[ax] * inv_p - mu * mu).max(0.0);
                }
                let mu_lx = mean_lnx * inv_p;
                let var_lx = (m2_lnx * inv_p - mu_lx * mu_lx).max(0.0);

                m4.push(var4);
                mlx.push(var_lx);
                prs.push((dim as f64) * pret_u0);
            }
            (m4, mlx, prs, max_drift)
        })
        .collect();

    for (m4, mlx, prs, drift) in per_source {
        if drift > max_unitarity_drift {
            max_unitarity_drift = drift;
        }
        for s in 0..=n_max {
            msd_4d_avg[s] += m4[s] / (n_sources as f64);
            msd_lnx_avg[s] += mlx[s] / (n_sources as f64);
            pret_scaled_avg[s] += prs[s] / (n_sources as f64);
        }
    }
    assert!(
        max_unitarity_drift < 1e-11,
        "D3 Cayley unitarity drift {max_unitarity_drift:.3e} >= 1e-11"
    );

    let ns: Vec<f64> = (6..=12).map(|n| n as f64).collect();
    let ys_4d: Vec<f64> = (6..=12).map(|n| msd_4d_avg[n]).collect();
    let ys_lx: Vec<f64> = (6..=12).map(|n| msd_lnx_avg[n]).collect();
    let (msd_4d_slope_6_12, _, r2_msd_4d_6_12) = ols_linear_fit(&ns, &ys_4d);
    let (msd_lnx_slope_6_12, _, _) = ols_linear_fit(&ns, &ys_lx);
    let p_ret_scaled_mean_6_12 = (6..=12).map(|n| pret_scaled_avg[n]).sum::<f64>() / 7.0;

    D3KuboReport {
        n_sources,
        max_unitarity_drift,
        msd_4d_n6: msd_4d_avg[6],
        msd_4d_n12: msd_4d_avg[12],
        msd_4d_slope_6_12,
        d_kubo_4d_6_12: msd_4d_slope_6_12 / 8.0,
        r2_msd_4d_6_12,
        msd_lnx_slope_6_12,
        p_ret_scaled_mean_6_12,
    }
}

/// Track 6A-I full row summary for one `(primes_mode, M, char_spec)` run at `t = 0`.
#[derive(Clone, Debug, Serialize)]
pub struct Track6A1Row {
    pub primes_mode: String,
    pub m_interior: usize,
    pub n_total: usize,
    pub char_label: String,
    pub modulus: u32,
    pub family_order: usize,
    pub is_real_char: bool,
    pub d_boundary_r: usize,
    pub d_mult_boundary_r: usize,
    pub cut_edges: usize,
    pub num_components_r: usize,
    pub schur_rel_residual: f64,
    pub evd_rel_residual: f64,
    pub evd_ortho_err: f64,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub degen_frac_filtered: f64,
    pub degen_frac_raw: f64,
    pub mean_r: f64,
    pub se_r: f64,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
    pub w10_core: Option<f64>,
    pub w10_core_se: Option<f64>,
    pub slope_w_core: Option<f64>,
    pub slope_w_core_se: Option<f64>,
    pub i2_tilde_mean: f64,
    pub i2_tilde_se: f64,
    pub eth_r4_off: Option<f64>,
    pub eth_ks_exp: Option<f64>,
    pub eth_ks_chi2_1: Option<f64>,
    pub eth_sigma_025: Option<f64>,
    pub eth_sigma_025_se: Option<f64>,
    pub cech_phi_norm_2: f64,
    pub cech_d2_phi_norm_2: f64,
    pub cech_f_exact: f64,
    pub cech_f_coexact: f64,
    pub d3_kubo: Option<D3KuboReport>,
}

/// Evaluate all Track 6A-I / 6A-II single-character diagnostics on `H_eff(E_0)` from ONE EVD.
pub fn evaluate_single_character_run(
    primes_mode: PrimesMode,
    m_interior: usize,
    char_spec: CharSpec,
    t_height: f64,
    compute_d3_kubo: bool,
) -> (Track6A1Row, Vec<f64>) {
    let n_total = 2 * m_interior;
    let graph = build_character_cut_graph(m_interior, n_total, primes_mode, char_spec, t_height);
    let tel = graph.telemetry.clone();
    let exps_r = if compute_d3_kubo {
        Some(graph.exps[0..m_interior].to_vec())
    } else {
        None
    };

    let schur = crate::nt_carry::sparse_schur::compute_sparse_schur_with_chunk(
        &graph,
        COOPERON_E0,
        true,
        32,
    );
    drop(graph);

    let h_eff = schur.h_eff.expect("h_eff requested");
    let is_real = char_spec.is_real_at(t_height);
    let evd = consume_and_sort_evd(h_eff, is_real);
    let evals = evd.evals().to_vec();

    let (gap_filt, _) = compute_gap_ratio_stats(&evals, true);
    let (gap_raw, _) = compute_gap_ratio_stats(&evals, false);
    let core: CoreLongRangeReport = compute_core_long_range(&evals);
    let (i2_tilde_mean, i2_tilde_se) = compute_i2_stats_from_evd(&evd);

    let o_raw: Vec<f64> = (0..m_interior)
        .map(|u| {
            if u >= m_interior / 4 && u < (3 * m_interior) / 4 {
                1.0
            } else {
                0.0
            }
        })
        .collect();
    let o_norm = normalize_real_obs(&o_raw);
    let o_eig = project_real_diag_to_eig(&evd, &o_norm);
    let eth_rep = analyze_eth_observable("mid50_shell", &o_eig, evd.phis());
    drop(o_eig);

    let (cech_phi_norm_2, cech_d2_phi_norm_2, cech_f_exact, cech_f_coexact) =
        eval_s3_4fold_cech_hodge_from_evd(&evd, COOPERON_E0, COOPERON_ETA);

    let d3_kubo = exps_r
        .as_deref()
        .map(|er| compute_d3_cayley_kubo_from_evd(&evd, er));

    let fin = |v: f64| v.is_finite().then_some(v);
    let row = Track6A1Row {
        primes_mode: primes_mode.label().to_string(),
        m_interior,
        n_total: tel.n_total,
        char_label: char_spec.label(),
        modulus: char_spec.modulus(),
        family_order: char_spec.family_order(),
        is_real_char: is_real,
        d_boundary_r: tel.d_boundary_r,
        d_mult_boundary_r: tel.d_mult_boundary_r,
        cut_edges: tel.cut_edges,
        num_components_r: tel.num_components_r,
        schur_rel_residual: schur.solver_rel_residual,
        evd_rel_residual: evd.recon_res(),
        evd_ortho_err: evd.ortho_err(),
        d_active: gap_filt.d_active,
        null_kernel_count: gap_filt.null_kernel_count,
        degen_frac_filtered: gap_filt.degeneracy_fraction,
        degen_frac_raw: gap_raw.degeneracy_fraction,
        mean_r: gap_filt.mean_r,
        se_r: gap_filt.se_jack,
        z_goe: gap_filt.z_goe,
        z_gue: gap_filt.z_gue,
        w10_core: core.w10_theta_core,
        w10_core_se: core.w10_theta_core_se,
        slope_w_core: core.slope_w_core,
        slope_w_core_se: core.slope_w_core_se,
        i2_tilde_mean,
        i2_tilde_se,
        eth_r4_off: fin(eth_rep.r4_off),
        eth_ks_exp: fin(eth_rep.ks_exp),
        eth_ks_chi2_1: fin(eth_rep.ks_chi2_1),
        eth_sigma_025: fin(eth_rep.sigma_eth_025),
        eth_sigma_025_se: fin(eth_rep.sigma_eth_025_se_jack),
        cech_phi_norm_2,
        cech_d2_phi_norm_2,
        cech_f_exact,
        cech_f_coexact,
        d3_kubo,
    };

    (row, evals)
}

/// Evaluate exact Fourier `QR* (a = g^2) - NQR (a = g, g^3)` contrast on `q = 5` character array
/// ordered as `[k=0 (chi_0), k=1 (chi_4), k=2 (chi_2), k=3 (chi_4bar)]`.
#[inline]
pub fn mod5_qr_star_minus_nqr_contrast(o: [f64; 4]) -> f64 {
    (2.0 * o[2] - o[1] - o[3]) / 4.0
}

/// General cyclic `2m`-character `QR* - NQR` Fourier contrast (direct synthesis minus orthogonality),
/// verifying Theorem 3c `(mean_QR* - mean_NQR) = (2/(q-1)) * (O(chi_2) - mean_complex)`.
pub fn cyclic_qr_star_minus_nqr_direct(q: u32, obs_by_char: &[f64]) -> (f64, f64) {
    let phi_q = (q - 1) as usize;
    assert!(phi_q >= 4 && phi_q % 2 == 0);
    assert_eq!(obs_by_char.len(), phi_q);
    let m = phi_q / 2;

    let mut c_vals = vec![0.0f64; phi_q];
    for d in 0..phi_q {
        let mut acc = 0.0f64;
        for (k, &ok) in obs_by_char.iter().enumerate() {
            let angle = -2.0 * PI * ((k * d) as f64) / (phi_q as f64);
            acc += angle.cos() * ok;
        }
        c_vals[d] = acc / (phi_q as f64);
    }

    let mean_qr_star: f64 = (1..m).map(|j| c_vals[2 * j]).sum::<f64>() / ((m - 1) as f64);
    let mean_nqr: f64 = (0..m).map(|j| c_vals[2 * j + 1]).sum::<f64>() / (m as f64);
    let lhs = mean_qr_star - mean_nqr;

    let sum_complex: f64 = obs_by_char
        .iter()
        .enumerate()
        .filter(|&(k, _)| k != 0 && k != m)
        .map(|(_, &ok)| ok)
        .sum();
    let mean_complex = sum_complex / ((2 * m - 2) as f64);
    let rhs = (obs_by_char[m] - mean_complex) / (m as f64);
    (lhs, rhs)
}

/// Single progression slice report `H_eff^{(q, 1)}(0.5)` for Track 6B-1.
#[derive(Clone, Debug, Serialize)]
pub struct Track6B1SliceRow {
    pub subtrack: String,
    pub weight_scheme: String,
    pub q: usize,
    pub m_interior: usize,
    pub n_total: usize,
    pub k_slice: usize,
    pub h_ss_edge_count: usize,
    pub h_ss_add_edge_count: usize,
    pub h_ss_mult_edge_count: usize,
    pub h_ss_num_components: usize,
    pub h_ss_gcc_size: usize,
    pub schur_rel_residual: f64,
    pub evd_rel_residual: f64,
    pub evd_ortho_err: f64,
    pub d_active: usize,
    pub mean_r: f64,
    pub se_r: f64,
    pub i2_tilde_mean: f64,
    pub i2_tilde_se: f64,
    pub w5_core: Option<f64>,
    pub w5_core_se: Option<f64>,
    pub g_vel: f64,
    pub core_delta_mean: f64,
    pub core_rms_vel: f64,
}

/// Evaluate Track 6B-1 Schur-folded progression slice `H_eff^{(q, 1)}(0.5)` + flux velocity `g_vel`
/// (`dt = 1e-3`).
pub fn evaluate_progression_slice_6b1(
    subtrack: &str,
    char_spec: CharSpec,
    q: usize,
    m_interior: usize,
) -> Track6B1SliceRow {
    let n_total = 2 * m_interior;
    let slice_nodes: Vec<usize> = (0..m_interior)
        .filter(|&u| (u + 1) % q == 1 % q)
        .collect();
    let k_slice = slice_nodes.len();
    assert!(k_slice >= 8, "Slice too small: q={q}, M={m_interior}, K={k_slice}");

    let graph0 = build_character_cut_graph(
        m_interior,
        n_total,
        PrimesMode::EratosthenesSqrtN,
        char_spec,
        0.0,
    );
    let schur0 = compute_subset_sparse_schur(&graph0, &slice_nodes, COOPERON_E0, 32);
    drop(graph0);

    let evd = consume_and_sort_evd(schur0.h_eff, false);
    let evals0 = evd.evals().to_vec();
    let (gap_filt, _) = compute_gap_ratio_stats(&evals0, true);
    let (i2_tilde_mean, i2_tilde_se) = compute_i2_stats_from_evd(&evd);
    let (w5_core, w5_core_se) = compute_core_wk(&evals0, 5);
    let evd_rel_residual = evd.recon_res();
    let evd_ortho_err = evd.ortho_err();
    drop(evd);

    let dt = 1e-3;
    let graph_p = build_character_cut_graph(
        m_interior,
        n_total,
        PrimesMode::EratosthenesSqrtN,
        char_spec,
        dt,
    );
    let schur_p = compute_subset_sparse_schur(&graph_p, &slice_nodes, COOPERON_E0, 32);
    drop(graph_p);
    let mut evals_p = schur_p
        .h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("EVD +dt failed");
    drop(schur_p);
    evals_p.sort_by(f64::total_cmp);

    let graph_m = build_character_cut_graph(
        m_interior,
        n_total,
        PrimesMode::EratosthenesSqrtN,
        char_spec,
        -dt,
    );
    let schur_m = compute_subset_sparse_schur(&graph_m, &slice_nodes, COOPERON_E0, 32);
    drop(graph_m);
    let mut evals_m = schur_m
        .h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("EVD -dt failed");
    drop(schur_m);
    evals_m.sort_by(f64::total_cmp);

    let c_start = k_slice / 4;
    let c_end = ((3 * k_slice) / 4).max(c_start + 2).min(k_slice);
    let n_core = c_end - c_start;
    let core_delta_mean = (evals0[c_end - 1] - evals0[c_start]) / ((n_core - 1) as f64);
    let mut vel_sq_sum = 0.0f64;
    for n in c_start..c_end {
        let dv = (evals_p[n] - evals_m[n]) / (2.0 * dt);
        vel_sq_sum += dv * dv;
    }
    let core_rms_vel = (vel_sq_sum / (n_core as f64)).sqrt();
    let g_vel = if core_delta_mean > 1e-30 {
        core_rms_vel / core_delta_mean
    } else {
        0.0
    };

    Track6B1SliceRow {
        subtrack: subtrack.to_string(),
        weight_scheme: char_spec.label(),
        q,
        m_interior,
        n_total,
        k_slice,
        h_ss_edge_count: schur0.h_ss_edge_count,
        h_ss_add_edge_count: schur0.h_ss_add_edge_count,
        h_ss_mult_edge_count: schur0.h_ss_mult_edge_count,
        h_ss_num_components: schur0.h_ss_num_components,
        h_ss_gcc_size: schur0.h_ss_gcc_size,
        schur_rel_residual: schur0.solver_rel_residual,
        evd_rel_residual,
        evd_ortho_err,
        d_active: gap_filt.d_active,
        mean_r: gap_filt.mean_r,
        se_r: gap_filt.se_jack,
        i2_tilde_mean,
        i2_tilde_se,
        w5_core,
        w5_core_se,
        g_vel,
        core_delta_mean,
        core_rms_vel,
    }
}

/// Zero-allocation band ETH Fano & Thouless summary for ONE residue subset `S ⊆ 0..M`.
pub struct BandEthResidueStats {
    pub p_a: f64,
    pub sigma_diag_sq_raw: f64,
    pub f_eth: f64,
    pub sigma_off_th_sq_025_raw: f64,
    pub sigma_eth_025: f64,
    pub n_pairs_th_025: usize,
}

/// Evaluate progression ETH `(F_ETH, Sigma_ETH)` directly from sorted complex EVD `(vecs, phis)`
/// without forming full `M x M` projected matrices (`V_a` slice size `< 35 MB`).
pub fn evaluate_residue_band_eth_fast(
    vecs: MatRef<'_, c64>,
    phis: &[f64],
    subset: &[usize],
) -> BandEthResidueStats {
    let m = vecs.nrows();
    assert_eq!(phis.len(), m);
    let bulk_start = m / 4;
    let bulk_end = (3 * m) / 4;
    let k_bulk = bulk_end - bulk_start;
    assert!(k_bulk >= 20);

    let k_sub = subset.len();
    assert!(k_sub >= 1 && k_sub < m, "Invalid subset size {k_sub} for M={m}");
    let p_a = (k_sub as f64) / (m as f64);

    let diags: Vec<f64> = (0..m)
        .into_par_iter()
        .map(|j| {
            let mut acc = 0.0f64;
            for &u in subset {
                let z = vecs[(u, j)];
                acc += z.re * z.re + z.im * z.im;
            }
            acc
        })
        .collect();

    let mut sum_delta_sq = 0.0f64;
    for a in bulk_start..bulk_end {
        let lo = a.saturating_sub(DIAG_WINDOW_W);
        let hi = (a + DIAG_WINDOW_W).min(m - 1);
        let win_len = (hi - lo + 1) as f64;
        let o_bar = diags[lo..=hi].iter().sum::<f64>() / win_len;
        let d = diags[a] - o_bar;
        sum_delta_sq += d * d;
    }
    let sigma_diag_sq_raw = sum_delta_sq / (k_bulk as f64);
    let haar_var = (p_a * (1.0 - p_a)) / ((m + 1) as f64);
    let f_eth = sigma_diag_sq_raw / haar_var;

    // Pack k_bulk contiguous rows of length k_sub for cache-friendly inner products.
    let mut v_pack = vec![c64::new(0.0, 0.0); k_bulk * k_sub];
    for j_loc in 0..k_bulk {
        let j = bulk_start + j_loc;
        let row = &mut v_pack[j_loc * k_sub..(j_loc + 1) * k_sub];
        for (idx, &u) in subset.iter().enumerate() {
            row[idx] = vecs[(u, j)];
        }
    }

    let (th_cnt, th_sum) = (0..k_bulk)
        .into_par_iter()
        .map(|a_loc| {
            let a = bulk_start + a_loc;
            let phi_a = phis[a];
            let row_a = &v_pack[a_loc * k_sub..(a_loc + 1) * k_sub];
            let mut cnt = 0usize;
            let mut acc_sq = 0.0f64;
            for b_loc in (a_loc + 1)..k_bulk {
                let dphi = phis[bulk_start + b_loc] - phi_a;
                if dphi >= THOULESS_DPHI_PRIMARY {
                    break;
                }
                if dphi < DEGEN_PHI_TOL {
                    continue;
                }
                let row_b = &v_pack[b_loc * k_sub..(b_loc + 1) * k_sub];
                let mut re = 0.0f64;
                let mut im = 0.0f64;
                for idx in 0..k_sub {
                    let za = row_a[idx];
                    let zb = row_b[idx];
                    // conj(za) * zb
                    re += za.re * zb.re + za.im * zb.im;
                    im += za.re * zb.im - za.im * zb.re;
                }
                cnt += 1;
                acc_sq += re * re + im * im;
            }
            (cnt, acc_sq)
        })
        .reduce(|| (0usize, 0.0f64), |x, y| (x.0 + y.0, x.1 + y.1));

    let sigma_off_th_sq_025_raw = if th_cnt > 0 {
        th_sum / (th_cnt as f64)
    } else {
        0.0
    };
    let sigma_eth_025 = if sigma_off_th_sq_025_raw > 1e-30 {
        sigma_diag_sq_raw / sigma_off_th_sq_025_raw
    } else {
        0.0
    };

    BandEthResidueStats {
        p_a,
        sigma_diag_sq_raw,
        f_eth,
        sigma_off_th_sq_025_raw,
        sigma_eth_025,
        n_pairs_th_025: th_cnt,
    }
}

/// Track 6B-2 equidistribution and Fano-factor row for one `(M, weight_scheme, q)`.
#[derive(Clone, Debug, Serialize)]
pub struct Track6B2EquidistRow {
    pub weight_scheme: String,
    pub m_interior: usize,
    pub n_total: usize,
    pub q: usize,
    pub phi_q: usize,
    pub q_le_sqrt_2m: bool,
    pub f_eth_mean: f64,
    pub f_eth_se: f64,
    pub sigma_eth_mean: f64,
    pub sigma_eth_se: f64,
    pub f_eth_a1: f64,
    pub sigma_eth_a1: f64,
    pub f_eth_qm1: f64,
    pub f_eth_interior_mean: Option<f64>,
    pub r_fg_ldos: f64,
    pub ldos_all_mean: f64,
    pub ldos_all_var: f64,
    pub ldos_pm1_mean: f64,
    pub ldos_interior_mean: Option<f64>,
    pub pm1_excess_norm: Option<f64>,
}

/// Compute `Track6B2EquidistRow` across all 15 moduli using ONE `H_eff(0.5)` EVD.
pub fn evaluate_track6b2_for_model(char_spec: CharSpec, m_interior: usize) -> Vec<Track6B2EquidistRow> {
    let n_total = 2 * m_interior;
    let graph = build_character_cut_graph(
        m_interior,
        n_total,
        PrimesMode::EratosthenesSqrtN,
        char_spec,
        0.0,
    );
    let schur = crate::nt_carry::sparse_schur::compute_sparse_schur_with_chunk(
        &graph,
        COOPERON_E0,
        true,
        32,
    );
    drop(graph);

    let h_eff = schur.h_eff.expect("h_eff requested");
    let evd = consume_and_sort_evd(h_eff, false);
    let (evals, phis, vecs) = match &evd {
        EigenDecomposition::Complex {
            evals, phis, vecs, ..
        } => (evals, phis, vecs.as_ref()),
        EigenDecomposition::Real { .. } => unreachable!(),
    };

    // Exact Cauchy LDOS at E_0 = 0.5, eta = 0.125 for all u in 0..M.
    let eta2 = COOPERON_ETA * COOPERON_ETA;
    let ldos_weights: Vec<f64> = evals
        .iter()
        .map(|&lam| {
            let d = lam - COOPERON_E0;
            (COOPERON_ETA / PI) / (d * d + eta2)
        })
        .collect();
    let ldos: Vec<f64> = (0..m_interior)
        .into_par_iter()
        .map(|u| {
            let mut acc = 0.0f64;
            for j in 0..m_interior {
                let z = vecs[(u, j)];
                acc += (z.re * z.re + z.im * z.im) * ldos_weights[j];
            }
            acc
        })
        .collect();

    let ldos_all_mean = ldos.iter().sum::<f64>() / (m_interior as f64);
    let ldos_all_var = ldos
        .iter()
        .map(|&v| (v - ldos_all_mean).powi(2))
        .sum::<f64>()
        / ((m_interior - 1) as f64);
    let sqrt_2m = (n_total as f64).sqrt();

    let mut rows = Vec::with_capacity(TRACK6B2_MODULI.len());
    for &q in &TRACK6B2_MODULI {
        let mut by_res: Vec<Vec<usize>> = vec![Vec::new(); q];
        for u in 0..m_interior {
            by_res[(u + 1) % q].push(u);
        }
        let coprime_res: Vec<usize> = (1..q).filter(|&a| gcd_usize(a, q) == 1).collect();
        let phi_q = coprime_res.len();
        assert!(phi_q >= 2);

        let mut f_vals = Vec::with_capacity(phi_q);
        let mut s_vals = Vec::with_capacity(phi_q);
        let mut res_ldos_means = Vec::with_capacity(phi_q);
        let mut f_eth_a1 = 0.0f64;
        let mut sigma_eth_a1 = 0.0f64;
        let mut f_eth_qm1 = 0.0f64;
        let mut interior_f = Vec::new();
        let mut pm1_ldos = Vec::new();
        let mut interior_ldos = Vec::new();

        for &a in &coprime_res {
            let sub = &by_res[a];
            let stats = evaluate_residue_band_eth_fast(vecs, phis, sub);
            f_vals.push(stats.f_eth);
            s_vals.push(stats.sigma_eth_025);

            let mean_l = sub.iter().map(|&u| ldos[u]).sum::<f64>() / (sub.len() as f64);
            res_ldos_means.push(mean_l);

            if a == 1 {
                f_eth_a1 = stats.f_eth;
                sigma_eth_a1 = stats.sigma_eth_025;
                pm1_ldos.push(mean_l);
            } else if a == q - 1 {
                f_eth_qm1 = stats.f_eth;
                pm1_ldos.push(mean_l);
            } else {
                interior_f.push(stats.f_eth);
                interior_ldos.push(mean_l);
            }
        }

        let mean_and_se = |xs: &[f64]| -> (f64, f64) {
            let nf = xs.len() as f64;
            let mu = xs.iter().sum::<f64>() / nf;
            let var = xs.iter().map(|&x| (x - mu).powi(2)).sum::<f64>() / ((xs.len() - 1) as f64);
            (mu, (var / nf).sqrt())
        };
        let (f_eth_mean, f_eth_se) = mean_and_se(&f_vals);
        let (sigma_eth_mean, sigma_eth_se) = mean_and_se(&s_vals);

        let mu_res_ldos = res_ldos_means.iter().sum::<f64>() / (phi_q as f64);
        let var_res_ldos = res_ldos_means
            .iter()
            .map(|&v| (v - mu_res_ldos).powi(2))
            .sum::<f64>()
            / ((phi_q - 1) as f64);
        let null_var_ldos = ldos_all_var / ((m_interior as f64) / (q as f64));
        let r_fg_ldos = if null_var_ldos > 1e-30 {
            var_res_ldos / null_var_ldos
        } else {
            0.0
        };

        let ldos_pm1_mean = pm1_ldos.iter().sum::<f64>() / (pm1_ldos.len() as f64);
        let ldos_interior_mean = (!interior_ldos.is_empty())
            .then(|| interior_ldos.iter().sum::<f64>() / (interior_ldos.len() as f64));
        let f_eth_interior_mean = (!interior_f.is_empty())
            .then(|| interior_f.iter().sum::<f64>() / (interior_f.len() as f64));
        let pm1_excess_norm = ldos_interior_mean.map(|int_mu| {
            let sd = null_var_ldos.max(1e-30).sqrt();
            (ldos_pm1_mean - int_mu) / sd
        });

        rows.push(Track6B2EquidistRow {
            weight_scheme: char_spec.label(),
            m_interior,
            n_total,
            q,
            phi_q,
            q_le_sqrt_2m: (q as f64) <= sqrt_2m,
            f_eth_mean,
            f_eth_se,
            sigma_eth_mean,
            sigma_eth_se,
            f_eth_a1,
            sigma_eth_a1,
            f_eth_qm1,
            f_eth_interior_mean,
            r_fg_ldos,
            ldos_all_mean,
            ldos_all_var,
            ldos_pm1_mean,
            ldos_interior_mean,
            pm1_excess_norm,
        });
    }

    drop(evd);
    rows
}
