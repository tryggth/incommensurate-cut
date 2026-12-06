# Clean-Room Hostile Red-Team Audit (`v4.0.0` Pre-Release Gate)

**Target Repository:** `/home/tryggth2009/prob-graph`  
**Git Branch / Commit:** `redteam-reorg` @ `4749897` (`main`, `conjecture-4`, tag `v4.0-conjecture4`)  
**Audit Posture:** Strictly read-only adversarial review combining (1) Lean 4 formal-methods *"Mechanical Oracle"* auditing, (2) computational statistical-physics & numerical linear-algebra auditing, and (3) hostile journal refereeing (*Commun. Math. Phys.* / *Ann. Henri Poincaré* / analytic number theory).  
**Manuscript Audited:** `monograph_master.tex` (`1,994` lines, `43` pp., `21` tables, `43` references) alongside all `23` `.lean` files (`4,487` LOC), all Rust library/binary/test files (`src/*`, `tests/preflight*.rs`), all `4` Python figure scripts (`scripts/build_*_figures.py`), all `43` result artifacts (`12` JSON, `31` CSV), and repository packaging metadata.

---

## Executive Summary & Release Gate Verdict

> ### **RELEASE GATE VERDICT: `BLOCK RELEASE` — DO NOT TAG `v4.0.0` OR MINT A ZENODO DOI**

Minting an immutable Zenodo DOI on commit `4749897` in its current state would permanently archive:
1. **Zero public release metadata or software/content license** (none of `README.md`, `CITATION.cff`, `.zenodo.json`, `LICENSE*`, `scripts/verify_all.sh`, or `SHA256SUMS.txt` exist anywhere in the repository, git history, stash, or reflog — defaulting legally to *"All Rights Reserved"*).
2. **A mathematically false matrix, false inverse, zero-flux trap, and faked arithmetic in Theorem 15.4** (`monograph_master.tex:1677–1683`), which directly contradicts the actual theorem proved in `ChiralTriangleFlux.lean` and tested in `src/conj4/covers.rs`.
3. **A falsified universality claim in Conjecture 4(2)** (`monograph_master.tex:1623, 1795`) contradicted by the repository's own `results/conj4_round2_metrics.json` rows omitted from Table 19 (`Heis_3` at $E_0 = -6.5$ has $f_{\mathrm{exact}} = 68.7\%\text{--}75.3\%$; $\mathrm{PSL}_q$ at $E_0 = -6.5$ has $f_{\mathrm{exact}} = 87.9\%\text{--}91.0\%$; $p3_{24}$ at $f_R = 5/8$ collapses to $f_{\mathrm{harm}} = 10.2\%$ at $\eta = 1/4$).
4. **Silent reproducibility breakage** on clean external machines: hardcoded `/home/tryggth2009/prob-graph` paths in all `4` Python figure scripts; wall-clock durations embedded in all `12` `results/*.json` files; a CPU-speed conditional branch in `src/main.rs:146–173` that silently drops the `q = 23` closed-bulk record on slower hardware; `449` GNU-only `sha256sum` shell invocations across `11` test files; `17` malformed RFC-4180 CSVs corrupted by unquoted commas; and a `lean/lakefile.toml` default target that silently skips `78` of `106` Lean 4 theorems under `lake build`.
5. **Direct code-vs-LaTeX formula mismatches** in primary observables (`vh` RMS vs. arithmetic mean diverging by up to `40%`; `degeneracy_fraction` computed *before* null-kernel filtering; quadratic vs. linear `G_deg` weights; $\sigma > 10^{-5}$ vs. $\sigma > 10^{-10}$ SVD threshold; false relation $g_3^3 = I$ on $c3_m$; non-degeneracy hypothesis `Function.Injective z` in `MazurBound.lean` invalidating its degenerate-spectrum citations; assumed Hodge existence in `CombinatorialHodge.lean`; jet-only proof and missing `\begin{proof}` for Theorem 8.4).

### Master Finding Scorecard (`41` Total Findings)

| Severity | Count | Finding IDs |
|---|---:|---|
| **`[CRITICAL]`** | **5** | `CRITICAL-1` through `CRITICAL-5` (release-blocking scientific, mathematical, legal, and reproducibility failures) |
| **`[MAJOR]`** | **16** | `MAJOR-1` through `MAJOR-16` (Lean/LaTeX scope mismatches, Rust/LaTeX formula errors, malformed CSVs, misapplied citation scope, stale counts, fresh-clone traps) |
| **`[MINOR]`** | **14** | `MINOR-1` through `MINOR-14` (rounding/copy-paste errors, metric nuances, bibliography precision, symbol collisions) |
| **`[REORG]`** | **6** | `REORG-1` through `REORG-6` (Phase 2 Cargo/Lean/test/script/root/release refactoring blueprint) |

| ID | Severity | Front | Location | Concise Summary |
|---|---|---|---|---|
| `CRITICAL-1` | `[CRITICAL]` | 5 | Repo root / `scripts/` | `README.md`, `CITATION.cff`, `.zenodo.json`, `LICENSE*`, `scripts/verify_all.sh`, `SHA256SUMS.txt` are completely absent from tree & git history |
| `CRITICAL-2` | `[CRITICAL]` | 1, 2 | `monograph_master.tex:1677–1683` | Theorem 15.4 prints a gauge-real $H_{\mathrm{tri}}$ ($\Phi_{012} \equiv 0$), a non-inverse $G_{\mathrm{tri}}$, and false arithmetic ($1536 - 704i$ vs. $1536 + 1152i$), contradicting `ChiralTriangleFlux.lean` |
| `CRITICAL-3` | `[CRITICAL]` | 3, 4 | `monograph_master.tex:1623, 1772–1777, 1795` | Conjecture 4(2) off-spectrum cure ($f_{\mathrm{exact}} \ll 1$) is falsified by omitted `conj4_round2_metrics.json` rows (`Heis_3` $75.3\%$, $\mathrm{PSL}_q$ $88\%\text{--}91\%$, $p3_{24}$ $f_R=5/8$ collapse to $10.2\%$) |
| `CRITICAL-4` | `[CRITICAL]` | 2, 5 | `results/*.json`, `src/main.rs:146–173` | Wall-clock timing floats break JSON SHA-256 determinism across all 12 JSONs; `est_q23 < 180.0` silently omits `q=23` `A_closed_bulk` on slower CPUs |
| `CRITICAL-5` | `[CRITICAL]` | 2 | `monograph_master.tex:1613, 476`, `conj4_round{1,2}.rs`, `stats.rs:91–97` | `vh` is RMS in Rust vs. arithmetic mean in LaTeX (up to $40\%$ divergence); `degeneracy_fraction` is computed pre-null-filter in Rust (`5.5%–11.8%` on $\Sigma_{\partial R}$) |
| `MAJOR-1` | `[MAJOR]` | 1, 5 | `lean/lakefile.toml:4`, `monograph_master.tex:1932` | `cd lean && lake build` compiles only Part I (`28` theorems), silently skipping all `78` theorems of Parts II–IV |
| `MAJOR-2` | `[MAJOR]` | 1 | `monograph_master.tex:417–420`, `CutRankHolography.lean:192–258` | Example 3.4 prints self-looped $\mathrm{diag}(0,0,1,1)$ (violating $H_{uu}=0$) while claiming certification by `CutRankHolography.lean`, which proves a different loop-free matrix |
| `MAJOR-3` | `[MAJOR]` | 1 | `MazurBound.lean:175–211`, `monograph_master.tex:1341–1360` | Theorem 12.2 / `MazurBound.lean` require `Function.Injective z` (non-degenerate spectrum), invalidating citations for degenerate Uncut $c3_m$ & Borel $R_{\mathrm{alg}}$ |
| `MAJOR-4` | `[MAJOR]` | 1 | `CombinatorialHodge.lean:112–121`, `monograph_master.tex:144, 1721` | Lean assumes Hodge decomposition existence (`hdecomp`) rather than proving Eckmann's existence theorem; variable collision (`γ` vs. `h`) & unused `_hZ1` |
| `MAJOR-5` | `[MAJOR]` | 1 | `ChiralIsotropy.lean:1–404`, `monograph_master.tex:984–1008` | Lean proves polynomial divisibility only on quadratic jet (no trigonometric Bloch matrix / $O(t^3)$ remainder bound); Theorem 8.4 has no `\begin{proof}` block; $O(t)$ drift is uniaxial, not $\mathrm{SO}(3)$ |
| `MAJOR-6` | `[MAJOR]` | 1 | `SchurScarBound.lean:79–86`, `CutRankHolography.lean:116–172` | `block_resolvent_restriction` assumes `IsUnit(H_eff - E_0 I)` instead of deducing it (Prop. 3.2(1)); `CutRankHolography` lacks spectral-edge bridge, $\min(|\partial R|,|\partial E|)$ bound, and Prop. 3.3(3) |
| `MAJOR-7` | `[MAJOR]` | 1, 3 | `monograph_master.tex:452–453, 925, 1018–1022, 1319, 1414` | Stale theorem counts (`55` in Part II, `69` in Part III), swapped Table 1 counts (`6,5` vs. `7,4`), stale Table 8 line counts (`1,004` vs. `1,022`), `4` unaudited `Conjecture2` theorems |
| `MAJOR-8` | `[MAJOR]` | 2 | `monograph_master.tex:288`, `src/round6/crystal3d.rs:98–125` | False algebraic relation "$g_3^3 = I$" on $c3_m$: actual $g_3 = (1,0,0;1)$ has $g_3^3 = (1,1,1;0) \neq I$ (order $3m$ screw axis) |
| `MAJOR-9` | `[MAJOR]` | 2 | `monograph_master.tex:552–556`, `src/round4/impedance.rs:118–264` | Eq. (19) `G_deg` uses quadratic $p_u^2$ weights (not linear $p_u$) and mixes 70% bulk numerator with 100% active denominator, invalidating $G_{\mathrm{deg}} \ge 1$ as an identity |
| `MAJOR-10` | `[MAJOR]` | 2 | `monograph_master.tex:337`, `src/round4/impedance.rs:22, 522–546` | Thin SVD tolerance for $G_{\mathrm{cut}}^{+/2}$ is $\sigma^2 > 10^{-10}$ ($\sigma > 10^{-5}$), 5 orders of magnitude looser than claimed $\sigma > 10^{-10}$ |
| `MAJOR-11` | `[MAJOR]` | 2 | `monograph_master.tex:1070`, `src/conj2/superop.rs:470–538` | Section 9.2 formula $S(\mathbf{q},n) = K^{-1}\mathbf{f}^\dagger A_n\mathbf{f}$ omits non-uniform cell weight $\pi_\beta = |C_\beta|/M_{\mathrm{gc}}$ and modulus $|\cdot|$ implemented in Rust |
| `MAJOR-12` | `[MAJOR]` | 2, 5 | `results/*.csv` (17/31 files) | Unquoted commas in `PSL(2,F_q)` / `SL(2,Z/mZ)/{+-I}` corrupt 17 CSVs (including ragged `round5` CSVs), requiring a manual `len(parts)==15` hack in `build_figures.py:341` |
| `MAJOR-13` | `[MAJOR]` | 2, 5 | `scripts/build_*_figures.py` | Hardcoded `/home/tryggth2009/prob-graph` in all 4 scripts breaks external runs; halo-free $\lambda < -0.2$ $H_{\mathrm{eff}}$ recovery (`0.4366`, `0.1326`) exists only in Python (`build_figures.py:279–294`) with zero Rust code and zero jackknife SE |
| `MAJOR-14` | `[MAJOR]` | 2, 3 | `monograph_master.tex:136, 565` | Claimed `"389 Hermitian diagonalizations"` is wrong (`408` recorded, `422` executed); EVD reconstruction/orthogonality verification ran on only `263` of them (Rounds 3–6) |
| `MAJOR-15` | `[MAJOR]` | 4 | `monograph_master.tex:171, 1986` (`\bibitem{bhy2017}`) | Cites Bauerschmidt–Huang–Knowles–Yau (2017) for fixed-degree $d$-regular GOE statistics, when that paper proves GOE only for growing $d \in [N^\alpha, N^{2/3-\alpha}]$ |
| `MAJOR-16` | `[MAJOR]` | 5 | `tests/preflight*.rs`, `Cargo.toml`, `lean/lakefile.toml`, `.gitignore` | `449` non-portable GNU `sha256sum` shell calls; stale `0.1.0` Cargo/Lake manifests missing license/authors/repo; tracked `.aux/.log/.out` clutter & stale v1 monograph |

---

## 1. Front 1 — "Mechanical Oracle" Audit: Lean 4 Type Signatures vs. LaTeX Claims (All 23 `.lean` Files, 106 Audited Theorems)

### 1.1 Complete File-by-File Inventory of `lean/`

Every `.lean` file in `lean/` (excluding `.lake/`) was audited line-by-line. Zero `sorry` tokens and zero custom `axiom` declarations exist anywhere in `lean/`. However, `17` of the `23` files (`78` of `106` audited theorems) are completely unreachable from `cd lean && lake build`:

| # | File (relative to `lean/`) | Actual LOC | LaTeX Table LOC | `theorem` Decls | `lemma` Decls | `#print axioms` Count | Compiled by `lake build`? |
|---:|---|---:|---:|---:|---:|---:|:---:|
| 1 | `IncommensurateCut.lean` | 14 | — | 0 | 0 | 0 | **YES** |
| 2 | `Main.lean` | 48 | — | 0 | 0 | **28** (Part I) | **YES** |
| 3 | `IncommensurateCut/ArithmeticResolvent.lean` | 172 | — *(Table 1: `6` thms!)* | **7** | 2 | 7 | **YES** |
| 4 | `IncommensurateCut/SchurScarBound.lean` | 274 | — *(Table 1: `5` thms!)* | **4** | 1 | 4 | **YES** |
| 5 | `IncommensurateCut/CutRankHolography.lean` | 314 | — *(Table 1: `11` thms)* | 11 | 9 | 11 | **YES** |
| 6 | `IncommensurateCut/CommensurateSymmetry.lean` | 233 | — *(Table 1: `6` thms)* | 6 | 3 | 6 | **YES** |
| 7 | `IncommensurateCut/Conjecture2.lean` | 47 | **48** *(Table 8)* | 0 | 0 | **27** (Part II) | **NO** |
| 8 | `IncommensurateCut/Conjecture2/CayleyUnitary.lean` | 321 | **305** *(Table 8)* | **9** | 8 | **6** *(3 skipped)* | **NO** |
| 9 | `IncommensurateCut/Conjecture2/LaxMoriZwanzig.lean` | 147 | **146** *(Table 8)* | **5** | 2 | **4** *(1 skipped)* | **NO** |
| 10 | `IncommensurateCut/Conjecture2/CutFluxBound.lean` | 468 | 468 *(Table 8)* | 7 | 5 | 7 | **NO** |
| 11 | `IncommensurateCut/Conjecture2/ChiralIsotropy.lean` | 404 | **402** *(Table 8)* | 10 | 3 | 10 | **NO** |
| 12 | `IncommensurateCut/Conjecture3.lean` | 34 | 34 *(Table 14)* | 0 | 0 | **14** (Part III) | **NO** |
| 13 | `IncommensurateCut/Conjecture3/SpectralBridge.lean` | 172 | 172 *(Table 14)* | 4 | 5 | 4 | **NO** |
| 14 | `IncommensurateCut/Conjecture3/MazurBound.lean` | 247 | 247 *(Table 14)* | 5 | 3 | 5 | **NO** |
| 15 | `IncommensurateCut/Conjecture3/CoarseCellBridge.lean` | 85 | 85 *(Table 14)* | 1 | 0 | 1 | **NO** |
| 16 | `IncommensurateCut/Conjecture3/PoissonKuboKernel.lean` | 155 | 155 *(Table 14)* | 4 | 2 | 4 | **NO** |
| 17 | `IncommensurateCut/Conjecture4.lean` | 47 | 47 *(Table 18)* | 0 | 0 | **26** (Part IV R1) | **NO** |
| 18 | `IncommensurateCut/Conjecture4/CechCurvature.lean` | 232 | 232 *(Table 18)* | 12 | 2 | 12 | **NO** |
| 19 | `IncommensurateCut/Conjecture4/UniformCoverDivergence.lean` | 82 | 82 *(Table 18)* | 3 | 0 | 3 | **NO** |
| 20 | `IncommensurateCut/Conjecture4/CombinatorialHodge.lean` | 153 | 153 *(Table 18)* | 4 | 4 | 4 | **NO** |
| 21 | `IncommensurateCut/Conjecture4/ChiralTriangleFlux.lean` | 208 | 208 *(Table 18)* | 7 | 8 | 7 | **NO** |
| 22 | `IncommensurateCut/Conjecture4R2.lean` | 24 | 24 *(Table 18)* | 0 | 0 | **11** (Part IV R2) | **NO** |
| 23 | `IncommensurateCut/Conjecture4/PoleMechanism.lean` | 605 | 605 *(Table 18)* | 11 | 18 | 11 | **NO** |
| **Sum** | **23 `.lean` files (`17` proof + `6` aggregators)** | **4,487** | — | **110** | **75** | **106** | **28 / 106 (26.4%)** |

---

### 1.2 Detailed Formal-Methods Mismatches (`[CRITICAL]` / `[MAJOR]` / `[MINOR]`)

#### `[CRITICAL-2]` Theorem 15.4 (`monograph_master.tex:1677–1683`): Gauge-Real Matrix ($\Phi_{012} \equiv 0$), Non-Inverse $G_{\mathrm{tri}}$, and Faked Arithmetic
- **What `monograph_master.tex:1679–1682` (`\label{thm:chiral_witness}`) prints:**
  $$H_{\mathrm{tri}} = \begin{pmatrix} 0 & 1 & -i \\ 1 & 0 & i \\ i & -i & 0 \end{pmatrix}, \qquad G_{\mathrm{tri}} = \frac{1}{11}\begin{pmatrix} -6 & -12 & -4+12i \\ -12 & -6 & -4-12i \\ -4-12i & -4+12i & -6 \end{pmatrix},$$
  followed by the explicit proof computation (`L1682`):
  $$\operatorname{Tr}(P_0 G_{\mathrm{tri}} P_2 G_{\mathrm{tri}} P_1 G_{\mathrm{tri}}) = \frac{(-4+12i)(-4+12i)(-12)}{11^3} = \frac{1536 - 704i}{1331} = \frac{1536}{1331} - \frac{64}{121}i.$$
- **Three independent algebraic catastrophes:**
  1. **Zero-flux trap:** For the printed $H_{\mathrm{tri}}$, the cycle product is $H_{01} H_{12} H_{20} = (1)(i)(i) = -1 \in \mathbb{R}$. Under diagonal unitary gauge transformation $D = \mathrm{diag}(1, 1, -i)$,
     $$D^\dagger H_{\mathrm{tri}} D = \begin{pmatrix} 0 & 1 & -1 \\ 1 & 0 & -1 \\ -1 & -1 & 0 \end{pmatrix} \in \mathbb{R}^{3\times 3}.$$
     By the monograph's **own** Theorem 15.1(2),(4) (`cechFlux_conj_unitaryDiag` & `cechFlux_real_eq_zero`), the true Čech–Wilson flux of the printed $H_{\mathrm{tri}}$ is **identically $0$**, not $-64/121$!
  2. **Non-inverse:** Multiplying the printed matrices yields
     $$\bigl((H_{\mathrm{tri}} - \tfrac{1}{2}I)(11 G_{\mathrm{tri}})\bigr)_{00} = (-\tfrac{1}{2})(-6) + 1(-12) + (-i)(-4 - 12i) = 3 - 12 - 12 + 4i = -21 + 4i \neq 11.$$
     The printed $G_{\mathrm{tri}}$ is not $(H_{\mathrm{tri}} - \tfrac{1}{2}I)^{-1}$.
  3. **False complex arithmetic:**
     $$(-4 + 12i)^2 (-12) = (16 - 144 - 96i)(-12) = (-128 - 96i)(-12) = +1536 + 1152i \;\neq\; 1536 - 704i.$$
     The imaginary part was forced to $-704/1331 = -64/121$ to match the Lean conclusion despite multiplying completely wrong entries!
- **What `lean/IncommensurateCut/Conjecture4/ChiralTriangleFlux.lean:29–205` and `src/conj4/covers.rs:407–415` actually prove and test:**
  $$H_{\mathrm{tri}} = \begin{pmatrix} 0 & i & -i \\ -i & 0 & i \\ i & -i & 0 \end{pmatrix} \quad (H_{01}=H_{12}=H_{20}=+i,\; \Phi = (+i)^3 = -i), \qquad G_{\mathrm{tri}} = \frac{1}{11}\begin{pmatrix} -6 & -8+4i & -8-4i \\ -8-4i & -6 & -8+4i \\ -8+4i & -8-4i & -6 \end{pmatrix},$$
  giving $(G_{\mathrm{tri}})_{02}(G_{\mathrm{tri}})_{21}(G_{\mathrm{tri}})_{10} = \left(\frac{-8-4i}{11}\right)^3 = \frac{-128 - 704i}{1331} = -\frac{128}{1331} - \frac{64}{121}i \implies \Phi_{012} = -\frac{64}{121} \neq 0$.

#### `[MAJOR-1]` `lean/lakefile.toml:4` Default Build Target Silently Skips 78 of 106 Audited Theorems
- `monograph_master.tex:1932` directs external verifiers to run `cd lean && lake build` to audit all `106` Lean 4 theorems.
- `lean/lakefile.toml:4` declares `defaultTargets = ["IncommensurateCut", "Main"]`. Both `lean/IncommensurateCut.lean` and `lean/Main.lean` import **only** the 4 Part I modules (`28` theorems). Running `cd lean && lake build` **never touches or typechecks** `Conjecture2`, `Conjecture3`, `Conjecture4`, or `Conjecture4R2` (`78` theorems, `73.6%` of the formalization). A verifier must manually pass 4 undocumented module targets (`lake build IncommensurateCut.Conjecture2 IncommensurateCut.Conjecture3 IncommensurateCut.Conjecture4 IncommensurateCut.Conjecture4R2`).

#### `[MAJOR-2]` Example 3.4 (`monograph_master.tex:417–420`) vs. `CutRankHolography.lean:192–258`
- `monograph_master.tex:417–420` defines the rank-drop counterexample with $H_{EE} = \mathrm{diag}(0, 0, 1, 1)$ (giving $(H_{EE} - \tfrac{1}{2}I_4)^{-1} = \mathrm{diag}(-2, -2, +2, +2)$) and writes: *"This counterexample is formally certified in `CutRankHolography.lean`."*
- **Two defects:** (1) $H_{EE} = \mathrm{diag}(0,0,1,1)$ has **self-loops** ($H_{uu} = 1$), directly violating the monograph's loop-free Cayley adjacency convention ($H_{uu} = 0$, `monograph_master.tex:202`); (2) `CutRankHolography.lean:192–258` certifies a **completely different, loop-free** adjacency matrix `counterexampleHEE_Z = !![0,1,0,0; 1,0,0,0; 0,0,0,0; 0,0,0,0]` (one exterior edge $\{0,1\}$, eigenvalues $\{+1,-1,0,0\}$ bracketing $E_0 = 1/2$), whose shifted inverse has top-left block $\frac{1}{3}\begin{pmatrix}2&4\\4&2\end{pmatrix}$ and annihilates `counterexampleW_Z`.

#### `[MAJOR-3]` Non-Degeneracy Hypothesis `Function.Injective z` in `MazurBound.lean:175–211` & Theorem 12.2 (`monograph_master.tex:1341–1360`) Invalidates Its Own Applications
- Both `tendsto_cesaro_diagonal_eth` (`MazurBound.lean:175`) and `mazur_commuting_charge_lower_bound` (`MazurBound.lean:199`) require `hz : Function.Injective z` — i.e., **strictly non-degenerate eigenvalues**. Theorem 12.2 (`monograph_master.tex:1341–1345`) inherits this exact hypothesis.
- **Direct self-contradiction in usage:** The monograph cites Theorem 12.2 (`monograph_master.tex:1280, 1505, 1513`; `scripts/build_conj3_figures.py:191`) to explain Mazur plateaus on **Uncut $c3_m$** and **Commensurate Borel $R_{\mathrm{alg}}$**, which have **massive spectral degeneracies** (`0.46%` to `95.5%` degeneracy!). When $U_\tau$ is degenerate, the Cesàro limit is $\frac{1}{V}\sum_{z_a = z_b} |\widetilde{O}_{ab}|^2$, **not** $\frac{1}{V}\sum_a |\widetilde{O}_{aa}|^2$. This gap is visibly exposed in `results/conj3_round1_metrics.json`: on `A_c3_8_uncut_chiral` (`q_100`), the true degenerate Cesàro plateau is `m_inf_f = 0.005212`, which is **$24\times$ larger** than the diagonal sum `m_diag_f = 0.000217`! Meanwhile, the general finite-dimensional Mazur bound $M_\infty(O) \ge \frac{|\mathrm{Tr}(O^\dagger Q)|^2}{V\,\mathrm{Tr}(Q^\dagger Q)}$ for $[U, Q] = 0$ holds **unconditionally without `Function.Injective z`** via orthogonal projection onto $\ker(\mathrm{ad}_U)$.

#### `[MAJOR-4]` `CombinatorialHodge.lean:112–121` Assumes Hodge Decomposition Existence Rather Than Proving Eckmann's Theorem
- `hodge_pythagorean_norm` (`CombinatorialHodge.lean:112–121`) takes `(hdecomp : Φ = D1.mulVec α + D2ᵀ.mulVec β + γ)` as an **input hypothesis** and proves only Pythagorean norm addition from `exact_orthog_coexact` and `hodgeLap2_ker_iff`. It **never proves existence** ($\forall \Phi \in \mathbb{R}^{N_2},\, \exists \alpha, \beta, \gamma$ with $\Delta_2 \gamma = 0$ and $\Phi = D_1 \alpha + D_2^{\mathsf{T}} \beta + \gamma$).
- While Theorem 15.3(3) (`monograph_master.tex:1659`) hedges with *"Consequently, any Hodge decomposition $\Phi = d_1\alpha + d_2^{\mathsf{T}}\beta + h$..."*, the Abstract (`L144`) and Table 18 (`L1721`) claim *"Eckmann combinatorial 2-Hodge orthogonal decomposition"* as a formally certified pillar.
- Two secondary formal-hygiene defects in `CombinatorialHodge.lean`:
  1. **Symbol swap:** `CombinatorialHodge.lean:111` calls the harmonic 2-cochain `γ`, whereas Theorem 15.3 (`L1656–1659`) calls the harmonic 2-cochain $h$ and uses $\gamma$ for a 3-cochain ($\beta \in C^1$, $\gamma \in C^3$ vs. Lean `α : Fin n1 → ℝ`, `β : Fin n3 → ℝ`).
  2. **Unused hypothesis:** `cycle_pairing_homology_invariant` (`CombinatorialHodge.lean:141`) binds `_hZ1 : D1ᵀ.mulVec Z = 0` and never uses it in the proof (the proof only uses `hZ2` and `hexact`).

#### `[MAJOR-5]` `ChiralIsotropy.lean:1–404` Proves Only Quadratic Jet Divisibility, Theorem 8.4 Has Zero `\begin{proof}`, and $O(t)$ Dispersion Is Uniaxial (Not $\mathrm{SO}(3)$)
- **Taylor-jet truncation gap:** `ChiralIsotropy.lean` constructs `blochJetChiral` (`L35–58`) and `blochJetReal` (`L61–84`) *directly* as degree-2 polynomials in $t$ over an abstract `CommRing R`. It never defines the exact trigonometric $3\times 3$ Bloch Hamiltonian of $c3_m$ ($e^{\pm i t k_r}$, $i(1 + e^{i t k_r})$) and never invokes Kato–Rellich / Implicit Function Theorem perturbation bounds to control the $O(t^3)$ remainder in the secular determinant or branch expansion `lamChiral`.
- **Missing proof environment:** Theorem 8.4 (`monograph_master.tex:984–1008`, `\label{thm:chiral_isotropy}`) is the **only** numbered theorem/proposition in the entire 43-page monograph that has **no `\begin{proof}...\end{proof}` block**!
- **Physical overclaim on $\mathrm{SO}(3)$ isotropy:** The acoustic eigenvalue expansion `lamChiral` (`ChiralIsotropy.lean:125`, `monograph_master.tex:994`) contains the linear ballistic drift term $-\frac{2}{3} t (k_x + k_y + k_z)$, which is **uniaxial along $(1,1,1)$** and explicitly breaks $\mathrm{SO}(3)$ rotational symmetry at $O(t)$! Only the $O(t^2)$ Hessian ($-\frac{2}{3}(k_x^2 + k_y^2 + k_z^2)$) is isotropic — which becomes observable solely *after* incommensurate cut scattering destroys the $O(t)$ ballistic drift.

#### `[MAJOR-6]` Conditional / Unformalized Clauses in `SchurScarBound.lean` & `CutRankHolography.lean`
- **`SchurScarBound.lean:79–86` vs. Proposition 3.2(1) (`monograph_master.tex:368`):** `block_resolvent_restriction` **assumes** `hS : IsUnit (schurHeff HHR HHE HEE E0 invHEE - E0 • 1)` as a hypothesis, whereas Proposition 3.2(1) claims invertibility of $H_{\mathrm{eff}}(E_0) - E_0 I_R$ as a **conclusion** deduced from invertibility of $H - E_0 I$ and $H_{EE} - E_0 I_E$ via Schur's determinant identity.
- **`CutRankHolography.lean:116–172` vs. Proposition 3.3 (`monograph_master.tex:397–405`):**
  1. `finrank_range_cutSigma_eq_of_posDef` / `_of_neg_posDef` assume abstract `K.PosDef` / `(-K).PosDef` without proving the spectral equivalence $E_0 < \lambda_{\min}(H_{EE}) \implies (-K).\mathrm{PosDef}$ or $E_0 > \lambda_{\max}(H_{EE}) \implies K.\mathrm{PosDef}$.
  2. Proves $\mathrm{rank}(\Sigma_R) \le \mathrm{rank}(W)$, omitting the explicit boundary-size ceiling $\le \min(|\partial R|, |\partial E|)$ stated in Proposition 3.3(1).
  3. **Proposition 3.3(3)** (rational-minor Zariski genericity of $H_{EE} - E_0 I_E$) has **zero** Lean formalization.

#### `[MAJOR-7]` Stale Theorem Counts, Swapped Table 1 Counts, Stale Table 8 Line Counts, and Unaudited `Conjecture2` Theorems
- `monograph_master.tex:925` (Part II): reads *"the unified monograph is backed by **55** zero-`sorry` Lean 4 theorems"* — a stale v2.0 splice scar ($28 + 27 = 55$).
- `monograph_master.tex:1319` and Table 14 caption (`L1414`, Part III): read *"backed by **69** zero-`sorry` Lean 4 theorems"* — a stale v3.0 splice scar ($28 + 27 + 14 = 69$).
- **Table 1 (`tab:lean`, `L452–453`):** lists `ArithmeticResolvent.lean` = **`6`** theorems and `SchurScarBound.lean` = **`5`** theorems; `Main.lean` actually audits **`7`** in `ArithmeticResolvent.lean` and **`4`** in `SchurScarBound.lean`.
- **Table 8 (`tab:lean_conj2`, `L1018–1022`):** lists stale line counts (`CayleyUnitary.lean` `305` vs. actual `321`; `LaxMoriZwanzig.lean` `146` vs. `147`; `ChiralIsotropy.lean` `402` vs. `404`; `Conjecture2.lean` `48` vs. `47`; total `1,369` vs. `1,387`). In addition, `Conjecture2.lean` `#print axioms`-audits only `6` of `9` `theorem` declarations in `CayleyUnitary.lean` and `4` of `5` in `LaxMoriZwanzig.lean` (leaving `4` declared theorems outside the `#print axioms` ledger).

#### `[MINOR-1]` Missing $\mathbb{Q}(i)$ Entrywise Rationality in `ArithmeticResolvent.lean` & `CayleyUnitary.lean`
- Theorem 3.1(2) (`monograph_master.tex:352`) and Theorem 8.1(3) (`L935`) assert $(H - E_0 I)^{-1} \in \mathbb{Q}(i)^{N\times N}$ and $U_\tau \in \mathbb{Q}(i)^{M\times M}$. Both Lean files lift `GaussianInt` directly into `Matrix n n ℂ` and establish `IsUnit` / unitarity over `ℂ`, without defining $\mathbb{Q}(i)$ (`GaussianRat`) or proving entrywise closure in $\mathbb{Q}(i)^{n\times n}$.

#### `[MINOR-2]` "Strict Contractions" Typo in Theorem 8.1(2) (`L932`) & Verification of Clean Modules
- Theorem 8.1(2) (`monograph_master.tex:932`) calls $(I \pm i\tau H)^{-1}$ *"strict contractions"* while writing the non-strict inequality $\|(I \pm i\tau H)^{-1} w\|_2^2 \le \|w\|_2^2$ (`resolvent_add_contractive` proves `≤`, and equality holds whenever $\tau = 0$ or $Hw = 0$).
- **Verified Clean Modules:** `CommensurateSymmetry.lean`, `CutFluxBound.lean`, `SpectralBridge.lean`, `CoarseCellBridge.lean`, `PoissonKuboKernel.lean`, `CechCurvature.lean`, `UniformCoverDivergence.lean`, and `PoleMechanism.lean` match their stated LaTeX algebraic identities cleanly in signs, factors of $2$, and index ordering $\Phi_{abc} = \operatorname{Im}\operatorname{Tr}(P_a G P_c G P_b G)$. (Note that `UniformCoverDivergence.lean` and `PoleMechanism.lean` operate over finite index types `Fintype V` as finite algebraic identities, which matches Theorems 15.2 and 15.5.)

---

## 2. Front 2 — Rust & Python Numerical / Methodological Audit (`src/*` & `scripts/build_*_figures.py`)

### 2.1 Direct Code-vs-LaTeX Formula & Algorithmic Discrepancies

#### `[CRITICAL-5]` Two Direct Primary-Observable Formula Mismatches (`vh` RMS vs. Mean; Pre-Filter `degeneracy_fraction`)
1. **`vert_horiz_ratio` (`vh`) — RMS in Rust vs. Arithmetic Mean in `monograph_master.tex:1613`:**
   - **LaTeX (`monograph_master.tex:1613`):** defines
     $$\mathrm{vh} := \frac{|C_{xy}|}{\tfrac{1}{2}(|C_{yz}| + |C_{zx}|)}.$$
   - **Actual Rust (`src/bin/conj4_round1.rs:211–215` and `src/bin/conj4_round2.rs:147–151`):** computes the **root-mean-square** denominator:
     ```rust
     let horiz_rms = (0.5 * (cyz * cyz + czx * czx)).sqrt();
     let vh = if horiz_rms > 1e-15 { Some(cxy.abs() / horiz_rms) } else { None };
     ```
   - **Numerical impact (all numbers in `results/conj4_round{1,2}_metrics.json`, Table 19, prose `L1805, L1812`, and Fig. 13(b) are RMS, NOT the printed formula):**

     | Condition (Regime) | $(C_{yz}, C_{zx}, C_{xy})$ | Rust / Table 19 (RMS) | Printed LaTeX Formula (Mean) | Relative Error |
     |---|---|---:|---:|---:|
     | `D_c3_12_weyl_f34` (Bare) | $(3.132\times 10^4,\, 1.078\times 10^5,\, 1.882\times 10^4)$ | `0.2371` (`.237`) | `0.2706` | **`+14.1%`** |
     | `D_heis16_weyl_f34` (Bare) | $(780.8,\, -8262,\, -3724)$ | `0.6346` (`.635`) | `0.8236` | **`+29.8%`** |
     | `D_heis16_weyl_f34` ($\eta = 1$) | $(-1.121\times 10^{-2},\, +1.447\times 10^{-4},\, -3.654\times 10^{-1})$ | `46.080` | `64.342` | **`+39.6%`** |

   - *(Verified clean: `cos_111 = (cyz + czx + cxy).abs() / (3.0f64.sqrt() * cnorm)` matches `monograph_master.tex:1613` identically, and Čech–Wilson index order $(a,c,b)$ matches across all 3 Rust evaluators in `src/conj4/wilson.rs`.)*

2. **Pre-Null-Filter `degeneracy_fraction` Bug (`src/stats.rs:91–97` vs. `monograph_master.tex:476, 818`):**
   - **LaTeX (`monograph_master.tex:476`):** defines $\mathrm{deg.\ frac.} := \frac{1}{D_{\mathrm{act}}-1}\#\{n \in \{1,\dots,D_{\mathrm{act}}-1\} : \lambda_{n+1} - \lambda_n < 10^{-10}\}$ on the **active** spectrum after removing the structural null kernel $|\lambda| < 10^{-10}$, and `L818` requires $\mathrm{deg.\ frac.} \approx 0$ before trusting eigenvector statistics.
   - **Actual Rust (`src/stats.rs:91–105`):** computes `deg_count` over **all `d_total - 1` unfiltered spacings** at `L91–96` *before* constructing `active` at `L102–105`. Consequently, every structural null-kernel eigenvalue in $\ker(\Sigma_{\partial R})$ (`null_kernel_count - 1` zero spacings) is counted as an active degeneracy!
   - **Corrupted JSON outputs:** `results/round2_metrics.json` and `results/round4_metrics.json` record `degeneracy_fraction = 0.054837` (`5.48%`) on $\mathrm{PSL}(2,\mathbb{F}_{23})$ `D_chiral_inc` $\Sigma_{\partial R}$ (`162` null modes out of `2937`), `0.061938` (`6.19%`) on Key `(4,6,8,9)`, and `0.117727` (`11.77%`) on $\mathrm{SL}(2,\mathbb{Z}/16\mathbb{Z})/\{\pm I\}$ `D_comp_ring` $\Sigma_{\partial R}$ — all of which have `0.0000` active degeneracies!

#### `[MAJOR-8]` False Algebraic Group Relation "$g_3^3 = I$" on $c3_m$ (`monograph_master.tex:288` vs. `src/round6/crystal3d.rs:98–125`)
- `monograph_master.tex:288` defines $c3_m = (\mathbb{Z}/m\mathbb{Z})^3 \rtimes C_3$ with $P(x,y,z) = (z,x,y)$ and generators $g_1 = (1,0,0;0)$, $g_2 = (0,0,0;1)$, $g_3 = (1,0,0;1)$, and claims: *"yielding $g_1 g_2 g_3^{-1} = I$ ($\mathrm{Tr}(H^3) = 6N > 0$) and $g_2^3 = g_3^3 = I$ ($\Phi = -i$)."*
- **Algebraic falsity:** Under $(x_1,y_1,z_1; r_1)\cdot(x_2,y_2,z_2; r_2) = ((x_1,y_1,z_1) + P^{r_1}(x_2,y_2,z_2);\, r_1+r_2 \bmod 3)$,
  $$g_3^2 = (1,0,0;1)\cdot(1,0,0;1) = ((1,0,0) + (0,1,0);\, 2) = (1,1,0;2),$$
  $$g_3^3 = (1,1,0;2)\cdot(1,0,0;1) = ((1,1,0) + (0,0,1);\, 0) = (1,1,1;0) \neq I.$$
  $g_3$ is a **3-fold screw translation** along $(1,1,1)$ of order $3m$ (not order $3$!). Indeed `tests/preflight_round6.rs:80–108` checks only `[G2, G2, G2]` and `[G1, G2, G3Inv]`, never `[G3, G3, G3]`. (Only $p3_m$ has $g_3^3 = I$ because $I + R + R^2 = 0$ on the hexagonal lattice.)

#### `[MAJOR-9]` Eq. (19) `G_deg` Quadratic vs. Linear Weights & Bulk/Active Denominator Mismatch (`src/round4/impedance.rs:118–264` vs. `monograph_master.tex:552–556`)
- `monograph_master.tex:552–556` (Eq. 19) defines linear active weights $w_d = \bigl(\sum_{u: d_{\mathrm{cut}}(u)=d} p_u\bigr) / D_{\mathrm{act}}$ and states $G_{\mathrm{deg}} \ge 1$ unconditionally by Jensen's inequality.
- `src/round4/impedance.rs:118–171` (`compute_g_deg_c64`) and `211–264` (`compute_g_deg_f64`) actually implement three undocumented changes:
  1. Drops boundary vertices with `p_u[u] <= 1e-8` (`L126, 219`).
  2. Uses **quadratic IPR-baseline weights** `w = p2_by_deg[di] / p2_tot` $= \frac{\sum_{u \in V_d^+} p_u^2}{\sum_{v \in V^+} p_v^2}$ (`L129, 134, 163`), **not** linear `p1_by_deg[di] / d_act`.
  3. Computes decile exposure `xbar = mean_m / w_cap_d` (`L161, 254`), where the numerator `mean_m` averages over the **70% trimmed bulk** (`bulk_cols`) while the denominator `w_cap_d` averages over **100% of active states** (`0..D_act`). Thus $\frac{1}{10}\sum_{b=1}^{10} \bar{x}_{b,d} \neq 1$ in general, so $G_{\mathrm{deg}} \ge 1$ is **not** an algebraic theorem of the implemented code (even though all reported values happened to exceed $1.0007$).

#### `[MAJOR-10]` `G_cut^{+/2}` Thin SVD Tolerance Is $\sigma > 10^{-5}$, Not $\sigma > 10^{-10}$ (`src/round4/impedance.rs:22, 522–546, 644–668` vs. `monograph_master.tex:337`)
- `monograph_master.tex:337` states that $G_{\mathrm{cut}}^{+/2}$ is formed via thin SVD of $H_{\partial R, \partial E}$ *"above singular-value tolerance $10^{-10}$"*.
- `src/round4/impedance.rs:22` defines `const GRAM_RANK_THRESHOLD: f64 = 1e-10;` and lines `522–546` / `644–668` filter on `let gam = s * s; if gam > GRAM_RANK_THRESHOLD` — i.e., **eigenvalue** threshold $\gamma_a = \sigma_a^2 > 10^{-10}$, which is a **singular-value threshold $\sigma_a > 10^{-5}$** (5 orders of magnitude looser than claimed!).

#### `[MAJOR-11]` Section 9.2 Coarse Structure Factor Formula (`monograph_master.tex:1070` vs. `src/conj2/superop.rs:470–538`)
- `monograph_master.tex:1070` writes $S(\mathbf{q}, n) = K^{-1}\mathbf{f}_{\mathbf{q}}^\dagger A_n \mathbf{f}_{\mathbf{q}}$.
- `src/conj2/superop.rs:470–474, 519, 537` actually computes
  $$S(\mathbf{q}, n) = \left|\sum_{\alpha,\beta} e^{-i\mathbf{q}\cdot(\mathbf{R}_\alpha - \mathbf{R}_\beta)} A_n[\alpha,\beta]\,\pi_\beta\right|, \qquad \pi_\beta = \frac{|C_\beta|}{M_{\mathrm{gc}}}.$$
  Without the non-uniform cell weight $\pi_\beta$ (canceling $|C_\beta|^{-1}$ in $A_n[\alpha,\beta]$) and the absolute value $|\cdot|$, the LaTeX expression fails to equal Part III's Kubo trace $M_{\mathrm{gc}}^{-1}|\mathrm{Tr}(F_{\mathbf{q}}^\dagger U_\tau^n F_{\mathbf{q}} (U_\tau^\dagger)^n)|$ on inhomogeneous Weyl cuts.

#### `[MAJOR-12]` 17 of 31 CSV Files in `results/` Are Malformed RFC-4180 CSVs (Unquoted Commas)
- Every binary emitting `group_label` with literal commas (`"PSL(2,F_q)"`, `"PSL(2,Z/mZ)"`, `"SL(2,Z/mZ)/{+-I}"`) fails to quote the field (except the single writer `src/bin/round7.rs:434, 464` for `round7_heff_pt_q23.csv`!).
- Verified via Python's RFC-4180 `csv.reader`, **17 of 31 CSV files have shifted or ragged columns**:
  - **Part I (`11/16` broken):** `round2_summary.csv` (34 header / 35 data cols), `round2_W_curves.csv` (15/16), `round2_rk_curves.csv` (15/16), `round3_summary.csv` (42/43), `round3_pt_histograms.csv` (14/15 — triggering a manual `len(parts) == 15` hack in `scripts/build_figures.py:341–344`!), `round4_summary.csv` (46/47), `round4_W_curves.csv` (15/16), `round4_pt_histograms.csv` (14/15), **`round5_summary.csv` (RAGGED: 34 rows have 49 cols, 48 rows have 48 cols)**, **`round5_W_curves.csv` (RAGGED: 360 rows have 15 cols, 576 rows have 14 cols)**, `round7_e0_sweep.csv` (24/25).
  - **Parts III–IV (`6/15` broken):** `conj3_round1_summary.csv`, `conj3_round1_distributions.csv`, `conj4_round1_summary.csv`, `conj4_round1_gauge_invariance.csv`, `conj4_round2_pole_excision.csv`, `conj4_round2_pv_sweep.csv`.
  - Standard `pandas.read_csv()` / R `read.csv()` either crashes with `ParserError` or silently shifts every numeric column right by 1.

#### `[MAJOR-13]` Python Figure Scripts: Hardcoded `/home/tryggth2009/prob-graph` Paths & Post-Hoc Python-Only Scientific Computations
- **Data provenance check (PASS):** Line-by-line inspection of `scripts/build_figures.py` (`803` lines), `scripts/build_conj2_figures.py` (`490` lines), `scripts/build_conj3_figures.py` (`488` lines), and `scripts/build_conj4_figures.py` (`495` lines) confirms **zero fabricated or hard-coded empirical data arrays** — 100% of plotted empirical curves load from `results/*.{json,csv}` (only closed-form GOE/GUE/Poisson/Lorentzian theoretical benchmarks are evaluated analytically).
- **Two severe defects:**
  1. **Hardcoded absolute home directory in all 4 scripts:** `build_figures.py:23`, `build_conj2_figures.py:24`, `build_conj3_figures.py:23`, `build_conj4_figures.py:31` all hardcode `ROOT = Path("/home/tryggth2009/prob-graph")`, crashing immediately with `FileNotFoundError` on any external researcher's machine or CI container.
  2. **Post-hoc scientific computation living ONLY in Python (`scripts/build_figures.py:279–294`):** The headline halo-free $H_{\mathrm{eff}}$ recovery (`W_theta(10) = 0.4366`, `slope_W = 0.1326`, `904` levels with $\lambda < -0.2$, cited at `monograph_master.tex:751, 758, 767`) has **zero Rust implementation** (`-0.2` appears nowhere in `src/` or `tests/`). It is computed inline inside `build_figures.py` from `results/round7_scar_profile_q23.csv` **only for $q = 23$** and **without any jackknife standard error** (hence plotted without error bars at `build_figures.py:309`). Likewise, the ghost-scar spacing ratios (`227.2x, 70.8x, 61.4x, 44.2x, 23.2x, 4.9x` median $\Delta\theta$ at `L749, L756`) are absent from `results/round7_metrics.json`.

#### `[MINOR-3]`–`[MINOR-7]` Additional Verified Numerical & Methodological Discrepancies
- **`[MINOR-3]` 2D `p3_m` Weyl Key Coefficient (`src/conj2/weyl.rs:55` vs. `monograph_master.tex:1042`):** Code uses **`49 * r`**, whereas `monograph_master.tex:1042` says *"omitting the $z$-terms on 2D $p3_m$"*, which from Eq. (20) (`L1039`) would leave **`55 * r`**.
- **`[MINOR-4]` 2D `p3_m` Hexagonal Lattice Measured With Square Euclidean Metric (`src/conj2/hydro.rs:252–277`):** On $p3_m = (\mathbb{Z}/m\mathbb{Z})^2 \rtimes C_3$, $R(u,v) = (-v, u-v)$ preserves the $120^\circ$ hexagonal form $\Delta x^2 - \Delta x\Delta y + \Delta y^2$, so an exact $C_3$-isotropic packet has $C_{xx} = C_{yy} = 2 C_{xy}$. Applying orthogonal square covariance (`vp = (cxx+cyy+2*cxy)/2`, `vp1 = (cxx+cyy-2*cxy)/2`) yields `vp/vp1 = 3.0` for an *exact isotropic* hexagonal wavepacket — explaining why $D_\parallel/D_\perp \approx 2.27\text{--}3.83$ on $p3_{48}, p3_{64}$ in Tables 11 & 13! *(Verified clean: 3D `var_perp = 0.5 * (vp1 + vp2)` at `hydro.rs:272` has the exact factor of $1/2$.)*
- **`[MINOR-5]` Track 1A Fick `R^2_ols` vs. Zero-Intercept `R^2_prop` Conflation (`monograph_master.tex:1194, 1198` vs. `src/conj2_r2/shock.rs:130–169`):** Prose cites `R^2_ols = 0.9983–0.9993` to claim zero-intercept $j_{\mathrm{bond}} = \kappa_{\mathrm{Fick}}\Delta\rho$, whereas on `Shock_c3_12_D_chiral`, `R^2_ols = 0.9983` is the **nonzero-intercept affine fit** $j_{\mathrm{bond}} = -0.0122 + 0.4164\,\Delta\rho$ (`kappa_ols = 0.4164`, $20\%$ steeper than `kappa_fick_prop = 0.3463`!), while the strict zero-intercept fit has centered `R^2_prop = 0.9607`. (Thresholds `grad_rho_left > 0.05` and `> 0.02` at `shock.rs:706, 712` are also undocumented in LaTeX.)
- **`[MINOR-6]` Track 1B Implosion Real Control Asymmetry (`src/conj2_r2/shock.rs:1039–1087`):** `psi_shell_uncut` is prepared by backward-propagating 12 steps under **Uncut Chiral** $c3_{24}$, then evolved forward under *both* Chiral Weyl (`159.13x`) and Real Weyl (`297.05x`). Thus Real Weyl's `297.05x` conflates cut scattering with the Chiral$\to$Real generator phase mismatch.
- **`[MINOR-7]` Consolidated Precision, Indexing, Tolerance, and Operator-Norm Findings:**
  1. **`KS_GUE` / `KS_GOE` (`src/round3/eigen_stats.rs:75–183` vs. `monograph_master.tex:544`):** Rust uses exact finite-$D_{\mathrm{act}}$ Haar Beta CDFs ($1-(1-x/D_{\mathrm{act}})^{D_{\mathrm{act}}-1}$ and 20,000-panel Simpson quadrature of $\mathrm{Beta}(\tfrac{1}{2}, \tfrac{D_{\mathrm{act}}-1}{2})$), not the asymptotic $1-e^{-x}$ and $\mathrm{erf}(\sqrt{x/2})$ printed in LaTeX.
  2. **0-Based vs. 1-Based `[15%, 85%]` Trimming (`src/stats.rs:67–76` vs. `monograph_master.tex:473, 477`):** LaTeX uses 1-based indexing with $i_{\mathrm{start}} = \lfloor 0.15 D_{\mathrm{act}}\rfloor$ (which gives invalid $\lambda_0$ for $D_{\mathrm{act}} \le 6$), whereas Rust slices 0-based inclusive `&active[i_start..=i_end]`, shifting every index by $+1$ in 1-based notation.
  3. **Jackknife Straddling (`src/stats.rs:142` vs. `monograph_master.tex:516`):** While `W_theta`, `slope_W`, `<r^(k)>_theta` (`long_range.rs:259–289`) and `Sigma_ETH` (`eth.rs:966–972, 1159–1168`) cleanly drop boundary-straddling stencils/pairs, raw `<r>` (`src/stats.rs:142, 176–204`) jackknifes directly over the `K_ev - 2` ratios without dropping boundary-straddling 3-level stencils. *(Also verified clean: the `31/30` Bessel self-subtraction correction at `eth.rs:828` is algebraically exact, and `m_inf_o`/`m_inf_f` properly handle $|\Delta\phi| < 10^{-10}$ degeneracies.)*
  4. **Kubo Fit Window & `"Zero-Parameter"` Claim (`src/conj3/kubo.rs:196, 434–454` vs. `monograph_master.tex:1574`):** `fit_poisson_lorentzian` fits 34 bins `[0.01, 0.35]` (centers `0.015..0.345`; LaTeX mixes center `0.015` with upper edge `0.35`). `r2_track_a_pred` evaluates 35 bins `(0, 0.35]` and fits **1 overall amplitude parameter** `Z_h = emp_int / model_int` (`L440`), so calling it `"zero-parameter"` (`L1574`) overstates parameter-freeness (only the width $\Gamma_{\mathrm{TA}}$ is zero-parameter).
  5. **Euclidean $q_{\mathrm{eff}}^2$ on Non-Abelian `Heis_3(16)` (`src/conj3/eth.rs:473–492`):** Applies the cubic formula $q_{\mathrm{eff}}^2 = \ell^{-2}\sum_{\mu=x,y,z} 2(1-\cos(q_\mu\ell))$ (itself never written out in LaTeX) to `Heis_3(16)` where $z$ is the homogeneous-weight-2 commutator coordinate sheared across horizontal edges, confounding Table 17's `Aniso = 3.0534` with $G_3 = (2,2,1)$ horizontal alignment (`9:1` bare diagonal step variance).
  6. **Minor Rust Bugs & Wasteful Code:** `src/conj2_r2/subriem.rs:583` uses `trajectory[1..=60].windows(2)`, skipping the `0 -> 1` entropy-drop check (harmless here since $S_2(1) > S_2(0)$ on all 7 runs); `src/round7/diagnostics.rs:108` omits `2.0 *` on `diag.im.abs()` anti-Hermitian defect, `L901–1070` skips 2-step iterative refinement on `H_eff`, and `L356, 558` computes `14` `Sigma_diag` EVDs that are discarded unused.
  7. **Why $B_{\mathrm{rel}} = \|d_2\Phi\|_2 / \|\Phi\|_2 > 1$ (Operator Norms & Hodge Tolerances):** Because combinatorial $d_2$ is unnormalized ($\|d_2\|_2 = \sqrt{\lambda_{\max}(d_2^{\mathsf{T}} d_2)} > 1$), $\sigma_{\min}^+(d_2)\sqrt{f_{\mathrm{coexact}}} \le B_{\mathrm{rel}} \le \|d_2\|_2\sqrt{f_{\mathrm{coexact}}}$. Exact singular-value ranges computed across nerves: 3D Leray $T^3$ ($L=4$): $[0.6656, \mathbf{4.0000}]$ (giving `B_rel = 1.1401` on `c3_12` at $\eta=1/8$ and `1.4683` on `c3_8` at $\eta=1/16$); 3D Leray $T^3$ ($L=3$): $[0.8610, \mathbf{3.9302}]$; 2D Leray $T^2$ ($L=4$): $\equiv \mathbf{2.0000}$; $S^3$ & $K_8$: $[1.4142, \mathbf{2.8284}]$; $S^1$: $[1.4142, \mathbf{2.4495}]$. `src/conj4/hodge.rs` uses nullspace tolerance `1e-9` for $\Delta_0, \Delta_1$, active threshold `1e-8` for $L_{\mathrm{down}}, L_{\mathrm{up}}$, two-prime modular rank (`10^9+7`, `10^9+9`) for $d_3$, and 2-pass DGKS projection; `src/conj4_r2/spectral.rs:161, 315` clusters pole shells by `||lam - e0| - shell_rep| <= 1e-9`.

---

## 3. Front 3 — Automated Number-by-Number Cross-Audit (`monograph_master.tex` vs. `results/*.{json,csv}`)

All `21` tables, Abstract claims, captions, and prose figures in `monograph_master.tex` were cross-audited programmatically against `results/*.json` and `results/*.csv`.

### 3.1 `[CRITICAL-3]` Selective Omission & Falsified Universality Claim in Conjecture 4(2) / Table 19 (`monograph_master.tex:1623, 1772–1777, 1795`)
- **Claim in Conjecture 4(2) (`L1623`) & Section 16.2 (`L1795`):** *"shifting the probe energy off-spectrum ($E_0 = -6.5 < \lambda_{\min}(H)$) eliminates micro-pole dominance ($f_{\mathrm{exact}} \ll 1$) ... across every lattice."*
- **Contradicting data in `results/conj4_round2_metrics.json` (OMITTED from Table 19 `L1772–1777`):**

  | Condition (in `conj4_round2_metrics.json`) | Regime Omitted from Table 19 | `f_exact` | `f_coexact` | `f_harm` | Contradiction with Manuscript |
  |---|---|---:|---:|---:|---|
  | `D_heis12_weyl_f34` | $E_0 = -6.5$ (Off-spectrum) | **`0.6866`** | `0.1782` | `0.1351` | Falsifies "$f_{\mathrm{exact}} \ll 1$ across every lattice" |
  | `D_heis16_weyl_f34` | $E_0 = -6.5$ (Off-spectrum) | **`0.7534`** | `0.1470` | `0.0996` | Falsifies "$f_{\mathrm{exact}} \ll 1$ across every lattice" |
  | `D_psl13_inc_4fold` ($S^3$) | $E_0 = -6.5$ (Off-spectrum) | **`0.8794`** | `0.1206` | `0.0000` | Exact-dominated even with zero poles |
  | `D_psl17_inc_4fold` ($S^3$) | $E_0 = -6.5$ (Off-spectrum) | **`0.9096`** | `0.0904` | `0.0000` | Exact-dominated even with zero poles |
  | `D_psl19_inc_4fold` ($S^3$) | $E_0 = -6.5$ (Off-spectrum) | **`0.9057`** | `0.0943` | `0.0000` | Exact-dominated even with zero poles |
  | `B_p3_24_weyl_f58` | $\eta = 1/4$ ($E_0 = 0.5$) | **`0.8824`** | `0.0153` | **`0.1023`** | Table 19 `L1777` shows only $E_0=-6.5$ (`0.8054`), labeling it *"Stable under $f_R = 5/8$"*! |
  | `B_p3_24_weyl_f58` | $\eta = 1/2$ ($E_0 = 0.5$) | **`0.6210`** | `0.0106` | **`0.3684`** | Collapses $2.2\times$ below $f_R = 3/4$ (`0.8098`) |

### 3.2 `[MAJOR-14]` Wrong Hermitian Diagonalization Count (`389`) & Overstated EVD Residual Scope (`monograph_master.tex:136, 565`)
- `monograph_master.tex:136, 565` claims **`389` Hermitian diagonalizations** across Part I and states (`L565`): *"Across all 389 Hermitian diagonalizations, ... worst-case eigendecomposition reconstruction residual is $2.79\times 10^{-14}$, and worst-case eigenvector orthogonality error is $3.85\times 10^{-13}$."*
- **Exact audit across Part I Rust binaries:**

  | Binary | `self_adjoint_eigenvalues` (no evecs) | `self_adjoint_eigen` (full EVD) | Recorded Spectra | Executed `faer` EVDs | `verify_evd_*` Checked |
  |---|---:|---:|---:|---:|---:|
  | Round 1 (`src/main.rs`) | 28 | 0 | 28 | 28 | 0 |
  | Round 2 (`src/bin/round2.rs`) | 35 | 0 | 35 | 35 | 0 |
  | Round 3 (`src/bin/round3.rs`) | 0 | 40 | 40 | 40 | 40 |
  | Round 4 (`src/bin/round4.rs`) | 0 *(+17 SVD)* | 51 | 51 | 51 | 51 |
  | Round 5 (`src/bin/round5.rs`) | 4 | 82 | 86 | 86 | 82 |
  | Round 6 (`src/bin/round6.rs`) | 2 | 90 | 92 | 92 | 90 |
  | Round 7 (`src/bin/round7.rs`) | 88 *(14 discarded!)* | 2 *(unverified)* | 76 | 90 | 0 |
  | **TOTAL (Part I)** | **157 executed (143 recorded)** | **265** | **408** | **422** | **263** |

- Neither recorded (`408`) nor executed (`422`) equals `389`, and eigenvector reconstruction/orthogonality verification was executed on only **`263`** of those diagonalizations (Rounds 3–6), not *"all 389"*.

### 3.3 `[MINOR-8]` Exact Copy-Paste, Rounding, and Attribution Errors Across Tables & Prose

| Location in `monograph_master.tex` | Row / Observable | Printed in LaTeX | Exact JSON Value | Required Value / Issue |
|---|---|---|---|---|
| **Table 2, `L598`** | $\mathrm{PSL}(2,\mathbb{F}_{23})$ Key `(4,6,8,9)` $\widehat{\Sigma}_{\mathrm{diag}}$ $\langle r^{(4)}, r^{(8)}\rangle_\theta$ | **`.833, .894`** | `0.833674, 0.896193` | **`.834, .896`** *(copy-pasted from `L594`!)* |
| **Table 2, `L593`** | $\mathrm{PSL}(2,\mathbb{F}_{23})$ C: Real $R_{\mathrm{inc}}$ $\Sigma_{\partial R}$ $\langle r^{(4)}\rangle_\theta$ | `.785` | `0.784476` | **`.784`** (rounding error) |
| **Table 2, `L594`** | $\mathrm{PSL}(2,\mathbb{F}_{23})$ D: Chiral $R_{\mathrm{inc}}$ $\Sigma_{\partial R}$ $W_\theta(10)$ | `0.427` | `0.426468` | **`0.426`** (also contradicts `0.4265` on `L767`) |
| **Table 2, `L597`** | $\mathrm{PSL}(2,\mathbb{F}_{23})$ D: Key `(4,6,8,9)` $\Sigma_{\partial R}$ $\mathrm{SE}(W_\theta(10))$ | `0.097` | `0.096460` | **`0.096`** (rounding error) |
| **Table 2, `L603`** | $\mathrm{SL}(2,\mathbb{Z}/20\mathbb{Z})/\{\pm I\}$ C: Real $\mathrm{SE}(W_\theta(10))$ | `0.264` | `0.263499` | **`0.263`** (rounding error) |
| **Table 2, `L604`** | $\mathrm{SL}(2,\mathbb{Z}/20\mathbb{Z})/\{\pm I\}$ D: Chiral $W_\theta(10) \pm \mathrm{SE}$ | `0.613 ± 0.244` | `0.612499 ± 0.243462` | **`0.612 ± 0.243`** (double rounding error) |
| **Table 2, `L605`** | $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ C: Real $\langle r^{(4)}\rangle_\theta$ | `.787` | `0.786489` | **`.786`** (rounding error) |
| **Table 5, `L735`** | $\mathrm{PSL}(2,\mathbb{F}_{13})$ D: Chiral `low_se` | `2.400` | `2.399462` | **`2.399`** (rounding error) |
| **Table 5, `L739`** | $\mathrm{PSL}(2,\mathbb{F}_{19})$ D: Chiral $\Delta_{\mathrm{scar}}$ | `.2093` | `0.209247` | **`.2092`** (rounding error) |
| **Table 5, `L748` + `L716, L765`** | $\mathrm{SL}(2,\mathbb{Z}/24\mathbb{Z})/\{\pm I\}$ D: Chiral $\mathrm{slope}_W^{\mathrm{glob}}$ | `2.067` | `2.066483` | **`2.066`** (repeated 3 times) |
| **Table 6, `L791`** | $\mathrm{PSL}(2,\mathbb{F}_{13..23})$ D: Chiral $\Sigma_{\partial R}$ $f_{\mathrm{nodal}}$ | `.061` (single value) | `F_13: 0.06398`, `F_17..23: 0.0600–0.0610` | **`.060–.064`** (`F_13` is `.064`, not `.061`) |
| **Table 6, `L793` + `L816`** | $\mathrm{PSL}(2,\mathbb{F}_{23})$ D: Chiral $\widehat{\Sigma}_{\mathrm{diag}}$ $\langle \widetilde{I}_2\rangle$ | `2.362` | `2.361492` | **`2.361`** (repeated twice) |
| **Prose `L1574` vs. `L140, L1436`** | $\max |S_{\mathrm{eig}} - S_{\mathrm{Track A}}|$ | `1.33e-15` (`L1574`) | `3.615e-15` global (`1.332e-15` on `c3_12 q_100`) | Clarify scope (`1.33e-15` is `c3_12` only, not 24-mode max) |
| **JSON/CSV group labels** | Track 2 composite rings (`round2..4`) | `SL(2,Z/mZ)/{+-I}` (`L273`) | `"PSL(2,Z/16Z)"`, `"PSL(2,Z/20Z)"`, `"PSL(2,Z/24Z)"` | Code emits wrong group name disproved at `L273` |

*(Verified clean to the last printed digit: Tables 3, 4, 7, 9, 10, 11 [including $\alpha_{80\text{--}160} = 0.713700$ on `B_p3_48_weyl_chiral` and `seam <= 0.8170%` on `D2_c3_32_weyl_chiral`], 12, 13, 15, 16, 17, and 20 — modulo the `vh` RMS formula bug in Table 19 and stale Lean counts in Tables 1, 8, and 14.)*

---

## 4. Front 4 — Notation Collision Map, 43-Entry Bibliography Audit & Top 5 Hostile Referee Objections

### 4.1 `[MINOR-14]` Exhaustive Symbol Collision Map Across Parts I–IV (`monograph_master.tex`)

| Symbol | Distinct Meanings Across Parts I–IV (with `monograph_master.tex` Locations) | Same-Section / Active Collision Hot-Spot |
|---|---|---|
| **`\Delta`** | (1) Mean level spacing $\Delta$ (`L525`, Eq. 15); (2) Shifted Hamiltonian $\Delta := H - E_0 I$ (`L1594`, Eq. 25); (3) Combinatorial Hodge Laplacian $\Delta_k$ (`L1609, 1656`, Eq. 27); (4) Finite/spectral differences $\Delta\rho, \Delta\widetilde{S}, \Delta_{\mathrm{Lax}}, \Delta_{\mathrm{scar}}, \Delta\phi, \Delta\theta, \Delta_3(L)$ | **ACTIVE COLLISION in Part IV (Secs. 14–15, `L1594–1660`):** $\Delta = H - E_0 I$ coexists 15 lines away from $\Delta_2 = d_1 d_1^{\mathsf{T}} + d_2^{\mathsf{T}} d_2$ and $\Delta E$. |
| **`K`** | (1) Exterior resolvent $(H_{EE}-E_0 I)^{-1}$ (Props. 3.2–3.3, `L370–411`); (2) $K$-matrix (Sec. 2.4); (3) Macro-cell count $K = (m/\ell)^d$ (Part II, `L945, 1067`); (4) Nakajima–Zwanzig memory kernel $K_j$ (Thm 8.2, `L949`); (5) Occupied fermions $K_{\mathrm{occ}}$ (`L966, 1165`); (6) Bulk level count $K_{\mathrm{ev}}$ (`L477`); (7) Complete nerve $K_8$ (`L1747`) | **ACTIVE COLLISION in Part II (Sec. 8.2, `L945–953`):** $K$ is simultaneously the number of coarse cells ($K = (m/\ell)^d$) and the memory kernel operator family $K_j$ in the same theorem! |
| **`W`** | (1) Cut-coupling matrix $W = H_{\partial R, E}$ (Prop. 3.3, `L398`); (2) Irreducible subspace $W$ (Prop. 3.5, `L428`); (3) 3-block stiffness $W_\theta(k)$ (Eq. 13, `L504`); (4) Bandwidth $W_{\mathrm{band}}$ (`L478`); (5) Composite Weyl key $W_{3\mathrm{D}}$ (Eq. 20, `L1039`); (6) Unitary power $W \in \mathbb{C}^{V\times V}$ (Thm 12.3, `L1365`); (7) Non-Abelian Wilson loop $W_{abc}$ (Eq. 26, `L1602`) | **ACTIVE COLLISION in Part I (Sec. 3, `L398–432`):** $W$ switches from matrix $H_{\partial R, E}$ (Prop. 3.3) to irrep subspace $W$ (Prop. 3.5) 30 lines later. |
| **`G`** | (1) Finite group / Cayley graph $G$ (`L200`); (2) Macro-gap width $G$ (Sec. 6.1); (3) Cut-Gram $G_{\mathrm{cut}}$ (`L335`); (4) Degree stratification $G_{\mathrm{deg}}$ (Eq. 19, `L552`); (5) Bare/PV resolvent $G(E_0), G_\eta(E_0)$ (Part IV, `L1591–1594`) | **ACTIVE COLLISION in Part IV (`L1588–1605`):** $G$ denotes both the Cayley graph/group and the bare resolvent $(H - E_0 I)^{-1}$ on the same page. |
| **`\gamma`** | (1) Closed walk $\gamma$ (`L205`); (2) Cut-Gram eigenvalues $\gamma_{\min}^+, \gamma_{\max}$ (`L337`); (3) Euler–Mascheroni $\gamma_E$ (`L534`); (4) Diagonal ETH scaling exponent $\gamma_{\mathrm{diag}}$ (`L1281, 1490`); (5) 3-cochain $\gamma \in C^3$ in Thm 15.3 (`L1659`) vs. **harmonic 2-cochain `γ`** in `CombinatorialHodge.lean:111` | **ACTIVE COLLISION between LaTeX Thm 15.3 and Lean `CombinatorialHodge.lean`:** exact symbol swap (`γ` is 3-cochain in LaTeX, harmonic 2-cochain in Lean). |
| **`M`** | (1) Half-cut size $M = N/2$ (`L295`); (2) Conjugation matrix $M \in \mathrm{PGL}_2$ (`L226`); (3) Giant-component / patch sizes $M_{\mathrm{gc}}, M_{\mathrm{cut}}, M_a$ (`L1045, 1600`); (4) Mazur plateau $M_\infty$ (`L1279, 1343`); (5) Cumulative memory $M_{\mathrm{cum}}$ (`L1072`) | Overloaded across all 4 parts without a unified notation glossary. |
| **`\Sigma`** | (1) Boundary self-energy $\Sigma_{\partial R}, \widehat{\Sigma}_{\mathrm{diag}}$ (`L320`); (2) Number variance $\Sigma^2(L)$ (`L495`); (3) Cooperon ETH ratio $\Sigma_{\mathrm{ETH}}, \Sigma_{\mathrm{unb}}$ (`L1275, 1476`) | Collides in Section 17 synthesis (`L1873–1876`) referencing all three simultaneously. |
| **`\Phi`** | (1) Walk Wilson holonomy $\Phi(\gamma) \in \{\pm 1, \pm i\}$ (`L205, 678`); (2) Čech–Wilson 2-cochain $\Phi_{abc} \in \mathbb{R}$ (`L1604`) | **ACTIVE COLLISION in Part IV (`L1604, 1681`):** complex phase $\Phi = -i$ of the 3-cycle vs. real imaginary-trace 2-cochain $\Phi_{012} = -64/121$. |
| **`\alpha`** | (1) Anomalous diffusion exponent $\alpha$ (Part II, `L1110`); (2) Macro-cell index $\alpha \in \{1..K\}$ (Parts II–III, `L1067, 1365`); (3) 1-cochain $\alpha \in C^1$ (Thm 15.3, `L1659`); (4) Real shift / eigenweight $\alpha \in \mathbb{R}$ (Thm 15.5, `L1692`) | **ACTIVE COLLISION in Part IV (Sec. 15, `L1659–1695`):** 1-cochain $\alpha$ in Thm 15.3 vs. real scalar shift $\alpha$ in Thm 15.5. |
| **`P`** | (1) Cyclic permutation $P(x,y,z)$ (`L288`); (2) Characteristic polynomial $P_A(\lambda)$ (`L350`); (3) Projectors $P_R, P_{\mathcal{A}}, P_C, P_a$ (`L365, 1601`); (4) NZ idempotent $P$ (`L946`); (5) Poisson kernel $P_\Gamma(\Delta\phi), P_r(\varphi)$ (`L1295, 1383`); (6) Probability density $P(u), P(x)$ (`L544, 1271`) | Severe overloading in Part III (`P` = projector, Poisson kernel, and PDF within 25 lines at `L1271–1296`). |
| **`r`** | (1) $C_3$ sublattice index $r \in \{0,1,2\}$ (`L287`); (2) Matrix rank $r$ (`L398`); (3) Consecutive gap ratio $r_n, r^{(k)}$ (`L480, 498`); (4) Decay factor $r = e^{-\Gamma}$ (`L1295, 1383`) | Collides in Part III (`r` = $C_3$ coordinate, gap ratio $\langle r\rangle$, and Poisson pole radius $r = e^{-\Gamma}$). |
| **`L`, `B`, `d`, `S`** | `L`: unfolding window / nerve grid $L \in \{3,4\}$ / slab edge; `B`: Borel subgroup / boundary size $|\partial R|$ / Bianchi $B_{\mathrm{rel}}$; `d`: spatial dimension / exterior derivative $d_k$ / matrix entry $d$; `S`: generator set / Shannon entropy / structure factor $S(\mathbf{q},n)$ / resolvent link $S_{ba}$ / slab $S_{\mathrm{slab}}$ / prime set $S = \{2,3,5\}$ | `S` carries **six** distinct mathematical meanings across Parts I–IV and Sec. 17. |

---

### 4.2 Complete 43-Entry Bibliography Verification (`monograph_master.tex:1945–1991`)

Every `\bibitem` was verified against primary bibliographic records and checked for citation usage (`0` uncited keys, `0` undefined `\cite` keys, `0` hallucinated papers). **One `[MAJOR]` citation-scope error and five `[MINOR]` bibliographic precision defects were uncovered:**

1. **`[MAJOR-15]` Misapplied Citation Scope — `\bibitem{bhy2017}` (`L171, L1986`):**
   - `monograph_master.tex:171` cites `bhy2017` (*Bauerschmidt, Huang, Knowles, Yau, Ann. Probab. 45 (2017), 3626–3663*) for the claim: *"Unit-length $d$-regular graphs achieve bulk GOE eigenvalue statistics [39], but the universality theorem equips the space of $d$-regular graphs with an external uniform probability measure."*
   - **Mathematical inaccuracy:** That 2017 paper proves bulk GOE universality **only for growing polynomial degrees $d \in [N^\alpha, N^{2/3-\alpha}]$**, **NOT** for fixed constant degree ($d = 6$ as studied in this monograph)! Fixed-degree $d \ge 3$ bulk universality requires citing Bauerschmidt–Huang–Knowles–Yau (*Duke Math. J.* **168**, 2019, 3685–3791) and/or Huang–McKenzie–Yau (2024). *(Also minor key inconsistency: bibkey `bhy2017` omits third author `K`nowles.)*
2. **`[MINOR-9]` `\bibitem{csordas1991}` (`L1966`):** Prints `1491--1499`; APS pagination for *Phys. Rev. A* **44**, Issue 3 (1991) is **`1491--1500`**.
3. **`[MINOR-10]` `\bibitem{pancharatnam1956}` (`L1951`):** Truncates the title at `"Part~I"`, omitting the actual subtitle **`"Part I. Coherent pencils"`**.
4. **`[MINOR-11]` `\bibitem{bombieri1977}` (`L1957`):** Prints `\emph{Rend.\ Accad.\ Naz.\ XL} (5) \textbf{1/2} (1975/76), 243--269 (1977)`. The Series V publication is *Rend. Accad. Naz. dei XL, Memorie di Matematica* (5) **1/2** (1975/76), 243–269 (published 1976).
5. **`[MINOR-12]` `\bibitem{eckmann1944}` (`L1948`):** *Comment. Math. Helv.* **17** carries volume date **`1944/45`** (fascicle issued 1944).
6. **`[MINOR-13]` `\bibitem{bg2008}` (`L255, L272, L1980`):** Bourgain–Gamburd (*Ann. of Math.* **167**, 2008, 625–642) proves uniform expansion for **prime** moduli $\mathrm{SL}_2(\mathbb{F}_p)$ only. Track 2 uses composite moduli $m \in \{16, 20, 24, 28\}$ (`L272`), whose expansion requires citing Bourgain–Gamburd (*J. Eur. Math. Soc.* **10**, 2008, 987–1041) / Bourgain–Varjú (*J. Anal. Math.* **118**, 2012).

**Full 43-Entry Verification Ledger:**

| # | Bibkey | Status | Notes | # | Bibkey | Status | Notes |
|---:|---|---|---|---:|---|---|---|
| 1 | `eckmann1944` | `[MINOR-12]` | Vol. 17 year is 1944/45 | 23 | `rubinsteinsarnak1994` | PASS | Exact (`Exp. Math.` 3, 173–197) |
| 2 | `selberg1949` | PASS | Exact dual entry (1947 no. 18, 64–67; 1949, 305–313) | 24 | `brouwer1995` | PASS | Exact (`PRB` 51, 16878–16884) |
| 3 | `wigner1955` | PASS | Exact (`Ann. of Math.` 62, 548–564) | 25 | `gromov1996` | PASS | Exact (`Prog. Math.` 144, 79–323) |
| 4 | `pancharatnam1956` | `[MINOR-10]` | Omits subtitle `"Coherent pencils"` | 26 | `bggs1997` | PASS | Exact (`Phys. Rep.` 291, 219–324) |
| 5 | `nakajima1958` | PASS | Exact (`PTP` 20, 948–959) | 27 | `kottos1997` | PASS | Exact (`PRL` 79, 4794–4797) |
| 6 | `zwanzig1960` | PASS | Exact (`J. Chem. Phys.` 33, 1338–1341) | 28 | `katzsarnak1999` | PASS | Exact (`BAMS` 36, 1–26) |
| 7 | `dysonmehta1963` | PASS | Exact (`JMP` 4, 701–712; Part IV is Dyson & Mehta) | 29 | `srednicki1999` | PASS | Exact (`J. Phys. A` 32, 1163–1175) |
| 8 | `mazur1969` | PASS | Exact (`Physica` 43, 533–545) | 30 | `montgomery2002` | PASS | Exact (AMS Monogr. 91) |
| 9 | `montgomery1973` | PASS | Exact (`PSPUM` 24, 181–193) | 31 | `iwaniec2004` | PASS | Exact (AMS Colloq. 53) |
| 10 | `bombieri1977` | `[MINOR-11]` | Series V *Mem. Mat.* (1975/76), pub. 1976 | 32 | `montgomerysoundararajan2004` | PASS | Exact (`CMP` 252, 589–617) |
| 11 | `hln1980` | PASS | Exact (`PTP` 63, 707–710) | 33 | `bg2008` | `[MINOR-13]` | Prime $p$ only; lacks composite-mod citation |
| 12 | `bott1982` | PASS | Exact (GTM 82, Springer) | 34 | `atas2013` | PASS | Exact (`PRL` 110, 084101) |
| 13 | `berry1984` | PASS | Exact (`Proc. R. Soc. A` 392, 45–57) | 35 | `liuli2015` | PASS | Exact (`LAA` 466, 182–207) |
| 14 | `berry1985` | PASS | Exact (`Proc. R. Soc. A` 400, 229–251) | 36 | `dalessio2016` | PASS | Exact (`Adv. Phys.` 65, 239–362) |
| 15 | `maier1985` | PASS | Exact (`Mich. Math. J.` 32, 221–225) | 37 | `luitz2016` | PASS | Exact (`PRL` 117, 170404) |
| 16 | `fhp1986` | PASS | Exact (`PRL` 56, 1505–1508) | 38 | `guomohar2017` | PASS | Exact (`JGT` 85, 217–248) |
| 17 | `chalker1988` | PASS | Exact (`J. Phys. C` 21, 2665–2679) | 39 | `bhy2017` | `[MAJOR-15]` | Growing $d \in [N^\alpha, N^{2/3-\alpha}]$, NOT fixed $d$! |
| 18 | `deutsch1991` | PASS | Exact (`PRA` 43, 2046–2049) | 40 | `devakul2017` | PASS | Exact (`PRB` 96, 214201) |
| 19 | `csordas1991` | `[MINOR-9]` | Pages `1491--1500` (not `1491--1499`) | 41 | `tekur2018` | PASS | Exact (`PRB` 98, 104305) |
| 20 | `hejhal1992` | PASS | Exact (`Exp. Math.` 1, 275–305) | 42 | `foini2019` | PASS | Exact (`PRE` 99, 042139) |
| 21 | `bggs1992` | PASS | Exact (`PRL` 69, 1477–1480) | 43 | `dymarsky2022` | PASS | Exact (`PRL` 128, 190601) |
| 22 | `srednicki1994` | PASS | Exact (`PRE` 50, 888–901) | | | | |

---

### 4.3 Top 5 Sharpest Hostile Referee Objections (*CMP* / *Ann. Henri Poincaré* / Analytic Number Theory)

1. **Objection 1 — Severe Finite-Size Ceiling ($m \le 12$) & Pre-Asymptotic Crossover Conflation:**
   Every full-EVD, ETH, and Čech–Hodge claim in Parts III–IV is bounded by $m \le 12$ on $c3_m$ ($M_{\mathrm{gc}} = 3{,}888$, linear diameter $12$ sites, $L = 4$ Leray overlap thickness only $m/4 = 3$ sites!) and $m \le 24$ on $p3_m$. In 2D Class A ($p3_m$), the unitary Anderson localization length grows exponentially with conductance ($\xi_{\mathrm{loc}} \sim \ell e^{\pi g} \gg 24$), so the observed subdiffusive exponents on $m \le 64$ cannot distinguish genuine asymptotic localization from finite-cut percolation tortuosity. On $\mathrm{Heis}_3(16)$, vertical propagation wraps the central $z$-torus by step $n = 5$ (making `Heis_3` hydrodynamic exponents a 4-step transient). On `c3_8` $\to$ `c3_12`, extracting the ETH scaling exponent $\gamma_{\mathrm{diag}}$ from **two system sizes** ($m = 8, 12$) has zero residual degrees of freedom to separate $M^{-1/3}$ diffusive scaling from $M^{-1/2}$ + finite-boundary corrections.

2. **Objection 2 — Post-Hoc Regularization, Selective Table Omissions, and Baked-In Nerve Topology in Conjecture 4:**
   The original pre-registered bare resolvent $G(E_0 = 1/2)$ failed catastrophically across every lattice ($f_{\mathrm{exact}} = 96\%\text{--}99.99\%$). Round 2 rescues the narrative by introducing a continuous broadening scale $\eta \in [1/16, 1]$ imported from Part III's empirical Thouless width — breaking the monograph's "parameter-free" premise. Meanwhile, the supposedly parameter-free off-spectrum alternative ($E_0 = -6.5$) **fails** on `Heis_3(12, 16)` ($f_{\mathrm{exact}} = 68.7\%\text{--}75.3\%$) and $\mathrm{PSL}_q$ ($87.9\%\text{--}91.0\%$), rows silently omitted from Table 19 (`[CRITICAL-3]`). Worse, on $\mathrm{PSL}(2,\mathbb{F}_{19})$, Borel $f_{\mathrm{coexact}}$ actually *exceeds* Incommensurate $f_{\mathrm{coexact}}$ at `3` of `6` $\eta$ values ($\eta \in \{1/4, 1/2, 1\}$), and Track 2's headline topological contrast ($S^3$ vs. $S^1$ nerve) is **tautologically baked into the cover definitions** (`src/conj4/covers.rs:318–382`): `inc_4fold` uses `4` transverse functions populating all $2^4 = 16$ orthants of the cross-polytope boundary $\partial\beta_4 \cong S^3$, whereas `borel_4fold` uses `4` cyclic shifts of a **single 1D coset map** $\rho \in \mathbb{P}^1(\mathbb{F}_q)$ populating only `8` circle sectors ($S^1$). Four commensurate coset projections from distinct subgroups ($Bx, xB, B^-x, xB^-$) would equally produce an $S^3$ nerve!

3. **Objection 3 — Confounded "Emergent $\mathrm{SO}(3)$ Isotropy":**
   Uncut Chiral $c3_m$ is *not* $\mathrm{SO}(3)$-isotropic at leading order: Theorem 8.4's own dispersion `lamChiral` has a nonzero $O(t)$ ballistic drift $-\frac{2}{3}t(k_x+k_y+k_z)$ pointing strictly along the $(1,1,1)$ screw axis. Meanwhile, the composite Weyl cut $W_{3\mathrm{D}}$ assigns six distinct anisotropic weights $(25, 35, 49, 55, 77, 91)$ to $(x^2, y^2, z^2, xy, yz, zx)$ plus lexicographic tie-breaking — **explicitly breaking** microscopic $C_3$ symmetry! Claiming "emergent $\mathrm{SO}(3)$ isotropy" from two wavevector ratios at $m = 12$ (and reporting `2.27–3.83` oblique-coordinate distortion as $D_\parallel/D_\perp$ on 2D $p3_m$) conflates second-order cubic/trigonal homogenization with genuine continuous rotational symmetry.

4. **Objection 4 — Overstated "$\mathbb{R}$-Free / Zero-Transcendental" Epistemology:**
   Because the Cayley propagator $U_\tau = (I - i\tau H)(I + i\tau H)^{-1} = e^{-2i\arctan(\tau H)}$ is a strictly monotone rational function of $H$, $U_\tau$ shares **identical eigenvectors and identical level ordering** with the ordinary induced-subgraph adjacency matrix $H_{R_{\mathrm{gc}}}$. Every spectral gap ratio, IPR, Porter–Thomas distribution, and diagonal/off-diagonal ETH matrix element is already a property of standard induced-subgraph spectral graph theory over $\mathbb{Z}[i]$; $U_\tau$ introduces only a dispersive energy reparametrization with Jacobian $(1 + \tau^2 E^2)^{-1}$. Simultaneously, every numerical diagnostic relies on IEEE-754 `f64` QR/tridiagonal eigensolvers, `.sqrt()`, `.atan()`, `.ln()`, `.cos()`, `.sin()`, and continuous $\eta$ grids.

5. **Objection 5 — Speculative Number-Theoretic Analogies in Section 17:**
   Even behind Remark 17.1's disclaimer, Section 17 (`L1871–1877`) stretches completely generic linear algebra of *any* Hermitian matrix — rank-1 real trace vanishing, rank-2 antisymmetric coboundary exactness, single-pole $O(\delta_1^{-2})$ residue dominance, short-time memory vs. GUE bulk rigidity, and $\beta = 1 \leftrightarrow 2$ Cooperon doubling — into analogies with Selberg's sieve parity barrier, Deuring–Heilbronn Siegel-zero repulsion, Maier's matrix theorem, and Chebyshev's bias, without constructing any sieve weight, Euler product, or arithmetic operator on $\mathbb{Z}$. A hostile *CMP* or analytic-number-theory referee will insist on stripping these rhetorical analogies down to a brief concluding remark centered strictly on the falsifiable $S$-integer graph prediction ($S = \{2,3\}$ vs. $S = \{2,3,5\}$).

---

## 5. Front 5 — Release Packaging & Fresh-Clone Reproducibility Audit

### 5.1 `[CRITICAL-1]` Complete Absence of Public Release Metadata & Legal License
- Despite the branch cut being intended for pre-`v4.0.0` / Zenodo DOI release verification, **none** of the following files exist anywhere in the working directory, `HEAD`, any branch/tag, git stash, or `git reflog`:
  - `README.md` — **MISSING**
  - `CITATION.cff` — **MISSING**
  - `.zenodo.json` — **MISSING**
  - `LICENSE` / `LICENSE-MIT` / `LICENSE-CC-BY-4.0` — **MISSING** (legally defaults to *"All Rights Reserved"*, blocking open archival/reuse)
  - `scripts/verify_all.sh` — **MISSING**
  - `SHA256SUMS.txt` — **MISSING**

### 5.2 `[CRITICAL-4]` Wall-Clock Timing Non-Determinism & Hardware-Speed Data Omission
1. **Non-deterministic JSON artifacts:** All `12` `results/*.json` files serialize floating-point wall-clock durations (`total_wall_seconds`, `solve_seconds`, `evd_seconds`, `elapsed_seconds`, `factor_solve_seconds`). Re-running any binary on any machine immediately invalidates file-level SHA-256 checksums of `results/*.json`!
2. **CPU-speed conditional branch dropping scientific results (`src/main.rs:146–173`):**
   `src/main.rs` times the `q = 19` bulk EVD, computes `est_q23 = 6.2 * q19_bulk_secs`, and executes `q = 23` `A_closed_bulk` **only** `if est_q23 < 180.0`! On a slower CI runner or laptop, `cargo run --release` silently omits the primary `q = 23` closed-bulk control record from `results/ablation_metrics.json` and `results/ablation_summary.csv`.

### 5.3 `[MAJOR-16]` Fresh-Clone Portability Traps, Stale Manifests & Repository Clutter
1. **449 Non-Portable `sha256sum` Shell Handcuffs (`tests/preflight*.rs`):**
   - Across `11` of the `12` test files (`tests/preflight_round2.rs` through `tests/preflight_conj4_round2.rs`), `449` test assertions (pinning `138` unique paths, including `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `monograph.tex`, `monograph.pdf`, and `logs/*.log`) shell out to `std::process::Command::new("sha256sum")`.
   - **Portability failure:** Fails out-of-the-box on macOS (which ships `shasum -a 256`, not GNU `sha256sum`) and minimal containers lacking coreutils.
   - **Maintenance deadlock:** Fixing a single bug in `src/stats.rs`, updating `Cargo.toml` version to `4.0.0`, or registering a module in `src/lib.rs` fails all `11` test suites simultaneously.
2. **Hardcoded `/home/tryggth2009/prob-graph` in all 4 Python figure scripts** (`[MAJOR-13]`).
3. **Lean 4 Fresh-Clone Behavior (`lean/lakefile.toml` + `lean/lake-manifest.json`):**
   - `lean/lean-toolchain` specifies `leanprover/lean4:v4.33.1`, and `lean/lake-manifest.json` pins `mathlib` to `0df444a360eaa60ab8c11dca51a86af692955474` (`inputRev = "v4.33.1"`).
   - Because `mathlib` is declared via `[[require]]` in `lean/lakefile.toml:12–15`, `cd lean && lake exe cache get` **will** work on a clean machine with `elan` and internet access (preventing a multi-hour Mathlib rebuild from source), **provided** `verify_all.sh` explicitly runs `lake exe cache get` (or instructs the user to do so) when `lean/.lake` is absent.
   - However, `defaultTargets = ["IncommensurateCut", "Main"]` (`lean/lakefile.toml:4`) skips `78/106` theorems (`[MAJOR-1]`), and `version = "0.1.0"` is stale.
4. **Stale `Cargo.toml` (`L1–6`):** Still carries `version = "0.1.0"`, stale v1 description (`"...for Conjecture 1 (Incommensurate-Cut Conjecture on PSL(2, F_q))"`), and omits `license`, `authors`, `repository`, and `rust-version`.
5. **Tracked Build Clutter & Competing Monographs:** `.gitignore` lists `*.aux` and `*.out`, yet `monograph.aux` and `monograph.out` remain tracked in Git alongside `monograph.log`, `monograph_master.log`, stale v1 `monograph.tex` + `monograph.pdf`, `monograph_v3_backup.tex`, and `14` root `REVIEW_PACKET*.md` files (`~2.0 MB` of historical logs cluttering root).

### 5.4 Required `v4.0.0` Public Metadata Specifications
Before tagging `v4.0.0`, create:
- **Dual Licensing:** `LICENSE-MIT` (for Rust, Lean 4, Python, and shell source code) + `LICENSE-CC-BY-4.0` (for `monograph_master.{tex,pdf}`, `figures/*.pdf`, `results/*.{json,csv}`), declared in `README.md`, `Cargo.toml` (`license = "MIT"`), `CITATION.cff`, and `.zenodo.json`.
- **`CITATION.cff` (`cff-version: 1.2.0`):** Exact title matching `monograph_master.tex`, version `4.0.0`, release date, author family/given names + ORCID (confirm author attribution with maintainer — do not fabricate an ORCID), dual license declaration, repository URL, and abstract free of overclaims.
- **`.zenodo.json`:** `title`, `upload_type: "publication"`, `publication_type: "book"` (or `"report"`/`"workingpaper"`), `creators`, `license: "CC-BY-4.0"` (with MIT code license noted in `description`), `version: "4.0.0"`, `keywords`, and `related_identifiers` pointing to the GitHub release tag.
- **`README.md` Scope Guardrails:** Must explicitly state the finite-size scope ($m \le 12$ for EVD/ETH/Hodge, $m \le 64$ for matrix-free wavepackets), state that `G_eta` introduces an empirical broadening scale and that off-spectrum $E_0 = -6.5$ remains exact-dominated on `Heis_3` and $\mathrm{PSL}_q$, report the exact audited theorem count and EVD count, and document fresh-clone prerequisites (`rustc`, `elan` + `lake exe cache get`, Python `numpy`/`matplotlib`).

---

## 6. Front 6 — Concrete Architectural Reorganization Blueprint (`Phase 2` Plan)

Execute **Phase 1** (fixing `[CRITICAL-2]`, `[CRITICAL-3]`, `[CRITICAL-5]`, `[MAJOR-2]`–`[MAJOR-11]`, `[MAJOR-14]`, `[MAJOR-15]`, `[MINOR-1]`–`[MINOR-14]` in `monograph_master.tex`, Lean, and Rust) **before** or cleanly staged ahead of **Phase 2**, so regenerated scientific artifacts are frozen once.

### `[REORG-1]` Refactor `src/` Into a Unified, Warning-Free Cargo Library (Eliminate All 111 `#[path]` Hacks)
Currently `111` `#[path = "..."]` attributes across `22` files (`11` binaries + `11` tests) force Cargo to recompile `round2..round6`, `conj2..conj4` up to `12` times with `#![allow(dead_code)]`, while `9` helper families (cut partitioner, Hermitian symmetrization, Bunch–Kaufman `lblt` fold + 2-step iterative refinement, bulk EVD, `verify_evd_*`, OLS linear fit, `W_theta` jackknife, GC extractor, and CSV writers) are copy-pasted `4`–`7` times each.

**Target Module Architecture:**
```text
src/
├── lib.rs                      # pub mod core; part1_spectral; part2_hydro; part3_eth; part4_cech_hodge;
├── core/
│   ├── mod.rs
│   ├── group.rs                # PSL(2,F_q), SL(2,Z/mZ)/{+-I} (fix "PSL(2,Z/mZ)" label bug)
│   ├── crystal.rs              # p3_m, c3_m, Heis_3, InducedSparseGraph, single extract_induced_gc()
│   ├── partition.rs            # pub CutPartition::from_sides() (eliminates 4 copies)
│   ├── linalg.rs               # Unified c64/f64 LBLT Schur fold + 2-step refinement,
│   │                           # symmetrize_hermitian (fixing 2.0*diag.im.abs()),
│   │                           # VerifiedHermitianEvd, thin SVD
│   ├── stats.rs                # Fixed post-null-filter degeneracy_fraction, bulk_trim_indices,
│   │                           # non-straddling block jackknife (including <r>), single fit_ols()
│   └── io.rs                   # RFC-4180 CSV writer (quotes fields with ',', '"', '\n'),
│                               # deterministic JSON writer (zero timing fields in results/*.json)
├── part1_spectral/             # long_range.rs, eigen_stats.rs, impedance.rs, dirichlet.rs, scar.rs
│                               # (move halo-free lambda < -0.2 H_eff recovery + jackknife SE into scar.rs)
├── part2_hydro/                # weyl.rs, propagator.rs, superop.rs, hydro.rs, shock.rs, subriem.rs
├── part3_eth/                  # eth.rs, kubo.rs
├── part4_cech_hodge/           # covers.rs, wilson.rs, hodge.rs, spectral.rs (shared slice-period/vh helper)
└── bin/                        # Thin CLI entrypoints using `use incommensurate_cut_experiment::*;`
                                # ZERO `#[path = "..."]`, ZERO `#![allow(dead_code)]`, ZERO compiler warnings
```
- **Determinism & Bit-Reproducibility Gate:**
  1. Remove the `if est_q23 < 180.0` wall-clock branch in `src/main.rs:146–173` (always run `q = 23` `A_closed_bulk`; allow an explicit opt-in `--fast-smoke` CLI flag only for developer tests).
  2. Split wall-clock runtime telemetry out of `results/*.json` into `logs/timings/*.json`, making `results/*.{json,csv}` **100% bit-deterministic across machines and runs**.
  3. Run a pre-vs-post numerical diff script asserting `0` ULP (or `< 1e-15` across parallel reduction ordering) on every unaffected observable, while explicitly logging intentional bugfixes (`degeneracy_fraction`, RFC-4180 CSV quoting, corrected `SL(2,Z/mZ)/{+-I}` labels, and `vh` / `G_deg` / `p3_m` metric alignment).
  4. Update `Cargo.toml` to `version = "4.0.0"`, unified 4-part description, `license = "MIT"`, `authors`, `repository`, and `rust-version`.

### `[REORG-2]` Unify `lean/` Under a Single `lake build` Hierarchy
- Update `lean/IncommensurateCut.lean` to import **every** proof module across Parts I–IV (`17` proof modules, `110+` theorems).
- Consolidate all `#print axioms` audits from `Main.lean`, `Conjecture2.lean`, `Conjecture3.lean`, `Conjecture4.lean`, and `Conjecture4R2.lean` into `lean/Main.lean` (including the `4` previously skipped `Conjecture2` theorems and the Phase 1 upgrades: unconditional degenerate `MazurBound`, proved Eckmann existence in `CombinatorialHodge`, fixed `SchurScarBound` deduction, and `GaussianRat` closure if added).
- Update `lean/lakefile.toml` to `version = "4.0.0"`, define `[[lean_exe]] name = "verify_theorems" root = "Main"`, and set `defaultTargets = ["IncommensurateCut", "verify_theorems"]`.
- **Single-command verification gate:** `cd lean && lake build && lake exe verify_theorems` compiles 100% of Lean modules and emits a complete `#print axioms` audit permitting only `{propext, Classical.choice, Quot.sound}` (zero `sorryAx`, zero custom axioms).

### `[REORG-3]` Replace 449 Hardcoded `sha256sum` Test Handcuffs With Portable Invariant Suites
- Delete all `449` `Command::new("sha256sum")` source/artifact hash assertions across `tests/preflight_round2.rs`–`tests/preflight_conj4_round2.rs` (immutable round-by-round provenance is already permanently anchored on Git tags `v1.0-conjecture1`, `v2.0-conjecture2`, `v3.0-conjecture3`, and `v4.0-conjecture4`).
- Consolidate `tests/` into 4 fast, warning-free, OS-portable Rust integration test suites (`tests/part1_spectral.rs`, `tests/part2_hydro.rs`, `tests/part3_eth.rs`, `tests/part4_cech_hodge.rs`) verifying algebraic identities, exact Lean witness matrices (including the true $H_{\mathrm{tri}}$ and `counterexampleHEE_Z`), unitarity, continuity, gauge invariance, and Hodge orthogonality with zero external process dependencies.

### `[REORG-4]` Clean Up `scripts/` Python Figure Pipeline
- Replace `ROOT = Path("/home/tryggth2009/prob-graph")` with `ROOT = Path(__file__).resolve().parents[1]` in all `4` figure scripts.
- Read the halo-free $\lambda < -0.2$ $H_{\mathrm{eff}}$ recovery curve and jackknife SE directly from `results/round7_metrics.json` (deleting the inline scientific computation in `build_figures.py:279–294`), remove the `len(parts) == 15` malformed-CSV workaround (`build_figures.py:341–344`), and add `scripts/requirements.txt` pinning `numpy` and `matplotlib`.

### `[REORG-5]` Clean Up Root Directory & Consolidate Manuscript Artifacts
- Archive all `14` `REVIEW_PACKET*.md` files and historical `logs/*.log` under `docs/audit_trail/`.
- Archive stale v1 `monograph.tex`, `monograph.pdf`, and `monograph_v3_backup.tex` under `docs/audit_trail/v1_monograph/`.
- Untrack build artifacts (`git rm --cached monograph.aux monograph.log monograph.out monograph_master.log`) and update `.gitignore` to ignore `*.aux`, `*.log`, `*.out`, `*.toc`, `*.synctex.gz`, `/target`, `lean/.lake`, and `__pycache__/`.
- Keep a single canonical `monograph_master.tex` $\to$ `monograph_master.pdf` at repository root (or `paper/monograph.tex` with a documented build command).

### `[REORG-6]` Create Release Metadata, `SHA256SUMS.txt`, and Portable `scripts/verify_all.sh`
- Add `README.md`, `CITATION.cff`, `.zenodo.json`, `LICENSE-MIT`, `LICENSE-CC-BY-4.0`, and a single release-level `SHA256SUMS.txt` hashing deterministic `results/*.{json,csv}`, `figures/*.pdf`, `lean/**/*.lean`, and `monograph_master.{tex,pdf}`.
- Implement `scripts/verify_all.sh` (`#!/usr/bin/env bash`, `set -euo pipefail`, repo-relative `ROOT_DIR`):
  1. **Cross-platform SHA-256 check:** Auto-detect `sha256sum -c` (Linux) vs. `shasum -a 256 -c` (macOS).
  2. **Rust tests & warning gate:** `RUSTFLAGS="-D warnings" cargo test --release --locked`.
  3. **Lean 4 full build & axiom audit:** Detect unpopulated `lean/.lake` and run `lake exe cache get` (or fail with explicit instruction if offline), then run `lake build && lake exe verify_theorems` plus a strict zero-`sorry` / zero-custom-`axiom` grep check across `lean/IncommensurateCut/`.
  4. **Python figure regeneration check:** Run all `4` `scripts/build_*_figures.py` scripts into a clean output check verifying zero hardcoded paths and clean RFC-4180 CSV parsing.
  5. **Optional `--full-recompute` flag:** Re-executes all `12` Rust binaries and diffs regenerated `results/*.{json,csv}` against `SHA256SUMS.txt` (now achievable because wall-clock timing floats have been moved out of `results/*.json`).

---

## Appendix: Audit Integrity Verification
- **Tracked file modifications:** `0` (`git diff` strictly empty; `git status --short` contains solely untracked `RED_TEAM_AUDIT_V4.md`).
- **Temporary scratch files left on disk:** `0`.
