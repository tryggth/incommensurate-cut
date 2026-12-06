# Incommensurate Cuts of Deterministic Chiral Cayley Graphs (`v4.0.0`)

**GUE Universality, $`\mathbb{Q}(i)`$ Hydrodynamics, Deterministic ETH, and Zero-Scaffolding 2-Hodge Curvature**

**Author:** Jim Walters *(Independent Researcher, Port Townsend, Washington)*  
**Artifacts:** 45-page Archival Monograph · 3-page Overview Essay · 12 Zero-PRNG Rust Binaries · 16 Integration Tests · 117 Zero-`sorry` Lean 4 Theorems (17 Modules) · 14 Vector PDF Figures · 43 Bit-Deterministic Datasets (`12` JSON + `31` RFC-4180 CSV)

---

### Quick Links — Read First

- **[Read the Full Technical Monograph (`monograph_master.pdf`, 45 pp.)](monograph_master.pdf)** — Complete four-part mathematical, formal, and empirical monograph (21 tables, 14 vector figures, 46 references).
- **[Read the Accessible Overview & Broader Project Map (`docs/theory_building_overview.pdf`, 3 pp.)](docs/theory_building_overview.pdf)** *(also available in [Markdown](docs/theory_building_overview.md))* — Narrative overview of the program, AI-assisted theory building & clean-room red-teaming workflow, and honest status map of the five-project research constellation.

---

## Executive Summary: A Completed Four-Part Discrete Hodge Triad

Can static Random Matrix Theory (GUE) universality, irreversible isotropic continuum hydrodynamics, microscopic Eigenstate Thermalization (ETH), and non-Abelian gauge curvature with topological harmonic cohomology all emerge from a strictly discrete, deterministic combinatorial network with **zero random numbers, zero irrational edge phases, zero auxiliary SVD/polar scaffolding, and purely rational $`\mathbb{Q}(i)`$ unitary step operators**?

Starting from finite 6-regular Cayley graphs with Gaussian-integer weights $`\{0, 1, \pm i\} \subset \mathbb{Z}[i]`$ partitioned by incommensurate integer cuts, this repository establishes the finite-$`N`$ formal foundations and finite-size empirical evidence closing all three sectors of a discrete Hodge triad:

| Part | Conjecture & Scope | Headline Empirical Evidence (`results/*.json`) | Kernel-Checked Lean 4 (`lean/Main.lean`) |
| :--- | :--- | :--- | :--- |
| **Part I** | **Harmonic & Spectral Cut Geometry** *(Conjecture 1, §§1–6)* | `409` recorded bit-reproducible Hermitian spectra (`265` full EVDs) across $`\mathrm{PSL}(2,\mathbb{F}_q)`$, 100% prime-free $`\mathrm{SL}(2,\mathbb{Z}/m\mathbb{Z})/\{\pm I\}`$ ($`m=16..28`$), nilpotent $`\mathrm{Heis}_3`$, and $`2\times 2`$ 2D vs. 3D crystal factorial. Unfolding-free stiffness $`\mathrm{slope}_W = 0.1071 \pm 0.0279`$ ($`2.32\times`$ below GOE; GUE $`1/\pi^2 = 0.1013`$); $`d_{\mathrm{growth}} \ge 3`$ metallic threshold; halo-free $`H_{\mathrm{eff}}`$ recovery $`\mathrm{slope}_W = 0.1326 \pm 0.0259`$; $`51/51`$ cut-rank match; post-null-filter `deg. frac. = 0.0000`. | **31 theorems** across 4 modules (`1,061` lines): `ArithmeticResolvent`, `SchurScarBound`, `CutRankHolography`, `CommensurateSymmetry` |
| **Part II** | **Emergent $`\mathbb{Q}(i)`$ Hydrodynamics & Pauli Min-Cut Ceiling** *(Conjecture 2, §§7–10)* | Purely rational Cayley unitaries $`U_\tau = (I-i\tau H)(I+i\tau H)^{-1}`$ up to $`N = 98{,}304`$ ($`c3_{32}`$) and $`110{,}592`$ ($`\mathrm{Heis}_3(48)`$). Exact Nakajima–Zwanzig memory collapse ($`29.3\times`$: $`0.0794 \to 0.0027`$); Fickian diffusion ($`\alpha_{10\text{--}40} = 0.993`$, $`R^2 = 0.9995`$, `0` entropy drops, $`1.794\times`$ $`D_{\mathrm{GUE}}/D_{\mathrm{GOE}}`$); second-order isotropic diffusion ($`D_\parallel/D_\perp = 1.053`$ Chiral vs. $`1.209`$ Real); $`\Delta\rho = 1.0`$ Riemann shocks strictly downhill ($`R^2_{\mathrm{ols}} = 0.9983`$, $`R^2_{\mathrm{prop}} = 0.9607`$, `0` uphill reversals, peak Pauli utilization $`0.312 \le 1.0`$); 3D implosion arrest ($`159.1\times`$ matched Chiral, $`8.0\times`$ matched Real, $`297.1\times`$ cross-$`H`$ Real); $`\mathrm{Heis}_3`$ Carnot–Carathéodory horizontal diffusion ($`\alpha_{\mathrm{horiz}} = 0.976\text{--}0.993`$). | **31 theorems** across 4 modules (`1,340` lines): `CayleyUnitary`, `LaxMoriZwanzig`, `CutFluxBound`, `ChiralIsotropy` |
| **Part III** | **Deterministic ETH & Kubo–Poisson–Lorentzian Bridge** *(Conjecture 3, §§11–13)* | `18`-system dense EVD ladder ($`m \le 12`$, $`M_{\mathrm{gc}} \le 5184`$): exact eigenbasis-to-Track A equivalence ($`\max\lvert S_{\mathrm{eig}} - S_{\mathrm{TrackA}}\rvert \le 3.62\times 10^{-15}`$); complex-Gaussian off-diagonal ETH ($`R_4 = 2.0032`$, $`R_1 = 1.2739`$, $`\mathrm{KS}_{\exp} = 0.0009`$ on $`c3_{12}`$ $`O_{\mathbf{q}_{111}}`$) vs. GOE ($`R_4 = 3.0109`$) and Uncut/Borel/2D breakdown; universal Cooperon ratio $`\Sigma_{\mathrm{ETH}} = 0.981/0.965`$ (unbiased $`1.014/0.997`$, Class A $`\to 1`$) vs. $`2.354/2.141`$ (Class AI $`\to 2`$); 3D $`M^{-1/3}`$ diagonal scaling ($`\gamma_{\mathrm{diag}} = 0.371`$, $`R^2 = 0.998`$) vs. flat 2D; Poisson–Lorentzian Kubo spectra ($`R^2_{\mathrm{fit}} = 0.953\text{--}0.988`$, zero-width-parameter Track A $`R^2_{\mathrm{TA}} = 0.946`$) exporting $`g_{\mathrm{Th}} \in [34.4, 92.1]`$. | **17 theorems** across 4 modules (`862` lines): `SpectralBridge`, `MazurBound` (unconditional degenerate-spectrum), `CoarseCellBridge`, `PoissonKuboKernel` |
| **Part IV** | **Zero-Scaffolding Čech–Wilson Curvature & 2-Hodge Cohomology** *(Conjecture 4, §§14–16)* | `30` Round 1 + `147` Round 2 combinatorial 2-Hodge decompositions from bare links $`S_{ba} = V_b^\dagger G V_a`$ and $`\Phi_{abc} = \mathrm{Im}\,\mathrm{Tr}(P_a G P_c G P_b G)`$: $`< 10^{-12}`$ local $`U(546)`$ gauge invariance; exact $`\mathcal{T}`$-symmetric real flatness ($`\lVert\Phi\rVert_2 = 0`$); bare real-axis micro-pole exact-sector flooding ($`f_{\mathrm{exact}}`$ = 94%–99.99%) cured by rational Cauchy PV $`G_\eta(0.5)`$ ($`f_{\mathrm{coexact}}`$ = 48.93%, $`B_{\mathrm{rel}} = 1.140`$, $`84.2\times`$ Uncut on $`c3_{12}`$ at $`\eta = \frac{1}{8}`$); $`10.3\times\text{--}61.1\times`$ 3D vs. 2D split as 2D $`p3_{24}`$ confines 80.5%–90.1% into $`H^2(T^2)`$; isotropic $`(1,1,1)`$ periods on $`c3_m`$ ($`\cos_{111} = 0.9977\text{--}0.9999`$) vs. horizontal contact polarization on $`\mathrm{Heis}_3`$ ($`\mathrm{vh} = 37.6\text{--}121.0`$); matched-$`S^3`$ 4-Subgroup Conjugate-Borel control separating transverse $`S^3`$ covers from single-subgroup $`S^1`$ covers. | **38 theorems** across 5 modules (`1,343` lines): `CechCurvature`, `UniformCoverDivergence`, `CombinatorialHodge` (with Eckmann existence), `ChiralTriangleFlux` ($`\Phi_{012} = -64/121`$), `PoleMechanism` |
| **Unified Total** | **Parts I–IV (`v4.0.0`)** | **12 Rust binaries, 16 integration tests, 43 deterministic data files, 14 vector PDFs, zero PRNGs** | **117 theorems across 17 modules (`4,606` module lines + `26` L root + `163` L `Main.lean`), `0` `sorry`, `0` warnings** |

---

## Explicit Scope & Epistemic Guardrails

To keep the exact mathematical boundaries of this release unambiguous (see Monograph §17.2):

1. **Finite-Size Ceilings (`m <= 12` Dense EVD/Hodge vs. `m <= 64` Matrix-Free Transport):** Full dense eigendecompositions in Parts III–IV are capped at $`m \le 12`$ on $`c3_m`$ ($`M_{\mathrm{gc}} = 3888`$) and $`m \le 24`$ on $`p3_m`$. Part III's 3D diagonal ETH exponent $`\gamma_{\mathrm{diag}} = 0.371`$ spans three lattice sizes ($`m \in \{6, 8, 12\}`$); Part II's unwrapped vertical $`\mathrm{Heis}_3`$ Lévy surge saturates the $`m^2/12`$ torus ceiling after $`n \approx 5`$; and 2D Class A $`f_R = \frac{5}{8}`$ drag ($`\alpha_{80\text{--}240} = 0.84\text{--}0.87`$) witnesses pre-asymptotic logarithmic suppression rather than full exponential localization.
2. **Rational Cauchy PV Broadening Scale & Cover Transversality:** Bare $`G(E_0)`$ at $`\eta = 0`$ is parameter-free, but dense bulk real-axis poles flood $`\mathrm{im}(d_1)`$ ($`f_{\mathrm{exact}} \ge 0.94`$, i.e., ≥ 94%). Curing pole flooding across all families introduces the rational broadening parameter $`\eta \in \mathbb{Q}_{>0}`$ in $`G_\eta(0.5) = H_{E_0}(H_{E_0}^2 + \eta^2 I)^{-1}`$ calibrated to Part III's Thouless scale $`\Gamma_{\mathrm{ETH}}`$. Definite off-spectrum $`E_0 = -6.5`$ remains $`\eta = 0`$ yet suppresses $`f_{\mathrm{exact}}`$ strongly only on triangle-bearing crystals ($`c3_m, p3_m`$), not on girth-5 $`\mathrm{Heis}_3`$ or girth-6–7 $`\mathrm{PSL}(2,\mathbb{F}_q)`$. Moreover, the matched-$`S^3`$ 4-Subgroup Conjugate-Borel control proves that closed-bulk multi-patch coexact curvature tracks global cover transversality ($`\bigcap_j \mathrm{Stab}(R_j) = \{1\}`$) rather than single-patch incommensurability alone.
3. **Second-Order Dispersion Isotropy vs. Full $`\mathrm{SO}(3)`$ Symmetry:** Uncut Chiral $`c3_m`$ carries a uniaxial $`O(t)`$ screw drift along $`(1,1,1)`$, and the composite Weyl cut breaks microscopic $`C_3`$ symmetry; empirical claims establish *second-order acoustic/diffusive dispersion isotropy* ($`D_\parallel/D_\perp \to 1`$), not exact higher-rank rotational symmetry.
4. **Formal Proof Scope & Number Theory Boundary:** All `117` Lean 4 theorems verify finite-$`N`$ algebraic, resolvent, unitary, superoperator, Bloch secular-jet, ergodic/Mazur, Wiener–Khinchin, gauge-invariance, Eckmann 2-Hodge, and Cauchy PV identities strictly within standard axioms `[propext, Classical.choice, Quot.sound]`. Numerical eigenvalues, KS statistics, and Hodge norms use IEEE-754 `f64`. Section 17.3 articulates a concrete falsifiable finite-graph prediction ($`S = \{2,3\}`$ vs. $`S = \{2,3,5\}`$) and makes zero claim to prove any open conjecture in analytic number theory.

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
#    then verifies SHA256SUMS.txt, 16 Rust integration tests with -D warnings,
#    117 Lean 4 theorems via lake exe verify_theorems, and all 43 results/ files):
./scripts/verify_all.sh

# 2. Strictly offline mode (zero network access; uses local Cargo + lean/.lake caches):
./scripts/verify_all.sh --offline

# 3. Full end-to-end recomputation (~75 min on 8 cores: re-runs all 12 Rust binaries
#    and all 4 Python figure scripts, then executes all 4 verification gates):
./scripts/verify_all.sh --full-recompute
```

### Individual Manual Commands

```bash
# Rust integration tests (16 tests across 4 suites, warning-free):
RUSTFLAGS="-D warnings" cargo test --release --locked -- --test-threads=1

# Lean 4 unified build & axiom verification (117 theorems across 17 modules, 0 warnings):
cd lean && lake build && lake exe verify_theorems && cd ..

# Portable vector figure regeneration (works from any working directory):
for s in build_figures.py build_conj2_figures.py build_conj3_figures.py build_conj4_figures.py; do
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
├── monograph_master.pdf              # 45-page archival technical monograph (v4.0.0)
├── monograph_master.tex              # Complete LaTeX source (21 tables, 46 references)
├── docs/
│   ├── theory_building_overview.pdf  # 3-page accessible narrative & 5-project map
│   ├── theory_building_overview.tex  # Palatino LaTeX source for overview essay
│   ├── theory_building_overview.md   # LinkedIn-ready Markdown version of overview essay
│   └── audit_trail/                  # Open review packets, RED_TEAM_AUDIT_V4.md, Stage A/B ledgers, v1 archive
├── src/
│   ├── lib.rs                        # Unified Cargo library (core + part1..part4 modules)
│   ├── core/                         # Partition, RFC-4180 IO, stats, groups, crystals, dense linalg
│   ├── part1_spectral/               # Part I spectral, eigenvector, impedance, Dirichlet, scar engines
│   ├── part2_hydro/                  # Part II Weyl, Q(i) Cayley propagator, superop, hydro, shock, Heis_3
│   ├── part3_eth/                    # Part III deterministic ETH and Poisson-Lorentzian Kubo bridge
│   ├── part4_cech_hodge/             # Part IV covers, Eckmann 2-Hodge, Wilson loops, Cauchy PV spectral
│   ├── main.rs                       # Part I initial PSL ablation binary
│   └── bin/                          # 11 thin sweep binaries (round2..7, conj2..4)
├── tests/                            # 4 portable integration test suites (16 tests total)
├── lean/
│   ├── lean-toolchain                # leanprover/lean4:v4.33.1
│   ├── lakefile.toml                 # Single-target library + verify_theorems executable
│   ├── Main.lean                     # #print axioms audit harness across all 117 theorems
│   ├── IncommensurateCut.lean        # Root library aggregator (17 modules)
│   └── IncommensurateCut/            # Part I (4), Conjecture2/ (4), Conjecture3/ (4), Conjecture4/ (5)
├── results/                          # 12 JSONs + 31 RFC-4180 CSVs (bit-deterministic, zero timings)
├── logs/timings/                     # Isolated wall-clock telemetry JSONs (separated from results/)
├── figures/                          # 14 vector PDF figures (fig1..fig14)
├── scripts/
│   ├── verify_all.sh                 # Cross-platform verification gate (Linux & macOS)
│   ├── requirements.txt              # numpy>=1.24, matplotlib>=3.7
│   └── build_*figures.py             # 4 portable, repo-relative matplotlib figure builders
├── SHA256SUMS.txt                    # Cryptographic manifest of monograph, overview, figures, results, Lean
├── CITATION.cff                      # CFF 1.2.0 citation metadata
├── .zenodo.json                      # Zenodo archival release metadata (v4.0.0)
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
                  and $2$-Hodge Curvature},
  year         = {2026},
  month        = dec,
  version      = {4.0.0},
  note         = {Archival monograph (45 pp.), zero-PRNG Rust suite (12 binaries, 16 tests),
                  and 117 kernel-checked Lean~4 theorems across 17 modules},
  url          = {https://github.com/tryggth/incommensurate-cut}
}
```
