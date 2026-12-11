# `incommensurate-cut` v5.0.0 Build & Verification Manifest

- **Branch:** `v5-release-prep` (branched from `nt-round5-corollaries`)
- **Date:** December 10, 2026
- **Author:** Jim Walters (`Independent Researcher, Port Townsend, Washington`, zero ORCID keys)
- **Red-Team Audit & Remediation Trail:** `docs/audit_trail/RED_TEAM_AUDIT_V5.md` (`17/17` findings closed in `docs/audit_trail/V5_REMEDIATION_VERIFICATION.md`)

---

## 1. Document Compilation & Typography Verification

| Artifact | Format / Pages | Size (bytes) | Build Warnings / Overfull Boxes | SHA-256 Digest |
| :--- | :--- | ---: | :--- | :--- |
| `monograph_master.pdf` | A4 PDF (`55` pp.) | `1,680,595` | `0` errors, `0` warnings, `0` overfull boxes (3-pass `pdflatex`) | `8ecd240c09f2b74b50efcb7066486d62f325ce6ba26e55c50d99c4abd4af761b` |
| `monograph_master.tex` | LaTeX source (`2,467` L, 29 tables, 20 figs, 57 refs) | `374,532` | `57/57` bibitems uniquely defined & cited (`0` uncited), `0` undefined refs | `6291f192bf96aede622a9e05eba68be8e7099340014a8f48fef2dd8aa10f74f7` |
| `docs/theory_building_overview.pdf` | US Letter PDF (`3` pp.) | `444,847` | `0` errors, `0` warnings, `0` overfull boxes (3-pass `pdflatex`) | `c604895ceccd987c73d1bb0fd61c5b5046c5bcc90d91394269b8e9f18abad6ae` |
| `docs/theory_building_overview.tex` | LaTeX source (`124` L) | `17,396` | Clean Palatino 3-page layout verified via 150 DPI PNG render | `736e9c6043c062d6cac99fb4fa31fe2477cd89f76b7cf1e2e759d83dbf982cfb` |
| `docs/theory_building_overview.md` | Markdown source (`57` L) | `15,234` | Synchronized with `.tex`/`.pdf` (zero ORCID keys) | `4ddc3249a23b9833cf370af2be4e1e223ea8601b1d4160813a4ffc2172da8408` |
| `docs/the_story_of_the_paper.pdf` | A4 PDF (`33` pp.) | `508,006` | `0` errors, `0` warnings, `0` overfull boxes, `0` `/CreationDate` (3-pass `pdflatex`) | `bd0747e746f1b77c6c44ce02ee294463495ad66b6b6f0c2a89e49255981ebc2c` |
| `docs/the_story_of_the_paper.tex` | LaTeX source (`902` L) | `145,337` | Pure ASCII Palatino chronicle with all `24` author rationale notes (`[Q-01]`–`[Q-24]`) | `1a1770f088b720d191e5ea4dddb0a2bf8f65d46133d330c4daf48442e46e62dc` |
| `docs/the_story_of_the_paper.md` | Markdown source (`619` L) | `130,462` | GitHub GFM + MathJax hardened twin (`0` stray braces, `0` custom macros, `0` ORCID) | `eb17dfcd7da1cca7984d778dba05564e061c36b433552099f05d1c08ca3e4cd0` |
| `docs/BACKSTORY_RATIONALE_HOLES.md` | Markdown ledger (`181` L) | `29,780` | Completed `24`-entry author rationale & provenance ledger (`[Q-01]`–`[Q-24]`) | `c09cfaaef6c4cfba99db4502fafde0fd86c35340c355791b513cfe0166fb89c0` |

---

## 2. Vector Figure Inventory (`20` PDFs — Zero `/CreationDate`, Bit-Deterministic)

- **Movement I (Parts I–IV, `figures/fig1`–`fig14`):** All `14` vector PDFs deterministically regenerated with `metadata={"CreationDate": None}` (closing `[CRITICAL] C-02`), yielding `0` `/CreationDate` stamps and `0`-byte diffs across repeated recomputations from `/tmp`.
- **Movement II (Part V, `scripts/build_part5_nt_figures.py`):**
  - `figures/fig15_diophantine_carry_phase_map.pdf` — `3647b0ecc3846edc3cbecaf77e0a0b443b95c58178eac79be45acd3992595f96`
  - `figures/fig16_boundary_convergence_and_carry_thinning.pdf` — `768490152e792d203c052b5a48e2319f6f1ea047cd5aa179fcca413a768a4c9a`
  - `figures/fig17_sieve_parity_and_round3b_decider.pdf` — `8dbb6ced9d873503ee47fbb8a59125bd7883c99dda9a5fe29bcc9c7b4bb3aeda`
  - `figures/fig18_dirichlet_cooperon_and_schur_resilience.pdf` — `06a2f03432c6b80ce36a58efbdd8eb55c19f9a863584acbc7c9efaf477d62f46`
- **Movement III (Part VI, `scripts/build_part6_equipment_figures.py`):**
  - `figures/fig19_pole_cancellation_and_green_kubo_sff.pdf` — `6d3dafa206357609a8ec15152f2776eed7c3ff924f9be9889c321791e49bcbea`
  - `figures/fig20_uhp_cutrank_and_bass_ihara_cure.pdf` — `156f1946639504588894b071da977c684e93970b6918175c401c61a56aa51610`

---

## 3. Repository Component Counts

- **Lean 4 Formalization (`lean/`):** **`215` theorems** across **`24` proof modules** under `lean/IncommensurateCut/` (`10,645` module lines + `35` L `IncommensurateCut.lean` + `275` L `Main.lean`), verified with `0` `sorry`/`admit`/`axiom`/`unsafe`/`implemented_by`, `0` warnings, and standard axioms `[propext, Classical.choice, Quot.sound]` only:
  - Movement I (Parts I–IV): `117` theorems across `17` modules (`4,606` L)
  - Movement II (Part V, `NT-Rounds 1–4`): `64` theorems across `4` modules (`3,791` L: `CarryScrambling.lean` [21], `SyntheticDimension.lean` [11], `ParityObstruction.lean` [17], `DirichletCooperon.lean` [15])
  - Movement III (Part VI, `NT-Round-5` & Equipment Spine): `34` theorems across `3` modules (`2,248` L: `CutEquipment.lean` [15, `952` L], `EquipmentCorollaries.lean` [10, `940` L], `BassIhara.lean` [9, `356` L])
- **Rust Computational Suite (`Cargo.toml` `5.0.0`):** **`18` zero-PRNG binaries** (`src/main.rs` + `17` in `src/bin/`) and **`45` passing integration tests** across **`9` suites** (`nt_carry`: 4, `nt_carry_round2`: 4, `nt_conj3_parity`: 9, `nt_conj6_cooperon`: 7, `nt_round5_corollaries`: 5, `part1_spectral`: 5, `part2_hydro`: 5, `part3_eth`: 3, `part4_cech_hodge`: 3).
- **Deterministic Datasets (`results/`):** **`72` files** (`18` JSON + `54` RFC-4180 CSV, zero timing keys/columns; `43/43` `v4.0.0` files bit-for-bit unchanged against `docs/audit_trail/v4_monograph/SHA256SUMS_v4.0.0.txt`).

---

## 4. Portable Offline Verification Gate (`scripts/verify_all.sh --offline`) & Figure Recompute

Executed from `/tmp` (`cd /tmp && /home/tryggth2009/prob-graph/scripts/verify_all.sh --offline`), logged to `logs/v5_remediation_verify_offline.log` (exit `0`, duration `34s`):

1. **Gate `[1/4]` (`SHA256SUMS.txt`):** `127/127` digests (`LC_ALL=C` sorted: `123` `v5-release-prep` entries bit-unchanged + `4` backstory chronicle/ledger files) verified — **PASS**.
2. **Gate `[2/4]` (`cargo test --release --locked --offline`):** All `45` tests across `9` integration suites passed with `RUSTFLAGS="-D warnings"` (`0` warnings, `0` failures, `0` ignored) — **PASS**.
3. **Gate `[3/4]` (`lean/IncommensurateCut` hygiene + `lake build` + `lake exe verify_theorems`):** `24` modules clean; `Verified all 215 theorems across 24 Lean 4 modules (0 sorry, 0 custom axioms)` — **PASS**.
4. **Gate `[4/4]` (`results/` schema & timing audit):** `18` JSONs + `54` RFC-4180 CSVs (`72` total) validated with zero timing fields — **PASS**.
5. **Figure Recomputation Determinism:** Re-ran all `6` portable figure scripts (`build_*figures.py`) from `/tmp` followed by `sha256sum -c --quiet SHA256SUMS.txt` — `123/123` bit-exact **PASS**.
6. **Immutability & Hygiene:** `git diff nt-round5-corollaries --stat -- src/ tests/ results/` empty; `43/43` `v4.0.0` `results/` SHA-256 hashes verified unchanged; zero ORCID keys across monograph, overview, `README.md`, `CITATION.cff`, and `.zenodo.json`; untracked `media_explainer/` stashed safely outside the repository; zero stray `.aux`/`.log`/`.out`/`.toc`/`.png` build artifacts inside the repository.
