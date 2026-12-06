# REVIEW PACKET — Round 3 Pre-Registered Falsification Experiment (Conjecture 1: Eigenvector & Born-Weight Half)

**Scope:** Round 3 extends the frozen Round 1 + Round 2 workspace without modifying a single prior file (all 13 Round 1 files and all 11 Round 2 files verified bit-for-bit unchanged via SHA-256). It tests the **eigenvector / Born-weight / Porter-Thomas half** of Conjecture 1 across 20 Schur folds (40 full Hermitian EVDs + 20 eigensolver-free bath evaluations) on `PSL(2, F_q)` ($q \in \{13, 17, 19, 23\}$: `B_alg`, `C_real_inc`, `D_chiral_inc`, plus $q=23$ composite-key `C_comp_key`, `D_comp_key`) and the 100% prime-free composite-ring ladder `PSL(2, Z/mZ)` ($m \in \{16, 20, 24\}$: `C_comp_ring`, `D_comp_ring`).

**Numerical Verification:** Pure Rust (`rustc 1.97.1`, `faer 0.24.4`, zero PRNG crates in `Cargo.lock`, bit-identical repeatability `0.000e0` on $q=13$ and $m=16$). Across all 20 folds and 40 full EVDs: max linear-solver residual = `8.059e-14` (`< 1e-12`), max EVD reconstruction residual = `2.318e-14` (`< 1e-11`), max EVD orthonormality error = `2.843e-13` (`< 1e-11`). Total sweep wall time: `164.73s`.

---

## Section 1 — Honest Verdict Summary

### Bottom-Line Verdict: **NUANCED PARTIAL CONFIRMATION WITH SHARP EMPIRICAL BOUNDARIES — Strong Complex GUE vs. Real GOE Symmetry-Class Separation (Exact `3/2` Moment Ratio, Tiny `KS_GUE = 0.0072` on `H_eff`, `Q_T -> 2/D`), Alongside a Persistent Scale-Invariant Classical Cut-Degree Excess on `Sigma_dR` (`+20%` Track 1 / `+39%` Track 2) and Clean Falsification of Naive Haar Statistics on Eigensolver-Free Bath Columns (`E5`)**


#### (a) Primary Boundary Channel (`Sigma_dR` Active Eigenstates = Unitary Scattering Matrix `S_dR` Eigenstates)
- **Decisive GUE vs. GOE Symmetry-Class Separation (Confirmed):** At $q = 23$, chiral `D_chiral_inc` gives $\langle Q_T \rangle = \mathbf{0.00086}$ (vs. exact Haar-GUE prediction `0.00069` and real `C_real_inc` `1.00000`), nodal fraction $f_{\mathrm{nodal}} = \mathbf{0.0610}$ (vs. GUE `0.0488` and real `C_real_inc` `0.1903`), and $KS_{\mathrm{GUE}} = \mathbf{0.0367}$ vs. $KS_{\mathrm{GOE}} = 0.1369$ (while `C_real_inc` flips cleanly to $KS_{\mathrm{GOE}} = 0.0226$ vs. $KS_{\mathrm{GUE}} = 0.1848$).
- **Persistent, Scale-Invariant Excess Above Exact Pure-Haar `2.0000` (Honest Non-Convergence Finding):** Across $q = 13 \to 17 \to 19 \to 23$, `D_chiral_inc` `Sigma_dR` stays flat at $\langle \tilde{I}_2 \rangle = 2.4126 \to 2.4435 \to 2.3792 \to \mathbf{2.4154 \pm 0.1496}$ ($+2.8\sigma$ above `2.0000`), $\langle \tilde{I}_3 \rangle = \mathbf{12.871 \pm 3.923}$ (vs. `6.000`), and $\langle \Delta\tilde{S} \rangle = \mathbf{0.5094 \pm 0.0260}$ (vs. `0.4228`). Crucially, real `C_real_inc` exhibits the **exact same multiplicative excess** above GOE `3.0000`: $\langle \tilde{I}_2 \rangle = 3.5998 \to 3.6724 \to 3.5852 \to \mathbf{3.5790 \pm 0.2146}$, so the ratio $\langle \tilde{I}_2(C)\rangle / \langle \tilde{I}_2(D)\rangle = \mathbf{1.4818}$ across $q = 13..23$ (`1.482–1.507`) hits the **exact universal real-vs-complex Gaussian ratio `3/2 = 1.5000`**.
- **Physical Mechanism of the `~1.20×` (Track 1) / `~1.40×` (Track 2) Excess:** Boundary vertices $u \in \partial R$ carry heterogeneous integer cut-degrees $d_{\mathrm{cut}}(u) \in \{1, \dots, 6\}$ (row norms $\sqrt{d_{\mathrm{cut}}(u)}$ of $H_{RE}$). While the subspace projector diagonal $p_u = \sum_{k \in \mathrm{act}} |\psi_{k,u}|^2$ removes energy-averaged null-kernel depletion, eigenstates at a fixed energy $\lambda_k$ of $\Sigma_{\partial R}$ have an *energy-resolved* local density of states $\rho_u(\lambda_k)$ that varies with $d_{\mathrm{cut}}(u)$. Locally Gaussian amplitudes modulated by a classical $O(1)$ vertex-degree envelope multiply *both* GOE (`3.0`) and GUE (`2.0`) participation moments by the same $N$-independent factor $1 + \mathrm{Var}(\rho_u(\lambda_k))/\overline{\rho}^2 \approx 1.20$ (Track 1) or $\approx 1.40$ (Track 2). Thus `Sigma_dR` eigenstates are **locally complex-Gaussian (GUE class) modulated by deterministic cut-degree geometry**, rather than exact vertex-basis Haar vectors.
- **Important Control B (`B_alg`, Borel Cut) Finding:** Although `B_alg` completely fails eigenvalue repulsion (87% exact degeneracies in Round 1), its EVD eigenbasis does *not* localize in vertex space (`q = 23` `H_eff`: $\langle \tilde{I}_2\rangle = 2.0194 \pm 0.0199$, $KS_{\mathrm{GUE}} = 0.0019$; `Sigma_dR`: $\langle \tilde{I}_2\rangle = 2.4202 \pm 0.1064$). Why? The Borel subgroup $B$ is non-abelian with large irreps delocalized across all cosets, and dense Hermitian EVD rotates arbitrarily inside each degenerate subspace. Consequently, eigenvector delocalization alone is **insufficient** to certify quantum chaos without the Round 1–2 eigenvalue ablation (`<r>`, `W_theta`).


#### (b) Secondary Volume Observable (`H_eff` Bulk Eigenstates: Full 70% Bulk & In-Band `|lambda| <= 2*sqrt(5)`)
- Because every interior vertex $u \in R$ has **constant total degree 6** ($d_{RR}(u) + d_{\mathrm{cut}}(u) = 6$), `H_eff` suppresses vertex-degree inhomogeneity sharply relative to `Sigma_dR`, coming remarkably close to exact GUE/GOE Porter-Thomas:
  - **$q = 23$ Test D (`D_chiral_inc`):** $\langle \tilde{I}_2 \rangle = \mathbf{2.0667 \pm 0.0281}$ (in-band `|lambda| <= 2*sqrt(5)` identical at `2.0667`, since 100% of the 70% bulk lies inside `[-4.472, 4.472]`), $\langle \tilde{I}_3 \rangle = \mathbf{6.645 \pm 0.278}$, $\langle \Delta\tilde{S} \rangle = \mathbf{0.4388 \pm 0.0067}$ (exact GUE `0.4226`), $f_{\mathrm{nodal}} = \mathbf{0.0504}$ (GUE `0.0488`), $f_{\mathrm{tail}} = \mathbf{0.0204}$ (GUE `0.0183`), **$KS_{\mathrm{GUE}} = 0.0072$ vs. $KS_{\mathrm{GOE}} = 0.1592$** (**22× closer to GUE**), $\langle Q_T \rangle = 0.00134$ (pred `0.00066`).
  - **$q = 23$ Control C (`C_real_inc`):** $\langle \tilde{I}_2 \rangle = \mathbf{3.1194 \pm 0.0512}$, $\langle \tilde{I}_3 \rangle = 16.969 \pm 0.870$, $\langle \Delta\tilde{S} \rangle = 0.7486 \pm 0.0081$ (GOE `0.7295`), **$KS_{\mathrm{GOE}} = 0.0053$ vs. $KS_{\mathrm{GUE}} = 0.1684$**, $\langle Q_T \rangle = 1.00000$. Ratio $\tilde{I}_2(C)/\tilde{I}_2(D) = \mathbf{1.5093}$.
- **Honest Finite-Excess Caveat:** Even on `H_eff`, a small `~3.3%` excess above `2.000` (Track 1: `2.061 -> 2.086 -> 2.065 -> 2.067 ± 0.028`, `+2.4 sigma` at $q=23$) and `~7.8%` excess in Track 2 (`2.171 -> 2.155 -> 2.157 ± 0.064`) persists across the ladder without decaying to zero, again tracking the same fractional excess seen in real Control C (`3.119` in Track 1, `3.301` in Track 2).


#### (c) Metric E5 — Eigensolver-Free Exterior Bath Propagator Columns (`X = (H_EE - 0.5 I)^{-1} H_ER`): **CLEAN FALSIFICATION OF NAIVE HAAR / PORTER-THOMAS**
- On all incommensurate cuts (`R_inc` and `R_comp`), `bath_i2_mean` **falsifies** naive Porter-Thomas (`2.0` / `3.0`) and diverges linearly with $M$: on `PSL(2, F_q)` Test D, `bath_i2_mean` climbs $6.63 \to 13.43 \to 14.33 \to \mathbf{28.92 \pm 6.37}$ (Control C: `30.43 ± 6.37`); on Track 2 Test D, it climbs $26.92 \to 41.74 \to \mathbf{39.88 \pm 6.60}$ (Control C: `47.38`).
- **Two-Part Exact Diagnostic Mechanism (verified at $q = 13$):**
  1. **Isolated 0-degree exterior islands (`IPR = M` spikes):** On a 50/50 incommensurate cut of a 6-regular graph, $\sim M / 2^6 = M / 64$ exterior vertices have zero exterior neighbors ($H_{EE}$ row $= 0$). Whenever a cut-degree-1 boundary vertex $u \in \partial R$ couples solely to an isolated island $v \in E$, its propagator column is an exact single-vertex delta vector $X[:, u] = -2 w e_v$ with $\mathrm{IPR} = M$ (verified: `max = 546.00 = M` at $q = 13$, pushing the mean to `6.63` while the median is `2.445`). In contrast, `B_alg` has no isolated exterior vertices inside its connected Borel cosets and stays at `bath_i2_mean = 2.074 ± 0.030` at $q = 23$.
  2. **Single-pole bulk resolvent dominance:** Even for generic non-island columns, because $E_0 = 0.5$ sits inside the continuous bulk spectrum of $H_{EE}$, the single closest exterior eigenmode (`dist = 1.18e-3` at $q = 13$) captures `95.3%` (median) of every column's squared norm, so columns of $X$ are strongly correlated shadows of one resonant exterior eigenmode rather than independent Haar draws.
- Even so, time-reversal breaking remains clearly visible in `bath_q_t_mean` (`0.00921` D vs. `1.00000` C at $q = 23$) and `bath_f_nodal` (`0.0865` D vs. `0.2152` C).


#### (d) Zero-Prime Controls (`(4, 6, 8, 9)` Cut-Key at $q = 23$ & Composite Rings `PSL(2, Z/mZ)`)
- **Composite Cut-Key `(4, 6, 8, 9)` at $q = 23$:** Statistically indistinguishable from Round 1's `(2, 3, 5, 7)` key on every metric (`D_comp_key` `H_eff`: $\langle \tilde{I}_2 \rangle = 2.0645 \pm 0.0273$, $KS_{\mathrm{GUE}} = 0.0071$; `Sigma_dR`: $\langle \tilde{I}_2 \rangle = 2.4238 \pm 0.1433$, $KS_{\mathrm{GUE}} = 0.0382$, $\langle Q_T \rangle = 0.00085$; ratio $C/D = 1.4940$).
- **100% Prime-Free Composite Ring Ladder ($m \in \{16, 20, 24\}$):** Even on the local power-of-two ring $m = 16 = 2^4$ (zero odd primes anywhere), `D_comp_ring` cleanly separates from real `C_comp_ring` on both `H_eff` ($\langle \tilde{I}_2 \rangle = 2.1705$ vs. `3.2839`, $KS_{\mathrm{GUE}} = 0.0197$ vs. $KS_{\mathrm{GOE}} = 0.1509$, $\langle Q_T \rangle = 0.00493$) and `Sigma_dR` ($\langle Q_T \rangle = 0.00393$ vs. pred `0.00279`), scaling consistently to $m = 24$ (`H_eff`: $I_2 = 2.1571$, $KS_{\mathrm{GUE}} = 0.0173$, $Q_T = 0.00229$; `Sigma_dR`: $I_2(C)/I_2(D) = 1.5540$, $Q_T = 0.00135$ vs. pred `0.00092`). The slightly larger classical profile excess on Track 2 (`~1.08×` on `H_eff`, `~1.39×` on `Sigma_dR`) reflects the shorter cycles (3-cycles) and higher cut-degree variance of the Arnold-cat generators on $\mathbb{Z}/m\mathbb{Z}$.

---

## Section 2 — Complete Numerical Tables

### Table 2A — Primary Boundary Channel `Sigma_dR` Eigenvector & Porter-Thomas Diagnostics

*Asymptotic Haar benchmarks: GUE ($\tilde{I}_2 = 2.0000$, $\tilde{I}_3 = 6.000$, $\Delta\tilde{S} \approx 0.4228$, $f_{\mathrm{nodal}} \approx 0.0488$, $f_{\mathrm{tail}} \approx 0.0183$, $Q_T = 2\,\mathrm{Tr}(P_A P_A^*)/(D(D+1))$); GOE ($\tilde{I}_2 \approx 3.0000$, $\tilde{I}_3 \approx 15.000$, $\Delta\tilde{S} \approx 0.7296$, $f_{\mathrm{nodal}} \approx 0.1769$, $f_{\mathrm{tail}} \approx 0.0455$, $Q_T = 1.00000$). Full 40-bin empirical PDFs for $q=23$ and $m=24$ are saved in `results/round3_pt_histograms.csv`.*

| Group | Cond | B | D_act | min_p_u | `<ipr_raw>` (GUE / GOE) | `<i2_tilde> ± SE` | `<i3_tilde> ± SE` | `<dS_tilde> ± SE` | `f_nodal` | `f_tail` | `ks_gue` | `ks_goe` | `<Q_T>` (pred_GUE) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `PSL(2,F_13)` | `B_alg` | 468 | 390 | 0.500 | 2.2128 (2.154 / 3.223) | 2.0541 ± 0.0820 | 6.480 ± 0.612 | 0.4370 ± 0.0254 | 0.0565 | 0.0210 | 0.0140 | 0.1519 | 0.02256 (0.00512) |
| `PSL(2,F_13)` | `C_real_inc` | 523 | 507 | 0.499 | 3.6212 (2.012 / 3.012) | 3.5998 ± 0.1703 | 25.902 ± 3.365 | 0.8219 ± 0.0270 | 0.1930 | 0.0496 | 0.1880 | 0.0272 | 1.00000 (0.00394) |
| `PSL(2,F_13)` | `D_chiral_inc` | 523 | 506 | 0.499 | 2.4272 (2.012 / 3.012) | 2.4126 ± 0.1359 | 11.082 ± 2.129 | 0.5153 ± 0.0284 | 0.0640 | 0.0283 | 0.0398 | 0.1331 | 0.00436 (0.00384) |
| `PSL(2,F_17)` | `B_alg` | 1224 | 1224 | 1.000 | 2.2653 (1.998 / 2.995) | 2.2672 ± 0.0669 | 8.656 ± 0.698 | 0.4898 ± 0.0176 | 0.0621 | 0.0258 | 0.0302 | 0.1380 | 0.00858 (0.00163) |
| `PSL(2,F_17)` | `C_real_inc` | 1176 | 1093 | 0.333 | 3.7604 (2.048 / 3.069) | 3.6724 ± 0.2130 | 29.570 ± 6.046 | 0.8266 ± 0.0267 | 0.1919 | 0.0500 | 0.1882 | 0.0269 | 1.00000 (0.00183) |
| `PSL(2,F_17)` | `D_chiral_inc` | 1176 | 1092 | 0.333 | 2.5028 (2.048 / 3.070) | 2.4435 ± 0.1545 | 12.362 ± 3.103 | 0.5158 ± 0.0272 | 0.0610 | 0.0283 | 0.0405 | 0.1347 | 0.00226 (0.00171) |
| `PSL(2,F_19)` | `B_alg` | 1710 | 1368 | 0.447 | 2.7581 (2.188 / 3.279) | 2.5216 ± 0.2345 | 12.250 ± 2.832 | 0.5433 ± 0.0566 | 0.0717 | 0.0269 | 0.0531 | 0.1207 | 0.00086 (0.00117) |
| `PSL(2,F_19)` | `C_real_inc` | 1638 | 1567 | 0.333 | 3.6286 (2.024 / 3.034) | 3.5852 ± 0.1775 | 27.693 ± 5.159 | 0.8150 ± 0.0232 | 0.1902 | 0.0493 | 0.1854 | 0.0235 | 1.00000 (0.00128) |
| `PSL(2,F_19)` | `D_chiral_inc` | 1638 | 1567 | 0.333 | 2.4080 (2.024 / 3.034) | 2.3792 ± 0.1280 | 11.389 ± 2.599 | 0.5040 ± 0.0236 | 0.0600 | 0.0272 | 0.0347 | 0.1384 | 0.00150 (0.00123) |
| `PSL(2,F_23)` | `B_alg` | 3036 | 3036 | 1.000 | 2.4195 (1.999 / 2.998) | 2.4202 ± 0.1064 | 10.881 ± 1.484 | 0.5234 ± 0.0257 | 0.0723 | 0.0281 | 0.0418 | 0.1272 | 0.00031 (0.00066) |
| `PSL(2,F_23)` | `C_real_inc` | 2937 | 2775 | 0.304 | 3.6482 (2.039 / 3.057) | 3.5790 ± 0.2146 | 29.026 ± 7.395 | 0.8120 ± 0.0262 | 0.1903 | 0.0490 | 0.1848 | 0.0226 | 1.00000 (0.00072) |
| `PSL(2,F_23)` | `D_chiral_inc` | 2937 | 2775 | 0.304 | 2.4621 (2.039 / 3.057) | 2.4154 ± 0.1496 | 12.871 ± 3.923 | 0.5094 ± 0.0260 | 0.0610 | 0.0275 | 0.0367 | 0.1369 | 0.00086 (0.00069) |
| `PSL(2,F_23)` | `C_comp_key` | 2891 | 2710 | 0.287 | 3.6986 (2.043 / 3.063) | 3.6213 ± 0.2269 | 30.624 ± 8.445 | 0.8168 ± 0.0267 | 0.1906 | 0.0491 | 0.1859 | 0.0237 | 1.00000 (0.00074) |
| `PSL(2,F_23)` | `D_comp_key` | 2891 | 2711 | 0.287 | 2.4754 (2.043 / 3.063) | 2.4238 ± 0.1433 | 11.992 ± 2.847 | 0.5133 ± 0.0265 | 0.0616 | 0.0279 | 0.0382 | 0.1358 | 0.00085 (0.00070) |
| `PSL(2,Z/16Z)` | `C_comp_ring` | 740 | 652 | 0.277 | 4.5843 (2.070 / 3.100) | 4.4293 ± 0.2548 | 48.213 ± 7.420 | 0.9291 ± 0.0318 | 0.2084 | 0.0524 | 0.2156 | 0.0559 | 1.00000 (0.00306) |
| `PSL(2,Z/16Z)` | `D_comp_ring` | 740 | 652 | 0.290 | 2.9088 (2.069 / 3.099) | 2.8116 ± 0.1574 | 17.168 ± 3.136 | 0.5966 ± 0.0294 | 0.0713 | 0.0349 | 0.0768 | 0.1144 | 0.00393 (0.00279) |
| `PSL(2,Z/20Z)` | `C_comp_ring` | 1392 | 1233 | 0.279 | 4.4941 (2.066 / 3.097) | 4.3499 ± 0.2780 | 49.229 ± 11.745 | 0.9176 ± 0.0314 | 0.2071 | 0.0525 | 0.2127 | 0.0518 | 1.00000 (0.00162) |
| `PSL(2,Z/20Z)` | `D_comp_ring` | 1392 | 1234 | 0.279 | 2.8598 (2.065 / 3.095) | 2.7694 ± 0.1335 | 16.069 ± 2.140 | 0.5901 ± 0.0266 | 0.0716 | 0.0348 | 0.0730 | 0.1148 | 0.00199 (0.00147) |
| `PSL(2,Z/24Z)` | `C_comp_ring` | 2234 | 1992 | 0.297 | 4.4433 (2.062 / 3.091) | 4.3107 ± 0.2509 | 45.032 ± 7.553 | 0.9147 ± 0.0312 | 0.2061 | 0.0522 | 0.2112 | 0.0510 | 1.00000 (0.00100) |
| `PSL(2,Z/24Z)` | `D_comp_ring` | 2234 | 1992 | 0.307 | 2.8586 (2.061 / 3.090) | 2.7740 ± 0.1512 | 16.611 ± 2.870 | 0.5889 ± 0.0283 | 0.0713 | 0.0349 | 0.0720 | 0.1151 | 0.00135 (0.00092) |


### Table 2B — Secondary Effective Cut Hamiltonian `H_eff` Eigenvector Diagnostics

*For `H_eff`, $D_{\mathrm{act}} = B = M$ (no near-zero filtering), so `min_p_u = 1.000` and `<i2_tilde>_inband` restricts the 70% bulk to $|\lambda_k| \le 2\sqrt{5} = 4.4721$. Exact GUE $Q_T = 2/(M+1)$ ranges from `0.00366` ($q=13$) to `0.00066` ($q=23$).*

| Group | Cond | M | `<i2_tilde> ± SE` | `<i2_tilde>_inband` | `<i3_tilde> ± SE` | `<dS_tilde> ± SE` | `f_nodal` | `ks_gue` | `ks_goe` | `<Q_T>` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `PSL(2,F_13)` | `B_alg` | 546 | 1.9970 ± 0.0454 | 1.9970 | 6.063 ± 0.389 | 0.4198 ± 0.0124 | 0.0506 | 0.0055 | 0.1664 | 0.02651 |
| `PSL(2,F_13)` | `C_real_inc` | 546 | 3.0868 ± 0.0566 | 3.0863 | 16.358 ± 0.835 | 0.7425 ± 0.0099 | 0.1781 | 0.1667 | 0.0049 | 1.00000 |
| `PSL(2,F_13)` | `D_chiral_inc` | 546 | 2.0614 ± 0.0367 | 2.0619 | 6.587 ± 0.341 | 0.4368 ± 0.0090 | 0.0499 | 0.0077 | 0.1600 | 0.00743 |
| `PSL(2,F_17)` | `B_alg` | 1224 | 2.0144 ± 0.0263 | 2.0144 | 6.195 ± 0.249 | 0.4263 ± 0.0068 | 0.0503 | 0.0037 | 0.1616 | 0.01233 |
| `PSL(2,F_17)` | `C_real_inc` | 1224 | 3.2332 ± 0.0712 | 3.2333 | 18.893 ± 1.238 | 0.7680 ± 0.0111 | 0.1845 | 0.1746 | 0.0111 | 1.00000 |
| `PSL(2,F_17)` | `D_chiral_inc` | 1224 | 2.0861 ± 0.0384 | 2.0861 | 6.851 ± 0.386 | 0.4431 ± 0.0091 | 0.0509 | 0.0097 | 0.1582 | 0.00565 |
| `PSL(2,F_19)` | `B_alg` | 1710 | 1.9989 ± 0.0131 | 1.9989 | 6.072 ± 0.147 | 0.4211 ± 0.0028 | 0.0488 | 0.0018 | 0.1646 | 0.00096 |
| `PSL(2,F_19)` | `C_real_inc` | 1710 | 3.1226 ± 0.0584 | 3.1226 | 17.110 ± 1.005 | 0.7485 ± 0.0091 | 0.1792 | 0.1683 | 0.0055 | 1.00000 |
| `PSL(2,F_19)` | `D_chiral_inc` | 1710 | 2.0652 ± 0.0290 | 2.0652 | 6.639 ± 0.283 | 0.4379 ± 0.0069 | 0.0500 | 0.0073 | 0.1600 | 0.00233 |
| `PSL(2,F_23)` | `B_alg` | 3036 | 2.0194 ± 0.0199 | 2.0194 | 6.274 ± 0.221 | 0.4265 ± 0.0043 | 0.0498 | 0.0019 | 0.1628 | 0.00034 |
| `PSL(2,F_23)` | `C_real_inc` | 3036 | 3.1194 ± 0.0512 | 3.1194 | 16.969 ± 0.870 | 0.7486 ± 0.0081 | 0.1798 | 0.1684 | 0.0053 | 1.00000 |
| `PSL(2,F_23)` | `D_chiral_inc` | 3036 | 2.0667 ± 0.0281 | 2.0667 | 6.645 ± 0.278 | 0.4388 ± 0.0067 | 0.0504 | 0.0072 | 0.1592 | 0.00134 |
| `PSL(2,F_23)` | `C_comp_key` | 3036 | 3.1197 ± 0.0494 | 3.1197 | 16.936 ± 0.816 | 0.7489 ± 0.0079 | 0.1798 | 0.1687 | 0.0054 | 1.00000 |
| `PSL(2,F_23)` | `D_comp_key` | 3036 | 2.0645 ± 0.0273 | 2.0645 | 6.617 ± 0.265 | 0.4383 ± 0.0066 | 0.0503 | 0.0071 | 0.1595 | 0.00136 |
| `PSL(2,Z/16Z)` | `C_comp_ring` | 768 | 3.2839 ± 0.1279 | 3.2839 | 19.849 ± 2.285 | 0.7750 ± 0.0200 | 0.1841 | 0.1758 | 0.0135 | 1.00000 |
| `PSL(2,Z/16Z)` | `D_comp_ring` | 768 | 2.1705 ± 0.0634 | 2.1705 | 7.686 ± 0.638 | 0.4641 ± 0.0156 | 0.0540 | 0.0197 | 0.1509 | 0.00493 |
| `PSL(2,Z/20Z)` | `C_comp_ring` | 1440 | 3.2877 ± 0.1264 | 3.2877 | 20.102 ± 2.338 | 0.7741 ± 0.0193 | 0.1834 | 0.1745 | 0.0125 | 1.00000 |
| `PSL(2,Z/20Z)` | `D_comp_ring` | 1440 | 2.1546 ± 0.0646 | 2.1546 | 7.581 ± 0.701 | 0.4599 ± 0.0153 | 0.0531 | 0.0172 | 0.1518 | 0.00474 |
| `PSL(2,Z/24Z)` | `C_comp_ring` | 2304 | 3.3010 ± 0.1169 | 3.3010 | 20.235 ± 2.163 | 0.7771 ± 0.0181 | 0.1834 | 0.1755 | 0.0137 | 1.00000 |
| `PSL(2,Z/24Z)` | `D_comp_ring` | 2304 | 2.1571 ± 0.0635 | 2.1571 | 7.605 ± 0.689 | 0.4604 ± 0.0150 | 0.0529 | 0.0173 | 0.1522 | 0.00229 |


### Table 2C — Metric E5: Eigensolver-Free Exterior Bath Propagator Columns (`X = (H_EE - 0.5 I)^{-1} H_ER`)

*Benchmarks if columns were independent Haar draws: `bath_i2` $\approx 2.000$ (GUE) vs. $3.000$ (GOE); `bath_f_nodal` $\approx 0.0488$ (GUE) vs. $0.1769$ (GOE); `bath_q_t` $= 2/(M+1)$ (GUE) vs. $1.00000$ (GOE).*

| Group | Cond | M | \|dR\| | `bath_i2_mean ± SE_jack` | `bath_f_nodal` | `bath_q_t_mean` | `solver_residual` |
|---|---|---:|---:|---:|---:|---:|---:|
| `PSL(2,F_13)` | `B_alg` | 546 | 468 | 1.9471 ± 0.0141 | 0.0580 | 0.00025 | `6.89e-14` |
| `PSL(2,F_13)` | `C_real_inc` | 546 | 523 | 8.2791 ± 1.6882 | 0.2169 | 1.00000 | `6.46e-15` |
| `PSL(2,F_13)` | `D_chiral_inc` | 546 | 523 | 6.6283 ± 1.6955 | 0.0820 | 0.01183 | `5.47e-15` |
| `PSL(2,F_17)` | `B_alg` | 1224 | 1224 | 3.2777 ± 0.2715 | 0.2200 | 0.01447 | `3.30e-14` |
| `PSL(2,F_17)` | `C_real_inc` | 1224 | 1176 | 15.0608 ± 3.6668 | 0.2218 | 1.00000 | `8.06e-14` |
| `PSL(2,F_17)` | `D_chiral_inc` | 1224 | 1176 | 13.4335 ± 3.6777 | 0.0917 | 0.01000 | `2.54e-15` |
| `PSL(2,F_19)` | `B_alg` | 1710 | 1710 | 2.1700 ± 0.0628 | 0.0461 | 0.00159 | `1.13e-15` |
| `PSL(2,F_19)` | `C_real_inc` | 1710 | 1638 | 15.5623 ± 3.1866 | 0.2157 | 1.00000 | `3.76e-15` |
| `PSL(2,F_19)` | `D_chiral_inc` | 1710 | 1638 | 14.3258 ± 3.1902 | 0.0793 | 0.00730 | `2.26e-14` |
| `PSL(2,F_23)` | `B_alg` | 3036 | 3036 | 2.0739 ± 0.0297 | 0.0410 | 0.00005 | `2.49e-15` |
| `PSL(2,F_23)` | `C_real_inc` | 3036 | 2937 | 30.4315 ± 6.3740 | 0.2152 | 1.00000 | `3.00e-15` |
| `PSL(2,F_23)` | `D_chiral_inc` | 3036 | 2937 | 28.9224 ± 6.3706 | 0.0865 | 0.00921 | `9.20e-15` |
| `PSL(2,F_23)` | `C_comp_key` | 3036 | 2891 | 26.8466 ± 5.7577 | 0.2067 | 1.00000 | `7.78e-15` |
| `PSL(2,F_23)` | `D_comp_key` | 3036 | 2891 | 25.6283 ± 5.7551 | 0.0803 | 0.00790 | `7.56e-15` |
| `PSL(2,Z/16Z)` | `C_comp_ring` | 768 | 740 | 29.3951 ± 2.7501 | 0.2745 | 1.00000 | `2.96e-14` |
| `PSL(2,Z/16Z)` | `D_comp_ring` | 768 | 740 | 26.9224 ± 2.6013 | 0.1602 | 0.04083 | `5.61e-14` |
| `PSL(2,Z/20Z)` | `C_comp_ring` | 1440 | 1392 | 43.9045 ± 6.3324 | 0.2730 | 1.00000 | `7.19e-14` |
| `PSL(2,Z/20Z)` | `D_comp_ring` | 1440 | 1392 | 41.7352 ± 6.3492 | 0.1458 | 0.02436 | `4.32e-15` |
| `PSL(2,Z/24Z)` | `C_comp_ring` | 2304 | 2234 | 47.3752 ± 6.4007 | 0.2826 | 1.00000 | `3.94e-14` |
| `PSL(2,Z/24Z)` | `D_comp_ring` | 2304 | 2234 | 39.8827 ± 6.5988 | 0.1333 | 0.01541 | `4.81e-15` |

---

## Section 3 — Pre-Flight Unit Test & EVD Reconstruction Residual Logs

### 3A. Verbatim Round 3 Pre-Flight Unit Test Output

```text
     Running tests/preflight_round3.rs (target/release/deps/preflight_round3-5402303eb0144ff3)

running 5 tests
test test_r3_1_exact_finite_d_analytical_formulas_and_beta_quadrature ... [PASS] R3-Test 1 (D=  4): S_haar_GOE=0.88629436 (dS=0.50000000, quad_err=8.69e-9); max F_GOE_D err = 9.57e-9 < 1e-8.
[PASS] R3-Test 1 (D=  5): S_haar_GOE=1.06666667 (dS=0.54277125, quad_err=5.33e-11); max F_GOE_D err = 2.85e-11 < 1e-8.
[PASS] R3-Test 1 (D=100): S_haar_GOE=3.88549970 (dS=0.71967049, quad_err=3.19e-13); max F_GOE_D err = 1.55e-11 < 1e-8.
ok
test test_r3_2_flat_unitary_dft_bloch_control ... [PASS] R3-Test 2 (256x256 Unitary DFT): <ipr_raw>=1.000000000000, <i2_tilde>=1.003906250000 (exact 257/256), <i3_tilde>=1.011749267578 (exact 257*258/256^2), <dS_tilde>=-1.067e-14, f_nodal=0, f_tail=0.
ok
test test_r3_3_subspace_null_kernel_invariance ... [PASS] R3-Test 3 (Subspace Invariance, B=64, D_act=32): p2_sum=17.790034 (diff=1.07e-14), s_geom=4.097375 (diff=0.00e0), Tr(P_A conj(P_A))=19.580069 (rot_diff=3.55e-14, direct_diff=7.11e-15).
ok
test test_r3_4_evd_accuracy_eigenvalue_match_and_bit_repeatability ... [PASS] R3-Test 4 (q=13 & m=16 EVD): q=13 recon=(2.98e-15,4.06e-15), ortho=(8.07e-14,8.27e-14), R1_match=(8.29e-14,9.48e-14); m=16 recon=(4.39e-15,5.40e-15), ortho=(1.12e-13,1.17e-13), R2_match=9.16e-14; bit-identical repeat=0.000e0.
ok
test test_r3_5_round1_and_round2_sha256_integrity ... [PASS] R3-Test 5: All 13 Round 1 files and all 11 Round 2 files verified UNCHANGED via SHA-256.
ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.65s
```


### 3B. Linear Solver & Full Hermitian EVD Reconstruction / Orthonormality Residuals (All 20 Folds / 40 EVDs)

- Max linear-solver relative Frobenius residual: **`8.059e-14`** (threshold `< 1.000e-12`)
- Max EVD reconstruction residual `||A U - U diag(lambda)||_F / ||A||_F`: **`2.318e-14`** (threshold `< 1.000e-11`)
- Max EVD orthonormality error `||U^H U - I||_F`: **`2.843e-13`** (threshold `< 1.000e-11`)

| Group | Cond | M | \|dR\| | Solver Res | `Sigma_dR` Recon | `Sigma_dR` Ortho | `H_eff` Recon | `H_eff` Ortho | Fold Time |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `PSL(2,F_13)` | `B_alg` | 546 | 468 | `6.89e-14` | `1.14e-14` | `9.92e-14` | `1.21e-14` | `8.53e-14` | 0.41s |
| `PSL(2,F_13)` | `C_real_inc` | 546 | 523 | `6.46e-15` | `2.59e-15` | `7.39e-14` | `3.16e-15` | `8.05e-14` | 0.21s |
| `PSL(2,F_13)` | `D_chiral_inc` | 546 | 523 | `5.47e-15` | `2.98e-15` | `8.07e-14` | `4.06e-15` | `8.27e-14` | 0.36s |
| `PSL(2,F_17)` | `B_alg` | 1224 | 1224 | `3.30e-14` | `1.06e-14` | `1.35e-13` | `9.49e-15` | `1.36e-13` | 1.94s |
| `PSL(2,F_17)` | `C_real_inc` | 1224 | 1176 | `8.06e-14` | `3.79e-15` | `1.24e-13` | `3.12e-15` | `1.31e-13` | 0.85s |
| `PSL(2,F_17)` | `D_chiral_inc` | 1224 | 1176 | `2.54e-15` | `3.95e-15` | `1.35e-13` | `3.98e-15` | `1.45e-13` | 1.75s |
| `PSL(2,F_19)` | `B_alg` | 1710 | 1710 | `1.13e-15` | `6.85e-15` | `1.84e-13` | `6.90e-15` | `1.82e-13` | 6.73s |
| `PSL(2,F_19)` | `C_real_inc` | 1710 | 1638 | `3.76e-15` | `4.85e-15` | `1.69e-13` | `4.70e-15` | `1.77e-13` | 2.63s |
| `PSL(2,F_19)` | `D_chiral_inc` | 1710 | 1638 | `2.26e-14` | `3.27e-15` | `1.84e-13` | `3.17e-15` | `1.90e-13` | 6.58s |
| `PSL(2,F_23)` | `B_alg` | 3036 | 3036 | `2.49e-15` | `2.32e-14` | `2.46e-13` | `2.09e-14` | `2.41e-13` | 31.17s |
| `PSL(2,F_23)` | `C_real_inc` | 3036 | 2937 | `3.00e-15` | `4.40e-15` | `2.38e-13` | `5.64e-15` | `2.57e-13` | 12.03s |
| `PSL(2,F_23)` | `D_chiral_inc` | 3036 | 2937 | `9.20e-15` | `4.25e-15` | `2.60e-13` | `5.75e-15` | `2.84e-13` | 31.13s |
| `PSL(2,F_23)` | `C_comp_key` | 3036 | 2891 | `7.78e-15` | `5.58e-15` | `2.37e-13` | `4.04e-15` | `2.62e-13` | 12.08s |
| `PSL(2,F_23)` | `D_comp_key` | 3036 | 2891 | `7.56e-15` | `3.40e-15` | `2.58e-13` | `4.64e-15` | `2.84e-13` | 30.52s |
| `PSL(2,Z/16Z)` | `C_comp_ring` | 768 | 740 | `2.96e-14` | `5.08e-15` | `1.07e-13` | `4.01e-15` | `1.07e-13` | 0.35s |
| `PSL(2,Z/16Z)` | `D_comp_ring` | 768 | 740 | `5.61e-14` | `4.39e-15` | `1.12e-13` | `5.40e-15` | `1.17e-13` | 0.79s |
| `PSL(2,Z/20Z)` | `C_comp_ring` | 1440 | 1392 | `7.19e-14` | `4.06e-15` | `1.45e-13` | `5.16e-15` | `1.51e-13` | 1.54s |
| `PSL(2,Z/20Z)` | `D_comp_ring` | 1440 | 1392 | `4.32e-15` | `3.35e-15` | `1.57e-13` | `2.79e-15` | `1.65e-13` | 3.78s |
| `PSL(2,Z/24Z)` | `C_comp_ring` | 2304 | 2234 | `3.94e-14` | `4.70e-15` | `1.79e-13` | `4.65e-15` | `2.05e-13` | 5.69s |
| `PSL(2,Z/24Z)` | `D_comp_ring` | 2304 | 2234 | `4.81e-15` | `4.68e-15` | `2.00e-13` | `4.45e-15` | `2.23e-13` | 14.16s |


### 3C. Verbatim Round 3 Sweep Console Output

```text
========================================================================================================================
Incommensurate-Cut Conjecture (Conjecture 1) — Round 3 Eigenvector, Born-Weight & Porter-Thomas Falsification Experiment
  Track 1: PSL(2, F_q), q in [13, 17, 19, 23] (B_alg, C_real_inc, D_chiral_inc) + q=23 Composite-Key (C_comp_key, D_comp_key)
  Track 2: Prime-Free Composite Ring Ladder PSL(2, Z/mZ), m in [16, 20, 24] (C_comp_ring, D_comp_ring)
  Observables: Sigma_dR (active |lambda|>=1e-10), H_eff (full 70% bulk + in-band |lambda|<=2*sqrt(5)), E5 Bath X columns
  Shift E_0 = 0.5; Nodal x < 0.05; Tail x > 4; Zero PRNGs.
========================================================================================================================

=== TRACK 1: PSL(2, F_q) Eigenvector & Bath Sweep ===

--- Prime q = 13 (N = 1092, M = 546) ---
  PSL(2,F_13)  | B_alg         | Sigma_dR (B= 468, D_act= 390, min_p=0.500) | I2=2.0541±0.0820 I3=6.480±0.612 dS=0.4370±0.0254 | nod=0.0565 tail=0.0210 KS(U/O)=(0.0140/0.1519) | Q_T=0.02256 (pred=0.00512) | evd=(1.1e-14,9.9e-14) | t=0.11s
  PSL(2,F_13)  | B_alg         | H_eff    (M= 546)                      | I2=1.9970±0.0454 (inb=1.9970) I3=6.063±0.389 dS=0.4198±0.0124 | nod=0.0506 tail=0.0175 KS(U/O)=(0.0055/0.1664) | Q_T=0.02651 | evd=(1.2e-14,8.5e-14) | t=0.12s
  PSL(2,F_13)  | B_alg         | E5 Bath  (M= 546, |dR|= 468)          | bath_I2=1.9471±0.0141 | bath_nod=0.0580 bath_tail=0.0098 | bath_Q_T=0.00025 | res=6.89e-14 | fold_t=0.18s
  PSL(2,F_13)  | C_real_inc    | Sigma_dR (B= 523, D_act= 507, min_p=0.499) | I2=3.5998±0.1703 I3=25.902±3.365 dS=0.8219±0.0270 | nod=0.1930 tail=0.0496 KS(U/O)=(0.1880/0.0272) | Q_T=1.00000 (pred=0.00394) | evd=(2.6e-15,7.4e-14) | t=0.07s
  PSL(2,F_13)  | C_real_inc    | H_eff    (M= 546)                      | I2=3.0868±0.0566 (inb=3.0863) I3=16.358±0.835 dS=0.7425±0.0099 | nod=0.1781 tail=0.0460 KS(U/O)=(0.1667/0.0049) | Q_T=1.00000 | evd=(3.2e-15,8.0e-14) | t=0.08s
  PSL(2,F_13)  | C_real_inc    | E5 Bath  (M= 546, |dR|= 523)          | bath_I2=8.2791±1.6882 | bath_nod=0.2169 bath_tail=0.0506 | bath_Q_T=1.00000 | res=6.46e-15 | fold_t=0.06s
  PSL(2,F_13)  | D_chiral_inc  | Sigma_dR (B= 523, D_act= 506, min_p=0.499) | I2=2.4126±0.1359 I3=11.082±2.129 dS=0.5153±0.0284 | nod=0.0640 tail=0.0283 KS(U/O)=(0.0398/0.1331) | Q_T=0.00436 (pred=0.00384) | evd=(3.0e-15,8.1e-14) | t=0.11s
  PSL(2,F_13)  | D_chiral_inc  | H_eff    (M= 546)                      | I2=2.0614±0.0367 (inb=2.0619) I3=6.587±0.341 dS=0.4368±0.0090 | nod=0.0499 tail=0.0202 KS(U/O)=(0.0077/0.1600) | Q_T=0.00743 | evd=(4.1e-15,8.3e-14) | t=0.15s
  PSL(2,F_13)  | D_chiral_inc  | E5 Bath  (M= 546, |dR|= 523)          | bath_I2=6.6283±1.6955 | bath_nod=0.0820 bath_tail=0.0281 | bath_Q_T=0.01183 | res=5.47e-15 | fold_t=0.10s

--- Prime q = 17 (N = 2448, M = 1224) ---
  PSL(2,F_17)  | B_alg         | Sigma_dR (B=1224, D_act=1224, min_p=1.000) | I2=2.2672±0.0669 I3=8.656±0.698 dS=0.4898±0.0176 | nod=0.0621 tail=0.0258 KS(U/O)=(0.0302/0.1380) | Q_T=0.00858 (pred=0.00163) | evd=(1.1e-14,1.3e-13) | t=0.72s
  PSL(2,F_17)  | B_alg         | H_eff    (M=1224)                      | I2=2.0144±0.0263 (inb=2.0144) I3=6.195±0.249 dS=0.4263±0.0068 | nod=0.0503 tail=0.0181 KS(U/O)=(0.0037/0.1616) | Q_T=0.01233 | evd=(9.5e-15,1.4e-13) | t=0.80s
  PSL(2,F_17)  | B_alg         | E5 Bath  (M=1224, |dR|=1224)          | bath_I2=3.2777±0.2715 | bath_nod=0.2200 bath_tail=0.0439 | bath_Q_T=0.01447 | res=3.30e-14 | fold_t=0.42s
  PSL(2,F_17)  | C_real_inc    | Sigma_dR (B=1176, D_act=1093, min_p=0.333) | I2=3.6724±0.2130 I3=29.570±6.046 dS=0.8266±0.0267 | nod=0.1919 tail=0.0500 KS(U/O)=(0.1882/0.0269) | Q_T=1.00000 (pred=0.00183) | evd=(3.8e-15,1.2e-13) | t=0.34s
  PSL(2,F_17)  | C_real_inc    | H_eff    (M=1224)                      | I2=3.2332±0.0712 (inb=3.2333) I3=18.893±1.238 dS=0.7680±0.0111 | nod=0.1845 tail=0.0474 KS(U/O)=(0.1746/0.0111) | Q_T=1.00000 | evd=(3.1e-15,1.3e-13) | t=0.39s
  PSL(2,F_17)  | C_real_inc    | E5 Bath  (M=1224, |dR|=1176)          | bath_I2=15.0608±3.6668 | bath_nod=0.2218 bath_tail=0.0505 | bath_Q_T=1.00000 | res=8.06e-14 | fold_t=0.11s
  PSL(2,F_17)  | D_chiral_inc  | Sigma_dR (B=1176, D_act=1092, min_p=0.333) | I2=2.4435±0.1545 I3=12.362±3.103 dS=0.5158±0.0272 | nod=0.0610 tail=0.0283 KS(U/O)=(0.0405/0.1347) | Q_T=0.00226 (pred=0.00171) | evd=(3.9e-15,1.3e-13) | t=0.61s
  PSL(2,F_17)  | D_chiral_inc  | H_eff    (M=1224)                      | I2=2.0861±0.0384 (inb=2.0861) I3=6.851±0.386 dS=0.4431±0.0091 | nod=0.0509 tail=0.0210 KS(U/O)=(0.0097/0.1582) | Q_T=0.00565 | evd=(4.0e-15,1.4e-13) | t=0.66s
  PSL(2,F_17)  | D_chiral_inc  | E5 Bath  (M=1224, |dR|=1176)          | bath_I2=13.4335±3.6777 | bath_nod=0.0917 bath_tail=0.0327 | bath_Q_T=0.01000 | res=2.54e-15 | fold_t=0.48s

--- Prime q = 19 (N = 3420, M = 1710) ---
  PSL(2,F_19)  | B_alg         | Sigma_dR (B=1710, D_act=1368, min_p=0.447) | I2=2.5216±0.2345 I3=12.250±2.832 dS=0.5433±0.0566 | nod=0.0717 tail=0.0269 KS(U/O)=(0.0531/0.1207) | Q_T=0.00086 (pred=0.00117) | evd=(6.8e-15,1.8e-13) | t=2.72s
  PSL(2,F_19)  | B_alg         | H_eff    (M=1710)                      | I2=1.9989±0.0131 (inb=1.9989) I3=6.072±0.147 dS=0.4211±0.0028 | nod=0.0488 tail=0.0179 KS(U/O)=(0.0018/0.1646) | Q_T=0.00096 | evd=(6.9e-15,1.8e-13) | t=2.68s
  PSL(2,F_19)  | B_alg         | E5 Bath  (M=1710, |dR|=1710)          | bath_I2=2.1700±0.0628 | bath_nod=0.0461 bath_tail=0.0154 | bath_Q_T=0.00159 | res=1.13e-15 | fold_t=1.33s
  PSL(2,F_19)  | C_real_inc    | Sigma_dR (B=1638, D_act=1567, min_p=0.333) | I2=3.5852±0.1775 I3=27.693±5.159 dS=0.8150±0.0232 | nod=0.1902 tail=0.0493 KS(U/O)=(0.1854/0.0235) | Q_T=1.00000 (pred=0.00128) | evd=(4.8e-15,1.7e-13) | t=0.92s
  PSL(2,F_19)  | C_real_inc    | H_eff    (M=1710)                      | I2=3.1226±0.0584 (inb=3.1226) I3=17.110±1.005 dS=0.7485±0.0091 | nod=0.1792 tail=0.0463 KS(U/O)=(0.1683/0.0055) | Q_T=1.00000 | evd=(4.7e-15,1.8e-13) | t=1.21s
  PSL(2,F_19)  | C_real_inc    | E5 Bath  (M=1710, |dR|=1638)          | bath_I2=15.5623±3.1866 | bath_nod=0.2157 bath_tail=0.0518 | bath_Q_T=1.00000 | res=3.76e-15 | fold_t=0.51s
  PSL(2,F_19)  | D_chiral_inc  | Sigma_dR (B=1638, D_act=1567, min_p=0.333) | I2=2.3792±0.1280 I3=11.389±2.599 dS=0.5040±0.0236 | nod=0.0600 tail=0.0272 KS(U/O)=(0.0347/0.1384) | Q_T=0.00150 (pred=0.00123) | evd=(3.3e-15,1.8e-13) | t=2.71s
  PSL(2,F_19)  | D_chiral_inc  | H_eff    (M=1710)                      | I2=2.0652±0.0290 (inb=2.0652) I3=6.639±0.283 dS=0.4379±0.0069 | nod=0.0500 tail=0.0203 KS(U/O)=(0.0073/0.1600) | Q_T=0.00233 | evd=(3.2e-15,1.9e-13) | t=2.63s
  PSL(2,F_19)  | D_chiral_inc  | E5 Bath  (M=1710, |dR|=1638)          | bath_I2=14.3258±3.1902 | bath_nod=0.0793 bath_tail=0.0306 | bath_Q_T=0.00730 | res=2.26e-14 | fold_t=1.25s

--- Prime q = 23 (N = 6072, M = 3036) ---
  PSL(2,F_23)  | B_alg         | Sigma_dR (B=3036, D_act=3036, min_p=1.000) | I2=2.4202±0.1064 I3=10.881±1.484 dS=0.5234±0.0257 | nod=0.0723 tail=0.0281 KS(U/O)=(0.0418/0.1272) | Q_T=0.00031 (pred=0.00066) | evd=(2.3e-14,2.5e-13) | t=12.40s
  PSL(2,F_23)  | B_alg         | H_eff    (M=3036)                      | I2=2.0194±0.0199 (inb=2.0194) I3=6.274±0.221 dS=0.4265±0.0043 | nod=0.0498 tail=0.0184 KS(U/O)=(0.0019/0.1628) | Q_T=0.00034 | evd=(2.1e-14,2.4e-13) | t=12.84s
  PSL(2,F_23)  | B_alg         | E5 Bath  (M=3036, |dR|=3036)          | bath_I2=2.0739±0.0297 | bath_nod=0.0410 bath_tail=0.0216 | bath_Q_T=0.00005 | res=2.49e-15 | fold_t=5.93s
  PSL(2,F_23)  | C_real_inc    | Sigma_dR (B=2937, D_act=2775, min_p=0.304) | I2=3.5790±0.2146 I3=29.026±7.395 dS=0.8120±0.0262 | nod=0.1903 tail=0.0490 KS(U/O)=(0.1848/0.0226) | Q_T=1.00000 (pred=0.00072) | evd=(4.4e-15,2.4e-13) | t=4.87s
  PSL(2,F_23)  | C_real_inc    | H_eff    (M=3036)                      | I2=3.1194±0.0512 (inb=3.1194) I3=16.969±0.870 dS=0.7486±0.0081 | nod=0.1798 tail=0.0463 KS(U/O)=(0.1684/0.0053) | Q_T=1.00000 | evd=(5.6e-15,2.6e-13) | t=5.12s
  PSL(2,F_23)  | C_real_inc    | E5 Bath  (M=3036, |dR|=2937)          | bath_I2=30.4315±6.3740 | bath_nod=0.2152 bath_tail=0.0502 | bath_Q_T=1.00000 | res=3.00e-15 | fold_t=2.05s
  PSL(2,F_23)  | D_chiral_inc  | Sigma_dR (B=2937, D_act=2775, min_p=0.304) | I2=2.4154±0.1496 I3=12.871±3.923 dS=0.5094±0.0260 | nod=0.0610 tail=0.0275 KS(U/O)=(0.0367/0.1369) | Q_T=0.00086 (pred=0.00069) | evd=(4.2e-15,2.6e-13) | t=13.20s
  PSL(2,F_23)  | D_chiral_inc  | H_eff    (M=3036)                      | I2=2.0667±0.0281 (inb=2.0667) I3=6.645±0.278 dS=0.4388±0.0067 | nod=0.0504 tail=0.0204 KS(U/O)=(0.0072/0.1592) | Q_T=0.00134 | evd=(5.8e-15,2.8e-13) | t=12.65s
  PSL(2,F_23)  | D_chiral_inc  | E5 Bath  (M=3036, |dR|=2937)          | bath_I2=28.9224±6.3706 | bath_nod=0.0865 bath_tail=0.0328 | bath_Q_T=0.00921 | res=9.20e-15 | fold_t=5.28s
  --- q = 23 Composite Cut-Key Control S_comp(x) = 4a + 6b + 8c + 9d ---
  PSL(2,F_23)  | C_comp_key    | Sigma_dR (B=2891, D_act=2710, min_p=0.287) | I2=3.6213±0.2269 I3=30.624±8.445 dS=0.8168±0.0267 | nod=0.1906 tail=0.0491 KS(U/O)=(0.1859/0.0237) | Q_T=1.00000 (pred=0.00074) | evd=(5.6e-15,2.4e-13) | t=4.52s
  PSL(2,F_23)  | C_comp_key    | H_eff    (M=3036)                      | I2=3.1197±0.0494 (inb=3.1197) I3=16.936±0.816 dS=0.7489±0.0079 | nod=0.1798 tail=0.0464 KS(U/O)=(0.1687/0.0054) | Q_T=1.00000 | evd=(4.0e-15,2.6e-13) | t=5.38s
  PSL(2,F_23)  | C_comp_key    | E5 Bath  (M=3036, |dR|=2891)          | bath_I2=26.8466±5.7577 | bath_nod=0.2067 bath_tail=0.0505 | bath_Q_T=1.00000 | res=7.78e-15 | fold_t=2.19s
  PSL(2,F_23)  | D_comp_key    | Sigma_dR (B=2891, D_act=2711, min_p=0.287) | I2=2.4238±0.1433 I3=11.992±2.847 dS=0.5133±0.0265 | nod=0.0616 tail=0.0279 KS(U/O)=(0.0382/0.1358) | Q_T=0.00085 (pred=0.00070) | evd=(3.4e-15,2.6e-13) | t=12.46s
  PSL(2,F_23)  | D_comp_key    | H_eff    (M=3036)                      | I2=2.0645±0.0273 (inb=2.0645) I3=6.617±0.265 dS=0.4383±0.0066 | nod=0.0503 tail=0.0204 KS(U/O)=(0.0071/0.1595) | Q_T=0.00136 | evd=(4.6e-15,2.8e-13) | t=12.72s
  PSL(2,F_23)  | D_comp_key    | E5 Bath  (M=3036, |dR|=2891)          | bath_I2=25.6283±5.7551 | bath_nod=0.0803 bath_tail=0.0300 | bath_Q_T=0.00790 | res=7.56e-15 | fold_t=5.33s

=== TRACK 2: Zero-Prime Composite Ring Ladder PSL(2, Z / mZ) ===

--- Composite Modulus m = 16 (N = 1536, M = 768) ---
  PSL(2,Z/16Z) | C_comp_ring   | Sigma_dR (B= 740, D_act= 652, min_p=0.277) | I2=4.4293±0.2548 I3=48.213±7.420 dS=0.9291±0.0318 | nod=0.2084 tail=0.0524 KS(U/O)=(0.2156/0.0559) | Q_T=1.00000 (pred=0.00306) | evd=(5.1e-15,1.1e-13) | t=0.16s
  PSL(2,Z/16Z) | C_comp_ring   | H_eff    (M= 768)                      | I2=3.2839±0.1279 (inb=3.2839) I3=19.849±2.285 dS=0.7750±0.0200 | nod=0.1841 tail=0.0481 KS(U/O)=(0.1758/0.0135) | Q_T=1.00000 | evd=(4.0e-15,1.1e-13) | t=0.12s
  PSL(2,Z/16Z) | C_comp_ring   | E5 Bath  (M= 768, |dR|= 740)          | bath_I2=29.3951±2.7501 | bath_nod=0.2745 bath_tail=0.0438 | bath_Q_T=1.00000 | res=2.96e-14 | fold_t=0.06s
  PSL(2,Z/16Z) | D_comp_ring   | Sigma_dR (B= 740, D_act= 652, min_p=0.290) | I2=2.8116±0.1574 I3=17.168±3.136 dS=0.5966±0.0294 | nod=0.0713 tail=0.0349 KS(U/O)=(0.0768/0.1144) | Q_T=0.00393 (pred=0.00279) | evd=(4.4e-15,1.1e-13) | t=0.33s
  PSL(2,Z/16Z) | D_comp_ring   | H_eff    (M= 768)                      | I2=2.1705±0.0634 (inb=2.1705) I3=7.686±0.638 dS=0.4641±0.0156 | nod=0.0540 tail=0.0232 KS(U/O)=(0.0197/0.1509) | Q_T=0.00493 | evd=(5.4e-15,1.2e-13) | t=0.34s
  PSL(2,Z/16Z) | D_comp_ring   | E5 Bath  (M= 768, |dR|= 740)          | bath_I2=26.9224±2.6013 | bath_nod=0.1602 bath_tail=0.0371 | bath_Q_T=0.04083 | res=5.61e-14 | fold_t=0.12s

--- Composite Modulus m = 20 (N = 2880, M = 1440) ---
  PSL(2,Z/20Z) | C_comp_ring   | Sigma_dR (B=1392, D_act=1233, min_p=0.279) | I2=4.3499±0.2780 I3=49.229±11.745 dS=0.9176±0.0314 | nod=0.2071 tail=0.0525 KS(U/O)=(0.2127/0.0518) | Q_T=1.00000 (pred=0.00162) | evd=(4.1e-15,1.4e-13) | t=0.65s
  PSL(2,Z/20Z) | C_comp_ring   | H_eff    (M=1440)                      | I2=3.2877±0.1264 (inb=3.2877) I3=20.102±2.338 dS=0.7741±0.0193 | nod=0.1834 tail=0.0476 KS(U/O)=(0.1745/0.0125) | Q_T=1.00000 | evd=(5.2e-15,1.5e-13) | t=0.66s
  PSL(2,Z/20Z) | C_comp_ring   | E5 Bath  (M=1440, |dR|=1392)          | bath_I2=43.9045±6.3324 | bath_nod=0.2730 bath_tail=0.0534 | bath_Q_T=1.00000 | res=7.19e-14 | fold_t=0.23s
  PSL(2,Z/20Z) | D_comp_ring   | Sigma_dR (B=1392, D_act=1234, min_p=0.279) | I2=2.7694±0.1335 I3=16.069±2.140 dS=0.5901±0.0266 | nod=0.0716 tail=0.0348 KS(U/O)=(0.0730/0.1148) | Q_T=0.00199 (pred=0.00147) | evd=(3.4e-15,1.6e-13) | t=1.49s
  PSL(2,Z/20Z) | D_comp_ring   | H_eff    (M=1440)                      | I2=2.1546±0.0646 (inb=2.1546) I3=7.581±0.701 dS=0.4599±0.0153 | nod=0.0531 tail=0.0227 KS(U/O)=(0.0172/0.1518) | Q_T=0.00474 | evd=(2.8e-15,1.6e-13) | t=1.48s
  PSL(2,Z/20Z) | D_comp_ring   | E5 Bath  (M=1440, |dR|=1392)          | bath_I2=41.7352±6.3492 | bath_nod=0.1458 bath_tail=0.0425 | bath_Q_T=0.02436 | res=4.32e-15 | fold_t=0.82s

--- Composite Modulus m = 24 (N = 4608, M = 2304) ---
  PSL(2,Z/24Z) | C_comp_ring   | Sigma_dR (B=2234, D_act=1992, min_p=0.297) | I2=4.3107±0.2509 I3=45.032±7.553 dS=0.9147±0.0312 | nod=0.2061 tail=0.0522 KS(U/O)=(0.2112/0.0510) | Q_T=1.00000 (pred=0.00100) | evd=(4.7e-15,1.8e-13) | t=2.29s
  PSL(2,Z/24Z) | C_comp_ring   | H_eff    (M=2304)                      | I2=3.3010±0.1169 (inb=3.3010) I3=20.235±2.163 dS=0.7771±0.0181 | nod=0.1834 tail=0.0477 KS(U/O)=(0.1755/0.0137) | Q_T=1.00000 | evd=(4.7e-15,2.1e-13) | t=2.68s
  PSL(2,Z/24Z) | C_comp_ring   | E5 Bath  (M=2304, |dR|=2234)          | bath_I2=47.3752±6.4007 | bath_nod=0.2826 bath_tail=0.0508 | bath_Q_T=1.00000 | res=3.94e-14 | fold_t=0.72s
  PSL(2,Z/24Z) | D_comp_ring   | Sigma_dR (B=2234, D_act=1992, min_p=0.307) | I2=2.7740±0.1512 I3=16.611±2.870 dS=0.5889±0.0283 | nod=0.0713 tail=0.0349 KS(U/O)=(0.0720/0.1151) | Q_T=0.00135 (pred=0.00092) | evd=(4.7e-15,2.0e-13) | t=5.82s
  PSL(2,Z/24Z) | D_comp_ring   | H_eff    (M=2304)                      | I2=2.1571±0.0635 (inb=2.1571) I3=7.605±0.689 dS=0.4604±0.0150 | nod=0.0529 tail=0.0229 KS(U/O)=(0.0173/0.1522) | Q_T=0.00229 | evd=(4.5e-15,2.2e-13) | t=5.70s
  PSL(2,Z/24Z) | D_comp_ring   | E5 Bath  (M=2304, |dR|=2234)          | bath_I2=39.8827±6.5988 | bath_nod=0.1333 bath_tail=0.0420 | bath_Q_T=0.01541 | res=4.81e-15 | fold_t=2.63s

========================================================================================================================
Round 3 complete in 164.73s.
Saved: results/round3_metrics.json
Saved: results/round3_summary.csv
Saved: results/round3_pt_histograms.csv
========================================================================================================================
```

---

## Section 4 — SHA-256 Checksum Manifest

### 4A. Round 1 Frozen Files (All 13 Verified Bit-for-Bit UNCHANGED)

```text
f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42  Cargo.toml  [UNCHANGED]
650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b  Cargo.lock  [UNCHANGED]
5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1  src/lib.rs  [UNCHANGED]
f8f18b6a3e3fed3534326269a70967b0a855b633622450f4f870555aaca1d50b  src/group.rs  [UNCHANGED]
d85e12addca0d53a9eb1d0422c73a7bcc723377752062005da426f6bbd5f8775  src/schur.rs  [UNCHANGED]
12e175d79eac14284822bfcf44c07eeb4aff0c633d156e11ed1de8c582af782b  src/stats.rs  [UNCHANGED]
020786344d959cf1bbbfc7a97365f1b79a1c6555c54c4ff8ed652c904f47c97d  src/main.rs  [UNCHANGED]
37fe6620f79714d8a0beb436515f27e35e5301f7de9e27798e5e618a618044fe  tests/preflight.rs  [UNCHANGED]
1d48605841af5f097d50dad68b6798e86dd70c6b978926343695b88e68b382d9  REVIEW_PACKET.md  [UNCHANGED]
e049dbad3413c99167e9e6f42de681de4577bd85b8ac8f3c74ac4e9acb8fdec0  results/ablation_metrics.json  [UNCHANGED]
551e1e0239a79d28c8727ecd284eff073d36c33ae311ddcdab51b1ffe34de672  results/ablation_summary.csv  [UNCHANGED]
d501cc745ee5e94299577a67932897da484919248132babd8d1922d7d1b29d59  results/number_variance_curves.csv  [UNCHANGED]
cf2c4215cddc6279ae81c516744b87701008e76a01ff435435874317e239aa47  logs/execution.log  [UNCHANGED]
```


### 4B. Round 2 Frozen Files (All 11 Verified Bit-for-Bit UNCHANGED)

```text
59dd6c519d3f422523696912845d4a4ff1627f9186250beb2fb60e8f97659150  src/round2/mod.rs  [UNCHANGED]
b7a6a42948117164698c24adae6a7ac7c9da2c72fc55910d4e4da28ed5ee45c8  src/round2/long_range.rs  [UNCHANGED]
4dc6b0231823552ee19541b515747848cb2cd5d95d916f028915d528822f828e  src/round2/composite.rs  [UNCHANGED]
a3d57e7107a3a41ab6d2a3dbc536acf9474ac1eba53856c68e327c7b96f0a21a  src/bin/round2.rs  [UNCHANGED]
8cc550c514bf677fb5c095d658f844ee6b70e8291f9ce1ee2c1b5256fa99a249  tests/preflight_round2.rs  [UNCHANGED]
13a6f087f92efecc5104aec15fa87e8a1bd1a9994b8b6076c85f8483bd2ab8ff  REVIEW_PACKET_ROUND2.md  [UNCHANGED]
05ed62479971ec6fbef972d2fa3873d4e5cb7b9df1e4b00fed445d4e208d5855  results/round2_metrics.json  [UNCHANGED]
f9a4eb824fbf0ab327c5ce13a062a8f2b2709f458004c6cdf818481737071924  results/round2_summary.csv  [UNCHANGED]
d0db55184ddd1f866587617d70675d7cb4f12ba17f012f312c27a393d54cefce  results/round2_W_curves.csv  [UNCHANGED]
3b6c4fbd9bdc96640cd7e3f59f953de533629605d9808fb485991f8030fcf0f6  results/round2_rk_curves.csv  [UNCHANGED]
f0626c39bd9b7cba094f8f001034b055379ebf2db220db42a3836486d89471b0  logs/round2_execution.log  [UNCHANGED]
```


### 4C. New Round 3 Source, Result, and Log Files

```text
3766016d6294dab350e550ef15378e68c6aeaf4beea2d7e58e9c9fad08bc1958  src/round3/mod.rs
7b32b1c750c44c0a05c05eb6c4bb13f6532c4543aa95987dbff46db59db9587d  src/round3/eigen_stats.rs
8dcfb6d9368b71766b9e1f7fb35174d93345ef38b06efb4a2dfadd02adf9e1a6  src/round3/fold_evd.rs
279519c7a983d5a1dfca70b37878a891085d88ca429f870960fe8985b39dc1b1  src/bin/round3.rs
0dec72bb5668301bba712dbc4a2048d7eef85aa4d09a2c483352d40d6ba064f9  tests/preflight_round3.rs
a3a27de62fb0f963c0eaca8345ff0b04696cb963cd8b1af3a6eb6b925e27347c  results/round3_metrics.json
fc1f6fa2abe90cf3eee4dad787470d21f964135c7be0a858ab13186738575626  results/round3_summary.csv
9cef693e9779ec2d580b2329537150ab81f19d6914c3170b747e394b93a85674  results/round3_pt_histograms.csv
27e1e878ab3c6a8fddc9316627133c8970e2f7e642a293651b3d714073d30b6f  logs/round3_execution.log
```

---

## Section 5 — Complete Verbatim Source Code (All New Round 3 Files)


### `src/round3/mod.rs` (2 lines, SHA-256: `3766016d6294dab350e550ef15378e68c6aeaf4beea2d7e58e9c9fad08bc1958`)

```rust
pub mod eigen_stats;
pub mod fold_evd;
```

### `src/round3/eigen_stats.rs` (947 lines, SHA-256: `7b32b1c750c44c0a05c05eb6c4bb13f6532c4543aa95987dbff46db59db9587d`)

```rust
use faer::{c64, Mat, MatRef};
use incommensurate_cut_experiment::stats::{bulk_slice_indices, jackknife_se_contiguous};
use rayon::prelude::*;
use serde::Serialize;

/// Frozen bulk bare Cayley band edge 2 * sqrt(5) = 4.47213595499958 for H_eff in-band diagnostic.
pub const CAYLEY_BAND_EDGE: f64 = 4.47213595499958;

/// Frozen thresholds for Porter-Thomas nodal spike and speckle tail.
pub const PT_NODAL_THRESHOLD: f64 = 0.05;
pub const PT_TAIL_THRESHOLD: f64 = 4.0;

/// Frozen histogram parameters: 40 bins on [0.0, 6.0], dx = 0.15.
pub const PT_HIST_BINS: usize = 40;
pub const PT_HIST_X_MAX: f64 = 6.0;
pub const PT_HIST_DX: f64 = 0.15;

/// Number of Simpson panels for exact finite-D GOE Beta(1/2, (D-1)/2) CDF table.
pub const GOE_SIMPSON_PANELS: usize = 20_000;

/// Number of contiguous blocks for jackknife standard error.
pub const JACKKNIFE_BLOCKS: usize = 10;

/// Exact harmonic number H_n = sum_{j=1..=n} 1 / j.
pub fn harmonic_number(n: usize) -> f64 {
    let mut acc = 0.0f64;
    for j in 1..=n {
        acc += 1.0 / (j as f64);
    }
    acc
}

/// Exact finite-D Haar-GUE expected Shannon entropy S_haar_GUE(D) = H_D - 1.
#[inline]
pub fn s_haar_gue_exact(d: usize) -> f64 {
    assert!(d >= 1);
    harmonic_number(d) - 1.0
}

/// Exact finite-D Haar-GUE Shannon entropy deficit dS_GUE_exact(D) = ln(D) - (H_D - 1).
#[inline]
pub fn ds_gue_exact(d: usize) -> f64 {
    assert!(d >= 1);
    (d as f64).ln() - s_haar_gue_exact(d)
}

/// Exact finite-D Haar-GOE expected Shannon entropy S_haar_GOE(D).
/// - Even D = 2m: H_m - 2 + 2*ln(2)
/// - Odd  D = 2m + 1: sum_{j=1..=m} 2 / (2j + 1)
pub fn s_haar_goe_exact(d: usize) -> f64 {
    assert!(d >= 1);
    if d % 2 == 0 {
        let m = d / 2;
        harmonic_number(m) - 2.0 + 2.0 * 2.0_f64.ln()
    } else {
        let m = (d - 1) / 2;
        let mut acc = 0.0f64;
        for j in 1..=m {
            acc += 2.0 / ((2 * j + 1) as f64);
        }
        acc
    }
}

/// Exact finite-D Haar-GOE Shannon entropy deficit dS_GOE_exact(D) = ln(D) - S_haar_GOE(D).
#[inline]
pub fn ds_goe_exact(d: usize) -> f64 {
    assert!(d >= 1);
    (d as f64).ln() - s_haar_goe_exact(d)
}

/// Exact finite-D Haar-GUE Porter-Thomas CDF:
/// F_GUE_D(x) = 1 - (1 - x/D)^(D - 1) = 1 - exp((D - 1) * ln(1 - x/D)) for 0 < x < D.
#[inline]
pub fn f_gue_exact(x: f64, d: usize) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let df = d as f64;
    if x >= df {
        return 1.0;
    }
    1.0 - (((d - 1) as f64) * (-x / df).ln_1p()).exp()
}

/// Exact finite-D Haar-GUE Porter-Thomas PDF on (0, D):
/// p_GUE_D(x) = ((D - 1) / D) * (1 - x / D)^(D - 2).
#[inline]
pub fn pdf_gue_exact(x: f64, d: usize) -> f64 {
    let df = d as f64;
    if x <= 0.0 || x >= df {
        return 0.0;
    }
    ((d - 1) as f64 / df) * (((d - 2) as f64) * (-x / df).ln_1p()).exp()
}

/// Deterministic 20,000-panel Simpson integration table for the exact finite-D Haar-GOE
/// Beta(1/2, (D - 1)/2) CDF in transformed coordinate s = sqrt(x) in [0, min(sqrt(D), 12.0)].
pub struct GoeCdfTable {
    d: usize,
    s_max: f64,
    h: f64,
    cum: Vec<f64>,
    total_integral: f64,
}

impl GoeCdfTable {
    #[inline]
    fn integrand(s: f64, d: usize) -> f64 {
        let df = d as f64;
        let ratio = (s * s) / df;
        if ratio >= 1.0 {
            0.0
        } else {
            (0.5 * ((d - 3) as f64) * (-ratio).ln_1p()).exp()
        }
    }

    pub fn new(d: usize) -> Self {
        assert!(d >= 4, "GoeCdfTable requires D >= 4, got {d}");
        let sqrt_d = (d as f64).sqrt();
        let s_max = sqrt_d.min(12.0);
        let h = s_max / (GOE_SIMPSON_PANELS as f64);

        let mut cum = Vec::with_capacity(GOE_SIMPSON_PANELS + 1);
        cum.push(0.0f64);
        let mut acc = 0.0f64;
        for i in 0..GOE_SIMPSON_PANELS {
            let s0 = (i as f64) * h;
            let sm = s0 + 0.5 * h;
            let s1 = ((i + 1) as f64) * h;
            let panel = (h / 6.0)
                * (Self::integrand(s0, d) + 4.0 * Self::integrand(sm, d) + Self::integrand(s1, d));
            acc += panel;
            cum.push(acc);
        }

        // Exact analytical normalization integral over [0, sqrt(D)]:
        // int_0^{sqrt(D)} (1 - s^2 / D)^((D-3)/2) ds = (sqrt(pi * D) / 2) * Gamma((D - 1)/2) / Gamma(D/2).
        // Eliminates endpoint derivative singularity at s = sqrt(D) for small D (e.g. D = 4).
        let pi = std::f64::consts::PI;
        let sqrt_pi = pi.sqrt();
        let mut gamma_ratio = if d % 2 == 0 { sqrt_pi } else { 2.0 / sqrt_pi };
        let start = if d % 2 == 0 { 4usize } else { 5usize };
        let mut k = start;
        while k <= d {
            gamma_ratio *= ((k - 3) as f64) / ((k - 2) as f64);
            k += 2;
        }
        let total_integral = 0.5 * sqrt_pi * sqrt_d * gamma_ratio;

        Self {
            d,
            s_max,
            h,
            cum,
            total_integral,
        }
    }

    /// Evaluate exact finite-D F_GOE_D(x) via grid lookup + one local Simpson sub-panel (< 1e-13 error).
    #[inline]
    pub fn eval(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        let s = x.sqrt();
        if s >= self.s_max {
            return 1.0;
        }
        let idx = ((s / self.h).floor() as usize).min(GOE_SIMPSON_PANELS - 1);
        let s0 = (idx as f64) * self.h;
        let delta = s - s0;
        let local = if delta > 0.0 {
            (delta / 6.0)
                * (Self::integrand(s0, self.d)
                    + 4.0 * Self::integrand(s0 + 0.5 * delta, self.d)
                    + Self::integrand(s, self.d))
        } else {
            0.0
        };
        ((self.cum[idx] + local) / self.total_integral).clamp(0.0, 1.0)
    }

    /// Exact finite-D GOE Porter-Thomas PDF p_GOE_D(x) = g_D(sqrt(x)) / (2 * sqrt(x) * total_integral).
    #[inline]
    pub fn pdf(&self, x: f64) -> f64 {
        if x <= 0.0 || x >= (self.d as f64) {
            return 0.0;
        }
        let s = x.sqrt();
        Self::integrand(s, self.d) / (2.0 * s * self.total_integral)
    }
}

/// One empirical PDF histogram bin on x in [0.0, 6.0] (dx = 0.15).
#[derive(Clone, Debug, Serialize)]
pub struct PtHistogramBin {
    pub bin_idx: usize,
    pub x_lo: f64,
    pub x_hi: f64,
    pub x_mid: f64,
    pub count: usize,
    pub pdf_emp: f64,
    pub pdf_gue_exact: f64,
    pub pdf_goe_exact: f64,
}

/// Exact analytical finite-D benchmarks for a given active subspace geometry.
#[derive(Clone, Debug, Serialize)]
pub struct EigenBenchmarks {
    pub i2_gue_exact: f64,
    pub i2_goe_exact: f64,
    pub ipr_raw_gue_pred: f64,
    pub ipr_raw_goe_pred: f64,
    pub i3_gue_exact: f64,
    pub i3_goe_exact: f64,
    pub ds_gue_exact: f64,
    pub ds_goe_exact: f64,
    pub f_nodal_gue_exact: f64,
    pub f_nodal_goe_exact: f64,
    pub f_tail_gue_exact: f64,
    pub f_tail_goe_exact: f64,
    pub q_t_gue_exact: f64,
    pub q_t_goe_exact: f64,
}

/// Complete Round 3 eigenvector & Born-weight statistics (Metrics E1–E4).
#[derive(Clone, Debug, Serialize)]
pub struct EigenVectorStats {
    pub dim_b: usize,
    pub d_active: usize,
    pub null_kernel_count: usize,
    pub i_start: usize,
    pub i_end: usize,
    pub k_ev: usize,
    pub active_trace_err: f64,
    pub min_p_u: f64,
    pub p2_sum: f64,
    pub p3_sum: f64,
    pub s_geom: f64,
    pub tr_pa_pa_conj: f64,
    pub ipr_raw_mean: f64,
    pub ipr_raw_se_jack: f64,
    pub i2_tilde_mean: f64,
    pub i2_tilde_se_jack: f64,
    pub i2_tilde_inband_mean: Option<f64>,
    pub i2_tilde_inband_se_jack: Option<f64>,
    pub k_ev_inband: Option<usize>,
    pub i3_tilde_mean: f64,
    pub i3_tilde_se_jack: f64,
    pub ds_tilde_mean: f64,
    pub ds_tilde_se_jack: f64,
    pub n_pool: usize,
    pub pool_x_mean: f64,
    pub f_nodal: f64,
    pub f_tail: f64,
    pub ks_gue: f64,
    pub ks_goe: f64,
    pub q_t_mean: f64,
    pub q_t_se_jack: f64,
    pub benchmarks: EigenBenchmarks,
    pub histogram: Option<Vec<PtHistogramBin>>,
}

/// Metric E5: Eigensolver-free exterior bath propagator column statistics.
#[derive(Clone, Debug, Serialize)]
pub struct BathColumnStats {
    pub m_ext: usize,
    pub boundary_dr: usize,
    pub bath_i2_mean: f64,
    pub bath_i2_se_jack: f64,
    pub bath_i2_gue_bench: f64,
    pub bath_i2_goe_bench: f64,
    pub bath_q_t_mean: f64,
    pub bath_q_t_se_jack: f64,
    pub bath_q_t_gue_bench: f64,
    pub bath_q_t_goe_bench: f64,
    pub bath_f_nodal: f64,
    pub bath_f_tail: f64,
    pub bath_f_nodal_gue_bench: f64,
    pub bath_f_nodal_goe_bench: f64,
}

fn mean_and_jack(vals: &[f64]) -> (f64, f64) {
    let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
    let se = if vals.len() >= JACKKNIFE_BLOCKS {
        jackknife_se_contiguous(vals, JACKKNIFE_BLOCKS)
    } else {
        0.0
    };
    (mean, se)
}

/// Core computation for Metrics E1–E4 on a complex eigenvector matrix U (B x B)
/// with eigenvalues `evals` (length B, unsorted or sorted; sorted internally deterministically).
pub fn compute_eigenvector_stats_c64(
    evals: &[f64],
    u_mat: MatRef<'_, c64>,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    export_histogram: bool,
) -> EigenVectorStats {
    let dim_b = evals.len();
    assert_eq!(u_mat.nrows(), dim_b);
    assert_eq!(u_mat.ncols(), dim_b);

    // Sort eigenpairs ascending by (lambda, original column index).
    let mut order: Vec<usize> = (0..dim_b).collect();
    order.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]).then_with(|| a.cmp(&b)));

    let null_kernel_count = order.iter().filter(|&&c| evals[c].abs() < 1e-10).count();
    let active_cols: Vec<usize> = if filter_null_kernel {
        order
            .into_iter()
            .filter(|&c| evals[c].abs() >= 1e-10)
            .collect()
    } else {
        order
    };
    let d_active = active_cols.len();
    assert!(d_active >= 4, "Need at least 4 active eigenstates, got {d_active}");

    // 1. Active subspace geometry: p_u = sum_{k in active} |psi_{k, u}|^2.
    let mut p_u = vec![0.0f64; dim_b];
    for &col in &active_cols {
        for u in 0..dim_b {
            let z = u_mat[(u, col)];
            p_u[u] += z.re * z.re + z.im * z.im;
        }
    }
    let p_sum: f64 = p_u.iter().sum();
    let active_trace_err = (p_sum - (d_active as f64)).abs();
    assert!(
        active_trace_err < 1e-9,
        "Active projector trace error {active_trace_err:e} >= 1e-9 (sum={p_sum}, D_act={d_active})"
    );

    let min_p_u = p_u.iter().copied().fold(f64::INFINITY, f64::min);
    let p2_sum: f64 = p_u.iter().map(|&p| p * p).sum();
    let p3_sum: f64 = p_u.iter().map(|&p| p * p * p).sum();
    let p_ln_p: f64 = p_u
        .iter()
        .filter(|&&p| p > 1e-15)
        .map(|&p| p * p.ln())
        .sum();
    let s_geom = (d_active as f64).ln() - p_ln_p / (d_active as f64);

    // 2. Exact Tr(P_A * conj(P_A)) = ||U_act^T * U_act||_F^2.
    //    When D_act == dim_b, U_act is full unitary so U_act^T * U_act is unitary => ||S||_F^2 = dim_b.
    //    Compute explicitly via Mat multiplication whenever D_act < dim_b (and on small matrices).
    let tr_pa_pa_conj = if d_active == dim_b {
        d_active as f64
    } else {
        let mut u_act = Mat::<c64>::zeros(dim_b, d_active);
        for (j, &col) in active_cols.iter().enumerate() {
            for u in 0..dim_b {
                u_act[(u, j)] = u_mat[(u, col)];
            }
        }
        let s_mat = u_act.transpose() * &u_act;
        drop(u_act);
        let mut frob_sq = 0.0f64;
        for j in 0..d_active {
            for i in 0..d_active {
                let z = s_mat[(i, j)];
                frob_sq += z.re * z.re + z.im * z.im;
            }
        }
        drop(s_mat);
        frob_sq
    };

    // 3. Slice middle 70% bulk of active eigenstates.
    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];
    let k_ev = bulk_cols.len();

    let da_f = d_active as f64;
    let b_f = dim_b as f64;
    let c2_norm = (da_f * (da_f + 1.0)) / p2_sum;
    let c3_norm = (da_f * (da_f + 1.0) * (da_f + 2.0)) / p3_sum;

    // 4. Per-state Metrics E1, E2, E4.
    let mut ipr_raw_vec = Vec::with_capacity(k_ev);
    let mut i2_tilde_vec = Vec::with_capacity(k_ev);
    let mut i3_tilde_vec = Vec::with_capacity(k_ev);
    let mut ds_tilde_vec = Vec::with_capacity(k_ev);
    let mut q_t_vec = Vec::with_capacity(k_ev);
    let mut i2_inband_vec = Vec::new();

    for &col in bulk_cols {
        let mut m4 = 0.0f64;
        let mut m6 = 0.0f64;
        let mut entropy = 0.0f64;
        let mut qt_re = 0.0f64;
        let mut qt_im = 0.0f64;
        for u in 0..dim_b {
            let z = u_mat[(u, col)];
            let w = z.re * z.re + z.im * z.im;
            let w2 = w * w;
            m4 += w2;
            m6 += w2 * w;
            if w > 1e-30 {
                entropy -= w * w.ln();
            }
            // Non-conjugated square z^2 = (re^2 - im^2) + i*(2*re*im)
            qt_re += z.re * z.re - z.im * z.im;
            qt_im += 2.0 * z.re * z.im;
        }
        ipr_raw_vec.push(b_f * m4);
        let i2_val = c2_norm * m4;
        i2_tilde_vec.push(i2_val);
        i3_tilde_vec.push(c3_norm * m6);
        ds_tilde_vec.push(s_geom - entropy);
        q_t_vec.push(qt_re * qt_re + qt_im * qt_im);

        if compute_inband_heff && evals[col].abs() <= CAYLEY_BAND_EDGE {
            i2_inband_vec.push(i2_val);
        }
    }

    let (ipr_raw_mean, ipr_raw_se_jack) = mean_and_jack(&ipr_raw_vec);
    let (i2_tilde_mean, i2_tilde_se_jack) = mean_and_jack(&i2_tilde_vec);
    let (i3_tilde_mean, i3_tilde_se_jack) = mean_and_jack(&i3_tilde_vec);
    let (ds_tilde_mean, ds_tilde_se_jack) = mean_and_jack(&ds_tilde_vec);
    let (q_t_mean, q_t_se_jack) = mean_and_jack(&q_t_vec);

    let (i2_tilde_inband_mean, i2_tilde_inband_se_jack, k_ev_inband) = if compute_inband_heff {
        if i2_inband_vec.is_empty() {
            (None, None, Some(0))
        } else {
            let (m, se) = mean_and_jack(&i2_inband_vec);
            (Some(m), Some(se), Some(i2_inband_vec.len()))
        }
    } else {
        (None, None, None)
    };

    // 5. Metric E3: Pooled capacity-normalized Porter-Thomas law.
    let active_verts: Vec<(usize, f64)> = p_u
        .iter()
        .enumerate()
        .filter(|&(_, &p)| p > 1e-8)
        .map(|(u, &p)| (u, da_f / p))
        .collect();
    let n_pool = k_ev * active_verts.len();
    let mut pool = Vec::with_capacity(n_pool);
    let mut pool_sum = 0.0f64;
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;
    let mut hist_counts = [0usize; PT_HIST_BINS];

    for &col in bulk_cols {
        for &(u, scale_u) in &active_verts {
            let z = u_mat[(u, col)];
            let x = scale_u * (z.re * z.re + z.im * z.im);
            pool.push(x);
            pool_sum += x;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
            if export_histogram && x >= 0.0 && x < PT_HIST_X_MAX {
                let b = ((x / PT_HIST_DX).floor() as usize).min(PT_HIST_BINS - 1);
                hist_counts[b] += 1;
            }
        }
    }

    let pool_x_mean = pool_sum / (n_pool as f64);
    let f_nodal = (nodal_cnt as f64) / (n_pool as f64);
    let f_tail = (tail_cnt as f64) / (n_pool as f64);

    // Exact KS distances against finite-D GUE and GOE CDFs.
    pool.par_sort_unstable_by(f64::total_cmp);
    let goe_cdf = GoeCdfTable::new(d_active);

    let inv_n = 1.0 / (n_pool as f64);
    let (ks_gue, ks_goe) = pool
        .par_iter()
        .enumerate()
        .fold(
            || (0.0f64, 0.0f64),
            |(mg, mo), (i, &x)| {
                let f_lo = (i as f64) * inv_n;
                let f_hi = ((i + 1) as f64) * inv_n;
                let fg = f_gue_exact(x, d_active);
                let dg = (fg - f_lo).abs().max((f_hi - fg).abs());
                let fo = goe_cdf.eval(x);
                let do_ = (fo - f_lo).abs().max((f_hi - fo).abs());
                (mg.max(dg), mo.max(do_))
            },
        )
        .reduce(|| (0.0, 0.0), |(g1, o1), (g2, o2)| (g1.max(g2), o1.max(o2)));
    drop(pool);

    let histogram = if export_histogram {
        let bins: Vec<PtHistogramBin> = (0..PT_HIST_BINS)
            .map(|b| {
                let x_lo = (b as f64) * PT_HIST_DX;
                let x_hi = ((b + 1) as f64) * PT_HIST_DX;
                let x_mid = x_lo + 0.5 * PT_HIST_DX;
                PtHistogramBin {
                    bin_idx: b,
                    x_lo,
                    x_hi,
                    x_mid,
                    count: hist_counts[b],
                    pdf_emp: (hist_counts[b] as f64) / ((n_pool as f64) * PT_HIST_DX),
                    pdf_gue_exact: pdf_gue_exact(x_mid, d_active),
                    pdf_goe_exact: goe_cdf.pdf(x_mid),
                }
            })
            .collect();
        Some(bins)
    } else {
        None
    };

    let benchmarks = EigenBenchmarks {
        i2_gue_exact: 2.0,
        i2_goe_exact: 3.0 * (da_f + 1.0) / (da_f + 2.0),
        ipr_raw_gue_pred: 2.0 * b_f * p2_sum / (da_f * (da_f + 1.0)),
        ipr_raw_goe_pred: 3.0 * b_f * p2_sum / (da_f * (da_f + 2.0)),
        i3_gue_exact: 6.0,
        i3_goe_exact: 15.0 * (da_f + 1.0) / (da_f + 4.0),
        ds_gue_exact: ds_gue_exact(d_active),
        ds_goe_exact: ds_goe_exact(d_active),
        f_nodal_gue_exact: f_gue_exact(PT_NODAL_THRESHOLD, d_active),
        f_nodal_goe_exact: goe_cdf.eval(PT_NODAL_THRESHOLD),
        f_tail_gue_exact: 1.0 - f_gue_exact(PT_TAIL_THRESHOLD, d_active),
        f_tail_goe_exact: 1.0 - goe_cdf.eval(PT_TAIL_THRESHOLD),
        q_t_gue_exact: 2.0 * tr_pa_pa_conj / (da_f * (da_f + 1.0)),
        q_t_goe_exact: 1.0,
    };

    EigenVectorStats {
        dim_b,
        d_active,
        null_kernel_count,
        i_start,
        i_end,
        k_ev,
        active_trace_err,
        min_p_u,
        p2_sum,
        p3_sum,
        s_geom,
        tr_pa_pa_conj,
        ipr_raw_mean,
        ipr_raw_se_jack,
        i2_tilde_mean,
        i2_tilde_se_jack,
        i2_tilde_inband_mean,
        i2_tilde_inband_se_jack,
        k_ev_inband,
        i3_tilde_mean,
        i3_tilde_se_jack,
        ds_tilde_mean,
        ds_tilde_se_jack,
        n_pool,
        pool_x_mean,
        f_nodal,
        f_tail,
        ks_gue,
        ks_goe,
        q_t_mean,
        q_t_se_jack,
        benchmarks,
        histogram,
    }
}

/// Core computation for Metrics E1–E4 on a real eigenvector matrix U (B x B, Control C).
pub fn compute_eigenvector_stats_f64(
    evals: &[f64],
    u_mat: MatRef<'_, f64>,
    filter_null_kernel: bool,
    compute_inband_heff: bool,
    export_histogram: bool,
) -> EigenVectorStats {
    let dim_b = evals.len();
    assert_eq!(u_mat.nrows(), dim_b);
    assert_eq!(u_mat.ncols(), dim_b);

    let mut order: Vec<usize> = (0..dim_b).collect();
    order.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]).then_with(|| a.cmp(&b)));

    let null_kernel_count = order.iter().filter(|&&c| evals[c].abs() < 1e-10).count();
    let active_cols: Vec<usize> = if filter_null_kernel {
        order
            .into_iter()
            .filter(|&c| evals[c].abs() >= 1e-10)
            .collect()
    } else {
        order
    };
    let d_active = active_cols.len();
    assert!(d_active >= 4);

    let mut p_u = vec![0.0f64; dim_b];
    for &col in &active_cols {
        for u in 0..dim_b {
            let v = u_mat[(u, col)];
            p_u[u] += v * v;
        }
    }
    let p_sum: f64 = p_u.iter().sum();
    let active_trace_err = (p_sum - (d_active as f64)).abs();
    assert!(
        active_trace_err < 1e-9,
        "Active projector trace error {active_trace_err:e} >= 1e-9"
    );

    let min_p_u = p_u.iter().copied().fold(f64::INFINITY, f64::min);
    let p2_sum: f64 = p_u.iter().map(|&p| p * p).sum();
    let p3_sum: f64 = p_u.iter().map(|&p| p * p * p).sum();
    let p_ln_p: f64 = p_u
        .iter()
        .filter(|&&p| p > 1e-15)
        .map(|&p| p * p.ln())
        .sum();
    let s_geom = (d_active as f64).ln() - p_ln_p / (d_active as f64);

    // For real orthonormal U_act, U_act^T * U_act = I_{D_act}, so Tr(P_A * conj(P_A)) = D_act identically.
    let tr_pa_pa_conj = d_active as f64;

    let (i_start, i_end) = bulk_slice_indices(d_active);
    let bulk_cols = &active_cols[i_start..=i_end];
    let k_ev = bulk_cols.len();

    let da_f = d_active as f64;
    let b_f = dim_b as f64;
    let c2_norm = (da_f * (da_f + 1.0)) / p2_sum;
    let c3_norm = (da_f * (da_f + 1.0) * (da_f + 2.0)) / p3_sum;

    let mut ipr_raw_vec = Vec::with_capacity(k_ev);
    let mut i2_tilde_vec = Vec::with_capacity(k_ev);
    let mut i3_tilde_vec = Vec::with_capacity(k_ev);
    let mut ds_tilde_vec = Vec::with_capacity(k_ev);
    let mut q_t_vec = Vec::with_capacity(k_ev);
    let mut i2_inband_vec = Vec::new();

    for &col in bulk_cols {
        let mut m4 = 0.0f64;
        let mut m6 = 0.0f64;
        let mut entropy = 0.0f64;
        let mut norm_sq = 0.0f64;
        for u in 0..dim_b {
            let v = u_mat[(u, col)];
            let w = v * v;
            let w2 = w * w;
            norm_sq += w;
            m4 += w2;
            m6 += w2 * w;
            if w > 1e-30 {
                entropy -= w * w.ln();
            }
        }
        ipr_raw_vec.push(b_f * m4);
        let i2_val = c2_norm * m4;
        i2_tilde_vec.push(i2_val);
        i3_tilde_vec.push(c3_norm * m6);
        ds_tilde_vec.push(s_geom - entropy);
        q_t_vec.push(norm_sq * norm_sq);

        if compute_inband_heff && evals[col].abs() <= CAYLEY_BAND_EDGE {
            i2_inband_vec.push(i2_val);
        }
    }

    let (ipr_raw_mean, ipr_raw_se_jack) = mean_and_jack(&ipr_raw_vec);
    let (i2_tilde_mean, i2_tilde_se_jack) = mean_and_jack(&i2_tilde_vec);
    let (i3_tilde_mean, i3_tilde_se_jack) = mean_and_jack(&i3_tilde_vec);
    let (ds_tilde_mean, ds_tilde_se_jack) = mean_and_jack(&ds_tilde_vec);
    let (q_t_mean, q_t_se_jack) = mean_and_jack(&q_t_vec);

    let (i2_tilde_inband_mean, i2_tilde_inband_se_jack, k_ev_inband) = if compute_inband_heff {
        if i2_inband_vec.is_empty() {
            (None, None, Some(0))
        } else {
            let (m, se) = mean_and_jack(&i2_inband_vec);
            (Some(m), Some(se), Some(i2_inband_vec.len()))
        }
    } else {
        (None, None, None)
    };

    let active_verts: Vec<(usize, f64)> = p_u
        .iter()
        .enumerate()
        .filter(|&(_, &p)| p > 1e-8)
        .map(|(u, &p)| (u, da_f / p))
        .collect();
    let n_pool = k_ev * active_verts.len();
    let mut pool = Vec::with_capacity(n_pool);
    let mut pool_sum = 0.0f64;
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;
    let mut hist_counts = [0usize; PT_HIST_BINS];

    for &col in bulk_cols {
        for &(u, scale_u) in &active_verts {
            let v = u_mat[(u, col)];
            let x = scale_u * (v * v);
            pool.push(x);
            pool_sum += x;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
            if export_histogram && x >= 0.0 && x < PT_HIST_X_MAX {
                let b = ((x / PT_HIST_DX).floor() as usize).min(PT_HIST_BINS - 1);
                hist_counts[b] += 1;
            }
        }
    }

    let pool_x_mean = pool_sum / (n_pool as f64);
    let f_nodal = (nodal_cnt as f64) / (n_pool as f64);
    let f_tail = (tail_cnt as f64) / (n_pool as f64);

    pool.par_sort_unstable_by(f64::total_cmp);
    let goe_cdf = GoeCdfTable::new(d_active);

    let inv_n = 1.0 / (n_pool as f64);
    let (ks_gue, ks_goe) = pool
        .par_iter()
        .enumerate()
        .fold(
            || (0.0f64, 0.0f64),
            |(mg, mo), (i, &x)| {
                let f_lo = (i as f64) * inv_n;
                let f_hi = ((i + 1) as f64) * inv_n;
                let fg = f_gue_exact(x, d_active);
                let dg = (fg - f_lo).abs().max((f_hi - fg).abs());
                let fo = goe_cdf.eval(x);
                let do_ = (fo - f_lo).abs().max((f_hi - fo).abs());
                (mg.max(dg), mo.max(do_))
            },
        )
        .reduce(|| (0.0, 0.0), |(g1, o1), (g2, o2)| (g1.max(g2), o1.max(o2)));
    drop(pool);

    let histogram = if export_histogram {
        let bins: Vec<PtHistogramBin> = (0..PT_HIST_BINS)
            .map(|b| {
                let x_lo = (b as f64) * PT_HIST_DX;
                let x_hi = ((b + 1) as f64) * PT_HIST_DX;
                let x_mid = x_lo + 0.5 * PT_HIST_DX;
                PtHistogramBin {
                    bin_idx: b,
                    x_lo,
                    x_hi,
                    x_mid,
                    count: hist_counts[b],
                    pdf_emp: (hist_counts[b] as f64) / ((n_pool as f64) * PT_HIST_DX),
                    pdf_gue_exact: pdf_gue_exact(x_mid, d_active),
                    pdf_goe_exact: goe_cdf.pdf(x_mid),
                }
            })
            .collect();
        Some(bins)
    } else {
        None
    };

    let benchmarks = EigenBenchmarks {
        i2_gue_exact: 2.0,
        i2_goe_exact: 3.0 * (da_f + 1.0) / (da_f + 2.0),
        ipr_raw_gue_pred: 2.0 * b_f * p2_sum / (da_f * (da_f + 1.0)),
        ipr_raw_goe_pred: 3.0 * b_f * p2_sum / (da_f * (da_f + 2.0)),
        i3_gue_exact: 6.0,
        i3_goe_exact: 15.0 * (da_f + 1.0) / (da_f + 4.0),
        ds_gue_exact: ds_gue_exact(d_active),
        ds_goe_exact: ds_goe_exact(d_active),
        f_nodal_gue_exact: f_gue_exact(PT_NODAL_THRESHOLD, d_active),
        f_nodal_goe_exact: goe_cdf.eval(PT_NODAL_THRESHOLD),
        f_tail_gue_exact: 1.0 - f_gue_exact(PT_TAIL_THRESHOLD, d_active),
        f_tail_goe_exact: 1.0 - goe_cdf.eval(PT_TAIL_THRESHOLD),
        q_t_gue_exact: 2.0 * tr_pa_pa_conj / (da_f * (da_f + 1.0)),
        q_t_goe_exact: 1.0,
    };

    EigenVectorStats {
        dim_b,
        d_active,
        null_kernel_count,
        i_start,
        i_end,
        k_ev,
        active_trace_err,
        min_p_u,
        p2_sum,
        p3_sum,
        s_geom,
        tr_pa_pa_conj,
        ipr_raw_mean,
        ipr_raw_se_jack,
        i2_tilde_mean,
        i2_tilde_se_jack,
        i2_tilde_inband_mean,
        i2_tilde_inband_se_jack,
        k_ev_inband,
        i3_tilde_mean,
        i3_tilde_se_jack,
        ds_tilde_mean,
        ds_tilde_se_jack,
        n_pool,
        pool_x_mean,
        f_nodal,
        f_tail,
        ks_gue,
        ks_goe,
        q_t_mean,
        q_t_se_jack,
        benchmarks,
        histogram,
    }
}

/// Metric E5: Eigensolver-free exterior bath propagator Born test on complex columns X_bdry (M x |dR|).
pub fn compute_bath_stats_c64(x_bdry: MatRef<'_, c64>) -> BathColumnStats {
    let m_ext = x_bdry.nrows();
    let b_len = x_bdry.ncols();
    let mf = m_ext as f64;

    let mut i2_cols = Vec::with_capacity(b_len);
    let mut qt_cols = Vec::with_capacity(b_len);
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;

    for bi in 0..b_len {
        let mut norm2 = 0.0f64;
        for e in 0..m_ext {
            let z = x_bdry[(e, bi)];
            norm2 += z.re * z.re + z.im * z.im;
        }
        assert!(norm2 > 0.0, "Zero bath column bi={bi}");
        let inv_norm2 = 1.0 / norm2;
        let mut m4 = 0.0f64;
        let mut qt_re = 0.0f64;
        let mut qt_im = 0.0f64;
        for e in 0..m_ext {
            let z = x_bdry[(e, bi)];
            let w = (z.re * z.re + z.im * z.im) * inv_norm2;
            m4 += w * w;
            let x = mf * w;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
            qt_re += (z.re * z.re - z.im * z.im) * inv_norm2;
            qt_im += (2.0 * z.re * z.im) * inv_norm2;
        }
        i2_cols.push(mf * m4);
        qt_cols.push(qt_re * qt_re + qt_im * qt_im);
    }

    let (bath_i2_mean, bath_i2_se_jack) = mean_and_jack(&i2_cols);
    let (bath_q_t_mean, bath_q_t_se_jack) = mean_and_jack(&qt_cols);
    let total_entries = (b_len * m_ext) as f64;
    let goe_cdf = GoeCdfTable::new(m_ext);

    BathColumnStats {
        m_ext,
        boundary_dr: b_len,
        bath_i2_mean,
        bath_i2_se_jack,
        bath_i2_gue_bench: 2.0 * mf / (mf + 1.0),
        bath_i2_goe_bench: 3.0 * mf / (mf + 2.0),
        bath_q_t_mean,
        bath_q_t_se_jack,
        bath_q_t_gue_bench: 2.0 / (mf + 1.0),
        bath_q_t_goe_bench: 1.0,
        bath_f_nodal: (nodal_cnt as f64) / total_entries,
        bath_f_tail: (tail_cnt as f64) / total_entries,
        bath_f_nodal_gue_bench: f_gue_exact(PT_NODAL_THRESHOLD, m_ext),
        bath_f_nodal_goe_bench: goe_cdf.eval(PT_NODAL_THRESHOLD),
    }
}

/// Metric E5: Eigensolver-free exterior bath propagator Born test on real columns X_bdry (M x |dR|).
pub fn compute_bath_stats_f64(x_bdry: MatRef<'_, f64>) -> BathColumnStats {
    let m_ext = x_bdry.nrows();
    let b_len = x_bdry.ncols();
    let mf = m_ext as f64;

    let mut i2_cols = Vec::with_capacity(b_len);
    let mut qt_cols = Vec::with_capacity(b_len);
    let mut nodal_cnt = 0usize;
    let mut tail_cnt = 0usize;

    for bi in 0..b_len {
        let mut norm2 = 0.0f64;
        for e in 0..m_ext {
            let v = x_bdry[(e, bi)];
            norm2 += v * v;
        }
        assert!(norm2 > 0.0, "Zero real bath column bi={bi}");
        let inv_norm2 = 1.0 / norm2;
        let mut m4 = 0.0f64;
        for e in 0..m_ext {
            let v = x_bdry[(e, bi)];
            let w = (v * v) * inv_norm2;
            m4 += w * w;
            let x = mf * w;
            if x < PT_NODAL_THRESHOLD {
                nodal_cnt += 1;
            }
            if x > PT_TAIL_THRESHOLD {
                tail_cnt += 1;
            }
        }
        i2_cols.push(mf * m4);
        qt_cols.push(1.0);
    }

    let (bath_i2_mean, bath_i2_se_jack) = mean_and_jack(&i2_cols);
    let (bath_q_t_mean, bath_q_t_se_jack) = mean_and_jack(&qt_cols);
    let total_entries = (b_len * m_ext) as f64;
    let goe_cdf = GoeCdfTable::new(m_ext);

    BathColumnStats {
        m_ext,
        boundary_dr: b_len,
        bath_i2_mean,
        bath_i2_se_jack,
        bath_i2_gue_bench: 2.0 * mf / (mf + 1.0),
        bath_i2_goe_bench: 3.0 * mf / (mf + 2.0),
        bath_q_t_mean,
        bath_q_t_se_jack,
        bath_q_t_gue_bench: 2.0 / (mf + 1.0),
        bath_q_t_goe_bench: 1.0,
        bath_f_nodal: (nodal_cnt as f64) / total_entries,
        bath_f_tail: (tail_cnt as f64) / total_entries,
        bath_f_nodal_gue_bench: f_gue_exact(PT_NODAL_THRESHOLD, m_ext),
        bath_f_nodal_goe_bench: goe_cdf.eval(PT_NODAL_THRESHOLD),
    }
}
```

### `src/round3/fold_evd.rs` (653 lines, SHA-256: `8dcfb6d9368b71766b9e1f7fb35174d93345ef38b06efb4a2dfadd02adf9e1a6`)

```rust
use std::time::Instant;

use faer::linalg::solvers::Solve;
use faer::{c64, Mat, MatRef, Side};
use incommensurate_cut_experiment::group::{CutPartition, GenId, WeightScheme};
use incommensurate_cut_experiment::schur::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use rayon::prelude::*;

use super::eigen_stats::{
    compute_bath_stats_c64, compute_bath_stats_f64, compute_eigenvector_stats_c64,
    compute_eigenvector_stats_f64, BathColumnStats, EigenVectorStats,
};

/// Strict EVD reconstruction and orthonormality tolerances.
pub const MAX_EVD_RECON_RESIDUAL: f64 = 1e-11;
pub const MAX_EVD_ORTHO_ERROR: f64 = 1e-11;

/// Full output of one Schur-complement fold + E5 bath test + full EVD on Sigma_dR and H_eff.
pub struct Round3FoldOutput {
    pub m: usize,
    pub boundary_size: usize,
    pub cut_edge_count: usize,
    pub solver_rel_residual: f64,
    pub sigma_pre_sym_max_asym: f64,
    pub heff_pre_sym_max_asym: f64,
    pub sigma_evd_recon_res: f64,
    pub sigma_evd_ortho_err: f64,
    pub heff_evd_recon_res: f64,
    pub heff_evd_ortho_err: f64,
    pub sigma_eigenvalues: Vec<f64>,
    pub heff_eigenvalues: Vec<f64>,
    pub sigma_stats: EigenVectorStats,
    pub heff_stats: EigenVectorStats,
    pub bath_stats: BathColumnStats,
    pub factor_solve_seconds: f64,
    pub sigma_evd_seconds: f64,
    pub heff_evd_seconds: f64,
}

/// Dispatch Schur fold + E5 bath + full EVD for either PSL(2, F_q) or PSL(2, Z/mZ)
/// given the graph's 6-regular neighbor table, half-cut partition, and weight scheme.
pub fn schur_fold_full_evd(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
    match scheme {
        WeightScheme::Chiral => {
            schur_fold_full_evd_c64(neighbors, cut, scheme, export_sigma_hist)
        }
        WeightScheme::Real => schur_fold_full_evd_f64(neighbors, cut, export_sigma_hist),
    }
}

/// Verify ||A * U - U * diag(lambda)||_F / ||A||_F and ||U^H * U - I||_F for complex Hermitian EVD.
pub fn verify_evd_c64(a: MatRef<'_, c64>, u: MatRef<'_, c64>, evals: &[f64]) -> (f64, f64) {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    assert_eq!(n, u.nrows());
    assert_eq!(n, u.ncols());
    assert_eq!(n, evals.len());

    let mut a_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = a[(i, j)];
            a_frob_sq += z.re * z.re + z.im * z.im;
        }
    }
    let a_frob = a_frob_sq.sqrt();
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_c64");

    let au = a * u;
    let mut recon_sq = 0.0f64;
    for j in 0..n {
        let lam = evals[j];
        for i in 0..n {
            let z = au[(i, j)];
            let uj = u[(i, j)];
            let dr = z.re - uj.re * lam;
            let di = z.im - uj.im * lam;
            recon_sq += dr * dr + di * di;
        }
    }
    drop(au);
    let recon_res = recon_sq.sqrt() / a_frob;

    let uhu = u.adjoint() * u;
    let mut ortho_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = uhu[(i, j)];
            let dr = if i == j { z.re - 1.0 } else { z.re };
            let di = z.im;
            ortho_sq += dr * dr + di * di;
        }
    }
    drop(uhu);
    let ortho_err = ortho_sq.sqrt();

    assert!(
        recon_res < MAX_EVD_RECON_RESIDUAL,
        "Complex EVD reconstruction residual {recon_res:e} >= {MAX_EVD_RECON_RESIDUAL:e}"
    );
    assert!(
        ortho_err < MAX_EVD_ORTHO_ERROR,
        "Complex EVD orthonormality error {ortho_err:e} >= {MAX_EVD_ORTHO_ERROR:e}"
    );
    (recon_res, ortho_err)
}

/// Verify ||A * U - U * diag(lambda)||_F / ||A||_F and ||U^T * U - I||_F for real symmetric EVD.
pub fn verify_evd_f64(a: MatRef<'_, f64>, u: MatRef<'_, f64>, evals: &[f64]) -> (f64, f64) {
    let n = a.nrows();
    assert_eq!(n, a.ncols());
    assert_eq!(n, u.nrows());
    assert_eq!(n, u.ncols());
    assert_eq!(n, evals.len());

    let mut a_frob_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let v = a[(i, j)];
            a_frob_sq += v * v;
        }
    }
    let a_frob = a_frob_sq.sqrt();
    assert!(a_frob > 0.0, "Zero matrix passed to verify_evd_f64");

    let au = a * u;
    let mut recon_sq = 0.0f64;
    for j in 0..n {
        let lam = evals[j];
        for i in 0..n {
            let d = au[(i, j)] - u[(i, j)] * lam;
            recon_sq += d * d;
        }
    }
    drop(au);
    let recon_res = recon_sq.sqrt() / a_frob;

    let utu = u.transpose() * u;
    let mut ortho_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let v = utu[(i, j)];
            let d = if i == j { v - 1.0 } else { v };
            ortho_sq += d * d;
        }
    }
    drop(utu);
    let ortho_err = ortho_sq.sqrt();

    assert!(
        recon_res < MAX_EVD_RECON_RESIDUAL,
        "Real EVD reconstruction residual {recon_res:e} >= {MAX_EVD_RECON_RESIDUAL:e}"
    );
    assert!(
        ortho_err < MAX_EVD_ORTHO_ERROR,
        "Real EVD orthonormality error {ortho_err:e} >= {MAX_EVD_ORTHO_ERROR:e}"
    );
    (recon_res, ortho_err)
}

fn schur_fold_full_evd_c64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
    let t_fold = Instant::now();
    let m = cut.m();

    let mut h_rr_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut h_ee_rows: Vec<Vec<(usize, c64)>> = vec![Vec::new(); m];
    let mut dr_local_indices: Vec<usize> = Vec::new();
    let mut h_re_bdry_rows: Vec<Vec<(usize, c64)>> = Vec::new();
    let mut cut_edge_count: usize = 0;

    for i_r in 0..m {
        let u = cut.r_verts[i_r];
        let mut to_e: Vec<(usize, c64)> = Vec::new();
        for &(v, gen) in &neighbors[u] {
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
        for &(v, gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push((cut.pos_in_side[v], scheme.weight_c64(gen)));
            }
        }
    }

    let b_len = dr_local_indices.len();

    // 1. Factorize A = H_EE - 0.5 I via Hermitian Bunch-Kaufman.
    let mut a_ee = Mat::<c64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = c64::new(-E0_SHIFT, 0.0);
        for &(j_e, w) in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = w;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    // 2. Solve (H_EE - 0.5 I) * X_bdry = H_ER_bdry with conditional iterative refinement.
    let mut x_bdry = Mat::<c64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &(j_e, w) in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = w.conj();
        }
    }
    factor.solve_in_place(&mut x_bdry);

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
        "Chiral linear solver residual {} >= {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // 3. Metric E5: Eigensolver-free exterior bath propagator column stats directly on X_bdry.
    let bath_stats = compute_bath_stats_c64(x_bdry.as_ref());

    // 4. Construct Sigma_dR = H_RE_bdry * X_bdry, then drop X_bdry immediately.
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
    let sigma_pre_sym_max_asym = symmetrize_hermitian_c64(&mut sigma_dr);

    // 5. Construct H_eff = H_RR - embed(Sigma_dR).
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

    // 6. Full Hermitian EVD on Sigma_dR, verify residuals, extract E1-E4, drop immediately.
    let t_sig = Instant::now();
    let evd_sig = sigma_dr
        .self_adjoint_eigen(Side::Lower)
        .expect("Full Hermitian EVD failed for Sigma_dR");
    let sig_evals_raw: Vec<f64> = evd_sig.S().column_vector().iter().map(|z| z.re).collect();
    let (sigma_evd_recon_res, sigma_evd_ortho_err) =
        verify_evd_c64(sigma_dr.as_ref(), evd_sig.U(), &sig_evals_raw);
    drop(sigma_dr);

    let sigma_stats = compute_eigenvector_stats_c64(
        &sig_evals_raw,
        evd_sig.U(),
        true,
        false,
        export_sigma_hist,
    );
    drop(evd_sig);
    let mut sigma_eigenvalues = sig_evals_raw;
    sigma_eigenvalues.sort_by(f64::total_cmp);
    let sigma_evd_seconds = t_sig.elapsed().as_secs_f64();

    // 7. Full Hermitian EVD on H_eff, verify residuals, extract E1-E4, drop immediately.
    let t_heff = Instant::now();
    let evd_heff = h_eff
        .self_adjoint_eigen(Side::Lower)
        .expect("Full Hermitian EVD failed for H_eff");
    let heff_evals_raw: Vec<f64> = evd_heff.S().column_vector().iter().map(|z| z.re).collect();
    let (heff_evd_recon_res, heff_evd_ortho_err) =
        verify_evd_c64(h_eff.as_ref(), evd_heff.U(), &heff_evals_raw);
    drop(h_eff);

    let heff_stats = compute_eigenvector_stats_c64(
        &heff_evals_raw,
        evd_heff.U(),
        false,
        true,
        false,
    );
    drop(evd_heff);
    let mut heff_eigenvalues = heff_evals_raw;
    heff_eigenvalues.sort_by(f64::total_cmp);
    let heff_evd_seconds = t_heff.elapsed().as_secs_f64();

    Round3FoldOutput {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_evd_recon_res,
        sigma_evd_ortho_err,
        heff_evd_recon_res,
        heff_evd_ortho_err,
        sigma_eigenvalues,
        heff_eigenvalues,
        sigma_stats,
        heff_stats,
        bath_stats,
        factor_solve_seconds,
        sigma_evd_seconds,
        heff_evd_seconds,
    }
}

fn schur_fold_full_evd_f64(
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    export_sigma_hist: bool,
) -> Round3FoldOutput {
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
        for &(v, _gen) in &neighbors[u] {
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
        for &(v, _gen) in &neighbors[u] {
            if !cut.is_in_r[v] {
                h_ee_rows[i_e].push(cut.pos_in_side[v]);
            }
        }
    }

    let b_len = dr_local_indices.len();

    let mut a_ee = Mat::<f64>::zeros(m, m);
    for i_e in 0..m {
        a_ee[(i_e, i_e)] = -E0_SHIFT;
        for &j_e in &h_ee_rows[i_e] {
            a_ee[(i_e, j_e)] = 1.0;
        }
    }
    let factor = a_ee.lblt(Side::Lower);
    drop(a_ee);

    let mut x_bdry = Mat::<f64>::zeros(m, b_len);
    for bi in 0..b_len {
        for &j_e in &h_re_bdry_rows[bi] {
            x_bdry[(j_e, bi)] = 1.0;
        }
    }
    factor.solve_in_place(&mut x_bdry);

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
        "Real linear solver residual {} >= {}",
        solver_rel_residual,
        MAX_SOLVER_RESIDUAL
    );

    // Metric E5 directly on X_bdry before dropping.
    let bath_stats = compute_bath_stats_f64(x_bdry.as_ref());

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

    // Full symmetric EVD on Sigma_dR.
    let t_sig = Instant::now();
    let evd_sig = sigma_dr
        .self_adjoint_eigen(Side::Lower)
        .expect("Full symmetric EVD failed for Sigma_dR");
    let sig_evals_raw: Vec<f64> = evd_sig.S().column_vector().iter().copied().collect();
    let (sigma_evd_recon_res, sigma_evd_ortho_err) =
        verify_evd_f64(sigma_dr.as_ref(), evd_sig.U(), &sig_evals_raw);
    drop(sigma_dr);

    let sigma_stats = compute_eigenvector_stats_f64(
        &sig_evals_raw,
        evd_sig.U(),
        true,
        false,
        export_sigma_hist,
    );
    drop(evd_sig);
    let mut sigma_eigenvalues = sig_evals_raw;
    sigma_eigenvalues.sort_by(f64::total_cmp);
    let sigma_evd_seconds = t_sig.elapsed().as_secs_f64();

    // Full symmetric EVD on H_eff.
    let t_heff = Instant::now();
    let evd_heff = h_eff
        .self_adjoint_eigen(Side::Lower)
        .expect("Full symmetric EVD failed for H_eff");
    let heff_evals_raw: Vec<f64> = evd_heff.S().column_vector().iter().copied().collect();
    let (heff_evd_recon_res, heff_evd_ortho_err) =
        verify_evd_f64(h_eff.as_ref(), evd_heff.U(), &heff_evals_raw);
    drop(h_eff);

    let heff_stats = compute_eigenvector_stats_f64(
        &heff_evals_raw,
        evd_heff.U(),
        false,
        true,
        false,
    );
    drop(evd_heff);
    let mut heff_eigenvalues = heff_evals_raw;
    heff_eigenvalues.sort_by(f64::total_cmp);
    let heff_evd_seconds = t_heff.elapsed().as_secs_f64();

    Round3FoldOutput {
        m,
        boundary_size: b_len,
        cut_edge_count,
        solver_rel_residual,
        sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym,
        sigma_evd_recon_res,
        sigma_evd_ortho_err,
        heff_evd_recon_res,
        heff_evd_ortho_err,
        sigma_eigenvalues,
        heff_eigenvalues,
        sigma_stats,
        heff_stats,
        bath_stats,
        factor_solve_seconds,
        sigma_evd_seconds,
        heff_evd_seconds,
    }
}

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

### `src/bin/round3.rs` (419 lines, SHA-256: `279519c7a983d5a1dfca70b37878a891085d88ca429f870960fe8985b39dc1b1`)

```rust
#[allow(dead_code)]
#[path = "../round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../round3/mod.rs"]
mod round3;

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use incommensurate_cut_experiment::group::{
    algebraic_borel_cut, incommensurate_cut, CutPartition, GenId, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::schur::{E0_SHIFT, MAX_SOLVER_RESIDUAL};
use round2::composite::{composite_cut_psl, composite_cut_ring, CompositeRingGraph};
use round3::eigen_stats::{
    BathColumnStats, EigenVectorStats, CAYLEY_BAND_EDGE, PT_HIST_BINS, PT_HIST_DX,
    PT_NODAL_THRESHOLD, PT_TAIL_THRESHOLD,
};
use round3::fold_evd::{
    schur_fold_full_evd, MAX_EVD_ORTHO_ERROR, MAX_EVD_RECON_RESIDUAL,
};
use serde::Serialize;

const TRACK1_PRIMES: [u32; 4] = [13, 17, 19, 23];
const TRACK2_MODULI: [u32; 3] = [16, 20, 24];

#[derive(Clone, Debug, Serialize)]
struct Round3Metadata {
    experiment_name: String,
    track1_primes: Vec<u32>,
    track2_composite_moduli: Vec<u32>,
    e0_shift: f64,
    cayley_band_edge: f64,
    pt_nodal_threshold: f64,
    pt_tail_threshold: f64,
    pt_hist_bins: usize,
    pt_hist_dx: f64,
    max_solver_residual_threshold: f64,
    max_evd_recon_threshold: f64,
    max_evd_ortho_threshold: f64,
    total_wall_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round3FoldRecord {
    track: String,
    group_label: String,
    modulus: u32,
    condition: String,
    n: usize,
    m: usize,
    boundary_dr: usize,
    cut_edges: usize,
    solver_rel_residual: f64,
    sigma_pre_sym_max_asym: f64,
    heff_pre_sym_max_asym: f64,
    sigma_evd_recon_res: f64,
    sigma_evd_ortho_err: f64,
    heff_evd_recon_res: f64,
    heff_evd_ortho_err: f64,
    sigma_stats: EigenVectorStats,
    heff_stats: EigenVectorStats,
    bath_stats: BathColumnStats,
    factor_solve_seconds: f64,
    sigma_evd_seconds: f64,
    heff_evd_seconds: f64,
    total_fold_seconds: f64,
}

#[derive(Clone, Debug, Serialize)]
struct Round3Output {
    metadata: Round3Metadata,
    folds: Vec<Round3FoldRecord>,
}

fn fmt_opt(v: Option<f64>, prec: usize) -> String {
    match v {
        Some(x) if x.is_finite() => format!("{x:.prec$}"),
        _ => String::new(),
    }
}

fn run_one_fold(
    folds: &mut Vec<Round3FoldRecord>,
    track: &str,
    group_label: &str,
    modulus: u32,
    condition: &str,
    n: usize,
    neighbors: &[[(usize, GenId); 6]],
    cut: &CutPartition,
    scheme: WeightScheme,
    export_sigma_hist: bool,
) {
    let out = schur_fold_full_evd(neighbors, cut, scheme, export_sigma_hist);
    let total_fold_seconds = out.factor_solve_seconds + out.sigma_evd_seconds + out.heff_evd_seconds;

    let s = &out.sigma_stats;
    let h = &out.heff_stats;
    let b = &out.bath_stats;
    let inb = h
        .i2_tilde_inband_mean
        .map(|v| format!("{v:.4}"))
        .unwrap_or_else(|| "N/A".to_string());

    println!(
        "  {:<12} | {:<13} | Sigma_dR (B={:>4}, D_act={:>4}, min_p={:.3}) | I2={:.4}±{:.4} I3={:.3}±{:.3} dS={:.4}±{:.4} | nod={:.4} tail={:.4} KS(U/O)=({:.4}/{:.4}) | Q_T={:.5} (pred={:.5}) | evd=({:.1e},{:.1e}) | t={:.2}s",
        group_label,
        condition,
        s.dim_b,
        s.d_active,
        s.min_p_u,
        s.i2_tilde_mean,
        s.i2_tilde_se_jack,
        s.i3_tilde_mean,
        s.i3_tilde_se_jack,
        s.ds_tilde_mean,
        s.ds_tilde_se_jack,
        s.f_nodal,
        s.f_tail,
        s.ks_gue,
        s.ks_goe,
        s.q_t_mean,
        s.benchmarks.q_t_gue_exact,
        out.sigma_evd_recon_res,
        out.sigma_evd_ortho_err,
        out.sigma_evd_seconds
    );
    println!(
        "  {:<12} | {:<13} | H_eff    (M={:>4})                      | I2={:.4}±{:.4} (inb={}) I3={:.3}±{:.3} dS={:.4}±{:.4} | nod={:.4} tail={:.4} KS(U/O)=({:.4}/{:.4}) | Q_T={:.5} | evd=({:.1e},{:.1e}) | t={:.2}s",
        group_label,
        condition,
        h.dim_b,
        h.i2_tilde_mean,
        h.i2_tilde_se_jack,
        inb,
        h.i3_tilde_mean,
        h.i3_tilde_se_jack,
        h.ds_tilde_mean,
        h.ds_tilde_se_jack,
        h.f_nodal,
        h.f_tail,
        h.ks_gue,
        h.ks_goe,
        h.q_t_mean,
        out.heff_evd_recon_res,
        out.heff_evd_ortho_err,
        out.heff_evd_seconds
    );
    println!(
        "  {:<12} | {:<13} | E5 Bath  (M={:>4}, |dR|={:>4})          | bath_I2={:.4}±{:.4} | bath_nod={:.4} bath_tail={:.4} | bath_Q_T={:.5} | res={:.2e} | fold_t={:.2}s",
        group_label,
        condition,
        b.m_ext,
        b.boundary_dr,
        b.bath_i2_mean,
        b.bath_i2_se_jack,
        b.bath_f_nodal,
        b.bath_f_tail,
        b.bath_q_t_mean,
        out.solver_rel_residual,
        out.factor_solve_seconds
    );

    folds.push(Round3FoldRecord {
        track: track.to_string(),
        group_label: group_label.to_string(),
        modulus,
        condition: condition.to_string(),
        n,
        m: out.m,
        boundary_dr: out.boundary_size,
        cut_edges: out.cut_edge_count,
        solver_rel_residual: out.solver_rel_residual,
        sigma_pre_sym_max_asym: out.sigma_pre_sym_max_asym,
        heff_pre_sym_max_asym: out.heff_pre_sym_max_asym,
        sigma_evd_recon_res: out.sigma_evd_recon_res,
        sigma_evd_ortho_err: out.sigma_evd_ortho_err,
        heff_evd_recon_res: out.heff_evd_recon_res,
        heff_evd_ortho_err: out.heff_evd_ortho_err,
        sigma_stats: out.sigma_stats,
        heff_stats: out.heff_stats,
        bath_stats: out.bath_stats,
        factor_solve_seconds: out.factor_solve_seconds,
        sigma_evd_seconds: out.sigma_evd_seconds,
        heff_evd_seconds: out.heff_evd_seconds,
        total_fold_seconds,
    });
}

fn write_obs_csv_row(
    w: &mut BufWriter<File>,
    f: &Round3FoldRecord,
    obs_name: &str,
    s: &EigenVectorStats,
    evd_recon: f64,
    evd_ortho: f64,
    evd_secs: f64,
) {
    let bm = &s.benchmarks;
    writeln!(
        w,
        "{},{},{},{},{},{},{},{},{},{},{:.6},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{},{},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.3e},{:.3e},{:.3e},{:.4}",
        f.track,
        f.group_label,
        f.modulus,
        f.condition,
        obs_name,
        f.n,
        f.m,
        s.dim_b,
        s.d_active,
        s.null_kernel_count,
        s.min_p_u,
        s.ipr_raw_mean,
        s.ipr_raw_se_jack,
        bm.ipr_raw_gue_pred,
        bm.ipr_raw_goe_pred,
        s.i2_tilde_mean,
        s.i2_tilde_se_jack,
        bm.i2_gue_exact,
        bm.i2_goe_exact,
        fmt_opt(s.i2_tilde_inband_mean, 8),
        fmt_opt(s.i2_tilde_inband_se_jack, 8),
        s.k_ev_inband.map(|v| v.to_string()).unwrap_or_default(),
        s.i3_tilde_mean,
        s.i3_tilde_se_jack,
        bm.i3_gue_exact,
        bm.i3_goe_exact,
        s.ds_tilde_mean,
        s.ds_tilde_se_jack,
        bm.ds_gue_exact,
        bm.ds_goe_exact,
        s.pool_x_mean,
        s.f_nodal,
        s.f_tail,
        s.ks_gue,
        s.ks_goe,
        s.q_t_mean,
        s.q_t_se_jack,
        bm.q_t_gue_exact,
        f.solver_rel_residual,
        evd_recon,
        evd_ortho,
        evd_secs
    )
    .unwrap();
}

fn main() {
    let total_t0 = Instant::now();
    println!("========================================================================================================================");
    println!("Incommensurate-Cut Conjecture (Conjecture 1) — Round 3 Eigenvector, Born-Weight & Porter-Thomas Falsification Experiment");
    println!("  Track 1: PSL(2, F_q), q in {:?} (B_alg, C_real_inc, D_chiral_inc) + q=23 Composite-Key (C_comp_key, D_comp_key)", TRACK1_PRIMES);
    println!("  Track 2: Prime-Free Composite Ring Ladder PSL(2, Z/mZ), m in {:?} (C_comp_ring, D_comp_ring)", TRACK2_MODULI);
    println!("  Observables: Sigma_dR (active |lambda|>=1e-10), H_eff (full 70% bulk + in-band |lambda|<=2*sqrt(5)), E5 Bath X columns");
    println!("  Shift E_0 = {E0_SHIFT}; Nodal x < {PT_NODAL_THRESHOLD}; Tail x > {PT_TAIL_THRESHOLD}; Zero PRNGs.");
    println!("========================================================================================================================");

    let mut folds: Vec<Round3FoldRecord> = Vec::new();

    // =========================================================================
    // TRACK 1: PSL(2, F_q)
    // =========================================================================
    println!("\n=== TRACK 1: PSL(2, F_q) Eigenvector & Bath Sweep ===");
    for &q in &TRACK1_PRIMES {
        let g = PslGraph::new(q);
        let n = g.n();
        let label = format!("PSL(2,F_{q})");
        println!("\n--- Prime q = {q} (N = {n}, M = {}) ---", n / 2);

        let cut_alg = algebraic_borel_cut(&g);
        let cut_inc = incommensurate_cut(&g);

        // Control B: Algebraic Borel cut (Chiral)
        run_one_fold(&mut folds, "track1_prime_field", &label, q, "B_alg", n, &g.neighbors, &cut_alg, WeightScheme::Chiral, false);

        // Control C: Real incommensurate cut
        run_one_fold(&mut folds, "track1_prime_field", &label, q, "C_real_inc", n, &g.neighbors, &cut_inc, WeightScheme::Real, q == 23);

        // Test D: Chiral incommensurate cut
        run_one_fold(&mut folds, "track1_prime_field", &label, q, "D_chiral_inc", n, &g.neighbors, &cut_inc, WeightScheme::Chiral, q == 23);

        // Composite Cut-Key Control at q = 23
        if q == 23 {
            println!("  --- q = 23 Composite Cut-Key Control S_comp(x) = 4a + 6b + 8c + 9d ---");
            let cut_comp = composite_cut_psl(&g);
            run_one_fold(&mut folds, "track1_comp_key", &label, q, "C_comp_key", n, &g.neighbors, &cut_comp, WeightScheme::Real, true);
            run_one_fold(&mut folds, "track1_comp_key", &label, q, "D_comp_key", n, &g.neighbors, &cut_comp, WeightScheme::Chiral, true);
        }
    }

    // =========================================================================
    // TRACK 2: 100% Prime-Free Composite Ring Ladder PSL(2, Z / mZ)
    // =========================================================================
    println!("\n=== TRACK 2: Zero-Prime Composite Ring Ladder PSL(2, Z / mZ) ===");
    for &m in &TRACK2_MODULI {
        let g = CompositeRingGraph::new(m);
        let n = g.n();
        let label = format!("PSL(2,Z/{m}Z)");
        println!("\n--- Composite Modulus m = {m} (N = {n}, M = {}) ---", n / 2);

        let cut_comp = composite_cut_ring(&g);

        // Control C: Real composite ring
        run_one_fold(&mut folds, "track2_comp_ring", &label, m, "C_comp_ring", n, &g.neighbors, &cut_comp, WeightScheme::Real, m == 24);

        // Test D: Chiral composite ring
        run_one_fold(&mut folds, "track2_comp_ring", &label, m, "D_comp_ring", n, &g.neighbors, &cut_comp, WeightScheme::Chiral, m == 24);
    }

    let total_wall_seconds = total_t0.elapsed().as_secs_f64();
    let output = Round3Output {
        metadata: Round3Metadata {
            experiment_name: "Incommensurate-Cut Conjecture (Conjecture 1) — Round 3 Eigenvector & Born-Weight Experiment".to_string(),
            track1_primes: TRACK1_PRIMES.to_vec(),
            track2_composite_moduli: TRACK2_MODULI.to_vec(),
            e0_shift: E0_SHIFT,
            cayley_band_edge: CAYLEY_BAND_EDGE,
            pt_nodal_threshold: PT_NODAL_THRESHOLD,
            pt_tail_threshold: PT_TAIL_THRESHOLD,
            pt_hist_bins: PT_HIST_BINS,
            pt_hist_dx: PT_HIST_DX,
            max_solver_residual_threshold: MAX_SOLVER_RESIDUAL,
            max_evd_recon_threshold: MAX_EVD_RECON_RESIDUAL,
            max_evd_ortho_threshold: MAX_EVD_ORTHO_ERROR,
            total_wall_seconds,
        },
        folds,
    };

    // Export all three Round 3 structured result files.
    let results_dir = Path::new("results");
    fs::create_dir_all(results_dir).expect("Failed to ensure results/");

    // 1. results/round3_metrics.json
    let json_str = serde_json::to_string_pretty(&output).expect("JSON serialization failed");
    fs::write(results_dir.join("round3_metrics.json"), json_str)
        .expect("Failed to write results/round3_metrics.json");

    // 2. results/round3_summary.csv (one row per observable: Sigma_dR and H_eff; plus E5 bath columns in JSON & dedicated summary columns? Keep flat per-observable + E5 bath section cleanly)
    let mut csv_w = BufWriter::new(
        File::create(results_dir.join("round3_summary.csv"))
            .expect("Failed to create results/round3_summary.csv"),
    );
    writeln!(
        csv_w,
        "track,group_label,modulus,condition,observable,N,M,B,D_act,null_kernel_count,min_p_u,ipr_raw_mean,ipr_raw_se_jack,ipr_raw_gue_pred,ipr_raw_goe_pred,i2_tilde_mean,i2_tilde_se_jack,i2_gue_exact,i2_goe_exact,i2_tilde_inband_mean,i2_tilde_inband_se_jack,k_ev_inband,i3_tilde_mean,i3_tilde_se_jack,i3_gue_exact,i3_goe_exact,ds_tilde_mean,ds_tilde_se_jack,ds_gue_exact,ds_goe_exact,pool_x_mean,f_nodal,f_tail,ks_gue,ks_goe,q_t_mean,q_t_se_jack,q_t_gue_exact,solver_rel_residual,evd_recon_res,evd_ortho_err,evd_seconds"
    )
    .unwrap();
    for f in &output.folds {
        write_obs_csv_row(
            &mut csv_w,
            f,
            "Sigma_dR",
            &f.sigma_stats,
            f.sigma_evd_recon_res,
            f.sigma_evd_ortho_err,
            f.sigma_evd_seconds,
        );
        write_obs_csv_row(
            &mut csv_w,
            f,
            "H_eff",
            &f.heff_stats,
            f.heff_evd_recon_res,
            f.heff_evd_ortho_err,
            f.heff_evd_seconds,
        );
    }
    csv_w.flush().unwrap();

    // 3. results/round3_pt_histograms.csv (40-bin PDF histograms on Sigma_dR for q=23 & m=24)
    let mut hist_w = BufWriter::new(
        File::create(results_dir.join("round3_pt_histograms.csv"))
            .expect("Failed to create results/round3_pt_histograms.csv"),
    );
    writeln!(
        hist_w,
        "track,group_label,modulus,condition,observable,D_act,bin_idx,x_lo,x_hi,x_mid,count,pdf_emp,pdf_gue_exact,pdf_goe_exact"
    )
    .unwrap();
    for f in &output.folds {
        if let Some(bins) = &f.sigma_stats.histogram {
            for bin in bins {
                writeln!(
                    hist_w,
                    "{},{},{},{},Sigma_dR,{},{},{:.2},{:.2},{:.3},{},{:.8},{:.8},{:.8}",
                    f.track,
                    f.group_label,
                    f.modulus,
                    f.condition,
                    f.sigma_stats.d_active,
                    bin.bin_idx,
                    bin.x_lo,
                    bin.x_hi,
                    bin.x_mid,
                    bin.count,
                    bin.pdf_emp,
                    bin.pdf_gue_exact,
                    bin.pdf_goe_exact
                )
                .unwrap();
            }
        }
    }
    hist_w.flush().unwrap();

    println!("\n========================================================================================================================");
    println!("Round 3 complete in {:.2}s.", total_wall_seconds);
    println!("Saved: results/round3_metrics.json");
    println!("Saved: results/round3_summary.csv");
    println!("Saved: results/round3_pt_histograms.csv");
    println!("========================================================================================================================");
}
```

### `tests/preflight_round3.rs` (391 lines, SHA-256: `0dec72bb5668301bba712dbc4a2048d7eef85aa4d09a2c483352d40d6ba064f9`)

```rust
#[allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;

#[allow(dead_code)]
#[path = "../src/round3/mod.rs"]
mod round3;

use std::f64::consts::PI;
use std::process::Command;

use faer::{c64, Mat};
use incommensurate_cut_experiment::group::{incommensurate_cut, PslGraph, WeightScheme};
use incommensurate_cut_experiment::schur::schur_fold_and_eigenvalues;
use round2::composite::{
    composite_cut_ring, schur_fold_ring_and_eigenvalues, CompositeRingGraph,
};
use round3::eigen_stats::{
    compute_eigenvector_stats_c64, ds_goe_exact, ds_gue_exact, f_gue_exact, s_haar_goe_exact,
    GoeCdfTable,
};
use round3::fold_evd::schur_fold_full_evd;

#[test]
fn test_r3_1_exact_finite_d_analytical_formulas_and_beta_quadrature() {
    // Exact analytical values for D = 4 and D = 5.
    let s4 = s_haar_goe_exact(4);
    let ds4 = ds_goe_exact(4);
    assert!((s4 - (2.0 * 2.0_f64.ln() - 0.5)).abs() < 1e-15);
    assert!((ds4 - 0.5).abs() < 1e-15);

    let s5 = s_haar_goe_exact(5);
    let ds5 = ds_goe_exact(5);
    assert!((s5 - 16.0 / 15.0).abs() < 1e-15);
    assert!((ds5 - (5.0_f64.ln() - 16.0 / 15.0)).abs() < 1e-15);

    // Check GUE entropy deficit at D = 4 and asymptotic check.
    let ds4_gue = ds_gue_exact(4);
    let expected_ds4_gue = 4.0_f64.ln() - (1.0 + 0.5 + 1.0 / 3.0 + 0.25 - 1.0);
    assert!((ds4_gue - expected_ds4_gue).abs() < 1e-15);

    // Independent 50,000-point midpoint Beta(1/2, (D - 1)/2) quadrature in s = sqrt(x) in [0, sqrt(D)].
    const N_QUAD: usize = 50_000;
    for &d in &[4usize, 5usize, 100usize] {
        let df = d as f64;
        let sqrt_d = df.sqrt();
        let ds_step = sqrt_d / (N_QUAD as f64);

        let mut total_w = 0.0f64;
        let mut entropy_num = 0.0f64;
        let mut weights = Vec::with_capacity(N_QUAD);
        let mut s_mids = Vec::with_capacity(N_QUAD);

        for i in 0..N_QUAD {
            let s = ((i as f64) + 0.5) * ds_step;
            let y = (s * s) / df;
            let w = (0.5 * ((d - 3) as f64) * (-y).ln_1p()).exp() * ds_step;
            total_w += w;
            if y > 0.0 {
                entropy_num += (-df * y * y.ln()) * w;
            }
            weights.push(w);
            s_mids.push(s);
        }

        let s_haar_quad = entropy_num / total_w;
        let s_haar_exact = s_haar_goe_exact(d);
        let ent_err = (s_haar_quad - s_haar_exact).abs();
        assert!(
            ent_err < 1e-7,
            "GOE Haar entropy mismatch at D={d}: quad={s_haar_quad}, exact={s_haar_exact}, err={ent_err:e}"
        );

        let cdf_table = GoeCdfTable::new(d);
        let mut max_cdf_err = 0.0f64;
        for &x in &[0.01f64, 0.05, 0.25, 1.0, 2.0, 3.5] {
            if x >= df {
                continue;
            }
            let s_cut = x.sqrt();
            // Independent midpoint CDF over [0, s_cut] with 50,000 points.
            let ds_sub = s_cut / (N_QUAD as f64);
            let mut sub_int = 0.0f64;
            for i in 0..N_QUAD {
                let s = ((i as f64) + 0.5) * ds_sub;
                let y = (s * s) / df;
                sub_int += (0.5 * ((d - 3) as f64) * (-y).ln_1p()).exp() * ds_sub;
            }
            let cdf_quad = sub_int / total_w;
            let cdf_simpson = cdf_table.eval(x);
            let err = (cdf_simpson - cdf_quad).abs();
            if err > max_cdf_err {
                max_cdf_err = err;
            }
            assert!(
                err < 1e-8,
                "F_GOE_{d}({x}) mismatch: simpson={cdf_simpson}, quad={cdf_quad}, err={err:e}"
            );
            // Also cross-check against exact closed-form at D = 4, x = 1: 1/3 + sqrt(3)/(2*pi).
            if d == 4 && (x - 1.0).abs() < 1e-12 {
                let exact_d4_x1 = (1.0 / 3.0) + 3.0_f64.sqrt() / (2.0 * PI);
                assert!(
                    (cdf_simpson - exact_d4_x1).abs() < 1e-12,
                    "F_GOE_4(1) exact mismatch: simpson={cdf_simpson}, exact={exact_d4_x1}"
                );
            }
        }

        // Verify F_GUE_D(x) in [0, 1] and matches 1 - (1 - x/D)^(D-1) exactly.
        let fg05 = f_gue_exact(0.05, d);
        let expected_fg05 = 1.0 - (1.0 - 0.05 / df).powi((d - 1) as i32);
        assert!((fg05 - expected_fg05).abs() < 1e-14);

        println!(
            "[PASS] R3-Test 1 (D={d:>3}): S_haar_GOE={s_haar_exact:.8} (dS={:.8}, quad_err={ent_err:.2e}); max F_GOE_D err = {max_cdf_err:.2e} < 1e-8.",
            ds_goe_exact(d)
        );
    }
}

#[test]
fn test_r3_2_flat_unitary_dft_bloch_control() {
    let d = 256usize;
    let inv_sqrt_d = 1.0 / (d as f64).sqrt();
    let mut u_dft = Mat::<c64>::zeros(d, d);
    let evals: Vec<f64> = (0..d).map(|k| (k as f64) + 1.0).collect();

    for k in 0..d {
        for j in 0..d {
            let angle = 2.0 * PI * ((j * k) as f64) / (d as f64);
            u_dft[(j, k)] = c64::new(angle.cos() * inv_sqrt_d, angle.sin() * inv_sqrt_d);
        }
    }

    let stats = compute_eigenvector_stats_c64(&evals, u_dft.as_ref(), false, false, false);
    // Exact finite-D flat plane-wave values:
    //   IPR_raw = 1.0 exactly;
    //   I2_tilde = (D + 1) / D = 257 / 256 (Weingarten finite-D normalization);
    //   I3_tilde = (D + 1)(D + 2) / D^2 = (257 * 258) / 256^2.
    let expected_i2 = ((d + 1) as f64) / (d as f64);
    let expected_i3 = (((d + 1) * (d + 2)) as f64) / ((d * d) as f64);
    assert!(
        (stats.ipr_raw_mean - 1.0).abs() < 1e-12,
        "DFT <ipr_raw> = {} != 1.0",
        stats.ipr_raw_mean
    );
    assert!(
        (stats.i2_tilde_mean - expected_i2).abs() < 1e-12,
        "DFT <i2_tilde> = {} != {expected_i2}",
        stats.i2_tilde_mean
    );
    assert!(
        (stats.i3_tilde_mean - expected_i3).abs() < 1e-12,
        "DFT <i3_tilde> = {} != {expected_i3}",
        stats.i3_tilde_mean
    );
    assert!(
        stats.ds_tilde_mean.abs() < 1e-12,
        "DFT <dS_tilde> = {} != 0.0",
        stats.ds_tilde_mean
    );
    assert_eq!(stats.f_nodal, 0.0, "DFT f_nodal != 0.0");
    assert_eq!(stats.f_tail, 0.0, "DFT f_tail != 0.0");
    assert!((stats.pool_x_mean - 1.0).abs() < 1e-12);

    println!(
        "[PASS] R3-Test 2 (256x256 Unitary DFT): <ipr_raw>={:.12}, <i2_tilde>={:.12} (exact 257/256), <i3_tilde>={:.12} (exact 257*258/256^2), <dS_tilde>={:.3e}, f_nodal={}, f_tail={}.",
        stats.ipr_raw_mean, stats.i2_tilde_mean, stats.i3_tilde_mean, stats.ds_tilde_mean, stats.f_nodal, stats.f_tail
    );
}

#[test]
fn test_r3_3_subspace_null_kernel_invariance() {
    // Embed D_act = 32 active vectors into ambient dimension B = 64 with non-uniform weights p_u < 1
    // and complex phase structure (so P_A != conj(P_A)).
    let d_act = 32usize;
    let dim_b = 64usize;

    let mut u_base = Mat::<c64>::zeros(dim_b, dim_b);
    let mut evals = vec![0.0f64; dim_b];

    // First 32 columns: active subspace (eigenvalues 1..=32).
    // - j in 0..16: (e_{2j} + e_{2j+1}) / sqrt(2) -> p_u = 0.5
    // - j in 16..32: cos(theta_j)*e_{2j} + i*sin(theta_j)*e_{2j+1} -> non-uniform p_u & complex P_A
    let inv_sqrt2 = 1.0 / 2.0_f64.sqrt();
    for j in 0..16 {
        evals[j] = (j as f64) + 1.0;
        u_base[(2 * j, j)] = c64::new(inv_sqrt2, 0.0);
        u_base[(2 * j + 1, j)] = c64::new(inv_sqrt2, 0.0);
        // Orthogonal null vector in column 32 + j
        u_base[(2 * j, d_act + j)] = c64::new(inv_sqrt2, 0.0);
        u_base[(2 * j + 1, d_act + j)] = c64::new(-inv_sqrt2, 0.0);
    }
    for j in 16..32 {
        let th = 0.3 + 0.04 * ((j - 16) as f64);
        let (s, c) = th.sin_cos();
        evals[j] = (j as f64) + 1.0;
        u_base[(2 * j, j)] = c64::new(c, 0.0);
        u_base[(2 * j + 1, j)] = c64::new(0.0, s);
        // Orthogonal null vector: -i*sin(th)*e_{2j} + cos(th)*e_{2j+1} (check <act, null> = -i*c*s + (-i*s)*c? wait:
        // <a, b> = conj(a_0)*b_0 + conj(a_1)*b_1 = c*(i*s) + (-i*s)*c = 0!)
        u_base[(2 * j, d_act + j)] = c64::new(0.0, s);
        u_base[(2 * j + 1, d_act + j)] = c64::new(c, 0.0);
    }

    // Build an arbitrary deterministic 32x32 complex unitary rotation W = DFT_32 * diag(exp(i * 0.7 * k^2)).
    let mut w_rot = Mat::<c64>::zeros(d_act, d_act);
    let inv_sqrt_d = 1.0 / (d_act as f64).sqrt();
    for k in 0..d_act {
        let phase = 0.7 * ((k * k) as f64);
        for j in 0..d_act {
            let ang = 2.0 * PI * ((j * k) as f64) / (d_act as f64) + phase;
            w_rot[(j, k)] = c64::new(ang.cos() * inv_sqrt_d, ang.sin() * inv_sqrt_d);
        }
    }

    // Rotate active block U_act' = U_act * W_rot; keep null block unchanged.
    let mut u_act_orig = Mat::<c64>::zeros(dim_b, d_act);
    for j in 0..d_act {
        for i in 0..dim_b {
            u_act_orig[(i, j)] = u_base[(i, j)];
        }
    }
    let u_act_rot = &u_act_orig * &w_rot;
    let mut u_rotated = u_base.clone();
    for j in 0..d_act {
        for i in 0..dim_b {
            u_rotated[(i, j)] = u_act_rot[(i, j)];
        }
    }

    let s1 = compute_eigenvector_stats_c64(&evals, u_base.as_ref(), true, false, false);
    let s2 = compute_eigenvector_stats_c64(&evals, u_rotated.as_ref(), true, false, false);

    assert_eq!(s1.d_active, d_act);
    assert_eq!(s2.d_active, d_act);
    assert!((s1.p2_sum - s2.p2_sum).abs() < 1e-12);
    assert!((s1.p3_sum - s2.p3_sum).abs() < 1e-12);
    assert!((s1.s_geom - s2.s_geom).abs() < 1e-12);
    assert!((s1.tr_pa_pa_conj - s2.tr_pa_pa_conj).abs() < 1e-12);

    // Direct explicit verification against Tr(P_A * conj(P_A)) using B x B matrix P_A = U_act * U_act^H.
    let p_a = &u_act_orig * u_act_orig.adjoint();
    let mut explicit_tr = c64::new(0.0, 0.0);
    for i in 0..dim_b {
        for j in 0..dim_b {
            explicit_tr += p_a[(i, j)] * p_a[(j, i)].conj();
        }
    }
    assert!(explicit_tr.im.abs() < 1e-12);
    assert!(
        (explicit_tr.re - s1.tr_pa_pa_conj).abs() < 1e-12,
        "Tr(P_A * conj(P_A)) mismatch: explicit={} vs ||U_act^T U_act||_F^2={}",
        explicit_tr.re,
        s1.tr_pa_pa_conj
    );

    println!(
        "[PASS] R3-Test 3 (Subspace Invariance, B=64, D_act=32): p2_sum={:.6} (diff={:.2e}), s_geom={:.6} (diff={:.2e}), Tr(P_A conj(P_A))={:.6} (rot_diff={:.2e}, direct_diff={:.2e}).",
        s1.p2_sum,
        (s1.p2_sum - s2.p2_sum).abs(),
        s1.s_geom,
        (s1.s_geom - s2.s_geom).abs(),
        s1.tr_pa_pa_conj,
        (s1.tr_pa_pa_conj - s2.tr_pa_pa_conj).abs(),
        (explicit_tr.re - s1.tr_pa_pa_conj).abs()
    );
}

#[test]
fn test_r3_4_evd_accuracy_eigenvalue_match_and_bit_repeatability() {
    // 1. q = 13 PSL(2, F_13) Chiral R_inc
    let g13 = PslGraph::new(13);
    let cut13 = incommensurate_cut(&g13);
    let r1_fold = schur_fold_and_eigenvalues(&g13, &cut13, WeightScheme::Chiral);
    let r3_a = schur_fold_full_evd(&g13.neighbors, &cut13, WeightScheme::Chiral, false);
    let r3_b = schur_fold_full_evd(&g13.neighbors, &cut13, WeightScheme::Chiral, false);

    assert!(r3_a.sigma_evd_recon_res < 1e-12);
    assert!(r3_a.sigma_evd_ortho_err < 1e-12);
    assert!(r3_a.heff_evd_recon_res < 1e-12);
    assert!(r3_a.heff_evd_ortho_err < 1e-12);

    let rel_match_sig = r1_fold
        .sigma_dr_eigenvalues
        .iter()
        .zip(r3_a.sigma_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / a.abs().max(1.0))
        .fold(0.0f64, f64::max);
    let rel_match_heff = r1_fold
        .h_eff_eigenvalues
        .iter()
        .zip(r3_a.heff_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / a.abs().max(1.0))
        .fold(0.0f64, f64::max);
    assert!(rel_match_sig < 1e-12, "q=13 Sigma_dR eval mismatch {rel_match_sig:e}");
    assert!(rel_match_heff < 1e-12, "q=13 H_eff eval mismatch {rel_match_heff:e}");

    let rep_eval_diff = r3_a
        .sigma_eigenvalues
        .iter()
        .zip(r3_b.sigma_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    assert_eq!(rep_eval_diff, 0.0, "q=13 EVD not bit-identical");
    assert_eq!(r3_a.sigma_stats.i2_tilde_mean, r3_b.sigma_stats.i2_tilde_mean);
    assert_eq!(r3_a.sigma_stats.ks_gue, r3_b.sigma_stats.ks_gue);
    assert_eq!(r3_a.bath_stats.bath_i2_mean, r3_b.bath_stats.bath_i2_mean);

    // 2. m = 16 PSL(2, Z/16Z) Chiral R_comp
    let g16 = CompositeRingGraph::new(16);
    let cut16 = composite_cut_ring(&g16);
    let r2_fold = schur_fold_ring_and_eigenvalues(&g16, &cut16, WeightScheme::Chiral);
    let r3_16a = schur_fold_full_evd(&g16.neighbors, &cut16, WeightScheme::Chiral, false);
    let r3_16b = schur_fold_full_evd(&g16.neighbors, &cut16, WeightScheme::Chiral, false);

    assert!(r3_16a.sigma_evd_recon_res < 1e-12);
    assert!(r3_16a.sigma_evd_ortho_err < 1e-12);
    assert!(r3_16a.heff_evd_recon_res < 1e-12);
    assert!(r3_16a.heff_evd_ortho_err < 1e-12);

    let rel_match_16 = r2_fold
        .sigma_dr_eigenvalues
        .iter()
        .zip(r3_16a.sigma_eigenvalues.iter())
        .map(|(a, b)| (a - b).abs() / a.abs().max(1.0))
        .fold(0.0f64, f64::max);
    assert!(rel_match_16 < 1e-12, "m=16 Sigma_dR eval mismatch {rel_match_16:e}");
    assert_eq!(r3_16a.sigma_stats.i2_tilde_mean, r3_16b.sigma_stats.i2_tilde_mean);
    assert_eq!(r3_16a.bath_stats.bath_i2_mean, r3_16b.bath_stats.bath_i2_mean);

    println!(
        "[PASS] R3-Test 4 (q=13 & m=16 EVD): q=13 recon=({:.2e},{:.2e}), ortho=({:.2e},{:.2e}), R1_match=({rel_match_sig:.2e},{rel_match_heff:.2e}); m=16 recon=({:.2e},{:.2e}), ortho=({:.2e},{:.2e}), R2_match={rel_match_16:.2e}; bit-identical repeat=0.000e0.",
        r3_a.sigma_evd_recon_res,
        r3_a.heff_evd_recon_res,
        r3_a.sigma_evd_ortho_err,
        r3_a.heff_evd_ortho_err,
        r3_16a.sigma_evd_recon_res,
        r3_16a.heff_evd_recon_res,
        r3_16a.sigma_evd_ortho_err,
        r3_16a.heff_evd_ortho_err
    );
}

#[test]
fn test_r3_5_round1_and_round2_sha256_integrity() {
    let expected_hashes: [(&str, &str); 24] = [
        // Round 1 (13 files)
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("src/group.rs", "f8f18b6a3e3fed3534326269a70967b0a855b633622450f4f870555aaca1d50b"),
        ("src/schur.rs", "d85e12addca0d53a9eb1d0422c73a7bcc723377752062005da426f6bbd5f8775"),
        ("src/stats.rs", "12e175d79eac14284822bfcf44c07eeb4aff0c633d156e11ed1de8c582af782b"),
        ("src/main.rs", "020786344d959cf1bbbfc7a97365f1b79a1c6555c54c4ff8ed652c904f47c97d"),
        ("tests/preflight.rs", "37fe6620f79714d8a0beb436515f27e35e5301f7de9e27798e5e618a618044fe"),
        ("REVIEW_PACKET.md", "1d48605841af5f097d50dad68b6798e86dd70c6b978926343695b88e68b382d9"),
        ("results/ablation_metrics.json", "e049dbad3413c99167e9e6f42de681de4577bd85b8ac8f3c74ac4e9acb8fdec0"),
        ("results/ablation_summary.csv", "551e1e0239a79d28c8727ecd284eff073d36c33ae311ddcdab51b1ffe34de672"),
        ("results/number_variance_curves.csv", "d501cc745ee5e94299577a67932897da484919248132babd8d1922d7d1b29d59"),
        ("logs/execution.log", "cf2c4215cddc6279ae81c516744b87701008e76a01ff435435874317e239aa47"),
        // Round 2 (11 files)
        ("src/round2/mod.rs", "59dd6c519d3f422523696912845d4a4ff1627f9186250beb2fb60e8f97659150"),
        ("src/round2/long_range.rs", "b7a6a42948117164698c24adae6a7ac7c9da2c72fc55910d4e4da28ed5ee45c8"),
        ("src/round2/composite.rs", "4dc6b0231823552ee19541b515747848cb2cd5d95d916f028915d528822f828e"),
        ("src/bin/round2.rs", "a3d57e7107a3a41ab6d2a3dbc536acf9474ac1eba53856c68e327c7b96f0a21a"),
        ("tests/preflight_round2.rs", "8cc550c514bf677fb5c095d658f844ee6b70e8291f9ce1ee2c1b5256fa99a249"),
        ("REVIEW_PACKET_ROUND2.md", "13a6f087f92efecc5104aec15fa87e8a1bd1a9994b8b6076c85f8483bd2ab8ff"),
        ("results/round2_metrics.json", "05ed62479971ec6fbef972d2fa3873d4e5cb7b9df1e4b00fed445d4e208d5855"),
        ("results/round2_summary.csv", "f9a4eb824fbf0ab327c5ce13a062a8f2b2709f458004c6cdf818481737071924"),
        ("results/round2_W_curves.csv", "d0db55184ddd1f866587617d70675d7cb4f12ba17f012f312c27a393d54cefce"),
        ("results/round2_rk_curves.csv", "3b6c4fbd9bdc96640cd7e3f59f953de533629605d9808fb485991f8030fcf0f6"),
        ("logs/round2_execution.log", "f0626c39bd9b7cba094f8f001034b055379ebf2db220db42a3836486d89471b0"),
    ];

    for &(rel_path, expected_hex) in &expected_hashes {
        let out = Command::new("sha256sum")
            .arg(rel_path)
            .output()
            .expect("Failed to execute sha256sum");
        assert!(out.status.success(), "sha256sum failed on {rel_path}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let actual_hex = stdout.split_whitespace().next().unwrap_or("");
        assert_eq!(
            actual_hex, expected_hex,
            "Prior round integrity violation: {rel_path} checksum changed!"
        );
    }

    println!("[PASS] R3-Test 5: All 13 Round 1 files and all 11 Round 2 files verified UNCHANGED via SHA-256.");
}
```
