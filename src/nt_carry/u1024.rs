use std::cmp::Ordering;

/// Fixed-width 1024-bit unsigned integer (little-endian `[u64; 16]`) for exact
/// floating-point-free S-smooth integer arithmetic and ordering up to `2^1024 - 1`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct U1024(pub [u64; 16]);

impl U1024 {
    pub const ZERO: Self = Self([0; 16]);
    pub const ONE: Self = Self([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

    #[inline]
    pub const fn from_u64(x: u64) -> Self {
        Self([x, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    }

    #[inline]
    pub const fn from_u128(x: u128) -> Self {
        Self([
            x as u64,
            (x >> 64) as u64,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ])
    }

    #[inline]
    pub fn to_u128(self) -> Option<u128> {
        for &limb in &self.0[2..] {
            if limb != 0 {
                return None;
            }
        }
        Some((self.0[0] as u128) | ((self.0[1] as u128) << 64))
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        self.0.iter().all(|&x| x == 0)
    }

    #[inline]
    pub fn bit_len(self) -> u32 {
        for i in (0..16).rev() {
            let w = self.0[i];
            if w != 0 {
                return (i as u32) * 64 + (64 - w.leading_zeros());
            }
        }
        0
    }

    /// Diagnostic natural log `ln(self)` for telemetry ONLY (never used for ordering/comparisons).
    pub fn approx_ln(self) -> f64 {
        let bits = self.bit_len();
        if bits == 0 {
            return f64::NEG_INFINITY;
        }
        if bits <= 64 {
            return (self.0[0] as f64).ln();
        }
        let shift = bits - 53;
        let limb_idx = (shift / 64) as usize;
        let bit_off = shift % 64;
        let lo = self.0[limb_idx] >> bit_off;
        let hi = if bit_off == 0 || limb_idx + 1 >= 16 {
            0
        } else {
            self.0[limb_idx + 1] << (64 - bit_off)
        };
        let mant = lo | hi;
        (mant as f64).ln() + (shift as f64) * std::f64::consts::LN_2
    }

    /// Multiply `self` by a `u32` factor, returning `None` on overflow past 1024 bits.
    #[inline]
    pub fn checked_mul_u32(self, k: u32) -> Option<Self> {
        if k == 0 {
            return Some(Self::ZERO);
        }
        let mut out = [0u64; 16];
        let mut carry = 0u128;
        let kf = k as u128;
        for (i, &limb) in self.0.iter().enumerate() {
            let prod = (limb as u128) * kf + carry;
            out[i] = prod as u64;
            carry = prod >> 64;
        }
        if carry != 0 {
            None
        } else {
            Some(Self(out))
        }
    }

    /// Compute `∏_j primes[j] ^ exps[j]` exactly in `U1024`, returning `None` on overflow.
    pub fn prod_primes(primes: &[u32], exps: &[u32]) -> Option<Self> {
        assert_eq!(primes.len(), exps.len());
        let mut acc = Self::ONE;
        for (&p, &e) in primes.iter().zip(exps.iter()) {
            for _ in 0..e {
                acc = acc.checked_mul_u32(p)?;
            }
        }
        Some(acc)
    }
}

impl Ord for U1024 {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        for i in (0..16).rev() {
            match self.0[i].cmp(&other.0[i]) {
                Ordering::Equal => continue,
                ord => return ord,
            }
        }
        Ordering::Equal
    }
}

impl PartialOrd for U1024 {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact Hamming multi-pointer DP generating the first `count` `S`-smooth integers `(U1024, exps)`
/// in strictly increasing `U1024` order with zero floating-point comparisons.
pub fn generate_smooth_exact(primes: &[u32], count: usize) -> Vec<(U1024, Vec<u32>)> {
    let r = primes.len();
    for &p in primes {
        assert!(p >= 2, "Prime base must be >= 2, got {p}");
    }
    if count == 0 {
        return Vec::new();
    }

    let mut out: Vec<(U1024, Vec<u32>)> = Vec::with_capacity(count);
    out.push((U1024::ONE, vec![0u32; r]));
    if r == 0 || count == 1 {
        assert_eq!(out.len(), count, "Empty prime set has only 1 smooth integer (1)");
        return out;
    }

    let mut ptrs = vec![0usize; r];
    let mut cands: Vec<Option<U1024>> = primes
        .iter()
        .map(|&p| U1024::ONE.checked_mul_u32(p))
        .collect();

    while out.len() < count {
        let mut min_opt: Option<(usize, U1024)> = None;
        for (j, &c) in cands.iter().enumerate() {
            if let Some(val) = c {
                match min_opt {
                    None => min_opt = Some((j, val)),
                    Some((_, best)) if val < best => min_opt = Some((j, val)),
                    _ => {}
                }
            }
        }
        let (best_j, min_val) = min_opt.expect("U1024 overflow while generating smooth integers");
        let mut next_exp = out[ptrs[best_j]].1.clone();
        next_exp[best_j] += 1;
        out.push((min_val, next_exp));

        for j in 0..r {
            if cands[j] == Some(min_val) {
                ptrs[j] += 1;
                cands[j] = out[ptrs[j]].0.checked_mul_u32(primes[j]);
            }
        }
    }

    debug_assert!(out.windows(2).all(|w| w[0].0 < w[1].0));
    out
}

/// Exact recursive count of `S`-smooth integers `<= limit` with zero floating-point arithmetic.
pub fn count_smooth_le(primes: &[u32], limit: U1024) -> usize {
    for &p in primes {
        assert!(p >= 2, "Prime base must be >= 2, got {p}");
    }
    if limit < U1024::ONE {
        return 0;
    }
    fn dfs(primes: &[u32], idx: usize, cur: U1024, limit: U1024) -> usize {
        if idx == primes.len() {
            return 1;
        }
        let p = primes[idx];
        let mut total = 0usize;
        let mut val = cur;
        loop {
            total += dfs(primes, idx + 1, val, limit);
            match val.checked_mul_u32(p) {
                Some(next) if next <= limit => val = next,
                _ => break,
            }
        }
        total
    }
    dfs(primes, 0, U1024::ONE, limit)
}

/// Exact Hamming DP generating all `S`-smooth integers `<= limit`, verified against `count_smooth_le`.
pub fn generate_smooth_up_to(primes: &[u32], limit: U1024) -> Vec<(U1024, Vec<u32>)> {
    let r = primes.len();
    for &p in primes {
        assert!(p >= 2, "Prime base must be >= 2, got {p}");
    }
    if limit < U1024::ONE {
        return Vec::new();
    }
    let expected = count_smooth_le(primes, limit);
    let out = generate_smooth_exact(primes, expected);
    if let Some((last_val, _)) = out.last() {
        assert!(*last_val <= limit);
    }
    if !out.is_empty() && r > 0 {
        // Verify no smooth integer <= limit was skipped.
        assert_eq!(out.len(), expected);
    }
    out
}
