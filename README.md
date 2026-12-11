# Incommensurate Cuts of Deterministic Chiral Cayley Graphs (`v5.0.0`)

**GUE Universality, $`\mathbb{Q}(i)`$ Hydrodynamics, Deterministic ETH, 2-Hodge Curvature, Arithmetic Prime-Carry Complexes, and the Traced Cut-Connection Equipment $`\mathcal{E}_{\mathrm{Cut}}`$**

**Author:** Jim Walters *(Independent Researcher, Port Townsend, Washington)*  
**Artifacts:** 55-page Archival Monograph · 3-page Overview Essay · 33-page Backstory Chronicle · 18 Zero-PRNG Rust Binaries · 45 Integration Tests (9 Suites) · 215 Zero-`sorry` Lean 4 Theorems (24 Modules) · 20 Vector PDF Figures · 72 Bit-Deterministic Datasets (`18` JSON + `54` RFC-4180 CSV)

---

### Quick Links — Read First

- **[Read the Full Technical Monograph (`monograph_master.pdf`, 55 pp.)](monograph_master.pdf)** — Complete three-movement, six-part Bookend Hourglass archival monograph (29 tables, 20 vector figures, 57 references).
- **[Read the Accessible Overview & Broader Project Map (`docs/theory_building_overview.pdf`, 3 pp.)](docs/theory_building_overview.pdf)** *(also available in [Markdown](docs/theory_building_overview.md))* — Narrative overview of the Bookend Hourglass release, `NT-Rounds 1–5` falsifications and closures, AI-assisted *theory building* methodology, and candid status map of the five-project research constellation.
- **[Read the Unabridged Backstory of the Paper (`docs/the_story_of_the_paper.pdf`, 33 pp.)](docs/the_story_of_the_paper.pdf)** *(also available in [Markdown](docs/the_story_of_the_paper.md))* — Complete true eight-day chronicle (December 3–10, 2026) of every conjecture, falsified dead end, red-team catch, prime-carry surprise, and refactoring behind `v5.0.0`, with author commentary and written without heavy technical machinery.

---

## Executive Summary: Three-Movement Bookend Hourglass Architecture

Can static Random Matrix Theory ($\mathrm{GUE}$) universality, irreversible isotropic continuum hydrodynamics, microscopic Eigenstate Thermalization ($\mathrm{ETH}$), non-Abelian gauge curvature with topological harmonic cohomology, and universal arithmetic carry-scrambling and $`t = 0`$ Cooperon transitions all emerge from strictly deterministic finite combinatorial networks with **zero random numbers, zero irrational edge phases, zero auxiliary SVD/polar scaffolding, and purely rational $`\mathbb{Q}(i)`$ operators**?

Organized in a three-movement **Bookend Hourglass Architecture**, `v5.0.0` states the compressed generative core upfront as the **Front Bookend**, retains 100% of `v4.0.0`'s verified continuous-physics corpus as **Movement I (Parts I–IV)**, subjects naive arithmetic projections to pre-registered pruning across $`S`$-integer, Beurling, Eratosthenes, sieve-parity, and Dirichlet-character complexes in **Movement II (Part V, `NT-Rounds 1–4`)**, and elevates the surviving invariants into formal category theory validated out-of-sample in **Movement III (Part VI, `NT-Round-5`)**:

| Movement / Part | Conjecture & Scope | Headline Empirical & Algebraic Results (`results/*.{json,csv}`) | Kernel-Checked Lean 4 (`lean/Main.lean`) |
| :--- | :--- | :--- | :--- |
| **Front Bookend** | **Equipment $`\mathcal{E}_{\mathrm{Cut}}`$ & Axioms `A1–A4`** *(§1)* | Compactified $`4`$-tuple $`(G,\omega,\mathcal{P},z)`$, master rational Cayley unitary $`U_z = (\eta I - i\Delta)(\eta I + i\Delta)^{-1} \in \mathbb{Q}(i)^{V\times V}`$ recovering $`G_\eta(E_0)`$ and $`\pi\rho_\eta(E_0)`$, arity promotion $`k \in \{1,2,3\}`$, and Doctrinal Residuum Table (`A1–A4`). | Unified cross-reference into Movement I–III theorems (verified across `24` modules). |
| **Mvmnt I / Part I** | **Harmonic & Spectral Cut Geometry** *(Conj. 1, §§2–6)* | `409` recorded spectra across $`\mathrm{PSL}(2,\mathbb{F}_q)`$, prime-free $`\mathrm{SL}(2,\mathbb{Z}/m\mathbb{Z})/\{\pm I\}`$, $`\mathrm{Heis}_3`$, and 2D/3D crystal factorials: unfolding-free $`\mathrm{slope}_W = 0.1071 \pm 0.0279`$ (`GUE` $`1/\pi^2 = 0.1013`$), $`d_{\mathrm{growth}} \ge 3`$ threshold, halo-free $`H_{\mathrm{eff}}`$ recovery, $`51/51`$ cut-rank match, Figs. 1–4. | **31 theorems** (`4` modules, `1,061` L): `ArithmeticResolvent`, `SchurScarBound`, `CutRankHolography`, `CommensurateSymmetry` |
| **Mvmnt I / Part II** | **Emergent $`\mathbb{Q}(i)`$ Hydrodynamics** *(Conj. 2, §§7–10)* | Purely rational $`U_\tau`$ up to $`N = 110{,}592`$: $`29.3\times`$ Nakajima–Zwanzig memory collapse, isotropic Fickian diffusion ($`D_\parallel/D_\perp = 1.053`$, `0` entropy drops), $`\Delta\rho=1.0`$ shocks obeying a sharp $`1`$-per-edge Pauli ceiling, $`159.1\times\text{--}297.1\times`$ implosion arrest, $`\mathrm{Heis}_3`$ CC diffusion, Figs. 5–8. | **31 theorems** (`4` modules, `1,340` L): `CayleyUnitary`, `LaxMoriZwanzig`, `CutFluxBound`, `ChiralIsotropy` |
| **Mvmnt I / Part III** | **Deterministic ETH & Kubo Bridge** *(Conj. 3, §§11–13)* | `18`-system dense EVD ladder ($`M_{\mathrm{gc}} \le 5184`$): eigenbasis/Track-A equivalence $`\le 3.62\times 10^{-15}`$, $`R_4 = 2.0032`$, Cooperon ratio $`\Sigma_{\mathrm{ETH}} \approx 1`$ (Chiral) vs. $`\approx 2`$ (Real), 3D $`M^{-1/3}`$ scaling ($`R^2=0.998`$), Poisson–Lorentzian Kubo fits ($`g_{\mathrm{Th}}\in[34.4,92.1]`$), Figs. 9–11. | **17 theorems** (`4` modules, `862` L): `SpectralBridge`, `MazurBound`, `CoarseCellBridge`, `PoissonKuboKernel` |
| **Mvmnt I / Part IV** | **Zero-Scaffolding 2-Hodge Curvature** *(Conj. 4, §§14–16)* | `177` 2-Hodge decompositions: $`<10^{-12}`$ $`U(M_a)`$ gauge invariance, $`\eta=0`$ pole-flooding ($`f_{\mathrm{ex}} \ge 94\%`$) cured by Cauchy PV $`G_{\eta}(0.5)`$ ($`f_{\mathrm{coex}} = 48.93\%`$ at $`\eta=\tfrac{1}{8}`$), $`10.3\times\text{--}61.1\times`$ 3D/2D split, isotropic $`c3_m`$ periods vs. contact polarization, matched-$`S^3`$ transversality, Figs. 12–14. | **38 theorems** (`5` modules, `1,343` L): `CechCurvature`, `UniformCoverDivergence`, `CombinatorialHodge`, `ChiralTriangleFlux`, `PoleMechanism` |
| **Mvmnt II / Part V** | **Prime-Carry Complexes & Pruning** *(`NT-Rounds 1–4`, §§17–19)* | Falsifies 2-prime $\{2,3\}$ localization via synthetic 3D octahedral chord lift ($`R \le 5`$, `GUE`); converges $`W_{\theta,\mathrm{core}}(10)`$ to $+0.68\sigma$ vs. `GUE` at $|\partial R|=650$ ($`N=266{,}808`$) under $`O(r\ln p/\ln X_M)`$ carry thinning; reaches `GUE` on 3D equal-norm Beurling ($B_3$); cures $4\times 4$ $R_{\mathrm{div}}$ leaks and confirms `NT-Round-3B` $`\mathcal{H}_0`$ ($t=-0.53, p=0.60$, $M\le 6144$); proves $27/27$ $t=0$ Katz–Sarnak `GOE/GUE` switch, $\mathcal{H}_0$ hard-progression Schur resilience (`Matched_K128`), and uncovers a $q=5$ Bragg spike ($R_{\mathrm{FG}}=18.63$); Figs. 15–18. | **64 theorems** (`4` modules, `3,791` L under `NTCarry/`): `CarryScrambling` (21), `SyntheticDimension` (11), `ParityObstruction` (17), `DirichletCooperon` (15) |
| **Mvmnt III / Part VI** | **Formal $`\mathcal{E}_{\mathrm{Cut}}`$, Bass–Ihara Lift & Synthesis** *(`NT-Round-5`, §§20–23)* | Certifies finite-matrix spine of $\mathcal{E}_{\mathrm{Cut}}$ (Herglotz cleavage, Haynsworth vertical associativity, Redheffer unitary feedback vs. UHP block compression, Meyer schema & row-sum-zero Beck–Chevalley defect, `cayleyUnitaryZ`), unconditional $\eta\neq 0$ UHP cut-rank holography (`B_Odometer_Torus3` invariant `691/727` across $\eta\ge 0$ with `36` geometric $\ker W^\dagger$ modes; `Referee_1x4` healing $0\to 1$ at $\eta>0$), $O(\varepsilon^2)$ eigenstate-balanced pole collapse (`3.68e-10`), discrete Green–Kubo backscattering ($D_3$ `2.83×–3.57×` vs. $D_2/D_2^{\mathrm{Re}}$ `0.97×–0.98×`) alongside Hann SFF ramps (`0.99–1.03`; cubic-unfolding plateau `1.39–1.62`), and **61.6×** $K_{\mathrm{Ihara,eff}}(2/5)$ suppression of the $q=5$ Bragg spike (`0.2059`, $\max_q R_{\mathrm{FG}} \le 0.9830 < 1.0$, mild bulk IPR shift $\langle\widetilde{I}_2\rangle = 2.45\text{--}2.52$); catalogs 15 countermodels, 5 combinators, 6 functorial models, epistemic boundaries, Figs. 19–20. | **34 theorems** (`3` modules, `2,248` L under `NTCarry/`): `CutEquipment` (15), `EquipmentCorollaries` (10), `BassIhara` (9) |
| **Unified Total** | **Parts I–VI (`v5.0.0`)** | **18 Rust binaries, 45 integration tests (9 suites), 72 deterministic datasets (18 JSON + 54 CSV), 20 vector PDFs, zero PRNGs** | **215 theorems across 24 modules (`10,645` module lines + `35` L root + `275` L `Main.lean`), `0` `sorry`, `0` warnings** |

---

## Explicit Scope & Epistemic Guardrails

To keep the mathematical scope unambiguous (Monograph §22.3):

1. **No Claim on Open Number-Theoretic Conjectures:** This monograph proves `215` finite-$N$ algebraic theorems in Lean 4 and reports pre-registered finite-size deterministic experiments ($N \le 266{,}808$). **We make zero claim to prove the Riemann Hypothesis, the Generalized Riemann Hypothesis, Montgomery's Pair-Correlation Conjecture, or any asymptotic prime-distribution theorem for $\zeta(s)$ or $L(s, \chi)$.** Finite $S$-integer and Eratosthenes complexes mix unit-weight additive carry steps ($+1$) with $\pm i$ multiplicative spokes rather than isolating $\zeta(s)$'s pure $p^{-s}$ Dirichlet polynomial asymptotics as $\pi(X) \to \infty$.
2. **Finite-Size Ceilings:** Full dense EVD / 2-Hodge decompositions cap at $m \le 12$ on $c3_m$ ($M_{\mathrm{gc}} = 3888$), $M \le 6144$ on $F_{\sqrt{2M}}$, and $|\partial R| \le 650$ on boundary Schur matrices (`NT-Round-2`); 4D Dirichlet-exponent MSD saturates by $n=6$ at $M=2048$, leaving discrete Green--Kubo $C_J(m)$ as the sharp dynamical diagnostic on $S$-integer complexes.
3. **Unfolding-Free Rigidity & Rational Regularization Scales:** Unconstrained cubic polynomial unfolding retains non-monotonic curvature on boundary and SFF windows; unfolding-free $W_\theta(k)$ and $[25\%, 75\%]$ halo-free $W_{\theta,\mathrm{core}}(k)$ serve as the primary spectral stiffness measures. Fixed rational parameters are $\tau = E_0 = \tfrac{1}{2}$, Cauchy PV broadening $\eta = \tfrac{1}{8}$, and twisted Bass–Ihara parameter $u_0 = \tfrac{2}{5}$.
4. **Formal Proof Scope:** All `215` Lean 4 theorems verify finite-$N$ algebraic, resolvent, unitary, superoperator, Bloch, ergodic/Mazur, Wiener–Khinchin, gauge, Eckmann 2-Hodge, prime-carry, parity, Dirichlet, equipment-spine, and Bass–Ihara identities strictly within standard axioms `[propext, Classical.choice, Quot.sound]`.

---

## Verification & Reproduction

### Prerequisites
- **Rust toolchain:** `cargo` / `rustc` (zero external BLAS/LAPACK or PRNG crates; pinned via `Cargo.lock`).
- **Lean 4 toolchain:** `elan` / `lake` (automatically selects `leanprover/lean4:v4.33.1` from `lean/lean-toolchain`).
- **Python 3 (for figure regeneration & CSV/JSON checks):** `pip install -r scripts/requirements.txt` (`numpy>=1.24`, `matplotlib>=3.7`).
- **LaTeX (optional, for PDF rebuild):** `pdflatex` with standard TeX Live packages.

### One-Command Cross-Platform Verification Gate (`scripts/verify_all.sh`)

```bash
# 1. Fresh clone (downloads precompiled Mathlib .olean cache if lean/.lake is absent,
#    then verifies 127 SHA256SUMS.txt digests, 45 Rust integration tests with -D warnings,
#    215 Lean 4 theorems via lake exe verify_theorems, and all 72 results/ files):
./scripts/verify_all.sh

# 2. Strictly offline mode (zero network access; uses local Cargo and lean/.lake caches):
./scripts/verify_all.sh --offline

# 3. Full end-to-end recomputation (re-runs all 18 Rust binaries and 6 Python figure scripts,
#    then executes all 4 verification gates):
./scripts/verify_all.sh --full-recompute
```

### Individual Manual Commands

```bash
# Rust integration tests (45 tests across 9 suites, warning-free):
RUSTFLAGS="-D warnings" cargo test --release --locked -- --test-threads=1

# Lean 4 unified build & axiom verification (215 theorems across 24 modules, 0 warnings):
cd lean && lake build && lake exe verify_theorems && cd ..

# Portable vector figure regeneration (works from any working directory):
for s in build_figures.py build_conj2_figures.py build_conj3_figures.py \
         build_conj4_figures.py build_part5_nt_figures.py build_part6_equipment_figures.py; do
  python3 "scripts/$s"
done

# Recompile PDFs (3 passes, 0 errors, 0 warnings, 0 overfull boxes):
for p in 1 2 3; do pdflatex -interaction=nonstopmode monograph_master.tex; done
(cd docs && for p in 1 2 3; do pdflatex -interaction=nonstopmode theory_building_overview.tex; done)
```

---

## Repository Directory Map

```text
.
├── monograph_master.pdf              # 55-page Bookend Hourglass archival monograph (v5.0.0)
├── monograph_master.tex              # Complete LaTeX source (29 tables, 20 figures, 57 references)
├── docs/
│   ├── theory_building_overview.pdf  # 3-page accessible narrative & 5-project map (v5.0.0)
│   ├── theory_building_overview.tex  # Palatino LaTeX source for overview essay
│   ├── theory_building_overview.md   # Markdown version of overview essay
│   ├── the_story_of_the_paper.pdf    # 33-page unabridged 8-day backstory chronicle (with author notes)
│   ├── the_story_of_the_paper.tex    # Palatino LaTeX source for backstory chronicle
│   ├── the_story_of_the_paper.md     # Markdown version of backstory chronicle
│   ├── BACKSTORY_RATIONALE_HOLES.md  # 24-entry completed author rationale & provenance ledger
│   └── audit_trail/                  # NT-Round 1–5 reports, V5_BUILD_MANIFEST.md, v4_monograph/ archive
├── src/
│   ├── lib.rs                        # Unified Cargo library (core + part1..part4 + nt_carry)
│   ├── core/                         # Partition, RFC-4180 IO, stats, groups, crystals, dense linalg
│   ├── part1_spectral/               # Part I spectral, eigenvector, impedance, Dirichlet, scar engines
│   ├── part2_hydro/                  # Part II Weyl, Q(i) Cayley propagator, superop, hydro, shock, Heis_3
│   ├── part3_eth/                    # Part III deterministic ETH and Poisson-Lorentzian Kubo bridge
│   ├── part4_cech_hodge/             # Part IV covers, Eckmann 2-Hodge, Wilson loops, Cauchy PV spectral
│   ├── nt_carry/                     # Parts V–VI U1024 S-integer, parity, Cooperon, equipment & Bass-Ihara
│   ├── main.rs                       # Part I initial PSL ablation binary
│   └── bin/                          # 17 thin sweep binaries (round2..7, conj2..4, nt_conj1_2..nt_round5)
├── tests/                            # 9 portable integration test suites (45 tests total)
├── lean/
│   ├── lean-toolchain                # leanprover/lean4:v4.33.1
│   ├── lakefile.toml                 # Single-target library + verify_theorems executable (v5.0.0)
│   ├── Main.lean                     # #print axioms audit harness across all 215 theorems
│   ├── IncommensurateCut.lean        # Root library aggregator (24 modules)
│   └── IncommensurateCut/            # Part I (4), Conj2 (4), Conj3 (4), Conj4 (5), NTCarry (7)
├── results/                          # 18 JSONs + 54 RFC-4180 CSVs (72 files, bit-deterministic, zero timings)
├── logs/timings/                     # Isolated wall-clock telemetry JSONs (separated from results/)
├── figures/                          # 20 vector PDF figures (fig1..fig20)
├── scripts/
│   ├── verify_all.sh                 # Cross-platform verification gate (Linux & macOS)
│   ├── requirements.txt              # numpy>=1.24, matplotlib>=3.7
│   └── build_*figures.py             # 6 portable, repo-relative matplotlib figure builders
├── SHA256SUMS.txt                    # Cryptographic manifest of 127 release files (LC_ALL=C sorted)
├── CITATION.cff                      # CFF 1.2.0 citation metadata (v5.0.0)
├── .zenodo.json                      # Zenodo archival release metadata (v5.0.0)
├── LICENSE                           # Dual-license summary
├── LICENSE-MIT                       # MIT license (code, scripts, Lean 4 proofs)
└── LICENSE-CC-BY-4.0                 # CC BY 4.0 license (manuscripts, figures, datasets)
```

---

## Licensing

This repository is dual-licensed (see [`LICENSE`](LICENSE)):
- **Software, scripts, and Lean 4 formalizations** (`src/`, `tests/`, `scripts/`, `lean/`): **MIT License** ([`LICENSE-MIT`](LICENSE-MIT)), Copyright (c) 2026 Jim Walters.
- **Manuscripts, figures, documentation, and deterministic datasets** (`monograph_master.*`, `docs/`, `figures/`, `results/`): **Creative Commons Attribution 4.0 International (CC BY 4.0)** ([`LICENSE-CC-BY-4.0`](LICENSE-CC-BY-4.0)).

---

## Citation

```bibtex
@misc{walters2026incommensurate,
  author       = {Walters, Jim},
  title        = {Incommensurate Cuts of Deterministic Chiral Cayley Graphs:
                  {GUE} Universality, $\mathbb{Q}(i)$ Hydrodynamics, {ETH},
                  $2$-Hodge Curvature, Prime-Carry Complexes, and the Traced
                  Cut-Connection Equipment},
  year         = {2026},
  month        = dec,
  version      = {5.0.0},
  note         = {Archival monograph (55 pp.), zero-PRNG Rust suite (18 binaries, 45 tests),
                  72 deterministic datasets, and 215 kernel-checked Lean~4 theorems across 24 modules},
  url          = {https://github.com/tryggth/incommensurate-cut}
}
```
