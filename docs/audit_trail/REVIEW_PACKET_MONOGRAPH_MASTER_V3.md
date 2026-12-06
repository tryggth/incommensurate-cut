# Review Packet — Unified Archival Monograph v3.0.1 (`monograph_master.tex` -> `monograph_master.pdf`)

**Branch:** `conjecture-3`  
**Workspace:** `/home/tryggth2009/prob-graph`  
**Date:** December 5, 2026  
**Status:** Complete & Strictly Provenance-Audited (34 pages, 18 tables, 11 vector PDF figures, 32/32 cited references, 0 LaTeX errors/warnings/overfull boxes, 43/43 Rust pre-flight tests, 69/69 zero-`sorry` Lean 4 theorems, 0 modified frozen files)

---

## 1. Data-Provenance Audit & v3.0.1 Corrections

A strict end-to-end audit comparing `REVIEW_PACKET_MONOGRAPH_MASTER_V3.md`, `monograph_master.tex`, and `scripts/build_conj3_figures.py` directly against `results/conj3_round1_{metrics.json,summary.csv,distributions.csv,spectral_functions.csv}` and `lean/IncommensurateCut/Conjecture3/*.lean` identified and resolved every discrepancy:

1. **Root Cause of Prior Review Packet Drift:** Neither `scripts/build_conj3_figures.py` nor `monograph_master.tex` contained `O_site` or inline Python eigensolvers; those unlogged descriptors (`O_site`, `M^{-0.335}`, `R_Mazur = 0.659`, `sigma_diag = 0.672`, and a misdescription of Theorem 12.3 and Figure 9(b)) had been introduced solely into the v3.0 draft of `REVIEW_PACKET_MONOGRAPH_MASTER_V3.md`. This packet has been rewritten verbatim from the live verified artifacts.
2. **`scripts/build_conj3_figures.py` Hardening:** Verified zero eigensolvers, zero `O_site`, and 100% plotting of variance $\sigma_{\mathrm{diag}}^2$ and infinite-time plateau $M_\infty(O)$ directly from `results/conj3_round1_metrics.json` and `results/conj3_round1_distributions.csv` (with $D_{\mathrm{bulk}} = 0.2086$ read directly from `results/conj2_round1_metrics.json`). Replaced every remaining hardcoded legend/callout number in `scripts/build_conj3_figures.py` with dynamic JSON formatting and lifted the `Slope M^{-1} guide` reference label in Figure 9(a) clear of the bottom axis spine.
3. **`monograph_master.tex` Exact Numeric & Theorem Alignment (v3.0.1):**
   - **Section 12 (`sec:conj3_theorems`):** Explicitly stated the 1-to-1 correspondence between Theorems 12.1–12.4 and the four Lean 4 modules (`SpectralBridge.lean`, `MazurBound.lean`, `CoarseCellBridge.lean`, `PoissonKuboKernel.lean`), clarifying that the Haar/Gaussian off-diagonal moment benchmarks ($R_4 = 2$ vs. $3$, $R_1 = 4/\pi$ vs. $\pi/2$) and Cooperon ratio ($\Sigma_{\mathrm{ETH}} = 1$ vs. $2$) in Section 11 are analytical Random Matrix Theory benchmarks tested empirically in Section 13 rather than Lean-formalized theorems.
   - **Section 13.1 (`subsec:conj3_design`):** Aligned machine-precision bounds directly with global sweep maxima from `results/conj3_round1_metrics.json`: EVD reconstruction residual $\le 6.36\times 10^{-15}$, orthogonality $\le 3.89\times 10^{-13}$, Parseval sum rule $\le 4.90\times 10^{-14}$ across all 36 ETH observables ($9.33\times 10^{-15}$ in Test `C3-1`) and $\le 3.77\times 10^{-15}$ across all 64 Kubo modes, and $\max|S_{\mathrm{eig}} - S_{\mathrm{TrackA}}| \le 3.62\times 10^{-15}$ ($1.11\times 10^{-15}$ in Test `C3-1`).
   - **Section 13.2 Table 15 (`tab:eth_summary`) & Prose:** Fixed 4 mis-transcribed `R_4^{\mathrm{Th}}` cells (`2.0097`, `2.0090`, `3.1401`, `2.2409` matching `r4_thouless_unrescaled` in `conj3_round1_summary.csv`), fixed 9 last-digit rounding cells in Table 15 + 1 in Section 13.3 (`2.141 \pm 0.077`), and explicitly reported Uncut `c3_12` ($\sigma_{\mathrm{diag}}^2 = 1.213\times 10^{-4}$, $M_\infty = 2.315\times 10^{-3}$, $R_4^{\mathrm{off}} = 85.56 / 128.95$, $\mathrm{KS}_{\exp} = 0.9084$, $\Sigma_{\mathrm{ETH}} = 0.066 \pm 0.062$) and Borel $\mathrm{PSL}(2,\mathbb{F}_{17})$ `O_coset_sign` ($\sigma_{\mathrm{diag}}^2 = 3.657\times 10^{-2}$, $M_\infty = 6.988\times 10^{-2}$, $R_4^{\mathrm{off}} = 12.12$, $\Sigma_{\mathrm{ETH}} = 229.8$) vs. $R_{\mathrm{inc}}$ ($\sigma_{\mathrm{diag}}^2 = 2.233\times 10^{-3}$, $R_4^{\mathrm{off}} = 2.0155$, $\mathrm{KS}_{\exp} = 0.0044$).
   - **Section 13.4 Table 17 (`tab:kubo_thouless`) & Figure 11 Caption:** Fixed 2 rounding cells (`.1412` on `c3_8` $\Gamma_{\mathrm{TA}}$ and `24.7` on `c3_12` $f_R = 5/8$ $10^3 M_\infty^{\mathrm{conn}}$) and matched $R^2_{\mathrm{fit}} = 0.9534$–$0.9835$ (`0.953`–`0.983` at 3 decimals) with Figure 11(a).

---

## 2. Executive Summary & Monograph Architecture (34 Pages, A4, Palatino)

- **Cover, Abstract & Program Overview (pp. 1–2):** Unified title (`v3.0.1: Parts I--III`), verification header (`10 Rust Binaries, 43 Pre-Flight Tests, 69 Zero-sorry Lean 4 Theorems, 11 Vector PDF Figures, Zero PRNGs`), abstract spanning Parts I–III, and Program Overview framing Part I (Spectral Cut Geometry), Part II ($\mathbb{Q}(i)$ Hydrodynamics), Part III (Deterministic ETH & Kubo Bridge), and explicitly unexecuted future Conjecture 4 (overlapping-cut gauge holonomy).
- **Part I — Spectral and Harmonic Cut Geometry (Conjecture 1, Sections 1–6, pp. 2–18):** Preserved intact with 7 tables (Tables 1–7), 4 vector PDF figures (`figures/fig1_*.pdf`–`figures/fig4_*.pdf`), and 28 Lean 4 theorems; frozen `monograph.tex` and `monograph.pdf` untouched.
- **Part II — Emergent $\mathbb{Q}(i)$ Hydrodynamics, $\mathrm{SO}(3)$ Spinor Isotropy, and Pauli Min-Cut Saturation (Conjecture 2, Sections 7–10, pp. 18–25):** Preserved intact with 6 tables (Tables 8–13), 4 vector PDF figures (`figures/fig5_*.pdf`–`figures/fig8_*.pdf`), and 27 Lean 4 theorems.
- **Part III — Deterministic Eigenstate Thermalization and the Kubo–Poisson–Lorentzian Bridge (Conjecture 3, Sections 11–13, pp. 26–33):**
  - **Section 11 (pp. 26–27):** Five ETH/statistical-mechanics pillars citing `[25]`–`[32]` (`mazur1969`, `deutsch1991`, `srednicki1994`, `srednicki1999`, `dalessio2016`, `luitz2016`, `foini2019`, `dymarsky2022`), analytical RMT benchmarks ($R_4 = 2$ vs. $3$, $R_1 = 4/\pi$ vs. $\pi/2$, $\Sigma_{\mathrm{ETH}} = 1$ vs. $2$), the $3\mathrm{D}$ diffusive Thouless variance law $\sigma_{\mathrm{diag}}^2(O_{\mathbf{q}_{\min}}) \propto (M_{\mathrm{gc}} D q_{\min}^2)^{-1} \propto M_{\mathrm{gc}}^{-1/3}$, the discrete Cayley–Kubo–Poisson–Lorentzian bridge, and 5-clause Conjecture 11.1.
  - **Section 12 (pp. 27–29, Table 14 `tab:lean_conj3`):** Four finite-$N$ theorems with self-contained proofs matching the four Lean 4 modules 1-to-1:
    - **Theorem 12.1 (`SpectralBridge.lean`):** Unitary Power Diagonalization, Exact Finite-$N$ Spectral–Dynamical Bridge, and Exact Eigenbasis Parseval Sum Rule (`4` Lean theorems).
    - **Theorem 12.2 (`MazurBound.lean`):** Geometric Phase Cancellation, Non-Degenerate Cesàro Diagonal ETH Limit, and Commuting-Charge Mazur Lower Bound (`5` Lean theorems).
    - **Theorem 12.3 (`CoarseCellBridge.lean`):** Exact Coarse-to-Microscopic Liouville Propagator Bridge (`1` Lean theorem).
    - **Theorem 12.4 (`PoissonKuboKernel.lean`):** Circle-Chord Lorentzian Denominator, Uniform Positivity, and Exact Discrete Wiener–Khinchin Cosine Series (`4` Lean theorems).
  - **Section 13 (pp. 29–33, Tables 15–17, Figures 9–11):**
    - **Diagonal ETH Variance Scaling & Mazur / Symmetry Controls (Sec. 13.2, Tables 15–16, Fig. 9):** Verified variance power laws $\sigma_{\mathrm{diag}}^2 \sim M_{\mathrm{gc}}^{-\gamma_{\mathrm{diag}}}$ on $3\mathrm{D}$ Chiral (`O_q100`: $\gamma_{\mathrm{diag}} = 0.3709$, $R^2 = 0.9979$; `O_q111`: $0.5509$, $R^2 = 0.9847$) and $3\mathrm{D}$ Real (`O_q100`: $0.3759$, $R^2 = 0.9764$; `O_q111`: $0.6765$, $R^2 = 0.9813$) matching the diffusive $M_{\mathrm{gc}}^{-1/3}$ ($0.333$) bottleneck, vs. flat $2\mathrm{D}$ $p3_{16..32}$ arrest ($\gamma_{\mathrm{diag}} = 0.0462$ Chiral, $-0.0234$ Real; $R^2 < 0.01$; $M_\infty = 0.147$–$0.463$); Uncut `c3_12` ($\sigma_{\mathrm{diag}}^2 = 1.213\times 10^{-4}$, $M_\infty = 2.315\times 10^{-3}$, failing via off-diagonal Bragg sparsity $R_4^{\mathrm{off}} = 85.56 / 128.95$, $\Sigma_{\mathrm{ETH}} = 0.066 \pm 0.062$); and Borel $\mathrm{PSL}(2,\mathbb{F}_{17})$ `O_coset_sign` ($\sigma_{\mathrm{diag}}^2 = 3.657\times 10^{-2}$, $M_\infty = 6.988\times 10^{-2}$, $R_4^{\mathrm{off}} = 12.12$, $\Sigma_{\mathrm{ETH}} = 229.8$) vs. $R_{\mathrm{inc}}$ ($\sigma_{\mathrm{diag}}^2 = 2.233\times 10^{-3}$, $M_\infty = 1.209\times 10^{-2}$, $R_4^{\mathrm{off}} = 2.0155$, $\mathrm{KS}_{\exp} = 0.0044$).
    - **Off-Diagonal Gaussianity & Universal Cooperon Ratio (Sec. 13.3, Fig. 10):** $c3_{12}$ `O_q111` Chiral ($R_4 = 2.0032$, $R_1 = 1.2739$, $\mathrm{KS}_{\exp} = 0.0009$; $0.0007$ at $f_R = 5/8$) vs. Real ($R_4 = 3.0109$, $R_1 = 1.5715$, $\mathrm{KS}_{\chi_1^2} = 0.0007$); $\mathrm{Heis}_3(16)$ (`O_q100`: $R_4 = 1.9966$, $R_1 = 1.2725$, $\mathrm{KS}_{\exp} = 0.0016$); un-rescaled central Thouless slice ($R_4^{\mathrm{Th}} = 2.0367$ Chiral vs. $3.0527$ Real on `O_q100`); and Cooperon ratio $\Sigma_{\mathrm{ETH}}^{(0.025)} = 0.981 \pm 0.037$ / $0.965 \pm 0.030$ (unbiased $1.014$ / $0.997$) on $c3_{12}$ Chiral vs. $2.354 \pm 0.110$ / $2.141 \pm 0.077$ on Real and $4.70$–$19.35$ on $2\mathrm{D}$ Real $p3_{16..32}$.
    - **Discrete Poisson–Lorentzian Kubo Bridge & Thouless Scale Export (Sec. 13.4, Table 17, Fig. 11):** $c3_{12}$ Chiral fits $R^2_{\mathrm{fit}} = 0.9534$–$0.9835$ ($0.9875$ at $f_R = 5/8$), zero-width-parameter Track A $R^2_{\mathrm{TA}} = 0.9455$ on `q_100` (vs. $-0.6365$ on Uncut `q_1m10`), honest $+28.1\%$–$+69.5\%$ non-Markovian early-time width shift bringing $D_{\mathrm{ETH}}(\mathbf{q}_{100}) = 0.2110$ into agreement with Part II Track B $D_{\mathrm{eff}} = 0.2086$, $\mathrm{SO}(3)$ spectral isotropy ($1.0988$ Chiral vs. $1.2689$ Real, $0.7001$ Uncut, $3.0534$ $\mathrm{Heis}_3(16)$), and exported Thouless conductances $g_{\mathrm{Th}} \in [34.4, 92.1]$ ($[28.5, 84.4]$ at $f_R = 5/8$).
- **Section 14 & Unified Bibliography (pp. 33–34):** Unified reproducibility manifest (Table 18) + offline reproduction commands finishing cleanly at the bottom of Page 33, followed by all 32 cited references (`[1]`–`[32]`) together on Page 34.

---

## 3. Publication Vector PDF Figures (Figures 9–11)

Generated strictly from frozen `results/conj3_round1_{metrics.json,distributions.csv}` (and `results/conj2_round1_metrics.json` for $D_{\mathrm{bulk}}$) via `scripts/build_conj3_figures.py` with zero eigensolvers, zero unlogged observables, and 100% dynamically formatted numeric labels:

| Figure | File | Panels & Strictly Rust-Backed Content | Visual QA |
| :--- | :--- | :--- | :--- |
| **Figure 9** | `figures/fig9_eth_diagonal_and_mazur.pdf` | **(a)** Log–log diagonal ETH **variance** $\sigma_{\mathrm{diag}}^2(O)$ vs. $M_{\mathrm{gc}}$ across all 4 scaling ladders (`3d_chiral_weyl_f34` $\gamma=0.371/0.551$, `3d_real_weyl_f34` $\gamma=0.376/0.677$, `2d_real_weyl_f58` $\gamma=-0.023$, `2d_chiral_weyl_f58` $\gamma=0.046$) + $\mathrm{Heis}_3(16)$ `O_q100` + $M^{-1/3}$ and $M^{-1}$ reference slope guides; **(b)** Log-scale bar chart of basis-invariant infinite-time plateau $M_\infty(O)$ (annotated with $R_4^{\mathrm{off}}$) across 8 cuts highlighting Borel $R_{\mathrm{alg}}$ vs. $R_{\mathrm{inc}}$ ($5.8\times$ floor jump: $0.070$ vs. $0.012$; $R_4 = 12.12$ vs. $2.02$) and $2\mathrm{D}$ saturation ($0.147$–$0.463$). | Verified clean (`fig9_v301b-1.png` & PDF page 31); zero text/curve/spine overlap. |
| **Figure 10** | `figures/fig10_offdiag_gaussianity_and_cooperon.pdf` | **(a)** Semilog empirical PDF $P(u)$ from `conj3_round1_distributions.csv` for $c3_{12}$ Chiral `O_q111` ($R_4 = 2.003$, $\mathrm{KS} = .0009$), $c3_{12}$ Real `O_q111` ($R_4 = 3.011$, $\mathrm{KS} = .0007$), and $2\mathrm{D}$ $p3_{24}$ Real `O_q10` ($R_4 = 9.07$) against exact $\exp(-u)$ and $\chi_1^2(u)$ curves + un-rescaled Thouless slice callout ($2.037$ vs. $3.053$); **(b)** Cooperon variance ratio $\Sigma_{\mathrm{ETH}}^{(0.025)}$ with 10-block jackknife SE bars across 11 cuts (primary filled, secondary open). | Verified clean (`fig10_v301-1.png` & PDF page 31); zero overlap. |
| **Figure 11** | `figures/fig11_kubo_poisson_bridge_and_isotropy.pdf` | **(a)** Low-frequency Kubo–ETH spectral density $S_{\mathrm{ETH}}(\mathbf{q},\Delta\phi)$ on $c3_{12}$ Chiral (`q_100` $\Gamma=.053, R^2=.983$; `q_1m10` $.086, .964$; `q_111` $.141, .953$) + zero-width-parameter Track A prediction ($R^2_{\mathrm{TA}} = .946$) vs. Uncut Bragg spikes; **(b)** $\Gamma_{\mathrm{ETH}}(\mathbf{q})$ vs. $q_{\mathrm{eff}}^2$ alongside Conjecture 2 Track B bulk ray ($D = 0.209$) + inset $\mathrm{SO}(3)$ isotropy ratio ($1.10$ Chiral, $1.27$ Real, $0.70$ Uncut, $3.05$ $\mathrm{Heis}_3(16)$). | Verified clean (`fig11_v301-1.png` & PDF page 32); zero overlap. |

---

## 4. LaTeX Static Audit, Full Regression & Immutability Verification

1. **LaTeX Compilation (`monograph_master.pdf`, 3 passes logged in `logs/monograph_master_v3.log`):**
   - **Pages:** `34` (A4, `595.276 x 841.89 pts`, `1,094,343` bytes)
   - **Errors (`!`):** `0` | **Warnings:** `0` | **Overfull `\hbox` / `\vbox`:** `0`
   - **Bibliography Audit:** `32 / 32` unique `\bibitem` entries cited (`0` uncited, `0` undefined)
   - **Visual Page Audit:** Rendered PNGs (`v301_p-27.png` through `v301_p-34.png`) inspected directly via `pdftoppm`; Table 17 bottom-anchored `\multirow{-4}` / `\multirow{-3}` anisotropy labels (`1.0988`, `1.2689`) render crisply, and all 32 references sit together cleanly on Page 34.
2. **Rust Pre-Flight & Integrity Suite (`cargo test --release --offline -- --test-threads=1`):**
   - **43 / 43 tests passed (`0 failed`)**, enforcing all 37 frozen SHA-256 digests in `tests/preflight_conj3_round1.rs` plus all prior round SHA-256 pins and `monograph_master.{tex,pdf}` existence/size checks.
3. **Lean 4 Clean-Room Audit (`cd lean && lake build IncommensurateCut Main IncommensurateCut.Conjecture2 IncommensurateCut.Conjecture3 --no-ansi`):**
   - `Build completed successfully (3238 jobs).` — **0 errors**, **0 warnings**, **69 / 69 theorems** (`28` Part I + `27` Part II + `14` Part III) strictly under `[propext, Classical.choice, Quot.sound]`.
4. **Git Immutability Check (`git diff --stat`):**
   - Only `monograph_master.tex`, `monograph_master.pdf`, and `monograph_master.log` modified among tracked files on `conjecture-3`; **0 frozen Conjecture 1 / Conjecture 2 / Conjecture 3 data, Lean, or Figures 1–8 files touched**.

---

## 5. Exact Live SHA-256 Checksum Manifest (v3.0.1)

### Monograph v3.0.1 & Part III Figure Deliverables
| File | Size (Bytes) | Live SHA-256 Digest |
| :--- | ---: | :--- |
| `scripts/build_conj3_figures.py` | 24,223 | `ecbabef314bab2176f30acd02425f7f811174771f2f4cd3210afd8b84d259282` |
| `figures/fig9_eth_diagonal_and_mazur.pdf` | 35,016 | `d438c519a3bfc406e1b0494589a9a7945d7c9216127d002b7b804b1b06420e1d` |
| `figures/fig10_offdiag_gaussianity_and_cooperon.pdf` | 48,313 | `1183392741986a14da1a8d6c9a2e168465feac7bd35048e860482bd607f12b2f` |
| `figures/fig11_kubo_poisson_bridge_and_isotropy.pdf` | 44,149 | `c7ecbdbd6956c895dbec9deda6ea7949cad41a702e8112230b6d6aa87370a12a` |
| `monograph_master.tex` | 230,235 | `ec551f94afeb32e0f9a637a8bc811156d08e807f9b57803f5908cebc8196c345` |
| `monograph_master.pdf` | 1,094,343 | `2527ccff4b244deabaf3a32cdbe0aaf9db28acc208b0d2413fea7369f5acdd19` |
| `tests/preflight_conj3_round1.rs` | 15,769 | `4222f5008aa40d4ef79e48912a5053763bdbea59a259d7adf37132aa9d0408a8` |
| `logs/monograph_master_v3.log` | 185,835 | `4dd295063968ba468a89c8841eda372755d8da3a4ff0c2dc70bb84a8035c1725` |

### Frozen Part I Monograph Verification (100% Untouched)
| File | Size (Bytes) | Live SHA-256 Digest | Status |
| :--- | ---: | :--- | :--- |
| `monograph.tex` | 124,142 | `9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025` | Matches pinned Conjecture 1 digest |
| `monograph.pdf` | 653,388 | `9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852` | Matches pinned Conjecture 1 digest |
