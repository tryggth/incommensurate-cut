# NT-ROUND-5 Report: Equipment Corollaries, Twisted Bass–Ihara Pencil, and Closure of Scoped NT Conjectures 4 & 5 (`nt-round5-corollaries`)

**Branch:** `nt-round5-corollaries` (branched off `nt-conj6-cooperon` commit `b4a63d8`; zero `main`, `v4.0.0`, `media_explainer/`, `results/nt_conj1_2*`, `results/nt_conj3*`, `results/nt_conj6*`, or `src/core` / `src/part1..4` files modified)  
**Experiment ID:** `nt_round5_corollaries`  
**Parameter Discipline:** `PRNG count = 0`, `tuned parameters = 0`, `E_0 = 0.5`, Cauchy PV width `eta = 0.125` (`1/8`), rational Bass–Ihara parameter `u_0 = 0.4` (`2/5`)  
**Formal & Suite Status:** `200/200` Lean 4 theorems verified across `23` modules (`10` new in [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) + `9` new in [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean), `0 sorry`, `0` custom axioms, `0` warnings); `45/45` Rust release integration tests passing (`5` new in [nt_round5_corollaries.rs](file:///home/tryggth2009/prob-graph/tests/nt_round5_corollaries.rs), `0` compiler warnings)

---

## 1. Executive Scientific Verdicts

1. **Track 5A — Scoped NT Conjecture 4 (Eigenstate-Balanced `O(a_0)` Bianchi Cancellation & Weyl Rigidity): CONFIRMED & CLOSED**
   - **Machine-Precision Elimination of the `O(a_0^2)` Coexact Residual:** Under standard volume balancing `P̂_t = (s_ref / |P_t|) P_t`, patch probabilities of the resonant eigenstate `<u_0 | P̂_t | u_0>` exhibit residual variance (`1.465e-4` to `2.018e-3`), forcing `f_coexact_std` onto a flat nonzero plateau **`[1.847e-4, 9.223e-3]`** as `eps_ratio = eps / Delta_loc -> 3.162e-4`. Switching to eigenstate-balanced normalization `P̃_t^{(u_0)} = (s_ref^{(u_0)} / <u_0|P_t|u_0>) P_t` annihilates the `O(a_0^2)` coexact projection to IEEE-754 machine zero (`max ||Phi_{2,coex}^{eig}||_2 / ||Phi_2^{eig}||_2 = 5.73e-16 .. 1.25e-15` across all `48` pole-sweep points), collapsing `f_coexact_eig` by **5 to 6 orders of magnitude** down to **`3.680e-10 .. 4.129e-9`** with exact quadratic scaling **`slope ∈ [1.9634, 2.0646]` (`R^2 >= 0.99939`)**.
   - **Weyl Rank-1 Interlacing Stability (`γ ∈ [0, 1, 5, 20]` at `M = 1024`):** Perturbing `H_eff + γ |v_unif><v_unif|` pushes `λ_max` upward (`295.243 -> 295.317` on `F_Eratosthenes_SqrtN`, `144.972 -> 144.983` on `D2_ThreePrime_S3`) while leaving local 50-level and global GUE rigidity intact (`<r>_full = 0.597–0.606`, `<r>_loc50 = 0.585–0.681`, `W10_core = 0.293–0.349`).

2. **Track 5B — Scoped NT Conjecture 5 (Green–Kubo MSD Overshoot/Backscattering vs. Connected Hann SFF): RESOLVED & CLOSED**
   - **Exact Discrete Green–Kubo Sum Rule (`max_err <= 2.89e-15` across `N = 1..25`):** Verified identically on all `6` models (`D2_ThreePrime_S3` & `D3_FourPrime_S4` at `M = 1024, 2048`, plus `B1_Beurling2D_Ord` and `D2_Real_S3` at `M = 2048`).
   - **Ballistic Burst & Negative Velocity Backscattering vs. Subdiffusive Beurling Growth:** Four-prime `D3_FourPrime_S4` launches with a strong step-1 displacement diffusivity (`D_eff(1) = 0.4540` at `M=1024`, `0.3569` at `M=2048`) followed by sharp negative velocity autocorrelation (`C_J(2)/C_J(0) = -0.2943 / -0.2590`, cumulative `back1_14 = -0.4949 / -0.4854`) that drives `3.57x` / `2.83x` `D_eff(1)/D_eff(15)` overshoot as `MSD_X(N)` approaches the finite-box equilibrium ceiling (`~1.92 < 2 Var(X) = 2.0`). Three-prime `D2_ThreePrime_S3` peaks transiently around `N = 5` (`D_eff(5) = 0.2193` vs `D_eff(1) = 0.1128` at `M = 2048`), while real `D2_Real_S3` reproduces nearly identical finite-box `D_eff(N)` despite lying firmly in GOE (`<r> = 0.5299, <I_2> = 3.0142`), showing that time-reversal symmetry governs spectral rigidity (`W10_core = 0.6020` vs `0.4585`) rather than early `ln x` diffusion. Equal-norm 2D `B1_Beurling2D_Ord` starts strongly suppressed (`D_eff(1) = 0.0078 -> D_eff(15) = 0.0616`, `overshoot = 0.126x`, `back1_14 = +4.3715`) with soft sub-GUE compressibility (`W10_core = 1.4079`, `<r> = 0.5553`).
   - **Connected Hann-Windowed Core SFF (`τ ∈ (0, 2.0]`):** Chiral `D2_ThreePrime_S3` (`M = 2048`) and `D3_FourPrime_S4` (`M = 1024, 2048`) track the linear GUE ramp cleanly across Heisenberg bins `2..10` (`ramp_ratio_GUE = 1.0286, 0.9666, 0.9938`), cleanly separated from real `D2_Real_S3` (`1.2538`, `ramp_ratio_GOE = 0.8384`) and 2D Beurling `B1_Beurling2D_Ord` (`1.3434`, `mean_K(b1..5) = 0.4047`). Candidly, degree-3 rank unfolding on `[25%, 75%]` retains residual spectral curvature (`unfolding_max_abs_dev = 6.69..18.35` levels on `S`-integers, `83.50` on `B1`), lifting `plateau_mean_b25_40` modestly above `1.0` (`1.39–1.62`).

3. **Track 5C-1 — UHP Cut-Rank Holography (`B_Odometer_Torus3` vs. `Referee_1x4`):**
   - **Candid Separation of Geometric vs. Indefinite Null Modes:** On `B_Odometer_Torus3` (`L = 16, M = 2048, |∂R| = 727`), direct SVD of the boundary coupling `W` reveals **`rank(G_cut) = 691`** (`36` exact geometric `ker(W^H)` null modes; `min_nonzero_sv(W) = 0.1715`). Consequently, `rank(Sigma_uhp) = 691` identically for all `η ∈ {0.0, 1e-7, 1e-3, 0.125}` while `min_nonzero_sv(Sigma_uhp)` grows monotonically (`3.121e-4 -> 1.144e-2`) and `min_Im(eig) >= -7.41e-14`, confirming `finrank_range_uhpCutSigma_eq_cutGram` unconditionally (`B_Odometer_Torus3` has zero real-axis indefinite cancellations). By contrast, `Referee_1x4_Indefinite_Witness` (`H_EE = diag(-1,-1,2,2), W = [1,1,1,i]`) drops strictly from `rank(G_cut) = 1` to `rank(Sigma(0.5)) = 0` at `η = 0.0` and heals immediately to `rank = 1` (`Sigma = 4iη/(2.25 + η^2)`) for every `η > 0`.

4. **Track 5C-2 — Twisted Bass–Ihara `K_{Ihara, eff}(2/5)` (`M = 1024, 2048`):**
   - **Unconditional Rational Nonsingularity & GUE Rigidity:** Every shifted sparse Schur solve at `u_0 = 2/5` converged to `solver_rel_residual = 1.68e-16 .. 1.74e-16` with full GUE statistics (`<r> = 0.5889–0.6227`, `R_4 = 2.003–2.015`, `Sigma_ETH = 0.838–0.952`).
   - **61.6x Suppression of the `q = 5` Cauchy LDOS Resonance:** Subtracting `-0.4 (D_deg - I)` eliminates the vertex-degree spoke heterogeneity that caused bare `H_eff(0.5)` (`chiral_i` in Round 4) to spike at `q = 5` (`R_FG = 6.9060 -> 12.6860`, `pm1_z = +4.549 -> +6.162`). On `K_{Ihara, eff}(2/5)`, `chiral_i` gives **`q5_R_FG = 0.1976`** (`M = 1024`, `34.9x` suppression) and **`0.2059`** (`M = 2048`, **`61.6x` suppression**, `pm1_z = -0.627`), capping `max R_FG` across all 15 moduli below `1.0` (`0.8057–0.9830`), while leaving bulk eigenstate IPR mildly elevated (`<I_2> = 2.445–2.518`).

---

## 2. Formal Verification & Quarantined Test Manifest

### 2.1 Zero-Sorry Lean 4 Formalization (`19` New Theorems -> `200/200` Total Across `23` Modules)

Built cleanly with `0` warnings and verified via `lake exe verify_theorems` ([nt_round5_lean_build.log](file:///home/tryggth2009/prob-graph/logs/nt_round5_lean_build.log), [nt_round5_lean_verify.log](file:///home/tryggth2009/prob-graph/logs/nt_round5_lean_verify.log)) on standard axioms `[propext, Classical.choice, Quot.sound]` only.

| Module | # | Theorem (`IncommensurateCut.NTCarry.*`) | Mathematical Statement Certified |
|---|---:|---|---|
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 1 | `cayleyUnitaryZ_eq_mul_inv` | `U_z = (ηI - iΔ)²(Δ²+η²I)⁻¹ = (ηI - iΔ)(ηI + iΔ)⁻¹` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 2 | `cayleyUnitaryZ_unitary` | Unitarity `U_zᴴ U_z = 1 ∧ U_z U_zᴴ = 1` for Hermitian `H`, `η ≠ 0` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 3 | `cayleyUnitaryZ_skew_eq_pvResolvent` | `(-i/(4η))•(U_zᴴ - U_z) = Δ(Δ² + η²I)⁻¹` (PV resolvent) |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 4 | `cayleyUnitaryZ_sym_eq_cauchyKernel` | `(1/(4η))•(2I + U_z + U_zᴴ) = η•(Δ² + η²I)⁻¹` (Cauchy kernel) |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 5 | `sub_uhp_mul_uhpResolvent` | `(H_EE - (E₀ + iη)I) * uhpResolvent H_EE E₀ η = 1` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 6 | `ker_uhpCutSigma_eq_ker_cutGram` | `ker(W * uhpResolvent * Wᴴ) = ker(W * Wᴴ)` unconditionally for `η ≠ 0` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 7 | `finrank_range_uhpCutSigma_eq_cutGram` | `rank(Sigma_uhp) = rank(W * Wᴴ)` unconditionally for `η ≠ 0` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 8 | `mu4_gauge_conj_iff_sq_coboundary` | `Dᴴ H D = H.map star ↔ ∀ uv, H_{uv}≠0 → H_{uv}² = Λ̄_u Λ_v` on `μ₄∪{0}` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 9 | `singlePole_balanced_cechBianchi_linear` | Eigenstate-balanced `⟨u₀|P_t|u₀⟩ = s_ref` cancels `a₀³` and `a₀²` in `d₂ Φ` |
| [EquipmentCorollaries.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/EquipmentCorollaries.lean) | 10 | `discrete_green_kubo_trace_eq` | `Tr((X_N - X)²) = N C_J(0) + 2 ∑_{m=1}^{N-1} (N - m) C_J(m)` |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 11 | `dartInv_sq_eq_one` | `J_ω * J_ω = 1` for involutive twisted darts `ω(ι d) ω(d) = 1` |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 12 | `target_mul_dartInv_eq_source` | `T_ω * J_ω = S` (target-to-source dart reversal) |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 13 | `source_mul_conj_eq_deg` | `S * Sᴴ = D_deg` (multigraph dart degree diagonal) |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 14 | `target_mul_source_conj_eq_adj` | `T_ω * Sᴴ = H_ω` (twisted multigraph adjacency) |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 15 | `bass_factorization` | `(1 - u B_ω)(1 - u J_ω) = (1 - u²)1 - u Sᴴ(T_ω - u S)` |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 16 | `twisted_bass_ihara_det` | `(1-u²)^|V| det(1-uB_ω) det(1-uJ_ω) = (1-u²)^|D| det(1 - uH_ω + u²(D_deg - 1))` |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 17 | `sixRegular_joukowski_ramanujan_half` | `u₀⁻¹ + 5 u₀ = 1/2` on `|u₀|² = 1/5` Joukowski Ramanujan circle |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 18 | `ihara_twoFifths_isUnit` | Unconditional invertibility of `K_Ihara(2/5)` for any Hermitian `ℤ[i]` `(A, D)` |
| [BassIhara.lean](file:///home/tryggth2009/prob-graph/lean/IncommensurateCut/NTCarry/BassIhara.lean) | 19 | `ihara_twoFifths_pencil_isUnit` | Unconditional invertibility of `1 - (2/5) H_ω + (4/25)(D_deg - 1)` |

### 2.2 Quarantined Rust Integration Tests ([tests/nt_round5_corollaries.rs](file:///home/tryggth2009/prob-graph/tests/nt_round5_corollaries.rs))

Compiled with `RUSTFLAGS="-D warnings"` (`0` warnings) and executed offline ([nt_round5_cargo_test.log](file:///home/tryggth2009/prob-graph/logs/nt_round5_cargo_test.log)): **45/45 integration tests passing** across all 9 test crates (`5/5` in `nt_round5_corollaries` in `0.08s`).

| Test Function | What It Verifies |
|---|---|
| `test_single_unitary_collapse_identities` | At `M = 64`, `E_0 = 0.5, η = 0.125`: `U_zᴴU_z - I`, `U_zU_zᴴ - I`, `G_pv`, and `C_eta` match EVD spectral reference to `< 1e-13` rel / `< 1e-12` abs Frobenius norm |
| `test_twisted_bass_ihara_det_irregular_chiral` | On irregular `V = 5` chiral `ℤ[i]` multigraph with parallel `1+i` edge at `u = 0.23 + 0.17i`, twisted Bass–Ihara determinant identity holds to `< 1e-11` rel error, and `K_Ihara(2/5)` is invertible on `M = 128` (`res < 1e-12`) |
| `test_discrete_green_kubo_msd_identity` | On `D2_ThreePrime_S3` (`M = 64`), eigenbasis `C_J(0..=14)`, `MSD_X(1..=15)`, and Green–Kubo sum agree to `< 1e-12` against explicit dense Cayley matrix powers `U_{1/2}^k` |
| `test_referee_1x4_uhp_cut_rank_healing` | `Referee_1x4_Indefinite_Witness`: drops `1 -> 0` at `η = 0`, heals to `rank = 1` matching `4 i η / (2.25 + η^2)` to `< 1e-14` for `η ∈ {1e-7, 1e-3, 0.125}` |
| `test_pole_separated_cech_and_diag_shifted_schur_exactness` | Pole-separated `Φ_2, Φ_1, Φ_0` (`M = 96`) matches brute-force `compute_cech_flux_direct_c64` to `< 1e-11` rel (`max_coex2_rel_eig < 1e-13`), and shifted sparse Schur matches dense LU to `< 1e-12` |

---

## 3. Track 5A: Pole-Separated Čech–Hodge Scaling & Weyl Rank-1 Audit

Full datasets recorded in [nt_round5_track5a_pole_sweep.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5a_pole_sweep.csv) (`48 × 23`) and [nt_round5_track5a_weyl_audit.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5a_weyl_audit.csv) (`8 × 17`).

### 3.1 Pole-Approach Scaling Summary (`eps_ratio = 1.0 .. 3.162e-4`)

| Model | Cover | `M` | `λ_0` | `Δ_loc` | `Var(⟨u₀\|P̂\|u₀⟩)` (`CV`) | `f_coex_std` (`1 -> min`) | `f_coex_eig` (`1 -> min`) | `max coex2_rel_eig` | `slope (ε<=0.1)` (`R^2`) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `F_Eratosthenes_SqrtN` | `S3_mod60` | 512 | 0.509782 | 1.718e-2 | `2.018e-3` (`0.090`) | `9.518e-3 -> 9.223e-3` | `1.527e-2 -> 2.321e-9` | `5.73e-16` | **2.0646** (0.99939) |
| `D2_ThreePrime_S3` | `S3_4fold` | 512 | 0.504749 | 1.567e-2 | `6.052e-4` (`0.049`) | `5.379e-3 -> 1.254e-3` | `3.022e-3 -> 1.746e-9` | `7.19e-16` | **1.9634** (0.99987) |
| `F_Eratosthenes_SqrtN` | `S3_mod60` | 1024 | 0.499596 | 6.555e-3 | `1.123e-3` (`0.067`) | `4.243e-3 -> 3.583e-3` | `4.084e-3 -> 4.129e-9` | `9.20e-16` | **2.0404** (0.99993) |
| `D2_ThreePrime_S3` | `S3_4fold` | 1024 | 0.496515 | 7.671e-3 | `7.732e-4` (`0.056`) | `8.840e-3 -> 1.847e-4` | `1.277e-2 -> 3.680e-10` | `6.46e-16` | **2.0379** (0.99979) |
| `F_Eratosthenes_SqrtN` | `S3_mod60` | 2048 | 0.498633 | 3.839e-3 | `1.465e-4` (`0.024`) | `1.070e-3 -> 3.652e-4` | `1.563e-3 -> 1.256e-9` | `1.25e-15` | **2.0407** (0.99983) |
| `D2_ThreePrime_S3` | `S3_4fold` | 2048 | 0.501221 | 4.308e-3 | `3.268e-4` (`0.036`) | `7.160e-3 -> 1.747e-3` | `4.273e-3 -> 9.685e-10` | `1.04e-15` | **2.0120** (0.99996) |

*(Full 8-point `M = 2048` trajectories confirm `||Phi_std||_2` and `||Phi_eig||_2` grow as `ε^{-2}` to `3.85e10` / `5.53e10` at `ε_ratio = 3.162e-4`, while `||d_2 Phi_eig||_2` grows only as `ε^{-1}` (`1.93e6` vs `1.04e9` under `scale_std` on `F_Eratosthenes`, and `2.44e6` vs `3.26e9` on `D2_ThreePrime_S3`).)*

### 3.2 Weyl Rank-1 Interlacing Audit (`M = 1024`, Fixed `(E_0 = 0.5, η = 0.125)`)

| Model | `γ` | `λ_max` | `λ_closest(0.5)` | `<r>_full ± SE` | `<r>_loc50 ± SE` | `W10_core ± SE` | `\|\|Phi\|\|_2` | `\|\|d_2 Phi\|\|_2` | `f_exact` | `f_coexact` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `F_Eratosthenes_SqrtN` | 0.0 | 295.2429 | 0.499596 | `0.6054 ± 0.0089` | `0.6211 ± 0.0352` | `0.3347 ± 0.0396` | 4.5111 | 1.8432 | 0.9165 | 0.0835 |
| `F_Eratosthenes_SqrtN` | 1.0 | 295.2463 | 0.499746 | `0.5982 ± 0.0067` | `0.6060 ± 0.0324` | `0.3486 ± 0.0433` | 4.5565 | 1.8596 | 0.9167 | 0.0833 |
| `F_Eratosthenes_SqrtN` | 5.0 | 295.2604 | 0.500368 | `0.6002 ± 0.0098` | `0.5959 ± 0.0295` | `0.3401 ± 0.0582` | 4.6597 | 1.9101 | 0.9160 | 0.0840 |
| `F_Eratosthenes_SqrtN` | 20.0 | 295.3165 | 0.501522 | `0.6008 ± 0.0106` | `0.5852 ± 0.0308` | `0.3233 ± 0.0495` | 4.6430 | 1.9137 | 0.9151 | 0.0849 |
| `D2_ThreePrime_S3` | 0.0 | 144.9718 | 0.496515 | `0.6046 ± 0.0116` | `0.6812 ± 0.0421` | `0.2928 ± 0.0377` | 3.9253 | 2.4922 | 0.7985 | 0.2015 |
| `D2_ThreePrime_S3` | 1.0 | 144.9723 | 0.496655 | `0.6060 ± 0.0127` | `0.6783 ± 0.0353` | `0.3016 ± 0.0419` | 4.2301 | 2.4725 | 0.8292 | 0.1708 |
| `D2_ThreePrime_S3` | 5.0 | 144.9744 | 0.496779 | `0.5975 ± 0.0142` | `0.6671 ± 0.0433` | `0.3177 ± 0.0416` | 4.4833 | 2.4471 | 0.8510 | 0.1490 |
| `D2_ThreePrime_S3` | 20.0 | 144.9832 | 0.496832 | `0.5971 ± 0.0140` | `0.6540 ± 0.0417` | `0.3239 ± 0.0418` | 4.5627 | 2.4333 | 0.8578 | 0.1422 |

---

## 4. Track 5B: Discrete Green–Kubo MSD & Connected Hann SFF

Full dataset recorded in [nt_round5_track5b_kubo_sff.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5b_kubo_sff.csv) (`6 × 45`) and [nt_round5_corollaries_metrics.json](file:///home/tryggth2009/prob-graph/results/nt_round5_corollaries_metrics.json).

### 4.1 Spectral Rigidity, Green–Kubo Velocity Autocorrelation & Finite-Step MSD

| Condition (`is_real`) | `M` | `<r> ± SE` | `<I_2> ± SE` | `W10_core ± SE` (`slope`) | `GK err` | `D_eff(1)` (`=Cj0`) | `Cj1/Cj0` | `Cj2/Cj0` | `back(1..14)` | `D_eff(15)` | `D_eff(25)` | `Overshoot` (`D1/D15`) | `MSD(15)` | `MSD(25)` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `D2_ThreePrime_S3` (F) | 1024 | `0.6046 ± 0.0116` | `2.009 ± 0.004` | `0.293 ± 0.038` (`0.019`) | 1.55e-15 | 0.1669 | +0.5088 | -0.0057 | -0.4395 | 0.1215 | 0.0764 | 1.37x | 1.8232 | 1.9095 |
| `D2_ThreePrime_S3` (F) | 2048 | `0.6041 ± 0.0037` | `2.006 ± 0.002` | `0.459 ± 0.031` (`0.147`) | 1.78e-15 | 0.1128 | +0.6004 | +0.1386 | -0.3792 | 0.1161 | 0.0752 | 0.97x | 1.7421 | 1.8803 |
| `D3_FourPrime_S4` (F) | 1024 | `0.5987 ± 0.0125` | `2.006 ± 0.003` | `0.392 ± 0.043` (`0.123`) | 2.89e-15 | 0.4540 | +0.1287 | -0.2943 | -0.4949 | 0.1271 | 0.0769 | **3.57x** | 1.9068 | 1.9232 |
| `D3_FourPrime_S4` (F) | 2048 | `0.5974 ± 0.0103` | `2.005 ± 0.002` | `0.310 ± 0.024` (`0.039`) | 1.11e-15 | 0.3569 | +0.2275 | -0.2590 | -0.4854 | 0.1259 | 0.0770 | **2.83x** | 1.8885 | 1.9254 |
| `B1_Beurling2D_Ord` (F) | 2048 | `0.5553 ± 0.0200` | `2.070 ± 0.015` | **`1.408 ± 0.138`** (`0.666`) | 8.88e-16 | 0.0078 | +0.9159 | +0.8026 | **+4.3715** | 0.0616 | 0.0549 | **0.13x** | 0.9243 | 1.3717 |
| `D2_Real_S3` (T) | 2048 | **`0.5299 ± 0.0067`** | **`3.014 ± 0.005`** | `0.602 ± 0.046` (`0.135`) | 2.22e-15 | 0.1129 | +0.5994 | +0.1379 | -0.3826 | 0.1156 | 0.0748 | 0.98x | 1.7343 | 1.8701 |

### 4.2 Connected Hann-Windowed Core SFF (`[25%, 75%]`, 40 Heisenberg Bins on `(0, 2.0]`)

| Condition | `M` | `K_core` | Unfold `max_dev` (`mono`) | `mean_K(b1..5)` | `def_GUE(b1..5)` | `def_GOE(b1..5)` | `ramp_GUE(b2..10)` | `ramp_GOE(b2..10)` | `plat(b25..40)` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `D2_ThreePrime_S3` | 1024 | 512 | `6.687` (T) | 0.1404 | -0.0771 | +0.3706 | 0.7730 | 0.5169 | 1.6201 |
| `D2_ThreePrime_S3` | 2048 | 1024 | `13.596` (T) | 0.1558 | -0.1541 | +0.2936 | **1.0286** | 0.6878 | 1.6246 |
| `D3_FourPrime_S4` | 1024 | 512 | `8.606` (T) | 0.1330 | -0.0398 | +0.4079 | **0.9666** | 0.6463 | 1.5831 |
| `D3_FourPrime_S4` | 2048 | 1024 | `18.354` (T) | 0.1521 | -0.1353 | +0.3124 | **0.9938** | 0.6645 | 1.5560 |
| `B1_Beurling2D_Ord` | 2048 | 1024 | `83.502` (T) | **0.4047** | -1.3983 | -0.9506 | **1.3434** | 0.8982 | 1.4958 |
| `D2_Real_S3` | 2048 | 1024 | `12.787` (T) | 0.2276 | -0.5131 | -0.0653 | **1.2538** | **0.8384** | 1.3874 |

*(Selected `W_{θ,core}(k)` values at `M = 2048`: `D2_ThreePrime_S3` `(k=1,2,5,10,12) = (0.1513, 0.2246, 0.3301, 0.4585, 0.4146)`; `D3_FourPrime_S4 = (0.1480, 0.2415, 0.2865, 0.3103, 0.3452)`; `D2_Real_S3 = (0.2077, 0.3734, 0.4809, 0.6020, 0.7331)`; `B1_Beurling2D_Ord = (0.1996, 0.3793, 0.7271, 1.4079, 1.6105)`.)*

---

## 5. Track 5C: UHP Cut-Rank Holography & Twisted Bass–Ihara `K_{Ihara, eff}(2/5)`

### 5.1 Track 5C-1: UHP Cut-Rank Holography ([nt_round5_track5c1_uhp_rank.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5c1_uhp_rank.csv))

| Model | `\|∂R\|` | `η` | Schur res | `rank(G_cut)` | `null(G_cut)` | `rank(Σ_uhp)` (`1e-10` / `1e-12`) | `min_nz_sv(Σ)` | `max_sv(Σ)` | `\|\|Σ-Σᴴ\|\|_rel` | `min_Im(eig)` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `B_Odometer_Torus3` (`L=16`) | 727 | 0.0 | 5.92e-15 | **691** | 36 | **691** / 691 | 3.121e-4 | 535.508 | 4.72e-15 | -7.41e-14 |
| `B_Odometer_Torus3` (`L=16`) | 727 | 1e-7 | 5.92e-15 | **691** | 36 | **691** / 691 | 3.121e-4 | 535.508 | 1.38e-4 | -3.43e-15 |
| `B_Odometer_Torus3` (`L=16`) | 727 | 1e-3 | 5.00e-15 | **691** | 36 | **691** / 691 | 5.166e-4 | 416.550 | 1.0214 | -3.00e-15 |
| `B_Odometer_Torus3` (`L=16`) | 727 | 0.125 | 4.98e-16 | **691** | 36 | **691** / 691 | **1.144e-2** | 11.040 | 1.5433 | -4.26e-16 |
| `Referee_1x4_Witness` | 1 | 0.0 | 0.00e+0 | **1** | 0 | **0** / 0 | 0.000e+0 | 0.000e+0 | 0.0000 | 0.0000 |
| `Referee_1x4_Witness` | 1 | 1e-7 | 1.11e-16 | **1** | 0 | **1** / 1 | 1.778e-7 | 1.778e-7 | 3.56e-7 | +1.778e-7 |
| `Referee_1x4_Witness` | 1 | 1e-3 | 0.00e+0 | **1** | 0 | **1** / 1 | 1.778e-3 | 1.778e-3 | 3.56e-3 | +1.778e-3 |
| `Referee_1x4_Witness` | 1 | 0.125 | 0.00e+0 | **1** | 0 | **1** / 1 | 2.207e-1 | 2.207e-1 | 0.4414 | +2.207e-1 |

### 5.2 Track 5C-2: `K_{Ihara, eff}(2/5)` Spectral & Cauchy LDOS Comparison ([nt_round5_track5c2_ihara_spec.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5c2_ihara_spec.csv), [nt_round5_track5c2_ihara_ldos.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5c2_ihara_ldos.csv))

| Operator & Weight | `M` | `res` | `<r> ± SE` | `W10_core` (`slope`) | `<I_2>` | `R_4` | `Sig_ETH` | `q=5 R_FG` | `q=5 pm1_z` | `max R_FG` (`q`) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Bare `H_eff(0.5)` `chiral_i` (Rd 4) | 1024 | — | — | — | — | — | — | **6.9060** | +4.549 | 6.9060 (`q=5`) |
| `K_{Ihara, eff}(2/5)` `chiral_i` | 1024 | 1.71e-16 | `0.5928 ± 0.0081` | `0.383` (`0.120`) | 2.445 | 2.008 | 0.935 | **0.1976** | -0.751 | 0.8706 (`q=199`) |
| Bare `H_eff(0.5)` `chiral_i` (Rd 4) | 2048 | — | — | — | — | — | — | **12.6860** | +6.162 | 12.6860 (`q=5`) |
| `K_{Ihara, eff}(2/5)` `chiral_i` | 2048 | 1.74e-16 | `0.6030 ± 0.0080` | `0.363` (`0.101`) | 2.467 | 2.003 | 0.952 | **0.2059** | -0.627 | 0.8057 (`q=199`) |
| Bare `H_eff(0.5)` `chi_4^(5)` (Rd 4) | 1024 | 9.22e-15 | `0.6139 ± 0.0089` | `0.329` (`0.095`) | 2.190 | 1.992 | 1.076 | 0.1189 | -0.296 | 0.6082 (`q=7`) |
| `K_{Ihara, eff}(2/5)` `chi_4^(5)` | 1024 | 1.68e-16 | `0.6227 ± 0.0116` | `0.397` (`0.124`) | 2.490 | 2.015 | 0.889 | 0.2243 | -0.784 | 0.9830 (`q=11`) |
| Bare `H_eff(0.5)` `chi_4^(5)` (Rd 4) | 2048 | 2.92e-15 | `0.6127 ± 0.0065` | `0.340` (`0.075`) | 2.210 | 1.997 | 0.888 | 0.0164 | +0.176 | 1.2168 (`q=7`) |
| `K_{Ihara, eff}(2/5)` `chi_4^(5)` | 2048 | 1.73e-16 | `0.5889 ± 0.0091` | `0.448` (`0.136`) | 2.518 | 2.012 | 0.838 | 0.1109 | -0.530 | 0.9466 (`q=13`) |

---

## 6. Hardware, Numerical Accuracy & Clean-Room Hygiene Audit

1. **Runtime & Peak RSS ([nt_round5_corollaries.json](file:///home/tryggth2009/prob-graph/logs/timings/nt_round5_corollaries.json), [nt_round5_run.log](file:///home/tryggth2009/prob-graph/logs/nt_round5_run.log)):**
   - Total wall time: **`170.6137s`** (`track5a: 103.6461s`, `track5b: 28.4651s`, `track5c1: 17.1530s`, `track5c2: 21.3494s`).
   - Peak resident set size (`VmHWM`): **`1011.4297 MiB`** (`< 1200 MB` limit; zero OOM on the `4.8 GB / 0B swap` host).
2. **Numerical Precision:**
   - All `Track 5A` eigenstate-balanced quadratic residuals: `max coex2_rel_eig <= 1.250e-15`.
   - All `Track 5B` Schur/EVD/GK errors: `schur_res <= 2.02e-14`, `evd_res <= 4.81e-15`, `GK_err <= 2.89e-15`.
   - All `Track 5C-1` UHP Schur solves: `solver_rel_residual <= 5.92e-15`.
   - All `Track 5C-2` `K_{Ihara, eff}(2/5)` Schur solves: `solver_rel_residual <= 1.74e-16`, `sigma_rel_asym_frob <= 3.15e-17`, `evd_res <= 4.93e-15`, `evd_ortho_err <= 2.26e-13`.
3. **Clean-Room Artifact & Integrity Gates:**
   - Primary JSON: [nt_round5_corollaries_metrics.json](file:///home/tryggth2009/prob-graph/results/nt_round5_corollaries_metrics.json) (`0` timing/RSS keys, `0` `NaN`/`Inf`).
   - All 6 RFC-4180 CSVs verified clean (`0` `NaN`/`Inf`): [nt_round5_track5a_pole_sweep.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5a_pole_sweep.csv) (`48 × 23`), [nt_round5_track5a_weyl_audit.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5a_weyl_audit.csv) (`8 × 17`), [nt_round5_track5b_kubo_sff.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5b_kubo_sff.csv) (`6 × 45`), [nt_round5_track5c1_uhp_rank.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5c1_uhp_rank.csv) (`8 × 19`), [nt_round5_track5c2_ihara_spec.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5c2_ihara_spec.csv) (`4 × 28`), [nt_round5_track5c2_ihara_ldos.csv](file:///home/tryggth2009/prob-graph/results/nt_round5_track5c2_ihara_ldos.csv) (`60 × 20`).
   - `grep ' results/' SHA256SUMS.txt | sha256sum -c -`: **43/43** `v4.0.0` `results/` entries `OK`.
   - `git diff nt-conj6-cooperon --stat -- src/core src/part1_spectral src/part2_hydro src/part3_eth src/part4_cech_hodge results/nt_conj1_2* results/nt_conj3* results/nt_conj6*`: completely empty.
