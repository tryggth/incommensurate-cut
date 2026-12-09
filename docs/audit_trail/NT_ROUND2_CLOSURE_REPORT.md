# NT-ROUND-2 Closure Report: Synthetic Dimension, Boundary Resolution, and Cross-Pillar Audit (`nt-conj1-2-carry`)

**Branch:** `nt-conj1-2-carry` (branched from `main` at `95f45d6dc32c6c04b7b6081c78ae4c9f638e6ec7`; zero `main` / `v4.0.0` tracked files modified)  
**Experiment ID:** `nt_conj1_2_carry_round2`  
**Parameter Discipline:** `PRNG count = 0`, `tuned parameters = 0`, `E_0 = 0.5`, Cauchy PV width `eta = 0.125` (`1/8`)  
**Reference Benchmarks:** Poisson `<r> = 0.386294`; GOE `<r> = 0.530700`, `W10_asymp = 0.846630`, `slope_W = SIGMA2_SLOPE_GOE = 0.202642`, `<I_2> = 3.000000`, `R_4 = 3.0`, `Sigma_ETH = 2.0`; GUE `<r> = 0.599600`, `W10_asymp = 0.548315`, `slope_W = SIGMA2_SLOPE_GUE = 0.101321`, `<I_2> = 2.000000`, `R_4 = 2.0`, `Sigma_ETH = 1.0`

---

## 1. Executive Empirical Verdict

Round 2 closes the remaining geometric, symmetry-chain, boundary-rank, ETH, and Čech–Hodge flanks of the pruned Analytic Number Theory Conjectures 1 & 2 investigation with zero spin:

1. **Verdict on the Bulk Diophantine–Carry Law (`Poisson / Localized -> GOE -> GUE`):**
   - **Rank `r = 1` (`S0_Rank1_P2`) is integrable 1D Toeplitz, not GUE:** By exact diagonal unitary gauge `rankOne_toeplitz_gauge`, `H_{k,k+1} = 1 + i` reduces to the real tridiagonal chain `√2`, with linear BFS volume `|B(M/2, R)| = 2R + 1` (`[1, 3, 5, ..., 17]`), picket-fence `<r> = 0.99135 -> 0.99562 -> 0.99776` (`z_GUE = +748.17` at `M = 1000`), `W10_core -> 0.0008`, and standing-wave `<I_2> = 1.5000`.
   - **Planar `d_growth = 2` Beurling lattices (`B0_Beurling2D_Pure`, `B1_Beurling2D_Ord`) fail GUE:** `B1` realizes the exact centered hexagonal ball `1 + 3R(R+1) = [1, 7, 19, 37, 61, 91, 127, 169, 217]` (`card_hexBall`), and at `M = 4096` its interior `H_RR_gcc` collapses to `<r> = 0.37166 ± 0.01876` (`z_Poi = -0.78`, `z_GUE = -12.15`) while `W_theta_core(10)` grows upward (`1.8412 -> 2.2191 -> 3.2673`). `H_eff` remains sub-GUE (`<r> = 0.52406 ± 0.02119`, `z_GUE = -3.56`, `W10_core = 1.8177 ± 0.1619`). Similarly, `B0_Beurling2D_Pure` stays non-GUE (`z_GUE = -6.75` to `-15.49`, `W10_core = 3.2633–4.4349` at `M = 4096`).
   - **`d_growth >= 3` without carry (`B2_Beurling3D_Pure`) remains strongly non-GUE and localized:** Zero carry (`rho_comm = 0`) leaves `H_mult` gauge-real inside `N_0^3` (`<I_2> = 4.2409` on `H_RR_gcc`, `4.5444` on `H_eff` at `M = 4096`; `W10_core = 3.6794–3.7380`; `z_GUE = -11.68, -6.67`), falsifying any claim that `d_growth >= 3` alone suffices without additive carry.
   - **Critical falsification of an overly strong Diophantine premise (`B3_Beurling3D_Ord`):** Adding global order edges to equal-norm 3D Beurling (`w = (1, 1, 1)`, `rho_comm = (0.0068, 0.0994, 0.0994)` at `M = 4096`) drives **full bulk GUE** despite rational equal norms: `<r> = 0.59633 ± 0.00742` (`z_GUE = -0.44`), `W10_core = 0.5068 ± 0.0400` on `H_RR_gcc`, and `<r> = 0.60396 ± 0.00389` (`z_GUE = +1.12`, `z_GOE = +18.85`), `<I_2> = 2.1529` on `H_eff`. Thus **irrational log-ratios (`log p_i / log p_j ∉ Q`) are NOT needed in `d >= 3`** once non-commuting carry is present; instead, **for `r = 2` (`D1_TwoPrime_S2`), Diophantine incommensurability of `log 3 / log 2` is precisely what lifts 2D multiplication into synthetic 3D octahedral growth** (`[1, 7, 25, 63, 129]`, `card_diophantine_chord_ball`) and separates `D1` (GUE) from rational `B1` (`<r> = 0.372`).
   - **Real-weight Archimedean carry (`D1_Real_S2`, `D2_Real_S3`) locks onto exact GOE:** Keeping identical carry topology (`rho_comm > 0`) while setting all edges to `+1` isolates the time-reversal symmetry link cleanly at `M = 4096`: `D1_Real_S2` (`H_eff`: `<r> = 0.53224 ± 0.00343`, `z_GOE = +0.45`, `z_GUE = -19.66`, `<I_2> = 3.0689 ± 0.0113`, `slWc = 0.2279 ± 0.0326`) and `D2_Real_S3` (`H_eff`: `<r> = 0.52943 ± 0.00469`, `z_GOE = -0.27`, `z_GUE = -14.96`, `<I_2> = 3.0142 ± 0.0033`, `slWc = 0.2030 ± 0.0216`).

2. **Verdict on the Boundary `r = 2` vs. `r = 3` Question (`Track II-Extended`, `|∂R| ∈ {350, 500, 650}`):**
   - **Short-range `<r>` & eigenvector delocalization match GUE across all three families (`|∂R| = 650`):** `D1` reaches `M = 133,404`, `N = 266,808`, `650` bits (`mean_ord_l1_jump = 229.47`, `rho_comm = (0.0031, 0.0049)`) and gives `<r> = 0.60993 ± 0.00727` (`z_GUE = +1.42`), `D2` gives `0.60054 ± 0.01307` (`z_GUE = +0.07`), `D3` gives `0.60033 ± 0.01130` (`z_GUE = +0.06`). Pairwise `|z_r(D1 vs D2)| = -0.27, +0.78, +0.63` at `350, 500, 650`.
   - **`D1` vs. `D2` DOES NOT reach `> 4σ` separation on `Sigma_dR` under halo excision:** On the halo-free `[25%, 75%]` core, `D1`'s `W_theta_core(10)` softens rapidly downward toward `D2` and `GUE` as `|∂R|` increases: `4.3988 ± 4.5463` (`350`) `->` `1.7362 ± 1.2915` (`500`) `->` `0.8419 ± 0.4319` (`650`, `z(W10_core vs GUE) = +0.68`), compared to `D2`'s `0.4707 ± 0.1111 -> 0.3906 ± 0.1455 -> 0.4974 ± 0.1245`. Pairwise `D1 vs D2` separations remain below **`1.2σ`** across every observable (`z_W10c = +0.86, +1.04, +0.77`; `z_slWc = +0.90, +1.04, +0.85`; `z_S2(10) = +1.04, +0.74, +0.74`; `z_I2 = -0.51, -0.80, -0.68`). Thus the boundary `r = 2` vs `r = 3` softening observed at smaller `|∂R|` in Round 1 narrows systematically as `|∂R|` grows, and no `> 4σ` boundary separation exists at `|∂R| ≤ 650`.
   - **Global cubic unfolding failure on Cauchy-peaked `Sigma_dR`:** Unconstrained degree-3 polynomial unfolding on `[25%, 75%]` `theta = 2 atan(lambda)` is non-monotonic on `8/9` Track II-Ext runs (`4–22` negative steps, max rank deviation `7.39–22.34`) and inflates `Sigma^2(10)` to `9.72–26.44` even on GUE `D2`/`D3`, confirming that unfolding-free `W_theta_core(10)` (`r^2 = 0.85–0.98` on `D2`/`D3`) is the reliable boundary long-range diagnostic.

3. **Verdict on Cross-Pillar ETH & Čech–Hodge (`Track IV`, `M = 1536`):**
   - **ETH cleanly separates `B1` (non-ETH), `D1_Real/D2_Real` (exact GOE ETH), and `D1/D2` (exact GUE ETH):** Both `D1_TwoPrime_S2` (`H_RR_gcc` `R_4 = 2.0180`, `ks_exp = 0.0031`, `Sigma_ETH = 0.9859 ± 0.0488`) and `D2_ThreePrime_S3` (`R_4 = 2.0009`, `ks_exp = 0.0019`, `Sigma_ETH = 0.9976 ± 0.0395`) satisfy GUE ETH, whereas `D1_Real_S2` and `D2_Real_S3` lock onto GOE ETH (`R_4 = 2.9806–3.0306`, `ks_chi2 = 0.0017–0.0025`, `Sigma_ETH = 1.7539–1.9433`), and `B1_Beurling2D_Ord` fails both (`R_4 = 3.5219 / 2.7896`, `ks_exp = 0.1024 / 0.0718`).
   - **Čech–Hodge PV curvature separates real flatness from complex holonomy, and shows flux ≠ GUE:** Real controls have exact `|Phi| = 0`, `f_coexact = 0`, `||d_2 Phi||_2 = 0`. Chiral `B1`, `D1`, `D2` all carry non-zero Čech–Wilson curvature (`|Phi| = 0.375–5.885`, non-zero `f_coexact` and Bianchi obstruction `||d_2 Phi||_2` on `S^3`), proving that non-trivial `Z[i]` holonomy is present even when 2D geometry (`B1`) prevents spectral ergodicity.

---

## 2. Verification & Clean-Room Hygiene Manifest

- **Lean 4 Verification (`logs/nt_round2_lean_build.log`, `logs/nt_round2_lean_verify.log`):**
  - Added `lean/IncommensurateCut/NTCarry/SyntheticDimension.lean` (**11 theorems**), imported in `lean/IncommensurateCut.lean` and registered in `lean/Main.lean`.
  - `lake build`: `Build completed successfully (6469 jobs)`, `0` warnings, `0` errors.
  - `lake exe verify_theorems`: **`Verified all 149 theorems across 19 Lean 4 modules (0 sorry, 0 custom axioms).`** All `IncommensurateCut.NTCarry.*` theorems depend strictly on `[propext, Classical.choice, Quot.sound]` (or `[propext, Quot.sound]`):
    - `rankOne_toeplitz_unitary`, `rankOne_toeplitz_gauge`
    - `isosceles_planar_relation`, `isosceles_ball_eq_hexBall`, `card_hexBall`, `isosceles_ball_card_le`
    - `diophantine_chord_octahedral_inj`, `card_diophantine_chord_ball`
    - `twoPrime_unique_powTwo_in_extBoundary`, `card_twoPrime_extBoundary_eq_add_one`
    - `carryDefect_inj_dropPrime`
  - Grep scan confirmed `0` occurrences of `sorry`, `admit`, `axiom`, `unsafe`, or `implemented_by` in `SyntheticDimension.lean`.
- **Rust Test Suite (`logs/nt_round2_cargo_test.log`):**
  - `RUSTFLAGS=-Dwarnings cargo test --release --offline` compiled with `0` warnings and passed **24/24** integration tests (`4` in `tests/nt_carry_round2.rs`, `4` in `tests/nt_carry.rs`, `5` in `tests/part1_spectral.rs`, `5` in `tests/part2_hydro.rs`, `3` in `tests/part3_eth.rs`, `3` in `tests/part4_cech_hodge.rs`).
- **Immutability & Data Hygiene Audit:**
  - `grep ' results/' SHA256SUMS.txt | sha256sum -c -` verified **43/43** `v4.0.0` `results/` files `OK`.
  - `git diff main --stat -- Cargo.toml Cargo.lock SHA256SUMS.txt scripts/ src/core src/part1_spectral src/part2_hydro src/part3_eth src/part4_cech_hodge tests/part*.rs` is empty.
  - JSON/CSV hygiene script verified `0` timing keys and `0` `NaN`/`Infinity` values across `results/nt_conj1_2_round2_metrics.json` (`21` Track III + `9` Track II-Ext + `5` Track IV entries), `results/nt_conj1_2_round2_track3_bulk.csv` (`42 × 56`), `results/nt_conj1_2_round2_track2_ext_boundary.csv` (`9 × 59`), and `results/nt_conj1_2_round2_track4_eth_hodge.csv` (`30 × 39`). Wall timings are isolated in `logs/timings/nt_conj1_2_round2.json` (`35` entries, `total_wall_secs = 1276.36`).
- **Numerical Solver Precision:**
  - Worst-case sparse Schur relative residual across all 35 runs: `7.69e-14` (at `D1_TwoPrime_S2 |∂R|=650`, `N = 266,808`).
  - Worst-case pre-symmetrization relative Hermitian asymmetry: `6.04e-14`.

---

## 3. Track III — Sub-Threshold & Symmetry-Chain Bulk Ablations

Every Track III run had `num_components_r = 1` (`gcc_size_r = M`) and `null_kernel_count = 0` on `H_eff` (non-zero null kernel on `H_RR_gcc` occurred only on `B0_Beurling2D_Pure` at `M = 1024, 4096` (`null = 12, 44`) and `B2_Beurling3D_Pure` (`null = 38, 110, 176`), while `degen_filt = 0.0000` on all 42 operators except `B1_Beurling2D_Ord` `M = 2048, 4096` where `deg_filt = 0.0010–0.0022`).

### 3.1 Graph Telemetry & Exact Midpoint BFS Ball Volumes (`|B(M/2, R)|` for `R = 0..8`)

| Condition | M | N | \|∂R\| | \|∂E\| | Mean L1 Jump | rho_comm by generator | BFS Balls `[R = 0..8]` | Exact Reference Law |
|---|---:|---:|---:|---:|---:|---|---|---|
| `S0_Rank1_P2` | 256 | 512 | 1 | 1 | 1.00 | g2:0.0000 | `[1, 3, 5, 7, 9, 11, 13, 15, 17]` | `2R + 1` (1D chain) |
| `S0_Rank1_P2` | 512 | 1024 | 1 | 1 | 1.00 | g2:0.0000 | `[1, 3, 5, 7, 9, 11, 13, 15, 17]` | `2R + 1` |
| `S0_Rank1_P2` | 1000 | 2000 | 1 | 1 | 1.00 | g2:0.0000 | `[1, 3, 5, 7, 9, 11, 13, 15, 17]` | `2R + 1` |
| `B0_Beurling2D_Pure` | 1024 | 2080 | 45 | 46 | 0.00 | g1:0.0000, g2:0.0000 | `[1, 5, 13, 25, 41, 61, 85, 113, 145]` | `1 + 2R(R+1)` (`Z²` diamond) |
| `B0_Beurling2D_Pure` | 4096 | 8256 | 91 | 92 | 0.00 | g1:0.0000, g2:0.0000 | `[1, 5, 13, 25, 41, 61, 85, 113, 145]` | `1 + 2R(R+1)` |
| `B1_Beurling2D_Ord` | 1024 | 2080 | 45 | 46 | 3.81 | g1:0.0430, g2:0.0430 | `[1, 7, 19, 37, 61, 91, 127, 169, 217]` | `1 + 3R(R+1)` (`card_hexBall`) |
| `B1_Beurling2D_Ord` | 4096 | 8256 | 91 | 92 | 3.93 | g1:0.0220, g2:0.0220 | `[1, 7, 19, 37, 61, 91, 127, 169, 217]` | `1 + 3R(R+1)` (`card_hexBall`) |
| `B2_Beurling3D_Pure` | 2048 | 4495 | 276 | 300 | 0.00 | g1..3:0.0000 | `[1, 7, 25, 63, 128, 203, 303, 406, 529]` | Truncated 3D `Z³` octahedron |
| `B2_Beurling3D_Pure` | 4096 | 8436 | 435 | 465 | 0.00 | g1..3:0.0000 | `[1, 7, 23, 51, 92, 148, 199, 255, 308]` | Boundary-clipped (`M/2` near face) |
| `B3_Beurling3D_Ord` | 2048 | 4495 | 276 | 300 | 3.74 | g1:0.0107, g2:0.1240, g3:0.1240 | `[1, 9, 35, 91, 188, 311, 467, 650, 859]` | `d_growth = 3` + order chords |
| `B3_Beurling3D_Ord` | 4096 | 8436 | 435 | 465 | 3.79 | g1:0.0068, g2:0.0994, g3:0.0994 | `[1, 9, 33, 79, 156, 272, 413, 582, 772]` | `d_growth = 3` + order chords |
| `D1_Real_S2` | 2048 | 4096 | 80 | 81 | 37.12 | g2:0.0244, g3:0.0386 | `[1, 7, 25, 63, 129, 232, 358, 509, 650]` | Exact 3D oct. thru `R=4` (`1..129`) |
| `D1_Real_S2` | 4096 | 8192 | 113 | 114 | 53.87 | g2:0.0173, g3:0.0276 | `[1, 7, 25, 63, 129, 231, 379, 560, 777]` | Exact 3D oct. thru `R=5` (`1..231`) |
| `D2_Real_S3` | 4096 | 8192 | 604 | 648 | 22.67 | g2:0.0679, g3:0.1052, g5:0.1614 | `[1, 9, 40, 126, 320, 694, 1297, 2113, 2919]` | 4D hyperoctahedral (`{2,3,5}` + ord) |

*(Note on `D1_Real_S2`: at `M = 4096`, `[1, 7, 25, 63, 129, 231]` matches the exact 3D octahedral ball `(4R^3 + 6R^2 + 8R + 3)/3` through `R = 5`, matching Lean `diophantine_chord_octahedral_inj`, before small-world order jumps push `R = 6` above `377` to `379`.)*

### 3.2 Spectral & Core Diagnostics (`H_RR_gcc` and `H_eff`)

| Condition | M | Op | <r> ± se_jack | z_GOE | z_GUE | W10 (15–85%) | W10_core (25–75%) | slope_W_core | <I_2> | Regime |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|
| `S0_Rank1_P2` | 256 | `H_RR_gcc` | 0.99135 ± 0.00216 | +213.25 | +181.36 | 0.1593 | 0.1776 ± 0.0706 | 0.0812 ± 0.0307 | 1.5000 | 1D Toeplitz |
| `S0_Rank1_P2` | 512 | `H_RR_gcc` | 0.99562 ± 0.00106 | +438.74 | +373.72 | 0.0103 | 0.0121 ± 0.0038 | 0.0055 ± 0.0017 | 1.5000 | 1D Toeplitz |
| `S0_Rank1_P2` | 1000 | `H_RR_gcc` | 0.99776 ± 0.00053 | +877.64 | +748.17 | 0.0007 | 0.0008 ± 0.0002 | 0.0004 ± 0.0001 | 1.5000 | 1D Toeplitz |
| `S0_Rank1_P2` | 1000 | `H_eff` | 0.99775 ± 0.00053 | +874.93 | +745.86 | 0.0007 | 0.0008 ± 0.0002 | 0.0004 ± 0.0001 | 1.5017 | 1D Toeplitz |
| `B0_Beurling2D_Pure` | 1024 | `H_RR_gcc` | 0.46851 ± 0.01972 | -3.15 | -6.65 | 1.6085 | 1.8457 ± 1.2395 | 0.9784 ± 0.6763 | 2.8033 | 2D Non-GUE |
| `B0_Beurling2D_Pure` | 1024 | `H_eff` | 0.51777 ± 0.01782 | -0.73 | -4.59 | 5.4924 | 7.3298 ± 4.0483 | 3.9315 ± 2.2587 | 2.7986 | 2D Soft |
| `B0_Beurling2D_Pure` | 2048 | `H_RR_gcc` | 0.48360 ± 0.00928 | -5.08 | -12.50 | 2.8375 | 3.1790 ± 0.3867 | 1.6021 ± 0.2698 | 2.7801 | 2D Non-GUE |
| `B0_Beurling2D_Pure` | 2048 | `H_eff` | 0.50391 ± 0.01571 | -1.71 | -6.09 | 4.2834 | 5.1442 ± 2.3561 | 2.6984 ± 1.3813 | 2.8141 | 2D Soft |
| `B0_Beurling2D_Pure` | 4096 | `H_RR_gcc` | 0.49372 ± 0.01570 | -2.36 | -6.75 | 3.2891 | 3.2633 ± 0.1945 | 1.6645 ± 0.1050 | 2.6845 | 2D Non-GUE |
| `B0_Beurling2D_Pure` | 4096 | `H_eff` | 0.45872 ± 0.00910 | -7.91 | -15.49 | 4.1814 | 4.4349 ± 1.2885 | 2.2999 ± 0.7409 | 2.7897 | 2D Non-GUE |
| `B1_Beurling2D_Ord` | 1024 | `H_RR_gcc` | 0.48785 ± 0.01954 | -2.19 | -5.72 | 2.5201 | 1.8412 ± 0.5331 | 0.7228 ± 0.2521 | 2.0936 | 2D Hex Soft |
| `B1_Beurling2D_Ord` | 1024 | `H_eff` | 0.54447 ± 0.02453 | +0.56 | -2.25 | 1.3975 | 1.3244 ± 0.1762 | 0.5861 ± 0.1255 | 2.0667 | 2D Hex Soft |
| `B1_Beurling2D_Ord` | 2048 | `H_RR_gcc` | 0.49041 ± 0.01462 | -2.76 | -7.47 | 2.5886 | 2.2191 ± 0.2084 | 1.0413 ± 0.1226 | 2.0544 | 2D Hex Soft |
| `B1_Beurling2D_Ord` | 2048 | `H_eff` | 0.55527 ± 0.01997 | +1.23 | -2.22 | 1.4516 | 1.4079 ± 0.1383 | 0.6658 ± 0.0991 | 2.0702 | 2D Hex Soft |
| `B1_Beurling2D_Ord` | 4096 | `H_RR_gcc` | 0.37166 ± 0.01876 | -8.48 | -12.15 | 4.0209 | 3.2673 ± 0.2779 | 1.3535 ± 0.1699 | 2.0328 | Poisson (`zP=-0.78`) |
| `B1_Beurling2D_Ord` | 4096 | `H_eff` | 0.52406 ± 0.02119 | -0.31 | -3.56 | 2.4313 | 1.8177 ± 0.1619 | 0.8981 ± 0.0966 | 2.0883 | 2D Hex Soft |
| `B2_Beurling3D_Pure` | 1024 | `H_RR_gcc` | 0.50550 ± 0.01088 | -2.32 | -8.65 | 3.8148 | 4.8483 ± 4.3586 | 2.3769 ± 2.2075 | 4.0143 | 3D No-Carry Loc |
| `B2_Beurling3D_Pure` | 1024 | `H_eff` | 0.48581 ± 0.01579 | -2.84 | -7.21 | 5.7754 | 7.0805 ± 3.8660 | 3.6560 ± 1.9817 | 4.9135 | 3D No-Carry Loc |
| `B2_Beurling3D_Pure` | 2048 | `H_RR_gcc` | 0.44608 ± 0.00940 | -9.00 | -16.33 | 4.2466 | 4.8388 ± 2.5826 | 2.5972 ± 1.5359 | 4.2752 | 3D No-Carry Loc |
| `B2_Beurling3D_Pure` | 2048 | `H_eff` | 0.38965 ± 0.02259 | -6.24 | -9.29 | 4.9986 | 5.9218 ± 1.4011 | 2.9019 ± 0.7498 | 5.1216 | 3D No-Carry Loc |
| `B2_Beurling3D_Pure` | 4096 | `H_RR_gcc` | 0.52519 ± 0.00637 | -0.86 | -11.68 | 3.1910 | 3.6794 ± 1.5473 | 2.0616 ± 0.9045 | 4.2409 | 3D No-Carry Loc |
| `B2_Beurling3D_Pure` | 4096 | `H_eff` | 0.47165 ± 0.01918 | -3.08 | -6.67 | 3.6820 | 3.7380 ± 0.4157 | 1.8247 ± 0.2112 | 4.5444 | 3D No-Carry Loc |
| `B3_Beurling3D_Ord` | 1024 | `H_RR_gcc` | 0.61104 ± 0.00958 | +8.39 | +1.20 | 0.5576 | 0.5439 ± 0.0973 | 0.1950 ± 0.0593 | 2.3112 | **GUE** |
| `B3_Beurling3D_Ord` | 1024 | `H_eff` | 0.60144 ± 0.01068 | +6.62 | +0.17 | 0.5818 | 0.6524 ± 0.1161 | 0.2578 ± 0.0765 | 2.2120 | **GUE** |
| `B3_Beurling3D_Ord` | 2048 | `H_RR_gcc` | 0.59232 ± 0.00688 | +8.95 | -1.06 | 0.5230 | 0.4957 ± 0.0739 | 0.1642 ± 0.0422 | 2.3238 | **GUE** |
| `B3_Beurling3D_Ord` | 2048 | `H_eff` | 0.60764 ± 0.00882 | +8.73 | +0.91 | 0.4204 | 0.3747 ± 0.0395 | 0.1005 ± 0.0188 | 2.1664 | **GUE** |
| `B3_Beurling3D_Ord` | 4096 | `H_RR_gcc` | 0.59633 ± 0.00742 | +8.85 | -0.44 | 0.5139 | 0.5068 ± 0.0400 | 0.1817 ± 0.0269 | 2.2700 | **GUE** |
| `B3_Beurling3D_Ord` | 4096 | `H_eff` | 0.60396 ± 0.00389 | +18.85 | +1.12 | 0.3845 | 0.3775 ± 0.0324 | 0.0946 ± 0.0173 | 2.1529 | **GUE** |
| `D1_Real_S2` | 1024 | `H_RR_gcc` | 0.51879 ± 0.01395 | -0.85 | -5.79 | 0.7775 | 0.7323 ± 0.0888 | 0.1727 ± 0.0355 | 3.1398 | **GOE** |
| `D1_Real_S2` | 1024 | `H_eff` | 0.51493 ± 0.01252 | -1.26 | -6.77 | 0.6458 | 0.5492 ± 0.0855 | 0.1121 ± 0.0602 | 3.1498 | **GOE** |
| `D1_Real_S2` | 2048 | `H_RR_gcc` | 0.52353 ± 0.00944 | -0.76 | -8.06 | 0.6769 | 0.7029 ± 0.1193 | 0.2172 ± 0.0830 | 3.1038 | **GOE** |
| `D1_Real_S2` | 2048 | `H_eff` | 0.53808 ± 0.00676 | +1.09 | -9.10 | 0.6795 | 0.7322 ± 0.0696 | 0.2094 ± 0.0596 | 3.0932 | **GOE** |
| `D1_Real_S2` | 4096 | `H_RR_gcc` | 0.52756 ± 0.00599 | -0.53 | -12.04 | 0.6916 | 0.6925 ± 0.0345 | 0.1933 ± 0.0296 | 3.0782 | **GOE** |
| `D1_Real_S2` | 4096 | `H_eff` | 0.53224 ± 0.00343 | +0.45 | -19.66 | 0.6853 | 0.7156 ± 0.0426 | 0.2279 ± 0.0326 | 3.0689 | **GOE** |
| `D2_Real_S3` | 1024 | `H_RR_gcc` | 0.55428 ± 0.01156 | +2.04 | -3.92 | 0.5823 | 0.5868 ± 0.0599 | 0.1362 ± 0.0325 | 3.0238 | **GOE** |
| `D2_Real_S3` | 1024 | `H_eff` | 0.52676 ± 0.01146 | -0.34 | -6.35 | 0.8226 | 0.8562 ± 0.1062 | 0.3498 ± 0.0543 | 3.0151 | **GOE** |
| `D2_Real_S3` | 2048 | `H_RR_gcc` | 0.54859 ± 0.01007 | +1.78 | -5.06 | 0.7124 | 0.7021 ± 0.0702 | 0.2554 ± 0.0439 | 3.0240 | **GOE** |
| `D2_Real_S3` | 2048 | `H_eff` | 0.52992 ± 0.00671 | -0.12 | -10.39 | 0.6549 | 0.6020 ± 0.0463 | 0.1347 ± 0.0221 | 3.0142 | **GOE** |
| `D2_Real_S3` | 4096 | `H_RR_gcc` | 0.53399 ± 0.00389 | +0.85 | -16.86 | 0.6492 | 0.6619 ± 0.0532 | 0.1945 ± 0.0480 | 3.0204 | **GOE** |
| `D2_Real_S3` | 4096 | `H_eff` | 0.52943 ± 0.00469 | -0.27 | -14.96 | 0.6738 | 0.7073 ± 0.0281 | 0.2030 ± 0.0216 | 3.0142 | **GOE** |

---

## 4. Track II-Extended — High-Power Boundary Resolution (`|∂R| ∈ {350, 500, 650}` on `Sigma_dR`)

All 9 runs achieved exact `U1024` arithmetic (`x_M bits ≤ 650 < 1024`), zero active degeneracies (`degen_filt = 0.0000`, `null = 0`), and sparse Schur residual `≤ 7.69e-14`.

### 4.1 `[15%, 85%]` Bulk and `[25%, 75%]` Halo-Free Core `W_theta` Diagnostics

| Condition | \|∂R\| | M | N | bits | dE | <r> ± se_jack | z_GOE | z_GUE | W10 (15–85%) | W10_core ± SE (25–75%) | slope_W_core ± SE | <I_2> ± SE |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `D1_TwoPrime_S2` | 350 | 38709 | 77418 | 350 | 351 | 0.58921 ± 0.01839 | +3.18 | -0.56 | 3.0669 | 4.3988 ± 4.5463 | 2.1624 ± 2.2075 | 2.2618 ± 0.0631 |
| `D1_TwoPrime_S2` | 500 | 78959 | 157918 | 500 | 501 | 0.61369 ± 0.01319 | +6.29 | +1.07 | 1.3094 | 1.7362 ± 1.2915 | 0.7879 ± 0.6191 | 2.2194 ± 0.0684 |
| `D1_TwoPrime_S2` | 650 | 133404 | 266808 | 650 | 651 | 0.60993 ± 0.00727 | +10.90 | +1.42 | 0.6536 | 0.8419 ± 0.4319 | 0.3210 ± 0.2045 | 2.2244 ± 0.0689 |
| `D2_ThreePrime_S3` | 350 | 1849 | 3698 | 33 | 384 | 0.59597 ± 0.01694 | +3.85 | -0.21 | 0.4257 | 0.4707 ± 0.1111 | 0.1840 ± 0.0829 | 2.3345 ± 0.1288 |
| `D2_ThreePrime_S3` | 500 | 3109 | 6218 | 39 | 540 | 0.59960 ± 0.01226 | +5.62 | +0.00 | 0.4244 | 0.3906 ± 0.1455 | 0.1380 ± 0.0713 | 2.3312 ± 0.1223 |
| `D2_ThreePrime_S3` | 650 | 4562 | 9124 | 45 | 696 | 0.60054 ± 0.01307 | +5.34 | +0.07 | 0.4546 | 0.4974 ± 0.1245 | 0.1387 ± 0.0640 | 2.3229 ± 0.1281 |
| `D3_FourPrime_S4` | 350 | 797 | 1594 | 18 | 478 | 0.61433 ± 0.02281 | +3.67 | +0.65 | 0.7238 | 0.8951 ± 0.9528 | 0.3757 ± 0.4581 | 2.4648 ± 0.2592 |
| `D3_FourPrime_S4` | 500 | 1253 | 2506 | 20 | 661 | 0.59240 ± 0.01589 | +3.88 | -0.45 | 0.5293 | 0.6356 ± 0.4677 | 0.2227 ± 0.2269 | 2.4498 ± 0.2768 |
| `D3_FourPrime_S4` | 650 | 1750 | 3500 | 22 | 842 | 0.60033 ± 0.01130 | +6.16 | +0.06 | 0.4715 | 0.4714 ± 0.2098 | 0.1655 ± 0.1161 | 2.4558 ± 0.2927 |

### 4.2 Degree-3 Polynomial Unfolded `Sigma^2(L)` on `[25%, 75%]` Core

| Condition | \|∂R\| | k_core | mono (`n_neg`) | max_dev | Sigma^2(2) ± SE | Sigma^2(5) ± SE | Sigma^2(10) ± SE | slope_Sigma2 ± SE | R^2 |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|
| `D1_TwoPrime_S2` | 350 | 175 | `false` (`4`) | 11.79 | 2.3090 ± 0.9241 | 6.8132 ± 2.2834 | 20.7115 ± 7.8489 | 11.8390 ± 4.8126 | 0.889 |
| `D1_TwoPrime_S2` | 500 | 250 | `false` (`8`) | 15.75 | 3.0345 ± 1.6225 | 8.3971 ± 3.7161 | 23.4422 ± 11.9939 | 12.5308 ± 6.8483 | 0.895 |
| `D1_TwoPrime_S2` | 650 | 325 | `false` (`10`) | 20.38 | 3.7053 ± 2.3331 | 9.9636 ± 4.3548 | 26.4381 ± 10.9846 | 13.9891 ± 6.2191 | 0.892 |
| `D2_ThreePrime_S3` | 350 | 175 | `false` (`13`) | 10.26 | 2.4215 ± 1.0682 | 5.0898 ± 1.6725 | 11.4669 ± 4.1332 | 5.5156 ± 2.3894 | 0.914 |
| `D2_ThreePrime_S3` | 500 | 250 | `false` (`12`) | 17.73 | 2.2844 ± 1.6055 | 6.1326 ± 3.2916 | 13.6232 ± 5.5050 | 6.7567 ± 2.7609 | 0.916 |
| `D2_ThreePrime_S3` | 650 | 325 | `false` (`22`) | 22.34 | 3.7387 ± 2.1661 | 8.6975 ± 4.7414 | 16.7387 ± 7.0131 | 8.2971 ± 3.6567 | 0.960 |
| `D3_FourPrime_S4` | 350 | 175 | `true` (`0`) | 7.39 | 1.2169 ± 0.3393 | 3.5196 ± 1.1229 | 9.7170 ± 3.7824 | 5.2848 ± 2.2298 | 0.897 |
| `D3_FourPrime_S4` | 500 | 250 | `false` (`4`) | 11.53 | 1.8931 ± 0.7966 | 5.2140 ± 2.2280 | 14.2048 ± 7.8198 | 7.5771 ± 4.5959 | 0.899 |
| `D3_FourPrime_S4` | 650 | 325 | `false` (`7`) | 15.04 | 2.8211 ± 1.1780 | 7.7921 ± 3.1965 | 18.9245 ± 10.3673 | 10.2062 ± 6.1824 | 0.905 |

### 4.3 Pairwise `Sigma_dR` Statistical Separations (`z_diff = (A - B) / sqrt(SE_A^2 + SE_B^2)`)

| Pair | \|∂R\| | `z(<r>)` | `z(W10)` | `z(W10_core)` | `z(slope_W_core)` | `z(Sigma2(10))` | `z(slope_S2)` | `z(<I_2>)` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `D1 vs D2` | 350 | -0.27σ | +0.91σ | +0.86σ | +0.90σ | +1.04σ | +1.18σ | -0.51σ |
| `D1 vs D2` | 500 | +0.78σ | +1.03σ | +1.04σ | +1.04σ | +0.74σ | +0.78σ | -0.80σ |
| `D1 vs D2` | 650 | +0.63σ | +0.60σ | +0.77σ | +0.85σ | +0.74σ | +0.79σ | -0.68σ |
| `D1 vs D3` | 350 | -0.86σ | +0.79σ | +0.75σ | +0.79σ | +1.26σ | +1.24σ | -0.76σ |
| `D1 vs D3` | 500 | +1.03σ | +0.89σ | +0.80σ | +0.86σ | +0.65σ | +0.60σ | -0.81σ |
| `D1 vs D3` | 650 | +0.71σ | +0.53σ | +0.77σ | +0.66σ | +0.50σ | +0.43σ | -0.77σ |
| `D2 vs D3` | 650 | +0.01σ | -0.11σ | +0.11σ | -0.20σ | -0.17σ | -0.27σ | -0.42σ |

**Quantitative interpretation:** Every pairwise comparison across `|∂R| ∈ {350, 500, 650}` sits below `1.26σ`. Moreover, vs. asymptotic GUE `W10_gue_asymp = 0.548315` and `slope_W_gue = 0.101321`, `D1_TwoPrime_S2` at `|∂R| = 650` sits at `z(W10) = +0.33σ`, `z(W10_core) = +0.68σ`, and `z(slope_W_core) = +1.07σ`, demonstrating asymptotic convergence of `D1`'s boundary self-energy toward GUE rigidity as boundary rank grows.

---

## 5. Track IV — Cross-Pillar ETH & Čech–Hodge Audit (`M = 1536`)

### 5.1 Bulk ETH (`mid50_shell` Normalized Observable, `k_bulk = 768`, `Parseval err = 0.00e+00`)

| Condition | \|∂R\| | Op | degen_pairs | pairs_used | R_4 | R_1 | ks_exp | ks_chi2_1 | Sigma_ETH(0.025) ± SE | Unbiased | ETH Verdict |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `B1_Beurling2D_Ord` | 55 | `H_RR_gcc` | 0.00000 | 141603 | 3.5219 | 1.4527 | 0.1024 | 0.0905 | 1.4163 ± 0.1019 | 1.4635 | **Non-ETH (2D)** |
| `B1_Beurling2D_Ord` | 55 | `H_eff` | 0.00000 | 140918 | 2.7896 | 1.3893 | 0.0718 | 0.1148 | 1.9719 ± 0.1890 | 2.0376 | **Non-ETH (2D)** |
| `D1_Real_S2` | 69 | `H_RR_gcc` | 0.00000 | 134755 | 3.0279 | 1.5726 | 0.1639 | 0.0017 | 1.9090 ± 0.1090 | 1.9726 | **GOE ETH** |
| `D1_Real_S2` | 69 | `H_eff` | 0.00000 | 134102 | 3.0306 | 1.5723 | 0.1637 | 0.0019 | 1.9433 ± 0.0869 | 2.0081 | **GOE ETH** |
| `D1_TwoPrime_S2` | 69 | `H_RR_gcc` | 0.00000 | 134444 | 2.0180 | 1.2761 | 0.0031 | 0.1633 | 0.9859 ± 0.0488 | 1.0187 | **GUE ETH** |
| `D1_TwoPrime_S2` | 69 | `H_eff` | 0.00000 | 133697 | 2.0198 | 1.2766 | 0.0028 | 0.1624 | 0.9184 ± 0.0473 | 0.9490 | **GUE ETH** |
| `D2_Real_S3` | 307 | `H_RR_gcc` | 0.00000 | 129158 | 2.9806 | 1.5683 | 0.1641 | 0.0023 | 1.7539 ± 0.0871 | 1.8124 | **GOE ETH** |
| `D2_Real_S3` | 307 | `H_eff` | 0.00000 | 126625 | 3.0049 | 1.5712 | 0.1625 | 0.0025 | 1.8164 ± 0.0737 | 1.8769 | **GOE ETH** |
| `D2_ThreePrime_S3` | 307 | `H_RR_gcc` | 0.00000 | 128840 | 2.0009 | 1.2737 | 0.0019 | 0.1632 | 0.9976 ± 0.0395 | 1.0308 | **GUE ETH** |
| `D2_ThreePrime_S3` | 307 | `H_eff` | 0.00000 | 126465 | 1.9916 | 1.2714 | 0.0023 | 0.1653 | 1.0290 ± 0.0769 | 1.0633 | **GUE ETH** |

### 5.2 Čech–Hodge PV Decomposition (`E_0 = 0.5`, `eta = 0.125`)

All `S3_4fold` covers realized exact Betti `[1, 0, 0, 1]` (`delta2_gap = 2.0000`), and all `K4_4patch` covers realized exact Betti `[1, 0, 0, 0]` (`delta2_gap = 4.0000`). On all real controls (`D1_Real_S2`, `D2_Real_S3`), `|Phi| = 0.0000`, `f_exact = f_coexact = f_harm = 0.0000`, `||d_2 Phi||_2 = 0.0000`.

| Condition | Op (`dim`) | Cover | \|Phi\|_2 | f_exact | f_coexact | f_harm | \|\|d_2 Phi\|\|_2 | rel_Bianchi |
|---|---|---|---:|---:|---:|---:|---:|---:|
| `B1_Beurling2D_Ord` | `H_eff` (1536) | `S3_4fold` | 1.1432e+00 | 0.7808 | 0.2192 | 0.0000 | 7.5687e-01 | 0.6621 |
| `B1_Beurling2D_Ord` | `H_eff` (1536) | `K4_4patch` | 3.7477e-01 | 0.9904 | 0.0096 | 0.0000 | 7.3627e-02 | 0.1965 |
| `B1_Beurling2D_Ord` | `Sigma_dR` (55) | `S3_4fold` | 2.3916e+00 | 0.9734 | 0.0266 | 0.0000 | 5.5186e-01 | 0.2307 |
| `B1_Beurling2D_Ord` | `Sigma_dR` (55) | `K4_4patch` | 8.5563e-01 | 0.9893 | 0.0107 | 0.0000 | 1.7738e-01 | 0.2073 |
| `D1_Real_S2` | `H_eff` / `Sigma_dR` | `S3_4fold` / `K4_4patch` | 0.0000e+00 | 0.0000 | 0.0000 | 0.0000 | 0.0000e+00 | 0.0000 |
| `D1_TwoPrime_S2` | `H_eff` (1536) | `S3_4fold` | 4.8497e+00 | 0.7189 | 0.2811 | 0.0000 | 3.6364e+00 | 0.7498 |
| `D1_TwoPrime_S2` | `H_eff` (1536) | `K4_4patch` | 3.2570e+00 | 0.9925 | 0.0075 | 0.0000 | 5.6316e-01 | 0.1729 |
| `D1_TwoPrime_S2` | `Sigma_dR` (69) | `S3_4fold` | 4.7183e+00 | 0.8620 | 0.1380 | 0.0000 | 2.4790e+00 | 0.5254 |
| `D1_TwoPrime_S2` | `Sigma_dR` (69) | `K4_4patch` | 3.8533e-01 | 0.5073 | 0.4927 | 0.0000 | 5.4096e-01 | 1.4039 |
| `D2_Real_S3` | `H_eff` / `Sigma_dR` | `S3_4fold` / `K4_4patch` | 0.0000e+00 | 0.0000 | 0.0000 | 0.0000 | 0.0000e+00 | 0.0000 |
| `D2_ThreePrime_S3` | `H_eff` (1536) | `S3_4fold` | 5.5428e+00 | 0.9625 | 0.0375 | 0.0000 | 1.5186e+00 | 0.2740 |
| `D2_ThreePrime_S3` | `H_eff` (1536) | `K4_4patch` | 5.5808e+00 | 0.9999 | 0.0001 | 0.0000 | 1.0617e-01 | 0.0190 |
| `D2_ThreePrime_S3` | `Sigma_dR` (307) | `S3_4fold` | 5.8852e+00 | 0.7729 | 0.2271 | 0.0000 | 3.9663e+00 | 0.6739 |
| `D2_ThreePrime_S3` | `Sigma_dR` (307) | `K4_4patch` | 3.4616e+00 | 1.0000 | 0.0000 | 0.0000 | 2.3455e-02 | 0.0068 |
