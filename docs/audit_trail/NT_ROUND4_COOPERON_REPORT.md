# NT-ROUND-4 Report: The `t = 0` Arithmetic Cooperon Switch & Progression-Slice Decider (`nt-conj6-cooperon`)

**Branch:** `nt-conj6-cooperon` (branched off `nt-conj3-parity`; zero `main`, `v4.0.0`, `results/nt_conj1_2*`, `results/nt_conj3*`, `src/core/`, `src/part1..4/`, or `media_explainer/` files modified)  
**Experiment ID:** `nt_conj6_cooperon`  
**Parameter Discipline:** `PRNG count = 0`, `tuned parameters = 0`, `E_0 = 0.5`, Cauchy PV width `eta = 0.125` (`1/8`)  
**Formal & Suite Status:** `181/181` Lean 4 theorems verified across `21` modules (`15` new in [DirichletCooperon.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/DirichletCooperon.lean), `0 sorry`, `0` custom axioms); `40/40` Rust release integration tests passing (`7` new in [nt_conj6_cooperon.rs](file:///home/tryggth2009/prob-graph/tests/nt_conj6_cooperon.rs), `0` compiler warnings)

---

## 1. Executive Scientific Verdicts

1. **Track 6A — The `t = 0` Arithmetic Cooperon Switch & `QR* - NQR` Fourier Contrast: CONFIRMED**
   - **Exact `t = 0` Katz–Sarnak Switch (27/27 runs):** Across `F_Eratosthenes_SqrtN` (`M = 1024, 2048`) and `D3_FourPrime_S4` (`M = 2048`), every real character (`chi_0^(1), chi_2^(4), chi_0^(5), chi_2^(5), chi_2^(13), chi_2^(17)`, `n = 18`) enforces strictly real symmetric Schur-folded dynamics (`||Phi||_2 = 0.000e+00`) in the **GOE** universality class (`<r> = 0.5330 ± 0.0118`, `R_4 = 2.9944 ± 0.0179`, `Sigma_ETH = 1.9052 ± 0.1074`, `<I_2> = 3.2224 ± 0.1798` overall and `3.0142` on `D3`, `W10_core = 0.6827 ± 0.0679`). Every complex quartic character (`chi_4^(5), chi_4^(13), chi_4^(17)`, `n = 9`) breaks transpose symmetry with non-zero Čech–Wilson flux (`||Phi||_2 = 2.3095–5.3348`, `||d_2 Phi||_2 = 0.7208–3.0917`) and switches immediately to **GUE** (`<r> = 0.6009 ± 0.0100`, `R_4 = 1.9951 ± 0.0047`, `Sigma_ETH = 0.9519 ± 0.0732`, `<I_2> = 2.1309 ± 0.0928` overall and `2.0077` on `D3`, `W10_core = 0.3728 ± 0.0402`).
   - **Dynamical Cooperon Return vs. Finite-Box MSD Saturation (`D3_FourPrime_S4`, `M = 2048`):** On the closed 16-source rational Cayley walk `U_{1/2}^n` (`n = 6..12`), scaled return probability `M * P_ret(n)` clearly separates real (`4.685`, range `[4.452, 4.840]`) from quartic (`3.628`, range `[3.465, 3.756]`) characters—a **`1.291x`** dynamical Cooperon return enhancement—while `<I_2>` locks tightly to `3.014` (`R4 = 2.993`) vs. `2.008` (`R4 = 1.994`). Candidly, 4D exponent MSD is already saturated near the finite-box ceiling by step `n = 6` (`msd_4d_n6 ~ 31.45–32.01`, `msd_4d_n12 ~ 31.07–31.85`, linear slopes `msd_4d_slope_6_12 ∈ [-0.094, +0.004]`), leaving `msd_lnx_slope_6_12` mildly positive (`+0.094` to `+0.176`) without a clean diffusive scaling window at `M = 2048`.
   - **`q = 5` Pandey–Mehta Crossover & Fourier `QR* - NQR` Bias (`M = 512, 1024, 2048`):** At `t = 0`, `chi_4^(5)` and `chi_4bar^(5)` are strictly isospectral (`split_13_all = split_13_bulk = 0.0000`). Turning on `p^{-it}` (`t ∈ [0, 14.134725]`) drives both real characters (`chi_0^(5), chi_2^(5)`) smoothly from GOE to GUE (`<r>(chi_2)` midpoint crossing at `t_c = 3.546, 2.339, 1.802`; `<I_2>(chi_2)` midpoint at `t_c = 1.876, 1.882, 2.015`). Simultaneously, the exact Fourier `QR* - NQR` Cooperon bias peaks at `t = 0` (`bias_I2 = +0.5076, +0.5420, +0.5447`; `bias_Sigma = +0.4363, +0.3781, +0.5528`; `bias_R4 = +0.4530, +0.4945, +0.5045`) and decays toward zero by `t = 14.1347` (`bias_I2 = +0.0384, +0.0789, +0.0995`, half-height `t_c_bias_i2_half = 2.171, 2.558, 3.084`). *Methodological nuance:* `split_13_all` (all `M` levels) spikes non-monotonically (`t_c_split05 = 0.003–0.051`, reaching `24.8–372.7`) due to extreme Schur-pole outliers outside `[15%, 85%]`, whereas the middle-70% bulk diagnostic `split_13_bulk` grows monotonically from `0.0000` to `0.6924, 0.5888, 0.5398`, crossing `0.5` at `t ≈ 4.39, 7.60, 9.42` respectively.

2. **Track 6B-1 — Schur-Folded Progression-Slice Decider (`H_eff^{(q, 1)}(0.5)`): DECISIVELY CONFIRMS `H0_SchurResilience` (`H1_Knudsen` Falsified)**
   - For every `q >= 2`, hard progression slices `S = {n <= M : n ≡ 1 mod q}` have strictly **zero additive edges** (`h_ss_add_edge_count = 0`, proved unconditionally in `progression_no_unit_add_step`) and fragment completely as `q` grows (`Fixed_M1536` reaches `0` total internal edges and `K` isolated singletons at `q = 32, 48, 96`; `Matched_K128` at `q = 24, M = 3072` retains only `2` multiplicative edges across `126/128` components, `gcc = 2`).
   - Despite total internal graph disconnection, the ambient Schur complement `Sigma_C(0.5)` through the `q - 1` complement residue classes sustains full GUE repulsion, eigenstate delocalization, and nonzero parametric flux velocity down to `0` internal edges: across `q = 32, 48` (`0` internal edges, `K = 48, 32`) in `Fixed_M1536`, `<r> = 0.5931 / 0.5559` (`chi_4^(5)`) and `0.5860 / 0.5934` (`chiral_i`), `<I_2> = 2.061 / 2.099` (`chi_4^(5)`) and `2.118 / 2.098` (`chiral_i`), and `g_vel = 0.1006–0.1712` (finite-sample noise only enters at `K = 16`, `q = 96`). In `Matched_K128` (`q = 1..24`, fixed `K = 128`), `<I_2>` remains pinned at **`2.056–2.136`**, `<r>` at **`0.5486–0.6780`**, `W5_core` at **`0.218–0.509`**, and `g_vel` at **`0.1188–0.2347`**. Folding out `C = V \ S` bridges the Knudsen additive barrier completely via exterior multiplicative+additive excursions.

3. **Track 6B-2 — Cross-Residue ETH Equidistribution & `q = 5` Local Degree Resonance (90 runs across 15 moduli)**
   - **Haar-GUE ETH Equipartition Holds Across All Moduli (`q = 3..199`, `M = 1024..3072`):** `Sigma_ETH` remains tightly centered at the GUE benchmark (`0.940–1.060` under `chi_4^(5)` and `0.941–1.017` under `chiral_i`, with mean `~0.97–0.98` for both `q <= sqrt(2M)` and `q > sqrt(2M)`). `F_ETH` stays `O(1)` (`0.876–1.221`), with primes averaging `0.9915` (`chi_4^(5)`) / `1.0015` (`chiral_i`) and highly composite moduli `{12, 24, 30, 60, 120}` mildly elevated by ~15% (`mean 1.1663` / `1.1445`) consistently across scales.
   - **Sharp Weight-Scheme Divergence on Cauchy LDOS (`q = 5` Resonance Under Uniform `+i`):** Under `chiral_i` (uniform `+i` on `n -> p * n`), `q = 5` displays a strong, scale-growing Cauchy LDOS inhomogeneity (`R_FG = 6.9060 -> 12.6860 -> 18.6265` across `M = 1024, 2048, 3072`, with `a ≡ ±1 mod q` standardized excess `pm1_z = +4.549 -> +6.162 -> +7.475`) that echoes into multiples `q = 30` (`R_FG = 0.8704 -> 3.0051`) and `q = 60` (`0.4877 -> 1.4519`). Setting `chi_4^(5)(5) = 0` completely extinguishes this resonance (`R_FG` at `q = 5` drops to `0.1189 -> 0.0164 -> 0.0007`, `pm1_z = +0.021` at `M = 3072`, and max `R_FG` across all 45 `chi_4^(5)` runs is `1.6354` at `q = 7`). This isolates a concrete mechanism: turning on active `×5` multiplicative spokes creates degree heterogeneity between `0 mod 5` and coprime classes, and `±1` additive wires selectively leak that local self-energy perturbation into `a ≡ ±1 mod 5` (`LDOS = 0.1394` vs. `0.1269` for interior `2, 3 mod 5` at `M = 3072`), while prime moduli exceeding `sqrt(2M)` (`q = 97, 199`) stay equidistributed (`R_FG <= 0.42`).

---

## 2. Formal Verification & Quarantined Test Manifest

### 2.1 Zero-Sorry Lean 4 Formalization ([DirichletCooperon.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/DirichletCooperon.lean))

Compiled with `0` warnings and verified via `lake exe verify_theorems` ([nt_round4_lean_build.log](file:///home/tryggth2009/prob-graph/logs/nt_round4_lean_build.log), [nt_round4_lean_verify.log](file:///home/tryggth2009/prob-graph/logs/nt_round4_lean_verify.log)): **181/181 theorems across 21 modules**, `0 sorry`, `0` custom axioms.

| # | Theorem (`IncommensurateCut.NTCarry.*`) | Mathematical Statement Certified | Verified Axioms |
|---:|---|---|---|
| 1 | `dirichletHam_isHermitian` | `dirichletHam H_ord w T = (dirichletHam H_ord w T)ᴴ` for real symmetric `H_ord` | `[propext, Classical.choice, Quot.sound]` |
| 2 | `realChar_hamiltonian_isReal` | At `t = 0`, real character (`Im(χ p) = 0`) makes `dirichletHam` entrywise real | `[propext, Classical.choice, Quot.sound]` |
| 3 | `realChar_schurSelfEnergy_isReal` | Real `H(χ, 0)` across `V = R ⊕ E` yields entrywise real `schurSelfEnergy` at `E_0 : ℝ` | `[propext, Classical.choice, Quot.sound]` |
| 4 | `realChar_schurHeff_isReal` | `schurHeff` for real `H(χ, 0)` at `E_0 : ℝ` is entrywise real | `[propext, Classical.choice, Quot.sound]` |
| 5 | `realChar_cechFlux_eq_zero` | `cechFlux (P a) (P b) (P c) (schurHeff ...)` vanishes for real `χ` at `t = 0` | `[propext, Classical.choice, Quot.sound]` |
| 6 | `realChar_pvResolvent_cechFlux_eq_zero` | Cauchy PV resolvent `(A - E_0 I) * ((A - E_0 I)^2 + η^2 I)^{-1}` has zero Čech flux | `[propext, Classical.choice, Quot.sound]` |
| 7 | `conjChar_negHeight_eq_transpose` | `H(star ∘ χ, -t) = (H(χ, t))ᵀ` for all `χ : ℕ → ℂ` and `t : ℝ` | `[propext, Classical.choice, Quot.sound]` |
| 8 | `conjChar_zeroHeight_eq_transpose` | `H(star ∘ χ, 0) = (H(χ, 0))ᵀ` exact `t = 0` transpose duality | `[propext, Classical.choice, Quot.sound]` |
| 9 | `conjChar_schurHeff_zeroHeight_eq_transpose` | `schurHeff` of `H(star ∘ χ, 0)` equals `(schurHeff H(χ, 0))ᵀ` | `[propext, Classical.choice, Quot.sound]` |
| 10 | `realChar_sq_nonneg` | For `χ p ∈ {-1, 0, 1}`, `0 ≤ χ p * χ p` (constructive two-step square weight) | `[propext, Classical.choice, Quot.sound]` |
| 11 | `qrStar_sub_nqr_fourier_eq_mod5` | Exact `q = 5` Fourier contrast `C 2 - C 1 = (O 2 - O 1) / 2` when `O 3 = O 1` | `[propext, Classical.choice, Quot.sound]` |
| 12 | `qrStar_sub_nqr_fourier_eq` | General `2m` (`m >= 2`) cyclic identity: `QR* - NQR` cancels `O 0` identically | `[propext, Classical.choice, Quot.sound]` |
| 13 | `qrStar_sub_nqr_fourier_exp` | Specialization of `qrStar_sub_nqr_fourier_eq` to primitive root `ζ = exp(2πi / 2m)` | `[propext, Classical.choice, Quot.sound]` |
| 14 | `progression_no_unit_add_step` | `2 <= q -> ∀ n, n % q ≠ (n + 1) % q` (zero `+1` internal progression edges) | `[propext, Quot.sound]` |
| 15 | `progression_mult_iff_one_mod` | For `Nat.Coprime a q` and `n ≡ a [MOD q]`, `p * n ≡ a [MOD q] <-> p ≡ 1 [MOD q]` | `[propext, Classical.choice, Quot.sound]` |

### 2.2 Quarantined Rust Integration Tests ([tests/nt_conj6_cooperon.rs](file:///home/tryggth2009/prob-graph/tests/nt_conj6_cooperon.rs))

Compiled with `RUSTFLAGS="-D warnings"` (`0` warnings) and executed offline ([nt_round4_cargo_test.log](file:///home/tryggth2009/prob-graph/logs/nt_round4_cargo_test.log)): **40/40 integration tests passing** (`7/7` in `tests/nt_conj6_cooperon.rs` in `0.91s`).

| Test Function | What It Verifies |
|---|---|
| `test_primitive_roots_and_character_multiplicativity` | Exact `dlog(1) = 0` on `q ∈ {5, 13, 17}` and integer `Z[i]` multiplicativity `χ(a*b) == χ(a)*χ(b)` across all 10 `CharSpec` variants |
| `test_conjugate_isospectrality_t0_and_splitting_t2` | At `M = 256` (`q ∈ {5, 13, 17}`), `max |λ_j(χ_4, 0) - λ_j(χ̄_4, 0)| < 1e-13`, while `t = 2.0` yields splitting `> 1e-3` |
| `test_real_char_zero_cech_flux_vs_quartic_nonzero` | Direct no-shortcut Čech evaluation at `M = 256`: `||Φ||_2 < 1e-14` for all 6 real characters vs. `||Φ||_2 > 1e-5` for all 3 quartic characters |
| `test_qr_star_minus_nqr_fourier_identity` | Direct vs. RHS Fourier identity `(QR* - NQR)` agrees to `< 1e-14` on `q ∈ {5, 13, 17}` (and matches `mod5_qr_star_minus_nqr_contrast` to `< 1e-14`) |
| `test_hard_progression_cut_zero_additive_edges` | On `M = 256`, `q ∈ {2, 3, 4, 5, 8, 12, 16}` (`1 <= a < q` coprime), `h_ss_add_edge_count == 0` identically (`residual < 1e-11`) |
| `test_fast_band_sigma_eth_matches_reference` | Zero-allocation `evaluate_residue_band_eth_fast` agrees to `< 1e-13` on `Sigma_ETH` and `F_ETH` against reference `part3_eth::analyze_eth_observable` |
| `test_subset_sparse_schur_matches_standard_schur` | `compute_subset_sparse_schur` at `q = 1` (`M = 128`) agrees with `compute_sparse_schur` to `< 1e-12` Frobenius norm |

---

## 3. Track 6A-I: Exact `Z[i]` Katz–Sarnak Character Table at `t = 0`

Full dataset recorded in [nt_conj6_track6a1_table.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6a1_table.csv) (`27` rows × `42` columns). Every run has `d_active = M`, `null_kernel_count = 0`, and `degen_frac_filtered = 0.000000`.

### 3.1 `F_Eratosthenes_SqrtN` (`M = 1024, 2048`, `N = 2M`) and `D3_FourPrime_S4` (`M = 2048`)

| Mode | `M` | Char | Real | `\|dR\|` (`cut`) | `<r> ± SE` | `z_GOE` | `z_GUE` | `W10_core` (`slope`) | `<I_2>` | `R_4` | `Sig_ETH` | `\|\|Phi\|\|_2` (`\|\|d2P\|\|_2`) | `f_coex` |
|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `F_Eratosthenes_SqrtN` | 1024 | `chi_0^(1)` | Y | 1001 (1681) | `0.5448 ± 0.0083` | +1.70 | -6.60 | `0.733` (`0.239`) | 3.262 | 3.012 | 2.001 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_2^(4)` | Y | 660 (1169) | `0.5479 ± 0.0108` | +1.58 | -4.78 | `0.673` (`0.207`) | 3.558 | 2.989 | 1.925 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_0^(5)` | Y | 952 (1476) | `0.5264 ± 0.0122` | -0.35 | -5.97 | `0.850` (`0.297`) | 3.270 | 2.943 | 2.008 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_2^(5)` | Y | 952 (1476) | `0.5281 ± 0.0131` | -0.19 | -5.44 | `0.675` (`0.204`) | 3.274 | 2.981 | 1.832 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_4^(5)` | N | 952 (1476) | `0.6139 ± 0.0089` | +9.39 | +1.61 | `0.329` (`0.095`) | 2.190 | 1.992 | 1.076 | `5.066e+0` (`2.497e+0`) | 0.121 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_2^(13)` | Y | 1001 (1602) | `0.5154 ± 0.0057` | -2.70 | -14.85 | `0.747` (`0.214`) | 3.260 | 2.997 | 2.052 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_4^(13)` | N | 1001 (1602) | `0.5989 ± 0.0110` | +6.19 | -0.07 | `0.421` (`0.105`) | 2.179 | 1.991 | 1.001 | `5.335e+0` (`1.069e+0`) | 0.020 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_2^(17)` | Y | 1001 (1621) | `0.5334 ± 0.0113` | +0.24 | -5.84 | `0.597` (`0.138`) | 3.251 | 2.986 | 2.004 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 1024 | `chi_4^(17)` | N | 1001 (1621) | `0.6129 ± 0.0111` | +7.40 | +1.19 | `0.315` (`0.069`) | 2.185 | 1.993 | 1.021 | `5.117e+0` (`2.189e+0`) | 0.092 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_0^(1)` | Y | 2015 (3514) | `0.5317 ± 0.0084` | +0.12 | -8.09 | `0.574` (`0.155`) | 3.288 | 3.011 | 1.956 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_2^(4)` | Y | 1333 (2490) | `0.5221 ± 0.0064` | -1.35 | -12.11 | `0.652` (`0.155`) | 3.603 | 3.003 | 1.705 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_0^(5)` | Y | 1918 (3104) | `0.5357 ± 0.0054` | +0.93 | -11.83 | `0.783` (`0.228`) | 3.299 | 2.985 | 2.004 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_2^(5)` | Y | 1918 (3104) | `0.5172 ± 0.0084` | -1.62 | -9.86 | `0.701` (`0.196`) | 3.299 | 3.006 | 1.994 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_4^(5)` | N | 1918 (3104) | `0.6127 ± 0.0065` | +12.72 | +2.04 | `0.340` (`0.075`) | 2.210 | 1.997 | 0.888 | `2.310e+0` (`3.092e+0`) | 0.896 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_2^(13)` | Y | 2015 (3356) | `0.5250 ± 0.0065` | -0.88 | -11.51 | `0.715` (`0.200`) | 3.280 | 3.008 | 1.727 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_4^(13)` | N | 2015 (3356) | `0.5952 ± 0.0078` | +8.31 | -0.56 | `0.407` (`0.132`) | 2.197 | 2.001 | 0.951 | `4.657e+0` (`7.208e-1`) | 0.012 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_2^(17)` | Y | 2015 (3394) | `0.5244 ± 0.0066` | -0.95 | -11.32 | `0.710` (`0.216`) | 3.275 | 3.022 | 1.876 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `F_Eratosthenes_SqrtN` | 2048 | `chi_4^(17)` | N | 2015 (3394) | `0.5919 ± 0.0097` | +6.33 | -0.79 | `0.395` (`0.107`) | 2.193 | 1.999 | 0.953 | `2.632e+0` (`1.382e+0`) | 0.138 |
| `D3_FourPrime_S4` | 2048 | `chi_0^(1)` | Y | 737 (2100) | `0.5237 ± 0.0090` | -0.77 | -8.42 | `0.674` (`0.184`) | 3.005 | 3.009 | 1.986 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `D3_FourPrime_S4` | 2048 | `chi_2^(4)` | Y | 737 (1810) | `0.5550 ± 0.0057` | +4.27 | -7.86 | `0.676` (`0.234`) | 3.039 | 2.997 | 1.838 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `D3_FourPrime_S4` | 2048 | `chi_0^(5)` | Y | 737 (1474) | `0.5489 ± 0.0105` | +1.73 | -4.80 | `0.648` (`0.197`) | 3.015 | 2.993 | 1.806 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `D3_FourPrime_S4` | 2048 | `chi_2^(5)` | Y | 737 (1474) | `0.5403 ± 0.0080` | +1.20 | -7.40 | `0.617` (`0.167`) | 3.016 | 2.996 | 1.751 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `D3_FourPrime_S4` | 2048 | `chi_4^(5)` | N | 737 (1474) | `0.5917 ± 0.0105` | +5.83 | -0.76 | `0.381` (`0.100`) | 2.013 | 1.991 | 0.840 | `3.755e+0` (`1.727e+0`) | 0.106 |
| `D3_FourPrime_S4` | 2048 | `chi_2^(13)` | Y | 737 (2100) | `0.5471 ± 0.0088` | +1.88 | -5.99 | `0.623` (`0.183`) | 3.007 | 2.985 | 1.887 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `D3_FourPrime_S4` | 2048 | `chi_4^(13)` | N | 737 (2100) | `0.5887 ± 0.0089` | +6.51 | -1.23 | `0.351` (`0.070`) | 2.005 | 1.990 | 0.944 | `3.320e+0` (`1.420e+0`) | 0.091 |
| `D3_FourPrime_S4` | 2048 | `chi_2^(17)` | Y | 737 (2100) | `0.5263 ± 0.0114` | -0.38 | -6.41 | `0.638` (`0.196`) | 3.004 | 2.976 | 1.942 | `0.000e+0` (`0.000e+0`) | 0.000 |
| `D3_FourPrime_S4` | 2048 | `chi_4^(17)` | N | 737 (2100) | `0.6024 ± 0.0027` | +26.89 | +1.06 | `0.417` (`0.107`) | 2.005 | 2.001 | 0.892 | `4.693e+0` (`1.816e+0`) | 0.075 |

### 3.2 `D3_FourPrime_S4` (`M = 2048`) Closed 16-Source Rational Cayley Walk `U_{1/2}^n` (`n = 6..12`)

| Char | Real | Max Unitarity Drift | `MSD_4D(n=6)` | `MSD_4D(n=12)` | `slope_4D(6..12)` | `D_Kubo_4D` | `R^2_4D` | `slope_lnx(6..12)` | `mean(M * P_ret, 6..12)` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `chi_0^(1)` | Y | 2.220e-15 | 31.711 | 31.474 | -0.0278 | -0.0035 | 0.103 | +0.1113 | 4.452 |
| `chi_2^(4)` | Y | 1.887e-15 | 31.554 | 31.299 | -0.0466 | -0.0058 | 0.365 | +0.1042 | 4.832 |
| `chi_0^(5)` | Y | 2.887e-15 | 31.848 | 31.516 | -0.0943 | -0.0118 | 0.747 | +0.1757 | 4.597 |
| `chi_2^(5)` | Y | 1.332e-15 | 32.014 | 31.677 | -0.0667 | -0.0083 | 0.723 | +0.1377 | 4.736 |
| `chi_4^(5)` | N | 2.220e-15 | 31.905 | 31.853 | -0.0026 | -0.0003 | 0.009 | +0.1632 | 3.465 |
| `chi_2^(13)` | Y | 2.220e-15 | 31.464 | 31.490 | -0.0100 | -0.0013 | 0.065 | +0.0940 | 4.654 |
| `chi_4^(13)` | N | 2.442e-15 | 31.569 | 31.353 | -0.0498 | -0.0062 | 0.357 | +0.1482 | 3.664 |
| `chi_2^(17)` | Y | 3.331e-15 | 31.447 | 31.494 | +0.0037 | +0.0005 | 0.036 | +0.1102 | 4.840 |
| `chi_4^(17)` | N | 2.220e-15 | 31.633 | 31.072 | -0.0838 | -0.0105 | 0.719 | +0.1232 | 3.756 |
| **Real Mean** (`n=6`) | **Y** | `2.313e-15` | **31.673** | **31.492** | **-0.0403** | **-0.0050** | — | **+0.1222** | **4.685 (`1.291x`)** |
| **Quartic Mean** (`n=3`) | **N** | `2.294e-15` | **31.703** | **31.426** | **-0.0454** | **-0.0057** | — | **+0.1449** | **3.628** |

---

## 4. Track 6A-II: `q = 5` Pandey–Mehta Height Sweep & `QR* - NQR` Contrast

Full sweep across all `108` single-character runs and `27` family rows saved in [nt_conj6_track6a2_crossover.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6a2_crossover.csv) and [nt_conj6_track6a2_family.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6a2_family.csv).

### 4.1 Crossover Summary Across `M ∈ {512, 1024, 2048}`

| `M` | `split_all(t=0 -> t_max)` | `split_bulk(t=0 -> t_max)` | `t_c` (`split_all=0.5`) | `t_c` (`split_bulk=0.5`) | `t_c` (`<r>(chi_2)` mid) | `t_c` (`<I_2>(chi_2)` mid) | `t_c` (`bias_I2` half) | `bias_I2 (0 -> t_max)` | `bias_Sig (0 -> t_max)` |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 512 | `0.000 -> 24.768` | `0.000 -> 0.692` | 0.0509 | 4.3886 | 3.5456 | 1.8759 | 2.1708 | `+0.5076 -> +0.0384` | `+0.4363 -> +0.0562` |
| 1024 | `0.000 -> 79.722` | `0.000 -> 0.589` | 0.0025 | 7.5966 | 2.3387 | 1.8817 | 2.5578 | `+0.5420 -> +0.0789` | `+0.3781 -> -0.0236` |
| 2048 | `0.000 -> 80.904` | `0.000 -> 0.540` | 0.0048 | 9.4154 | 1.8015 | 2.0151 | 3.0835 | `+0.5447 -> +0.0995` | `+0.5528 -> +0.0777` |

### 4.2 Full Height Sweep at `M = 2048` (`F_Eratosthenes_SqrtN`, `q = 5` Family)

| `t_height` | `split_13_all` | `split_13_bulk` | `<r>(chi_0)` | `<r>(chi_2)` | `<r>(chi_4)` | `<r>(chi_4bar)` | `<I_2>(chi_2)` | `<I_2>(chi_4)` | `Sig(chi_2)` | `Sig(chi_4)` | `bias_I2` | `bias_Sig` | `bias_R4` | `bias_<r>` |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0.0000 | 0.0000 | 0.0000 | 0.5357 | 0.5172 | 0.6127 | 0.6127 | 3.299 | 2.210 | 1.994 | 0.888 | +0.5447 | +0.5528 | +0.5045 | -0.0478 |
| 0.0500 | 5.2310 | 0.0141 | 0.5359 | 0.5174 | 0.6132 | 0.6123 | 3.296 | 2.210 | 1.988 | 0.889 | +0.5430 | +0.5496 | +0.5000 | -0.0477 |
| 0.1500 | 15.6799 | 0.0421 | 0.5370 | 0.5186 | 0.6143 | 0.6118 | 3.279 | 2.210 | 1.958 | 0.892 | +0.5344 | +0.5337 | +0.4805 | -0.0472 |
| 0.3500 | 36.4362 | 0.0965 | 0.5421 | 0.5231 | 0.6162 | 0.6109 | 3.222 | 2.210 | 1.880 | 0.898 | +0.5060 | +0.4939 | +0.4233 | -0.0452 |
| 0.7500 | 76.6737 | 0.1938 | 0.5560 | 0.5351 | 0.6150 | 0.6076 | 3.085 | 2.210 | 1.702 | 0.898 | +0.4375 | +0.4038 | +0.3054 | -0.0381 |
| 1.5000 | 142.9884 | 0.3218 | 0.5754 | 0.5591 | 0.6060 | 0.5942 | 2.903 | 2.210 | 1.530 | 0.896 | +0.3461 | +0.3160 | +0.1856 | -0.0205 |
| 3.0000 | 215.1892 | 0.4112 | 0.5852 | 0.5893 | 0.5898 | 0.5917 | 2.760 | 2.209 | 1.369 | 0.919 | +0.2749 | +0.2137 | +0.1221 | -0.0007 |
| 6.0000 | 149.3249 | 0.4712 | 0.5876 | 0.5933 | 0.5903 | 0.5980 | 2.572 | 2.209 | 1.247 | 0.981 | +0.1817 | +0.1470 | +0.0509 | -0.0004 |
| 14.1347 | 80.9041 | 0.5398 | 0.5942 | 0.6007 | 0.5933 | 0.6088 | 2.408 | 2.208 | 1.068 | 0.887 | +0.0995 | +0.0777 | +0.0144 | -0.0001 |

*(Note: `d2_phi` Fourier bias `cooperon_bias_d2_phi` at `t = 0 -> 14.1347` shifts from `-0.3953 -> +0.0226` at `M = 512`, `-1.2483 -> -0.4375` at `M = 1024`, and `-1.5458 -> -0.9608` at `M = 2048` as time-reversal symmetry breaks in the real sub-sector.)*

---

## 5. Track 6B-1: Full Progression-Slice Tables (`H_eff^{(q, 1)}(0.5)`)

Full dataset recorded in [nt_conj6_track6b1_slices.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6b1_slices.csv) (`30` rows × `24` columns). `W5_core` is omitted (`None`) when `K < 64` so core statistics are only evaluated where `[25%, 75%]` contains sufficient bulk spacings (`d_active == K` across all 30 rows).

### 5.1 `Fixed_M1536` (`M = 1536`, `N = 3072`, `q = 1..96`)

| Weight | `q` | `K` | `E(H_SS)` (`+add`, `*mult`) | `comp` (`gcc`) | `<r> ± SE` | `<I_2> ± SE` | `W5_core ± SE` | `g_vel` | `Schur res` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `chi_4^(5)` | 1 | 1536 | 3800 (`+1535`, `*2265`) | 1 (1536) | `0.5955 ± 0.0108` | `2.202 ± 0.015` | `0.348 ± 0.025` | 0.1365 | 5.51e-15 |
| `chi_4^(5)` | 2 | 768 | 752 (`+0`, `*752`) | 280 (200) | `0.5798 ± 0.0072` | `2.155 ± 0.018` | `0.323 ± 0.041` | 0.1257 | 3.82e-15 |
| `chi_4^(5)` | 4 | 384 | 94 (`+0`, `*94`) | 303 (23) | `0.5888 ± 0.0154` | `2.117 ± 0.005` | `0.320 ± 0.052` | 0.1295 | 1.35e-14 |
| `chi_4^(5)` | 8 | 192 | 17 (`+0`, `*17`) | 176 (5) | `0.5900 ± 0.0357` | `2.109 ± 0.016` | `0.447 ± 0.181` | 0.1326 | 2.56e-14 |
| `chi_4^(5)` | 16 | 96 | 6 (`+0`, `*6`) | 90 (3) | `0.5490 ± 0.0520` | `2.108 ± 0.042` | `0.699 ± 0.746` | 0.1265 | 4.06e-15 |
| `chi_4^(5)` | **32** | **48** | **0 (`+0`, `*0`)** | **48 (1)** | `0.5931 ± 0.0645` | `2.061 ± 0.047` | — | **0.1428** | 4.26e-15 |
| `chi_4^(5)` | **48** | **32** | **0 (`+0`, `*0`)** | **32 (1)** | `0.5559 ± 0.0956` | `2.099 ± 0.053` | — | **0.1006** | 4.79e-15 |
| `chi_4^(5)` | **96** | **16** | **0 (`+0`, `*0`)** | **16 (1)** | `0.5100 ± 0.1837` | `2.281 ± 0.125` | — | **0.0634** | 4.17e-15 |
| `chiral_i` | 1 | 1536 | 4107 (`+1535`, `*2572`) | 1 (1536) | `0.6082 ± 0.0105` | `2.197 ± 0.015` | `0.359 ± 0.025` | 0.1619 | 5.54e-15 |
| `chiral_i` | 2 | 768 | 906 (`+0`, `*906`) | 227 (295) | `0.5974 ± 0.0167` | `2.137 ± 0.016` | `0.312 ± 0.030` | 0.1216 | 4.11e-15 |
| `chiral_i` | 4 | 384 | 171 (`+0`, `*171`) | 245 (42) | `0.5688 ± 0.0191` | `2.111 ± 0.009` | `0.420 ± 0.052` | 0.1374 | 1.35e-14 |
| `chiral_i` | 8 | 192 | 17 (`+0`, `*17`) | 176 (5) | `0.5965 ± 0.0304` | `2.105 ± 0.021` | `0.367 ± 0.054` | 0.1679 | 6.85e-15 |
| `chiral_i` | 16 | 96 | 6 (`+0`, `*6`) | 90 (3) | `0.6438 ± 0.0273` | `2.093 ± 0.027` | `0.424 ± 0.202` | 0.1656 | 6.23e-15 |
| `chiral_i` | **32** | **48** | **0 (`+0`, `*0`)** | **48 (1)** | `0.5860 ± 0.0512` | `2.118 ± 0.058` | — | **0.1680** | 5.95e-15 |
| `chiral_i` | **48** | **32** | **0 (`+0`, `*0`)** | **32 (1)** | `0.5934 ± 0.0640` | `2.098 ± 0.053` | — | **0.1712** | 9.53e-15 |
| `chiral_i` | **96** | **16** | **0 (`+0`, `*0`)** | **16 (1)** | `0.4824 ± 0.1483` | `1.796 ± 0.068` | — | **0.1868** | 3.29e-15 |

### 5.2 `Matched_K128` (`M = 128 * q`, Fixed `K = 128`, `q = 1..24`)

| Weight | `q` | `M` | `E(H_SS)` (`+add`, `*mult`) | `comp` (`gcc`) | `<r> ± SE` | `<I_2> ± SE` | `W5_core ± SE` | `g_vel` | `Schur res` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `chi_4^(5)` | 1 | 128 | 270 (`+127`, `*143`) | 1 (128) | `0.5700 ± 0.0219` | `2.110 ± 0.033` | `0.488 ± 0.514` | 0.2347 | 8.00e-16 |
| `chi_4^(5)` | 2 | 256 | 98 (`+0`, `*98`) | 57 (36) | `0.5802 ± 0.0450` | `2.100 ± 0.050` | `0.333 ± 0.288` | 0.1522 | 1.23e-15 |
| `chi_4^(5)` | 4 | 512 | 23 (`+0`, `*23`) | 108 (9) | `0.6780 ± 0.0315` | `2.131 ± 0.021` | `0.287 ± 0.273` | 0.1435 | 1.85e-14 |
| `chi_4^(5)` | 8 | 1024 | 11 (`+0`, `*11`) | 118 (5) | `0.6075 ± 0.0223` | `2.056 ± 0.016` | `0.341 ± 0.162` | 0.1246 | 1.24e-14 |
| `chi_4^(5)` | 12 | 1536 | 14 (`+0`, `*14`) | 115 (6) | `0.5947 ± 0.0463` | `2.077 ± 0.018` | `0.509 ± 0.201` | 0.1188 | 3.70e-14 |
| `chi_4^(5)` | 16 | 2048 | 8 (`+0`, `*8`) | 120 (3) | `0.5737 ± 0.0290` | `2.136 ± 0.019` | `0.370 ± 0.056` | 0.1253 | 6.09e-15 |
| `chi_4^(5)` | **24** | **3072** | **2 (`+0`, `*2`)** | **126 (2)** | `0.5955 ± 0.0516` | `2.128 ± 0.011` | `0.280 ± 0.092` | 0.1413 | 1.40e-14 |
| `chiral_i` | 1 | 128 | 295 (`+127`, `*168`) | 1 (128) | `0.6103 ± 0.0367` | `2.077 ± 0.021` | `0.304 ± 0.220` | 0.1890 | 7.58e-16 |
| `chiral_i` | 2 | 256 | 124 (`+0`, `*124`) | 47 (55) | `0.6676 ± 0.0307` | `2.113 ± 0.033` | `0.309 ± 0.135` | 0.2126 | 1.72e-15 |
| `chiral_i` | 4 | 512 | 49 (`+0`, `*49`) | 87 (17) | `0.6077 ± 0.0383` | `2.111 ± 0.026` | `0.218 ± 0.145` | 0.1927 | 3.72e-15 |
| `chiral_i` | 8 | 1024 | 11 (`+0`, `*11`) | 118 (5) | `0.5557 ± 0.0309` | `2.070 ± 0.030` | `0.314 ± 0.205` | 0.1584 | 3.80e-15 |
| `chiral_i` | 12 | 1536 | 14 (`+0`, `*14`) | 115 (6) | `0.5524 ± 0.0246` | `2.093 ± 0.022` | `0.395 ± 0.317` | 0.1754 | 4.96e-14 |
| `chiral_i` | 16 | 2048 | 8 (`+0`, `*8`) | 120 (3) | `0.5486 ± 0.0293` | `2.088 ± 0.019` | `0.310 ± 0.087` | 0.1767 | 5.47e-15 |
| `chiral_i` | **24** | **3072** | **2 (`+0`, `*2`)** | **126 (2)** | `0.5677 ± 0.0406` | `2.118 ± 0.017` | `0.451 ± 0.387` | 0.1224 | 5.95e-15 |

---

## 6. Track 6B-2: Cross-Residue ETH & Cauchy LDOS Equidistribution (`M = 1024..3072`)

Full dataset recorded in [nt_conj6_track6b2_equidist.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6b2_equidist.csv) (`90` rows × `20` columns).

### 6.1 Aggregate Contrast (`45` Runs per Weight Scheme)

| Scope (`n`) | `chi_4^(5)` `F_ETH` | `chi_4^(5)` `Sig_ETH` | `chi_4^(5)` `R_FG` (`max`) | `chiral_i` `F_ETH` | `chiral_i` `Sig_ETH` | `chiral_i` `R_FG` (`max`) |
|---|---|---|---|---|---|---|
| All 15 Moduli (`45`) | `[0.876, 1.221]` | `[0.940, 1.060]` | `max = 1.6354` | `[0.890, 1.186]` | `[0.941, 1.017]` | `max = 18.6265` |
| Prime Moduli `{3,5,7,11,13,47,97,199}` (`24`) | `0.9915` (`[0.876, 1.066]`) | — | — | `1.0015` (`[0.890, 1.063]`) | — | — |
| Composite `{12,24,30,60,120}` (`15`) | `1.1663` (`[1.105, 1.221]`) | — | — | `1.1445` (`[1.102, 1.186]`) | — | — |
| `q <= sqrt(2M)` (`34`) | — | `mean 0.9773` | `0.2361` (`1.6354`) | — | `mean 0.9788` | `1.4955` (`18.6265`) |
| `q > sqrt(2M)` (`11`) | — | `mean 0.9736` | `0.1688` (`0.4207`) | — | `mean 0.9679` | `0.3056` (`0.7517`) |

### 6.2 Complete 15-Modulus Comparison at `M = 3072` (`N = 6144`, `sqrt(2M) = 78.38`)

| `q` | `phi(q)` | `<=sqrt(2M)` | `chi_4^(5)` `F_ETH ± SE` (`F_a1`) | `chi_4^(5)` `Sig_ETH` | `chi_4^(5)` `R_FG` | `chi_4^(5)` `pm1_z` | `chiral_i` `F_ETH ± SE` (`F_a1`) | `chiral_i` `Sig_ETH` | `chiral_i` `R_FG` | `chiral_i` `pm1_z` |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 3 | 2 | Y | `0.897 ± 0.001` (`0.897`) | `0.963 ± 0.006` | 0.0026 | — | `0.944 ± 0.003` (`0.941`) | `1.003 ± 0.003` | 0.0000 | — |
| 4 | 2 | Y | `0.994 ± 0.009` (`1.003`) | `0.993 ± 0.005` | 0.0151 | — | `1.039 ± 0.029` (`1.009`) | `1.017 ± 0.018` | 0.1509 | — |
| **5** | **4** | Y | `0.937 ± 0.009` (`0.929`) | `0.985 ± 0.011` | **0.0007** | **+0.021** | `0.951 ± 0.021` (`0.928`) | `0.962 ± 0.021` | **18.6265** | **+7.475** |
| 7 | 6 | Y | `0.940 ± 0.019` (`0.918`) | `0.963 ± 0.014` | 1.6354 | -0.774 | `0.974 ± 0.014` (`0.972`) | `0.976 ± 0.012` | 0.9740 | -0.734 |
| 8 | 4 | Y | `1.077 ± 0.002` (`1.076`) | `0.991 ± 0.003` | 0.0240 | +0.032 | `1.042 ± 0.008` (`1.032`) | `0.969 ± 0.009` | 0.0716 | +0.032 |
| 11 | 10 | Y | `0.992 ± 0.014` (`1.042`) | `0.976 ± 0.014` | 0.8367 | -0.041 | `0.995 ± 0.010` (`1.033`) | `0.972 ± 0.006` | 0.2837 | +0.023 |
| 12 | 4 | Y | `1.111 ± 0.018` (`1.155`) | `0.960 ± 0.013` | 0.2268 | -0.804 | `1.111 ± 0.004` (`1.122`) | `0.971 ± 0.002` | 0.1216 | -0.237 |
| 13 | 12 | Y | `1.012 ± 0.016` (`1.099`) | `0.987 ± 0.007` | 0.4463 | +0.465 | `0.998 ± 0.011` (`1.013`) | `0.961 ± 0.009` | 0.1228 | +0.093 |
| 24 | 8 | Y | `1.153 ± 0.017` (`1.192`) | `0.966 ± 0.015` | 0.1753 | -0.540 | `1.119 ± 0.011` (`1.087`) | `0.952 ± 0.014` | 0.1273 | -0.114 |
| **30** | **8** | Y | `1.144 ± 0.029` (`1.289`) | `0.954 ± 0.014` | 0.0301 | -0.210 | `1.140 ± 0.030` (`1.244`) | `0.957 ± 0.013` | **3.0051** | +1.106 |
| 47 | 46 | Y | `1.052 ± 0.007` (`1.193`) | `0.974 ± 0.006` | 0.0694 | +0.446 | `1.061 ± 0.007` (`1.120`) | `0.980 ± 0.006` | 0.0599 | +0.397 |
| **60** | **16** | Y | `1.174 ± 0.013` (`1.298`) | `0.962 ± 0.010` | 0.0727 | -0.373 | `1.186 ± 0.020` (`1.335`) | `0.985 ± 0.009` | **1.4519** | +0.610 |
| 97 | 96 | N | `1.056 ± 0.004` (`1.136`) | `0.968 ± 0.004` | 0.0814 | -0.403 | `1.058 ± 0.005` (`1.152`) | `0.968 ± 0.004` | 0.0727 | -0.200 |
| 120 | 32 | N | `1.195 ± 0.009` (`1.287`) | `0.973 ± 0.007` | 0.1021 | -0.425 | `1.177 ± 0.014` (`1.330`) | `0.972 ± 0.008` | 0.7517 | +0.383 |
| 199 | 198 | N | `1.063 ± 0.004` (`1.234`) | `0.967 ± 0.003` | 0.1672 | +0.639 | `1.063 ± 0.004` (`1.154`) | `0.966 ± 0.003` | 0.1277 | +0.410 |

### 6.3 Scale Dependence of Selected Moduli (`q ∈ {5, 7, 30, 60}`, `M = 1024 -> 2048 -> 3072`)

| Weight | `q` | `M = 1024` (`R_FG`, `pm1_z`, `F_ETH`) | `M = 2048` (`R_FG`, `pm1_z`, `F_ETH`) | `M = 3072` (`R_FG`, `pm1_z`, `F_ETH`) |
|---|---:|---|---|---|
| `chi_4^(5)` | 5 | `0.1189`, `-0.296`, `0.964` | `0.0164`, `+0.176`, `0.975` | `0.0007`, `+0.021`, `0.937` |
| `chi_4^(5)` | 7 | `0.6082`, `-0.732`, `0.937` | `1.2168`, `-1.033`, `0.941` | `1.6354`, `-0.774`, `0.940` |
| `chi_4^(5)` | 30 | `0.0567`, `-0.066`, `1.183` | `0.0716`, `+0.394`, `1.182` | `0.0301`, `-0.210`, `1.144` |
| `chi_4^(5)` | 60 | `0.1031`, `+0.286`, `1.201` | `0.1242`, `+0.196`, `1.199` | `0.0727`, `-0.373`, `1.174` |
| `chiral_i` | **5** | **`6.9060`, `+4.549`, `0.924`** | **`12.6860`, `+6.162`, `0.979`** | **`18.6265`, `+7.475`, `0.951`** |
| `chiral_i` | 7 | `0.2327`, `-0.448`, `0.955` | `0.7710`, `-0.958`, `0.988` | `0.9740`, `-0.734`, `0.974` |
| `chiral_i` | **30** | `0.8704`, `+0.829`, `1.161` | `1.6858`, `+1.118`, `1.156` | `3.0051`, `+1.106`, `1.140` |
| `chiral_i` | **60** | `0.4877`, `+0.884`, `1.134` | `0.8637`, `+0.681`, `1.176` | `1.4519`, `+0.610`, `1.186` |

*(At `M = 3072` under `chiral_i`, `ldos_all_mean = 0.132842`, `ldos_pm1_mean = 0.139366` vs. `ldos_interior_mean = 0.126938` for `q = 5`, whereas under `chi_4^(5)`, `ldos_all_mean = 0.136318`, `ldos_pm1_mean = 0.136341`, `ldos_interior_mean = 0.136305`.)*

---

## 7. Hardware, Numerical Accuracy & Clean-Room Hygiene Audit

1. **Runtime & Peak RSS ([nt_conj6_cooperon.json](file:///home/tryggth2009/prob-graph/logs/timings/nt_conj6_cooperon.json), [nt_round4_run.log](file:///home/tryggth2009/prob-graph/logs/nt_round4_run.log)):**
   - Total wall time: **`765.8703s`** (`track6a1: 152.9143s`, `track6a2: 454.1265s`, `track6b1: 107.4403s`, `track6b2: 51.3876s`).
   - Peak resident set size (`VmHWM`): **`1597.6445 MiB`** (~`1.60 GB`), exceeding the plan's original `< 900 MB` soft target while staying well below the `4.8 GB` host RAM ceiling with **zero OOM** and **zero convergence/accuracy loss**. Inspection of [cooperon.rs](file:///home/tryggth2009/prob-graph/src/nt_carry/cooperon.rs), [linalg.rs](file:///home/tryggth2009/prob-graph/src/core/linalg.rs), and [sparse_schur.rs](file:///home/tryggth2009/prob-graph/src/nt_carry/sparse_schur.rs) accounts for this directly: at `M = 3072` (where each dense `3072 × 3072` `c64` matrix occupies `144 MiB`), `evaluate_track6b2_for_model` keeps `schur` (`sigma_dr`) live while `consume_and_sort_evd` holds `h_eff`, `self_adjoint_eigen(Side::Lower)` (`evd.U()` + internal decomposition buffers), `verify_evd_c64` (`a * u` and `u.adjoint() * u`), and sorted `vecs = Mat::<c64>::zeros(dim, dim)` co-resident prior to `drop(evd)`, alongside prior sparse LU fill-in from `compute_sparse_schur_with_chunk` and retained multi-threaded Rayon/glibc allocator arenas. Under Plan Mode Option A, this already-verified run was accepted without modifying frozen code.
2. **Numerical Precision Across All Tracks:**
   - Track 6A-I (`27` runs): `schur_rel_residual <= 1.143e-14`, `evd_rel_residual <= 6.374e-15`, `evd_ortho_err <= 2.400e-13`; `D3` Cayley `U_{1/2}^n` unitarity drift `<= 3.331e-15`.
   - Track 6A-II (`108` runs): `schur_rel_residual <= 9.356e-15`, `evd_rel_residual <= 6.479e-15`, `evd_ortho_err <= 2.409e-13`.
   - Track 6B-1 (`30` runs): `schur_rel_residual <= 4.961e-14`, `evd_rel_residual <= 6.322e-15`, `evd_ortho_err <= 1.824e-13`.
3. **Artifact & Integrity Gates:**
   - Primary JSON: [nt_conj6_cooperon_metrics.json](file:///home/tryggth2009/prob-graph/results/nt_conj6_cooperon_metrics.json) (`0` timing/RSS keys, `0` `NaN`/`Inf`).
   - All 5 RFC-4180 CSVs verified clean (`0` `NaN`/`Inf`): [nt_conj6_track6a1_table.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6a1_table.csv) (`27 × 42`), [nt_conj6_track6a2_crossover.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6a2_crossover.csv) (`108 × 17`), [nt_conj6_track6a2_family.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6a2_family.csv) (`27 × 26`), [nt_conj6_track6b1_slices.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6b1_slices.csv) (`30 × 24`), and [nt_conj6_track6b2_equidist.csv](file:///home/tryggth2009/prob-graph/results/nt_conj6_track6b2_equidist.csv) (`90 × 20`).
   - `grep ' results/' SHA256SUMS.txt | sha256sum -c -`: **43/43** `v4.0.0` `results/` entries `OK`.
   - Protected Round 1–3 artifacts and frozen `src/core/`, `src/part1..4/` modules remain 100% untouched.
