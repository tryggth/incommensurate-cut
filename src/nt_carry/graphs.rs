use std::collections::VecDeque;

use faer::c64;
use serde::Serialize;

use crate::nt_carry::u1024::{count_smooth_le, generate_smooth_exact, U1024};

/// Exact structural telemetry for one NT-carry cut graph (timing-free).
#[derive(Clone, Debug, Serialize)]
pub struct GraphTelemetry {
    pub condition: String,
    pub primes: Vec<u32>,
    pub n_total: usize,
    pub m_interior: usize,
    pub x_m_bits: u32,
    pub x_m_ln: f64,
    pub d_boundary_r: usize,
    pub d_mult_boundary_r: usize,
    pub d_boundary_e: usize,
    pub cut_edges: usize,
    pub num_components_r: usize,
    pub gcc_size_r: usize,
    pub rho_comm_by_prime: Vec<(u32, f64)>,
    pub mean_ord_l1_jump: f64,
}

/// Deterministic Hermitian `Z[i]` graph with partition `R = 0..m_interior`, `E = m_interior..n_total`.
#[derive(Clone, Debug)]
pub struct NtGraph {
    pub condition: String,
    pub primes: Vec<u32>,
    pub n_total: usize,
    pub m_interior: usize,
    pub adj: Vec<Vec<(usize, c64)>>,
    pub exps: Vec<Vec<u32>>,
    pub telemetry: GraphTelemetry,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SmoothOrdMode {
    None,
    FiberDropLast,
    GlobalArchimedean,
}

#[inline]
pub(crate) fn add_hermitian_edge(raw: &mut [Vec<(usize, c64)>], u: usize, v: usize, w_uv: c64) {
    assert_ne!(u, v, "Self-loops are forbidden (u={u})");
    raw[u].push((v, w_uv));
    raw[v].push((u, w_uv.conj()));
}

/// Sort each vertex's adjacency list by target index and combine parallel edges cleanly.
pub(crate) fn canonicalize_and_verify_adj(raw: Vec<Vec<(usize, c64)>>) -> Vec<Vec<(usize, c64)>> {
    let n = raw.len();
    let mut adj: Vec<Vec<(usize, c64)>> = Vec::with_capacity(n);
    for mut list in raw {
        list.sort_unstable_by_key(|&(v, _)| v);
        let mut merged: Vec<(usize, c64)> = Vec::with_capacity(list.len());
        for (v, w) in list {
            if let Some(last) = merged.last_mut() {
                if last.0 == v {
                    last.1 += w;
                    continue;
                }
            }
            merged.push((v, w));
        }
        merged.retain(|&(_, w)| w.re.abs() > 1e-15 || w.im.abs() > 1e-15);
        adj.push(merged);
    }

    // Verify strict Hermiticity and zero self-loops.
    for u in 0..n {
        for &(v, w) in &adj[u] {
            assert_ne!(u, v, "Self-loop detected at {u}");
            let rev = adj[v]
                .binary_search_by_key(&u, |&(k, _)| k)
                .ok()
                .map(|pos| adj[v][pos].1);
            let w_ji = rev.unwrap_or(c64::new(0.0, 0.0));
            let err = ((w - w_ji.conj()).re.powi(2) + (w - w_ji.conj()).im.powi(2)).sqrt();
            assert!(
                err < 1e-13,
                "Hermiticity violation at ({u}, {v}): w={w:?}, w_ji={w_ji:?}"
            );
        }
    }
    adj
}

/// Extract connected components of the induced interior subgraph on `R = 0..m_interior`.
pub fn connected_components_r(m_interior: usize, adj: &[Vec<(usize, c64)>]) -> (usize, Vec<usize>) {
    let mut visited = vec![false; m_interior];
    let mut num_comp = 0usize;
    let mut best_comp: Vec<usize> = Vec::new();
    let mut q = VecDeque::new();

    for start in 0..m_interior {
        if visited[start] {
            continue;
        }
        num_comp += 1;
        let mut comp = Vec::new();
        visited[start] = true;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for &(v, _) in &adj[u] {
                if v < m_interior && !visited[v] {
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
    (num_comp, best_comp)
}

pub(crate) fn compute_boundary_telemetry(
    m_interior: usize,
    n_total: usize,
    adj: &[Vec<(usize, c64)>],
    mult_crossing_r: &[bool],
) -> (usize, usize, usize, usize) {
    let mut d_boundary_r = 0usize;
    let mut d_mult_boundary_r = 0usize;
    let mut cut_edges = 0usize;
    let mut in_bdry_e = vec![false; n_total - m_interior];

    for u in 0..m_interior {
        if mult_crossing_r[u] {
            d_mult_boundary_r += 1;
        }
        let mut crosses = false;
        for &(v, _) in &adj[u] {
            if v >= m_interior {
                crosses = true;
                cut_edges += 1;
                in_bdry_e[v - m_interior] = true;
            }
        }
        if crosses {
            d_boundary_r += 1;
        }
    }
    let d_boundary_e = in_bdry_e.iter().filter(|&&b| b).count();
    (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges)
}

#[inline]
pub(crate) fn exp_l1_dist(a: &[u32], b: &[u32]) -> usize {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| x.abs_diff(y) as usize)
        .sum()
}

/// Find exact interior size `M` where multiplicative boundary rank `|dR_M|` equals `target_dr`
/// for any prime tuple `primes` (ordered so `p_max = *primes.last().unwrap()`).
pub fn find_m_for_target_boundary(primes: &[u32], target_dr: usize) -> usize {
    assert!(primes.len() >= 2 && target_dr >= 1);
    let drop_max = &primes[..primes.len() - 1];
    let sub = generate_smooth_exact(drop_max, target_dr);
    let x_cut = sub[target_dr - 1].0;
    count_smooth_le(primes, x_cut)
}

/// Build an S-smooth carry-scrambling / ablation graph (`A`, `C`, `D1`, `D2`, `D3`) obeying the
/// Zero-Amputation Exterior Bath Rule (`N = max(2*M, count_le(p_max * x_M))`).
pub fn build_smooth_graph(
    cond_name: &str,
    primes: &[u32],
    m_interior: usize,
    ord_mode: SmoothOrdMode,
) -> NtGraph {
    build_smooth_graph_with_mult_weight(
        cond_name,
        primes,
        m_interior,
        ord_mode,
        c64::new(0.0, 1.0),
    )
}

/// Configurable-multiplicative-weight variant of [`build_smooth_graph`] (e.g., real `+1` vs chiral `+i`).
pub fn build_smooth_graph_with_mult_weight(
    cond_name: &str,
    primes: &[u32],
    m_interior: usize,
    ord_mode: SmoothOrdMode,
    mult_weight: c64,
) -> NtGraph {
    assert!(!primes.is_empty() && m_interior >= 4);
    let p_max = *primes.last().expect("primes non-empty");
    let prefix = generate_smooth_exact(primes, m_interior);
    let x_m = prefix[m_interior - 1].0;
    let x_m_bits = x_m.bit_len();
    let x_m_ln = x_m.approx_ln();

    let limit_pmax = x_m
        .checked_mul_u32(p_max)
        .expect("p_max * x_M overflows U1024");
    let c_pmax = count_smooth_le(primes, limit_pmax);
    let n_total = (2 * m_interior).max(c_pmax);

    let smooth = generate_smooth_exact(primes, n_total);
    let max_val = smooth[n_total - 1].0;

    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    let mut mult_crossing_r = vec![false; m_interior];

    // 1. Multiplicative edges x -> p * x (+i forward, -i backward).
    for (u, (val, _)) in smooth.iter().enumerate() {
        for &p in primes {
            if let Some(target) = val.checked_mul_u32(p) {
                if target <= max_val {
                    let v = smooth
                        .binary_search_by_key(&target, |(w, _)| *w)
                        .expect("Missing smooth multiple <= max_val");
                    add_hermitian_edge(&mut raw, u, v, mult_weight);
                    if u < m_interior && v >= m_interior {
                        mult_crossing_r[u] = true;
                    }
                } else {
                    assert!(
                        u >= m_interior,
                        "Zero-Amputation invariant violated for {cond_name} M={m_interior}: u={u}, p={p}"
                    );
                }
            } else {
                assert!(
                    u >= m_interior,
                    "U1024 overflow inside interior R_M for {cond_name} M={m_interior}: u={u}, p={p}"
                );
            }
        }
    }

    // 2. Additive / order-successor edges (+1 symmetric) & commutator defect telemetry.
    let mut rho_comm_by_prime: Vec<(u32, f64)> = Vec::with_capacity(primes.len());
    let mut l1_sum = 0usize;
    let mut l1_count = 0usize;

    match ord_mode {
        SmoothOrdMode::None => {
            for &p in primes {
                rho_comm_by_prime.push((p, 0.0));
            }
        }
        SmoothOrdMode::GlobalArchimedean => {
            for k in 0..(n_total - 1) {
                add_hermitian_edge(&mut raw, k, k + 1, c64::new(1.0, 0.0));
                if k + 1 < m_interior {
                    l1_sum += exp_l1_dist(&smooth[k].1, &smooth[k + 1].1);
                    l1_count += 1;
                }
            }
            for &p in primes {
                let mut defect = 0usize;
                for k in 0..m_interior {
                    let pk = smooth[k].0.checked_mul_u32(p).expect("pk fits U1024");
                    let pk1 = smooth[k + 1].0.checked_mul_u32(p).expect("pk1 fits U1024");
                    let idx_pk = smooth
                        .binary_search_by_key(&pk, |(w, _)| *w)
                        .expect("p*x_k inside bath");
                    let commutes = if idx_pk + 1 < n_total {
                        smooth[idx_pk + 1].0 == pk1
                    } else {
                        // Exact fallback if pk landed at the very end of the bath.
                        count_smooth_le(primes, pk1) == n_total + 1
                    };
                    if !commutes {
                        defect += 1;
                    }
                }
                rho_comm_by_prime.push((p, (defect as f64) / (m_interior as f64)));
            }
        }
        SmoothOrdMode::FiberDropLast => {
            let last_ax = primes.len() - 1;
            let max_last = smooth.iter().map(|(_, e)| e[last_ax]).max().unwrap_or(0) as usize;
            let mut sheets: Vec<Vec<usize>> = vec![Vec::new(); max_last + 1];
            for (idx, (_, e)) in smooth.iter().enumerate() {
                sheets[e[last_ax] as usize].push(idx);
            }
            let mut next_in_sheet = vec![None::<usize>; n_total];
            for sheet in &sheets {
                for w in sheet.windows(2) {
                    let u = w[0];
                    let v = w[1];
                    next_in_sheet[u] = Some(v);
                    add_hermitian_edge(&mut raw, u, v, c64::new(1.0, 0.0));
                    if u < m_interior && v < m_interior {
                        l1_sum += exp_l1_dist(&smooth[u].1, &smooth[v].1);
                        l1_count += 1;
                    }
                }
            }
            for (ax, &p) in primes.iter().enumerate() {
                let mut defect = 0usize;
                for k in 0..m_interior {
                    let Some(k_next) = next_in_sheet[k] else {
                        continue;
                    };
                    let pk = smooth[k].0.checked_mul_u32(p).expect("pk fits U1024");
                    let idx_pk = smooth
                        .binary_search_by_key(&pk, |(w, _)| *w)
                        .expect("p*x_k inside bath");
                    if ax == last_ax {
                        // In a fixed-last-axis fiber, T_{last} shifts sheets identically.
                        let ok = match next_in_sheet[idx_pk] {
                            Some(s_pk) => {
                                smooth[k_next]
                                    .0
                                    .checked_mul_u32(p)
                                    .is_some_and(|pk_next| smooth[s_pk].0 == pk_next)
                            }
                            None => smooth[k_next]
                                .0
                                .checked_mul_u32(p)
                                .is_none_or(|pk_next| pk_next > max_val),
                        };
                        if !ok {
                            defect += 1;
                        }
                    } else if let Some(pk_next) = smooth[k_next].0.checked_mul_u32(p) {
                        let ok = next_in_sheet[idx_pk]
                            .is_some_and(|s_pk| smooth[s_pk].0 == pk_next);
                        if !ok {
                            defect += 1;
                        }
                    } else {
                        defect += 1;
                    }
                }
                rho_comm_by_prime.push((p, (defect as f64) / (m_interior as f64)));
            }
        }
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
    let mean_ord_l1_jump = if l1_count == 0 {
        0.0
    } else {
        (l1_sum as f64) / (l1_count as f64)
    };
    let exps: Vec<Vec<u32>> = smooth.into_iter().map(|(_, e)| e).collect();

    NtGraph {
        condition: cond_name.to_string(),
        primes: primes.to_vec(),
        n_total,
        m_interior,
        adj,
        exps,
        telemetry: GraphTelemetry {
            condition: cond_name.to_string(),
            primes: primes.to_vec(),
            n_total,
            m_interior,
            x_m_bits,
            x_m_ln,
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime,
            mean_ord_l1_jump,
        },
    }
}

/// Build Condition B: 3D torus `(Z/LZ)^3` with coordinate shifts `T_1, T_2, T_3` (`+i / -i`),
/// positional odometer `pos -> (pos + 1) mod L^3` (`+1`), and interior `R_M` equal to the
/// lowest `M = L^3 / 2` tuples sorted by exact `U1024` value `2^{v_1} 3^{v_2} 5^{v_3}`.
pub fn build_odometer_torus3(l: usize) -> NtGraph {
    assert!(l >= 3, "Torus side length L must be >= 3, got {l}");
    let primes = [2u32, 3, 5];
    let n_total = l * l * l;
    let m_interior = n_total / 2;

    let mut nodes: Vec<(U1024, [u32; 3], usize)> = Vec::with_capacity(n_total);
    for v3 in 0..l {
        for v2 in 0..l {
            for v1 in 0..l {
                let exps = [v1 as u32, v2 as u32, v3 as u32];
                let val = U1024::prod_primes(&primes, &exps).expect("Torus node fits U1024");
                let pos = v1 + l * v2 + l * l * v3;
                nodes.push((val, exps, pos));
            }
        }
    }
    nodes.sort_unstable_by(|a, b| a.0.cmp(&b.0));

    let mut pos_to_vert = vec![0usize; n_total];
    for (u, &(_, _, pos)) in nodes.iter().enumerate() {
        pos_to_vert[pos] = u;
    }

    let x_m = nodes[m_interior - 1].0;
    let x_m_bits = x_m.bit_len();
    let x_m_ln = x_m.approx_ln();

    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    let mut mult_crossing_r = vec![false; m_interior];
    let mut l1_sum = 0usize;
    let mut l1_count = 0usize;
    let mut defects = [0usize; 3];

    let tuple_of_pos = |pos: usize| -> [usize; 3] {
        let v1 = pos % l;
        let rem = pos / l;
        let v2 = rem % l;
        let v3 = rem / l;
        [v1, v2, v3]
    };

    let shift_pos = |t: [usize; 3], ax: usize| -> usize {
        let mut nt = t;
        nt[ax] = (nt[ax] + 1) % l;
        nt[0] + l * nt[1] + l * l * nt[2]
    };

    for (u, &(_, exps_u, pos_u)) in nodes.iter().enumerate() {
        let t_u = tuple_of_pos(pos_u);

        // Multiplicative/torus shifts T_1, T_2, T_3 (+i / -i).
        for ax in 0..3 {
            let next_pos = shift_pos(t_u, ax);
            let v = pos_to_vert[next_pos];
            add_hermitian_edge(&mut raw, u, v, c64::new(0.0, 1.0));
            if u < m_interior && v >= m_interior {
                mult_crossing_r[u] = true;
            } else if u >= m_interior && v < m_interior {
                mult_crossing_r[v] = true;
            }
            if u < m_interior {
                let s_t = (next_pos + 1) % n_total;
                let s_u_pos = (pos_u + 1) % n_total;
                let t_s = shift_pos(tuple_of_pos(s_u_pos), ax);
                if s_t != t_s {
                    defects[ax] += 1;
                }
            }
        }

        // Positional odometer S_odo: pos -> (pos + 1) mod L^3 (+1 symmetric).
        let next_odo_pos = (pos_u + 1) % n_total;
        let v_odo = pos_to_vert[next_odo_pos];
        add_hermitian_edge(&mut raw, u, v_odo, c64::new(1.0, 0.0));
        if u < m_interior && v_odo < m_interior {
            let exps_v = &nodes[v_odo].1;
            l1_sum += exp_l1_dist(&exps_u, exps_v);
            l1_count += 1;
        }
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
    let mean_ord_l1_jump = if l1_count == 0 {
        0.0
    } else {
        (l1_sum as f64) / (l1_count as f64)
    };
    let rho_comm_by_prime = primes
        .iter()
        .enumerate()
        .map(|(ax, &p)| (p, (defects[ax] as f64) / (m_interior as f64)))
        .collect();
    let exps = nodes.into_iter().map(|(_, e, _)| e.to_vec()).collect();

    NtGraph {
        condition: "B_Odometer_Torus3".to_string(),
        primes: primes.to_vec(),
        n_total,
        m_interior,
        adj,
        exps,
        telemetry: GraphTelemetry {
            condition: "B_Odometer_Torus3".to_string(),
            primes: primes.to_vec(),
            n_total,
            m_interior,
            x_m_bits,
            x_m_ln,
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime,
            mean_ord_l1_jump,
        },
    }
}

/// Build Condition E (`AllInt_BS_S2`): all positive integers `{1..=3M}`, `R_M = {1..=M}`,
/// with dense additive edges `n <-> n + 1` (`+1`) and `n -> 2n, 3n` (`+i / -i`).
pub fn build_allint_bs_s2(m_interior: usize) -> NtGraph {
    assert!(m_interior >= 4);
    let primes = [2u32, 3];
    let n_total = 3 * m_interior;
    let mut raw: Vec<Vec<(usize, c64)>> = vec![Vec::new(); n_total];
    let mut mult_crossing_r = vec![false; m_interior];

    let mut exps: Vec<Vec<u32>> = Vec::with_capacity(n_total);
    for n in 1..=n_total {
        let v2 = n.trailing_zeros();
        let mut rem = n >> v2;
        let mut v3 = 0u32;
        while rem % 3 == 0 {
            rem /= 3;
            v3 += 1;
        }
        exps.push(vec![v2, v3]);
    }

    for n in 1..=n_total {
        let u = n - 1;
        if n < n_total {
            add_hermitian_edge(&mut raw, u, n, c64::new(1.0, 0.0));
        }
        for &p in &primes {
            let m = n * (p as usize);
            if m <= n_total {
                let v = m - 1;
                add_hermitian_edge(&mut raw, u, v, c64::new(0.0, 1.0));
                if u < m_interior && v >= m_interior {
                    mult_crossing_r[u] = true;
                }
            }
        }
    }

    let mut l1_sum = 0usize;
    let l1_count = m_interior - 1;
    for k in 0..l1_count {
        l1_sum += exp_l1_dist(&exps[k], &exps[k + 1]);
    }

    let mut rho_comm_by_prime = Vec::with_capacity(2);
    for &p in &primes {
        let mut defect = 0usize;
        for n in 1..=m_interior {
            let s_pn = n * (p as usize) + 1;
            let p_sn = (n + 1) * (p as usize);
            if s_pn != p_sn {
                defect += 1;
            }
        }
        rho_comm_by_prime.push((p, (defect as f64) / (m_interior as f64)));
    }

    let adj = canonicalize_and_verify_adj(raw);
    let (d_boundary_r, d_mult_boundary_r, d_boundary_e, cut_edges) =
        compute_boundary_telemetry(m_interior, n_total, &adj, &mult_crossing_r);
    let (num_components_r, gcc_r) = connected_components_r(m_interior, &adj);
    let x_m = U1024::from_u64(m_interior as u64);

    NtGraph {
        condition: "E_AllInt_BS_S2".to_string(),
        primes: primes.to_vec(),
        n_total,
        m_interior,
        adj,
        exps,
        telemetry: GraphTelemetry {
            condition: "E_AllInt_BS_S2".to_string(),
            primes: primes.to_vec(),
            n_total,
            m_interior,
            x_m_bits: x_m.bit_len(),
            x_m_ln: (m_interior as f64).ln(),
            d_boundary_r,
            d_mult_boundary_r,
            d_boundary_e,
            cut_edges,
            num_components_r,
            gcc_size_r: gcc_r.len(),
            rho_comm_by_prime,
            mean_ord_l1_jump: (l1_sum as f64) / (l1_count as f64),
        },
    }
}
