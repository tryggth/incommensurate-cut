# Clean-Room Hostile Red-Team Audit of `incommensurate-cut` (`v5.0.0`)

**Repository:** `/home/tryggth2009/prob-graph`  
**Branch / Commit Audited:** `v5-release-prep` (`4545444` + uncommitted `v5.0.0` release working tree)  
**Audit Posture:** Strictly read-only adversarial verification across Lean 4 ASTs (`23` modules, `200` theorems), frozen Rust datasets (`72` files in `results/`), vector PDF figures (`figures/fig15..20_*.pdf` rasterized at 150 DPI), mathematical & cross-domain derivations (`monograph_master.tex`, `docs/theory_building_overview.{md,tex}`), and release-verification gates (`scripts/verify_all.sh`, `SHA256SUMS.txt`, `README.md`, `CITATION.cff`, `.zenodo.json`, `Cargo.toml`).  
**Working-Tree Integrity:** Zero tracked or existing untracked files were modified during this audit (`git diff | sha256sum` invariant at `641d14939ce2f7316b9ac1cb85a77b4ac373bd9512cfd2cfe4fd29f807c80112`; `sha256sum -c SHA256SUMS.txt` passes `122/122`).

> **HEADLINE VERDICT:** **`RELEASE GATE VERDICT: BLOCK (WITH PUNCH LIST)`**  
> **Finding Totals:** **`3 [CRITICAL]` · `8 [MAJOR]` · `6 [MINOR]`**

---

## Executive Scorecard Across the Five Mandatory Audit Fronts

| Audit Front | Scope Audited | Critical | Major | Minor | Status |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Front 1: Mechanical Oracle** | All `23` Lean 4 modules (`200` thms; line-by-line AST check of all `83` `NTCarry/*.lean` thms) vs. `monograph_master.tex`, `README.md`, `docs/theory_building_overview.*` | **1** (`C-01`) | **2** (`M-01`, `M-02`) | 0 | **BLOCK** |
| **Front 2: Numbers & Caveats** | Automated Python audit of §1, §§17–23, Tables 22–29, `README.md`, `.zenodo.json`, overview vs. `results/nt_*.{json,csv}` | 0 | **2** (`M-05`, `M-06`) | **2** (`m-02`, `m-03`) | **FAIL (Major)** |
| **Front 3: Figures & Scripts** | Line-by-line audit of `build_part5_nt_figures.py`, `build_part6_equipment_figures.py` + `build_*figures.py` + 150 DPI visual inspection of Figs. 15–20 | *(shared `C-02`)* | **1** (`M-07`) | **1** (`m-04`) | **FAIL (Major)** |
| **Front 4: Equipment, Models & Bib** | §1.2, Movement I signposts, §20, §22 (15 countermodels, 6 functorial models), notation collisions, 55-entry bibliography | **1** (`C-03`) | **2** (`M-03`, `M-04`) | **2** (`m-01`, `m-05`) | **BLOCK** |
| **Front 5: Overview & Release Gate** | `docs/theory_building_overview.{md,tex}` (5-project map), `scripts/verify_all.sh` (`--offline`, `--full-recompute`), `SHA256SUMS.txt`, `Cargo.*`, `CITATION.cff`, `.zenodo.json`, git hygiene | **1** (`C-02`) | **1** (`M-08`) | **1** (`m-06`) | **BLOCK** |
| **Total Unique Findings** | **All 5 Fronts Combined** | **3** | **8** | **6** | **BLOCK** |

**What Passed Cleanly Under Hostile Audit:**
- **Lean 4 Core Hygiene & Manifest Counts:** All `23` modules (`9,693` module lines + `34` L `IncommensurateCut.lean` + `258` L `Main.lean`), `200` unique `#print axioms` declarations (`117` Movement I + `64` Movement II + `19` Movement III), zero `sorry`/`admit`/`axiom`/`unsafe`/`implemented_by`, standard axioms `{propext, Classical.choice, Quot.sound}` only. Every module filename, line count, and theorem identifier in Tables 22, 25, 26, 29 and `README.md` matches disk `100%`.
- **`v4.0.0` Immutability:** All `43/43` `results/` entries in `docs/audit_trail/v4_monograph/SHA256SUMS_v4.0.0.txt` match `SHA256SUMS.txt` bit-for-bit; all `72/72` `results/` files (`18` JSON + `54` RFC-4180 CSV) contain zero timing keys.
- **Figure Data Provenance:** `scripts/build_part5_nt_figures.py` and `scripts/build_part6_equipment_figures.py` read 100% of empirical data arrays from `results/*.{json,csv}` with zero inline matrix solves.
- **Bibliography, Metadata & Companion Overview:** `55/55` `\bibitem` entries are uniquely defined and cited (`0` uncited, `0` undefined `\cite`), `0` `orcid` keys exist anywhere, `Cargo.toml` is `5.0.0` with zero PRNG dependencies, and `docs/theory_building_overview.{md,tex}` preserves all five projects in the author's constellation including the explicit *Conjecture* v1 unreviewed caveat and exact Google Drive URL (`https://drive.google.com/drive/folders/1U4Us956k0USYcmOgM-GW09tsSQjrYS43?usp=sharing`).

---

## `[CRITICAL]` Findings (Release Blockers)

### `[CRITICAL] C-01` — Transposed Twisted Hashimoto Matrix Formula in Theorem 20.1 Contradicts Both `BassIhara.lean` and Equation on Line 2182
- **Audit Fronts:** Front 1 (Mechanical Oracle) & Front 4 (Equipment Algebra)
- **Locations:** `monograph_master.tex:2180–2182` vs. `lean/IncommensurateCut/NTCarry/BassIhara.lean:35–55, 117–161`
- **Finding:**  
  Theorem 20.1 (`monograph_master.tex:2180`) asserts:
  > *"Within `BassIhara.lean` (9 theorems): ... source matrix $S \in \mathbb{C}^{V \times D}$, twisted target matrix $T_\omega$, dart-reversal involution $J_\omega$, and twisted Hashimoto matrix $B_\omega := T_\omega^\dagger S - J_\omega$ (vanishing backtracking)."*

  In `lean/IncommensurateCut/NTCarry/BassIhara.lean`:
  - `sourceMat s : Matrix V D ℂ` has entries $S_{v,d} = \mathbf{1}_{s(d) = v}$ (`L34–37`).
  - `twistedTargetMat t ω : Matrix V D ℂ` has entries $(T_\omega)_{v,d} = \omega(d)\mathbf{1}_{t(d) = v}$ (`L39–43`).
  - `target_mul_source_conj_eq_adj` proves $T_\omega S^\dagger = H_\omega$ (`L103–115`).
  - `hashimoto_add_dartInv_eq` proves $B_\omega + J_\omega = S^\dagger T_\omega$ (`L128`), i.e.:
    $$B_\omega \;=\; S^\dagger T_\omega - J_\omega \;\neq\; T_\omega^\dagger S - J_\omega.$$
- **Mathematical Consequence:**  
  Because $(T_\omega^\dagger S)_{d_1 d_2} = \omega(d_1)^* \mathbf{1}_{t(d_1) = s(d_2)} = (S^\dagger T_\omega)^\dagger_{d_1 d_2}$ reverses dart concatenation orientation and $S^\dagger T_\omega$ is non-Hermitian, substituting $B_\omega := T_\omega^\dagger S - J_\omega$ directly invalidates the $O(u)$ linear term of Bass's factorization printed two lines later (`monograph_master.tex:2182`):
  $$(1 - u B_\omega)(1 - u J_\omega) = I - u(B_\omega + J_\omega) + u^2 B_\omega J_\omega = (1 - u^2) I - u S^\dagger(T_\omega - u S),$$
  which algebraically forces $B_\omega + J_\omega = S^\dagger T_\omega$. As printed, Theorem 20.1 is internally self-contradictory and misstates the Lean 4 definition it claims to transcribe.
- **Required Fix:** Replace `B_\omega := T_\omega^\dagger S - J_\omega` with `B_\omega := S^\dagger T_\omega - J_\omega` on `monograph_master.tex:2180` (and align the dart-involution hypotheses per `M-02`).

---

### `[CRITICAL] C-02` — `./scripts/verify_all.sh --full-recompute` Deterministically Fails Gate `[1/4]` Due to Wall-Clock `/CreationDate` Timestamps in Figures 1–14
- **Audit Fronts:** Front 5 (Release Pipeline) & Front 3 (Figure Scripts)
- **Locations:** `scripts/verify_all.sh:52–83`, `SHA256SUMS.txt:4–23`, `scripts/build_figures.py:204,316,440,636`, `scripts/build_conj2_figures.py:191,316,430,519`, `scripts/build_conj3_figures.py:196,323,458`, `scripts/build_conj4_figures.py:263,412,579`, `README.md:68`, `monograph_master.tex:2381`
- **Finding:**  
  `SHA256SUMS.txt` pins exact SHA-256 digests for all `20` figure PDFs (`figures/fig1_hyperuniform_rigidity.pdf` through `figures/fig20_uhp_cutrank_and_bass_ihara_cure.pdf`). When a referee executes the documented end-to-end verification command `./scripts/verify_all.sh --full-recompute`:
  1. Step `[0/4]` (`verify_all.sh:69–73`) re-runs all six Python figure scripts, overwriting `figures/fig1..20_*.pdf`.
  2. Step `[1/4]` (`verify_all.sh:78–82`) immediately executes `sha256sum -c --quiet SHA256SUMS.txt`.
  3. While the two new `v5.0.0` scripts (`build_part5_nt_figures.py:91`, `build_part6_equipment_figures.py:77`) strip timestamps via `fig.savefig(..., metadata={"CreationDate": None})`, all four Movement I scripts (`build_figures.py`, `build_conj2_figures.py`, `build_conj3_figures.py`, `build_conj4_figures.py`) invoke bare `fig.savefig(out)`. Direct binary inspection confirms:
     - `b"/CreationDate" in figures/fig1_hyperuniform_rigidity.pdf == True`
     - `b"/CreationDate" in figures/fig15_diophantine_carry_phase_map.pdf == False`
- **Operational Consequence:**  
  Every invocation of `./scripts/verify_all.sh --full-recompute` writes a fresh wall-clock `/CreationDate` into `figures/fig1..14_*.pdf` and **deterministically crashes Gate `[1/4]`**—even on the exact same machine seconds after hashing. Worse, across independent reviewer machines with different Matplotlib/FreeType/font versions, rendered PDF binary bytes (Matplotlib Type-42 font subsetting tags and `pdflatex` metadata) are inherently non-bit-identical across environments even with `CreationDate: None`, unlike the bit-deterministic Rust `results/*.{json,csv}` and `.lean` files.
- **Required Fix:**  
  1. In `--full-recompute` mode of `scripts/verify_all.sh`, restrict post-recomputation bit-for-bit SHA-256 verification to the strictly deterministic artifacts (`results/*.{json,csv}` and `lean/**/*.lean`, plus `docs/` and `monograph_master.tex`) while verifying that all `20` regenerated `figures/fig*.pdf` exist and are non-empty valid PDFs (keeping full 122-file `SHA256SUMS.txt` verification in default / `--offline` archival mode); **or** if Movement I scripts are permitted to be updated in a release-prep commit, add `metadata={"CreationDate": None}` (and note Matplotlib version pinning for binary PDF hash equality) while still decoupling `--full-recompute` Gate `[1/4]` from cross-platform Matplotlib PDF byte hashes.

---

### `[CRITICAL] C-03` — Off-by-Two Parameter Error $z = i/(2\tau)$ (Internally Self-Contradictory) and False Feedback-Trace Attribution for Part II's Cayley Unitary
- **Audit Front:** Front 4 (Equipment Algebra & Movement I Signposts)
- **Locations:** `monograph_master.tex:202, 210, 941, 953, 971`
- **Finding:**  
  Section 1.2 (`monograph_master.tex:202`, Eq. 3) defines the master rational Cayley unitary at $z = E_0 + i\eta$ ($\Delta := H - E_0 I$) as:
  $$U_z \;:=\; (\eta I - i\Delta)(\eta I + i\Delta)^{-1}.$$
  Part II (`monograph_master.tex:953`, Eq. 19) defines the rational hydrodynamic step operator at $\tau = \tfrac{1}{2}$ as:
  $$U_\tau \;:=\; (I - i\tau H)(I + i\tau H)^{-1}.$$
  Setting $E_0 = 0$ ($\Delta = H$) and dividing numerator and denominator of $U_z$ by $\eta$ gives $(I - i\eta^{-1} H)(I + i\eta^{-1} H)^{-1}$, which matches $U_\tau$ if and only if $\eta = 1/\tau$, i.e. **$z = i/\tau$** (so $\tau = \tfrac{1}{2} \implies \eta = 2,\; z = 2i$).
  - `monograph_master.tex:210` writes: *"Rational feedback trace $U_\tau^n$ ($U_\tau = U_{i/(2\tau)}$ at $E_0 = 0$)"* — **wrong by a factor of $2$** (at $\tau = \tfrac{1}{2}$, $z = i/(2\tau) = i \implies \eta = 1$, giving $(I - iH)(I + iH)^{-1}$ instead of $(I - \tfrac{i}{2}H)(I + \tfrac{i}{2}H)^{-1}$).
  - `monograph_master.tex:941` (Part II Equipment Signpost) writes: *"Part II instantiates the rational master unitary (3) at $z = i/(2\tau)$ ($E_0 = 0, \eta = 2$) under the Joyal--Street--Verity unitary feedback trace..."* — **internally self-contradictory in the same parenthetical** ($\tau = \tfrac{1}{2}$ gives $i/(2\tau) = i$, i.e., $\eta = 1$, contradicting $\eta = 2$!).
  - Furthermore, both `L210` and `L941` describe Part II's propagator $U_\tau^n$ as a *"feedback trace"* / *"under the Joyal--Street--Verity unitary feedback trace"*, whereas Part II (`Conjecture 2.1`, `L953, 971`, `Theorem 8.2`) evolves under the bare Dirichlet-cut unitary $U_\tau(H_{RR}^{\mathrm{gc}})$ on the giant component $R_{\mathrm{gc}}$ projected via Nakajima–Zwanzig coarse-grained cells $A_n = \Pi_\ell \mathcal{U}^n \Pi_\ell$, with **zero** exterior Schur or Redheffer/JSV feedback trace.
- **Required Fix:** Correct $z = i/(2\tau)$ to $z = i/\tau$ at both `L210` and `L941` (matching $E_0 = 0, \eta = 1/\tau = 2$ at $\tau = \tfrac{1}{2}$), and accurately describe Part II's dynamics as closed-cut Cayley propagation $U_{i/\tau}(H_{RR}^{\mathrm{gc}})^n$ under Nakajima–Zwanzig cell projection $\Pi_\ell$ rather than JSV exterior feedback trace.

---

## `[MAJOR]` Findings

### `[MAJOR] M-01` — Undefined Scattering Phase Matrix $\varphi_z$ & Categorical Formalization Overclaims Attributed to Lean 4
- **Audit Front:** Front 1 (Mechanical Oracle)
- **Locations:** `monograph_master.tex:141, 205`, `docs/theory_building_overview.md:41`, `docs/theory_building_overview.tex:98`, `README.md:31`
- **Finding:**  
  1. `monograph_master.tex:205` states that the skew and symmetric parts of $U_z$ simultaneously return $G_\eta(E_0)$, $\pi\rho_\eta(E_0)$, *"and the upper-half-plane scattering phase matrix $\varphi_z$ (proved formally in `EquipmentCorollaries.lean`, Section 20)"*. In reality, `EquipmentCorollaries.lean` contains four theorems on `cayleyUnitaryZ` (`eq_mul_inv`, `unitary`, `skew_eq_pvResolvent`, `sym_eq_cauchyKernel`), defines **no** $\varphi_z$ or scattering phase matrix, and the symbol $\varphi_z$ never appears anywhere else in `monograph_master.tex`.
  2. `monograph_master.tex:141` (*"19 Lean 4 Theorems: We formalize $\mathsf{Conn}^1_{\mu_4} \to \mathsf{Herg}_{\mathbb{Q}(i)}$, Joyal–Street–Verity feedback-trace duality, the Cooperon Beck–Chevalley defect..."*), `docs/theory_building_overview.md:41` (*"We proved Cayley unitary equivalence (`cayleyUnitaryZ`), Joyal–Street–Verity feedback-trace complementarity vs. Beck–Chevalley Cooperon defects..."*), `docs/theory_building_overview.tex:98`, and `README.md:31` (*"Certifies `cayleyUnitaryZ`, JSV feedback trace vs. Beck–Chevalley defects..."*) blur analytical prose category theory with Lean 4 kernel proofs. Across `EquipmentCorollaries.lean` (`10` theorems) and `BassIhara.lean` (`9` theorems), Lean 4 formalizes **zero** categories, fibrations, proarrow equipments, Haynsworth vertical associativity, Joyal–Street–Verity traced monoidal structures, or Beck–Chevalley naturality squares $\Xi_R$. All `19` Lean theorems are concrete finite-dimensional matrix/rank/determinant corollaries.
- **Required Fix:** Delete the undefined $\varphi_z$ claim on `L205`, and clearly partition prose across `monograph_master.tex:141, 205`, `README.md:31`, and `docs/theory_building_overview.{md,tex}` into (a) the analytical categorical organizing framework ($\mathcal{E}_{\mathrm{Cut}}$, JSV feedback trace, Beck–Chevalley defect) vs. (b) the 19 Lean-verified finite-matrix algebraic corollaries in `EquipmentCorollaries.lean` and `BassIhara.lean`.

---

### `[MAJOR] M-02` — Unformalized Claims, Omitted Hypotheses, and False Clause Inside Theorems 17.1 & 20.1
- **Audit Front:** Front 1 (Mechanical Oracle)
- **Locations:** `monograph_master.tex:1964–1971, 2180–2186` vs. `CarryScrambling.lean`, `SyntheticDimension.lean`, `BassIhara.lean`
- **Finding:**  
  1. **Theorem 17.1 (`monograph_master.tex:1965–1971`)** opens *"Within `CarryScrambling.lean` (21 theorems) and `SyntheticDimension.lean` (11 theorems):"* yet embeds four discrepancies against the actual Lean ASTs:
     - **False mathematical clause (`L1968`):** Claims valuation conjugation *"strips every phase to real $+1$, forcing every Schur complement and Cauchy PV Čech–Wilson flux to vanish identically."* Conjugating by $D$ renders `schurSelfEnergy` and `schurHeff` **real symmetric** (`multGauge_schurSelfEnergy_isReal`, `multGauge_schurHeff_isReal`), **not** zero! Only the *Čech–Wilson flux* of those real-$E_0$ Schur reductions vanishes (`multGauge_schurSelfEnergy_cechFlux_eq_zero`, `multGauge_schurHeff_cechFlux_eq_zero`, `CarryScrambling.lean:321–351`), and `CarryScrambling.lean` does not prove a `pvResolvent` version of this theorem.
     - **Unproved closed-form octahedral polynomial (`L1969`):** Attributes the cubic formula $(4R^3 + 6R^2 + 8R + 3)/3$ to `diophantine_chord_octahedral_inj`. In `SyntheticDimension.lean:288–335`, `diophantine_chord_octahedral_inj` and `card_diophantine_chord_ball` prove `((l1Ball3 R).image (chordMap a b)).card = (l1Ball3 R).card`; unlike `card_hexBall` (`L219`, which proves `1 + 3 * R * (R + 1)`), the closed-form cubic polynomial $(4R^3 + 6R^2 + 8R + 3)/3$ is never proved in Lean.
     - **Unproved asymptotic density law (`L1970`):** Includes *"scaling defect density asymptotically as $\rho_{\mathrm{comm}}(p) \sim r\ln p / \ln X_M$"* inside Theorem 17.1(4), whereas `carryDefect_inj_dropPrime` (`SyntheticDimension.lean:618–633`) proves only the finite cardinality bound `(bulkCarryDefects S p x).card ≤ ((Finset.Icc 1 (p * x (Fin.last M))).filter (fun y => isSmooth S y ∧ ¬ (p ∣ y))).card`.
     - **Omitted finite bounding-box hypothesis (`L1967`):** States `card_multBoundary_eq_card_dropMax` on unbounded $\mathbb{N}^{r+1} \leftrightarrow \mathbb{N}^r$, omitting the finite box `Finset.Iic B` with `∀ j, X < p j ^ B` required in `CarryScrambling.lean:142–150`.
  2. **Theorem 20.1 (`monograph_master.tex:2180–2186`)** omits two explicit Lean hypotheses:
     - `L2182` states Eq. (51) holds *"for all $u \in \mathbb{C}$"*, whereas `twisted_bass_ihara_det` (`BassIhara.lean:185`) requires `(hu : 1 - u ^ 2 ≠ 0)` (extending to $u = \pm 1$ holds analytically by polynomial continuity, outside the Lean proof).
     - `L2180` omits the dart-involution axioms $\iota(\iota(d)) = d$ (`hι_inv`) and $s(\iota(d)) = t(d)$ (`hι_st`) required by `bass_factorization` (`BassIhara.lean:148–149`) and `twisted_bass_ihara_det` (`L181–182`).
     - *(Verified pass: `monograph_master.tex:2184` properly retains $\det(I - u J_\omega)$ on the LHS matching `BassIhara.lean:187`, without falsely claiming Lean evaluated $\det(I - u J_\omega) = (1 - u^2)^{|D|/2}$.)*
- **Required Fix:** Rewrite `L1968` to state that conjugated real-$E_0$ Schur complements become real symmetric and consequently have zero Čech–Wilson flux; move the cubic polynomial $(4R^3+6R^2+8R+3)/3$ and the asymptotic law $r\ln p/\ln X_M$ into remarks outside the Lean-attributed theorem list; restore the bounding-box hypothesis `B`, the involution axioms $\iota^2 = \mathrm{id}, s\circ\iota = t$, and the Lean side condition $1 - u^2 \neq 0$ (noting polynomial continuation to $u = \pm 1$).

---

### `[MAJOR] M-03` — Conflation of Lossless Redheffer Unitary Feedback $\mathrm{Tr}^{E,\mathrm{unit}}(U_z)$ with Dissipative UHP Schur Self-Energy $\Sigma_{\mathrm{uhp}}(z)$ and Meyer's $\mathrm{Tr}^{E,\mathrm{stoch}}$
- **Audit Front:** Front 4 (Equipment Algebra)
- **Location:** `monograph_master.tex:2169` (§20.1 item 2)
- **Finding:**  
  Section 20.1(2) (`monograph_master.tex:2169`) introduces the upper-half-plane Schur self-energy $\Sigma_{\mathrm{uhp}}(z) = W (\Delta_{EE} - i\eta I_E)^{-1} W^\dagger$ (which is strictly dissipative for $\eta > 0$ and unconditionally nonsingular for $\eta \neq 0$) and then asserts in the next sentence:
  > *"In the traced symmetric monoidal category [JSV96] of unitary scattering spaces, Schur complementation equals the Redheffer star / Joyal--Street--Verity feedback trace $\mathrm{Tr}^{E,\mathrm{unit}}(U_z)$---isomorphic under $\mathrm{Spec}(H) \leftrightarrow \mathbb{R}_{+}$ to C. D. Meyer's stochastic complement $\mathrm{Tr}^{E,\mathrm{stoch}}$ [Meyer89]."*

  Two distinct mathematical errors occur here:
  1. **Lossless Real-Axis Schur vs. Dissipative UHP Schur:** Direct block algebra (confirmed numerically to $\| \mathrm{Tr}^{E,\mathrm{unit}}(U_z) - C_\eta(\Delta_{\mathrm{eff}}(E_0)) \|_F = 6.95\times 10^{-16}$ vs. $\| \mathrm{Tr}^{E,\mathrm{unit}}(U_z) - C_\eta(\Delta_{RR} - \Sigma_{\mathrm{uhp}}(z)) \|_F = 0.209$) shows that applying the unitary Redheffer feedback trace $\mathrm{Tr}^{E,\mathrm{unit}}(U_z) := U_{RR} + U_{RE}(I_E - U_{EE})^{-1} U_{ER}$ to $U_z = (\eta I - i\Delta)(\eta I + i\Delta)^{-1}$ yields the $\eta$-Cayley transform of the **real-axis** Hermitian Schur complement $\Delta_{\mathrm{eff}}(E_0) = \Delta_{RR} - W \Delta_{EE}^{-1} W^\dagger$ (with **no** $-i\eta I_E$ in the exterior inverse!). In particular, $I_E - U_{EE}$ becomes **singular** whenever $0 \in \spec(\Delta_{EE})$, even when $\eta > 0$! Conversely, the UHP Schur complement $\Delta_{RR} - \Sigma_{\mathrm{uhp}}(z)$ produces a strictly contractive (non-unitary) sub-scattering matrix obtained by absorbing the exterior channel ($U_{RR}$ or open-port Redheffer coupling to a dissipative load, *not* closed lossless feedback $I_E - U_{EE}$).
  2. **Ill-Typed "Isomorphism" $\mathrm{Spec}(H) \leftrightarrow \mathbb{R}_+$ with Meyer's $\mathrm{Tr}^{E,\mathrm{stoch}}$:** Unitary scattering matrices $U_z$ (spectrum on $S^1$, complex phases) and entrywise-nonnegative row-stochastic matrices $P$ (spectrum in $|z| \le 1$) are not isomorphic under a spectral map $\mathrm{Spec}(H) \leftrightarrow \mathbb{R}_+$. Rather, both are distinct traced monoidal categories realizing the same formal feedback expression $X_{RR} + X_{RE}(I_E - X_{EE})^{-1} X_{ER}$.
- **Required Fix:** Explicitly separate (i) lossless unitary Redheffer feedback $\mathrm{Tr}^{E,\mathrm{unit}}(U_z) = C_\eta(\Delta_{\mathrm{eff}}(E_0))$ (valid when $0 \notin \spec(\Delta_{EE})$) from (ii) dissipative UHP Schur subordination $\Delta_{RR} - \Sigma_{\mathrm{uhp}}(z)$ (valid unconditionally for all $\eta \neq 0$), and rephrase the Meyer comparison as a shared traced-monoidal feedback schema rather than an isomorphism under $\mathrm{Spec}(H) \leftrightarrow \mathbb{R}_+$.

---

### `[MAJOR] M-04` — Two Cross-Domain Mathematical Errors in §22.2 Functorial Models 4 & 5
- **Audit Front:** Front 4 (Cross-Domain Functorial Models)
- **Locations:** `monograph_master.tex:2315–2316`
- **Finding:**  
  1. **Model 4 (`L2315`, *Kasteleyn Dimers and Cluster Urban Renewal*):** Claims *"On planar duals, $\mu_4$ orientations act as discrete Kasteleyn signatures ensuring Pfaffian sign cancellation, while local Schur elimination along star-triangle motifs is algebraically equivalent to dimer urban-renewal / cluster-algebra mutation."*
     - **Incorrect Motif:** Star-triangle ($Y$-$\Delta$) Schur elimination is the electrical resistor / Ising reduction of a degree-$3$ vertex. Dimer **urban renewal** (Propp; Goncharov–Kenyon) is local bipartite Schur complementation on an internal **4-cycle (spider quadrangle)**, which produces the quadratic Plücker / cluster-$X$ mutation—*not* a star-triangle motif.
     - **Skew-Symmetric vs. Hermitian Sign Structure:** Kasteleyn Pfaffian matrices on general planar graphs are skew-symmetric ($K^{\mathsf{T}} = -K$), whereas $\omega(\iota d) = \omega(d)^*$ defines a Hermitian matrix ($H^\dagger = H$); $\mu_4$ Kasteleyn weights (Kenyon) align with Hermitian gauge connections specifically via bipartite splitting (where $K$ sits in the off-diagonal block).
  2. **Model 5 (`L2316`, *Voiculescu Operator-Valued Free Subordination*):** Claims *"Upper-half-plane boundary self-energy $\Sigma_{\mathrm{uhp}}(z)$ coincides with the operator-valued $R$-transform subordination function $\omega_{\mathrm{free}}(z)$ over the diagonal cover subalgebra $\mathcal{B} = \mathrm{span}\{P_a\}$."*
     - **Missing $z I_R$ Term:** In operator-valued free probability, $G_{\mathcal{B}}(z) = (z I_R - H_{RR} - \Sigma_{\mathrm{uhp}}(z))^{-1} = G_{H_{RR}}(\omega_{\mathrm{free}}(z))$, so the subordination function is **$\omega_{\mathrm{free}}(z) = z I_R - \Sigma_{\mathrm{uhp}}(z)$**, while $\Sigma_{\mathrm{uhp}}(z)$ is the operator-valued self-energy ($R$-transform shift), not $\omega_{\mathrm{free}}(z)$ itself.
- **Required Fix:** Correct Model 4 from *"star-triangle motifs"* to *"bipartite 4-cycle (spider quadrangle) motifs"* (clarifying the bipartite skew-symmetric/Hermitian correspondence and adding canonical Kasteleyn/Kenyon citations), and correct Model 5 to $\omega_{\mathrm{free}}(z) = z I_R - \Sigma_{\mathrm{uhp}}(z)$ identifying $\Sigma_{\mathrm{uhp}}(z)$ as the operator-valued self-energy.

---

### `[MAJOR] M-05` — Suppressed `Track 5B` Connected Hann SFF Plateau Overshoot (`1.39–1.62`) and Omitted `D2` vs. `D2_Real` Green–Kubo Parity
- **Audit Front:** Front 2 (Number-by-Number & Caveat Audit)
- **Locations:** `monograph_master.tex:2218, 2235–2239, 2327`, `README.md:31`, `docs/theory_building_overview.md:41`, `docs/theory_building_overview.tex:98` vs. `results/nt_round5_track5b_kubo_sff.csv` & `results/nt_round5_corollaries_metrics.json`
- **Finding:**  
  1. **Suppressed SFF Plateau Distortion (`1.39–1.62` vs. RMT `1.0`):** In `results/nt_round5_track5b_kubo_sff.csv`, every single Track 5B system displays a severe `39%–62%` systematic overshoot on the connected Hann SFF plateau (`plateau_mean_b25_40`):
     - `D2_Real_S3 (M=2048)`: **`1.3874`** (and single-bin `max_kc = 9.996`)
     - `B1_Beurling2D_Ord (M=2048)`: **`1.4958`** (`max_kc = 10.489`)
     - `D3_FourPrime_S4 (M=2048)`: **`1.5560`** (`max_kc = 10.592`)
     - `D3_FourPrime_S4 (M=1024)`: **`1.5831`** (`max_kc = 10.809`)
     - `D2_ThreePrime_S3 (M=1024)`: **`1.6201`** (`max_kc = 12.837`)
     - `D2_ThreePrime_S3 (M=2048)`: **`1.6246`** (`max_kc = 10.271`)
     Yet §21(2) (`L2218`), `Table 27` (`L2235–2239`), `README.md:31`, and `docs/theory_building_overview.{md,tex}` highlight only the favorable short-time ramp ratios (`ramp_GUE = 0.994, 1.029`) and **never report `plateau_mean_b25_40 = 1.39–1.62`** (leaving `L2327` to allude only vaguely to cubic-unfolding curvature).
  2. **Omitted `D2` Non-Overshoot and Parity with GOE `D2_Real_S3` in Prose:** Section 21(2) (`L2218`) highlights only `D3`'s `2.83x–3.57x` step-1 ballistic overshoot (`C_J(2)/C_J(0) = -0.294, -0.259`), omitting in prose that 3-prime `D2` (`M=2048`) has **zero step-1 overshoot** (`overshoot_ratio_1_15 = 0.9716`), peaks transiently at step $N = 4$ (`D_eff(1..6) = [0.1128, 0.1806, 0.2136, 0.2234, 0.2193, 0.2080]`, positive `C_J(2)/C_J(0) = +0.139`), and tracks real GOE `D2_Real_S3` (`[0.1129, 0.1805, 0.2134, 0.2233, 0.2192, 0.2080]`, `overshoot = 0.9762`) to `< 0.1%` across early steps—demonstrating that chiral `±i` phases do not separate early $\ln x$ diffusivity on `D2`.
- **Required Fix:** Explicitly report `plateau_mean_b25_40 = 1.39–1.62` (attributing it candidly to residual cubic-unfolding curvature) in §21(2) and `Table 27`, and explicitly discuss `D2`'s `0.97x` non-overshoot, $N = 4$ transient peak, and `< 0.1%` early-step dynamical agreement with `D2_Real_S3` alongside `D3`'s `2.83x–3.57x` step-1 overshoot.

---

### `[MAJOR] M-06` — Suppressed `Track 5C-2` Elevated Bulk Eigenvector IPR (`<I_2> = 2.445–2.518`) on $K_{\mathrm{Ihara,eff}}(2/5)$
- **Audit Front:** Front 2 (Number-by-Number & Caveat Audit)
- **Locations:** `monograph_master.tex:2220, 2241–2246` vs. `results/nt_round5_track5c2_ihara_spec.csv` & `results/nt_round5_track5c2_ihara_ldos.csv`
- **Finding:**  
  Section 21(4) (`monograph_master.tex:2220`) states that replacing bare $H_{\mathrm{eff}}(0.5)$ with $K_{\mathrm{Ihara,eff}}(2/5)$ *"preserves full GUE statistics ($\langle r \rangle = 0.589$--$0.623$, $R_4 = 2.003$--$2.015$, $\Sigma_{\mathrm{ETH}} = 0.838$--$0.952$)"*, while `Table 27` (`L2241–2245`) omits the eigenvector IPR column $\langle \widetilde{I}_2 \rangle$ altogether. Direct inspection of `results/nt_round5_track5c2_ihara_spec.csv` reveals that bulk eigenvector IPR is systematically elevated across all four runs:
  - `chiral_i, M=1024`: `i2_tilde_mean = 2.4446 ± 0.0530` ($+8.4\sigma$ above Haar GUE `2.0`)
  - `chiral_i, M=2048`: `i2_tilde_mean = 2.4674 ± 0.0582` ($+8.0\sigma$ above `2.0`)
  - `chi_4^(5), M=1024`: `i2_tilde_mean = 2.4895 ± 0.0661` ($+7.4\sigma$ above `2.0`)
  - `chi_4^(5), M=2048`: `i2_tilde_mean = 2.5182 ± 0.0688` ($+7.5\sigma$ above `2.0`)

  This mild bulk localization shift (driven by the non-uniform diagonal degree-potential term $\tfrac{2}{5}(D_{\mathrm{deg}} - I)$ on irregular $F_{\sqrt{2M}}$) is an important physical trade-off of the Bass–Ihara cure and must not be omitted while claiming *"full GUE statistics"*. Additionally, `L2220` writes *"capping $\max_q R_{\mathrm{FG}} = 0.8057 < 1.0$ across all $15$ moduli"* without specifying that `0.8057` applies specifically to `chiral_i` at `M = 2048` (`0.8706` at `M = 1024`, `0.9466` for `chi_4^(5)` at `M = 2048`, and `0.9830` for `chi_4^(5)` at `M = 1024` — still `< 1.0` across all four runs).
- **Required Fix:** Report $\langle \widetilde{I}_2 \rangle = 2.445\text{--}2.518$ candidly in §21(4) and add an $\langle \widetilde{I}_2 \rangle$ column (or note) in `Table 27`, explaining its origin in the diagonal degree potential $\tfrac{2}{5}(D_{\mathrm{deg}} - I)$, and qualify `max_q R_FG = 0.8057` as the `chiral_i` ($M = 2048$) ceiling (all four runs $\le 0.9830 < 1.0$).

---

### `[MAJOR] M-07` — Hard Vertical Clipping in Figure 19(c) and Unannotated Asymmetric Errorbar Truncation + Legend Collision in Figure 16(a)
- **Audit Front:** Front 3 (Figure Scripts & 150 DPI Visual Render Audit)
- **Locations:** `scripts/build_part6_equipment_figures.py:193`, `scripts/build_part5_nt_figures.py:272, 312`, `figures/fig16_boundary_convergence_and_carry_thinning.pdf`, `figures/fig19_pole_cancellation_and_green_kubo_sff.pdf`
- **Finding:**  
  Visual inspection of `pdftoppm -png -r 150` renders of Figures 15–20 (and line-by-line code review) uncovered two visual integrity issues:
  1. **Figure 19(c) Hard Clipping (`build_part6_equipment_figures.py:193`):** Setting `ax3.set_ylim(0.0, 2.35)` visibly hard-clips two large vertical spikes of the red `B1 2D` curve shooting straight out of the top frame near $\tau \approx 1.0$ and $\tau \approx 1.95$ (in `nt_round5_corollaries_metrics.json`, single-bin maxima across the 40-bin `k_conn_40` arrays reach `9.996–12.837` across all six bundles, including `10.489` on `B1`). No broken-axis marker, off-scale annotation, or caption disclosure informs the reader that data is clipped off the top of the panel.
  2. **Figure 16(a) Silent Asymmetric Errorbar Truncation & Legend Collision (`build_part5_nt_figures.py:272, 312`):** Line 272 applies `yerr_lo = np.minimum(yes, ys - 0.05)`, silently truncating `D1`'s lower errorbar at $|\partial R| = 350$ (`4.399 ± 4.546`, where the symmetric lower bound is `-0.147`) to `0.05` on a **linear** y-axis (`ylim = [-0.15, 9.35]`, where `-0.147` would fit!) with zero caption disclosure. Simultaneously, the upper errorbar cap of `D1` at `y = 8.945` (`x = 341`) collides directly into the lower border of the upper-left legend box (`loc="upper left"`).
  *(All other panels—Figs. 15(a,b), 16(b), 17(a,b,c), 18(a,b,c), 19(a,b), and 20(a,b)—render crisply with zero text overlap, clean insets, and legible legends.)*
- **Required Fix:** In `fig19(c)`, either expand `ylim` / use a split/log axis or add explicit off-scale annotations (`max = 10.5`) and note the residual cubic-unfolding spikes in the caption; in `fig16(a)`, remove the silent `0.05` floor (or explicitly annotate the `W >= 0` positivity clamp in the caption) and shift the upper-left legend or raise `ylim` slightly to clear the `D1` `|\partial R| = 350` upper errorbar cap at `y = 8.95`.

---

### `[MAJOR] M-08` — Uncommitted Release Working Tree & Leftover Untracked `media_explainer/` Directory on `v5-release-prep`
- **Audit Front:** Front 5 (Release Layer & Git Hygiene)
- **Location:** Working tree of branch `v5-release-prep` (at commit `4545444`)
- **Finding:**  
  `git status --short` shows `13` modified tracked files and `10` new untracked `v5.0.0` release files still uncommitted in the working tree, alongside a leftover untracked directory **`media_explainer/`** carried over from the earlier `explainer-video` branch. Running `git add .` or `git add -A` when finalizing `v5.0.0` would silently sweep `media_explainer/` into `main` and the permanent Zenodo tarball.
- **Required Fix:** Before committing and merging `v5-release-prep` into `main`, either remove the untracked `media_explainer/` directory from this branch (its tracked history lives on `explainer-video`) or explicitly stage only the `v5.0.0` files by path and confirm `git status` is 100% clean prior to tagging `v5.0.0`.

---

## `[MINOR]` Findings

### `[MINOR] m-01` — Same-Sentence Symbol Collision on $\iota$ (`monograph_master.tex:200`) & Cross-Movement Symbol Overloading
- **Audit Front:** Front 4 (Notation Audit)
- **Location:** `monograph_master.tex:200` (and across Parts I–VI)
- **Finding:**  
  Line 200 uses the identical glyph $\iota$ twice in the **same sentence** for two unrelated mathematical objects: the dart-reversal involution $G = (V, D, s, t, \iota)$ and the cover index set $\mathcal{P} = \{R_a\}_{a \in \iota}$. Across the 54-page monograph, four additional symbols are overloaded across movements without a consolidated symbol table: $\Delta$ ($\Delta := H - E_0 I$, Eckmann 2-Hodge $\Delta_2$, local spacing $\Delta_{\mathrm{loc}}$), $S$ (generator set, dart source matrix $S \in \mathbb{C}^{V \times D}$, coarse entropy $S_\ell$, progression slice $S$), and $W$ (stiffness $W_\theta(k)$ vs. cut coupling $W = H_{\partial R, E}$).
- **Recommended Fix:** Rename the cover index set on `L200` (and `L1668`) from $\iota$ to $\mathcal{I}$ (or $I_{\mathcal{P}}$) to eliminate the same-sentence collision immediately.

---

### `[MINOR] m-02` — Four Small Numerical & Scale-Label Imprecisions in §17.2, Table 23, §18.2, §19.2, and Overview
- **Audit Front:** Front 2 (Number-by-Number Audit)
- **Locations:** `monograph_master.tex:2000, 2025, 2068, 2140`, `docs/theory_building_overview.md:32`, `docs/theory_building_overview.tex:88`
- **Finding:**  
  1. **`Table 23` (`L2025`):** Prints `(L_1 = 23.0)` for `D_2 (T2-Ext, 45 b)` at $|\partial R| = 650$, whereas `results/nt_conj1_2_round2_track2_ext_boundary.csv` records `mean_ord_l1_jump = 23.345758` (**`23.3`**).
  2. **`monograph_master.tex:2000`:** Quotes `D_1` scaled defect densities `$1.380 \to 2\ln 2 = 1.386$, $2.186 \to 2\ln 3 = 2.197$` — those are Round 1's $|\partial R| = 500$ values (`1.3797`, `2.1860`); at Round 2's $|\partial R| = 650$ ($\ln X_M = 449.85$), the actual values are **`1.382`** (`1.3824`) and **`2.189`** (`2.1885`).
  3. **`monograph_master.tex:2068` & `docs/theory_building_overview.{md:32, tex:88}`:** Line 2068 claims `\cos(B_{\mathrm{off}}) = 0.9992\text{--}0.9998` at $M = 6144$ across all covers, which holds on `S3_mod60` and `S3_crt_hi` (`0.9992–0.9998`) but omits `R_div_shift` at $M = 6144$ (`0.9816–0.9937`). Likewise, `overview.{md,tex}` claims `B_{\mathrm{off}}` stays `>99.9%` collinear, whereas the 18-pair averages in `Table 24` are `0.9638–0.9874`.
  4. **`monograph_master.tex:2140`:** Quotes `R_{\mathrm{FG}} = 0.0007` ($\chi_4^{(5)}$) and `z = +7.48` (`chiral_i`) at $M = 3072$ without stating the scale $M = 3072$, creating an apparent jump against `Table 27` `L2245` (`R_{\mathrm{FG}} = 0.0164`) and `L2220` (`z = +6.162`), which are at $M = 2048$.
- **Recommended Fix:** Update `(L_1 = 23.0)` to `(L_1 = 23.3)`, update `1.380 / 2.186` to `1.382 / 2.189`, qualify `0.9992–0.9998` as `S3_mod60`/`S3_crt_hi` (noting `0.982–0.994` on `R_div_shift`, and `>98%–99.9%` in the overview), and label `M = 3072` explicitly on `L2140`.

---

### `[MINOR] m-03` — Ambiguous `691/727` Shorthand for `Track 5C-1` in Abstract, README, and Overview
- **Audit Front:** Front 2 (Pre-Run-Leak / Caveat Audit)
- **Locations:** `monograph_master.tex:141`, `README.md:31`, `docs/theory_building_overview.md:41`, `docs/theory_building_overview.tex:98`
- **Finding:**  
  Section 21(3) (`monograph_master.tex:2219`) accurately explains that `B_Odometer_Torus3` ($L = 16$, $|\partial R| = 727$) has $\rank(G_{\mathrm{cut}}) = 691$ ($36$ geometric $\ker W^\dagger$ null modes) and invariant $\rank(\Sigma_{\mathrm{uhp}}) = 691$ across **all** $\eta \in \{0, 10^{-7}, 10^{-3}, \tfrac{1}{8}\}$ (zero $\eta = 0$ rank collapse), whereas `Referee_1x4` drops $1 \to 0$ at $\eta = 0$ and heals to $1$ for $\eta > 0$. By contrast, the compressed shorthand *"unconditional $\eta \neq 0$ UHP cut-rank holography (`691/727` vs. `0 -> 1`)"* in the Abstract, README, and Overview can be misread as implying $\eta \neq 0$ healed `691` modes on `B_Odometer_Torus3`.
- **Recommended Fix:** Clarify in one clause (`691/727` invariant across $\eta \ge 0$ with `36` geometric $\ker W^\dagger$ modes; `Referee_1x4` healing `0 -> 1` at $\eta > 0$).

---

### `[MINOR] m-04` — Uncommented Topology-Equivalent Proxy in `build_part5_nt_figures.py:114–115` and Operator Shift for `E_AllInt` in Figure 15(b)
- **Audit Front:** Front 3 (Figure Script Audit)
- **Locations:** `scripts/build_part5_nt_figures.py:114–115, 186` vs. `monograph_master.tex:1999, 2022`
- **Finding:**  
  1. `build_fig15()` reads unweighted midpoint BFS ball volumes `bfs_r0..bfs_r8` from `D1_Real_S2` and `D2_Real_S3` (`nt_conj1_2_round2_track3_bulk.csv`) and labels them `$D_1\ \{2,3\}+S_{\mathrm{ord}}$` and `$D_2\ \{2,3,5\}+S_{\mathrm{ord}}$`. Because `D1_Real_S2`/`D1_TwoPrime_S2` and `D2_Real_S3`/`D2_ThreePrime_S3` share identical unweighted adjacency support, the BFS values are mathematically identical—but an inline comment should document this topology identity explicitly.
  2. Figure 15(b) (`L186`) plots `E_AllInt_BS_S2` on `H_{\mathrm{eff}}(0.5)` (`<r> = 0.6039, <I_2> = 2.781`), whereas `Table 23` (`L2022`) and `L1999(f)` showcase `E_AllInt_BS_S2` on `\Sigma_{\partial R}(0.5)` (`<r> = 0.5733, <I_2> = 9.304`). The axis label in Fig. 15(b) properly says `$H_{\mathrm{eff}}(0.5)$`, so the plotted point is accurate, but adding a brief parenthetical in Fig. 15's caption clarifying why `E` sits at `2.78` on `H_eff` versus `9.30` on `\Sigma_{\partial R}` prevents reader confusion.

---

### `[MINOR] m-05` — Minor Bibliographic Conventions & Missing Citation on §22.2 Model 4
- **Audit Front:** Front 4 (Bibliography Audit)
- **Locations:** `monograph_master.tex:2315, 2403, 2412`
- **Finding:**  
  All `55` `\bibitem` entries are uniquely defined and cited (`0` uncited, `0` undefined `\cite`), and all `9` newly added `v5.0.0` entries (`kron1939`, `tellegen1948`, `ihara1966`, `hashimoto1989`, `meyer1989`, `bass1992`, `voiculescu1995`, `jsv1996`, `watanabefukumizu2009`) have accurate titles, journals, volumes, years, and page ranges. Three minor conventions merit polishing:
  1. §22.2 Model 4 (`L2315`, Kasteleyn Dimers & Urban Renewal) is the only one of the six functorial models with zero citations (add Kasteleyn 1961/1963 and Goncharov–Kenyon 2013 or Kenyon 2002).
  2. `\bibitem{selberg1949}` (`L2403`) merges two distinct papers (`1947` and `1949`) into a single bibliography entry.
  3. `\bibitem{bombieri1977}` (`L2412`) uses cite-key `1977` for a `1975/76 (1976)` volume.

---

### `[MINOR] m-06` — `U1024` Exterior Bit-Depth Clarification & `.zenodo.json` Single-License Schema Note
- **Audit Front:** Front 5 (Metadata & Clarity)
- **Locations:** `monograph_master.tex:2000, 2024`, `.zenodo.json:14`
- **Finding:**  
  1. `Table 23` (`L2024`) and `L2000` cite `650 bits` on `D_1` at $|\partial R| = 650$ (which is `x_m_bits = 650` for the interior ceiling $x_M$); adding a parenthetical noting that the zero-amputation exterior bath $x_N$ ($N = 266{,}808$) reaches $\approx 922$ bits explains cleanly why `U1024` arithmetic is required.
  2. `.zenodo.json:14` lists `"license": "CC-BY-4.0"` because Zenodo's single-string license field cannot carry dual SPDX identifiers; `description` (`L13`) and `notes` (`L37`) already explain the MIT (code/Lean) + CC-BY-4.0 (manuscript/figures/data) split accurately, matching `CITATION.cff:13–15` and `LICENSE`.

---

## Front-by-Front Verification Matrix (Clean Passes Audited)

| Check Item | Verified Result |
| :--- | :--- |
| **Lean 4 Disk Counts (`23` modules)** | Part I: `4` mod / `31` thm / `1,061` L · Part II: `4` / `31` / `1,340` L · Part III: `4` / `17` / `862` L · Part IV: `5` / `38` / `1,343` L · Part V: `4` / `64` / `3,791` L (`CarryScrambling` 1009L/21, `SyntheticDimension` 674L/11, `ParityObstruction` 1276L/17, `DirichletCooperon` 832L/15) · Part VI: `2` / `19` / `1,296` L (`EquipmentCorollaries` 940L/10, `BassIhara` 356L/9). Total `9,693` L + `34` L root + `258` L `Main.lean` = **100% match**. |
| **`BassIhara.lean` LHS `(1 - u J_ω).det`** | `monograph_master.tex:2184` properly preserves $\det(I - u J_\omega)$ on the LHS (exact match to `BassIhara.lean:187`, no overclaim of $(1 - u^2)^{|D|/2}$). |
| **`ParityObstruction.lean` & `DirichletCooperon.lean` Signatures** | All `17` parity theorems (1-body, pair-cluster, $4\times 4$ determinant, balanced cure, Liouville $\Gamma$, $\{2,3,4\}$ $\tfrac{1}{16}$ / $\tfrac{1}{64}$ witness, Mertens reduced Euler) and all `15` Dirichlet theorems (real symmetric at $t=0$, transpose duality $H(\bar\chi,-t)=H(\chi,t)^{\mathsf{T}}$, $\mathrm{QR}^*-\mathrm{NQR}$ Fourier cancellation on `mod 5` and general `2m`, progression arrest) match prose accurately. |
| **NT-Rounds 1–4 Core Numbers** | `65` NT-Round-1/2 runs, max Schur residual `1.41e-12`; `D1` `|\partial R|=650` `W10_core = 0.8419 ± 0.4319` (`z_GUE = +0.6798`, `z_{D1,D2} = +0.7665`, `8/9` cubic non-monotonic); `NT-Round-3` `R_div` (`1.101, 0.725, 1.034 -> 0.348, 0.149, 0.203`; `cos: 0.1166, 0.7011, 0.1851 -> 0.9429, 0.9889, 0.9793`) & Chowla (`21, 34` components, `<I_2> = 9.2365`); `NT-Round-3B` all Table 24 cells exact (`-0.0408 ± 0.4639` vs. `+0.0409 ± 0.4634`, `t = -0.53, p = 0.60`, `Om2 supp = 23..315`); `NT-Round-4` `27/27` split (`0.5330 ± 0.0118`, `2.9944 ± 0.0179`, `1.9052 ± 0.1074`, 18-run `w10_core = 0.6827`, `D3 <I_2> = 3.0142` vs. `0.6009 ± 0.0100`, `1.9951 ± 0.0047`, `0.9519 ± 0.0732`, `D3 <I_2> = 2.0077`, `4.6852 / 3.6283 = 1.2913x`, max Schur residual `4.96e-14`), `6A-II` (`0 -> 0.5398`, `+0.5447/+0.5528 -> +0.0995/+0.0777`), `6B-1` (`270 -> 2`, `126/128`), `6B-2` (`90` runs, `sigma_eth_mean ∈ [0.9397, 1.0600]`, `q=5 R_FG = 6.906 -> 12.686 -> 18.626`). |
| **NT-Round-5 Core Numbers** | Track 5A all `48` pole points (`var 1.465e-4..2.018e-3`, `f_coex_std 1.847e-4..9.223e-3`, `f_coex_eig 3.680e-10..4.129e-9`, `max_coex2_rel_eig <= 1.250e-15`, slopes `1.9634..2.0646`, `R^2 >= 0.99939`, Weyl `r_full ∈ [0.597, 0.606]`); Track 5B `max_gk_sum_rule_err <= 2.887e-15`; Track 5C-1 (`691/727`, `3.121e-4 -> 1.144e-2` `36.7x`, `Referee_1x4` `0 -> 1`, `4η/(2.25+η^2)`); Track 5C-2 (`12.6860 -> 0.2059` `61.6x`, `6.9060 -> 0.1976` `34.9x`, `pm1_z +6.162 -> -0.627`). |
| **`v4.0.0` Preservation & Companion Map** | `43/43` `v4.0.0` `results/` SHA-256 digests unchanged; `docs/theory_building_overview.{md,tex}` (`57` L / `3` pp.) preserves all `5` constellation projects, explicit *Conjecture* v1 unreviewed caveat, and exact Drive URL; zero `orcid` keys across all release files. |

---

## Pre-Merge Remediation Punch List

Complete the following items on `v5-release-prep`, re-compile `monograph_master.pdf` and `docs/theory_building_overview.pdf`, regenerate affected figures (`Figs. 16, 19`), refresh `SHA256SUMS.txt`, and re-run `./scripts/verify_all.sh --offline` before merging to `main` and minting the `v5.0.0` Zenodo DOI:

1. **`[CRITICAL] C-01`:** Fix `B_\omega := T_\omega^\dagger S - J_\omega` $\to$ `B_\omega := S^\dagger T_\omega - J_\omega` in `monograph_master.tex:2180`.
2. **`[CRITICAL] C-02`:** Fix `./scripts/verify_all.sh --full-recompute` so Gate `[1/4]` does not fail on regenerated Matplotlib PDF `/CreationDate` timestamps (strip `CreationDate` in Movement I figure scripts if permitted, and/or scope `--full-recompute` bit-exact SHA-256 checking to deterministic `results/` + `lean/` + source files while validating regenerated PDF integrity separately).
3. **`[CRITICAL] C-03`:** Fix `z = i/(2\tau)` $\to$ `z = i/\tau` on `monograph_master.tex:210, 941` (reconciling $\tau = \tfrac{1}{2} \iff E_0 = 0, \eta = 2$), and replace the erroneous JSV feedback-trace description of Part II with closed-cut Cayley propagation under Nakajima–Zwanzig cell projection $\Pi_\ell$.
4. **`[MAJOR] M-01`:** Remove the undefined $\varphi_z$ reference (`monograph_master.tex:205`) and separate analytical categorical prose ($\mathcal{E}_{\mathrm{Cut}}$, JSV trace, Beck–Chevalley defect) from the 19 Lean-verified matrix theorems across `monograph_master.tex:141, 205`, `README.md:31`, and `docs/theory_building_overview.{md,tex}`.
5. **`[MAJOR] M-02`:** Correct Theorem 17.1 (`L1967–1970`: fix false `"forcing every Schur complement ... to vanish"` clause, move unproved cubic octahedral polynomial and asymptotic density law outside the Lean theorem scope, note bounding box `B`) and Theorem 20.1 (`L2180–2182`: restore $\iota^2 = \mathrm{id}$, $s\circ\iota = t$, and Lean's $1 - u^2 \neq 0$ side condition).
6. **`[MAJOR] M-03`:** Disentangle lossless Redheffer unitary feedback $\mathrm{Tr}^{E,\mathrm{unit}}(U_z) = C_\eta(\Delta_{\mathrm{eff}}(E_0))$ from dissipative UHP Schur subordination $\Delta_{RR} - \Sigma_{\mathrm{uhp}}(z)$ and rephrase the Meyer $\mathrm{Tr}^{E,\mathrm{stoch}}$ comparison accurately on `monograph_master.tex:2169`.
7. **`[MAJOR] M-04`:** Fix §22.2 Model 4 (`L2315`: bipartite 4-cycle / spider quadrangle urban renewal instead of star-triangle + bipartite skew/Hermitian note + citations) and Model 5 (`L2316`: $\omega_{\mathrm{free}}(z) = z I_R - \Sigma_{\mathrm{uhp}}(z)$).
8. **`[MAJOR] M-05`:** Add explicit reporting of Track 5B's `plateau_mean_b25_40 = 1.39–1.62` Hann SFF overshoot (from cubic-unfolding curvature) and `D2`'s `0.97x` non-overshoot / `< 0.1%` early-step agreement with GOE `D2_Real_S3` in §21(2) and `Table 27`.
9. **`[MAJOR] M-06`:** Add Track 5C-2's elevated bulk eigenvector IPR $\langle \widetilde{I}_2 \rangle = 2.445\text{--}2.518$ to §21(4) and `Table 27`, and qualify `max_q R_FG = 0.8057` (`chiral_i`, $M = 2048$; all four runs $\le 0.9830 < 1.0$).
10. **`[MAJOR] M-07`:** Fix Figure 19(c) vertical clipping of `B1` spikes (annotate off-scale spikes / adjust axis) and Figure 16(a) silent `0.05` lower-errorbar truncation + upper-left legend collision at `|\partial R| = 350`.
11. **`[MAJOR] M-08`:** Remove or exclude untracked `media_explainer/` before committing `v5-release-prep` cleanly for merge into `main`.
12. **`[MINOR] m-01..m-06`:** Rename cover index $\iota \to \mathcal{I}$ (`L200`); fix `(L_1 = 23.0) -> 23.3` (`L2025`), `1.380/2.186 -> 1.382/2.189` (`L2000`), `R_div_shift` `cos(B_off)` range (`L2068`, `overview.{md,tex}`), and `M = 3072` scale label (`L2140`); clarify `691/727` (`L141`, `README`, `overview`); add topology-proxy comment in `build_part5_nt_figures.py:114–115` and `H_eff` vs. `\Sigma_{\partial R}` caption clarification for `E` in Fig. 15(b); polish `selberg1949`/`bombieri1977` and Model 4 citations; add the `~922`-bit exterior `x_N` parenthetical for `U1024`.

---

## Final Release Gate Determination

**`RELEASE GATE VERDICT: BLOCK (WITH PUNCH LIST)`**

The mathematical core (`200` zero-`sorry` Lean 4 theorems, `72` bit-deterministic zero-PRNG datasets, `43/43` immutable `v4.0.0` digests) is solid and verifiable, **but** the three `[CRITICAL]` defects (`C-01` transposed Hashimoto formula in Theorem 20.1, `C-02` deterministic `--full-recompute` Gate `[1/4]` failure on Figures 1–14 `/CreationDate`, and `C-03` off-by-two self-contradictory $z = i/(2\tau)$ substitution) and eight `[MAJOR]` accuracy, caveat-completeness, visual-clipping, and branch-hygiene defects **must** be resolved prior to merging `v5-release-prep` into `main` and minting an immutable `v5.0.0` Zenodo DOI.
