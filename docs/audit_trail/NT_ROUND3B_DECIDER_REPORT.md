# NT-ROUND-3B Track C Decider Report: Matched Opposite-Parity vs. Same-Parity Disjoint Primes (`M = 512..6144`)

**Branch:** `nt-conj3-parity` (zero `main`, `v4.0.0`, `results/nt_conj1_2*`, or `results/nt_conj3_parity_*` files modified)  
**Experiment ID:** `nt_conj3b_decider`  
**Parameter Discipline:** `PRNG count = 0`, `tuned parameters = 0`, `E_0 = 0.5`, Cauchy PV width `eta = 0.125` (`1/8`)  
**Verdict Threshold (`H1` vs. `H0`):** Decisive discrimination between **H1** (persistent negative opposite-parity anti-correlation in `d_2 Phi^(3)`) and **H0** (orthogonal 3-body phase decoherence indistinguishable in mean and dispersion from same-parity disjoint prime splits).

---

## 1. Executive Scientific Verdict: **H0 Confirmed (`H1` Falsified)**

Scaling `F_Eratosthenes_SqrtN` across six scales `M ∈ {512, 1024, 2048, 3072, 4096, 6144}` (`N = 2M = 1024..12288`), three full-support overlapping covers (`S3_mod60`, `S3_crt_hi`, `R_div_shift`), and seven deterministic mean-balanced weightings yields an unambiguous **H0** verdict:

1. **Equal-Cardinality Opposite-Parity (`Primes_Omega1_Matched` vs. `Semiprimes_Omega2`) is Indistinguishable in Mean and Dispersion from the Same-Parity Disjoint Null (`Primes_EvenRank` vs. `Primes_OddRank`):**
   - **Across all 18 `(M, Cover)` pairs (`M ∈ [512..6144]`):**
     - `Primes_Omega1_Matched vs Semiprimes_Omega2`: `cos(d_2 Phi^(3))` has `mean = -0.0408`, `std = 0.4639`, range `[-0.6871, +0.8036]` (`10` negative, `8` positive; `SE = 0.1093`, `t = -0.37` vs `0`); `cos(Phi^(3)_coexact) = -0.0087`.
     - `Primes_EvenRank vs Primes_OddRank`: `cos(d_2 Phi^(3))` has `mean = +0.0409`, `std = 0.4634`, range `[-0.8208, +0.7197]` (`9` negative, `9` positive; `SE = 0.1092`, `t = +0.37` vs `0`); `cos(Phi^(3)_coexact) = +0.0037`.
     - Difference between opposite-parity matched and same-parity disjoint means: `-0.0817` (`SE_diff = 0.1545`, `t = -0.53`).
   - **Across the 12 full-activity (`8/8` patches everywhere) pairs (`M ∈ {2048, 3072, 4096, 6144}`):**
     - `Primes_Omega1_Matched vs Semiprimes_Omega2`: `cos(d_2 Phi^(3)) = -0.0858 ± 0.5117` (`7` negative, `5` positive), `cos(Phi^(3)_coexact) = -0.0576`.
     - `Primes_EvenRank vs Primes_OddRank`: `cos(d_2 Phi^(3)) = -0.0294 ± 0.4859` (`7` negative, `5` positive), `cos(Phi^(3)_coexact) = -0.0724`.
   - **Why Round 3's `-0.8392` (`M = 2048, S3_mod60`) Does Not Persist:** Matching cardinality gives `cos(d_2 Phi^(3)) = -0.6618` on `S3_mod60` at `M = 2048`, which immediately swings positive to `+0.8036` (`+0.5313` unmatched) at `M = 3072` and `+0.2629` (`+0.1176` unmatched) at `M = 4096`, before oscillating back to `-0.6871` (`-0.5690` unmatched) at `M = 6144`. Likewise, coprime high-prime cover `S3_crt_hi` (`q ∈ {19, 23, 29, 31} > z_max = 18`) gives matched mean `+0.1067 ± 0.4921` (`M >= 512`) and `-0.0058 ± 0.5878` (`M >= 2048`). Even on `R_div_shift` (`mean = -0.2278 ± 0.2189` matched vs `-0.1502 ± 0.1793` same-parity null), signs turn positive (`+0.1808`) at `M = 6144` and both means lie within `1 SE` of each other.

2. **Round 3's `8x–16x` Amplitude Ratio Was Strictly a Support-Cardinality Normalization Artifact:**
   - Under unmatched supports (`|Om1| = 93..794` vs `|Om2| = 23..315`), `||d_2 Phi^(3)_Om1|| / ||d_2 Phi^(3)_Om2||` averages `0.2076` (`0.2249` for `M >= 2048`) because mean-balancing `s_ref / Tr(P_a W)` scales cubic forms by `(supp_1 / supp_2)^3`.
   - Under zero-PRNG greedy equal-cardinality matching (`|Om1_Matched| == |Om2|`), the amplitude ratio immediately resets to **`1.1382`** (`1.0613` for `M >= 2048`), indistinguishable from same-parity disjoint splits (`1.0553`, `0.9960`).

3. **Verified Two-vs-Three-Point Structural Dichotomy Under GUE Equidistribution:**
   - **2-Point Bilinear Sieve Blindness Holds at All Scales:** `mean cos(B_offdiag)` is `+0.9856` (`Om1 vs Om2`), `+0.9638` (`Om1_Matched vs Om2`, rising to `+0.9906` for `M >= 2048`), `+0.9917` (`EvenRank vs OddRank`), `+0.9807` (`Selberg vs Om1_Matched`), and `+0.9874` (`Selberg vs Om2`), reaching `0.9992–0.9998` on both `S^3` covers at `M = 6144`.
   - **GUE Eigenstate Phase Decoherence (`E_0 = 0.5`):** `H_eff(0.5)` remains in the chaotic GUE regime across `M = 512..6144` (`<r> = 0.58817–0.60540`, `W10_core = 0.3347–0.4576`, `<I_2> = 2.1672–2.2181`, zero degeneracies). Because GUE eigenvectors have spatially unstructured pseudorandom phases at off-resonance `E_0 = 0.5`, disjoint vertex observables of equal size produce ~99% identical quadratic intensity profiles (`B_ab`) alongside mutually near-orthogonal (`mean ~ 0`, `std ~ 0.46–0.51`) irreducibly 3-body cubic Čech–Wilson phases (`d_2 Phi^(3)`), regardless of Liouville parity.

---

## 2. Verification & Clean-Room Hygiene Manifest

- **Option A & Exact Strip-Tiled Evaluator Tests ([nt_conj3_parity.rs](file:///home/tryggth2009/prob-graph/tests/nt_conj3_parity.rs), [nt_round3b_cargo_test.log](file:///home/tryggth2009/prob-graph/logs/nt_round3b_cargo_test.log)):**
  - `RUSTFLAGS="-D warnings" cargo test --release --offline` compiled with `0` warnings and passed **33/33** integration tests (**9/9** in `tests/nt_conj3_parity.rs`).
  - `test_matched_omega1_and_shifted_div_cover` verified exact `|Primes_Omega1_Matched| == |Semiprimes_Omega2|` across `M ∈ {512, 1024, 2048}`, exact disjointness of `Primes_EvenRank`/`Primes_OddRank`, `8/8` active patches on `S3_mod60` & `S3_crt_hi` for all 7 weightings at `M = 1024`, Option A's exact `7/8` (`p = 17` empty with zero `0.0` scale, unweighted `s_ref`, and zero `NaN`/`Inf`) on `R_div_shift` for `Primes_Omega1_Matched` at `M = 1024`, `8/8` on `R_div_shift` for `Primes_Omega1`/`Semiprimes_Omega2` at `M = 1024`, and `8/8` for all 7 weightings on `R_div_shift` at `M = 2048`.
  - `test_fast_cluster_evaluator_exactness` verified `< 1e-13` relative max-norm and Frobenius agreement (`max <= 3.411e-13` on `(32)^3`-amplified `M = 128` sparse covers, relative `1.95e-16` to `1.86e-14`) between `DeciderResolvent` + `evaluate_weighted_cech_cluster_fast` and `PrecomputedResolvent` + `evaluate_weighted_cech_cluster` across all 3 covers, 6 weightings (`Uniform`, `Selberg_Sieve`, `Liouville_Signed`, `Primes_Omega1`, `Primes_Omega1_Matched`, `Semiprimes_Omega2`), and all 7 vector fields.
- **Full Decider Execution & Data Hygiene ([nt_round3b_run.log](file:///home/tryggth2009/prob-graph/logs/nt_round3b_run.log), [nt_conj3b_decider.json](file:///home/tryggth2009/prob-graph/logs/timings/nt_conj3b_decider.json)):**
  - `nt_conj3_decider` exited `0` in `835.84s` (`6` scale timing entries isolated in `logs/timings/nt_conj3b_decider.json`; single-EVD `6144 x 6144` run completed cleanly inside RAM limits).
  - `grep ' results/' SHA256SUMS.txt | sha256sum -c -`: **43/43** `v4.0.0` `results/` entries `OK`.
  - Automated scan verified `0` timing keys and `0` `NaN`/`Inf` values across `results/nt_conj3b_decider_metrics.json` and all 3 CSV files (`results/nt_conj3b_decider_baseline.csv`: `6 × 22`; `results/nt_conj3b_decider_weightings.csv`: `126 × 28`; `results/nt_conj3b_decider_contrasts.csv`: `90 × 22`).

---

## 3. `F_Eratosthenes_SqrtN` Baseline Scaling (`M = 512..6144`, Single EVD on `H_eff(0.5)`)

All 6 runs have `degen_filtered = 0.000000` and EVD residuals `<= 5.301e-15` (orthogonality `<= 4.895e-13`):

| M | N | `p_max` (`#p`) | `\|dR\|` | `cut_edges` | `rho_chowla` | `Schur res` | `<r> ± SE` | `z_GOE` | `z_GUE` | `W10_core ± SE` | `slope_core` | `<I_2>` |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 512 | 1024 | 31 (11) | 496 | 803 | 0.512720 | 9.212e-16 | `0.59656 ± 0.01392` | +4.73 | -0.22 | `0.4576 ± 0.0995` | 0.1571 | 2.1672 |
| 1024 | 2048 | 43 (14) | 1001 | 1681 | 0.505376 | 9.237e-15 | `0.60540 ± 0.00894` | +8.35 | +0.65 | `0.3347 ± 0.0396` | 0.0878 | 2.1918 |
| 2048 | 4096 | 61 (18) | 2015 | 3514 | 0.500244 | 2.947e-15 | `0.59122 ± 0.00685` | +8.83 | -1.22 | `0.3812 ± 0.0438` | 0.0901 | 2.2005 |
| 3072 | 6144 | 73 (21) | 3030 | 5396 | 0.505373 | 3.287e-15 | `0.58817 ± 0.00550` | +10.45 | -2.08 | `0.4116 ± 0.0261` | 0.0906 | 2.2079 |
| 4096 | 8192 | 89 (24) | 4050 | 7341 | 0.508669 | 4.335e-14 | `0.59947 ± 0.00644` | +10.68 | -0.02 | `0.3964 ± 0.0153` | 0.1145 | 2.2112 |
| 6144 | 12288 | 109 (29) | 6088 | 11313 | 0.510337 | 5.709e-15 | `0.59772 ± 0.00402` | +16.67 | -0.47 | `0.4102 ± 0.0207` | 0.1199 | 2.2181 |

---

## 4. Decider Aggregates Across Covers and Scales

### 4.1 Aggregate Summary (`summary_contrasts`)

| Contrast (`A` vs. `B`) | Scope (`min M`) | `n` (`neg / pos`) | `cos(d2 Phi3)` Mean ± SD | Range `[min, max]` | `cos(Phi3_cx)` Mean ± SD | `cos(B_off)` Mean | `\|\|d2P3_A\|\|/\|\|d2P3_B\|\|` |
|---|---|---:|---:|---|---:|---:|---:|
| **`Primes_Omega1_Matched` vs `Semiprimes_Omega2`** | **`ALL` (`>= 512`)** | **18 (`10 / 8`)** | **`-0.0408 ± 0.4639`** | **`[-0.6871, +0.8036]`** | **`-0.0087 ± 0.4640`** | **`+0.9638`** | **`1.1382`** |
| **`Primes_Omega1_Matched` vs `Semiprimes_Omega2`** | **`ALL` (`>= 2048`)** | **12 (`7 / 5`)** | **`-0.0858 ± 0.5117`** | **`[-0.6871, +0.8036]`** | **`-0.0576 ± 0.5232`** | **`+0.9906`** | **`1.0613`** |
| `Primes_EvenRank` vs `Primes_OddRank` | `ALL` (`>= 512`) | 18 (`9 / 9`) | `+0.0409 ± 0.4634` | `[-0.8208, +0.7197]` | `+0.0037 ± 0.4926` | `+0.9917` | `1.0553` |
| `Primes_EvenRank` vs `Primes_OddRank` | `ALL` (`>= 2048`) | 12 (`7 / 5`) | `-0.0294 ± 0.4859` | `[-0.8208, +0.7197]` | `-0.0724 ± 0.5026` | `+0.9941` | `0.9960` |
| `Primes_Omega1` vs `Semiprimes_Omega2` | `ALL` (`>= 512`) | 18 (`10 / 8`) | `-0.0263 ± 0.3373` | `[-0.8392, +0.5313]` | `+0.0106 ± 0.3667` | `+0.9856` | `0.2076` |
| `Primes_Omega1` vs `Semiprimes_Omega2` | `ALL` (`>= 2048`) | 12 (`7 / 5`) | `-0.0377 ± 0.3721` | `[-0.8392, +0.5313]` | `-0.0092 ± 0.4038` | `+0.9968` | `0.2249` |
| `Selberg_Sieve` vs `Primes_Omega1_Matched` | `ALL` (`>= 512`) | 18 (`8 / 10`) | `+0.0095 ± 0.4505` | `[-0.6669, +0.7740]` | `+0.0105 ± 0.4907` | `+0.9807` | `0.0807` |
| `Selberg_Sieve` vs `Semiprimes_Omega2` | `ALL` (`>= 512`) | 18 (`8 / 10`) | `-0.0221 ± 0.5029` | `[-0.9126, +0.6388]` | `-0.0011 ± 0.5075` | `+0.9874` | `0.0816` |
| `Primes_Omega1_Matched` vs `Semiprimes_Omega2` | `S3_mod60` (`>= 512`) | 6 (`3 / 3`) | `-0.0012 ± 0.6096` | `[-0.6871, +0.8036]` | `+0.0024 ± 0.6167` | `+0.9968` | `1.2318` |
| `Primes_EvenRank` vs `Primes_OddRank` | `S3_mod60` (`>= 512`) | 6 (`2 / 4`) | `+0.1936 ± 0.4932` | `[-0.5028, +0.7171]` | `+0.2054 ± 0.5184` | `+0.9969` | `1.0003` |
| `Primes_Omega1_Matched` vs `Semiprimes_Omega2` | `S3_crt_hi` (`>= 512`) | 6 (`2 / 4`) | `+0.1067 ± 0.4921` | `[-0.5927, +0.6659]` | `+0.1095 ± 0.5031` | `+0.9966` | `1.3433` |
| `Primes_EvenRank` vs `Primes_OddRank` | `S3_crt_hi` (`>= 512`) | 6 (`2 / 4`) | `+0.0793 ± 0.6173` | `[-0.8208, +0.7197]` | `+0.0811 ± 0.6245` | `+0.9989` | `1.0420` |
| `Primes_Omega1_Matched` vs `Semiprimes_Omega2` | `R_div_shift` (`>= 512`) | 6 (`5 / 1`) | `-0.2278 ± 0.2189` | `[-0.4587, +0.1808]` | `-0.1382 ± 0.2479` | `+0.8980` | `0.8397` |
| `Primes_EvenRank` vs `Primes_OddRank` | `R_div_shift` (`>= 512`) | 6 (`5 / 1`) | `-0.1502 ± 0.1793` | `[-0.4228, +0.1064]` | `-0.2755 ± 0.1289` | `+0.9794` | `1.1236` |

### 4.2 Complete Per-Scale, Per-Cover Decider Trajectory (`cos(d_2 Phi^(3))`, `cos(Phi^(3)_coexact)`, and `cos(B_offdiag)`)

| M | Cover | `Om1 vs Om2` `cos(d2P3)` (`r_d2P3`) | `Om1_Matched vs Om2` `cos(B_off)` | `Om1_Matched vs Om2` `cos(d2P3)` (`cos_cx3`, `r_d2P3`) | `EvenRank vs OddRank` `cos(B_off)` | `EvenRank vs OddRank` `cos(d2P3)` (`cos_cx3`, `r_d2P3`) |
|---:|---|---:|---:|---|---:|---|
| 512 | `S3_mod60` | -0.2119 (0.0944) | 0.9862 | `+0.4499` (`+0.4812`, `0.8327`) | 0.9950 | `+0.7171` (`+0.7820`, `1.3720`) |
| 1024 | `S3_mod60` | +0.0336 (0.3013) | 0.9969 | `-0.1749` (`-0.1792`, `2.0559`) | 0.9939 | `+0.1340` (`+0.1440`, `1.4147`) |
| 2048 | `S3_mod60` | -0.8392 (0.1235) | 0.9992 | `-0.6618` (`-0.6671`, `0.5194`) | 0.9976 | `+0.5610` (`+0.5821`, `0.5342`) |
| 3072 | `S3_mod60` | +0.5313 (0.1282) | 0.9997 | `+0.8036` (`+0.8047`, `0.5829`) | 0.9989 | `-0.5028` (`-0.5207`, `0.8138`) |
| 4096 | `S3_mod60` | +0.1176 (0.2786) | 0.9997 | `+0.2629` (`+0.2643`, `1.3422`) | 0.9977 | `-0.2674` (`-0.2803`, `0.5921`) |
| 6144 | `S3_mod60` | -0.5690 (0.5219) | 0.9992 | `-0.6871` (`-0.6895`, `2.0574`) | 0.9981 | `+0.5196` (`+0.5251`, `1.2752`) |
| 512 | `S3_crt_hi` | -0.4006 (0.1854) | 0.9863 | `+0.4378` (`+0.4452`, `2.6888`) | 0.9960 | `+0.1603` (`+0.1761`, `0.3837`) |
| 1024 | `S3_crt_hi` | +0.3505 (0.2330) | 0.9985 | `+0.2254` (`+0.2246`, `1.0099`) | 0.9988 | `+0.5749` (`+0.5807`, `1.6982`) |
| 2048 | `S3_crt_hi` | -0.1131 (0.1881) | 0.9963 | `+0.2962` (`+0.3045`, `1.8183`) | 0.9994 | `-0.5167` (`-0.5285`, `1.3571`) |
| 3072 | `S3_crt_hi` | -0.0791 (0.2030) | 0.9994 | `-0.3928` (`-0.3947`, `0.8717`) | 0.9998 | `+0.3581` (`+0.3624`, `1.3771`) |
| 4096 | `S3_crt_hi` | +0.3295 (0.3412) | 0.9993 | `+0.6659` (`+0.6858`, `0.6891`) | 0.9998 | `+0.7197` (`+0.7243`, `0.6045`) |
| 6144 | `S3_crt_hi` | -0.0510 (0.2395) | 0.9997 | `-0.5927` (`-0.6082`, `0.9819`) | 0.9997 | `-0.8208` (`-0.8282`, `0.8314`) |
| 512 | `R_div_shift` | +0.2698 (0.0831) | 0.6270 | `-0.4587` (`-0.2503`, `0.4389`) | 0.9583 | `-0.4228` (`-0.3416`, `0.4731`) |
| 1024 | `R_div_shift` | -0.0623 (0.1394) | 0.8668 | `-0.1837` (`-0.1879`, `0.7260`) | 0.9802 | `-0.0746` (`-0.4068`, `1.7023`) |
| 2048 | `R_div_shift` | +0.1722 (0.1609) | 0.9460 | `-0.2832` (`-0.1647`, `0.9825`) | 0.9683 | `-0.0769` (`-0.2581`, `1.0096`) |
| 3072 | `R_div_shift` | -0.0305 (0.2458) | 0.9840 | `-0.3279` (`-0.5042`, `1.1627`) | 0.9862 | `-0.2337` (`-0.3322`, `1.9416`) |
| 4096 | `R_div_shift` | -0.1220 (0.1021) | 0.9824 | `-0.2939` (`+0.0946`, `0.7497`) | 0.9898 | `+0.1064` (`-0.0347`, `0.7200`) |
| 6144 | `R_div_shift` | +0.2009 (0.1666) | 0.9816 | `+0.1808` (`+0.1834`, `0.9782`) | 0.9937 | `-0.1995` (`-0.2796`, `0.8949`) |

---

## 5. Cover Geometry, Patch Activity, and `M = 6144` Hodge Telemetry

1. **Supports & Active Patches (`z = floor(M^{1/3})`):**
   - Cardinalities (`M = 512..6144`, `z = 8, 10, 12, 14, 16, 18`, `J(z) = 3.4167, 3.6667, 3.7667, 4.0167, 4.1417, 4.2042`):
     - `Primes_Omega1`: `93, 168, 304, 433, 558, 794`
     - `Semiprimes_Omega2` == `Primes_Omega1_Matched`: `23, 65, 121, 155, 227, 315`
     - `Primes_EvenRank` / `Primes_OddRank`: `(47, 46)`, `(84, 84)`, `(152, 152)`, `(217, 216)`, `(279, 279)`, `(397, 397)`
   - **Active Patch Audit:** Both `S3_mod60` and `S3_crt_hi` (`n = (8, 24, 32, 16)` at all 6 scales) achieved **`8/8` active patches** for every weighting at every `M`. Under Option A on `R_div_shift` (nerve `(8, 28, 32, 5) -> (8, 28, 43, 12) -> (8, 28, 51, 26) -> (8, 28, 54, 34) -> (8, 28, 55, 41) -> (8, 28, 56, 49)`), exactly 3 finite-`M` rows had `7/8` active patches (`M = 512` `Semiprimes_Omega2`, `M = 512` `Primes_Omega1_Matched`, and `M = 1024` `Primes_Omega1_Matched` with `p = 17` empty), while every run at `M >= 2048` achieved **`8/8` active patches** across all 3 covers and all 7 weightings.

2. **`M = 6144` Full-Scale Weighting Snapshot (`N = 12288`, All `8/8` Active):**

| Cover | Weighting | `supp` | `\|B_off\|` | `\|Phi\|` | `\|Phi2\|` | `\|Phi3\|` | `\|d2Phi\|` | `\|d2Phi3\|` | `f_exact` | `f_coex` | `f_harm` | `f_coex3` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `S3_mod60` | `Uniform` | 6144 | 1.287e4 | 3.115e0 | 3.018e0 | 7.815e-1 | 1.087e0 | 1.105e0 | 0.9390 | 0.0610 | 0.0000 | 1.0000 |
| `S3_mod60` | `Selberg_Sieve` | 6144 | 1.420e4 | 2.469e1 | 1.347e1 | 1.837e1 | 1.220e1 | 1.264e1 | 0.8779 | 0.1221 | 0.0000 | 0.2365 |
| `S3_mod60` | `Primes_Omega1` | 794 | 1.358e4 | 7.548e1 | 2.630e1 | 5.602e1 | 4.853e1 | 4.932e1 | 0.7933 | 0.2067 | 0.0000 | 0.3875 |
| `S3_mod60` | `Semiprimes_Omega2` | 315 | 1.692e4 | 2.250e2 | 6.419e1 | 2.199e2 | 9.969e1 | 9.450e1 | 0.9019 | 0.0981 | 0.0000 | 0.0922 |
| `S3_mod60` | `Primes_Omega1_Matched` | 315 | 1.815e4 | 4.011e2 | 1.147e2 | 3.674e2 | 1.928e2 | 1.944e2 | 0.8848 | 0.1152 | 0.0000 | 0.1396 |
| `S3_mod60` | `Primes_EvenRank` | 397 | 1.335e4 | 2.491e2 | 9.139e1 | 2.002e2 | 1.456e2 | 1.447e2 | 0.8301 | 0.1699 | 0.0000 | 0.2595 |
| `S3_mod60` | `Primes_OddRank` | 397 | 1.314e4 | 1.575e2 | 6.366e1 | 1.146e2 | 1.158e2 | 1.134e2 | 0.7317 | 0.2683 | 0.0000 | 0.4869 |
| `S3_crt_hi` | `Uniform` | 6144 | 1.275e4 | 4.412e0 | 4.137e0 | 1.484e0 | 2.033e0 | 2.099e0 | 0.8941 | 0.1059 | 0.0000 | 0.9976 |
| `S3_crt_hi` | `Selberg_Sieve` | 6144 | 1.409e4 | 1.915e1 | 1.499e1 | 1.192e1 | 1.148e1 | 1.136e1 | 0.8207 | 0.1793 | 0.0000 | 0.4527 |
| `S3_crt_hi` | `Primes_Omega1` | 794 | 1.348e4 | 4.117e1 | 1.292e1 | 4.222e1 | 4.086e1 | 4.047e1 | 0.5076 | 0.4924 | 0.0000 | 0.4595 |
| `S3_crt_hi` | `Semiprimes_Omega2` | 315 | 1.682e4 | 2.670e2 | 1.463e2 | 2.471e2 | 1.680e2 | 1.690e2 | 0.8118 | 0.1882 | 0.0000 | 0.2228 |
| `S3_crt_hi` | `Primes_Omega1_Matched` | 315 | 1.804e4 | 2.755e2 | 1.018e2 | 2.877e2 | 1.784e2 | 1.659e2 | 0.7908 | 0.2092 | 0.0000 | 0.1661 |
| `S3_crt_hi` | `Primes_EvenRank` | 397 | 1.332e4 | 1.154e2 | 5.816e1 | 1.079e2 | 1.142e2 | 1.100e2 | 0.5127 | 0.4873 | 0.0000 | 0.5174 |
| `S3_crt_hi` | `Primes_OddRank` | 397 | 1.310e4 | 1.374e2 | 6.507e1 | 1.395e2 | 1.343e2 | 1.324e2 | 0.5245 | 0.4755 | 0.0000 | 0.4479 |
| `R_div_shift` | `Uniform` | 6144 | 1.757e3 | 2.252e0 | 1.461e0 | 1.553e0 | 1.989e0 | 1.984e0 | 0.7170 | 0.1899 | 0.0931 | 0.3940 |
| `R_div_shift` | `Selberg_Sieve` | 6144 | 1.946e3 | 1.446e1 | 5.700e0 | 1.516e1 | 1.391e1 | 1.393e1 | 0.5624 | 0.3407 | 0.0969 | 0.3139 |
| `R_div_shift` | `Primes_Omega1` | 794 | 1.863e3 | 3.207e1 | 8.058e0 | 2.908e1 | 3.227e1 | 3.220e1 | 0.7001 | 0.2095 | 0.0904 | 0.2493 |
| `R_div_shift` | `Semiprimes_Omega2` | 315 | 2.343e3 | 2.753e2 | 4.569e1 | 2.647e2 | 1.903e2 | 1.933e2 | 0.6438 | 0.1215 | 0.2347 | 0.1397 |
| `R_div_shift` | `Primes_Omega1_Matched` | 315 | 2.660e3 | 1.558e2 | 6.125e1 | 1.631e2 | 1.860e2 | 1.891e2 | 0.2365 | 0.6425 | 0.1210 | 0.6069 |
| `R_div_shift` | `Primes_EvenRank` | 397 | 1.783e3 | 7.425e1 | 2.041e1 | 7.427e1 | 9.394e1 | 9.469e1 | 0.4712 | 0.5030 | 0.0259 | 0.4999 |
| `R_div_shift` | `Primes_OddRank` | 397 | 1.837e3 | 1.020e2 | 2.580e1 | 9.500e1 | 1.064e2 | 1.058e2 | 0.5131 | 0.2878 | 0.1991 | 0.3325 |
