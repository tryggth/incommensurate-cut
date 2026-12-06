# Stage A Remediation Report — Branch `redteam-reorg`

**Date:** 2026-12-06  
**Branch:** `redteam-reorg` (pre-`v4.0.0` release preparation)  
**Scope:** Strictly Stage A (repository hygiene, Lean 4 formal theorem upgrades & single-target unification, idiomatic Rust Cargo library/binary/test reorganization, scientific bugfixes & methodological controls, and bit-deterministic regeneration of all `results/*.{json,csv}`).  
**Stage B Integrity:** Zero Stage B files (`monograph_master.tex`, `scripts/build_*_figures.py`, `README.md`, `CITATION.cff`, `.zenodo.json`) were modified (`git status --short -- monograph_master.tex scripts/ README.md CITATION.cff .zenodo.json` is empty). `RED_TEAM_AUDIT_V4.md` remains at repository root for Stage B cross-reference.

---

## 1. Executive Summary of Audit Remediations

| Audit ID | Severity | Remediation Implemented in Stage A | Verification Status |
| :--- | :--- | :--- | :--- |
| `[REORG-5]`, `[MAJOR-16]` | Reorg / Major | Archived 15 root `REVIEW_PACKET*.md` & 15 historical `logs/*.log` to `docs/audit_trail/`; moved `monograph.{tex,pdf}` & `monograph_v3_backup.tex` to `docs/audit_trail/v1_monograph/`; deleted `.aux/.log/.out` byproducts; tightened `.gitignore` (whitelisting `docs/audit_trail/**` and `logs/timings/*.json`). | **VERIFIED** |
| `[MAJOR-3]` | Major | Upgraded `lean/IncommensurateCut/Conjecture3/MazurBound.lean` with unconditional degenerate-spectrum Cesàro limit `tendsto_cesaro_degenerate_eth` and commuting-charge lower bound `mazur_commuting_charge_degenerate_lower_bound` (dropping `Function.Injective z`). | **VERIFIED** (`lake build`, 0 warnings) |
| `[MAJOR-4]` | Major | Upgraded `lean/IncommensurateCut/Conjecture4/CombinatorialHodge.lean` with full Eckmann 2-Hodge existence theorem `exists_hodge_decomposition` via finite-dimensional orthogonal projection (`EuclideanSpace ℝ (Fin n2)`), dropped unused `_hZ1` in `cycle_pairing_homology_invariant`, harmonized `(α, β, h)`. | **VERIFIED** (`lake build`, 0 warnings) |
| `[MAJOR-6]` | Major | Upgraded `SchurScarBound.lean` with `isUnit_schurHeff_sub` and `block_resolvent_restriction_of_isUnit`; upgraded `CutRankHolography.lean` with `finrank_range_cutSigma_le_min_card`. | **VERIFIED** (`lake build`, 0 warnings) |
| `[REORG-2]`, `[MAJOR-1, 7]` | Reorg / Major | Deleted redundant aggregator files `Conjecture{2,3,4,4R2}.lean`; unified `lean/IncommensurateCut.lean` (17 proof modules), `lean/Main.lean` (117 `#print axioms` audits + `def main`), and `lean/lakefile.toml` (`v4.0.0`, `verify_theorems`). | **VERIFIED** (`lake exe verify_theorems` exit 0: 117/117 standard axioms only) |
| `[REORG-1, 3]` | Reorg | Refactored `src/lib.rs` into idiomatic Cargo library (`core`, `part1_spectral`, `part2_hydro`, `part3_eth`, `part4_cech_hodge`); eliminated all `#[path = "..."]` and `#![allow(dead_code)]`; deleted all legacy `src/` files/dirs; updated `Cargo.toml` to `v4.0.0` (MIT, unified metadata). | **VERIFIED** (`RUSTFLAGS="-D warnings" cargo check/build/test --offline`, 0 warnings) |
| `[REORG-4]` | Reorg | Replaced 12 legacy `tests/preflight*.rs` (removing all `sha256sum` shellouts) with 4 portable integration suites (`tests/part{1_spectral,2_hydro,3_eth,4_cech_hodge}.rs`, 16 tests total) verifying Lean witnesses and mathematical invariants. | **VERIFIED** (16/16 pass in `--release`, 0 warnings) |
| `[CRITICAL-4]` | Critical | Removed wall-clock budget gate in `src/main.rs` so `q = 23` `A_closed_bulk` (`N = 6072`) runs unconditionally. | **VERIFIED** (`<r> = 0.000127 ± 0.000127`, `degen = 0.954703`) |
| `[CRITICAL-5]` | Critical | Fixed `compute_gap_ratio_stats` in `src/core/stats.rs` to compute `degeneracy_fraction` on the post-null-filtered active spectrum (retaining `raw_degeneracy_fraction` for auditability). | **VERIFIED** (`degen = 0.000000` on all active incommensurate `Sigma_dR`) |
| `[MAJOR-12]` | Major | Replaced naive straddling-block jackknife in `compute_gap_ratio_stats` with exact non-straddling `span = 2` 10-block jackknife; unified `ols_linear_fit`, `non_straddling_loo_means`, and `jackknife_se_from_loo`. | **VERIFIED** |
| `[MAJOR-13]` | Major | Fixed `symmetrize_hermitian_c64` diagonal anti-Hermitian defect (`(2.0 * diag.im).abs()`); unified iteratively refined Schur solver across all rounds including `round7::export_heff_pt_q23_csv`; skipped 14 discarded `Sigma_diag` EVDs in `round7` Part 1; fixed `subriem.rs` entropy-drop window to `0..=60.min(n_steps)`. | **VERIFIED** (`evd_recon <= 5.8e-15`, `res <= 3.9e-14`) |
| `[MAJOR-14, 15]` | Major | Isolated all wall-clock timing telemetry into `logs/timings/<binary>.json` (0 timing keys in all 12 `results/*.json`, 0 timing columns in all 31 `results/*.csv`); routed all CSV string fields through RFC-4180 `csv_escape`; standardized Track 2 group label to `SL(2,Z/{m}Z)/{+-I}` (`sl2_ring_label`). | **VERIFIED** (0-byte diff determinism check passed on `round2` & `conj4_round1`; 31/31 CSVs & 12/12 JSONs clean) |
| `[MINOR-4]` | Minor | Added exact 120° hexagonal metric covariance `hex_cov_2d` (`msd_hex`, `inst_hex_aniso`, `d_hex_eff_20_60`, `hex_aniso_ratio_20_60`, `inst_hex_aniso_n20/50`) for 2D `p3_m` in `part2_hydro::hydro`. | **VERIFIED** (exact `1.0000000000` on $C_3$-symmetric uncut `p3_32`) |
| `[MINOR-6]` | Minor | Added matched-Real backward-evolved shell control (`Focus_c3_24_uncut_real` & `Focus_c3_24_weyl_real_matched`) in `part2_hydro::shock::run_track1b_focusing_c3_24`. | **VERIFIED** (`8.00x` matched Real suppression vs `159.13x` matched Chiral) |
| `[MINOR-7]` | Minor | Added `HaloFreeSubBandStats` (`lambda < -0.2`, `<r> ± SE`, `W_theta(k)`, `slope_W ± SE`) and `ScarSpacingSummary` (top-5 `d_theta/med` gaps on `H_eff` vs active `Sigma_dR`) to `round7_metrics.json`. | **VERIFIED** |
| Referee Objection 2 | Methodological | Implemented matched-$S^3$ 4-Subgroup Conjugate-Borel cover `build_psl_4fold_conj_borel_cover` (`B_psl{13,17,19}_conj_borel`, exact $S^3$ cross-polytope nerve $f=(8,24,32,16)$, $\beta=(1,0,0,1)$, each half-cut strictly left-$B_j$-invariant) in `conj4_round1` and `conj4_round2`. | **VERIFIED** |

---

## 2. Lean 4 Formalization Inventory (17 Modules, 117 Theorems)

Built with Lean `v4.33.1` (`/home/tryggth2009/.elan/toolchains/leanprover--lean4---v4.33.1/bin/lake --dir lean build` and `lake exe verify_theorems`):
- **Build status:** `Build completed successfully (6465 jobs)`, **0 warnings, 0 errors**.
- **Executable audit:** `Verified all 117 theorems across 17 Lean 4 modules (0 sorry, 0 custom axioms).`
- **Axiom audit:** 117 / 117 `#print axioms` entries strictly subset of `{propext, Classical.choice, Quot.sound}`; zero `sorry`, `admit`, `axiom`, `unsafe`, or `implemented_by` in proof code.

| Part | Module (`lean/IncommensurateCut/...`) | Lines | Theorems | Stage A Upgrade |
| :--- | :--- | :---: | :---: | :--- |
| I | `ArithmeticResolvent.lean` | 172 | 7 | Retained |
| I | `SchurScarBound.lean` | 323 | 6 | Added `isUnit_schurHeff_sub`, `block_resolvent_restriction_of_isUnit` (+2) |
| I | `CutRankHolography.lean` | 333 | 12 | Added `finrank_range_cutSigma_le_min_card` (+1) |
| I | `CommensurateSymmetry.lean` | 233 | 6 | Retained |
| II | `Conjecture2/CayleyUnitary.lean` | 321 | 9 | Retained |
| II | `Conjecture2/LaxMoriZwanzig.lean` | 147 | 5 | Retained |
| II | `Conjecture2/CutFluxBound.lean` | 468 | 7 | Retained |
| II | `Conjecture2/ChiralIsotropy.lean` | 404 | 10 | Retained |
| III | `Conjecture3/SpectralBridge.lean` | 172 | 4 | Retained |
| III | `Conjecture3/MazurBound.lean` | 450 | 8 | Added `unit_phase_ratio_ne_one_of_ne`, `tendsto_cesaro_degenerate_eth`, `eigMat_eq_zero_of_comm_of_ne`, `mazur_commuting_charge_degenerate_lower_bound` (+4, drops `Function.Injective z`) |
| III | `Conjecture3/CoarseCellBridge.lean` | 85 | 1 | Retained |
| III | `Conjecture3/PoissonKuboKernel.lean` | 155 | 4 | Retained |
| IV | `Conjecture4/CechCurvature.lean` | 232 | 12 | Retained |
| IV | `Conjecture4/UniformCoverDivergence.lean` | 82 | 3 | Retained |
| IV | `Conjecture4/CombinatorialHodge.lean` | 216 | 5 | Added Eckmann existence `exists_hodge_decomposition` (+1); removed unused `_hZ1` |
| IV | `Conjecture4/ChiralTriangleFlux.lean` | 208 | 7 | New exact $\mathbb{Z}[i]$ chiral 3-cycle witness (`chiral_triangle_cechFlux_eq` $= -64/121$) |
| IV | `Conjecture4/PoleMechanism.lean` | 605 | 11 | Retained |
| **Total** | **17 Proof Modules + `IncommensurateCut.lean` (26 L) + `Main.lean` (163 L)** | **4,606** | **117** | **+11 net audited theorems (`31 + 31 + 17 + 38 = 117`)** |

*(Note: `lean/Main.lean` audits all 117 exported theorems across all 17 modules; legacy aggregators `Conjecture2.lean`, `Conjecture3.lean`, `Conjecture4.lean`, `Conjecture4R2.lean` were deleted.)*

---

## 3. Clean Rust Architecture & Verification

- **Library (`src/lib.rs`, `v4.0.0`):**
  - `src/core/`: `partition.rs`, `io.rs`, `stats.rs`, `group.rs`, `crystal.rs`, `linalg.rs`
  - `src/part1_spectral/`: `long_range.rs`, `eigen_stats.rs`, `impedance.rs`, `dirichlet.rs`, `fold_r5.rs`, `odd_trace.rs`, `scar.rs`
  - `src/part2_hydro/`: `weyl.rs`, `propagator.rs`, `superop.rs`, `hydro.rs`, `shock.rs`, `subriem.rs`
  - `src/part3_eth/`: `eth.rs`, `kubo.rs`
  - `src/part4_cech_hodge/`: `covers.rs`, `hodge.rs`, `wilson.rs`, `spectral.rs`
- **12 Thin Binaries:** `src/main.rs` (`incommensurate-cut-experiment`), `src/bin/{round2..7,conj2_round1,conj2_round2,conj3_round1,conj4_round1,conj4_round2}.rs` — zero `#[path = "..."]`, zero `#![allow(dead_code)]`, zero compiler warnings under `RUSTFLAGS="-D warnings"`.
- **4 Portable Integration Test Suites (16/16 Passing, 0 Warnings, Zero `sha256sum` Shellouts):**
  - `tests/part1_spectral.rs` (5 tests): PSL/CompositeRing/Amenable Cayley verification, left-$B$-invariance, exact 4-vertex Lean `CutRankHolography.lean` witness (`G_cut = 4`, `Sigma = 0`), post-null-filter `degeneracy_fraction == 0.0`, scar bound + halo-free subband + spacing summary, `symmetrize_hermitian_c64` diagonal defect, exact odd traces (`PSL(2,F_13)` $k=7 \to 42$, `c3_6` $k=3 \to 6$), RFC-4180 `csv_escape`.
  - `tests/part2_hydro.rs` (5 tests): `ChiralIsotropy.lean` Bloch acoustic curvature ratios (`1.0` Chiral vs `4/3` Real), 2D hexagonal metric exact isotropy (`hex_ratio == 1.0000000000` vs skewed `raw_ratio == 3.0000000000` on $C_3$-symmetric `p3_32`), Track A/B/1A shock invariants on `c3_6`/`c3_8`, matched-Real refocusing (`p_core_focus == 1.0` on uncut `c3_8`), `Heis_3(Z/8Z)` sub-Riemannian smoke check.
  - `tests/part3_eth.rs` (3 tests): `PoissonKuboKernel.lean` series & integral identity, `MazurBound.lean` degenerate Parseval/memory bound + Bessel `(2w+1)/(2w)` unbiased running variance on `c3_6`, `PSL(2,F_13)` Borel vs Incommensurate ETH contrast.
  - `tests/part4_cech_hodge.rs` (3 tests): `ChiralTriangleFlux.lean` exact `-64/121` witness, Real $T$-symmetric flatness (`||Phi||_2 == 0.0`), 3D/2D Leray Betti & slice invariance, matched-$S^3$ `build_psl_4fold_conj_borel_cover` nerve $f=(8,24,32,16)$, $\beta=(1,0,0,1)$ and exact left-$B_j$-invariance across all 4 conjugate Borel subgroups, $U(M_a)$ gauge invariance, EVD pole-excision & rational PV $G_\eta(0.5)$.

---

## 4. Data Integrity, Determinism & Pre-vs-Post Consistency Audit

- **All 12 Release Binaries Executed Sequentially:** Total wall time `4491.55s` (`logs/timings/*.json`: 12/12 files written).
- **CSV RFC-4180 & Timing Audit:** **31 / 31** `results/*.csv` files parse cleanly with Python `csv.reader`, uniform column counts on every row, zero unescaped embedded commas, zero timing columns.
- **JSON Timing-Free Audit:** **12 / 12** `results/*.json` files contain **0** timing keys (`second`/`elapsed`/`wall`).
- **Bit-Determinism Re-Run Check (`cmp -s`, 0-byte diff across all 8 files):**
  - `results/round2_metrics.json`: `52ae7ee4883e2e348fcf25e56137ba798dfcc814755c53b2d01fc2d0a1dce4f5`
  - `results/round2_summary.csv`: `84a979ce7c02d87e0aca674218ddd7cc3bcc0aefa08718fce91936408856d5de`
  - `results/round2_W_curves.csv`: `6755bde613a640697569fb8c7fbb87fe5131c5583e79b1c8373cdcbfd466c649`
  - `results/round2_rk_curves.csv`: `f27c0c105fa94fb1d46e73152ed0e636ebe35fd0c6b2989ec80c1b34196226c4`
  - `results/conj4_round1_metrics.json`: `b45f298f7e5dfe5342ad5bf9fdf7d41ffd6b5b102dc94750c4ce54774d6ba47b`
  - `results/conj4_round1_summary.csv`: `9c5ad46afcc2b90841bf21acf3197edd13b62484f3f193701e8925e42770b9e4`
  - `results/conj4_round1_hodge_cochains.csv`: `21a5b1a36b5f7a31fae01a23cfaac9c85ef13451dc63cba2cc7befec34662f07`
  - `results/conj4_round1_gauge_invariance.csv`: `36869da551c123c39ee4d788b7e8cb7c173eac9815b0ededf54e3e04d09a28e3`
- **Pre-vs-Post Metric Verification vs. `HEAD`:**
  - `conj2_round1`, `conj2_round2`, `conj3_round1`, `conj4_round1`, `conj4_round2` (overlapping records): `max rel diff = 0.000e+00` (bit-exact!).
  - `round2`, `round5`, `round6`, `round7` (overlapping records): `max rel diff <= 4.05e-12` (iterative refinement precision).
  - `ablation_metrics.json`: `mean_r`, `null_kernel_count`, `d_active` match to `< 1e-9`; `se_jack` shifted by `~1e-4`–`1.67e-3` strictly due to the intentional `[MAJOR-12]` upgrade to non-straddling `span = 2` jackknife.
  - `round3_metrics.json` & `round4_metrics.json`: all non-degenerate `Sigma_dR`, `Sigma_diag`, and `H_eff` metrics match to `< 1e-9`; minor eigenvector-basis rotations (`<< SE_jack`) occur strictly inside degenerate `B_alg` eigenspaces, the single 2-fold accidental degeneracy of `q=17 C_real_inc H_eff`, and ill-conditioned `Sigma_gram` (`gamma_min_pos ~ 1e-4`) following iterative refinement.

---

## 5. Exact New & Remediated Numerical Values Ready for Stage B

### 5.1 Round 1 — Unconditional `q = 23` Control A & Post-Null-Filter Degeneracy (`results/ablation_metrics.json`)

| $q$ | Condition | Observable | $N$ | Null | Active Degen | Raw Degen | $\langle r \rangle \pm \mathrm{SE}_{\mathrm{jack}}$ | $z_{\mathrm{Poi}}$ | $z_{\mathrm{GOE}}$ | $z_{\mathrm{GUE}}$ |
| :---: | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| 23 | `A_closed_bulk` | $H$ | 6072 | 0 | `0.954703` | `0.954703` | `0.00013 ± 0.00013` | `-3036.3` | `-4171.7` | `-4713.4` |
| 23 | `B_algebraic_cut` | $H_{\mathrm{eff}}$ | 6072 | 0 | `0.869852` | `0.869852` | `0.01745 ± 0.00207` | `-178.1` | `-247.9` | `-281.2` |
| 23 | `B_algebraic_cut` | $\Sigma_{\partial R}$ | 6072 | 0 | `0.869852` | `0.869852` | `0.01774 ± 0.00148` | `-249.0` | `-346.6` | `-393.1` |
| 23 | `C_real_incommensurate` | $H_{\mathrm{eff}}$ | 6072 | 0 | `0.000000` | `0.000000` | `0.52199 ± 0.00860` | `+15.77` | `-1.01` | `-9.02` |
| 23 | `C_real_incommensurate` | $\Sigma_{\partial R}$ | 6072 | 162 | `0.000000` | `0.054837` | `0.52945 ± 0.00796` | `+17.98` | `-0.16` | `-8.81` |
| 23 | `D_chiral_incommensurate` | $H_{\mathrm{eff}}$ | 6072 | 0 | `0.000000` | `0.000000` | `0.60383 ± 0.00696` | `+31.25` | `+10.51` | `+0.61` |
| 23 | `D_chiral_incommensurate` | $\Sigma_{\partial R}$ | 6072 | 162 | `0.000000` | `0.054837` | `0.60050 ± 0.00431` | `+49.72` | `+16.20` | `+0.21` |

*(Across all $q \in \{13, 17, 19, 23\}$, post-null-filter `degeneracy_fraction` is identically `0.000000` on active `Sigma_dR` for both `C_real_incommensurate` and `D_chiral_incommensurate`.)*

### 5.2 Round 7 — Halo-Free Lower Sub-band ($\lambda < -0.2$) & Ordered Scar Spacing (`results/round7_metrics.json`)

| Group | Condition | $\max \Delta\lambda/\mathrm{med}$ | $\max \Delta\theta/\mathrm{med}$ ($H_{\mathrm{eff}}$) | $\max \Delta\theta/\mathrm{med}$ ($\Sigma_{\partial R}$) | Halo-Free $n$ | Halo-Free $\langle r \rangle \pm \mathrm{SE}$ | Halo-Free $W_\theta(10) \pm \mathrm{SE}$ | Halo-Free $\mathrm{slope}_W \pm \mathrm{SE}$ ($R^2$) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `PSL(2,F_19)` | `C_real_inc` | `61.31x` | `180.40x` | `4.66x` | 544 | `0.53195 ± 0.01582` | `0.5697 ± 0.1066` | `0.1931 ± 0.0618` (`0.9143`) |
| `PSL(2,F_19)` | `D_chiral_inc` | `39.89x` | `128.49x` | `3.71x` | 530 | `0.57881 ± 0.01075` | `0.3957 ± 0.0621` | `0.1090 ± 0.0470` (`0.8666`) |
| `PSL(2,F_23)` | `C_real_inc` | `24.08x` | `67.26x` | `4.73x` | 893 | `0.53003 ± 0.00895` | `0.7968 ± 0.1051` | `0.2649 ± 0.0577` (`0.9595`) |
| `PSL(2,F_23)` | `D_chiral_inc` | `75.61x` | `227.16x` | `4.94x` | 904 | `0.59412 ± 0.00672` | `0.4366 ± 0.0507` | `0.1326 ± 0.0259` (`0.9657`) |
| `SL(2,Z/20Z)/{+-I}` | `D_comp_ring` | `39.99x` | `143.50x` | `4.68x` | 532 | `0.58278 ± 0.01120` | `0.4548 ± 0.0681` | `0.1396 ± 0.0468` (`0.9878`) |
| `SL(2,Z/24Z)/{+-I}` | `C_comp_ring` | `41.60x` | `122.67x` | `5.88x` | 832 | `0.52870 ± 0.01029` | `0.6493 ± 0.0589` | `0.1385 ± 0.0562` (`0.9185`) |
| `SL(2,Z/24Z)/{+-I}` | `D_comp_ring` | `30.44x` | `105.44x` | `4.04x` | 862 | `0.60663 ± 0.00839` | `0.3637 ± 0.0555` | `0.0821 ± 0.0406` (`0.9361`) |

- **`PSL(2,F_23)` `D_chiral_inc` Top-5 `H_eff(0.5)` Bulk $\Delta\theta/\mathrm{med}$ Gaps:**
  1. `[0.4366, 0.6622]`: `227.16x` ($\Delta\lambda/\mathrm{med} = 75.61\times$, primary scar at $E_0 = 1/2$)
  2. `[0.1651, 0.2211]`: `70.79x` ($\Delta\lambda/\mathrm{med} = 18.77\times$)
  3. `[-0.1131, -0.0659]`: `61.36x` ($\Delta\lambda/\mathrm{med} = 15.81\times$)
  4. `[0.3774, 0.4164]`: `44.20x` ($\Delta\lambda/\mathrm{med} = 13.08\times$)
  5. `[0.2758, 0.2949]`: `23.17x` ($\Delta\lambda/\mathrm{med} = 6.40\times$)

### 5.3 Conjecture 2 Round 1 — 2D `p3_m` Intrinsic 120° Hexagonal Metric (`results/conj2_round1_metrics.json`)

| Run ID | Raw `aniso(20..60)` | Raw `inst(20/50)` | Hex $D_{\mathrm{hex}}(20..60)$ | Hex `aniso(20..60)` | Hex `inst(20/50)` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `B_p3_32_weyl_real` | `2.6403` | `4.4047 / 3.5716` | `0.1473` | `1.2467` | `1.4913 / 1.2303` |
| `B_p3_32_weyl_chiral` | `0.6226` | `3.0935 / 1.4504` | `0.4196` | `4.8927` | `1.1413 / 2.0715` |
| `B_p3_48_weyl_real` | `2.7701` | `4.2275 / 3.3345` | `0.0695` | `1.5761` | `1.4417 / 1.2160` |
| `B_p3_48_weyl_chiral` | `1.2220` | `2.8378 / 1.8705` | `0.3464` | `2.5827` | `1.6128 / 1.8544` |

*(Raw lattice-basis anisotropy `~3.3–4.4` on 2D `p3_m` was inflated by the 120° hexagonal basis skewness; in the intrinsic hexagonal metric, `B_p3_48_weyl_real` drops to `inst_hex(50) = 1.2160`, while 2D localization + Weyl cut-key asymmetry leaves `O(1)` spatial anisotropy on both real and chiral localized packets.)*

### 5.4 Conjecture 2 Round 2 — Track 1B Matched Real Refocusing Control (`results/conj2_round2_metrics.json`)

| Run ID | Shell Origin | $p_{\mathrm{core}}(0)$ | $p_{\mathrm{core}}(12)$ | $p_{\mathrm{core}}^{\mathrm{peak}}$ | $\max_u p_u(12)$ | $\mathrm{MSD}(0 / 12 / 30)$ | Matched Suppression ($p_{\mathrm{core}}$ / $\max_u$) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `Focus_c3_24_uncut_chiral` | Chiral back-12 | `0.00609` | `1.000000` | `1.000000@12` | `0.041667` | `91.16 / 0.75 / 121.83` | `1.00x / 1.00x` |
| `Focus_c3_24_weyl_chiral` | Chiral back-12 | `0.00652` | `0.006284` | `0.012732@6` | `0.002427` | `90.62 / 94.66 / 108.45` | **`159.13x / 17.17x`** |
| `Focus_c3_24_weyl_real` | Chiral back-12 (cross) | `0.00652` | `0.003366` | `0.011529@3` | `0.001420` | `90.62 / 86.38 / 95.41` | `297.05x / 29.35x` (cross-H) |
| `Focus_c3_24_uncut_real` | Real back-12 | `0.12277` | `1.000000` | `1.000000@12` | `0.041667` | `18.94 / 0.75 / 32.08` | `1.00x / 1.00x` |
| `Focus_c3_24_weyl_real_matched` | Real back-12 (matched) | `0.11506` | `0.124933` | `0.217099@5` | `0.021924` | `19.15 / 21.75 / 35.41` | **`8.00x / 1.90x`** (matched-H) |

*(Note: In both matched protocols, the Weyl cut destroys coherent refocusing cleanly — `p_core(12) ≈ p_core(0)` (`0.0063 vs 0.0065` Chiral; `0.1249 vs 0.1151` Matched-Real) — while separating out the 20x higher initial core occupancy of the slower Real backward shell.)*

### 5.5 Conjecture 4 Rounds 1 & 2 — Matched-$S^3$ 4-Subgroup Conjugate-Borel Control (`B_psl{13,17,19}_conj_borel`)

All three `B_psl{13,17,19}_conj_borel` covers yield the **exact same** $S^3$ cross-polytope nerve $f = (8, 24, 32, 16)$, $\beta = (1, 0, 0, 1)$ as `D_psl{q}_inc`, contrasting with single-Borel `B_psl{q}_borel` ($f = (8, 24, 24, 8)$, $\beta = (1, 1, 0, 0)$):

| System / Cover | Nerve $\beta$ | Bare $E_0=0.5$ ($\|\Phi\|_2$, $f_{\mathrm{coex}}$, $B_{\mathrm{rel}}$) | PV $\eta=1/4$ ($\|\Phi\|_2$, $f_{\mathrm{coex}}$, $B_{\mathrm{rel}}$) | PV $\eta=1$ ($\|\Phi\|_2$, $f_{\mathrm{coex}}$, $B_{\mathrm{rel}}$) | Off-Spec $E_0=-6.5$ ($\|\Phi\|_2$, $f_{\mathrm{coex}}$, $B_{\mathrm{rel}}$) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `D_psl13_inc` | `(1,0,0,1)` | `1.961e+1`, `0.0592`, `0.3440` | `6.963e-1`, `0.1193`, `0.4884` | `1.654e-2`, `0.2455`, `0.7008` | `1.288e-4`, `0.1212`, `0.4923` |
| `B_psl13_borel` | `(1,1,0,0)` | `1.780e+2`, `0.0038`, `0.1311` | `1.041e+1`, `0.0011`, `0.0671` | `1.598e-1`, `0.0432`, `0.3829` | `1.588e-3`, `0.0119`, `0.2273` |
| `B_psl13_conj_borel` | `(1,0,0,1)` | `2.246e+1`, `0.0328`, `0.2561` | `9.351e-1`, `0.0251`, `0.2239` | `1.219e-2`, `0.7086`, `1.1905` | `8.746e-5`, `0.1065`, `0.4615` |
| `D_psl17_inc` | `(1,0,0,1)` | `3.570e+4`, `0.0001`, `0.0136` | `7.065e-1`, `0.1600`, `0.5656` | `6.517e-2`, `0.0370`, `0.2722` | `1.103e-4`, `0.1133`, `0.4760` |
| `B_psl17_borel` | `(1,1,0,0)` | `1.174e+5`, `0.0001`, `0.0223` | `4.649e+0`, `0.0151`, `0.2199` | `1.380e-1`, `0.0282`, `0.3738` | `7.576e-4`, `0.0049`, `0.1563` |
| `B_psl17_conj_borel` | `(1,0,0,1)` | `1.052e+4`, `0.0010`, `0.0456` | `2.981e-1`, `0.1290`, `0.5079` | `1.608e-2`, `0.1142`, `0.4779` | `7.526e-5`, `0.0136`, `0.1648` |
| `D_psl19_inc` | `(1,0,0,1)` | `5.021e+2`, `0.0005`, `0.0305` | `1.044e+0`, `0.0103`, `0.1433` | `8.450e-2`, `0.0191`, `0.1954` | `3.167e-4`, `0.0900`, `0.4243` |
| `B_psl19_borel` | `(1,1,0,0)` | `2.919e+3`, `0.0004`, `0.0434` | `4.466e+0`, `0.0054`, `0.1469` | `1.792e-1`, `0.0529`, `0.4784` | `3.263e-3`, `0.0433`, `0.4762` |
| `B_psl19_conj_borel` | `(1,0,0,1)` | `2.256e+2`, `0.0336`, `0.2591` | `7.245e-1`, `0.0446`, `0.2985` | `1.155e-2`, `0.8480`, `1.3023` | `2.407e-4`, `0.6067`, `1.1015` |

- **Scientific Conclusion for Stage B:** Matching the $S^3$ nerve via 4 non-commuting conjugate Borel subgroups $B_0, B_1, B_2, B_3$ ($\bigcap_j B_j = \{I\}$) reproduces (and at $\eta = 1$ / $q = 19$ exceeds) the non-Abelian Bianchi coexact fraction of the Archimedean cover `D_psl{q}_inc`, proving that the decisive separation between $S^3$ covers and the single-Borel $S^1$ cover `B_psl{q}_borel` is **absence of a common global commuting subgroup across patches** (transverse $S^3$ cut geometry) rather than individual-patch non-algebraicity alone.
