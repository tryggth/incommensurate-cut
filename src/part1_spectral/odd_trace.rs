use serde::Serialize;

use crate::core::group::{GenId, WeightScheme};

/// Exact Gaussian-integer diagonal entry (H^k)_{start, start} computed in exact i64 arithmetic
/// via deterministic k-step sparse DP (zero floating-point error, zero overflow for k <= 9 on 6-regular graphs).
/// By vertex-transitivity of Cayley graphs, Tr(H^k) == N * (H^k)_{0, 0}.
pub fn diag_power_gauss_i64(
    neighbors: &[[(usize, GenId); 6]],
    start: usize,
    k: usize,
    scheme: WeightScheme,
) -> (i64, i64) {
    let n = neighbors.len();
    assert!(start < n);
    let mut cur_re = vec![0i64; n];
    let mut cur_im = vec![0i64; n];
    cur_re[start] = 1;

    let mut next_re = vec![0i64; n];
    let mut next_im = vec![0i64; n];

    for _step in 0..k {
        next_re.fill(0);
        next_im.fill(0);
        for u in 0..n {
            let ur = cur_re[u];
            let ui = cur_im[u];
            if ur == 0 && ui == 0 {
                continue;
            }
            for &(v, gen) in &neighbors[u] {
                let w = scheme.weight_gauss(gen);
                let wr = w.re as i64;
                let wi = w.im as i64;
                let pr = ur
                    .checked_mul(wr)
                    .unwrap()
                    .checked_sub(ui.checked_mul(wi).unwrap())
                    .unwrap();
                let pi = ur
                    .checked_mul(wi)
                    .unwrap()
                    .checked_add(ui.checked_mul(wr).unwrap())
                    .unwrap();
                next_re[v] = next_re[v].checked_add(pr).unwrap();
                next_im[v] = next_im[v].checked_add(pi).unwrap();
            }
        }
        std::mem::swap(&mut cur_re, &mut next_re);
        std::mem::swap(&mut cur_im, &mut next_im);
    }

    (cur_re[start], cur_im[start])
}

/// Structured audit row for global odd-trace particle-hole symmetry obstruction (Tr(H^{2r+1}) != 0).
#[derive(Clone, Debug, Serialize)]
pub struct OddTraceAuditRow {
    pub group_label: String,
    pub modulus: u32,
    pub n: usize,
    pub power_k: usize,
    pub diag_re: i64,
    pub diag_im: i64,
    pub trace_re: i128,
    pub trace_im: i128,
    pub particle_hole_obstructed: bool,
}

impl OddTraceAuditRow {
    pub fn compute(
        group_label: &str,
        modulus: u32,
        neighbors: &[[(usize, GenId); 6]],
        power_k: usize,
        scheme: WeightScheme,
    ) -> Self {
        let n = neighbors.len();
        let (diag_re, diag_im) = diag_power_gauss_i64(neighbors, 0, power_k, scheme);
        assert_eq!(
            diag_im, 0,
            "Hermitian matrix diagonal power (H^{power_k})_{{0,0}} must be purely real, got ({diag_re}, {diag_im})"
        );
        let trace_re = (n as i128) * (diag_re as i128);
        let trace_im = (n as i128) * (diag_im as i128);
        Self {
            group_label: group_label.to_string(),
            modulus,
            n,
            power_k,
            diag_re,
            diag_im,
            trace_re,
            trace_im,
            particle_hole_obstructed: diag_re != 0,
        }
    }
}
