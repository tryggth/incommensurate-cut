# REVIEW PACKET — ARCHIVAL MONOGRAPH V4 & ADDITIVE ROUND 7 DIAGNOSTIC PIPELINE

**Date:** December 4, 2026  
**Workspace:** `/home/tryggth2009/prob-graph` (`incommensurate-cut-experiment`)  
**Status:** COMPLETE — 0 PRNGs, 75/75 Frozen Prior Round 1–6 + Lean 4 Files 100% SHA-256 Unchanged, 4/4 `preflight_round7` Tests Passed, 4 Vector PDF Figures Audited, 18-Page `monograph.pdf` Compiled with **0 Errors, 0 Warnings, 0 Overfull `\hbox`es**

---

## 1. Executive Summary of Archival Overhaul (v3 → v4)

The compressed 5-page v3 draft (preserved at `monograph_v3_backup.tex`) has been upgraded into a self-contained, 18-page archival mathematical physics paper (`monograph.tex` → `monograph.pdf`) supported by an additive Round 7 Rust robustness pipeline (`src/bin/round7.rs`, `tests/preflight_round7.rs`) and 4 publication-grade vector PDF figures (`scripts/build_figures.py` → `figures/fig1..4_*.pdf`).

### A. Mathematical Proof Fixes (Exact & Rigorous)
1. **Proposition 3.3 (Cut-Rank Holography, formerly Prop. 3.1(2)):** Replaced the erroneous sign/symmetry statement `-(H_EE - E_0 I_E)^{-1} > 0 for E_0 < -lambda_max(H_EE)` with the exact asymmetric-spectrum proof matching `CutRankHolography.lean`: $(H_{EE} - E_0 I_E)^{-1} \succ 0$ for all real $E_0 < \lambda_{\min}(H_{EE})$ and $-(H_{EE} - E_0 I_E)^{-1} \succ 0$ for all real $E_0 > \lambda_{\max}(H_{EE})$; rational-function genericity outside finitely many cancellation energies; and the Lean-verified $1 \times 4$ Gaussian-integer counterexample $W = [1, 1, 1, i]$, $H_{EE} = \mathrm{diag}(0,0,1,1)$ at $E_0 = \tfrac{1}{2}$ (Example 3.4).
2. **Lemma 2.1 (Time-Reversal & Particle--Hole Obstruction on $\mathrm{PSL}(2, \mathbb{F}_q)$):** Replaced the hand-waved single-cycle argument with a complete 4-step proof over $\mathcal{G}_{\mathrm{struct}} = U(1)^V \rtimes (G_L \rtimes \mathrm{Aut}(G, S))$: (1) gauge coboundary $\to \chi \in \mathrm{Hom}(\mathrm{PSL}(2, \mathbb{F}_q), U(1))$; (2) simplicity/perfectness ($q \ge 5$) $\Rightarrow \chi \equiv 1$, constant phase, $w(\tau(s)) = w(s)^*$; (3) projective trace separates $\{g_3, g_3^{-1}\}$ from parabolic $\{g_1^{\pm 1}, g_2^{\pm 1}\}$; (4) exhaustive case split on $\tau(g_3) = g_3$ (explicitly covering $M = \mathrm{diag}(1, -1)$ which reverses $\gamma_2$'s holonomy yet still fails $w(\tau(g_3)) = +i \neq -i$) vs.\ $\tau(g_3) = g_3^{-1}$ (anti-diagonal $M$ swaps upper/lower parabolic generators, failing $w(\tau(g_1)) \in \{\pm i\} \neq 1$). Candidly notes $G_L \rtimes \mathrm{Aut}(G, S)$ need not exhaust $\mathrm{Aut}(\mathrm{Cay}^{\mathrm{unw}})$, while retaining the exact `i64` odd-trace audit ($\mathrm{Tr}(H^7) > 0$, $\mathrm{Tr}(H^3) = 6N > 0$) and even-$m$ Class D symmetry on closed $\mathrm{Heis}_3(\mathbb{Z}/m\mathbb{Z})$.

### B. Tightened Conjecture 1 & Explicit Lean 4 Scope
1. **Conjecture 1.1 (Numbered 4-Condition Formulation):** Replaced naive $\mathrm{Stab}(R) = \{1\}$ sufficiency with: (1) Discrete Chiral Flux (Class A), (2) Macroscopic Cut Incommensurability $\inf_{\sigma \in \mathrm{Aut}^\pm(H_N)\setminus\{1\}} |R_N \triangle \sigma(R_N)|/|R_N| \ge c > 0$ (explicitly explaining why $\mathrm{Stab}(R) = \{1\}$ fails under a 1-vertex swap on $R_{\mathrm{alg}}$ via Cauchy interlacing) + non-alignment with normal quotients, (3) Non-Abelian / Non-Separable Inter-Mode Coupling ($c3_m$ vs.\ Abelian $(\mathbb{Z}/m\mathbb{Z})^3 \times C_3$), and (4) Transient Metallic Growth Dimension ($d_{\mathrm{growth}} \ge 3$ or expander, $g_{\mathrm{Th}} \to \infty$) with exterior Schur bath folding hybridizing quotient cages.
2. **Explicit Formalization Scope:** Stated verbatim in both the Abstract and §3 that the 28 zero-`sorry` Lean 4 theorems verify the general finite-$N$ algebraic and operator pillars (`ArithmeticResolvent.lean`, `SchurScarBound.lean`, `CutRankHolography.lean`, `CommensurateSymmetry.lean`), while asymptotic $\mathrm{GUE}$ convergence and group-specific walk/Mackey counts are established analytically and numerically.

### C. Self-Contained Structure, Definitions, Unified Notation & Verified Citations
- Organized into 7 thematic sections (§1 Introduction & Conjecture 1, §2 Deterministic Families & Cut Geometry, §3 Finite-$N$ Operator Theorems & Lean 4, §4 Unfolding-Free Methodology, §5 Spectral Ladders / Shift Invariance / Odd Traces / Dirichlet vs. Schur, §6 Bulk--Boundary Complementarity & $2 \times 2$ Dimensional Transition, §7 Reproducibility & Artifact Mapping — Table 8 maps all 7 binaries, 33 pre-flight tests, Lean 4 library, and figure script cleanly).
- Every observable explicitly defined in §4: null-kernel filter ($|\lambda_j| \ge 10^{-10}$, boundary operators only), degeneracy tolerance ($10^{-10}$), middle $[15\%, 85\%]$ bulk trim, raw $\langle r \rangle$ vs.\ uniform Cayley phase map $\theta_j = 2\arctan\lambda_j$, higher-order $\langle r^{(k)} \rangle_\theta$ & Tekur benchmarks, $W_\theta(k)$ & Berry short-orbit $c_0$, 10-block non-straddling spectral jackknife, operational $g_{\mathrm{Th}} \sim D_{\mathrm{act}} / \mathrm{diam}(G)^2$, $p_u = (P_{\mathcal{A}})_{uu}$, $\widetilde{I}_2, \widetilde{I}_3, \Delta\widetilde{S}$, $x_{k,u}$, $f_{\mathrm{nodal}}, f_{\mathrm{tail}}$, $\mathrm{KS}_{\mathrm{GUE}}, \mathrm{KS}_{\mathrm{GOE}}$, $Q_{\mathcal{T}}$, $D_{\mathrm{cut}}$, $G_{\mathrm{deg}}$, $\partial E$, and bath columns $X$.
- Unified notation throughout: retired `\Sigma_{\mathrm{raw}}` completely in favor of `\Sigma_{\partial R}`; used `\SL(2, \mathbb{Z}/m\mathbb{Z})/\{\pm I\}` consistently with canonical rule $x < (-x \bmod m)$; unified semidirect coordinates $(x,y;r)$ and $(x,y,z;r)$; sequential theorem numbering; exact per-track Cut-Gram condition numbers ($\kappa(G_{\mathrm{cut}}) = 3.43 \times 10^5$ on $\mathbb{F}_{23}$ $R_{\mathrm{inc}}$, $5.85 \times 10^5$ on composite key, $2.21 \times 10^4$ on $\mathbb{Z}/24\mathbb{Z}$).
- **18/18 Bibliography Items Verified & Cited** (`0` uncited, `0` undefined): Wigner (1955), Dyson & Mehta (1963), Montgomery (1973), Berry (1985), Chalker & Coddington (1988), Csordás, Graham & Szépfalusy (1991), Hejhal & Rackner (1992), Bogomolny et al. (1992, 1997), Brouwer (1995), Kottos & Smilansky (1997), Bourgain & Gamburd (2008), Atas et al. (2013), Liu & Li (2015), Guo & Mohar (2017), Bauerschmidt et al. (2017), Devakul & Huse (2017), Tekur et al. (2018).

---

## 2. Additive Round 7 Empirical Findings (Zero Spin)

### A. Quantitative Split-Band Scar Anatomy on $H_{\mathrm{eff}}(E_0 = 0.5)$
- **Proposition 3.2 Scar Bound Verified in 14/14 Systems:** Every tested $\mathrm{PSL}(2, \mathbb{F}_q)$ ($q \in \{13,17,19,23\}$) and $\mathrm{SL}(2, \mathbb{Z}/m\mathbb{Z})/\{\pm I\}$ ($m \in \{16,20,24\}$) run satisfied $\delta_{H_{\mathrm{eff}}} \ge \delta_H$ strictly (e.g., on chiral $\mathrm{PSL}(2, \mathbb{F}_{23})$, $\delta_H = 0.03772 \le \delta_{H_{\mathrm{eff}}} = 0.06336$, opening a primary forbidden gap $[+0.4366, +0.6622]$ of width $0.2256$, **$227.2\times$** median $\Delta\theta$).
- **Genuine Empirical Discovery — Perturbative Ghost-Scar Halo:** Simply splitting $H_{\mathrm{eff}}$'s middle $70\%$ bulk strictly at $0.5$ drops the upper subband ($\lambda > 0.5$, $977$ levels at $q = 23$) $8.6\times$ from global $2.603 \pm 1.888$ down to $0.303 \pm 0.167$, yet leaves the lower subband ($\lambda < 0.5$, $1150$ levels) at $2.466 \pm 1.803$ (pooled $1.475 \pm 0.913$). Inspecting `results/round7_scar_profile_q23.csv` reveals that because closed bulk $H$ is $95.5\%$ degenerate ($276/6072$ distinct levels separated by wide macro-gaps), freezing the Schur complement at $E_0 = 0.5$ imprints a **central halo of secondary perturbative ghost scars** across $\lambda \in [-0.2, +0.7]$ ($70.8\times, 61.4\times, 44.2\times, 23.2\times$ median $\Delta\theta$, each aligned directly under a macro-gap of $H$).
- **Halo-Free Recovery vs. Unscarred $\Sigma_{\partial R}$:** Outside that central halo ($\lambda < -0.2$, $904$ bulk levels), $H_{\mathrm{eff}}$ immediately recovers pure $\mathrm{GUE}$ hyperuniformity ($W_\theta(10) = 0.4366$, $\mathrm{slope}_W = \mathbf{0.1326}$, matching $\Sigma_{\partial R}$'s $0.1278 \pm 0.0326$). Conversely, $\Sigma_{\partial R}$ itself exhibits **zero** macro-scars anywhere across its entire middle $70\%$ bulk (max $\Delta\theta$ spacing only $4.9\times$ median).

### B. Non-Integer Rational Shift Sweep ($E_0 \in \{-\tfrac{1}{3}, +\tfrac{1}{3}, +\tfrac{1}{2}, +\tfrac{3}{2}\}$)
All 16 folds converged with relative linear-solver residuals $2.85 \times 10^{-15}$ to $7.64 \times 10^{-14}$ ($< 10^{-12}$) and exact constant active rank $D_{\mathrm{act}} = 2775$ ($\mathbb{F}_{23}$) and $1992$ ($\mathbb{Z}/24\mathbb{Z}$):

| Group | Cond. | $E_0$ | $\langle r \rangle_{\Sigma_{\partial R}}$ | $\langle r^{(4)}, r^{(8)} \rangle_{\Sigma_{\partial R}}$ | $\mathrm{slope}_W(\Sigma_{\partial R})$ | $\mathrm{slope}_W(\widehat{\Sigma}_{\mathrm{diag}})$ |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | C: Real | $-1/3$ | $0.5388 \pm 0.0069$ | $.783,\, .865$ | $0.2093 \pm 0.0363$ | $0.2330 \pm 0.0395$ |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | C: Real | $+1/3$ | $0.5199 \pm 0.0094$ | $.793,\, .868$ | $0.1937 \pm 0.0535$ | $0.2438 \pm 0.0315$ |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | C: Real | $+1/2$ | $0.5295 \pm 0.0077$ | $.785,\, .863$ | $0.2465 \pm 0.0468$ | $0.2354 \pm 0.0330$ |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | C: Real | $+3/2$ | $0.5289 \pm 0.0075$ | $.787,\, .867$ | $0.3667 \pm 0.2095$ | $0.4009 \pm 0.1992$ |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | D: Chiral | $-1/3$ | **$0.5967 \pm 0.0082$** | **$.835,\, .895$** | **$0.1273 \pm 0.0323$** | **$0.1306 \pm 0.0228$** |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | D: Chiral | $+1/3$ | **$0.5996 \pm 0.0061$** | **$.835,\, .897$** | **$0.1136 \pm 0.0316$** | **$0.1155 \pm 0.0327$** |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | D: Chiral | $+1/2$ | **$0.6005 \pm 0.0040$** | **$.833,\, .894$** | **$0.1278 \pm 0.0326$** | **$0.1427 \pm 0.0262$** |
| $\mathrm{PSL}(2,\mathbb{F}_{23})$ | D: Chiral | $+3/2$ | **$0.5966 \pm 0.0062$** | **$.833,\, .892$** | $0.3120 \pm 0.1994$ | $0.3034 \pm 0.1964$ |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | C: Real | $-1/3$ | $0.5267 \pm 0.0111$ | $.799,\, .866$ | $0.2254 \pm 0.0210$ | $0.1721 \pm 0.0270$ |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | C: Real | $+1/3$ | $0.5323 \pm 0.0128$ | $.787,\, .862$ | $0.2599 \pm 0.0859$ | $0.2825 \pm 0.0790$ |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | C: Real | $+1/2$ | $0.5296 \pm 0.0058$ | $.787,\, .866$ | $0.2440 \pm 0.0787$ | $0.2645 \pm 0.0809$ |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | C: Real | $+3/2$ | $0.5525 \pm 0.0084$ | $.781,\, .852$ | $0.4756 \pm 0.1980$ | $0.4741 \pm 0.2348$ |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | D: Chiral | $-1/3$ | **$0.5929 \pm 0.0061$** | **$.831,\, .898$** | **$0.0996 \pm 0.0406$** | **$0.1559 \pm 0.0420$** |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | D: Chiral | $+1/3$ | **$0.5829 \pm 0.0073$** | **$.832,\, .889$** | **$0.1785 \pm 0.0726$** | **$0.1547 \pm 0.0696$** |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | D: Chiral | $+1/2$ | **$0.6042 \pm 0.0072$** | **$.839,\, .893$** | **$0.1927 \pm 0.0962$** | **$0.1727 \pm 0.0897$** |
| $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ | D: Chiral | $+3/2$ | **$0.5984 \pm 0.0081$** | $.820,\, .886$ | $0.3030 \pm 0.1931$ | $0.2767 \pm 0.1919$ |

---

## 3. Compilation, Figure & Pre-Flight Quality Gate Verification

1. **LaTeX Compilation (`pdflatex -interaction=nonstopmode monograph.tex`, 3 passes):**
   - **Pages:** `18` (A4, `653,388 bytes`, crisp flush ending on Page 18 with all 18 references).
   - **LaTeX Errors:** `0`
   - **Warnings (undefined refs/cites, fancyhdr, hyperref, multiply-defined labels):** `0`
   - **Overfull `\hbox`es (any width, even $< 1\text{pt}$):** `0`
   - **Bibliography Audit:** `18/18` `\bibitem` entries cited (`0` uncited, `0` undefined).
   - **Visual Page Inspection:** Verified rendered PNGs of Title/Abstract (Page 1), Figure 1 (Page 11), Figure 2 & Table 5 (Page 14), Figure 3 & Table 6 (Page 15), Table 7 (Page 16), Figure 4 (Page 17), and Section 7 + Table 8 + References (Page 18). All 4 embedded vector figures match captions and colors 1-to-1.
2. **Vector Figures (`scripts/build_figures.py`):**
   - `figures/fig1_hyperuniform_rigidity.pdf` (`50 KB`, embedded on Page 11 as Figure 1)
   - `figures/fig2_bulk_boundary_scar.pdf` (`55 KB`, embedded on Page 14 as Figure 2)
   - `figures/fig3_porter_thomas_and_whitening.pdf` (`47 KB`, embedded on Page 15 as Figure 3)
   - `figures/fig4_scaling_and_dimensional_transition.pdf` (`52 KB`, embedded on Page 17 as Figure 4)
3. **Final Pre-Flight Integrity Re-Run (`cargo test --release --offline --test preflight_round7 -- --nocapture --test-threads=1`):**
   - `test_all_75_prior_round1_to_6_and_lean_files_unchanged`: **PASSED** (`75/75` frozen Round 1–6 + Lean 4 files 100% SHA-256 UNCHANGED, including `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `REVIEW_PACKET_ROUND6_LEAN.md`, and all `./lean/` files).
   - `test_bit_identical_repeatability_neg_third`: **PASSED** (`max_diff_sig = 0.000e0`, `max_diff_diag = 0.000e0`, `res = 2.58e-15`).
   - `test_exact_agreement_at_half_with_rounds_2_and_4`: **PASSED** (`PSL13 |d_sl| = 0.00e0`, `diag |d_sl| = 1.93e-14`, `m16 |d_sl| = 5.88e-15`).
   - `test_scar_bound_and_split_band_sanity`: **PASSED** (`4 passed; 0 failed` in `3.53 s`).

---

## 4. Cryptographic SHA-256 Manifest

### Frozen Prior Record (75 Files — 100% Verified Unchanged by `preflight_round7`)
All 55 frozen Round 1–5 files, all 10 frozen Round 6 files (including `REVIEW_PACKET_ROUND6_LEAN.md` = `70a43a9a8e0a7218c53b9f7f3b7ab535114b6137725a071c2c5e908bc44545e9`), and all 10 frozen `./lean/` files remain bit-for-bit identical to their pinned digests in `tests/preflight_round7.rs`.

### New Additive Round 7, Figure & Archival Monograph V4 Artifacts
```text
0d840fe36ef7fa0276bf991a4b733fcd46815b95ce8b51ce74e65feaa4a68605  src/round7/mod.rs
a7a0308c6cb03d9003a8f6253ee248622448f5530595a15a23ef2d5373a4f026  src/round7/diagnostics.rs
7a3e5a8fd8859d0079779626191610e67fcf6ee966f29401c8a1075036b56f90  src/bin/round7.rs
8362edd2f0aa01e451e3135ac93f12fbdf131f19985dec00fc99c3e75a91b591  tests/preflight_round7.rs
74cf7ccb51d839ddaeed3326a2bef9b5eebc9c5f2ab16e7aab42ee3ec7b83fea  results/round7_metrics.json
8df5c34becda2ec934e3a5993c72f1b3c7b573d25e020f1f8e9b4759b6bb023b  results/round7_e0_sweep.csv
16dc1abe6b973b3b5cc4aa69813614b9afc9805ed4247f1b18a65ed7137116ed  results/round7_scar_profile_q23.csv
d5bac7d65bbc43f48d76caefa19918881e9f5781cbd163ec51e7fadab2426d98  results/round7_heff_pt_q23.csv
b686418e5c40dc4d1f16ea12e3d81386d5dc41863d1513b5fcf008f4bb33ba65  scripts/build_figures.py
0cae92ab813b4be360ab3478edfecd6ae7c076dbc4a3bad4a61e1462fe2c6b87  figures/fig1_hyperuniform_rigidity.pdf
82dae847560cd58595915c701e9ed648841d5e14b1fe20a292bb9cd1ae9f2ec9  figures/fig2_bulk_boundary_scar.pdf
1b1258067c857e7edddf3647eea35243af4437cfab9d1cb40471295d6ec97aaa  figures/fig3_porter_thomas_and_whitening.pdf
8ac0be3e23e3ceb16662095d72dc7b3d85b9b642be41781e5969d757dc90fd54  figures/fig4_scaling_and_dimensional_transition.pdf
93dc862bcf16f676caa96b1d372fc1d1baa6dd82428857a7043901041f4c0212  monograph_v3_backup.tex
9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025  monograph.tex
9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852  monograph.pdf
cf6366b2d919130b4717b647155a885fd1f9997225393fe569479310abb937f7  monograph.log
c84ef685233b3878ba8cb5d2c14cffbfe1768be625e3d6af50db1d650811fc4b  logs/monograph_revision.log
```
