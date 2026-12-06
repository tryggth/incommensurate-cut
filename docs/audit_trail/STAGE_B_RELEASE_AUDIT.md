# Stage B Release Audit Ledger (`v4.0.0`)

**Date:** December 6, 2026  
**Branch:** `redteam-reorg`  
**Author:** Jim Walters (*Independent Researcher, Port Townsend, Washington*)  
**Scope:** Complete manuscript remediation (`monograph_master.pdf`), portable figure regeneration (`figures/fig1..14.pdf`), companion narrative overview (`docs/theory_building_overview.{md,tex,pdf}`), and `v4.0.0` archival release layer.  
**Frozen Stage A Guarantee:** Zero modifications were made to `src/`, `tests/`, `lean/`, or `results/` during Stage B.

---

## 1. Portable Python Figure Pipeline (`[MAJOR-12, 13]`, `[REORG-4]`)

- Added `scripts/requirements.txt` (`numpy>=1.24`, `matplotlib>=3.7`).
- Updated all 4 figure scripts (`scripts/build_figures.py`, `scripts/build_conj2_figures.py`, `scripts/build_conj3_figures.py`, `scripts/build_conj4_figures.py`) to compute `ROOT = Path(__file__).resolve().parents[1]` (zero hardcoded paths).
- Replaced the legacy malformed-CSV `len(parts) == 15` workaround in `scripts/build_figures.py` with standard `csv.DictReader` and updated group labels to `SL(2,Z/{m}Z)/{+-I}`.
- Removed the inline Python spectral recalculation in `build_fig2` (`scripts/build_figures.py`) so Fig. 2 Panel (b) plots `heff_halo_free_subband` directly from `results/round7_metrics.json` with 10-block jackknife SE bars (`W_theta(10) = 0.4366 ± 0.0507`, `slope_W = 0.1326 ± 0.0259`).
- Added the matched-Hamiltonian Real control (`Focus_c3_24_weyl_real_matched`, `8.0×` arrest) to Fig. 7 Panel (b) (`scripts/build_conj2_figures.py`) and adjusted the inset position so zero curves overlap the inset or labels.
- Verified portability by executing all 4 scripts from `/tmp` and visually inspecting regenerated PDFs via `pdftoppm`.

---

## 2. Complete `monograph_master.tex` Remediation (`RED_TEAM_AUDIT_V4.md`)

Every `[CRITICAL]`, `[MAJOR]`, and `[MINOR]` finding plus all five Hostile Referee Objections were resolved directly against disk ground truth (`lean/IncommensurateCut/**/*.lean`, `lean/Main.lean`, `results/*.json`):

| Audit ID | Remediation Applied in `monograph_master.tex` |
| :--- | :--- |
| `[CRITICAL-1]` | Updated title, author (`Jim Walters`, no ORCID), companion metadata (`v4.0.0`, 12 binaries, 16 tests, 117 Lean 4 theorems across 17 modules), and Section 18 / Table 21 manifest. |
| `[CRITICAL-2]` | Replaced Theorem 15.4 (`\label{thm:chiral_witness}`) with the exact kernel-checked `ChiralTriangleFlux.lean` matrices ($H_{\mathrm{tri}}, G_{\mathrm{tri}}$) and arithmetic ($\Phi_{012} = -\tfrac{64}{121} \neq 0$). |
| `[CRITICAL-3]` & Ref. Obj. 2 | Reformulated Conjecture 4(2) and Section 16 honestly: Cauchy PV $G_\eta(0.5)$ cures pole flooding across all families while off-spectrum $E_0 = -6.5$ is a short-loop expansion sensitive to graph girth. Added ALL omitted Track 1 rows (`Heis_3(12,16)` at $E_0 = -6.5$, $2\mathrm{D}\ p3_{24}$ $f_R = \tfrac{5}{8}$ across $\eta \in \{\tfrac{1}{4}, \tfrac{1}{2}, 1\}$ and $E_0 = -6.5$) in Table 19 and the full 3-way Track 2 `Inc (S^3)` vs `Conj-Borel (S^3)` vs `Single-Borel (S^1)` comparison in Table 20. |
| `[CRITICAL-4, 5]` | Clarified post-null-filter `deg. frac. = 0.0000` (Section 4.1), refreshed `q = 23` `A_closed_bulk` (`0.00013 ± 0.00013`), and corrected Eq. `vh` to exact RMS $|C_{xy}| / \sqrt{\tfrac{1}{2}(C_{yz}^2 + C_{zx}^2)}$. |
| `[MAJOR-1..7]` | Upgraded Theorem 12.2 (`MazurBound.lean` unconditional degenerate-spectrum Cesàro & commuting-charge Mazur), Theorem 15.3 (`CombinatorialHodge.lean` Eckmann 2-Hodge existence & harmonized notation), Propositions 3.2/3.3/3.5 + loop-free Example 3.4, and Theorem 8.4 (explicit quadratic-jet & $O(t)$ screw-drift scope + proof). Refreshed Tables 1, 8, 14, and 18 directly from disk (`117` theorems across `17` modules, `4,606` module lines + `26` L + `163` L). |
| `[MAJOR-8..15]` | Fixed $c3_m$ screw relation ($g_3^3 = (1,1,1;0) \neq I$), exact quadratic-weight Eq. (19) `G_deg`, finite-$D_{\mathrm{act}}$ Beta KS CDFs, 0-based bulk slice, thin-SVD cutoff ($\gamma_a = \sigma_a^2 > 10^{-10}$), occupancy-weighted $S(\mathbf{q}, n)$, exact `max_solv = 3.88e-14`, Round 7 halo-free `W_theta(10) = 0.4366 ± 0.0507`, `slope_W = 0.1326 ± 0.0259`, and added `bhky2019`, `bg2008jems`, `bv2012`. |
| `[MINOR-1..14]` | Added Cramer's rule note, fixed `contractions` typo, fixed 2D Weyl key (`49r`), added Stage 0 `SE_jack` & `z_GOE = +20.86σ`, reported intrinsic $120^\circ$ hexagonal metric in Table 11, reported both $R^2_{\mathrm{ols}} = 0.9983$ and $R^2_{\mathrm{prop}} = 0.9607$ plus matched-Real `8.00×` arrest in Table 12, explained $\|d_2\|_{\mathrm{op}} = 4.0$ for $B_{\mathrm{rel}} > 1$, resolved symbol collisions ($\mathcal{K}_j$, $H_{E_0}$, $c_0$), and fixed bibliography details (`eckmann1944`, `pancharatnam1956`, `bombieri1977`, `csordas1991`). |
| Ref. Obj. 1, 3, 4, 5 | Added dedicated Subsection 17.2 (*Finite-Size Ceilings, Regularization Scope, and Epistemic Guardrails*) and condensed Subsection 17.3 around the falsifiable $S = \{2,3\}$ vs. $S = \{2,3,5\}$ $S$-integer prediction. |

- **LaTeX Build Result (`monograph_master.pdf`):** **45 pages**, **0 errors**, **0 warnings**, **0 overfull `\hbox`**, **0 overfull `\vbox`**, **46/46 references cited** (`0` uncited/missing). Visually inspected across 13 rendered pages via `pdftoppm`.

---

## 3. Companion Narrative & Project-Map Overview (`docs/theory_building_overview.{md,tex,pdf}`)

- Created LinkedIn-ready Markdown (`docs/theory_building_overview.md`) and Palatino LaTeX/PDF (`docs/theory_building_overview.tex` -> `docs/theory_building_overview.pdf`).
- Covers both the accessible narrative (looking beyond **Sets**, Montgomery's GUE zeros without randomness, the 4-part discrete Hodge triad with honest post-red-team scope, AI-assisted theory building, refusing "centipede" scaffolding, Lean 4 `#print axioms`, and clean-room hostile red-teaming) and the honest status table of all 5 related projects (including the explicit unreviewed-`v1` caveat and Google Drive link for *Conjecture*).
- **LaTeX Build Result (`docs/theory_building_overview.pdf`):** **3 pages**, **0 errors**, **0 warnings**, **0 overfull `\hbox`**, **0 overfull `\vbox`**. All 3 pages visually inspected via `pdftoppm`.

---

## 4. Public Release Layer & Clean-Room Verification (`[CRITICAL-1]`, `[REORG-6]`)

- Corrected Section 2 Lean filenames in `STAGE_A_REMEDIATION_REPORT.md` to match the exact 17 disk `.lean` modules and archived `RED_TEAM_AUDIT_V4.md` and `STAGE_A_REMEDIATION_REPORT.md` under `docs/audit_trail/`.
- Created `LICENSE-MIT`, `LICENSE-CC-BY-4.0`, `LICENSE`, `CITATION.cff` (`v1.2.0`), `.zenodo.json` (validated via `python3 -m json.tool`, zero `orcid` keys), publication-grade `README.md`, `SHA256SUMS.txt`, and cross-platform executable `scripts/verify_all.sh`.
- Verified end-to-end via automated Python cross-audit (0 discrepancies against `results/*.json` and `lean/Main.lean`) and `(cd /tmp && ./scripts/verify_all.sh --offline)` (100% PASS).
