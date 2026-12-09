# NT Conjectures 1 & 2 Clean-Room Audit Report (`nt-conj1-2-carry`)

**Branch:** `nt-conj1-2-carry` (branched from `main` at `95f45d6dc32c6c04b7b6081c78ae4c9f638e6ec7`; zero `main` / `v4.0.0` tracked files modified)  
**Experiment ID:** `nt_conj1_2_carry_round1`  
**Parameter Discipline:** `PRNG count = 0`, `tuned parameters = 0`, `E_0 = 0.5` (`E0_SHIFT`)  
**Reference Benchmarks:** Poisson `<r> = 0.386294`; GOE `<r> = 0.530700`, `slope_W = 0.202642`, `<I_2> = 3.000000`; GUE `<r> = 0.599600`, `slope_W = 0.101321`, `<I_2> = 2.000000`

---

## 1. Executive Summary of Findings

This round executes the pre-registered falsification suite and Lean 4 formalization for Analytic Number Theory Conjectures 1 (*The Three-Prime $S$-Integer Threshold*) and 2 (*Carry-Scrambling vs. Beurling Primes*):

1. **Conjecture 1 (`D1 {2,3}` vs. `D2 {2,3,5}` vs. `D3 {2,3,5,7}`): Falsified in its strong bulk-localization form; refined into a boundary-rigidity and chord-geometry distinction.**
   - **Bulk `D1_TwoPrime_S2` does NOT Anderson-localize:** Across `M ∈ {1024, 2048, 4096}`, both interior Dirichlet `H_RR_gcc` (`<r> = 0.60210 ± 0.01351`, `0.60072 ± 0.00662`, `0.60448 ± 0.00353`; `<I_2> = 2.0350, 2.0248, 2.0206`; `W_theta(10) = 0.4714, 0.4110, 0.3940`) and Schur-folded `H_eff` (`<r> = 0.59480, 0.61295, 0.60209`; `<I_2> = 2.0320, 2.0243, 2.0198`; `W_theta(10) = 0.3621, 0.4113, 0.3619`) sit squarely on GUE, not 2D localized GOE/Poisson.
   - **Track II unmasks Track I's apparent `D1` `Sigma_dR` dip as a boundary-rank effect, while revealing genuine long-range rigidity softening:** In Track I at `M = 4096`, `D1` only has `|∂R| = 113` boundary vertices and shows `<r> = 0.53773 ± 0.04562` and `W_theta(10) = 5.2329`. When `|∂R|` on `D1` is matched to `{200, 350, 500}` in Track II (`M = 12,655; 38,709; 78,959`, reaching `N = 157,918` and `500` bits), short-range `<r>` of `Sigma_dR` immediately recovers GUE (`0.64658 ± 0.02316`, `0.58921 ± 0.01839`, `0.61369 ± 0.01319`; `z_GOE = +5.00, +3.18, +6.29`), with extended eigenvectors (`<I_2> = 2.2350, 2.2618, 2.2194`). However, `D1`'s boundary `W_theta(10)` (`5.7147 → 3.0669 → 1.3094`) and `slope_W` (`3.0668 → 1.4823 → 0.5787`) remain substantially softer than `D2` (`W_theta(10) = 1.1404 → 0.4257 → 0.4244`; `slope_W = 0.3714 → 0.1557 → 0.1536`) and `D3` (`W_theta(10) = 1.0573 → 0.7238 → 0.5293`; `slope_W = 0.4475 → 0.2898 → 0.1732`) at identical `|∂R| ∈ {200, 350, 500}`.
   - **Mechanism of non-localization on `D1`:** Although the multiplicative exponent lattice `(v_2, v_3)` has dimension `r = 2`, the global Archimedean order edge `x_k ↔ x_{k+1}` connects consecutive smooth integers across distant exponent vectors (`mean_ord_l1_jump = 29.356 → 53.866` in Track I and `105.570 → 162.667 → 191.835` in Track II), inserting long-range small-world chords that prevent 2D planar localization.
   - **Asymptotic `O(r ln p / ln X_M)` carry-defect thinning on `D1, D2, D3`:** The commutator defect density `rho_comm(p)` scales cleanly as `c_p / ln(X_M)`. On `D2` over `M ≤ 4096` (`ln X_M ≤ 29.427`), `rho_comm` thins from `(0.1084, 0.1592, 0.2588)` at `M = 1024` to `(0.0679, 0.1052, 0.1614)` at `M = 4096`, yet `H_RR_gcc` and `H_eff` remain locked on GUE (`|z_GUE| ≤ 1.30`), and `Sigma_dR` hits `<r> = 0.59960 ± 0.01226` (`z_GUE = +0.00`) at Track II `|∂R| = 500` (`M = 3109`), with only a `-1.72σ` fluctuation (`0.58191 ± 0.01027`) at Track I `M = 4096` (`|∂R| = 604`).

2. **Conjecture 2 (Carry-Scrambling vs. All-Integer Control): Gauge collapse (`A`) confirmed; `B`, `C`, and `E` sharpen what "scrambling" actually requires.**
   - **Condition `A_PureMult_S3` (`H_ord = 0`) confirms exact Abelian gauge collapse to GOE:** Removing additive ordering forces every operator onto GOE across all three scales (`H_RR_gcc` `<r> = 0.51372, 0.51097, 0.53173` with `z_GUE = -12.02, -7.41, -12.78`; `H_eff` `<r> = 0.53997, 0.53615, 0.53076` with `<I_2> = 3.0425, 3.0338, 3.0286` vs. GOE `3.0`; `Sigma_dR` `<r> = 0.53125, 0.52078, 0.50872`).
   - **Controls `B_Odometer_Torus3` and `C_FiberCarry_2of3` falsify an overly coarse binary claim:**
     - In `C_FiberCarry_2of3`, setting `[N_5, S_fiber] = 0` (`rho_comm(5) = 0.0`) does not prevent bulk GUE (`H_RR_gcc` `<r> = 0.60445, 0.59401, 0.59755`; `H_eff` `<r> = 0.58861, 0.60632, 0.59434`), because 2-prime `{2,3}` carry defects (`rho_comm(2) = 0.0996 → 0.0640`, `rho_comm(3) = 0.1553 → 0.1008`) remain active inside every fixed-`v_5` sheet and the Archimedean cutoff `2^a 3^b ≤ X_M / 5^{v_5}` breaks shift commutation across sheet lengths. Only `Sigma_dR` retains modestly elevated `<I_2> = 2.4034–2.4681`.
     - In `B_Odometer_Torus3`, `[T_3, S_odo] = 0` (`rho_comm(5) = 0.0`) holds identically on the uncut torus, yet positional carry wraps at `v_1 = L - 1` give `rho_comm(2) = 0.0984, 0.0776, 0.0615`, driving `H_RR_gcc` to GUE (`<r> = 0.60331, 0.59678, 0.60531`) while leaving clear **boundary anomalies** on `H_eff` (`W_theta(10) = 0.6760–0.7059`) and `Sigma_dR` (`4.0%–5.6%` zero-mode null kernel, `W_theta(10) = 1.1371–1.5465`, `<I_2> = 2.8659–3.0494`).
   - **Condition `E_AllInt_BS_S2` (`{1..M}`, `rho_comm = 1.0`) exhibits severe boundary-operator degradation relative to Beurling `S`-integers:** Despite maximal commutator defect `rho_comm(2) = rho_comm(3) = 1.0000`, `E`'s `H_RR_gcc` retains soft long-range variance (`W_theta(10) = 2.8069 → 1.4661 → 1.0282`, `<I_2> = 2.7283 → 2.8831 → 3.0049`) and **`Sigma_dR` drifts away from GUE while its eigenvectors localize as `M` increases** (`<r> = 0.60187 → 0.58289 → 0.57334`, `z_GUE = +0.19 → -1.33 → -2.29`; `<I_2> = 4.9135 → 6.6945 → 9.3039`; `W_theta(10) = 3.1288 → 3.9498 → 3.8670`).

---

## 2. Clean-Room Numerical & Verification Gates

- **Exact `U1024` Arithmetic & Zero-Amputation Bath Rule:** Smooth numbers sorted identically via `[u64; 16]` fixed-width integers (no floating-point comparisons in generation or ordering). For target `M`, total bath size `N = max(2M, count_le(p_max * x_M))` ensures `|E| ≥ M` and zero top-edge amputation; `test_exact_mult_boundary_bijection_d1_d2_d3` confirms `d_mult_boundary_r == count_smooth_le(primes \ {p_max}, x_M)` across `D1, D2, D3` (`M ∈ {128, 512, 1024}`) and target boundary sizes.
- **Dense `lblt` Cross-Check (`M = 512`):** `test_sparse_schur_matches_dense_lblt_d1_d2` verified `faer` sparse LU (`sp_lu` with 3-step iterative refinement to `1e-15`) against dense `lblt(Side::Lower)` on `D1` (`||diff||_F = 1.821e-12`, `||Sigma_dense||_F = 61.09`, relative error `2.980e-14`, sparse rel residual `4.546e-15`) and `D2` (`||diff||_F = 4.715e-12`, `||Sigma_dense||_F = 126.9`, relative error `3.717e-14`, sparse rel residual `7.553e-14`). Note: absolute Frobenius differences against unrefined `lblt` are slightly above `1e-12` purely due to matrix scale `||Sigma||_F ~ 61–127`, with 14-digit relative agreement.
- **Worst-Case Numerical Precision Across All 30 Runs (`21` Track I + `9` Track II):**
  - Maximum sparse Schur relative residual: `1.413e-12` (occurred at `D3_FourPrime_S4 M=4096` where `||Sigma_dR||_F = 2.84e+05`; all other 29 runs `≤ 4.16e-14`).
  - Maximum pre-symmetrization relative Hermitian asymmetry `||Sigma - Sigma^H||_F / max(||Sigma||_F, 1)`: `1.272e-12` (occurred at `D3_FourPrime_S4 M=4096`; all other 29 runs `≤ 2.94e-14`).
  - Maximum EVD reconstruction residual `||A U - U diag(λ)||_F / ||A||_F`: `7.817e-15`.
  - Maximum eigenvector orthogonality error `||U^H U - I||_F`: `3.865e-13`.
- **Rust Test Suite (`logs/nt_round1_cargo_test.log`):** `RUSTFLAGS=-Dwarnings cargo test --release --offline` compiled with `0` warnings and passed **20/20** integration tests (`4` in `tests/nt_carry.rs`, `5` in `tests/part1_spectral.rs`, `5` in `tests/part2_hydro.rs`, `3` in `tests/part3_eth.rs`, `3` in `tests/part4_cech_hodge.rs`).
- **Immutability & Data Hygiene:**
  - `grep ' results/' SHA256SUMS.txt | sha256sum -c -` verified **43/43** `v4.0.0` `results/` files `OK`.
  - `git diff main --stat -- Cargo.toml Cargo.lock SHA256SUMS.txt scripts/ src/core src/part1_spectral src/part2_hydro src/part3_eth src/part4_cech_hodge tests/part*.rs` is empty.
  - Data hygiene script confirmed `0` timing keys in `results/nt_conj1_2_metrics.json`, valid RFC-4180 CSV structure (`63` data rows × `48` cols in `results/nt_conj1_2_track1_summary.csv`; `9` data rows × `46` cols in `results/nt_conj1_2_track2_matched_boundary.csv`), `0` `NaN`/`Infinity` entries, and `30` isolated timing records in `logs/timings/nt_conj1_2.json` (`total_wall_secs = 844.14`).

---

## 3. Lean 4 Formalization Audit (`138 / 138` Theorems Verified)

`lean/IncommensurateCut/NTCarry/CarryScrambling.lean` adds **21 theorems** imported via `lean/IncommensurateCut.lean` and registered in `lean/Main.lean`. `cd lean && lake build > ../logs/nt_round1_lean_build.log 2>&1` completed with `0` errors and `0` linter/compiler warnings (`Build completed successfully (6467 jobs)`), and `lake exe verify_theorems > ../logs/nt_round1_lean_verify.log 2>&1` confirmed:

> `Verified all 138 theorems across 18 Lean 4 modules (0 sorry, 0 custom axioms).`

All 21 `IncommensurateCut.NTCarry.*` theorems depend strictly on `[propext, Classical.choice, Quot.sound]` (or `[propext, Quot.sound]`):
- **Multiplicative Cut-Boundary Bijection:** `card_multBoundary_eq_card_dropMax`
- **Theorem A (Purely Multiplicative Abelian Gauge Collapse):** `multGauge_unitary`, `multGauge_conj_isReal`, `multGauge_schurSelfEnergy_isReal`, `multGauge_schurHeff_isReal`, `multGauge_schurSelfEnergy_cechFlux_eq_zero`, `multGauge_schurHeff_cechFlux_eq_zero`
- **Theorem B (Dirichlet Gauge Triviality & Euler Holonomy):** `dirichletGauge_strips_mult_phase`, `eulerCycle_holonomy_eq`
- **Theorem C (Partial Carry Gauge, Torus Odometer, Interleaving Criterion):** `partialCarry_axisGauge_strips_phase`, `odometer_topShift_comm`, `odometerMat_topShiftMat_comm`, `orderSucc_interleaving_criterion`, `allInt_distributivity_ne`, `allInt_coprime_succ`
- **Theorem D (`{2, 3}` Interleaving, Unique `(1, 2)` Parallel Edge, `{1, 2, 3, 4}` Witness):** `exists_two_three_smooth_between`, `unique_parallel_edge_one_two`, `s2_witness_1234_isHermitian`, `s2_witness_1234_trace_cube_eq_six`, `s2_witness_1234_no_chiral_ph`, `s2_witness_1234_holonomy_eq_neg_I`

---

## 4. Track I — Matched Bulk Cut Size (`M ∈ {1024, 2048, 4096}`; `L ∈ {13, 16, 20}` for `B`)

### 4.1 Graph Geometry, Carry-Defect Telemetry & Solver Precision
Every Track I graph had `num_components_r = 1` (`gcc_size_r = M`).

| Condition | Scale | N | M | \|∂R\| (mult) | \|∂E\| | Cut Edges | x_M bits | ln(X_M) | Mean L1 Jump | rho_comm by prime | Solver Res | Sigma Rel Asym |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|
| `A_PureMult_S3` | M=1024 | 2048 | 1024 | 233 (233) | 260 | 500 | 26 | 17.918 | 0.000 | p=2:0.0000, p=3:0.0000, p=5:0.0000 | 4.16e-14 | 2.94e-14 |
| `A_PureMult_S3` | M=2048 | 4096 | 2048 | 376 (376) | 411 | 805 | 34 | 23.005 | 0.000 | p=2:0.0000, p=3:0.0000, p=5:0.0000 | 1.23e-14 | 1.14e-14 |
| `A_PureMult_S3` | M=4096 | 8192 | 4096 | 604 (604) | 648 | 1289 | 43 | 29.427 | 0.000 | p=2:0.0000, p=3:0.0000, p=5:0.0000 | 3.22e-14 | 2.61e-14 |
| `B_Odometer_Torus3` | L=13(M=1098) | 2197 | 1098 | 468 (463) | 468 | 735 | 30 | 20.403 | 1.604 | p=2:0.0984, p=3:0.0009, p=5:0.0000 | 8.10e-15 | 6.53e-15 |
| `B_Odometer_Torus3` | L=16(M=2048) | 4096 | 2048 | 727 (721) | 727 | 1136 | 37 | 25.507 | 1.586 | p=2:0.0776, p=3:0.0000, p=5:0.0000 | 5.92e-15 | 4.72e-15 |
| `B_Odometer_Torus3` | L=20(M=4000) | 8000 | 4000 | 1156 (1148) | 1156 | 1786 | 47 | 32.310 | 1.589 | p=2:0.0615, p=3:0.0000, p=5:0.0000 | 1.38e-14 | 1.11e-14 |
| `C_FiberCarry_2of3` | M=1024 | 2048 | 1024 | 233 (233) | 260 | 511 | 26 | 17.918 | 10.849 | p=2:0.0996, p=3:0.1553, p=5:0.0000 | 3.80e-15 | 3.29e-15 |
| `C_FiberCarry_2of3` | M=2048 | 4096 | 2048 | 376 (376) | 411 | 819 | 34 | 23.005 | 13.500 | p=2:0.0796, p=3:0.1250, p=5:0.0000 | 4.55e-15 | 4.29e-15 |
| `C_FiberCarry_2of3` | M=4096 | 8192 | 4096 | 604 (604) | 648 | 1307 | 43 | 29.427 | 17.297 | p=2:0.0640, p=3:0.1008, p=5:0.0000 | 1.69e-14 | 1.54e-14 |
| `D1_TwoPrime_S2` | M=1024 | 2048 | 1024 | 56 (56) | 57 | 93 | 56 | 38.594 | 29.356 | p=2:0.0342, p=3:0.0547 | 4.02e-15 | 3.07e-15 |
| `D1_TwoPrime_S2` | M=2048 | 4096 | 2048 | 80 (80) | 81 | 132 | 80 | 54.942 | 37.125 | p=2:0.0244, p=3:0.0386 | 2.03e-14 | 1.60e-14 |
| `D1_TwoPrime_S2` | M=4096 | 8192 | 4096 | 113 (113) | 114 | 186 | 113 | 78.079 | 53.866 | p=2:0.0173, p=3:0.0276 | 4.73e-15 | 3.77e-15 |
| `D2_ThreePrime_S3` | M=1024 | 2048 | 1024 | 233 (233) | 260 | 501 | 26 | 17.918 | 14.587 | p=2:0.1084, p=3:0.1592, p=5:0.2588 | 4.00e-15 | 3.48e-15 |
| `D2_ThreePrime_S3` | M=2048 | 4096 | 2048 | 376 (376) | 411 | 806 | 34 | 23.005 | 18.467 | p=2:0.0854, p=3:0.1299, p=5:0.2041 | 8.28e-15 | 7.05e-15 |
| `D2_ThreePrime_S3` | M=4096 | 8192 | 4096 | 604 (604) | 648 | 1290 | 43 | 29.427 | 22.667 | p=2:0.0679, p=3:0.1052, p=5:0.1614 | 1.39e-14 | 1.13e-14 |
| `D3_FourPrime_S4` | M=1024 | 2048 | 1024 | 426 (426) | 572 | 1224 | 19 | 12.948 | 10.769 | p=2:0.1660, p=3:0.2627, p=5:0.3887, p=7:0.4785 | 1.83e-15 | 1.80e-15 |
| `D3_FourPrime_S4` | M=2048 | 4096 | 2048 | 737 (737) | 945 | 2100 | 23 | 15.883 | 12.647 | p=2:0.1426, p=3:0.2251, p=5:0.3306, p=7:0.3936 | 1.21e-14 | 1.20e-14 |
| `D3_FourPrime_S4` | M=4096 | 8192 | 4096 | 1271 (1271) | 1570 | 3599 | 28 | 19.378 | 14.737 | p=2:0.1245, p=3:0.1958, p=5:0.2815, p=7:0.3298 | 1.41e-12 | 1.27e-12 |
| `E_AllInt_BS_S2` | M=1024 | 3072 | 1024 | 683 (683) | 1025 | 1196 | 11 | 6.931 | 2.983 | p=2:1.0000, p=3:1.0000 | 3.81e-15 | 2.94e-15 |
| `E_AllInt_BS_S2` | M=2048 | 6144 | 2048 | 1366 (1366) | 2049 | 2391 | 12 | 7.625 | 2.990 | p=2:1.0000, p=3:1.0000 | 2.73e-14 | 1.87e-14 |
| `E_AllInt_BS_S2` | M=4096 | 12288 | 4096 | 2731 (2731) | 4097 | 4780 | 13 | 8.318 | 2.995 | p=2:1.0000, p=3:1.0000 | 1.46e-14 | 1.10e-14 |

### 4.2 Spectral & Eigenvector Statistics (`H_RR_gcc`, `H_eff`, `Sigma_dR`)
Post-null-filter `degeneracy_fraction` was `0.0000` on every operator. Non-zero `null_kernel_count` appeared only on `A_PureMult_S3` `H_RR_gcc` (`null = 2` at `M=1024, 2048`) and `B_Odometer_Torus3` `Sigma_dR` (`null = 27, 36, 47`; `raw_degen = 0.0557, 0.0482, 0.0398`). Long-range `W_theta(10)` and `slope_W` require `k_ev ≥ 75` (`D1` `Sigma_dR` had `dim = 56, 80`, giving `k_ev < 75`, marked `—`).

| Condition | Scale | Operator | dim | d_act | degen_filt | <r> ± se_jack | z_Poi | z_GOE | z_GUE | W10_theta | slope_W | <I_2> |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `A_PureMult_S3` | M=1024 | `H_RR_gcc` | 1024 | 1022 | 0.0000 | 0.51372 ± 0.00715 | 17.83 | -2.38 | -12.02 | 0.8884 | 0.2784 | 3.1892 |
| `A_PureMult_S3` | M=1024 | `H_eff` | 1024 | 1024 | 0.0000 | 0.53997 ± 0.00957 | 16.06 | 0.97 | -6.23 | 0.6948 | 0.1979 | 3.0425 |
| `A_PureMult_S3` | M=1024 | `Sigma_dR` | 233 | 233 | 0.0000 | 0.53125 ± 0.02289 | 6.33 | 0.02 | -2.99 | 1.8384 | 0.8986 | 4.1263 |
| `A_PureMult_S3` | M=2048 | `H_RR_gcc` | 2048 | 2046 | 0.0000 | 0.51097 ± 0.01195 | 10.43 | -1.65 | -7.41 | 0.8541 | 0.3291 | 3.1571 |
| `A_PureMult_S3` | M=2048 | `H_eff` | 2048 | 2048 | 0.0000 | 0.53615 ± 0.00816 | 18.37 | 0.67 | -7.78 | 0.7156 | 0.2047 | 3.0338 |
| `A_PureMult_S3` | M=2048 | `Sigma_dR` | 376 | 376 | 0.0000 | 0.52078 ± 0.02001 | 6.72 | -0.50 | -3.94 | 1.4001 | 0.6249 | 3.8079 |
| `A_PureMult_S3` | M=4096 | `H_RR_gcc` | 4096 | 4096 | 0.0000 | 0.53173 ± 0.00531 | 27.39 | 0.19 | -12.78 | 0.7425 | 0.2248 | 3.1277 |
| `A_PureMult_S3` | M=4096 | `H_eff` | 4096 | 4096 | 0.0000 | 0.53076 ± 0.00540 | 26.75 | 0.01 | -12.74 | 0.7266 | 0.2262 | 3.0286 |
| `A_PureMult_S3` | M=4096 | `Sigma_dR` | 604 | 604 | 0.0000 | 0.50872 ± 0.02592 | 4.72 | -0.85 | -3.51 | 0.9682 | 0.3091 | 3.6634 |
| `B_Odometer_Torus3` | L=13(M=1098) | `H_RR_gcc` | 1098 | 1098 | 0.0000 | 0.60331 ± 0.00781 | 27.80 | 9.30 | 0.48 | 0.4113 | 0.1065 | 2.0348 |
| `B_Odometer_Torus3` | L=13(M=1098) | `H_eff` | 1098 | 1098 | 0.0000 | 0.57180 ± 0.01668 | 11.12 | 2.46 | -1.67 | 0.6828 | 0.2217 | 1.9607 |
| `B_Odometer_Torus3` | L=13(M=1098) | `Sigma_dR` | 468 | 441 | 0.0000 | 0.57625 ± 0.01429 | 13.29 | 3.19 | -1.63 | 1.5465 | 0.7125 | 2.8659 |
| `B_Odometer_Torus3` | L=16(M=2048) | `H_RR_gcc` | 2048 | 2048 | 0.0000 | 0.59678 ± 0.00472 | 44.64 | 14.01 | -0.60 | 0.3781 | 0.0941 | 2.0555 |
| `B_Odometer_Torus3` | L=16(M=2048) | `H_eff` | 2048 | 2048 | 0.0000 | 0.59623 ± 0.01273 | 16.49 | 5.15 | -0.26 | 0.6760 | 0.2151 | 1.9951 |
| `B_Odometer_Torus3` | L=16(M=2048) | `Sigma_dR` | 727 | 691 | 0.0000 | 0.56584 ± 0.01586 | 11.32 | 2.22 | -2.13 | 1.2395 | 0.5588 | 3.0044 |
| `B_Odometer_Torus3` | L=20(M=4000) | `H_RR_gcc` | 4000 | 4000 | 0.0000 | 0.60531 ± 0.00331 | 66.27 | 22.58 | 1.73 | 0.4165 | 0.1039 | 2.0441 |
| `B_Odometer_Torus3` | L=20(M=4000) | `H_eff` | 4000 | 4000 | 0.0000 | 0.57965 ± 0.00971 | 19.90 | 5.04 | -2.05 | 0.7059 | 0.2744 | 2.0031 |
| `B_Odometer_Torus3` | L=20(M=4000) | `Sigma_dR` | 1156 | 1109 | 0.0000 | 0.61211 ± 0.01031 | 21.91 | 7.90 | 1.21 | 1.1371 | 0.5342 | 3.0494 |
| `C_FiberCarry_2of3` | M=1024 | `H_RR_gcc` | 1024 | 1024 | 0.0000 | 0.60445 ± 0.00785 | 27.78 | 9.39 | 0.62 | 0.3872 | 0.0840 | 2.0352 |
| `C_FiberCarry_2of3` | M=1024 | `H_eff` | 1024 | 1024 | 0.0000 | 0.58861 ± 0.00816 | 24.80 | 7.10 | -1.35 | 0.3625 | 0.0751 | 2.0188 |
| `C_FiberCarry_2of3` | M=1024 | `Sigma_dR` | 233 | 233 | 0.0000 | 0.63867 ± 0.02618 | 9.64 | 4.12 | 1.49 | 0.7290 | 0.2605 | 2.4444 |
| `C_FiberCarry_2of3` | M=2048 | `H_RR_gcc` | 2048 | 2048 | 0.0000 | 0.59401 ± 0.00905 | 22.95 | 6.99 | -0.62 | 0.4071 | 0.1076 | 2.0283 |
| `C_FiberCarry_2of3` | M=2048 | `H_eff` | 2048 | 2048 | 0.0000 | 0.60632 ± 0.00909 | 24.21 | 8.32 | 0.74 | 0.3962 | 0.1348 | 2.0125 |
| `C_FiberCarry_2of3` | M=2048 | `Sigma_dR` | 376 | 376 | 0.0000 | 0.59215 ± 0.02315 | 8.89 | 2.65 | -0.32 | 0.6044 | 0.1765 | 2.4681 |
| `C_FiberCarry_2of3` | M=4096 | `H_RR_gcc` | 4096 | 4096 | 0.0000 | 0.59755 ± 0.00460 | 45.90 | 14.53 | -0.44 | 0.3834 | 0.0973 | 2.0228 |
| `C_FiberCarry_2of3` | M=4096 | `H_eff` | 4096 | 4096 | 0.0000 | 0.59434 ± 0.00411 | 50.65 | 15.49 | -1.28 | 0.3867 | 0.0999 | 2.0107 |
| `C_FiberCarry_2of3` | M=4096 | `Sigma_dR` | 604 | 604 | 0.0000 | 0.60761 ± 0.00884 | 25.02 | 8.70 | 0.91 | 0.4968 | 0.1768 | 2.4034 |
| `D1_TwoPrime_S2` | M=1024 | `H_RR_gcc` | 1024 | 1024 | 0.0000 | 0.60210 ± 0.01351 | 15.97 | 5.28 | 0.19 | 0.4714 | 0.1548 | 2.0350 |
| `D1_TwoPrime_S2` | M=1024 | `H_eff` | 1024 | 1024 | 0.0000 | 0.59480 ± 0.01042 | 20.00 | 6.15 | -0.46 | 0.3621 | 0.0687 | 2.0320 |
| `D1_TwoPrime_S2` | M=1024 | `Sigma_dR` | 56 | 56 | 0.0000 | 0.63104 ± 0.05664 | 4.32 | 1.77 | 0.56 | — | — | 2.0199 |
| `D1_TwoPrime_S2` | M=2048 | `H_RR_gcc` | 2048 | 2048 | 0.0000 | 0.60072 ± 0.00662 | 32.41 | 10.58 | 0.17 | 0.4110 | 0.1196 | 2.0248 |
| `D1_TwoPrime_S2` | M=2048 | `H_eff` | 2048 | 2048 | 0.0000 | 0.61295 ± 0.00382 | 59.29 | 21.52 | 3.49 | 0.4113 | 0.1173 | 2.0243 |
| `D1_TwoPrime_S2` | M=2048 | `Sigma_dR` | 80 | 80 | 0.0000 | 0.60283 ± 0.03128 | 6.92 | 2.31 | 0.10 | — | — | 2.1042 |
| `D1_TwoPrime_S2` | M=4096 | `H_RR_gcc` | 4096 | 4096 | 0.0000 | 0.60448 ± 0.00353 | 61.82 | 20.90 | 1.38 | 0.3940 | 0.1108 | 2.0206 |
| `D1_TwoPrime_S2` | M=4096 | `H_eff` | 4096 | 4096 | 0.0000 | 0.60209 ± 0.00542 | 39.83 | 13.18 | 0.46 | 0.3619 | 0.0803 | 2.0198 |
| `D1_TwoPrime_S2` | M=4096 | `Sigma_dR` | 113 | 113 | 0.0000 | 0.53773 ± 0.04562 | 3.32 | 0.15 | -1.36 | 5.2329 | 2.8734 | 2.1128 |
| `D2_ThreePrime_S3` | M=1024 | `H_RR_gcc` | 1024 | 1024 | 0.0000 | 0.58623 ± 0.01027 | 19.47 | 5.41 | -1.30 | 0.4543 | 0.1359 | 2.0157 |
| `D2_ThreePrime_S3` | M=1024 | `H_eff` | 1024 | 1024 | 0.0000 | 0.60457 ± 0.01156 | 18.88 | 6.39 | 0.43 | 0.3291 | 0.0541 | 2.0094 |
| `D2_ThreePrime_S3` | M=1024 | `Sigma_dR` | 233 | 233 | 0.0000 | 0.58700 ± 0.01530 | 13.11 | 3.68 | -0.82 | 0.8080 | 0.2765 | 2.3534 |
| `D2_ThreePrime_S3` | M=2048 | `H_RR_gcc` | 2048 | 2048 | 0.0000 | 0.60288 ± 0.00606 | 35.73 | 11.91 | 0.54 | 0.4075 | 0.1234 | 2.0113 |
| `D2_ThreePrime_S3` | M=2048 | `H_eff` | 2048 | 2048 | 0.0000 | 0.60412 ± 0.00369 | 59.09 | 19.92 | 1.23 | 0.4440 | 0.1428 | 2.0062 |
| `D2_ThreePrime_S3` | M=2048 | `Sigma_dR` | 376 | 376 | 0.0000 | 0.62319 ± 0.01985 | 11.93 | 4.66 | 1.19 | 0.4619 | 0.0982 | 2.3167 |
| `D2_ThreePrime_S3` | M=4096 | `H_RR_gcc` | 4096 | 4096 | 0.0000 | 0.60204 ± 0.00348 | 62.06 | 20.52 | 0.70 | 0.3608 | 0.0894 | 2.0117 |
| `D2_ThreePrime_S3` | M=4096 | `H_eff` | 4096 | 4096 | 0.0000 | 0.59918 ± 0.00516 | 41.24 | 13.26 | -0.08 | 0.3866 | 0.0918 | 2.0072 |
| `D2_ThreePrime_S3` | M=4096 | `Sigma_dR` | 604 | 604 | 0.0000 | 0.58191 ± 0.01027 | 19.04 | 4.98 | -1.72 | 0.4928 | 0.1222 | 2.3365 |
| `D3_FourPrime_S4` | M=1024 | `H_RR_gcc` | 1024 | 1024 | 0.0000 | 0.59681 ± 0.01116 | 18.86 | 5.92 | -0.25 | 0.3401 | 0.0886 | 2.0220 |
| `D3_FourPrime_S4` | M=1024 | `H_eff` | 1024 | 1024 | 0.0000 | 0.59868 ± 0.01252 | 16.96 | 5.43 | -0.07 | 0.3683 | 0.1113 | 2.0063 |
| `D3_FourPrime_S4` | M=1024 | `Sigma_dR` | 426 | 426 | 0.0000 | 0.60321 ± 0.01333 | 16.27 | 5.44 | 0.27 | 0.5651 | 0.1997 | 2.4741 |
| `D3_FourPrime_S4` | M=2048 | `H_RR_gcc` | 2048 | 2048 | 0.0000 | 0.60300 ± 0.00598 | 36.22 | 12.08 | 0.57 | 0.3467 | 0.0771 | 2.0220 |
| `D3_FourPrime_S4` | M=2048 | `H_eff` | 2048 | 2048 | 0.0000 | 0.59743 ± 0.01029 | 20.53 | 6.49 | -0.21 | 0.3289 | 0.0551 | 2.0049 |
| `D3_FourPrime_S4` | M=2048 | `Sigma_dR` | 737 | 737 | 0.0000 | 0.59065 ± 0.01004 | 20.36 | 5.97 | -0.89 | 0.3954 | 0.1123 | 2.4471 |
| `D3_FourPrime_S4` | M=4096 | `H_RR_gcc` | 4096 | 4096 | 0.0000 | 0.60580 ± 0.00550 | 39.90 | 13.65 | 1.13 | 0.4120 | 0.1219 | 2.0180 |
| `D3_FourPrime_S4` | M=4096 | `H_eff` | 4096 | 4096 | 0.0000 | 0.60304 ± 0.00585 | 37.06 | 12.37 | 0.59 | 0.3790 | 0.1012 | 2.0080 |
| `D3_FourPrime_S4` | M=4096 | `Sigma_dR` | 1271 | 1271 | 0.0000 | 0.59098 ± 0.00720 | 28.41 | 8.37 | -1.20 | 0.3737 | 0.1121 | 2.5400 |
| `E_AllInt_BS_S2` | M=1024 | `H_RR_gcc` | 1024 | 1024 | 0.0000 | 0.60100 ± 0.01137 | 18.88 | 6.18 | 0.12 | 2.8069 | 1.4336 | 2.7283 |
| `E_AllInt_BS_S2` | M=1024 | `H_eff` | 1024 | 1024 | 0.0000 | 0.60710 ± 0.01102 | 20.04 | 6.93 | 0.68 | 0.6846 | 0.2779 | 2.5839 |
| `E_AllInt_BS_S2` | M=1024 | `Sigma_dR` | 683 | 683 | 0.0000 | 0.60187 ± 0.01170 | 18.42 | 6.08 | 0.19 | 3.1288 | 1.7235 | 4.9135 |
| `E_AllInt_BS_S2` | M=2048 | `H_RR_gcc` | 2048 | 2048 | 0.0000 | 0.60352 ± 0.00498 | 43.60 | 14.62 | 0.79 | 1.4661 | 0.7149 | 2.8831 |
| `E_AllInt_BS_S2` | M=2048 | `H_eff` | 2048 | 2048 | 0.0000 | 0.59659 ± 0.00779 | 26.99 | 8.46 | -0.39 | 0.5780 | 0.2027 | 2.6847 |
| `E_AllInt_BS_S2` | M=2048 | `Sigma_dR` | 1366 | 1366 | 0.0000 | 0.58289 ± 0.01256 | 15.66 | 4.16 | -1.33 | 3.9498 | 2.2891 | 6.6945 |
| `E_AllInt_BS_S2` | M=4096 | `H_RR_gcc` | 4096 | 4096 | 0.0000 | 0.60004 ± 0.00461 | 46.38 | 15.05 | 0.10 | 1.0282 | 0.4505 | 3.0049 |
| `E_AllInt_BS_S2` | M=4096 | `H_eff` | 4096 | 4096 | 0.0000 | 0.60388 ± 0.00588 | 36.98 | 12.44 | 0.73 | 0.4350 | 0.1272 | 2.7806 |
| `E_AllInt_BS_S2` | M=4096 | `Sigma_dR` | 2731 | 2731 | 0.0000 | 0.57334 ± 0.01148 | 16.29 | 3.71 | -2.29 | 3.8670 | 2.0374 | 9.3039 |

---

## 5. Track II — Matched Active Boundary Rank (`|∂R_M| ∈ {200, 350, 500}` on `Sigma_dR`)

Track II isolates finite-boundary-matrix-size bias from intrinsic rank `r` and exterior dimension by fixing `|∂R_M| = dim(Sigma_dR) ∈ {200, 350, 500}` while holding `|E| = M` via the Zero-Amputation Bath Rule (`degen_filt = 0.0000`, `null = 0` on all 9 runs).

| Condition | target \|∂R\| | M | N | \|E\| | bits | ln(X_M) | L1 Jump | rho_comm by prime | d_act | <r> ± se_jack | z_GOE | z_GUE | W10_theta | slope_W | <I_2> | Solver Res |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `D1_TwoPrime_S2` | 200 | 12655 | 25310 | 12655 | 200 | 137.936 | 105.570 | p=2:0.0100, p=3:0.0157 | 200 | 0.64658 ± 0.02316 | 5.00 | 2.03 | 5.7147 | 3.0668 | 2.2350 | 1.65e-14 |
| `D1_TwoPrime_S2` | 350 | 38709 | 77418 | 38709 | 350 | 241.908 | 162.667 | p=2:0.0057, p=3:0.0090 | 350 | 0.58921 ± 0.01839 | 3.18 | -0.56 | 3.0669 | 1.4823 | 2.2618 | 3.52e-14 |
| `D1_TwoPrime_S2` | 500 | 78959 | 157918 | 78959 | 500 | 345.880 | 191.835 | p=2:0.0040, p=3:0.0063 | 500 | 0.61369 ± 0.01319 | 6.29 | 1.07 | 1.3094 | 0.5787 | 2.2194 | 2.47e-14 |
| `D2_ThreePrime_S3` | 200 | 822 | 1644 | 822 | 24 | 16.531 | 13.520 | p=2:0.1156, p=3:0.1691, p=5:0.2786 | 200 | 0.56549 ± 0.02413 | 1.44 | -1.41 | 1.1404 | 0.3714 | 2.3319 | 7.55e-15 |
| `D2_ThreePrime_S3` | 350 | 1849 | 3698 | 1849 | 33 | 22.181 | 17.900 | p=2:0.0887, p=3:0.1347, p=5:0.2115 | 350 | 0.59597 ± 0.01694 | 3.85 | -0.21 | 0.4257 | 0.1557 | 2.3345 | 3.05e-15 |
| `D2_ThreePrime_S3` | 500 | 3109 | 6218 | 3109 | 39 | 26.693 | 20.942 | p=2:0.0743, p=3:0.1145, p=5:0.1769 | 500 | 0.59960 ± 0.01226 | 5.62 | 0.00 | 0.4244 | 0.1536 | 2.3312 | 1.14e-14 |
| `D3_FourPrime_S4` | 200 | 399 | 798 | 399 | 14 | 9.693 | 8.379 | p=2:0.2055, p=3:0.3308, p=5:0.4511, p=7:0.5990 | 200 | 0.57642 ± 0.03512 | 1.30 | -0.66 | 1.0573 | 0.4475 | 2.4925 | 1.88e-15 |
| `D3_FourPrime_S4` | 350 | 797 | 1594 | 797 | 18 | 12.008 | 10.111 | p=2:0.1769, p=3:0.2773, p=5:0.4065, p=7:0.5107 | 350 | 0.61433 ± 0.02281 | 3.67 | 0.65 | 0.7238 | 0.2898 | 2.4648 | 2.36e-15 |
| `D3_FourPrime_S4` | 500 | 1253 | 2506 | 1253 | 20 | 13.751 | 11.308 | p=2:0.1572, p=3:0.2498, p=5:0.3719, p=7:0.4517 | 500 | 0.59240 ± 0.01589 | 3.88 | -0.45 | 0.5293 | 0.1732 | 2.4498 | 6.07e-15 |

---

## 6. Scaling of Commutator Defect Density `rho_comm(p) * ln(X_M)`

Across all three Archimedean smooth families (`D1`, `D2`, `D3`), `rho_comm(p; M) * ln(X_M)` stabilizes near `r * ln(p)`:
- **`D1 ({2, 3}, r = 2)`:** Over `ln(X_M) ∈ [38.594, 345.880]`, `rho_comm(2) * ln(X_M)` climbs monotonically across `1.3191 → 1.3414 → 1.3534 → 1.3734 → 1.3749 → 1.3799` (approaching `2 ln 2 = 1.3863`), and `rho_comm(3) * ln(X_M)` climbs `2.1106 → 2.1193 → 2.1540 → 2.1690 → 2.1810 → 2.1859` (approaching `2 ln 3 = 2.1972`).
- **`D2 ({2, 3, 5}, r = 3)`:** Over `ln(X_M) ∈ [16.531, 29.427]`, `rho_comm * ln(X_M)` equals `(1.9106–1.9972, 2.7954–3.0964, 4.6054–4.7488)` vs. `(3 ln 2, 3 ln 3, 3 ln 5) = (2.0794, 3.2958, 4.8283)`.
- **`D3 ({2, 3, 5, 7}, r = 4)`:** Over `ln(X_M) ∈ [9.693, 19.378]`, `rho_comm * ln(X_M)` grows from `(1.9920, 3.2066, 4.3727, 5.8059)` toward `(2.4128, 3.7942, 5.4547, 6.3914)`.

---

## 7. Candid Scientific Assessment of Conjectures 1 & 2

1. **Why Conjecture 1 Failed to Produce Anderson Localization in `D1 {2,3}`:**
   The initial intuition behind Conjecture 1 mapped rank `r = 2` directly to 2D Anderson localization (`d_growth = 2`). However, sorting `2^a 3^b` by Archimedean magnitude does **not** couple nearest neighbors on `ℕ^2`; it threads a 1D Hamiltonian path across exponentially separated lattice sites (`mean_ord_l1_jump = 191.835` at `M = 78,959`). Those non-local chords delocalize both bulk states (`<I_2> = 2.0206`) and Track II matched-rank boundary states (`<I_2> = 2.2194`, `ks_GUE = 0.0251`). The true quantitative separator between `r = 2` (`D1`) and `r ≥ 3` (`D2, D3`) at fixed boundary rank `|∂R| ∈ {200, 350, 500}` lies instead in **long-range spectral rigidity (`W_theta(10)` and `slope_W`)**: `D1`'s `Sigma_dR` remains significantly less rigid (`W_theta(10) = 1.3094`, `slope_W = 0.5787` at `|∂R| = 500`) than `D2` (`0.4244`, `0.1536`) and `D3` (`0.5293`, `0.1732`), consistent with sparser `2`-prime carry defects (`0.0040 / 0.0063` vs. `0.0743–0.1769` on `D2`).
2. **Sustainability of GUE on `D2 {2,3,5}` Under `O(1 / ln X)` Thinning:**
   Up through `M = 4096` (`X_M ~ 2^{43}`), `D2` shows **zero drift away from GUE** on interior operators (`H_RR_gcc` `<r> = 0.60204 ± 0.00348`, `z_GUE = +0.70`, `<I_2> = 2.0117`; `H_eff` `<r> = 0.59918 ± 0.00516`, `z_GUE = -0.08`, `<I_2> = 2.0072`). On `Sigma_dR`, `D2` hits `<r> = 0.59960 ± 0.01226` (`z_GUE = +0.00`) at `|∂R| = 500` (`M = 3109`) and `0.58191 ± 0.01027` (`z_GUE = -1.72`) at `M = 4096` (`|∂R| = 604`). Because `D1` still maintains short-range GUE `<r> = 0.61369 ± 0.01319` even when `rho_comm(2)` has thinned to `0.00399` at `ln(X_M) = 345.880`, short-range GUE is remarkably resilient to `O(1/ln X)` thinning, while asymptotic long-range `slope_W` softening on `Sigma_dR` remains a subtle open regime at `M >> 10^4`.
3. **Why Conjecture 2 Reveals Two Distinct Physical Failure Modes (`B/C` vs. `E`) and One Exact Structural Mechanism (`A`):**
   - `A_PureMult_S3` directly validates Lean Theorem A (`multGauge_schurSelfEnergy_isReal`): pure multiplicative `Z[i]` edges without additive carry are gauge-equivalent to real GOE spectra (`<I_2> ~ 3.03`, `z_GUE = -12.74`).
   - `B_Odometer_Torus3` and `C_FiberCarry_2of3` demonstrate that partial-axis carries only suppress *boundary* ergodicity (`B`: `Sigma_dR` `W10 = 1.137–1.547`, `<I_2> = 2.87–3.05`, `4–5.6%` zero modes; `C`: `Sigma_dR` `<I_2> = 2.40–2.47`) while remaining residual carries (`T_1` wrap-around in `B`, `×2, ×3` inside sheets in `C`) already saturate bulk `H_RR_gcc` to GUE.
   - `E_AllInt_BS_S2` establishes that dense additive `n ↔ n+1` plus `{2,3}` (`rho_comm = 1.0`) is **strictly worse** at realizing GUE on boundary and eigenvector observables than sparse Beurling `S`-integers (`D2, D3`): as `M` doubles from `1024` to `4096`, `E`'s `Sigma_dR` loses GUE repulsion (`0.60187 → 0.57334`, `z_GUE = -2.29`), its IPR diverges (`<I_2> = 4.9135 → 6.6945 → 9.3039`), and even `H_RR_gcc` has elevated `<I_2> = 3.0049` and `W_theta(10) = 1.0282`.
