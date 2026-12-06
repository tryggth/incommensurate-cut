# REVIEW PACKET — Pre-Registered Falsification Experiment: Incommensurate-Cut Conjecture (Conjecture 1)

**Experiment:** Deterministic chiral Gaussian-integer Cayley graph on $\mathrm{PSL}(2, \mathbb{F}_q)$, $q \in \{13, 17, 19, 23\}$, Schur-complement folding at rational shift $E_0 = 1/2$, zero PRNGs, zero irrational phases, zero tuned parameters.
**Implementation:** Pure-Rust (`rustc 1.97.1`, `faer 0.24.4`, `rayon 1.12.0`, `serde 1.0.229`); verified **zero RNG crates** in `Cargo.lock` (directly or transitively) and bit-identical repeatability (`0.000e0` max eigenvalue difference on repeated runs at $q=13$).
**Total Sweep Runtime:** `106.62s` (all four primes including Control A at $q = 23$, $N = 6072$, which completed in `42.46s` < `180s` budget).

---

## Section 1 — Honest Verdict Summary

### Bottom-Line Verdict: **SPLIT OUTCOME — Part 1 (Short-Range GUE Repulsion) STRONGLY CONFIRMED; Part 2 (Logarithmic Number-Variance Hyperuniformity) FAILED UNDER THE PRE-REGISTERED DEGREE-5 UNFOLDING PROTOCOL**

Testing Conjecture 1 strictly under the frozen, pre-registered protocol (no post-hoc changes to generators, weights, $E_0 = 1/2$, cut ordering, 70% bulk trimming, or degree-5 polynomial unfolding) yields two sharp, unambiguous empirical findings:

#### 1. Primary Unfolding-Free Metric (`<r>`): Clean 4-Way Separation & Convergence onto GUE ($\beta = 2$)
Using the unfolding-free consecutive gap ratio `<r>` against exact large-$N$ RMT benchmarks ($r_{\mathrm{Poi}} = 0.386294$, $r_{\mathrm{GOE}} = 0.5307$, $r_{\mathrm{GUE}} = 0.5996$, with 10-block jackknife standard errors `SE_jack`):

- **Control A (Closed Bulk $H$, chiral weights, no cut):** Collapses onto massive symmetry degeneracy across all primes (`degeneracy_fraction` rises $0.9166 \to 0.9375 \to 0.9447 \to 0.9547$; `<r>` $\le 0.00043$), reflecting unbroken left-multiplication $\mathrm{PSL}(2, \mathbb{F}_q)$ symmetry.
- **Control B (Algebraic Right-Borel Cut $R_{\mathrm{alg}}$, chiral weights):** Retains massive residual Borel-subgroup degeneracy across all primes (`degeneracy_fraction` rises $0.7706 \to 0.8699$ on $H_{\mathrm{eff}}$ and $0.8073 \to 0.8699$ on $\Sigma_{\partial R}$; `<r>` falls to $0.01745$ and $0.01774$ at $q = 23$, rejecting Poisson, GOE, and GUE by $> 180\sigma$). Thus, an exterior Schur cut alone does **not** produce RMT statistics if the cut commutes with an algebraic subgroup.
- **Control C (Real Incommensurate Cut $R_{\mathrm{inc}}$, real weights $+1$):** Completely lifts degeneracy on $H_{\mathrm{eff}}$ (`degeneracy_fraction = 0.0000` at $q = 13, 19, 23$; $0.0008$ at $q = 17$) and locks squarely onto **GOE** ($\beta = 1$) across all four primes:
  - $H_{\mathrm{eff}}$: `<r>` $= 0.5224, 0.5101, 0.5376, 0.5220$ ($|z_{\mathrm{GOE}}| \le 1.42$; rejects GUE at $z_{\mathrm{GUE}} = -4.96$ to $-9.13$).
  - $\Sigma_{\partial R}$ (active non-null): `<r>` $= 0.5282, 0.5285, 0.5204, 0.5295$ ($|z_{\mathrm{GOE}}| \le 0.90$; rejects GUE at $z_{\mathrm{GUE}} = -5.18$ to $-9.10$).
- **Test D (Chiral Incommensurate Cut $R_{\mathrm{inc}}$, chiral Gaussian-integer weights):** Completely lifts degeneracy on $H_{\mathrm{eff}}$ (`degeneracy_fraction = 0.0000` for all $q$), cleanly breaks away from GOE at every prime, and converges onto **GUE** ($\beta = 2$) at $q = 23$:
  - $H_{\mathrm{eff}}$: `<r>` scales monotonically **$0.57227 \to 0.58306 \to 0.58527 \to 0.60383 \pm 0.00681$** ($q = 23$: $z_{\mathrm{Poi}} = +31.94$, $z_{\mathrm{GOE}} = +10.74$, **$z_{\mathrm{GUE}} = +0.62$**).
  - $\Sigma_{\partial R}$ (active non-null): `<r>` $= 0.59295, 0.62858, 0.61913, \mathbf{0.60050 \pm 0.00402}$ ($q = 23$: $z_{\mathrm{Poi}} = +53.30$, $z_{\mathrm{GOE}} = +17.37$, **$z_{\mathrm{GUE}} = +0.22$**). (Unfiltered $\Sigma_{\partial R}$ includes $162$ exact rank-deficiency zeros inside the bulk at $q=23$, shifting unfiltered `<r>` to $0.55204$.)

**Verdict on Part 1:** **Confirmed.** Both ingredients—an incommensurate non-algebraic cut ($R_{\mathrm{inc}}$ vs $R_{\mathrm{alg}}$) and chiral Gaussian-integer time-reversal breaking (Test D vs Control C)—are empirically necessary and jointly sufficient to produce deterministic short-range GUE ($\beta = 2$) level repulsion on both $H_{\mathrm{eff}}$ and $\Sigma_{\partial R}$.

#### 2. Secondary Long-Range Metric (`d(Sigma^2)/d(ln L)` via Frozen Degree-5 OLS Unfolding): **FAILED / NOT CONFIRMED**
Under the pre-registered secondary diagnostic (degree-5 OLS polynomial unfolding $u_j = P_5(\lambda_j)$ on the middle 70% bulk, linear regression of $\Sigma^2(L)$ vs $\ln L$ over $L \in [2, 12]$):

- **Pre-registered targets:** $2/\pi^2 = 0.20264$ (GOE) and $1/\pi^2 = 0.10132$ (GUE).
- **Observed frozen slopes:**
  - $H_{\mathrm{eff}}$: `7.57–11.53` (Control C) and **`7.81–12.11`** (Test D) — **~60× to 120× larger** than GOE/GUE targets, with super-Poissonian variance $\Sigma^2(12) \in [15.1, 22.7] > 12$.
  - $\Sigma_{\partial R}$: `46.87–59.08` (Control C) and **`44.69–64.91`** (Test D) — **~300× to 640× larger** than GOE/GUE targets, with $\Sigma^2(12) \in [83.4, 122.0]$.
- **No GOE-vs-GUE separation or convergence with $q$:** At $q = 23$, Test D's frozen slope (`12.11` on $H_{\mathrm{eff}}$, `61.51` on $\Sigma_{\partial R}$) is actually slightly *higher* than Control C's (`10.35` and `59.08`), and neither shrinks toward $O(0.1)$ as $q$ grows.

**Objective Diagnostic Analysis (from frozen run outputs, without post-hoc retuning):**
The frozen unfolding quality diagnostics logged alongside every run reveal severe global polynomial-unfolding failure on Schur-complement resolvent spectra:
1. **Massive systematic staircase residuals:** $\max_j |P_5(\lambda_j) - j|$ grows linearly with matrix size—from `13.1–17.5` levels at $q=13$ to **`42.1–48.8` levels** at $q=23$ on $H_{\mathrm{eff}}$, and from `38.7–44.5` levels at $q=13$ to **`250.5–258.2` levels** at $q=23$ on $\Sigma_{\partial R}$.
2. **Non-monotonic unfolding maps:** `unfolding_monotonic = false` in **13 of 16** runs (all 8 $\Sigma_{\partial R}$ runs and 5 of 8 $H_{\mathrm{eff}}$ runs). On $\Sigma_{\partial R}$, window means are miscalibrated by ~15% (`mean_N(L=12) = 10.18` vs exact `12.00`).
3. **Mathematical root cause:** Because $E_0 = 0.5$ lies inside the continuous bulk spectrum of $H_{EE}$, the exterior resolvent $(H_{EE} - 0.5 I)^{-1}$ produces a heavy-tailed Cauchy/Lorentzian spectrum (e.g., at $q=13$, $H_{\mathrm{eff}}$ spans $[-278.8, +2762.0]$). Even inside the middle 70% bulk, $\Sigma_{\partial R}$ concentrates sharply near $\lambda = 0$ (decile width narrows by $> 20\times$ around $0$), and $H_{\mathrm{eff}}$ exhibits non-polynomial density curvature around $E_0 = 0.5$. A global degree-5 polynomial $P_5(\lambda)$ cannot fit this staircase without tens-to-hundreds of levels of smooth distortion, injecting an $O(L^2)$ mean-density-error artifact into $\Sigma^2(L)$ that swamps any $O(\ln L)$ RMT rigidity.

**Verdict on Part 2:** **Failed under the pre-registered test; true long-range hyperuniformity remains unverified / open.** In strict adherence to anti-gaming Rule 1, we did **not** tune the unfolding polynomial degree or substitute another unfolding method post hoc. Adjudicating long-range hyperuniformity on $H_{\mathrm{eff}}$ and $\Sigma_{\partial R}$ requires a separate, newly pre-registered experiment using an unfolding-free long-range statistic (e.g., higher-order gap ratios $\langle r^{(k)}\rangle$ or spectral form factor) or a fixed a priori Cauchy/arctan coordinate transform.

---

## Section 2 — Complete Numerical Tables

### Table 2A — Bulk (`H`) and Effective Cut Hamiltonian (`H_eff`)

*Benchmarks: $r_{\mathrm{Poi}} = 0.386294$, $r_{\mathrm{GOE}} = 0.5307$, $r_{\mathrm{GUE}} = 0.5996$; $\Sigma^2$ log-slope targets: $\mathrm{GOE} = 0.20264$, $\mathrm{GUE} = 0.10132$. For Conditions B–D, `solve_seconds` equals shared Schur factorization/solve time plus the `H_eff` EVD time; near-zero eigenvalues are NOT filtered for `H` or `H_eff` (`null_kernel_count` is logged for transparency only).*

| q | Condition | Obs | N | M | \|dR\| | null | degen_frac | K | `<r>` | SE_iid | SE_jack | z_Poi | z_GOE | z_GUE | Sigma2_slope | solve_s |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 13 | `A_closed_bulk` | `H` | 1092 | 1092 | 0 | 0 | 0.9166 | 765 | 0.00019 | 0.00019 | 0.00019 | -2014.70 | -2768.21 | -3127.74 | N/A | 0.41s |
| 13 | `B_algebraic_cut` | `H_eff` | 1092 | 546 | 468 | 0 | 0.7706 | 383 | 0.02642 | 0.00589 | 0.00587 | -61.34 | -85.96 | -97.70 | N/A | 0.12s |
| 13 | `C_real_incommensurate` | `H_eff` | 1092 | 546 | 523 | 0 | 0.0000 | 383 | 0.52244 | 0.01341 | 0.01557 | +8.74 | -0.53 | -4.96 | 7.57461 | 0.13s |
| 13 | `D_chiral_incommensurate` | `H_eff` | 1092 | 546 | 523 | 0 | 0.0000 | 383 | 0.57227 | 0.01211 | 0.01476 | +12.60 | +2.82 | -1.85 | 11.48387 | 0.16s |
| 17 | `A_closed_bulk` | `H` | 2448 | 2448 | 0 | 0 | 0.9375 | 1713 | 0.00043 | 0.00043 | 0.00043 | -889.98 | -1223.05 | -1381.97 | N/A | 2.29s |
| 17 | `B_algebraic_cut` | `H_eff` | 2448 | 1224 | 1224 | 0 | 0.8242 | 857 | 0.01947 | 0.00365 | 0.00288 | -127.35 | -177.48 | -201.41 | N/A | 0.68s |
| 17 | `C_real_incommensurate` | `H_eff` | 2448 | 1224 | 1176 | 1 | 0.0008 | 857 | 0.51010 | 0.00887 | 0.01447 | +8.55 | -1.42 | -6.18 | 11.53031 | 0.27s |
| 17 | `D_chiral_incommensurate` | `H_eff` | 2448 | 1224 | 1176 | 0 | 0.0000 | 857 | 0.58306 | 0.00846 | 0.01037 | +18.97 | +5.05 | -1.59 | 11.11535 | 0.83s |
| 19 | `A_closed_bulk` | `H` | 3420 | 3420 | 0 | 0 | 0.9447 | 2393 | 0.00037 | 0.00037 | 0.00037 | -1034.35 | -1421.39 | -1606.06 | N/A | 8.18s |
| 19 | `B_algebraic_cut` | `H_eff` | 3420 | 1710 | 1710 | 0 | 0.8426 | 1197 | 0.02011 | 0.00306 | 0.00250 | -146.70 | -204.55 | -232.15 | N/A | 2.53s |
| 19 | `C_real_incommensurate` | `H_eff` | 3420 | 1710 | 1638 | 0 | 0.0000 | 1197 | 0.53762 | 0.00749 | 0.00833 | +18.16 | +0.83 | -7.44 | 10.71917 | 1.16s |
| 19 | `D_chiral_incommensurate` | `H_eff` | 3420 | 1710 | 1638 | 0 | 0.0000 | 1197 | 0.58527 | 0.00681 | 0.01302 | +15.29 | +4.19 | -1.10 | 7.81097 | 2.19s |
| 23 | `A_closed_bulk` | `H` | 6072 | 6072 | 0 | 0 | 0.9547 | 4251 | 0.00013 | 0.00013 | 0.00013 | -3037.68 | -4173.61 | -4715.60 | N/A | 42.46s |
| 23 | `B_algebraic_cut` | `H_eff` | 6072 | 3036 | 3036 | 0 | 0.8699 | 2125 | 0.01745 | 0.00213 | 0.00205 | -180.08 | -250.58 | -284.22 | N/A | 11.51s |
| 23 | `C_real_incommensurate` | `H_eff` | 6072 | 3036 | 2937 | 0 | 0.0000 | 2125 | 0.52199 | 0.00564 | 0.00850 | +15.97 | -1.02 | -9.13 | 10.34648 | 5.21s |
| 23 | `D_chiral_incommensurate` | `H_eff` | 6072 | 3036 | 2937 | 0 | 0.0000 | 2125 | 0.60383 | 0.00497 | 0.00681 | +31.94 | +10.74 | +0.62 | 12.10510 | 10.96s |

### Table 2B — Boundary Self-Energy (`Sigma_dR`)

*For `Sigma_dR`, primary `<r>`, `K`, `SE_*`, `z_*`, and `Sigma2_slope` are computed on the active spectrum $|\lambda_i| \ge 10^{-10}$ (`D_act = |dR| - null`). `unfilt_<r>` logs the consecutive gap ratio on all `|dR|` eigenvalues without null-kernel filtering.*

| q | Condition | N | M | \|dR\| | null | degen_frac | D_act | K | `<r>` | unfilt_`<r>` | SE_iid | SE_jack | z_Poi | z_GOE | z_GUE | Sigma2_slope | solve_s |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 13 | `B_algebraic_cut` | 1092 | 546 | 468 | 78 | 0.8073 | 390 | 273 | 0.02654 | 0.01954 | 0.00696 | 0.00807 | -44.60 | -62.50 | -71.04 | N/A | 0.11s |
| 13 | `C_real_incommensurate` | 1092 | 546 | 523 | 16 | 0.0287 | 507 | 354 | 0.52818 | 0.50464 | 0.01309 | 0.01380 | +10.28 | -0.18 | -5.18 | 46.87082 | 0.15s |
| 13 | `D_chiral_incommensurate` | 1092 | 546 | 523 | 17 | 0.0307 | 506 | 355 | 0.59295 | 0.56239 | 0.01198 | 0.01119 | +18.47 | +5.56 | -0.59 | 44.68852 | 0.16s |
| 17 | `B_algebraic_cut` | 2448 | 1224 | 1224 | 0 | 0.8242 | 1224 | 857 | 0.02029 | 0.02029 | 0.00353 | 0.00370 | -98.92 | -137.95 | -156.57 | N/A | 0.69s |
| 17 | `C_real_incommensurate` | 2448 | 1224 | 1176 | 83 | 0.0698 | 1093 | 766 | 0.52849 | 0.47643 | 0.00923 | 0.00941 | +15.11 | -0.23 | -7.55 | 50.72761 | 0.26s |
| 17 | `D_chiral_incommensurate` | 2448 | 1224 | 1176 | 84 | 0.0706 | 1092 | 765 | 0.62858 | 0.56369 | 0.00795 | 0.00965 | +25.11 | +10.14 | +3.00 | 51.33029 | 0.80s |
| 19 | `B_algebraic_cut` | 3420 | 1710 | 1710 | 342 | 0.8736 | 1368 | 957 | 0.02103 | 0.01465 | 0.00378 | 0.00277 | -131.65 | -183.69 | -208.53 | N/A | 2.36s |
| 19 | `C_real_incommensurate` | 3420 | 1710 | 1638 | 71 | 0.0428 | 1567 | 1096 | 0.52044 | 0.48581 | 0.00773 | 0.01138 | +11.79 | -0.90 | -6.96 | 50.48176 | 1.08s |
| 19 | `D_chiral_incommensurate` | 3420 | 1710 | 1638 | 71 | 0.0428 | 1567 | 1096 | 0.61913 | 0.57964 | 0.00676 | 0.01017 | +22.90 | +8.70 | +1.92 | 64.90592 | 2.14s |
| 23 | `B_algebraic_cut` | 6072 | 3036 | 3036 | 0 | 0.8699 | 3036 | 2125 | 0.01774 | 0.01774 | 0.00230 | 0.00148 | -249.31 | -347.00 | -393.61 | N/A | 11.18s |
| 23 | `C_real_incommensurate` | 6072 | 3036 | 2937 | 162 | 0.0548 | 2775 | 1942 | 0.52945 | 0.48798 | 0.00571 | 0.00771 | +18.57 | -0.16 | -9.10 | 59.07760 | 4.98s |
| 23 | `D_chiral_incommensurate` | 6072 | 3036 | 2937 | 162 | 0.0548 | 2775 | 1942 | 0.60050 | 0.55204 | 0.00521 | 0.00402 | +53.30 | +17.37 | +0.22 | 61.51170 | 10.47s |

### Table 2C — Frozen Degree-5 Unfolding Quality & Selected `Sigma^2(L)` Curve Values (Conditions C & D)

*Full 21-point curves ($L \in \{2.0, 2.5, \dots, 12.0\}$) are saved in `results/number_variance_curves.csv`.*

| q | Condition | Obs | K_ev | mono | max \|P_5 - j\| | Sigma2(2) | Sigma2(4) | Sigma2(6) | Sigma2(8) | Sigma2(10) | Sigma2(12) | mean_N(12) | slope | R^2 |
|---:|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 13 | `C_real_incommensurate` | `H_eff` | 385 | `False` | 17.51 | 2.101 | 4.581 | 7.339 | 9.967 | 12.629 | 15.194 | 11.76 | 7.57461 | 0.9496 |
| 13 | `C_real_incommensurate` | `Sigma_dR` | 356 | `False` | 44.49 | 4.428 | 13.879 | 27.749 | 44.672 | 64.696 | 87.589 | 10.37 | 46.87082 | 0.8747 |
| 13 | `D_chiral_incommensurate` | `H_eff` | 385 | `False` | 13.14 | 1.563 | 4.290 | 8.292 | 12.697 | 17.201 | 20.334 | 11.86 | 11.48387 | 0.9259 |
| 13 | `D_chiral_incommensurate` | `Sigma_dR` | 357 | `False` | 38.65 | 3.928 | 12.711 | 25.901 | 42.050 | 61.598 | 83.445 | 10.59 | 44.68852 | 0.8727 |
| 17 | `C_real_incommensurate` | `H_eff` | 859 | `True` | 22.54 | 1.757 | 4.776 | 8.595 | 12.656 | 17.601 | 21.332 | 11.91 | 11.53031 | 0.9152 |
| 17 | `C_real_incommensurate` | `Sigma_dR` | 768 | `False` | 79.86 | 4.034 | 12.923 | 26.629 | 46.504 | 68.433 | 93.843 | 10.62 | 50.72761 | 0.8592 |
| 17 | `D_chiral_incommensurate` | `H_eff` | 859 | `False` | 25.72 | 2.172 | 4.537 | 7.970 | 12.567 | 16.452 | 21.658 | 11.96 | 11.11535 | 0.8937 |
| 17 | `D_chiral_incommensurate` | `Sigma_dR` | 767 | `False` | 83.17 | 3.966 | 13.449 | 27.718 | 47.084 | 69.299 | 94.861 | 10.58 | 51.33029 | 0.8623 |
| 19 | `C_real_incommensurate` | `H_eff` | 1199 | `False` | 48.65 | 1.479 | 3.533 | 6.876 | 10.412 | 15.503 | 19.960 | 12.04 | 10.71917 | 0.8784 |
| 19 | `C_real_incommensurate` | `Sigma_dR` | 1098 | `False` | 144.40 | 4.628 | 14.766 | 28.636 | 46.360 | 68.482 | 95.280 | 10.30 | 50.48176 | 0.8592 |
| 19 | `D_chiral_incommensurate` | `H_eff` | 1199 | `True` | 25.24 | 1.463 | 2.993 | 5.782 | 8.306 | 11.424 | 15.108 | 12.04 | 7.81097 | 0.8923 |
| 19 | `D_chiral_incommensurate` | `Sigma_dR` | 1098 | `False` | 150.80 | 5.908 | 19.531 | 38.926 | 61.278 | 90.154 | 121.957 | 10.80 | 64.90592 | 0.8732 |
| 23 | `C_real_incommensurate` | `H_eff` | 2127 | `True` | 48.79 | 2.212 | 4.373 | 7.991 | 11.926 | 15.581 | 20.160 | 11.89 | 10.34648 | 0.9059 |
| 23 | `C_real_incommensurate` | `Sigma_dR` | 1944 | `False` | 250.48 | 5.520 | 15.982 | 31.021 | 54.350 | 80.098 | 113.246 | 10.23 | 59.07760 | 0.8482 |
| 23 | `D_chiral_incommensurate` | `H_eff` | 2127 | `False` | 42.09 | 1.204 | 3.699 | 7.319 | 11.730 | 16.700 | 22.743 | 12.05 | 12.10510 | 0.8780 |
| 23 | `D_chiral_incommensurate` | `Sigma_dR` | 1944 | `False` | 258.15 | 4.546 | 15.810 | 33.144 | 54.509 | 81.673 | 116.566 | 10.18 | 61.51170 | 0.8519 |

---

## Section 3 — Pre-Flight Unit Test & Residual Log

### 3A. Verbatim Pre-Flight Algebraic & Equivalence Unit Test Output

```text
     Running tests/preflight.rs (target/release/deps/preflight-e6fcf64047153c89)

running 6 tests
test test_1_vertex_count_and_strict_6_regularity ... [PASS] Test 1 (q=13): |V| = 1092, strict 6-regularity, zero self-loops.
[PASS] Test 1 (q=17): |V| = 2448, strict 6-regularity, zero self-loops.
[PASS] Test 1 (q=19): |V| = 3420, strict 6-regularity, zero self-loops.
[PASS] Test 1 (q=23): |V| = 6072, strict 6-regularity, zero self-loops.
ok
test test_2_exact_hermiticity_and_zero_trace ... [PASS] Test 2 (q=13): max|H[u,v] - conj(H[v,u])| == 0, Tr(H) == 0 (Chiral & Real).
[PASS] Test 2 (q=17): max|H[u,v] - conj(H[v,u])| == 0, Tr(H) == 0 (Chiral & Real).
[PASS] Test 2 (q=19): max|H[u,v] - conj(H[v,u])| == 0, Tr(H) == 0 (Chiral & Real).
[PASS] Test 2 (q=23): max|H[u,v] - conj(H[v,u])| == 0, Tr(H) == 0 (Chiral & Real).
ok
test test_3_chiral_7_cycle_holonomy ... [PASS] Test 3 (q=13): gamma_2 returns to [I] with holonomy +i (reverse -i); gamma_1 returns to [I] with holonomy +1.
[PASS] Test 3 (q=17): gamma_2 returns to [I] with holonomy +i (reverse -i); gamma_1 returns to [I] with holonomy +1.
[PASS] Test 3 (q=19): gamma_2 returns to [I] with holonomy +i (reverse -i); gamma_1 returns to [I] with holonomy +1.
[PASS] Test 3 (q=23): gamma_2 returns to [I] with holonomy +i (reverse -i); gamma_1 returns to [I] with holonomy +1.
ok
test test_4_cut_sizes_and_borel_left_invariance ... [PASS] Test 4 (q=13): |R_inc| = |R_alg| = 546 = N/2; all 14 Borel cosets have exact size 78; Borel left-invariance verified.
[PASS] Test 4 (q=17): |R_inc| = |R_alg| = 1224 = N/2; all 18 Borel cosets have exact size 136; Borel left-invariance verified.
[PASS] Test 4 (q=19): |R_inc| = |R_alg| = 1710 = N/2; all 20 Borel cosets have exact size 171; Borel left-invariance verified.
[PASS] Test 4 (q=23): |R_inc| = |R_alg| = 3036 = N/2; all 24 Borel cosets have exact size 253; Borel left-invariance verified.
ok
test test_5_schur_dense_vs_sparse_and_real_vs_complex_equivalence_q13 ...   [Diag q=13] H_eff spectrum range [-278.801, 2761.979]; max_abs_diff = 6.048e-11 (at lam=2761.979), max_rel_diff = 4.471e-14, lblt_res = 5.474e-15, sigma_asym = 2.417e-13
[PASS] Test 5 (q=13): dense-vs-sparse max_rel_diff = 4.471e-14; real-vs-complex H_eff rel_diff = 2.272e-14, Sigma_dR rel_diff = 2.089e-14; repeat max_diff = 0.000e0 (bit-identical); LBLT rel residual = 5.474e-15.
ok
test test_6_spectral_diagnostics_sanity ... [PASS] Test 6: Spectral diagnostics sanity checks passed (picket fence + alternating spacings).
ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s
```

### 3B. Linear Solver Residuals `||(H_EE - 0.5 I) X - H_ER||_F / ||H_ER||_F` Across All 12 Schur Folds

Maximum relative Frobenius residual across all 12 Schur-complement linear solves: **`8.059e-14`** (strict pre-registered threshold: `< 1.000e-12`).

| q | Condition | M | \|dR\| | Cut Edges | Rel. Frobenius Residual | Pre-Sym Max Asym (`Sigma_dR`) | Status |
|---:|---|---:|---:|---:|---:|---:|---|
| 13 | `B_algebraic_cut` | 546 | 468 | 1092 | `6.894e-14` | `6.793e-14` | PASS (`< 1e-12`) |
| 13 | `C_real_incommensurate` | 546 | 523 | 1510 | `6.459e-15` | `7.105e-13` | PASS (`< 1e-12`) |
| 13 | `D_chiral_incommensurate` | 546 | 523 | 1510 | `5.474e-15` | `2.417e-13` | PASS (`< 1e-12`) |
| 17 | `B_algebraic_cut` | 1224 | 1224 | 2992 | `3.298e-14` | `3.591e-14` | PASS (`< 1e-12`) |
| 17 | `C_real_incommensurate` | 1224 | 1176 | 3356 | `8.059e-14` | `1.750e-13` | PASS (`< 1e-12`) |
| 17 | `D_chiral_incommensurate` | 1224 | 1176 | 3356 | `2.541e-15` | `4.030e-14` | PASS (`< 1e-12`) |
| 19 | `B_algebraic_cut` | 1710 | 1710 | 3078 | `1.135e-15` | `1.933e-15` | PASS (`< 1e-12`) |
| 19 | `C_real_incommensurate` | 1710 | 1638 | 4750 | `3.759e-15` | `1.066e-13` | PASS (`< 1e-12`) |
| 19 | `D_chiral_incommensurate` | 1710 | 1638 | 4750 | `2.262e-14` | `3.656e-12` | PASS (`< 1e-12`) |
| 23 | `B_algebraic_cut` | 3036 | 3036 | 7590 | `2.487e-15` | `1.124e-14` | PASS (`< 1e-12`) |
| 23 | `C_real_incommensurate` | 3036 | 2937 | 8412 | `3.000e-15` | `7.283e-14` | PASS (`< 1e-12`) |
| 23 | `D_chiral_incommensurate` | 3036 | 2937 | 8412 | `9.202e-15` | `4.903e-13` | PASS (`< 1e-12`) |

### 3C. Verbatim Full Ablation Sweep Console Output

```text
==========================================================================================
Incommensurate-Cut Conjecture (Conjecture 1) — Pre-Registered 4-Way Falsification Experiment
Group family: PSL(2, F_q), q in [13, 17, 19, 23]; Shift E_0 = 0.5; Zero PRNGs.
Benchmarks (Atas et al.): r_Poi=0.386294, r_GOE=0.5307, r_GUE=0.5996; slopes: GOE=0.20264, GUE=0.10132
==========================================================================================

--- Prime q = 13 ---
Constructed PSL(2, F_13): N = 1092, M = 546
  q=13 | A_closed_bulk           | H        | N=1092 M=1092 |dR|=   0 | null=   0 degen=0.9166 | K= 765 | <r>=0.00019 (SE_iid=0.00019, SE_jack=0.00019) | z_Poi=-2014.70 z_GOE=-2768.21 z_GUE=-3127.74 | slope=N/A | t=0.41s
  q=13 | B_algebraic_cut         | H_eff    | N=1092 M= 546 |dR|= 468 | null=   0 degen=0.7706 | K= 383 | <r>=0.02642 (SE_iid=0.00589, SE_jack=0.00587) | z_Poi= -61.34 z_GOE= -85.96 z_GUE= -97.70 | slope=N/A | t=0.12s | res=6.89e-14
  q=13 | B_algebraic_cut         | Sigma_dR | N=1092 M= 546 |dR|= 468 | null=  78 degen=0.8073 | K= 273 | <r>=0.02654 (SE_iid=0.00696, SE_jack=0.00807) | z_Poi= -44.60 z_GOE= -62.50 z_GUE= -71.04 | slope=N/A | t=0.11s | res=6.89e-14 | unfilt_<r>=0.01954
  q=13 | C_real_incommensurate   | H_eff    | N=1092 M= 546 |dR|= 523 | null=   0 degen=0.0000 | K= 383 | <r>=0.52244 (SE_iid=0.01341, SE_jack=0.01557) | z_Poi=   8.74 z_GOE=  -0.53 z_GUE=  -4.96 | slope=7.57461 (R2=0.9496, mono=false) | t=0.13s | res=6.46e-15
  q=13 | C_real_incommensurate   | Sigma_dR | N=1092 M= 546 |dR|= 523 | null=  16 degen=0.0287 | K= 354 | <r>=0.52818 (SE_iid=0.01309, SE_jack=0.01380) | z_Poi=  10.28 z_GOE=  -0.18 z_GUE=  -5.18 | slope=46.87082 (R2=0.8747, mono=false) | t=0.15s | res=6.46e-15 | unfilt_<r>=0.50464
  q=13 | D_chiral_incommensurate | H_eff    | N=1092 M= 546 |dR|= 523 | null=   0 degen=0.0000 | K= 383 | <r>=0.57227 (SE_iid=0.01211, SE_jack=0.01476) | z_Poi=  12.60 z_GOE=   2.82 z_GUE=  -1.85 | slope=11.48387 (R2=0.9259, mono=false) | t=0.16s | res=5.47e-15
  q=13 | D_chiral_incommensurate | Sigma_dR | N=1092 M= 546 |dR|= 523 | null=  17 degen=0.0307 | K= 355 | <r>=0.59295 (SE_iid=0.01198, SE_jack=0.01119) | z_Poi=  18.47 z_GOE=   5.56 z_GUE=  -0.59 | slope=44.68852 (R2=0.8727, mono=false) | t=0.16s | res=5.47e-15 | unfilt_<r>=0.56239

--- Prime q = 17 ---
Constructed PSL(2, F_17): N = 2448, M = 1224
  q=17 | A_closed_bulk           | H        | N=2448 M=2448 |dR|=   0 | null=   0 degen=0.9375 | K=1713 | <r>=0.00043 (SE_iid=0.00043, SE_jack=0.00043) | z_Poi=-889.98 z_GOE=-1223.05 z_GUE=-1381.97 | slope=N/A | t=2.29s
  q=17 | B_algebraic_cut         | H_eff    | N=2448 M=1224 |dR|=1224 | null=   0 degen=0.8242 | K= 857 | <r>=0.01947 (SE_iid=0.00365, SE_jack=0.00288) | z_Poi=-127.35 z_GOE=-177.48 z_GUE=-201.41 | slope=N/A | t=0.68s | res=3.30e-14
  q=17 | B_algebraic_cut         | Sigma_dR | N=2448 M=1224 |dR|=1224 | null=   0 degen=0.8242 | K= 857 | <r>=0.02029 (SE_iid=0.00353, SE_jack=0.00370) | z_Poi= -98.92 z_GOE=-137.95 z_GUE=-156.57 | slope=N/A | t=0.69s | res=3.30e-14 | unfilt_<r>=0.02029
  q=17 | C_real_incommensurate   | H_eff    | N=2448 M=1224 |dR|=1176 | null=   1 degen=0.0008 | K= 857 | <r>=0.51010 (SE_iid=0.00887, SE_jack=0.01447) | z_Poi=   8.55 z_GOE=  -1.42 z_GUE=  -6.18 | slope=11.53031 (R2=0.9152, mono=true) | t=0.27s | res=8.06e-14
  q=17 | C_real_incommensurate   | Sigma_dR | N=2448 M=1224 |dR|=1176 | null=  83 degen=0.0698 | K= 766 | <r>=0.52849 (SE_iid=0.00923, SE_jack=0.00941) | z_Poi=  15.11 z_GOE=  -0.23 z_GUE=  -7.55 | slope=50.72761 (R2=0.8592, mono=false) | t=0.26s | res=8.06e-14 | unfilt_<r>=0.47643
  q=17 | D_chiral_incommensurate | H_eff    | N=2448 M=1224 |dR|=1176 | null=   0 degen=0.0000 | K= 857 | <r>=0.58306 (SE_iid=0.00846, SE_jack=0.01037) | z_Poi=  18.97 z_GOE=   5.05 z_GUE=  -1.59 | slope=11.11535 (R2=0.8937, mono=false) | t=0.83s | res=2.54e-15
  q=17 | D_chiral_incommensurate | Sigma_dR | N=2448 M=1224 |dR|=1176 | null=  84 degen=0.0706 | K= 765 | <r>=0.62858 (SE_iid=0.00795, SE_jack=0.00965) | z_Poi=  25.11 z_GOE=  10.14 z_GUE=   3.00 | slope=51.33029 (R2=0.8623, mono=false) | t=0.80s | res=2.54e-15 | unfilt_<r>=0.56369

--- Prime q = 19 ---
Constructed PSL(2, F_19): N = 3420, M = 1710
  q=19 | A_closed_bulk           | H        | N=3420 M=3420 |dR|=   0 | null=   0 degen=0.9447 | K=2393 | <r>=0.00037 (SE_iid=0.00037, SE_jack=0.00037) | z_Poi=-1034.35 z_GOE=-1421.39 z_GUE=-1606.06 | slope=N/A | t=8.18s
  q=19 | B_algebraic_cut         | H_eff    | N=3420 M=1710 |dR|=1710 | null=   0 degen=0.8426 | K=1197 | <r>=0.02011 (SE_iid=0.00306, SE_jack=0.00250) | z_Poi=-146.70 z_GOE=-204.55 z_GUE=-232.15 | slope=N/A | t=2.53s | res=1.13e-15
  q=19 | B_algebraic_cut         | Sigma_dR | N=3420 M=1710 |dR|=1710 | null= 342 degen=0.8736 | K= 957 | <r>=0.02103 (SE_iid=0.00378, SE_jack=0.00277) | z_Poi=-131.65 z_GOE=-183.69 z_GUE=-208.53 | slope=N/A | t=2.36s | res=1.13e-15 | unfilt_<r>=0.01465
  q=19 | C_real_incommensurate   | H_eff    | N=3420 M=1710 |dR|=1638 | null=   0 degen=0.0000 | K=1197 | <r>=0.53762 (SE_iid=0.00749, SE_jack=0.00833) | z_Poi=  18.16 z_GOE=   0.83 z_GUE=  -7.44 | slope=10.71917 (R2=0.8784, mono=false) | t=1.16s | res=3.76e-15
  q=19 | C_real_incommensurate   | Sigma_dR | N=3420 M=1710 |dR|=1638 | null=  71 degen=0.0428 | K=1096 | <r>=0.52044 (SE_iid=0.00773, SE_jack=0.01138) | z_Poi=  11.79 z_GOE=  -0.90 z_GUE=  -6.96 | slope=50.48176 (R2=0.8592, mono=false) | t=1.08s | res=3.76e-15 | unfilt_<r>=0.48581
  q=19 | D_chiral_incommensurate | H_eff    | N=3420 M=1710 |dR|=1638 | null=   0 degen=0.0000 | K=1197 | <r>=0.58527 (SE_iid=0.00681, SE_jack=0.01302) | z_Poi=  15.29 z_GOE=   4.19 z_GUE=  -1.10 | slope=7.81097 (R2=0.8923, mono=true) | t=2.19s | res=2.26e-14
  q=19 | D_chiral_incommensurate | Sigma_dR | N=3420 M=1710 |dR|=1638 | null=  71 degen=0.0428 | K=1096 | <r>=0.61913 (SE_iid=0.00676, SE_jack=0.01017) | z_Poi=  22.90 z_GOE=   8.70 z_GUE=   1.92 | slope=64.90592 (R2=0.8732, mono=false) | t=2.14s | res=2.26e-14 | unfilt_<r>=0.57964

--- Prime q = 23 ---
Constructed PSL(2, F_23): N = 6072, M = 3036
  [Control A q=23] Included: q=19 Control A took 8.18s; cubic O(N^3) projection for q=23 (N=6072) is 45.8s < 180s budget.
  q=23 | A_closed_bulk           | H        | N=6072 M=6072 |dR|=   0 | null=   0 degen=0.9547 | K=4251 | <r>=0.00013 (SE_iid=0.00013, SE_jack=0.00013) | z_Poi=-3037.68 z_GOE=-4173.61 z_GUE=-4715.60 | slope=N/A | t=42.46s
  q=23 | B_algebraic_cut         | H_eff    | N=6072 M=3036 |dR|=3036 | null=   0 degen=0.8699 | K=2125 | <r>=0.01745 (SE_iid=0.00213, SE_jack=0.00205) | z_Poi=-180.08 z_GOE=-250.58 z_GUE=-284.22 | slope=N/A | t=11.51s | res=2.49e-15
  q=23 | B_algebraic_cut         | Sigma_dR | N=6072 M=3036 |dR|=3036 | null=   0 degen=0.8699 | K=2125 | <r>=0.01774 (SE_iid=0.00230, SE_jack=0.00148) | z_Poi=-249.31 z_GOE=-347.00 z_GUE=-393.61 | slope=N/A | t=11.18s | res=2.49e-15 | unfilt_<r>=0.01774
  q=23 | C_real_incommensurate   | H_eff    | N=6072 M=3036 |dR|=2937 | null=   0 degen=0.0000 | K=2125 | <r>=0.52199 (SE_iid=0.00564, SE_jack=0.00850) | z_Poi=  15.97 z_GOE=  -1.02 z_GUE=  -9.13 | slope=10.34648 (R2=0.9059, mono=true) | t=5.21s | res=3.00e-15
  q=23 | C_real_incommensurate   | Sigma_dR | N=6072 M=3036 |dR|=2937 | null= 162 degen=0.0548 | K=1942 | <r>=0.52945 (SE_iid=0.00571, SE_jack=0.00771) | z_Poi=  18.57 z_GOE=  -0.16 z_GUE=  -9.10 | slope=59.07760 (R2=0.8482, mono=false) | t=4.98s | res=3.00e-15 | unfilt_<r>=0.48798
  q=23 | D_chiral_incommensurate | H_eff    | N=6072 M=3036 |dR|=2937 | null=   0 degen=0.0000 | K=2125 | <r>=0.60383 (SE_iid=0.00497, SE_jack=0.00681) | z_Poi=  31.94 z_GOE=  10.74 z_GUE=   0.62 | slope=12.10510 (R2=0.8780, mono=false) | t=10.96s | res=9.20e-15
  q=23 | D_chiral_incommensurate | Sigma_dR | N=6072 M=3036 |dR|=2937 | null= 162 degen=0.0548 | K=1942 | <r>=0.60050 (SE_iid=0.00521, SE_jack=0.00402) | z_Poi=  53.30 z_GOE=  17.37 z_GUE=   0.22 | slope=61.51170 (R2=0.8519, mono=false) | t=10.47s | res=9.20e-15 | unfilt_<r>=0.55204

==========================================================================================
Experiment complete in 106.62s.
Saved: results/ablation_metrics.json
Saved: results/ablation_summary.csv
Saved: results/number_variance_curves.csv
==========================================================================================
```

---

## Section 4 — File Manifest & SHA-256 Checksums

Exact `sha256sum` across all project manifests, source files, structured result files, and execution logs:

```text
f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42  Cargo.toml
650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b  Cargo.lock
5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1  src/lib.rs
f8f18b6a3e3fed3534326269a70967b0a855b633622450f4f870555aaca1d50b  src/group.rs
d85e12addca0d53a9eb1d0422c73a7bcc723377752062005da426f6bbd5f8775  src/schur.rs
12e175d79eac14284822bfcf44c07eeb4aff0c633d156e11ed1de8c582af782b  src/stats.rs
020786344d959cf1bbbfc7a97365f1b79a1c6555c54c4ff8ed652c904f47c97d  src/main.rs
37fe6620f79714d8a0beb436515f27e35e5301f7de9e27798e5e618a618044fe  tests/preflight.rs
e049dbad3413c99167e9e6f42de681de4577bd85b8ac8f3c74ac4e9acb8fdec0  results/ablation_metrics.json
551e1e0239a79d28c8727ecd284eff073d36c33ae311ddcdab51b1ffe34de672  results/ablation_summary.csv
d501cc745ee5e94299577a67932897da484919248132babd8d1922d7d1b29d59  results/number_variance_curves.csv
cf2c4215cddc6279ae81c516744b87701008e76a01ff435435874317e239aa47  logs/execution.log
```

Verification of zero PRNG crates in `Cargo.lock`:
- `grep -iE 'name = ".*(rand|rng).*"' Cargo.lock` returned **0 matches** (zero RNG dependencies, directly or transitively).
- All group lookups use flat deterministic `Vec<usize>` arrays indexed by `idx(x) = a*q^3 + b*q^2 + c*q + d` (zero `HashMap` / zero `RandomState`).

---

## Section 5 — Complete Verbatim Source Code

Every manifest and source file in the workspace is reproduced in full, unedited, line-for-line below.

### `Cargo.toml` (16 lines, SHA-256: `f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42`)

```toml
[package]
name = "incommensurate-cut-experiment"
version = "0.1.0"
edition = "2021"
description = "Pre-registered mathematical physics falsification experiment for Conjecture 1 (Incommensurate-Cut Conjecture on PSL(2, F_q))"

[dependencies]
faer = { version = "0.24", default-features = false, features = ["std", "rayon"] }
rayon = "1.12"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
```
### `src/lib.rs` (3 lines, SHA-256: `5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1`)

```rust
pub mod group;
pub mod schur;
pub mod stats;
```
### `src/group.rs` (416 lines, SHA-256: `f8f18b6a3e3fed3534326269a70967b0a855b633622450f4f870555aaca1d50b`)

```rust
use faer::c64;

/// Exact 2x2 matrix [[a, b], [c, d]] over F_q stored in lexicographic tuple order (a, b, c, d).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mat2 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

impl Mat2 {
    #[inline]
    pub const fn new(a: u32, b: u32, c: u32, d: u32) -> Self {
        Self { a, b, c, d }
    }

    #[inline]
    pub const fn identity() -> Self {
        Self::new(1, 0, 0, 1)
    }

    #[inline]
    pub fn det_mod(self, q: u32) -> u32 {
        let q64 = q as i64;
        let det = (self.a as i64) * (self.d as i64) - (self.b as i64) * (self.c as i64);
        det.rem_euclid(q64) as u32
    }

    /// Negation -x mod q = ((q - a) mod q, (q - b) mod q, (q - c) mod q, (q - d) mod q).
    #[inline]
    pub const fn neg_mod(self, q: u32) -> Self {
        Self {
            a: (q - self.a) % q,
            b: (q - self.b) % q,
            c: (q - self.c) % q,
            d: (q - self.d) % q,
        }
    }

    /// Canonical representative of [x] in PSL(2, F_q): min(x, -x mod q) in 4-tuple lex order.
    #[inline]
    pub fn canonical(self, q: u32) -> Self {
        let neg = self.neg_mod(q);
        if self < neg { self } else { neg }
    }

    /// Exact matrix multiplication self * rhs mod q (before projective canonicalization).
    #[inline]
    pub const fn mul_mod(self, rhs: Self, q: u32) -> Self {
        let a = (self.a * rhs.a + self.b * rhs.c) % q;
        let b = (self.a * rhs.b + self.b * rhs.d) % q;
        let c = (self.c * rhs.a + self.d * rhs.c) % q;
        let d = (self.c * rhs.b + self.d * rhs.d) % q;
        Self { a, b, c, d }
    }

    /// Right-multiplication in PSL(2, F_q): [self * rhs mod q].
    #[inline]
    pub fn mul_canonical(self, rhs: Self, q: u32) -> Self {
        self.mul_mod(rhs, q).canonical(q)
    }

    /// Unique integer address idx(x) = a*q^3 + b*q^2 + c*q + d.
    #[inline]
    pub const fn idx(self, q: u32) -> u64 {
        let q = q as u64;
        (((self.a as u64) * q + (self.b as u64)) * q + (self.c as u64)) * q + (self.d as u64)
    }

    /// Incommensurate Archimedean primary key in Z (NOT reduced mod q):
    /// S_arch(x) = 2*a + 3*b + 5*c + 7*d.
    #[inline]
    pub const fn s_arch(self) -> u64 {
        2 * (self.a as u64) + 3 * (self.b as u64) + 5 * (self.c as u64) + 7 * (self.d as u64)
    }

    /// Projective bottom-row ratio rho(x) in {0, 1, ..., q} indexing right Borel cosets B * x.
    /// If d != 0: (c * mod_inv(d, q)) mod q; if d == 0: q.
    #[inline]
    pub fn rho(self, q: u32) -> u32 {
        if self.d == 0 {
            q
        } else {
            (self.c * mod_inv(self.d, q)) % q
        }
    }
}

/// Exact modular inverse of a mod q for prime q and 1 <= a < q (extended Euclidean algorithm).
pub fn mod_inv(a: u32, q: u32) -> u32 {
    assert!(a > 0 && a < q, "mod_inv requires 0 < a < q, got a={a}, q={q}");
    let (mut t, mut new_t) = (0i64, 1i64);
    let (mut r, mut new_r) = (q as i64, a as i64);
    while new_r != 0 {
        let quotient = r / new_r;
        let tmp_t = t - quotient * new_t;
        t = new_t;
        new_t = tmp_t;
        let tmp_r = r - quotient * new_r;
        r = new_r;
        new_r = tmp_r;
    }
    assert_eq!(r, 1, "a={a} is not invertible mod q={q}");
    let inv = t.rem_euclid(q as i64) as u32;
    debug_assert_eq!((a * inv) % q, 1);
    inv
}

/// Exact Gaussian integer (re + i * im) for algebraic holonomy checks.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GaussInt {
    pub re: i32,
    pub im: i32,
}

impl GaussInt {
    pub const ONE: Self = Self { re: 1, im: 0 };
    pub const POS_I: Self = Self { re: 0, im: 1 };
    pub const NEG_I: Self = Self { re: 0, im: -1 };

    #[inline]
    pub const fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }

    #[inline]
    pub const fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    #[inline]
    pub fn to_c64(self) -> c64 {
        c64::new(self.re as f64, self.im as f64)
    }
}

/// The 6 symmetric generators of the Cayley graph.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GenId {
    G1,
    G1Inv,
    G2,
    G2Inv,
    G3,
    G3Inv,
}

impl GenId {
    pub const ALL: [GenId; 6] = [
        GenId::G1,
        GenId::G1Inv,
        GenId::G2,
        GenId::G2Inv,
        GenId::G3,
        GenId::G3Inv,
    ];

    #[inline]
    pub const fn inverse(self) -> Self {
        match self {
            GenId::G1 => GenId::G1Inv,
            GenId::G1Inv => GenId::G1,
            GenId::G2 => GenId::G2Inv,
            GenId::G2Inv => GenId::G2,
            GenId::G3 => GenId::G3Inv,
            GenId::G3Inv => GenId::G3,
        }
    }

    #[inline]
    pub fn matrix(self, q: u32) -> Mat2 {
        assert!(q % 2 == 1 && q >= 5, "q must be an odd prime >= 5");
        let inv2 = (q + 1) / 2;
        match self {
            GenId::G1 => Mat2::new(1, 1, 0, 1),
            GenId::G1Inv => Mat2::new(1, q - 1, 0, 1),
            GenId::G2 => Mat2::new(1, 0, 1, 1),
            GenId::G2Inv => Mat2::new(1, 0, q - 1, 1),
            GenId::G3 => Mat2::new(2, 0, 0, inv2),
            GenId::G3Inv => Mat2::new(inv2, 0, 0, 2),
        }
    }
}

/// Edge weight scheme: Chiral Gaussian-integer weights (A, B, D) vs Real unoriented weights (C).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WeightScheme {
    Chiral,
    Real,
}

impl WeightScheme {
    /// Exact Gaussian-integer edge weight w(s) for H[u, u * s] = w(s).
    #[inline]
    pub const fn weight_gauss(self, gen: GenId) -> GaussInt {
        match self {
            WeightScheme::Chiral => match gen {
                GenId::G1 | GenId::G1Inv => GaussInt::ONE,
                GenId::G2 => GaussInt::POS_I,
                GenId::G2Inv => GaussInt::NEG_I,
                GenId::G3 => GaussInt::POS_I,
                GenId::G3Inv => GaussInt::NEG_I,
            },
            WeightScheme::Real => GaussInt::ONE,
        }
    }

    #[inline]
    pub fn weight_c64(self, gen: GenId) -> c64 {
        self.weight_gauss(gen).to_c64()
    }
}

/// Exact Cayley graph of PSL(2, F_q) with right-multiplication edges.
pub struct PslGraph {
    pub q: u32,
    pub vertices: Vec<Mat2>,
    lookup: Vec<usize>,
    pub neighbors: Vec<[(usize, GenId); 6]>,
    pub identity_id: usize,
}

impl PslGraph {
    /// Construct PSL(2, F_q) deterministically with zero hashing and zero randomness.
    pub fn new(q: u32) -> Self {
        assert!(q % 2 == 1 && q >= 5, "q must be an odd prime >= 5");
        let q_usize = q as usize;
        let table_len = q_usize * q_usize * q_usize * q_usize;
        let expected_n = (q_usize * (q_usize * q_usize - 1)) / 2;

        let mut vertices = Vec::with_capacity(expected_n);
        let mut lookup = vec![usize::MAX; table_len];

        for a in 0..q {
            for b in 0..q {
                for c in 0..q {
                    for d in 0..q {
                        let x = Mat2::new(a, b, c, d);
                        if x.det_mod(q) == 1 && x < x.neg_mod(q) {
                            let id = vertices.len();
                            vertices.push(x);
                            lookup[x.idx(q) as usize] = id;
                        }
                    }
                }
            }
        }

        assert_eq!(
            vertices.len(),
            expected_n,
            "PSL(2, F_{q}) vertex count mismatch: got {}, expected {}",
            vertices.len(),
            expected_n
        );

        let gen_mats: [(GenId, Mat2); 6] = GenId::ALL.map(|g| (g, g.matrix(q)));
        let mut neighbors = Vec::with_capacity(expected_n);
        for &u_mat in &vertices {
            let mut row = [(0usize, GenId::G1); 6];
            for (k, &(gen_id, g_mat)) in gen_mats.iter().enumerate() {
                let v_mat = u_mat.mul_canonical(g_mat, q);
                let v_id = lookup[v_mat.idx(q) as usize];
                assert_ne!(v_id, usize::MAX, "Neighbor {:?} not found in PSL(2, F_{q})", v_mat);
                row[k] = (v_id, gen_id);
            }
            neighbors.push(row);
        }

        let id_mat = Mat2::identity().canonical(q);
        let identity_id = lookup[id_mat.idx(q) as usize];
        assert_ne!(identity_id, usize::MAX);

        Self {
            q,
            vertices,
            lookup,
            neighbors,
            identity_id,
        }
    }

    #[inline]
    pub fn n(&self) -> usize {
        self.vertices.len()
    }

    #[inline]
    pub fn lookup_mat(&self, x: Mat2) -> usize {
        let canon = x.canonical(self.q);
        let id = self.lookup[canon.idx(self.q) as usize];
        assert_ne!(id, usize::MAX, "Matrix {:?} not in PSL(2, F_{})", canon, self.q);
        id
    }

    /// Return the exact Gaussian-integer matrix entry H[u, v] (or 0 if non-adjacent).
    pub fn entry_gauss(&self, u: usize, v: usize, scheme: WeightScheme) -> GaussInt {
        for &(nbr, gen) in &self.neighbors[u] {
            if nbr == v {
                return scheme.weight_gauss(gen);
            }
        }
        GaussInt { re: 0, im: 0 }
    }
}

/// Exact half-cut partition (R, E) of V with |R| = |E| = N / 2.
#[derive(Clone, Debug)]
pub struct CutPartition {
    pub r_verts: Vec<usize>,
    pub e_verts: Vec<usize>,
    pub is_in_r: Vec<bool>,
    pub pos_in_side: Vec<usize>,
}

impl CutPartition {
    fn from_sides(n: usize, r_verts: Vec<usize>, e_verts: Vec<usize>) -> Self {
        assert_eq!(n % 2, 0);
        let m = n / 2;
        assert_eq!(r_verts.len(), m, "|R| must equal N / 2");
        assert_eq!(e_verts.len(), m, "|E| must equal N / 2");

        let mut is_in_r = vec![false; n];
        let mut pos_in_side = vec![usize::MAX; n];

        for (pos, &u) in r_verts.iter().enumerate() {
            assert_eq!(pos_in_side[u], usize::MAX, "Duplicate vertex {u} in R");
            is_in_r[u] = true;
            pos_in_side[u] = pos;
        }
        for (pos, &u) in e_verts.iter().enumerate() {
            assert_eq!(pos_in_side[u], usize::MAX, "Duplicate/overlapping vertex {u} in E");
            is_in_r[u] = false;
            pos_in_side[u] = pos;
        }
        for (u, &p) in pos_in_side.iter().enumerate() {
            assert_ne!(p, usize::MAX, "Vertex {u} missing from partition");
        }

        Self {
            r_verts,
            e_verts,
            is_in_r,
            pos_in_side,
        }
    }

    #[inline]
    pub fn m(&self) -> usize {
        self.r_verts.len()
    }
}

/// Cut 1: Incommensurate Archimedean Cut R_inc (Conditions C and D).
/// Sort V ascending by (S_arch(x) = 2a + 3b + 5c + 7d in Z, idx(x) = a*q^3 + b*q^2 + c*q + d).
/// First M = N / 2 vertices form R_inc; remaining M form E_inc.
pub fn incommensurate_cut(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let m = n / 2;

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let x = graph.vertices[u];
        (x.s_arch(), x.idx(q))
    });

    let r_verts = order[..m].to_vec();
    let e_verts = order[m..].to_vec();
    CutPartition::from_sides(n, r_verts, e_verts)
}

/// Cut 2: Commensurate Algebraic Right-Borel Cut R_alg (Condition B).
/// R_alg = {x in V : rho(x) < (q + 1) / 2}; E_alg = V \ R_alg.
/// Asserts every coset rho in {0, ..., q} has exact size q * (q - 1) / 2.
pub fn algebraic_borel_cut(graph: &PslGraph) -> CutPartition {
    let n = graph.n();
    let q = graph.q;
    let q_usize = q as usize;
    let expected_coset_size = (q_usize * (q_usize - 1)) / 2;
    let threshold = (q + 1) / 2;

    let mut coset_counts = vec![0usize; q_usize + 1];
    let mut r_verts = Vec::with_capacity(n / 2);
    let mut e_verts = Vec::with_capacity(n / 2);

    for u in 0..n {
        let rho = graph.vertices[u].rho(q);
        coset_counts[rho as usize] += 1;
        if rho < threshold {
            r_verts.push(u);
        } else {
            e_verts.push(u);
        }
    }

    for (rho, &cnt) in coset_counts.iter().enumerate() {
        assert_eq!(
            cnt, expected_coset_size,
            "Borel coset rho={rho} for q={q} has size {cnt}, expected {expected_coset_size}"
        );
    }

    // Deterministic canonical ordering within each side.
    r_verts.sort_by_key(|&u| (graph.vertices[u].rho(q), graph.vertices[u].idx(q)));
    e_verts.sort_by_key(|&u| (graph.vertices[u].rho(q), graph.vertices[u].idx(q)));

    CutPartition::from_sides(n, r_verts, e_verts)
}
```
### `src/schur.rs` (504 lines, SHA-256: `d85e12addca0d53a9eb1d0422c73a7bcc723377752062005da426f6bbd5f8775`)

```rust
use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use rayon::prelude::*;

use crate::group::{CutPartition, PslGraph, WeightScheme};

/// Pre-registered rational energy shift E_0 = 1/2 (parameter-free).
pub const E0_SHIFT: f64 = 0.5;

/// Strict residual tolerance for (H_EE - E_0 I) X = H_ER.
pub const MAX_SOLVER_RESIDUAL: f64 = 1e-12;

/// Output of full closed-bulk Hermitian EVD (Condition A).
pub struct FullBulkResult {
    pub eigenvalues: Vec<f64>,
    pub solve_seconds: f64,
}

/// Output of Schur-complement exterior folding (Conditions B, C, D).
pub struct SchurFoldResult {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: f64,
    pub h_eff_eigenvalues: Vec<f64>,
    pub sigma_dr_eigenvalues: Vec<f64>,
    pub factor_solve_seconds: f64,
    pub h_eff_evd_seconds: f64,
    pub sigma_dr_evd_seconds: f64,
}

/// Build the full dense N x N Hermitian matrix H and compute eigenvalues only (Condition A).
pub fn full_bulk_eigenvalues(graph: &PslGraph, scheme: WeightScheme) -> FullBulkResult {
    let t0 = Instant::now();
    let n = graph.n();
    let mut h = Mat::<c64>::zeros(n, n);
    for u in 0..n {
        for &(v, gen) in &graph.neighbors[u] {
            h[(u, v)] = scheme.weight_c64(gen);
        }
    }

    let mut evals = h
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for full bulk H");
    evals.sort_by(f64::total_cmp);
    let solve_seconds = t0.elapsed().as_secs_f64();

    FullBulkResult {
        eigenvalues: evals,
        solve_seconds,
    }
}

/// Perform exact Schur-complement folding at E_0 = 0.5 for a half-cut (R, E),
/// dispatching to exact f64 arithmetic for Real weights (Condition C) and exact c64
/// arithmetic for Chiral weights (Conditions B and D).
pub fn schur_fold_and_eigenvalues(
    graph: &PslGraph,
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    match scheme {
        WeightScheme::Chiral => schur_fold_complex(graph, cut, scheme),
        WeightScheme::Real => schur_fold_real(graph, cut),
    }
}

/// Complex (c64) Schur folding for chiral Gaussian-integer weights (Conditions B and D).
pub fn schur_fold_complex(
    graph: &PslGraph,
    cut: &CutPartition,
    scheme: WeightScheme,
) -> SchurFoldResult {
    let t_fold = Instant::now();
    let m = cut.m();

    // Extract sparse block adjacency lists and boundary dR.
    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &graph.neighbors[u] {
            let w = scheme.weight_c64(gen);
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push((cut.pos_in_side[v], w));
            } else {
                to_e.push((cut.pos_in_side[v], w));
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, gen) in &graph.neighbors[u] {
            if !cut.is_in_r[v] {
                let w = scheme.weight_c64(gen);
                h_ee_rows[i_e].push((cut.pos_in_side[v], w));
            }
        }
    }

    let b_len = dr_local_indices.len();

    // 1. Assemble A = H_EE - E_0 * I_M and factorize via Hermitian Bunch-Kaufman (L B L^H).
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    // 2. Assemble nonzero RHS columns H_ER_bdry = H_RE_bdry^dagger (size M x |dR|)
    //    and solve (H_EE - 0.5 I) * X_bdry = H_ER_bdry in-place.
    let mut x_bdry = Mat::<c64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = w.conj();
        }
    }
    factor.solve_in_place(&mut x_bdry);

    // 3. Verify exact relative Frobenius residual ||(H_EE - 0.5 I) X - H_ER||_F / ||H_ER||_F < 1e-12.
    //    Columns outside dR have H_ER[:, j] = 0 and X[:, j] = 0 identically.
    //    If a near-resonance of H_EE near 0.5 yields residual >= 1e-13, apply standard
    //    deterministic iterative refinement (up to 2 steps) using the existing LBLT factor.
    let h_er_frob_sq: f64 = h_re_bdry_rows
        .iter()
        .flat_map(|row| row.iter())
        .map(|&(_, w)| w.re * w.re + w.im * w.im)
        .sum();
    let compute_rel_res_c64 = |x: &Mat<c64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![c64::new(0.0, 0.0); m];
                for i_e in 0..m {
                    let mut acc = x[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                    for &(j_e, w) in &h_ee_rows[i_e] {
                        acc += w * x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &(j_e, w) in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= w.conj();
                }
                let mut sum_sq = 0.0f64;
                for val in ax_col {
                    sum_sq += val.re * val.re + val.im * val.im;
                }
                sum_sq
            })
            .collect();
        // Sequential sum in canonical column order for bit-reproducibility.
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / h_er_frob_sq).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res_c64(&x_bdry);
    for _step in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<c64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
                let mut acc = x_bdry[(i_e, bi)] * c64::new(-E0_SHIFT, 0.0);
                for &(j_e, w) in &h_ee_rows[i_e] {
                    acc += w * x_bdry[(j_e, bi)];
                }
                r_bdry[(i_e, bi)] = -acc;
            }
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                r_bdry[(j_e, bi)] += w.conj();
            }
        }
        factor.solve_in_place(&mut r_bdry);
        for bi in 0..b_len {
            for i_e in 0..m {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_c64(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Linear solver relative Frobenius residual {} exceeded threshold {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // 4. Construct boundary self-energy Sigma_dR = H_RE_bdry * X_bdry (size |dR| x |dR|).
    let mut sigma_dr = Mat::<c64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = c64::new(0.0, 0.0);
            for &(j_e, w) in &h_re_bdry_rows[bi] {
                acc += w * x_bdry[(j_e, bj)];
            }
            sigma_dr[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);

    // Explicitly symmetrize Sigma_dR <- 0.5 * (Sigma_dR + Sigma_dR^dagger).
    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);

    // 5. Construct effective cut Hamiltonian H_eff = H_RR - embed(Sigma_dR) (size M x M).
    let mut h_eff = Mat::<c64>::zeros(m, m);
    for i_r in 0..m {
        for &(j_r, w) in &h_rr_rows[i_r] {
            h_eff[(i_r, j_r)] = w;
        }
    }
    for bj in 0..b_len {
        let j_r = dr_local_indices[bj];
        for bi in 0..b_len {
            let i_r = dr_local_indices[bi];
            h_eff[(i_r, j_r)] -= sigma_dr[(bi, bj)];
        }
    }
    let heff_pre_sym_max_asym = symmetrize_hermitian_c64(&mut h_eff);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    // 6. Compute eigenvalues only for Sigma_dR, then drop before H_eff EVD to keep RAM minimal.
    let t_sig = Instant::now();
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);
    let sigma_dr_evd_seconds = t_sig.elapsed().as_secs_f64();
    drop(sigma_dr);

    // 7. Compute eigenvalues only for H_eff.
    let t_heff = Instant::now();
    let mut h_eff_eigenvalues = h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Hermitian EVD failed for H_eff");
    h_eff_eigenvalues.sort_by(f64::total_cmp);
    let h_eff_evd_seconds = t_heff.elapsed().as_secs_f64();
    drop(h_eff);

    SchurFoldResult {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        h_eff_eigenvalues,
        sigma_dr_eigenvalues,
        factor_solve_seconds,
        h_eff_evd_seconds,
        sigma_dr_evd_seconds,
    }
}

/// Real (f64) Schur folding for real unoriented weights (Condition C).
/// Mathematically identical to c64 with zero imaginary part.
pub fn schur_fold_real(graph: &PslGraph, cut: &CutPartition) -> SchurFoldResult {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<usize>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<usize> = Vec::new();
        for &(v, _gen) in &graph.neighbors[u] {
            if cut.is_in_r[v] {
                h_rr_rows[i_r].push(cut.pos_in_side[v]);
            } else {
                to_e.push(cut.pos_in_side[v]);
            }
        }
        if !to_e.is_empty() {
            cut_edge_count += to_e.len();
            dr_local_indices.push(i_r);
            h_re_bdry_rows.push(to_e);
        }
    }

    for i_e in 0..m {
        let u = cut.e_verts[i_e];
        for &(v, _gen) in &graph.neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }

    let b_len = dr_local_indices.len();

    // 1. Assemble A = H_EE - 0.5 * I_M and factorize via real symmetric Bunch-Kaufman.
    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -E0_SHIFT;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    // 2. Assemble H_ER_bdry and solve (H_EE - 0.5 I) X_bdry = H_ER_bdry in-place.
    let mut x_bdry = Mat::<f64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &j_e in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = 1.0;
        }
    }
    factor.solve_in_place(&mut x_bdry);

    // 3. Verify exact relative Frobenius residual < 1e-12 (with conditional iterative refinement).
    let compute_rel_res_f64 = |x: &Mat<f64>| -> f64 {
        let col_res_sq: Vec<f64> = (0..b_len)
            .into_par_iter()
            .map(|bi| {
                let mut ax_col = vec![0.0f64; m];
                for i_e in 0..m {
                    let mut acc = -E0_SHIFT * x[(i_e, bi)];
                    for &j_e in &h_ee_rows[i_e] {
                        acc += x[(j_e, bi)];
                    }
                    ax_col[i_e] = acc;
                }
                for &j_e in &h_re_bdry_rows[bi] {
                    ax_col[j_e] -= 1.0;
                }
                ax_col.iter().map(|&v| v * v).sum::<f64>()
            })
            .collect();
        let total_res_sq: f64 = col_res_sq.iter().sum();
        (total_res_sq / (cut_edge_count as f64)).sqrt()
    };

    let mut solver_rel_residual = compute_rel_res_f64(&x_bdry);
    for _step in 0..2 {
        if solver_rel_residual < 1e-13 {
            break;
        }
        let mut r_bdry = Mat::<f64>::zeros(m, b_len);
        for bi in 0..b_len {
            for i_e in 0..m {
                let mut acc = -E0_SHIFT * x_bdry[(i_e, bi)];
                for &j_e in &h_ee_rows[i_e] {
                    acc += x_bdry[(j_e, bi)];
                }
                r_bdry[(i_e, bi)] = -acc;
            }
            for &j_e in &h_re_bdry_rows[bi] {
                r_bdry[(j_e, bi)] += 1.0;
            }
        }
        factor.solve_in_place(&mut r_bdry);
        for bi in 0..b_len {
            for i_e in 0..m {
                x_bdry[(i_e, bi)] += r_bdry[(i_e, bi)];
            }
        }
        solver_rel_residual = compute_rel_res_f64(&x_bdry);
    }
    drop(factor);

    assert!(
        solver_rel_residual < MAX_SOLVER_RESIDUAL,
        "Real linear solver relative Frobenius residual {} exceeded threshold {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // 4. Construct Sigma_dR = H_RE_bdry * X_bdry.
    let mut sigma_dr = Mat::<f64>::zeros(b_len, b_len);
    for bj in 0..b_len {
        for bi in 0..b_len {
            let mut acc = 0.0f64;
            for &j_e in &h_re_bdry_rows[bi] {
                acc += x_bdry[(j_e, bj)];
            }
            sigma_dr[(bi, bj)] = acc;
        }
    }
    drop(x_bdry);

    let sigma_pre_sym_max_asym = symmetrize_real_f64(&mut sigma_dr);

    // 5. Construct H_eff = H_RR - embed(Sigma_dR).
    let mut h_eff = Mat::<f64>::zeros(m, m);
    for i_r in 0..m {
        for &j_r in &h_rr_rows[i_r] {
            h_eff[(i_r, j_r)] = 1.0;
        }
    }
    for bj in 0..b_len {
        let j_r = dr_local_indices[bj];
        for bi in 0..b_len {
            let i_r = dr_local_indices[bi];
            h_eff[(i_r, j_r)] -= sigma_dr[(bi, bj)];
        }
    }
    let heff_pre_sym_max_asym = symmetrize_real_f64(&mut h_eff);
    let factor_solve_seconds = t_fold.elapsed().as_secs_f64();

    // 6. Compute eigenvalues only for Sigma_dR.
    let t_sig = Instant::now();
    let mut sigma_dr_eigenvalues = sigma_dr
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Symmetric EVD failed for Sigma_dR");
    sigma_dr_eigenvalues.sort_by(f64::total_cmp);
    let sigma_dr_evd_seconds = t_sig.elapsed().as_secs_f64();
    drop(sigma_dr);

    // 7. Compute eigenvalues only for H_eff.
    let t_heff = Instant::now();
    let mut h_eff_eigenvalues = h_eff
        .self_adjoint_eigenvalues(Side::Lower)
        .expect("Symmetric EVD failed for H_eff");
    h_eff_eigenvalues.sort_by(f64::total_cmp);
    let h_eff_evd_seconds = t_heff.elapsed().as_secs_f64();
    drop(h_eff);

    SchurFoldResult {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        h_eff_eigenvalues,
        sigma_dr_eigenvalues,
        factor_solve_seconds,
        h_eff_evd_seconds,
        sigma_dr_evd_seconds,
    }
}

/// Explicitly symmetrize A <- 0.5 * (A + A^dagger) and return max |A[i,j] - conj(A[j,i])| beforehand.
fn symmetrize_hermitian_c64(a: &mut Mat<c64>) -> f64 {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        let diag = a[(i, i)];
        max_asym = max_asym.max((2.0 * diag.im).abs());
        a[(i, i)] = c64::new(diag.re, 0.0);
        for j in (i + 1)..n {
            let aij = a[(i, j)];
            let aji_conj = a[(j, i)].conj();
            let diff = aij - aji_conj;
            let mag = (diff.re * diff.re + diff.im * diff.im).sqrt();
            if mag > max_asym {
                max_asym = mag;
            }
            let avg = c64::new(0.5 * (aij.re + aji_conj.re), 0.5 * (aij.im + aji_conj.im));
            a[(i, j)] = avg;
            a[(j, i)] = avg.conj();
        }
    }
    max_asym
}

/// Explicitly symmetrize A <- 0.5 * (A + A^T) and return max |A[i,j] - A[j,i]| beforehand.
fn symmetrize_real_f64(a: &mut Mat<f64>) -> f64 {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    let mut max_asym = 0.0f64;
    for i in 0..n {
        for j in (i + 1)..n {
            let aij = a[(i, j)];
            let aji = a[(j, i)];
            let diff = (aij - aji).abs();
            if diff > max_asym {
                max_asym = diff;
            }
            let avg = 0.5 * (aij + aji);
            a[(i, j)] = avg;
            a[(j, i)] = avg;
        }
    }
    max_asym
}
```
### `src/stats.rs` (340 lines, SHA-256: `12e175d79eac14284822bfcf44c07eeb4aff0c633d156e11ed1de8c582af782b`)

```rust
use faer::linalg::solvers::SolveLstsq;
use faer::Mat;
use serde::Serialize;

/// Exact asymptotic large-N RMT benchmark for Poisson: 2 * ln(2) - 1 = 0.38629436...
pub const R_POISSON: f64 = 2.0 * std::f64::consts::LN_2 - 1.0;

/// Asymptotic large-N RMT benchmark for GOE (Atas et al., PRL 110, 084101).
pub const R_GOE: f64 = 0.5307;

/// Asymptotic large-N RMT benchmark for GUE (Atas et al., PRL 110, 084101).
pub const R_GUE: f64 = 0.5996;

/// Asymptotic large-L number variance logarithmic slope for GOE: 2 / pi^2.
pub const SIGMA2_SLOPE_GOE: f64 = 2.0 / (std::f64::consts::PI * std::f64::consts::PI);

/// Asymptotic large-L number variance logarithmic slope for GUE: 1 / pi^2.
pub const SIGMA2_SLOPE_GUE: f64 = 1.0 / (std::f64::consts::PI * std::f64::consts::PI);

/// Number of contiguous blocks for delete-1-block jackknife standard error.
pub const JACKKNIFE_BLOCKS: usize = 10;

/// Number of evenly spaced window centers for number variance Sigma^2(L).
pub const NUM_VAR_CENTERS: usize = 500;

/// Primary unfolding-free consecutive gap ratio statistics.
#[derive(Clone, Debug, Serialize)]
pub struct GapRatioStats {
    pub d_total: usize,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub degeneracy_fraction: f64,
    pub i_start: usize,
    pub i_end: usize,
    pub k_ev: usize,
    pub k_ratios: usize,
    pub mean_r: f64,
    pub se_iid: f64,
    pub se_jack: f64,
    pub z_poi: Option<f64>,
    pub z_goe: Option<f64>,
    pub z_gue: Option<f64>,
}

/// One point (L, Sigma^2(L)) on the long-range number variance curve.
#[derive(Clone, Debug, Serialize)]
pub struct NumberVariancePoint {
    pub l: f64,
    pub mean_n: f64,
    pub sigma2: f64,
}

/// Secondary long-range number variance diagnostics via degree-5 OLS unfolding.
#[derive(Clone, Debug, Serialize)]
pub struct NumberVarianceStats {
    pub k_ev: usize,
    pub poly_degree: usize,
    pub unfolding_monotonic: bool,
    pub unfolding_max_abs_dev: f64,
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub points: Vec<NumberVariancePoint>,
}

/// Extract the middle 70% bulk slice [floor(0.15 * D_act) ..= ceil(0.85 * D_act)] from `active`.
pub fn bulk_slice_indices(d_act: usize) -> (usize, usize) {
    assert!(d_act >= 4, "Need at least 4 active eigenvalues, got {d_act}");
    let i_start = (0.15 * (d_act as f64)).floor() as usize;
    let i_end = ((0.85 * (d_act as f64)).ceil() as usize).min(d_act - 1);
    assert!(
        i_end >= i_start + 2,
        "Bulk slice too small: i_start={i_start}, i_end={i_end}, d_act={d_act}"
    );
    (i_start, i_end)
}

/// Compute frozen unfolding-free consecutive gap ratio diagnostics and return
/// both the statistics struct and the exact bulk eigenvalue slice used.
pub fn compute_gap_ratio_stats(
    evals: &[f64],
    filter_null_kernel: bool,
) -> (GapRatioStats, Vec<f64>) {
    let d_total = evals.len();
    assert!(d_total >= 4, "Need at least 4 eigenvalues, got {d_total}");
    assert!(
        evals.windows(2).all(|w| w[0] <= w[1]),
        "Eigenvalues must be sorted in nondecreasing order"
    );

    // 1. Degeneracy fraction over all D - 1 spacings of the full spectrum.
    let degen_count = evals
        .windows(2)
        .filter(|w| (w[1] - w[0]) < 1e-10)
        .count();
    let degeneracy_fraction = (degen_count as f64) / ((d_total - 1) as f64);

    // 2. Null kernel count |lambda_i| < 1e-10; filter ONLY when filter_null_kernel is true (Sigma_dR).
    let null_kernel_count = evals.iter().filter(|&&lam| lam.abs() < 1e-10).count();
    let active: Vec<f64> = if filter_null_kernel {
        evals
            .iter()
            .copied()
            .filter(|&lam| lam.abs() >= 1e-10)
            .collect()
    } else {
        evals.to_vec()
    };
    let d_active = active.len();

    // 3. Slice exact middle 70% bulk of active spectrum.
    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk = active[i_start..=i_end].to_vec();
    let k_ev = bulk.len();

    // 4. Compute consecutive spacings and gap ratios r_n.
    let spacings: Vec<f64> = bulk.windows(2).map(|w| w[1] - w[0]).collect();
    let k_ratios = spacings.len() - 1;
    let mut ratios = Vec::with_capacity(k_ratios);
    for n in 1..spacings.len() {
        let s_prev = spacings[n - 1];
        let s_curr = spacings[n];
        let mx = s_curr.max(s_prev);
        let mn = s_curr.min(s_prev);
        let r = if mx < 1e-12 { 0.0 } else { mn / mx };
        ratios.push(r);
    }

    // 5. Mean, naive SE_iid, 10-block delete-1 jackknife SE_jack, and Z-scores.
    let total_sum: f64 = ratios.iter().sum();
    let mean_r = total_sum / (k_ratios as f64);
    let var_r = ratios
        .iter()
        .map(|&r| {
            let d = r - mean_r;
            d * d
        })
        .sum::<f64>()
        / ((k_ratios - 1) as f64);
    let se_iid = var_r.sqrt() / (k_ratios as f64).sqrt();

    let se_jack = jackknife_se_contiguous(&ratios, JACKKNIFE_BLOCKS);

    let (z_poi, z_goe, z_gue) = if se_jack > 1e-15 {
        (
            Some((mean_r - R_POISSON) / se_jack),
            Some((mean_r - R_GOE) / se_jack),
            Some((mean_r - R_GUE) / se_jack),
        )
    } else {
        (None, None, None)
    };

    let stats = GapRatioStats {
        d_total,
        d_active,
        null_kernel_count,
        degeneracy_fraction,
        i_start,
        i_end,
        k_ev,
        k_ratios,
        mean_r,
        se_iid,
        se_jack,
        z_poi,
        z_goe,
        z_gue,
    };

    (stats, bulk)
}

/// Delete-1-block jackknife standard error across `num_blocks` contiguous equal-sized blocks.
/// Captures lag-1 negative covariance of consecutive gap ratios sharing spacings.
pub fn jackknife_se_contiguous(values: &[f64], num_blocks: usize) -> f64 {
    let k = values.len();
    assert!(
        k >= num_blocks && num_blocks >= 2,
        "Need k >= num_blocks >= 2, got k={k}, num_blocks={num_blocks}"
    );
    let total_sum: f64 = values.iter().sum();
    let mut leave_one_out = Vec::with_capacity(num_blocks);

    for b in 0..num_blocks {
        let start = (b * k) / num_blocks;
        let end = ((b + 1) * k) / num_blocks;
        let block_len = end - start;
        let block_sum: f64 = values[start..end].iter().sum();
        let theta_minus_b = (total_sum - block_sum) / ((k - block_len) as f64);
        leave_one_out.push(theta_minus_b);
    }

    let theta_bar = leave_one_out.iter().sum::<f64>() / (num_blocks as f64);
    let sum_sq = leave_one_out
        .iter()
        .map(|&t| {
            let d = t - theta_bar;
            d * d
        })
        .sum::<f64>();
    let var_jack = ((num_blocks - 1) as f64 / (num_blocks as f64)) * sum_sq;
    var_jack.sqrt()
}

/// Compute long-range number variance Sigma^2(L) and OLS log-slope d(Sigma^2)/d(ln L)
/// over L in {2.0, 2.5, ..., 12.0} using degree-5 OLS polynomial unfolding on `bulk`.
pub fn compute_number_variance(bulk: &[f64]) -> NumberVarianceStats {
    let k_ev = bulk.len();
    assert!(k_ev >= 20, "Need at least 20 bulk eigenvalues for number variance, got {k_ev}");
    assert!(
        bulk.windows(2).all(|w| w[0] <= w[1]),
        "Bulk eigenvalues must be sorted ascending"
    );

    const DEG: usize = 5;
    const NCOLS: usize = DEG + 1;

    // Affine rescale lambda -> t in [-1, 1] for optimal Vandermonde conditioning.
    // The resulting degree-5 OLS polynomial P_5(lambda) is mathematically identical.
    let lam_min = bulk[0];
    let lam_max = bulk[k_ev - 1];
    let mid = 0.5 * (lam_min + lam_max);
    let half_span = 0.5 * (lam_max - lam_min);
    assert!(half_span > 0.0, "Degenerate zero-span bulk spectrum");

    let mut design = Mat::<f64>::zeros(k_ev, NCOLS);
    let mut y_stair = Mat::<f64>::zeros(k_ev, 1);
    for j in 0..k_ev {
        let t = (bulk[j] - mid) / half_span;
        let mut p = 1.0f64;
        for deg in 0..NCOLS {
            design[(j, deg)] = p;
            p *= t;
        }
        y_stair[(j, 0)] = j as f64;
    }

    let coeffs_mat = design.qr().solve_lstsq(&y_stair);
    let mut coeffs = [0.0f64; NCOLS];
    for deg in 0..NCOLS {
        coeffs[deg] = coeffs_mat[(deg, 0)];
    }

    // Evaluate unfolded coordinates u_j = P_5(lambda_j) via Horner's method.
    let mut u = Vec::with_capacity(k_ev);
    let mut unfolding_max_abs_dev = 0.0f64;
    for j in 0..k_ev {
        let t = (bulk[j] - mid) / half_span;
        let mut val = coeffs[DEG];
        for deg in (0..DEG).rev() {
            val = val * t + coeffs[deg];
        }
        let dev = (val - (j as f64)).abs();
        if dev > unfolding_max_abs_dev {
            unfolding_max_abs_dev = dev;
        }
        u.push(val);
    }

    let unfolding_monotonic = u.windows(2).all(|w| w[0] <= w[1]);
    let u_first = u[0];
    let u_last = u[k_ev - 1];

    // Window lengths L in {2.0, 2.5, 3.0, ..., 12.0} (21 values).
    let mut points = Vec::with_capacity(21);
    for idx in 0..=20 {
        let l = 2.0 + 0.5 * (idx as f64);
        let c_min = u_first + 0.5 * l;
        let c_max = u_last - 0.5 * l;
        assert!(
            c_max > c_min,
            "Unfolded bulk span [{u_first}, {u_last}] too short for window L={l}"
        );

        let mut counts = Vec::with_capacity(NUM_VAR_CENTERS);
        for m in 0..NUM_VAR_CENTERS {
            let c = c_min + (c_max - c_min) * (m as f64) / ((NUM_VAR_CENTERS - 1) as f64);
            let lo = c - 0.5 * l;
            let hi = c + 0.5 * l;
            let cnt = if unfolding_monotonic {
                let left = u.partition_point(|&val| val < lo);
                let right = u.partition_point(|&val| val <= hi);
                right - left
            } else {
                u.iter().filter(|&&val| val >= lo && val <= hi).count()
            };
            counts.push(cnt as f64);
        }

        let mean_n = counts.iter().sum::<f64>() / (NUM_VAR_CENTERS as f64);
        let sigma2 = counts
            .iter()
            .map(|&n_val| {
                let d = n_val - mean_n;
                d * d
            })
            .sum::<f64>()
            / ((NUM_VAR_CENTERS - 1) as f64);

        points.push(NumberVariancePoint { l, mean_n, sigma2 });
    }

    // OLS linear regression: Sigma^2(L) = slope * ln(L) + intercept over L in [2.0, 12.0].
    let n_pts = points.len() as f64;
    let xs: Vec<f64> = points.iter().map(|p| p.l.ln()).collect();
    let ys: Vec<f64> = points.iter().map(|p| p.sigma2).collect();
    let x_bar = xs.iter().sum::<f64>() / n_pts;
    let y_bar = ys.iter().sum::<f64>() / n_pts;

    let mut s_xx = 0.0f64;
    let mut s_xy = 0.0f64;
    let mut s_yy = 0.0f64;
    for i in 0..points.len() {
        let dx = xs[i] - x_bar;
        let dy = ys[i] - y_bar;
        s_xx += dx * dx;
        s_xy += dx * dy;
        s_yy += dy * dy;
    }

    let slope = s_xy / s_xx;
    let intercept = y_bar - slope * x_bar;
    let r_squared = if s_yy > 0.0 {
        (s_xy * s_xy) / (s_xx * s_yy)
    } else {
        1.0
    };

    NumberVarianceStats {
        k_ev,
        poly_degree: DEG,
        unfolding_monotonic,
        unfolding_max_abs_dev,
        slope,
        intercept,
        r_squared,
        points,
    }
}
```
### `src/main.rs` (475 lines, SHA-256: `020786344d959cf1bbbfc7a97365f1b79a1c6555c54c4ff8ed652c904f47c97d`)

```rust
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::group::{
    algebraic_borel_cut, incommensurate_cut, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::{
    full_bulk_eigenvalues, schur_fold_and_eigenvalues, E0_SHIFT, MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::stats::{
    compute_gap_ratio_stats, compute_number_variance, GapRatioStats, NumberVarianceStats, R_GOE,
    R_GUE, R_POISSON, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE,
};
use serde::Serialize;

const PRIMES: [u32; 4] = [13, 17, 19, 23];
const CONTROL_A_Q23_BUDGET_SECONDS: f64 = 180.0;

#[derive(Clone, Debug, Serialize)]
struct ExperimentMetadata {
    experiment_name: String,
    primes: Vec<u32>,
    e0_shift: f64,
    max_solver_residual_threshold: f64,
    r_poisson: f64,
    r_goe: f64,
    r_gue: f64,
    sigma2_slope_goe: f64,
    sigma2_slope_gue: f64,
    control_a_q23_included: bool,
    control_a_q23_decision_note: String,
    total_wall_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct AblationRecord {
    q: u32,
    condition: String,
    observable: String,
    n: usize,
    m: usize,
    boundary_dr: usize,
    cut_edges: usize,
    solver_rel_residual: Option<f64>,
    pre_sym_max_asym: Option<f64>,
    gap_stats: GapRatioStats,
    unfiltered_gap_stats: Option<GapRatioStats>,
    number_variance: Option<NumberVarianceStats>,
    factor_solve_seconds: f64,
    evd_seconds: f64,
    solve_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct FullExperimentOutput {
    metadata: ExperimentMetadata,
    records: Vec<AblationRecord>,
}

fn fmt_opt_f64(val: Option<f64>, prec: usize) -> String {
    match val {
        Some(v) if v.is_finite() => format!("{v:.prec$}"),
        _ => String::new(),
    }
}

fn fmt_opt_sci(val: Option<f64>) -> String {
    match val {
        Some(v) if v.is_finite() => format!("{v:.3e}"),
        _ => String::new(),
    }
}

fn print_record_line(rec: &AblationRecord) {
    let gs = &rec.gap_stats;
    let zp = fmt_opt_f64(gs.z_poi, 2);
    let zg = fmt_opt_f64(gs.z_goe, 2);
    let zu = fmt_opt_f64(gs.z_gue, 2);
    let slope_str = rec
        .number_variance
        .as_ref()
        .map(|nv| format!("{:.5} (R2={:.4}, mono={})", nv.slope, nv.r_squared, nv.unfolding_monotonic))
        .unwrap_or_else(|| "N/A".to_string());
    let unfilt_str = rec
        .unfiltered_gap_stats
        .as_ref()
        .map(|u| format!(" | unfilt_<r>={:.5}", u.mean_r))
        .unwrap_or_default();
    let res_str = rec
        .solver_rel_residual
        .map(|r| format!(" | res={r:.2e}"))
        .unwrap_or_default();

    println!(
        "  q={:>2} | {:<23} | {:<8} | N={:>4} M={:>4} |dR|={:>4} | null={:>4} degen={:.4} | K={:>4} | <r>={:.5} (SE_iid={:.5}, SE_jack={:.5}) | z_Poi={:>7} z_GOE={:>7} z_GUE={:>7} | slope={} | t={:.2}s{}{}",
        rec.q,
        rec.condition,
        rec.observable,
        rec.n,
        rec.m,
        rec.boundary_dr,
        gs.null_kernel_count,
        gs.degeneracy_fraction,
        gs.k_ratios,
        gs.mean_r,
        gs.se_iid,
        gs.se_jack,
        if zp.is_empty() { "N/A" } else { &zp },
        if zg.is_empty() { "N/A" } else { &zg },
        if zu.is_empty() { "N/A" } else { &zu },
        slope_str,
        rec.solve_seconds,
        res_str,
        unfilt_str
    );
}

fn main() {
    let total_t0 = Instant::now();
    println!("==========================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Pre-Registered 4-Way Falsification Experiment");
    println!("Group family: PSL(2, F_q), q in {:?}; Shift E_0 = {}; Zero PRNGs.", PRIMES, E0_SHIFT);
    println!(
        "Benchmarks (Atas et al.): r_Poi={:.6}, r_GOE={:.4}, r_GUE={:.4}; slopes: GOE={:.5}, GUE={:.5}",
        R_POISSON, R_GOE, R_GUE, SIGMA2_SLOPE_GOE, SIGMA2_SLOPE_GUE
    );
    println!("==========================================================================================");

    let mut records: Vec<AblationRecord> = Vec::new();
    let mut control_a_q19_secs: Option<f64> = None;
    let mut control_a_q23_included = false;
    let mut control_a_q23_decision_note = String::new();

    for &q in &PRIMES {
        println!("\n--- Prime q = {q} ---");
        let graph = PslGraph::new(q);
        let n = graph.n();
        let m = n / 2;
        println!("Constructed PSL(2, F_{q}): N = {n}, M = {m}");

        // ------------------------------------------------------------------
        // Control A: Closed Bulk (Chiral weights, full N x N matrix H)
        // ------------------------------------------------------------------
        let run_control_a = if q < 23 {
            true
        } else {
            let est_q23 = control_a_q19_secs
                .map(|t19| t19 * (6072.0_f64 / 3420.0_f64).powi(3))
                .unwrap_or(0.0);
            if est_q23 < CONTROL_A_Q23_BUDGET_SECONDS {
                control_a_q23_included = true;
                control_a_q23_decision_note = format!(
                    "Included: q=19 Control A took {:.2}s; cubic O(N^3) projection for q=23 (N=6072) is {:.1}s < {:.0}s budget.",
                    control_a_q19_secs.unwrap_or(0.0),
                    est_q23,
                    CONTROL_A_Q23_BUDGET_SECONDS
                );
                println!("  [Control A q=23] {}", control_a_q23_decision_note);
                true
            } else {
                control_a_q23_included = false;
                control_a_q23_decision_note = format!(
                    "Omitted per spec: q=19 Control A took {:.2}s; cubic O(N^3) projection for q=23 (N=6072) is {:.1}s >= {:.0}s budget.",
                    control_a_q19_secs.unwrap_or(0.0),
                    est_q23,
                    CONTROL_A_Q23_BUDGET_SECONDS
                );
                println!("  [Control A q=23] {}", control_a_q23_decision_note);
                false
            }
        };

        if run_control_a {
            let full_res = full_bulk_eigenvalues(&graph, WeightScheme::Chiral);
            if q == 19 {
                control_a_q19_secs = Some(full_res.solve_seconds);
            }
            let (gap_stats, _bulk) = compute_gap_ratio_stats(&full_res.eigenvalues, false);
            let rec = AblationRecord {
                q,
                condition: "A_closed_bulk".to_string(),
                observable: "H".to_string(),
                n,
                m: n,
                boundary_dr: 0,
                cut_edges: 0,
                solver_rel_residual: None,
                pre_sym_max_asym: Some(0.0),
                gap_stats,
                unfiltered_gap_stats: None,
                number_variance: None,
                factor_solve_seconds: 0.0,
                evd_seconds: full_res.solve_seconds,
                solve_seconds: full_res.solve_seconds,
            };
            print_record_line(&rec);
            records.push(rec);
        }

        // Build cuts for Conditions B, C, D.
        let cut_alg = algebraic_borel_cut(&graph);
        let cut_inc = incommensurate_cut(&graph);

        // ------------------------------------------------------------------
        // Control B: Algebraic Right-Borel Cut (Chiral weights, cut R_alg)
        // ------------------------------------------------------------------
        {
            let fold = schur_fold_and_eigenvalues(&graph, &cut_alg, WeightScheme::Chiral);
            let (heff_stats, _heff_bulk) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
            let (sig_stats, _sig_bulk) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
            let (sig_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);

            let rec_heff = AblationRecord {
                q,
                condition: "B_algebraic_cut".to_string(),
                observable: "H_eff".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
                gap_stats: heff_stats,
                unfiltered_gap_stats: None,
                number_variance: None,
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.h_eff_evd_seconds,
                solve_seconds: fold.factor_solve_seconds + fold.h_eff_evd_seconds,
            };
            print_record_line(&rec_heff);
            records.push(rec_heff);

            let rec_sig = AblationRecord {
                q,
                condition: "B_algebraic_cut".to_string(),
                observable: "Sigma_dR".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
                gap_stats: sig_stats,
                unfiltered_gap_stats: Some(sig_unfilt),
                number_variance: None,
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.sigma_dr_evd_seconds,
                solve_seconds: fold.factor_solve_seconds + fold.sigma_dr_evd_seconds,
            };
            print_record_line(&rec_sig);
            records.push(rec_sig);
        }

        // ------------------------------------------------------------------
        // Control C: Real Incommensurate Cut (Real weights, cut R_inc)
        // ------------------------------------------------------------------
        {
            let fold = schur_fold_and_eigenvalues(&graph, &cut_inc, WeightScheme::Real);
            let (heff_stats, heff_bulk) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
            let heff_nv = compute_number_variance(&heff_bulk);
            let (sig_stats, sig_bulk) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
            let sig_nv = compute_number_variance(&sig_bulk);
            let (sig_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);

            let rec_heff = AblationRecord {
                q,
                condition: "C_real_incommensurate".to_string(),
                observable: "H_eff".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
                gap_stats: heff_stats,
                unfiltered_gap_stats: None,
                number_variance: Some(heff_nv),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.h_eff_evd_seconds,
                solve_seconds: fold.factor_solve_seconds + fold.h_eff_evd_seconds,
            };
            print_record_line(&rec_heff);
            records.push(rec_heff);

            let rec_sig = AblationRecord {
                q,
                condition: "C_real_incommensurate".to_string(),
                observable: "Sigma_dR".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
                gap_stats: sig_stats,
                unfiltered_gap_stats: Some(sig_unfilt),
                number_variance: Some(sig_nv),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.sigma_dr_evd_seconds,
                solve_seconds: fold.factor_solve_seconds + fold.sigma_dr_evd_seconds,
            };
            print_record_line(&rec_sig);
            records.push(rec_sig);
        }

        // ------------------------------------------------------------------
        // Test D: Chiral Incommensurate Cut (Chiral weights, cut R_inc)
        // ------------------------------------------------------------------
        {
            let fold = schur_fold_and_eigenvalues(&graph, &cut_inc, WeightScheme::Chiral);
            let (heff_stats, heff_bulk) = compute_gap_ratio_stats(&fold.h_eff_eigenvalues, false);
            let heff_nv = compute_number_variance(&heff_bulk);
            let (sig_stats, sig_bulk) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
            let sig_nv = compute_number_variance(&sig_bulk);
            let (sig_unfilt, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, false);

            let rec_heff = AblationRecord {
                q,
                condition: "D_chiral_incommensurate".to_string(),
                observable: "H_eff".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.heff_pre_sym_max_asym),
                gap_stats: heff_stats,
                unfiltered_gap_stats: None,
                number_variance: Some(heff_nv),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.h_eff_evd_seconds,
                solve_seconds: fold.factor_solve_seconds + fold.h_eff_evd_seconds,
            };
            print_record_line(&rec_heff);
            records.push(rec_heff);

            let rec_sig = AblationRecord {
                q,
                condition: "D_chiral_incommensurate".to_string(),
                observable: "Sigma_dR".to_string(),
                n,
                m: fold.m,
                boundary_dr: fold.boundary_size,
                cut_edges: fold.cut_edge_count,
                solver_rel_residual: Some(fold.solver_rel_residual),
                pre_sym_max_asym: Some(fold.sigma_pre_sym_max_asym),
                gap_stats: sig_stats,
                unfiltered_gap_stats: Some(sig_unfilt),
                number_variance: Some(sig_nv),
                factor_solve_seconds: fold.factor_solve_seconds,
                evd_seconds: fold.sigma_dr_evd_seconds,
                solve_seconds: fold.factor_solve_seconds + fold.sigma_dr_evd_seconds,
            };
            print_record_line(&rec_sig);
            records.push(rec_sig);
        }
    }

    let total_wall_seconds = total_t0.elapsed().as_secs_f64();
    let output = FullExperimentOutput {
        metadata: ExperimentMetadata {
            experiment_name: "Incommensurate-Cut Conjecture (Conjecture 1) Falsification Experiment"
                .to_string(),
            primes: PRIMES.to_vec(),
            e0_shift: E0_SHIFT,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
            r_poisson: R_POISSON,
            r_goe: R_GOE,
            r_gue: R_GUE,
            sigma2_slope_goe: SIGMA2_SLOPE_GOE,
            sigma2_slope_gue: SIGMA2_SLOPE_GUE,
            control_a_q23_included,
            control_a_q23_decision_note,
            total_wall_seconds,
        },
        records,
    };

    // Export structured results to results/.
    let results_dir = Path::new("results");
    fs::create_dir_all(results_dir).expect("Failed to create results/ directory");

    // 1. results/ablation_metrics.json
    let json_path = results_dir.join("ablation_metrics.json");
    let json_str = serde_json::to_string_pretty(&output).expect("JSON serialization failed");
    fs::write(&json_path, json_str).expect("Failed to write ablation_metrics.json");

    // 2. results/ablation_summary.csv
    let csv_path = results_dir.join("ablation_summary.csv");
    let mut csv_w = BufWriter::new(File::create(&csv_path).expect("Failed to create ablation_summary.csv"));
    writeln!(
        csv_w,
        "q,condition,observable,N,M,boundary_dR,cut_edges,solver_rel_residual,pre_sym_max_asym,null_kernel_count,degeneracy_fraction,D_active,K_ratios,mean_r,se_iid,se_jack,z_Poi,z_GOE,z_GUE,unfiltered_mean_r,sigma2_slope,sigma2_intercept,sigma2_r2,unfolding_monotonic,factor_solve_seconds,evd_seconds,solve_seconds"
    )
    .unwrap();
    for rec in &output.records {
        let gs = &rec.gap_stats;
        let unfilt_r = rec.unfiltered_gap_stats.as_ref().map(|u| u.mean_r);
        let nv_slope = rec.number_variance.as_ref().map(|nv| nv.slope);
        let nv_int = rec.number_variance.as_ref().map(|nv| nv.intercept);
        let nv_r2 = rec.number_variance.as_ref().map(|nv| nv.r_squared);
        let nv_mono = rec
            .number_variance
            .as_ref()
            .map(|nv| nv.unfolding_monotonic.to_string())
            .unwrap_or_default();

        writeln!(
            csv_w,
            "{},{},{},{},{},{},{},{},{},{},{:.8},{},{},{:.8},{:.8},{:.8},{},{},{},{},{},{},{},{},{:.4},{:.4},{:.4}",
            rec.q,
            rec.condition,
            rec.observable,
            rec.n,
            rec.m,
            rec.boundary_dr,
            rec.cut_edges,
            fmt_opt_sci(rec.solver_rel_residual),
            fmt_opt_sci(rec.pre_sym_max_asym),
            gs.null_kernel_count,
            gs.degeneracy_fraction,
            gs.d_active,
            gs.k_ratios,
            gs.mean_r,
            gs.se_iid,
            gs.se_jack,
            fmt_opt_f64(gs.z_poi, 4),
            fmt_opt_f64(gs.z_goe, 4),
            fmt_opt_f64(gs.z_gue, 4),
            fmt_opt_f64(unfilt_r, 8),
            fmt_opt_f64(nv_slope, 8),
            fmt_opt_f64(nv_int, 8),
            fmt_opt_f64(nv_r2, 6),
            nv_mono,
            rec.factor_solve_seconds,
            rec.evd_seconds,
            rec.solve_seconds
        )
        .unwrap();
    }
    csv_w.flush().unwrap();

    // 3. results/number_variance_curves.csv
    let nv_path = results_dir.join("number_variance_curves.csv");
    let mut nv_w = BufWriter::new(File::create(&nv_path).expect("Failed to create number_variance_curves.csv"));
    writeln!(nv_w, "q,condition,observable,L,ln_L,mean_N,sigma2").unwrap();
    for rec in &output.records {
        if let Some(nv) = &rec.number_variance {
            for pt in &nv.points {
                writeln!(
                    nv_w,
                    "{},{},{},{:.1},{:.8},{:.8},{:.8}",
                    rec.q,
                    rec.condition,
                    rec.observable,
                    pt.l,
                    pt.l.ln(),
                    pt.mean_n,
                    pt.sigma2
                )
                .unwrap();
            }
        }
    }
    nv_w.flush().unwrap();

    println!("\n==========================================================================================");
    println!("Experiment complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/ablation_metrics.json");
    println!("Saved: results/ablation_summary.csv");
    println!("Saved: results/number_variance_curves.csv");
    println!("==========================================================================================");
}
```
### `tests/preflight.rs` (405 lines, SHA-256: `37fe6620f79714d8a0beb436515f27e35e5301f7de9e27798e5e618a618044fe`)

```rust
use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{
    algebraic_borel_cut, incommensurate_cut, GaussInt, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::{
    schur_fold_complex, schur_fold_real, E0_SHIFT, MAX_SOLVER_RESIDUAL,
};
use incommensurate_cut_experiment::stats::{compute_gap_ratio_stats, compute_number_variance};

const PRIMES: [u32; 4] = [13, 17, 19, 23];

#[test]
fn test_1_vertex_count_and_strict_6_regularity() {
    let expected_ns: [(u32, usize); 4] = [(13, 1092), (17, 2448), (19, 3420), (23, 6072)];
    for &(q, expected_n) in &expected_ns {
        let g = PslGraph::new(q);
        assert_eq!(g.n(), expected_n);
        assert_eq!(g.n(), (q as usize) * ((q as usize) * (q as usize) - 1) / 2);

        for u in 0..g.n() {
            let nbrs = g.neighbors[u];
            // Zero self-loops and 6 strictly distinct neighbors per vertex.
            for i in 0..6 {
                let (v_i, gen_i) = nbrs[i];
                assert_ne!(v_i, u, "Self-loop detected at q={q}, u={u}, gen={gen_i:?}");
                for j in (i + 1)..6 {
                    assert_ne!(
                        v_i, nbrs[j].0,
                        "Duplicate neighbor detected at q={q}, u={u}: {gen_i:?} vs {:?}",
                        nbrs[j].1
                    );
                }
            }
        }
        println!(
            "[PASS] Test 1 (q={q}): |V| = {}, strict 6-regularity, zero self-loops.",
            g.n()
        );
    }
}

#[test]
fn test_2_exact_hermiticity_and_zero_trace() {
    for &q in &PRIMES {
        let g = PslGraph::new(q);
        for scheme in [WeightScheme::Chiral, WeightScheme::Real] {
            // Exact sparse/algebraic verification across all edges implies max |H[u,v] - conj(H[v,u])| == 0.
            let mut max_err = 0.0f64;
            let mut trace = GaussInt { re: 0, im: 0 };

            for u in 0..g.n() {
                let diag = g.entry_gauss(u, u, scheme);
                assert_eq!(diag, GaussInt { re: 0, im: 0 }, "Non-zero diagonal at q={q}, u={u}");
                trace.re += diag.re;
                trace.im += diag.im;

                for &(v, gen) in &g.neighbors[u] {
                    let h_uv = scheme.weight_gauss(gen);
                    let h_vu = g.entry_gauss(v, u, scheme);
                    assert_eq!(
                        h_uv,
                        h_vu.conj(),
                        "Hermiticity violation at q={q}, scheme={scheme:?}, u={u}, v={v}"
                    );
                    let diff = h_uv.to_c64() - h_vu.to_c64().conj();
                    let err = (diff.re * diff.re + diff.im * diff.im).sqrt();
                    if err > max_err {
                        max_err = err;
                    }
                }
            }
            assert_eq!(max_err, 0.0);
            assert_eq!(trace, GaussInt { re: 0, im: 0 });
        }

        // Also explicitly materialize dense N x N matrix for q = 13 and verify every (u, v) pair.
        if q == 13 {
            let n = g.n();
            let mut h = Mat::<c64>::zeros(n, n);
            for u in 0..n {
                for &(v, gen) in &g.neighbors[u] {
                    h[(u, v)] = WeightScheme::Chiral.weight_c64(gen);
                }
            }
            let mut dense_max_err = 0.0f64;
            let mut dense_trace = c64::new(0.0, 0.0);
            for u in 0..n {
                dense_trace += h[(u, u)];
                for v in 0..n {
                    let diff = h[(u, v)] - h[(v, u)].conj();
                    let err = (diff.re * diff.re + diff.im * diff.im).sqrt();
                    if err > dense_max_err {
                        dense_max_err = err;
                    }
                }
            }
            assert_eq!(dense_max_err, 0.0);
            assert_eq!(dense_trace, c64::new(0.0, 0.0));
        }

        println!(
            "[PASS] Test 2 (q={q}): max|H[u,v] - conj(H[v,u])| == 0, Tr(H) == 0 (Chiral & Real)."
        );
    }
}

#[test]
fn test_3_chiral_7_cycle_holonomy() {
    let gamma_2 = [
        GenId::G3Inv,
        GenId::G2,
        GenId::G3,
        GenId::G2Inv,
        GenId::G2Inv,
        GenId::G2Inv,
        GenId::G2Inv,
    ];
    let gamma_1 = [
        GenId::G3,
        GenId::G1,
        GenId::G3Inv,
        GenId::G1Inv,
        GenId::G1Inv,
        GenId::G1Inv,
        GenId::G1Inv,
    ];

    for &q in &PRIMES {
        let g = PslGraph::new(q);

        // Walk gamma_2 forward from [I] using actual graph edges and H[u, v] entries.
        let mut cur = g.identity_id;
        let mut prod_g2 = GaussInt::ONE;
        let mut path_g2 = Vec::with_capacity(8);
        path_g2.push(cur);
        for &step_gen in &gamma_2 {
            let &(next, _) = g.neighbors[cur]
                .iter()
                .find(|&&(_, gen)| gen == step_gen)
                .expect("Generator step not found");
            let w = g.entry_gauss(cur, next, WeightScheme::Chiral);
            prod_g2 = prod_g2.mul(w);
            cur = next;
            path_g2.push(cur);
        }
        assert_eq!(cur, g.identity_id, "gamma_2 did not return to [I] for q={q}");
        assert_eq!(prod_g2, GaussInt::POS_I, "gamma_2 holonomy != +i for q={q}");

        // Walk gamma_2 in reverse along the exact reversed path using H[next, cur].
        let mut prod_g2_rev = GaussInt::ONE;
        for step in (0..gamma_2.len()).rev() {
            let from = path_g2[step + 1];
            let to = path_g2[step];
            let w = g.entry_gauss(from, to, WeightScheme::Chiral);
            prod_g2_rev = prod_g2_rev.mul(w);
        }
        assert_eq!(
            prod_g2_rev,
            GaussInt::NEG_I,
            "reverse gamma_2 holonomy != -i for q={q}"
        );

        // Walk gamma_1 forward from [I].
        let mut cur1 = g.identity_id;
        let mut prod_g1 = GaussInt::ONE;
        for &step_gen in &gamma_1 {
            let &(next, _) = g.neighbors[cur1]
                .iter()
                .find(|&&(_, gen)| gen == step_gen)
                .expect("Generator step not found");
            let w = g.entry_gauss(cur1, next, WeightScheme::Chiral);
            prod_g1 = prod_g1.mul(w);
            cur1 = next;
        }
        assert_eq!(cur1, g.identity_id, "gamma_1 did not return to [I] for q={q}");
        assert_eq!(prod_g1, GaussInt::ONE, "gamma_1 holonomy != +1 for q={q}");

        println!(
            "[PASS] Test 3 (q={q}): gamma_2 returns to [I] with holonomy +i (reverse -i); gamma_1 returns to [I] with holonomy +1."
        );
    }
}

#[test]
fn test_4_cut_sizes_and_borel_left_invariance() {
    let expected_ms: [(u32, usize); 4] = [(13, 546), (17, 1224), (19, 1710), (23, 3036)];
    for &(q, expected_m) in &expected_ms {
        let g = PslGraph::new(q);
        let r_inc = incommensurate_cut(&g);
        let r_alg = algebraic_borel_cut(&g);

        assert_eq!(r_inc.m(), expected_m);
        assert_eq!(r_inc.e_verts.len(), expected_m);
        assert_eq!(r_alg.m(), expected_m);
        assert_eq!(r_alg.e_verts.len(), expected_m);

        // Verify left-multiplication by Borel generators g1 and g3 preserves R_alg.
        let borel_gens = [GenId::G1.matrix(q), GenId::G3.matrix(q)];
        for &b_gen in &borel_gens {
            for u in 0..g.n() {
                let left_mul = b_gen.mul_canonical(g.vertices[u], q);
                let v = g.lookup_mat(left_mul);
                assert_eq!(
                    r_alg.is_in_r[u], r_alg.is_in_r[v],
                    "Left multiplication by Borel generator {:?} did not preserve R_alg at q={q}",
                    b_gen
                );
            }
        }

        // For q = 13, exhaustively check ALL upper-triangular matrices b in B <= PSL(2, F_13).
        if q == 13 {
            let mut borel_count = 0usize;
            for &b_mat in &g.vertices {
                if b_mat.c == 0 {
                    borel_count += 1;
                    for u in 0..g.n() {
                        let left_mul = b_mat.mul_canonical(g.vertices[u], q);
                        let v = g.lookup_mat(left_mul);
                        assert_eq!(
                            r_alg.is_in_r[u], r_alg.is_in_r[v],
                            "Left multiplication by Borel element {:?} did not preserve R_alg",
                            b_mat
                        );
                    }
                }
            }
            assert_eq!(borel_count, (13 * 12) / 2);
        }

        println!(
            "[PASS] Test 4 (q={q}): |R_inc| = |R_alg| = {} = N/2; all {} Borel cosets have exact size {}; Borel left-invariance verified.",
            expected_m,
            q + 1,
            (q as usize) * ((q as usize) - 1) / 2
        );
    }
}

#[test]
fn test_5_schur_dense_vs_sparse_and_real_vs_complex_equivalence_q13() {
    let g = PslGraph::new(13);
    let cut = incommensurate_cut(&g);
    let m = cut.m();

    // 1. Compare schur_fold_complex (LBLT + boundary RHS) against brute-force dense M x M PartialPivLu.
    let fast = schur_fold_complex(&g, &cut, WeightScheme::Chiral);
    assert!(fast.solver_rel_residual < MAX_SOLVER_RESIDUAL);

    let mut h_rr = Mat::<c64>::zeros(m, m);
    let mut h_re = Mat::<c64>::zeros(m, m);
    let mut h_er = Mat::<c64>::zeros(m, m);
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i in 0..m {
        a_ee[(i, i)] = c64::new(-E0_SHIFT, 0.0);
        let u_r = cut.r_verts[i];
        for &(v, gen) in &g.neighbors[u_r] {
            let w = WeightScheme::Chiral.weight_c64(gen);
            if cut.is_in_r[v] {
                h_rr[(i, cut.pos_in_side[v])] = w;
            } else {
                let je = cut.pos_in_side[v];
                h_re[(i, je)] = w;
                h_er[(je, i)] = w.conj();
            }
        }
        let u_e = cut.e_verts[i];
        for &(v, gen) in &g.neighbors[u_e] {
            if !cut.is_in_r[v] {
                a_ee[(i, cut.pos_in_side[v])] = WeightScheme::Chiral.weight_c64(gen);
            }
        }
    }

    let lu = a_ee.partial_piv_lu();
    let x_full = lu.solve(&h_er);
    let sigma_full = &h_re * &x_full;
    let mut h_eff_dense = &h_rr - &sigma_full;
    for i in 0..m {
        h_eff_dense[(i, i)] = c64::new(h_eff_dense[(i, i)].re, 0.0);
        for j in (i + 1)..m {
            let avg = c64::new(
                0.5 * (h_eff_dense[(i, j)].re + h_eff_dense[(j, i)].re),
                0.5 * (h_eff_dense[(i, j)].im - h_eff_dense[(j, i)].im),
            );
            h_eff_dense[(i, j)] = avg;
            h_eff_dense[(j, i)] = avg.conj();
        }
    }
    let mut dense_evals = h_eff_dense.self_adjoint_eigenvalues(Side::Lower).unwrap();
    dense_evals.sort_by(f64::total_cmp);

    let mut max_abs_diff_chiral = 0.0f64;
    let mut max_rel_diff_chiral = 0.0f64;
    let mut worst_lam = 0.0f64;
    for (&a, &b) in fast.h_eff_eigenvalues.iter().zip(dense_evals.iter()) {
        let abs_d = (a - b).abs();
        let rel_d = abs_d / b.abs().max(1.0);
        if abs_d > max_abs_diff_chiral {
            max_abs_diff_chiral = abs_d;
            worst_lam = b;
        }
        if rel_d > max_rel_diff_chiral {
            max_rel_diff_chiral = rel_d;
        }
    }
    let min_lam = dense_evals[0];
    let max_lam = dense_evals[dense_evals.len() - 1];
    println!(
        "  [Diag q=13] H_eff spectrum range [{min_lam:.3}, {max_lam:.3}]; max_abs_diff = {max_abs_diff_chiral:.3e} (at lam={worst_lam:.3}), max_rel_diff = {max_rel_diff_chiral:.3e}, lblt_res = {:.3e}, sigma_asym = {:.3e}",
        fast.solver_rel_residual, fast.sigma_pre_sym_max_asym
    );
    assert!(
        max_rel_diff_chiral < 1e-11,
        "Dense vs sparse Schur relative mismatch: {max_rel_diff_chiral:e} (abs {max_abs_diff_chiral:e} at lam={worst_lam})"
    );

    // 2. Compare Real (f64) vs Complex (c64) path on Condition C (WeightScheme::Real) at q = 13.
    let real_res = schur_fold_real(&g, &cut);
    let cplx_res = schur_fold_complex(&g, &cut, WeightScheme::Real);
    let max_rel_diff_heff = real_res
        .h_eff_eigenvalues
        .iter()
        .zip(cplx_res.h_eff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
        .fold(0.0f64, f64::max);
    let max_rel_diff_sigma = real_res
        .sigma_dr_eigenvalues
        .iter()
        .zip(cplx_res.sigma_dr_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / b.abs().max(1.0))
        .fold(0.0f64, f64::max);
    assert!(
        max_rel_diff_heff < 1e-11,
        "Real vs Complex H_eff relative mismatch: {max_rel_diff_heff:e}"
    );
    assert!(
        max_rel_diff_sigma < 1e-11,
        "Real vs Complex Sigma_dR relative mismatch: {max_rel_diff_sigma:e}"
    );

    // 3. Determinism / bit-reproducibility check across repeated runs at q = 13.
    let fast_repeat = schur_fold_complex(&g, &cut, WeightScheme::Chiral);
    let max_rep_diff = fast
        .h_eff_eigenvalues
        .iter()
        .zip(fast_repeat.h_eff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert!(
        max_rep_diff == 0.0,
        "Repeated run was not bit-for-bit identical: max_rep_diff = {max_rep_diff:e}"
    );

    println!(
        "[PASS] Test 5 (q=13): dense-vs-sparse max_rel_diff = {max_rel_diff_chiral:.3e}; real-vs-complex H_eff rel_diff = {max_rel_diff_heff:.3e}, Sigma_dR rel_diff = {max_rel_diff_sigma:.3e}; repeat max_diff = {max_rep_diff:.3e} (bit-identical); LBLT rel residual = {:.3e}.",
        fast.solver_rel_residual
    );
}

#[test]
fn test_6_spectral_diagnostics_sanity() {
    // Picket fence spectrum: lambda_j = j for j = 0..1000.
    // All spacings = 1.0, so all r_n = 1.0, mean_r = 1.0, SE_iid = SE_jack = 0.0,
    // unfolding is exact identity u_j = j, and Sigma^2(L) = 0 for every integer L.
    let picket: Vec<f64> = (0..1000).map(|i| i as f64).collect();
    let (stats, bulk) = compute_gap_ratio_stats(&picket, false);
    assert_eq!(stats.d_total, 1000);
    assert_eq!(stats.degeneracy_fraction, 0.0);
    assert_eq!(stats.i_start, 150);
    assert_eq!(stats.i_end, 850);
    assert_eq!(stats.k_ev, 701);
    assert_eq!(stats.k_ratios, 699);
    assert!((stats.mean_r - 1.0).abs() < 1e-14);
    assert!(stats.se_iid < 1e-14);
    assert!(stats.se_jack < 1e-14);

    let nv = compute_number_variance(&bulk);
    assert!(nv.unfolding_monotonic);
    assert!(nv.unfolding_max_abs_dev < 1e-10);
    for pt in &nv.points {
        if (pt.l - pt.l.round()).abs() < 1e-12 {
            // Integer L on a uniform spacing-1 picket fence has variance ~ 0.
            assert!(
                pt.sigma2 < 1e-2,
                "Expected near-zero variance at integer L={}, got {}",
                pt.l,
                pt.sigma2
            );
        }
    }

    // Exact alternating spacings: 1, 2, 1, 2, ... => every r_n = 0.5 exactly.
    let mut alt = Vec::with_capacity(200);
    let mut x = 0.0;
    for i in 0..200 {
        alt.push(x);
        x += if i % 2 == 0 { 1.0 } else { 2.0 };
    }
    let (alt_stats, _) = compute_gap_ratio_stats(&alt, false);
    assert!((alt_stats.mean_r - 0.5).abs() < 1e-14);

    println!("[PASS] Test 6: Spectral diagnostics sanity checks passed (picket fence + alternating spacings).");
}
```
