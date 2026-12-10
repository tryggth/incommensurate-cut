import IncommensurateCut.SchurScarBound
import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.PoleMechanism
import IncommensurateCut.NTCarry.CarryScrambling
import Mathlib.Analysis.SpecialFunctions.Complex.Circle
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
import Mathlib.Analysis.SpecialFunctions.Log.Basic
import Mathlib.Data.ZMod.Basic
import Mathlib.Tactic

/-!
# Arithmetic Cooperon Switch, Conjugate Duality & Progression Arrest (NT Conjecture 6)

Formalizes the exact algebraic, gauge-theoretic, Fourier, and congruence-obstruction theorems
underlying Conjecture 6:

1. **Self-Dual Real Characters at `t = 0`**:
   - `dirichletHam_isHermitian`: Every Dirichlet-weighted transition Hamiltonian `H(χ, t)` with
     real additive backbone `H_ord` is Hermitian.
   - `realChar_hamiltonian_isReal`: At critical-line height `t = 0`, any real-valued character
     `χ` produces a strictly real symmetric matrix `H(χ, 0)`.
   - `realChar_schurSelfEnergy_isReal` & `realChar_schurHeff_isReal`: The Schur self-energy
     `Σ_∂R(E₀)` and effective boundary-coupled Hamiltonian `H_eff(E₀)` of `H(χ, 0)` across any cut
     `V = R ⊕ E` remain strictly real symmetric.
   - `realChar_cechFlux_eq_zero` & `realChar_pvResolvent_cechFlux_eq_zero`: Every 3-patch
     Čech–Wilson flux vanishes identically for `H_eff(E₀)` and its Cauchy PV resolvent `G_η(E₀)`.

2. **Conjugate-Character Transpose Duality**:
   - `conjChar_negHeight_eq_transpose`: `H(χ̄, -t) = H(χ, t)ᵀ` for all `χ` and all heights `t : ℝ`.
   - `conjChar_zeroHeight_eq_transpose` & `conjChar_schurHeff_zeroHeight_eq_transpose`: At `t = 0`,
     conjugate characters `(χ, χ̄)` are exact matrix transposes both before and after Schur folding.

3. **Chebyshev Square-Step Coherence & Exact `QR* - NQR` Fourier Identity**:
   - `realChar_sq_nonneg`: Constructive non-negativity `(χ p)² ∈ {0, 1}` of two-step squares.
   - `qrStar_sub_nqr_fourier_eq_mod5`: On `q = 5`, `C(4) - C(2) = (O(χ₂) - O(χ₄)) / 2`, canceling
     the principal character `χ₀` identically.
   - `qrStar_sub_nqr_fourier_eq` & `qrStar_sub_nqr_fourier_exp`: General even cyclic order `2m`
     (`m ≥ 2`) orthogonality canceling `χ₀` and isolating the quadratic character contrast.

4. **Hard Progression Cut Purely-Multiplicative Arrest**:
   - `progression_no_unit_add_step`: Zero additive `+1` edges survive inside any progression mod `q ≥ 2`.
   - `progression_mult_iff_one_mod`: Inside a coprime progression `(a mod q)`, multiplicative step
     `×p` stays inside the progression iff `p ≡ 1 [MOD q]`.
-/

namespace IncommensurateCut.NTCarry

open Matrix IncommensurateCut.Conjecture4

/-! ### Group 1 & 2: Dirichlet-Weighted Hamiltonian, Real-Character Flatness & Conjugate Duality -/

section DirichletHamiltonian

/-- Dirichlet-weighted multiplicative hop factor `w_p(χ, t) = χ(p) * exp(-i t log p)`. -/
noncomputable def dirichletWeight (χ : ℕ → ℂ) (t : ℝ) (p : ℕ) : ℂ :=
  χ p * Complex.exp (-Complex.I * (t : ℂ) * (Real.log (p : ℝ) : ℂ))

/-- Full arithmetic cut Hamiltonian `H(χ, t) = H_ord + ∑_{p ∈ S} (w_p T_p + w̄_p T_pᵀ)`. -/
noncomputable def dirichletHam {V : Type*} [Fintype V] [DecidableEq V]
    (S : Finset ℕ) (H_ord : Matrix V V ℂ) (T : ℕ → Matrix V V ℝ)
    (χ : ℕ → ℂ) (t : ℝ) : Matrix V V ℂ :=
  H_ord + ∑ p ∈ S,
    (dirichletWeight χ t p • (T p).map Complex.ofReal +
     star (dirichletWeight χ t p) • ((T p)ᵀ).map Complex.ofReal)

lemma complex_ofReal_conjTranspose {V : Type*} (A : Matrix V V ℝ) :
    (A.map Complex.ofReal)ᴴ = (Aᵀ).map Complex.ofReal := by
  ext i j
  simp [Matrix.conjTranspose_apply, Matrix.transpose_apply]

lemma complex_ofReal_transpose_conjTranspose {V : Type*} (A : Matrix V V ℝ) :
    ((Aᵀ).map Complex.ofReal)ᴴ = A.map Complex.ofReal := by
  ext i j
  simp [Matrix.conjTranspose_apply, Matrix.transpose_apply]

/-- Helper: `dirichletHam` is Hermitian whenever `H_ord` is Hermitian. -/
theorem dirichletHam_isHermitian {V : Type*} [Fintype V] [DecidableEq V]
    (S : Finset ℕ) (H_ord : Matrix V V ℂ) (T : ℕ → Matrix V V ℝ)
    (χ : ℕ → ℂ) (t : ℝ) (hOrd : H_ord.IsHermitian) :
    (dirichletHam S H_ord T χ t).IsHermitian := by
  change (dirichletHam S H_ord T χ t)ᴴ = dirichletHam S H_ord T χ t
  unfold dirichletHam
  rw [Matrix.conjTranspose_add, hOrd.eq, Matrix.conjTranspose_sum]
  congr 1
  refine Finset.sum_congr rfl fun p _ => ?_
  rw [Matrix.conjTranspose_add, Matrix.conjTranspose_smul, Matrix.conjTranspose_smul,
    complex_ofReal_conjTranspose, complex_ofReal_transpose_conjTranspose, star_star, add_comm]

lemma complex_star_eq_self_of_im_eq_zero (z : ℂ) (hz : z.im = 0) : star z = z := by
  apply Complex.ext
  · simp
  · simp [hz]

lemma dirichletWeight_at_zero (χ : ℕ → ℂ) (p : ℕ) : dirichletWeight χ 0 p = χ p := by
  simp [dirichletWeight]

/-- **Theorem 1a (Real Characters at `t = 0` Yield Strictly Real Symmetric `H(χ, 0)`)**:
If `H_ord` is real Hermitian and `(χ p).im = 0` for all `p`, then `H(χ, 0)` has strictly real
entries (`map star = self`) and is symmetric (`Hᵀ = H`). -/
theorem realChar_hamiltonian_isReal {V : Type*} [Fintype V] [DecidableEq V]
    (S : Finset ℕ) (H_ord : Matrix V V ℂ) (T : ℕ → Matrix V V ℝ)
    (χ : ℕ → ℂ) (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian)
    (hχ : ∀ p, (χ p).im = 0) :
    let H := dirichletHam S H_ord T χ 0
    H.map star = H ∧ Hᵀ = H := by
  intro H
  have hReal : H.map star = H := by
    ext i j
    have hOrd_ij := congrFun (congrFun hOrdReal i) j
    simp only [H, dirichletHam, dirichletWeight_at_zero, Matrix.map_apply, Matrix.add_apply,
      Matrix.sum_apply, Matrix.smul_apply, smul_eq_mul] at hOrd_ij ⊢
    rw [star_add, hOrd_ij, star_sum]
    congr 1
    refine Finset.sum_congr rfl fun p _ => ?_
    have hw : star (χ p) = χ p := complex_star_eq_self_of_im_eq_zero (χ p) (hχ p)
    simp [hw, Matrix.transpose_apply]
  have hHerm : H.IsHermitian := dirichletHam_isHermitian S H_ord T χ 0 hOrdHerm
  have hSymm : Hᵀ = H := by
    calc
      Hᵀ = (H.map star)ᵀ := by rw [hReal]
      _ = Hᴴ := rfl
      _ = H := hHerm.eq
  exact ⟨hReal, hSymm⟩

lemma map_star_submatrix {A B C D : Type*} (M : Matrix C D ℂ) (f : A → C) (g : B → D)
    (hM : M.map star = M) : (M.submatrix f g).map star = M.submatrix f g := by
  ext i j
  have h := congrFun (congrFun hM (f i)) (g j)
  simpa [Matrix.map_apply, Matrix.submatrix_apply] using h

lemma isHermitian_submatrix {A C : Type*} (M : Matrix C C ℂ) (f : A → C)
    (hM : M.IsHermitian) : (M.submatrix f f).IsHermitian := by
  change (M.submatrix f f)ᴴ = M.submatrix f f
  ext i j
  have h := congrFun (congrFun hM.eq (f i)) (f j)
  simpa [Matrix.conjTranspose_apply, Matrix.submatrix_apply] using h

lemma submatrix_conjTranspose_eq {A B C : Type*} (M : Matrix C C ℂ) (f : A → C) (g : B → C)
    (hM : M.IsHermitian) : (M.submatrix f g)ᴴ = M.submatrix g f := by
  ext i j
  have h := congrFun (congrFun hM.eq (g i)) (f j)
  simpa [Matrix.conjTranspose_apply, Matrix.submatrix_apply] using h

lemma map_star_sub_real_smul_one {W : Type*} [DecidableEq W]
    (A : Matrix W W ℂ) (c : ℝ) (hA : A.map star = A) :
    (A - (c : ℂ) • (1 : Matrix W W ℂ)).map star = A - (c : ℂ) • (1 : Matrix W W ℂ) := by
  ext i j
  have hij : star (A i j) = A i j := congrFun (congrFun hA i) j
  change star (A i j - (c : ℂ) * (1 : Matrix W W ℂ) i j) = A i j - (c : ℂ) * (1 : Matrix W W ℂ) i j
  rw [star_sub, hij, star_mul']
  by_cases h : i = j <;> simp [Matrix.one_apply, h]

lemma map_star_add_real_smul_one {W : Type*} [DecidableEq W]
    (A : Matrix W W ℂ) (c : ℝ) (hA : A.map star = A) :
    (A + (c : ℂ) • (1 : Matrix W W ℂ)).map star = A + (c : ℂ) • (1 : Matrix W W ℂ) := by
  ext i j
  have hij : star (A i j) = A i j := congrFun (congrFun hA i) j
  change star (A i j + (c : ℂ) * (1 : Matrix W W ℂ) i j) = A i j + (c : ℂ) * (1 : Matrix W W ℂ) i j
  rw [star_add, hij, star_mul']
  by_cases h : i = j <;> simp [Matrix.one_apply, h]

/-- **Theorem 1b (Real Symmetric Schur Self-Energy `Σ_dR(E₀)` for Real Characters at `t = 0`)**:
For any partition `V = R ⊕ E` and real `E₀` with invertible `H_EE - E₀ I`, the Schur self-energy
of `H(χ, 0)` is strictly real and symmetric. -/
theorem realChar_schurSelfEnergy_isReal {R E : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (S : Finset ℕ) (H_ord : Matrix (R ⊕ E) (R ⊕ E) ℂ) (T : ℕ → Matrix (R ⊕ E) (R ⊕ E) ℝ)
    (χ : ℕ → ℂ) (E0 : ℝ)
    (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian)
    (hχ : ∀ p, (χ p).im = 0)
    (hD : IsUnit ((dirichletHam S H_ord T χ 0).submatrix Sum.inr Sum.inr - (E0 : ℂ) • 1)) :
    let H := dirichletHam S H_ord T χ 0
    let Sigma := schurSelfEnergy (H.submatrix Sum.inl Sum.inr) (H.submatrix Sum.inr Sum.inl)
      (H.submatrix Sum.inr Sum.inr) (E0 : ℂ)
    Sigma.map star = Sigma ∧ Sigmaᵀ = Sigma := by
  intro H Sigma
  have hH_herm : H.IsHermitian := dirichletHam_isHermitian S H_ord T χ 0 hOrdHerm
  have hH_real : H.map star = H := (realChar_hamiltonian_isReal S H_ord T χ hOrdReal hOrdHerm hχ).1
  have hRE_real : (H.submatrix Sum.inl Sum.inr).map star = H.submatrix Sum.inl Sum.inr :=
    map_star_submatrix H Sum.inl Sum.inr hH_real
  have hER_real : (H.submatrix Sum.inr Sum.inl).map star = H.submatrix Sum.inr Sum.inl :=
    map_star_submatrix H Sum.inr Sum.inl hH_real
  have hEE_real : (H.submatrix Sum.inr Sum.inr).map star = H.submatrix Sum.inr Sum.inr :=
    map_star_submatrix H Sum.inr Sum.inr hH_real
  have hK_real :
      (H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ)).map star =
        H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ) :=
    map_star_sub_real_smul_one (H.submatrix Sum.inr Sum.inr) E0 hEE_real
  have hKinv_real :
      ((H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ))⁻¹).map star =
        (H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ))⁻¹ :=
    inv_map_star_of_map_star_eq _ hD hK_real
  have hSigma_real : Sigma.map star = Sigma := by
    unfold Sigma schurSelfEnergy
    rw [matrix_map_star_mul, matrix_map_star_mul, hRE_real, hKinv_real, hER_real]
  have hK_herm : (H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ)).IsHermitian := by
    change (H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • 1)ᴴ =
      H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • 1
    rw [Matrix.conjTranspose_sub, (isHermitian_submatrix H Sum.inr hH_herm).eq,
      Matrix.conjTranspose_smul, Matrix.conjTranspose_one, RCLike.star_def, Complex.conj_ofReal]
  have hKinv_herm :
      ((H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ))⁻¹).IsHermitian :=
    matrix_inv_isHermitian _ hD hK_herm
  have hSigma_herm : Sigma.IsHermitian := by
    change Sigmaᴴ = Sigma
    simp only [Sigma, schurSelfEnergy, Matrix.conjTranspose_mul,
      submatrix_conjTranspose_eq H Sum.inl Sum.inr hH_herm,
      submatrix_conjTranspose_eq H Sum.inr Sum.inl hH_herm,
      hKinv_herm.eq, Matrix.mul_assoc]
  have hSigma_symm : Sigmaᵀ = Sigma := by
    calc
      Sigmaᵀ = (Sigma.map star)ᵀ := by rw [hSigma_real]
      _ = Sigmaᴴ := rfl
      _ = Sigma := hSigma_herm.eq
  exact ⟨hSigma_real, hSigma_symm⟩

/-- **Theorem 1c (Real Symmetric `H_eff(E₀)` for Real Characters at `t = 0`)**:
For any partition `V = R ⊕ E` and real `E₀` with invertible `H_EE - E₀ I`, `H_eff(E₀)` of
`H(χ, 0)` is strictly real and symmetric. -/
theorem realChar_schurHeff_isReal {R E : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (S : Finset ℕ) (H_ord : Matrix (R ⊕ E) (R ⊕ E) ℂ) (T : ℕ → Matrix (R ⊕ E) (R ⊕ E) ℝ)
    (χ : ℕ → ℂ) (E0 : ℝ)
    (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian)
    (hχ : ∀ p, (χ p).im = 0)
    (hD : IsUnit ((dirichletHam S H_ord T χ 0).submatrix Sum.inr Sum.inr - (E0 : ℂ) • 1)) :
    let H := dirichletHam S H_ord T χ 0
    let Heff := schurHeff (H.submatrix Sum.inl Sum.inl) (H.submatrix Sum.inl Sum.inr)
      (H.submatrix Sum.inr Sum.inl) (H.submatrix Sum.inr Sum.inr) (E0 : ℂ)
    Heff.map star = Heff ∧ Heffᵀ = Heff := by
  intro H Heff
  obtain ⟨hSig_real, hSig_symm⟩ :=
    realChar_schurSelfEnergy_isReal S H_ord T χ E0 hOrdReal hOrdHerm hχ hD
  have hH_real : H.map star = H := (realChar_hamiltonian_isReal S H_ord T χ hOrdReal hOrdHerm hχ).1
  have hH_symm : Hᵀ = H := (realChar_hamiltonian_isReal S H_ord T χ hOrdReal hOrdHerm hχ).2
  have hRR_real : (H.submatrix Sum.inl Sum.inl).map star = H.submatrix Sum.inl Sum.inl :=
    map_star_submatrix H Sum.inl Sum.inl hH_real
  have hRR_symm : (H.submatrix Sum.inl Sum.inl)ᵀ = H.submatrix Sum.inl Sum.inl := by
    ext i j
    have h := congrFun (congrFun hH_symm (Sum.inl i)) (Sum.inl j)
    simpa [Matrix.transpose_apply, Matrix.submatrix_apply] using h
  have hHeff_real : Heff.map star = Heff := by
    ext i j
    have h1 := congrFun (congrFun hRR_real i) j
    have h2 := congrFun (congrFun hSig_real i) j
    simp only [Heff, schurHeff, Matrix.map_apply, Matrix.sub_apply] at h1 h2 ⊢
    rw [star_sub, h1, h2]
  have hHeff_symm : Heffᵀ = Heff := by
    dsimp only [Heff, schurHeff]
    rw [Matrix.transpose_sub, hRR_symm, hSig_symm]
  exact ⟨hHeff_real, hHeff_symm⟩

lemma dirichlet_map_star_eq_ofReal_re {V : Type*} (M : Matrix V V ℂ)
    (hM : M.map star = M) : M = (M.map Complex.re).map Complex.ofReal := by
  ext i j
  have hij := congrFun (congrFun hM i) j
  have him : (M i j).im = 0 := by
    have h := congrArg Complex.im hij
    simp only [Matrix.map_apply, RCLike.star_def, Complex.conj_im] at h
    linarith
  simp [Matrix.map_apply, Complex.ext_iff, him]

/-- **Theorem 1d (Vanishing Čech–Wilson Flux for Real Characters at `t = 0`)**:
For any real-entry cover projectors `P x` (`(P x).map star = P x`), every 3-patch Čech–Wilson
holonomy flux `Φ_{abc}(H_eff)` vanishes identically for `χ` real at `t = 0`. -/
theorem realChar_cechFlux_eq_zero {R E ι : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (S : Finset ℕ) (H_ord : Matrix (R ⊕ E) (R ⊕ E) ℂ) (T : ℕ → Matrix (R ⊕ E) (R ⊕ E) ℝ)
    (χ : ℕ → ℂ) (E0 : ℝ) (P : ι → Matrix R R ℂ)
    (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian)
    (hχ : ∀ p, (χ p).im = 0)
    (hD : IsUnit ((dirichletHam S H_ord T χ 0).submatrix Sum.inr Sum.inr - (E0 : ℂ) • 1))
    (hP : ∀ x, (P x).map star = P x) (a b c : ι) :
    let H := dirichletHam S H_ord T χ 0
    let Heff := schurHeff (H.submatrix Sum.inl Sum.inl) (H.submatrix Sum.inl Sum.inr)
      (H.submatrix Sum.inr Sum.inl) (H.submatrix Sum.inr Sum.inr) (E0 : ℂ)
    cechFlux P Heff a b c = 0 := by
  intro H Heff
  have hReal := (realChar_schurHeff_isReal S H_ord T χ E0 hOrdReal hOrdHerm hχ hD).1
  exact cechFlux_real_eq_zero
    (dirichlet_map_star_eq_ofReal_re Heff hReal)
    (fun x => dirichlet_map_star_eq_ofReal_re (P x) (hP x)) a b c

/-- **Theorem 1e (Vanishing Čech–Wilson Flux of the Cauchy PV Resolvent `G_η(E₀)` for Real
Characters at `t = 0`)**:
The Cauchy principal-value resolvent `G_η(E₀)` of `H_eff` for a real character at `t = 0` has
strictly real entries and zero Čech–Wilson flux on every patch triple `(a, b, c)`. -/
theorem realChar_pvResolvent_cechFlux_eq_zero {R E ι : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (S : Finset ℕ) (H_ord : Matrix (R ⊕ E) (R ⊕ E) ℂ) (T : ℕ → Matrix (R ⊕ E) (R ⊕ E) ℝ)
    (χ : ℕ → ℂ) (E0 η : ℝ) (hη : η ≠ 0) (P : ι → Matrix R R ℂ)
    (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian)
    (hχ : ∀ p, (χ p).im = 0)
    (hD : IsUnit ((dirichletHam S H_ord T χ 0).submatrix Sum.inr Sum.inr - (E0 : ℂ) • 1))
    (hP : ∀ x, (P x).map star = P x) (a b c : ι) :
    let H := dirichletHam S H_ord T χ 0
    let Heff := schurHeff (H.submatrix Sum.inl Sum.inl) (H.submatrix Sum.inl Sum.inr)
      (H.submatrix Sum.inr Sum.inl) (H.submatrix Sum.inr Sum.inr) (E0 : ℂ)
    let G := pvResolvent Heff E0 η
    G.map star = G ∧ cechFlux P G a b c = 0 := by
  intro H Heff G
  have hHeffReal : Heff.map star = Heff :=
    (realChar_schurHeff_isReal S H_ord T χ E0 hOrdReal hOrdHerm hχ hD).1
  have hHeffSymm : Heffᵀ = Heff :=
    (realChar_schurHeff_isReal S H_ord T χ E0 hOrdReal hOrdHerm hχ hD).2
  have hHeffHerm : Heff.IsHermitian := by
    change Heffᴴ = Heff
    calc
      Heffᴴ = (Heff.map star)ᵀ := rfl
      _ = Heffᵀ := by rw [hHeffReal]
      _ = Heff := hHeffSymm
  have hDenUnit : IsUnit (pvDenom Heff E0 η) := isUnit_pvDenom hHeffHerm E0 η hη
  have hDeltaReal : (Heff - (E0 : ℂ) • 1).map star = Heff - (E0 : ℂ) • 1 :=
    map_star_sub_real_smul_one Heff E0 hHeffReal
  have hDeltaSqReal :
      ((Heff - (E0 : ℂ) • 1) * (Heff - (E0 : ℂ) • 1)).map star =
        (Heff - (E0 : ℂ) • 1) * (Heff - (E0 : ℂ) • 1) := by
    rw [matrix_map_star_mul, hDeltaReal]
  have hDenReal : (pvDenom Heff E0 η).map star = pvDenom Heff E0 η :=
    map_star_add_real_smul_one ((Heff - (E0 : ℂ) • 1) * (Heff - (E0 : ℂ) • 1)) (η ^ 2) hDeltaSqReal
  have hDenInvReal : (pvDenom Heff E0 η)⁻¹.map star = (pvDenom Heff E0 η)⁻¹ :=
    inv_map_star_of_map_star_eq _ hDenUnit hDenReal
  have hGReal : G.map star = G := by
    unfold G pvResolvent pvDelta
    rw [matrix_map_star_mul, hDeltaReal, hDenInvReal]
  have hFlux : cechFlux P G a b c = 0 :=
    cechFlux_real_eq_zero
      (dirichlet_map_star_eq_ofReal_re G hGReal)
      (fun x => dirichlet_map_star_eq_ofReal_re (P x) (hP x)) a b c
  exact ⟨hGReal, hFlux⟩

lemma dirichletWeight_conj_neg (χ : ℕ → ℂ) (t : ℝ) (p : ℕ) :
    dirichletWeight (star ∘ χ) (-t) p = star (dirichletWeight χ t p) := by
  unfold dirichletWeight
  simp only [Function.comp_apply, RCLike.star_def, map_mul, ← Complex.exp_conj]
  congr 1
  congr 1
  simp only [map_neg, Complex.conj_I, Complex.conj_ofReal, Complex.ofReal_neg]
  ring

/-- **Theorem 2a (Conjugate-Character Height-Reversal Transpose Duality)**:
For every Dirichlet character `χ : ℕ → ℂ` and real height `t : ℝ`,
`H(χ̄, -t) = H(χ, t)ᵀ`. -/
theorem conjChar_negHeight_eq_transpose {V : Type*} [Fintype V] [DecidableEq V]
    (S : Finset ℕ) (H_ord : Matrix V V ℂ) (T : ℕ → Matrix V V ℝ)
    (χ : ℕ → ℂ) (t : ℝ) (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian) :
    dirichletHam S H_ord T (star ∘ χ) (-t) = (dirichletHam S H_ord T χ t)ᵀ := by
  have hOrdSymm : H_ordᵀ = H_ord := by
    calc
      H_ordᵀ = (H_ord.map star)ᵀ := by rw [hOrdReal]
      _ = H_ordᴴ := rfl
      _ = H_ord := hOrdHerm.eq
  unfold dirichletHam
  rw [Matrix.transpose_add, hOrdSymm, Matrix.transpose_sum]
  congr 1
  refine Finset.sum_congr rfl fun p _ => ?_
  rw [dirichletWeight_conj_neg, Matrix.transpose_add, Matrix.transpose_smul, Matrix.transpose_smul,
    star_star]
  have hT1 : (((T p).map Complex.ofReal)ᵀ) = ((T p)ᵀ).map Complex.ofReal := rfl
  have hT2 : ((((T p)ᵀ).map Complex.ofReal)ᵀ) = (T p).map Complex.ofReal := by
    ext i j
    simp [Matrix.transpose_apply]
  rw [hT1, hT2, add_comm]

/-- **Theorem 2b (Exact `t = 0` Conjugate-Character Transpose Duality)**:
At `t = 0`, `H(χ̄, 0) = H(χ, 0)ᵀ` identically, guaranteeing exact isospectrality of conjugate
pairs `(χ, χ̄)` on the critical-line crossover origin. -/
theorem conjChar_zeroHeight_eq_transpose {V : Type*} [Fintype V] [DecidableEq V]
    (S : Finset ℕ) (H_ord : Matrix V V ℂ) (T : ℕ → Matrix V V ℝ)
    (χ : ℕ → ℂ) (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian) :
    dirichletHam S H_ord T (star ∘ χ) 0 = (dirichletHam S H_ord T χ 0)ᵀ := by
  simpa using conjChar_negHeight_eq_transpose S H_ord T χ 0 hOrdReal hOrdHerm

/-- **Theorem 2c (Exact `t = 0` Schur `H_eff` Transpose Duality for Conjugate Characters)**:
Under any partition `V = R ⊕ E`, Schur reduction preserves `t = 0` conjugate transpose duality:
`H_eff(χ̄, 0) = H_eff(χ, 0)ᵀ`. -/
theorem conjChar_schurHeff_zeroHeight_eq_transpose {R E : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (S : Finset ℕ) (H_ord : Matrix (R ⊕ E) (R ⊕ E) ℂ) (T : ℕ → Matrix (R ⊕ E) (R ⊕ E) ℝ)
    (χ : ℕ → ℂ) (E0 : ℝ) (hOrdReal : H_ord.map star = H_ord) (hOrdHerm : H_ord.IsHermitian) :
    let H := dirichletHam S H_ord T χ 0
    let H' := dirichletHam S H_ord T (star ∘ χ) 0
    schurHeff (H'.submatrix Sum.inl Sum.inl) (H'.submatrix Sum.inl Sum.inr)
      (H'.submatrix Sum.inr Sum.inl) (H'.submatrix Sum.inr Sum.inr) (E0 : ℂ) =
      (schurHeff (H.submatrix Sum.inl Sum.inl) (H.submatrix Sum.inl Sum.inr)
        (H.submatrix Sum.inr Sum.inl) (H.submatrix Sum.inr Sum.inr) (E0 : ℂ))ᵀ := by
  intro H H'
  have hH' : H' = Hᵀ := conjChar_zeroHeight_eq_transpose S H_ord T χ hOrdReal hOrdHerm
  have hRR' : H'.submatrix Sum.inl Sum.inl = (H.submatrix Sum.inl Sum.inl)ᵀ := by
    ext i j; simp [hH', Matrix.submatrix_apply, Matrix.transpose_apply]
  have hRE' : H'.submatrix Sum.inl Sum.inr = (H.submatrix Sum.inr Sum.inl)ᵀ := by
    ext i j; simp [hH', Matrix.submatrix_apply, Matrix.transpose_apply]
  have hER' : H'.submatrix Sum.inr Sum.inl = (H.submatrix Sum.inl Sum.inr)ᵀ := by
    ext i j; simp [hH', Matrix.submatrix_apply, Matrix.transpose_apply]
  have hEE' : H'.submatrix Sum.inr Sum.inr = (H.submatrix Sum.inr Sum.inr)ᵀ := by
    ext i j; simp [hH', Matrix.submatrix_apply, Matrix.transpose_apply]
  unfold schurHeff schurSelfEnergy
  rw [hRR', hRE', hER', hEE']
  have hDenT :
      (H.submatrix Sum.inr Sum.inr)ᵀ - (E0 : ℂ) • (1 : Matrix E E ℂ) =
        (H.submatrix Sum.inr Sum.inr - (E0 : ℂ) • (1 : Matrix E E ℂ))ᵀ := by
    rw [Matrix.transpose_sub, Matrix.transpose_smul, Matrix.transpose_one]
  rw [hDenT, ← Matrix.transpose_nonsing_inv]
  rw [Matrix.transpose_sub, Matrix.transpose_mul, Matrix.transpose_mul, Matrix.mul_assoc]

end DirichletHamiltonian

/-! ### Group 3: Chebyshev Square-Step Coherence & Exact `QR* - NQR` Fourier Identity -/

section CooperonFourier

/-- **Theorem 3a (Constructive Chebyshev Square-Step Coherence for Real Characters)**:
Every real-valued Dirichlet character taking values in `{-1, 0, 1}` satisfies `(χ p)² ∈ {0, 1}`
and `0 ≤ (χ p)²` identically on two-step prime squares at `t = 0`. -/
theorem realChar_sq_nonneg (χ : ℕ → ℝ) (hχ : ∀ p, χ p = -1 ∨ χ p = 0 ∨ χ p = 1) (p : ℕ) :
    χ p * χ p = (if χ p = 0 then 0 else 1) ∧ 0 ≤ χ p ^ 2 := by
  rcases hχ p with h | h | h <;> simp [h]

/-- Exact finite Fourier synthesis over the `4` characters modulo `5`:
`C(d) = (1/4) ∑_{k=0}^3 Re(conj(i^{k d}) * O_k)`. -/
noncomputable def fourierObs4 (O : Fin 4 → ℝ) (d : Fin 4) : ℝ :=
  (1 / 4 : ℝ) * ∑ k : Fin 4, Complex.re (star (Complex.I ^ (k.1 * d.1)) * (O k : ℂ))

/-- **Theorem 3b (Exact `mod 5` `QR* - NQR` Principal-Canceling Fourier Identity)**:
Under conjugate symmetry `O 3 = O 1`, synthesizing the non-trivial quadratic residue `2 mod 5`
(`d = 2`) minus the quadratic non-residues (`d = 1, 3`) cancels the principal character `O 0`
identically and yields `(O 2 - O 1) / 2`. -/
theorem qrStar_sub_nqr_fourier_eq_mod5 (O : Fin 4 → ℝ) (hO3 : O 3 = O 1) :
    fourierObs4 O 2 = (O 0 + O 2 - 2 * O 1) / 4 ∧
      fourierObs4 O 1 = (O 0 - O 2) / 4 ∧
      fourierObs4 O 3 = (O 0 - O 2) / 4 ∧
      fourierObs4 O 2 - fourierObs4 O 1 = (O 2 - O 1) / 2 := by
  have hC2 : fourierObs4 O 2 = (O 0 + O 2 - 2 * O 1) / 4 := by
    unfold fourierObs4
    rw [Fin.sum_univ_four]
    simp only [Fin.val_zero, Fin.val_one, Fin.val_two, zero_mul, one_mul, Nat.mul_two,
      pow_zero, pow_succ]
    simp [hO3]
    ring
  have hC1 : fourierObs4 O 1 = (O 0 - O 2) / 4 := by
    unfold fourierObs4
    rw [Fin.sum_univ_four]
    simp only [Fin.val_zero, Fin.val_one, Fin.val_two, one_mul, mul_one,
      pow_zero, pow_succ]
    simp [hO3]
    ring
  have hC3 : fourierObs4 O 3 = (O 0 - O 2) / 4 := by
    unfold fourierObs4
    rw [Fin.sum_univ_four]
    have hp0 : Complex.I ^ (0 * 3) = 1 := by simp
    have hp1 : Complex.I ^ (1 * 3) = -Complex.I := by
      calc Complex.I ^ 3 = Complex.I ^ 2 * Complex.I := by ring
        _ = -Complex.I := by rw [Complex.I_sq]; ring
    have hp2 : Complex.I ^ (2 * 3) = -1 := by
      calc Complex.I ^ (2 * 3) = (Complex.I ^ 2) ^ 3 := by ring
        _ = -1 := by rw [Complex.I_sq]; norm_num
    have hp3 : Complex.I ^ (3 * 3) = Complex.I := by
      calc Complex.I ^ (3 * 3) = (Complex.I ^ 2) ^ 4 * Complex.I := by ring
        _ = Complex.I := by rw [Complex.I_sq]; norm_num
    change (1 / 4 : ℝ) *
      ((star (Complex.I ^ (0 * 3)) * (O 0 : ℂ)).re +
       (star (Complex.I ^ (1 * 3)) * (O 1 : ℂ)).re +
       (star (Complex.I ^ (2 * 3)) * (O 2 : ℂ)).re +
       (star (Complex.I ^ (3 * 3)) * (O 3 : ℂ)).re) = (O 0 - O 2) / 4
    rw [hp0, hp1, hp2, hp3]
    simp [hO3]
    ring
  refine ⟨hC2, hC1, hC3, ?_⟩
  linarith

/-- General cyclic finite Fourier transform of size `2m` at progression step `d`. -/
noncomputable def fourierObsGen (m : ℕ) (ζ : ℂ) (O : Fin (2 * m) → ℝ) (d : ℕ) : ℝ :=
  (1 / (2 * m : ℝ)) * ∑ k : Fin (2 * m), Complex.re (star (ζ ^ (k.1 * d)) * (O k : ℂ))

lemma re_sum_fin {α : Type*} [DecidableEq α] (s : Finset α) (f : α → ℂ) :
    (∑ x ∈ s, f x).re = ∑ x ∈ s, (f x).re := by
  induction s using Finset.induction with
  | empty => simp
  | @insert a s ha ih => simp [ha, ih]

lemma sum_range_pow_mul_sub_one (z : ℂ) (m : ℕ) :
    (∑ j ∈ Finset.range m, z ^ j) * (z - 1) = z ^ m - 1 := by
  induction m with
  | zero => simp
  | succ m ih =>
    rw [Finset.sum_range_succ, add_mul, ih, pow_succ]
    ring

lemma geom_even_sum_zero {m : ℕ} {z : ℂ} (hz1 : z ≠ 1) (hzm : z ^ m = 1) :
    ∑ j ∈ Finset.range m, z ^ j = 0 := by
  have h := sum_range_pow_mul_sub_one z m
  rw [hzm, sub_self] at h
  have hsub : z - 1 ≠ 0 := sub_ne_zero.mpr hz1
  exact mul_eq_zero.mp h |>.resolve_right hsub

/-- **Theorem 3c (General Cyclic `QR* - NQR` Orthogonality for Even Order `2m`, `m ≥ 2`)**:
For any primitive `2m`-th root `ζ` (`ζ^{2m} = 1`, `ζ^m = -1`, `ζ^{2k} ≠ 1` for `k ∉ {0, m}`),
subtracting the `NQR` odd-index average over `m` cosets from the `QR*` non-trivial even-index
average over `m - 1` cosets cancels the principal character `O 0` identically and isolates the
unique order-2 quadratic character `O m` minus the mean of the complex characters `k ≠ 0, m`. -/
theorem qrStar_sub_nqr_fourier_eq {m : ℕ} (hm : 2 ≤ m) (ζ : ℂ)
    (hζ_pow : ζ ^ (2 * m) = 1) (hζ_half : ζ ^ m = -1)
    (hζ_prim : ∀ k : ℕ, 0 < k → k < 2 * m → k ≠ m → ζ ^ (2 * k) ≠ 1)
    (O : Fin (2 * m) → ℝ) :
    ((1 / ((m : ℝ) - 1)) * ∑ j ∈ Finset.Ico 1 m, fourierObsGen m ζ O (2 * j)) -
      ((1 / (m : ℝ)) * ∑ j ∈ Finset.range m, fourierObsGen m ζ O (2 * j + 1)) =
      (1 / (m : ℝ)) *
        (O ⟨m, by omega⟩ -
          (1 / (2 * (m : ℝ) - 2)) *
            ∑ k ∈ Finset.univ.filter (fun k : Fin (2 * m) => k.1 ≠ 0 ∧ k.1 ≠ m), O k) := by
  have hm_pos : 0 < m := by omega
  have hm_ne : (m : ℝ) ≠ 0 := by exact_mod_cast hm_pos.ne'
  have hm_ge2_r : (2 : ℝ) ≤ (m : ℝ) := by exact_mod_cast hm
  have hm1_ne : (m : ℝ) - 1 ≠ 0 := by linarith
  have hm2_ne : (2 * (m : ℝ) - 2) ≠ 0 := by linarith
  have hstar_half : star (ζ ^ m) = -1 := by
    rw [hζ_half]
    simp
  have hsum_even_k : ∀ k : Fin (2 * m),
      (∑ j ∈ Finset.range m, star (ζ ^ (k.1 * (2 * j))) * (O k : ℂ)).re =
        if k.1 = 0 ∨ k.1 = m then (m : ℝ) * O k else 0 := by
    intro k
    have hpow : ∀ j : ℕ, star (ζ ^ (k.1 * (2 * j))) = (star (ζ ^ (2 * k.1))) ^ j := by
      intro j
      have harg : k.1 * (2 * j) = (2 * k.1) * j := by ring
      rw [harg, pow_mul, star_pow]
    have hfactor :
        (∑ j ∈ Finset.range m, star (ζ ^ (k.1 * (2 * j))) * (O k : ℂ)) =
          (∑ j ∈ Finset.range m, (star (ζ ^ (2 * k.1))) ^ j) * (O k : ℂ) := by
      rw [Finset.sum_mul]
      refine Finset.sum_congr rfl fun j _ => ?_
      rw [hpow]
    rw [hfactor]
    by_cases hk0 : k.1 = 0
    · simp [hk0]
    · by_cases hkm : k.1 = m
      · have h2m : ζ ^ (2 * m) = 1 := hζ_pow
        simp [hkm, h2m]
      · have hkpos : 0 < k.1 := Nat.pos_of_ne_zero hk0
        have hklt : k.1 < 2 * m := k.2
        have hne1 : ζ ^ (2 * k.1) ≠ 1 := hζ_prim k.1 hkpos hklt hkm
        have hzne1 : star (ζ ^ (2 * k.1)) ≠ 1 := by
          intro h
          apply hne1
          have h' := congrArg star h
          simpa using h'
        have hzm : (star (ζ ^ (2 * k.1))) ^ m = 1 := by
          rw [← star_pow, ← pow_mul]
          have harg : 2 * k.1 * m = (2 * m) * k.1 := by ring
          rw [harg, pow_mul, hζ_pow, one_pow, star_one]
        rw [geom_even_sum_zero hzne1 hzm, zero_mul, Complex.zero_re]
        simp [hk0, hkm]
  have hsum_odd_k : ∀ k : Fin (2 * m),
      (∑ j ∈ Finset.range m, star (ζ ^ (k.1 * (2 * j + 1))) * (O k : ℂ)).re =
        if k.1 = 0 then (m : ℝ) * O k else if k.1 = m then -((m : ℝ) * O k) else 0 := by
    intro k
    have hpow : ∀ j : ℕ,
        star (ζ ^ (k.1 * (2 * j + 1))) = star (ζ ^ k.1) * (star (ζ ^ (2 * k.1))) ^ j := by
      intro j
      have harg : k.1 * (2 * j + 1) = k.1 + (2 * k.1) * j := by ring
      rw [harg, pow_add, pow_mul, star_mul, mul_comm (star ((ζ ^ (2 * k.1)) ^ j)),
        star_pow (ζ ^ (2 * k.1)) j]
    have hfactor :
        (∑ j ∈ Finset.range m, star (ζ ^ (k.1 * (2 * j + 1))) * (O k : ℂ)) =
          (star (ζ ^ k.1) * (O k : ℂ)) * (∑ j ∈ Finset.range m, (star (ζ ^ (2 * k.1))) ^ j) := by
      rw [Finset.mul_sum]
      refine Finset.sum_congr rfl fun j _ => ?_
      rw [hpow]
      ring
    rw [hfactor]
    by_cases hk0 : k.1 = 0
    · simp [hk0]
      ring
    · by_cases hkm : k.1 = m
      · have hm_ne0 : m ≠ 0 := by omega
        rw [hkm, hζ_pow, hstar_half]
        simp [hm_ne0]
        ring
      · have hkpos : 0 < k.1 := Nat.pos_of_ne_zero hk0
        have hklt : k.1 < 2 * m := k.2
        have hne1 : ζ ^ (2 * k.1) ≠ 1 := hζ_prim k.1 hkpos hklt hkm
        have hzne1 : star (ζ ^ (2 * k.1)) ≠ 1 := by
          intro h
          apply hne1
          have h' := congrArg star h
          simpa using h'
        have hzm : (star (ζ ^ (2 * k.1))) ^ m = 1 := by
          rw [← star_pow, ← pow_mul]
          have harg : 2 * k.1 * m = (2 * m) * k.1 := by ring
          rw [harg, pow_mul, hζ_pow, one_pow, star_one]
        rw [geom_even_sum_zero hzne1 hzm, mul_zero, Complex.zero_re]
        simp [hk0, hkm]
  have hC0 : fourierObsGen m ζ O 0 = (1 / (2 * m : ℝ)) * ∑ k : Fin (2 * m), O k := by
    unfold fourierObsGen
    congr 1
    refine Finset.sum_congr rfl fun k _ => ?_
    simp
  have hEvenRange :
      ∑ j ∈ Finset.range m, fourierObsGen m ζ O (2 * j) =
        (1 / 2 : ℝ) * (O ⟨0, by omega⟩ + O ⟨m, by omega⟩) := by
    unfold fourierObsGen
    rw [← Finset.mul_sum, Finset.sum_comm]
    have hsplit :
        (∑ k : Fin (2 * m),
          ∑ j ∈ Finset.range m, (star (ζ ^ (k.1 * (2 * j))) * (O k : ℂ)).re) =
          (m : ℝ) * O ⟨0, by omega⟩ + (m : ℝ) * O ⟨m, by omega⟩ := by
      have hterm :
          (∑ k : Fin (2 * m),
            ∑ j ∈ Finset.range m, (star (ζ ^ (k.1 * (2 * j))) * (O k : ℂ)).re) =
            ∑ k : Fin (2 * m), if k.1 = 0 ∨ k.1 = m then (m : ℝ) * O k else 0 := by
        refine Finset.sum_congr rfl fun k _ => ?_
        rw [← re_sum_fin]
        exact hsum_even_k k
      rw [hterm]
      let k0 : Fin (2 * m) := ⟨0, by omega⟩
      let km : Fin (2 * m) := ⟨m, by omega⟩
      have hne0m : k0 ≠ km := by
        intro h
        have hv := congrArg Fin.val h
        change 0 = m at hv
        omega
      rw [← Finset.add_sum_erase _ _ (Finset.mem_univ k0)]
      have hm_in : km ∈ Finset.univ.erase k0 := Finset.mem_erase.mpr ⟨hne0m.symm, Finset.mem_univ _⟩
      rw [← Finset.add_sum_erase _ _ hm_in]
      have hzero :
          ∑ k ∈ (Finset.univ.erase k0).erase km,
            (if k.1 = 0 ∨ k.1 = m then (m : ℝ) * O k else 0) = 0 := by
        refine Finset.sum_eq_zero fun k hk => ?_
        have hkm' := (Finset.mem_erase.mp hk).1
        have hk0' := (Finset.mem_erase.mp (Finset.mem_erase.mp hk).2).1
        have hv1 : k.1 ≠ 0 := fun h => hk0' (Fin.ext h)
        have hv2 : k.1 ≠ m := fun h => hkm' (Fin.ext h)
        simp [hv1, hv2]
      simp [k0, km, hzero]
    rw [hsplit]
    field_simp [hm_ne]
  have hIco :
      ∑ j ∈ Finset.Ico 1 m, fourierObsGen m ζ O (2 * j) =
        ∑ j ∈ Finset.range m, fourierObsGen m ζ O (2 * j) - fourierObsGen m ζ O 0 := by
    have hsplit := Finset.sum_eq_sum_Ico_succ_bot hm_pos (fun j => fourierObsGen m ζ O (2 * j))
    rw [show Finset.Ico 0 m = Finset.range m from Nat.Ico_zero_eq_range m] at hsplit
    rw [Nat.mul_zero, zero_add] at hsplit
    linarith
  have hOddRange :
      ∑ j ∈ Finset.range m, fourierObsGen m ζ O (2 * j + 1) =
        (1 / 2 : ℝ) * (O ⟨0, by omega⟩ - O ⟨m, by omega⟩) := by
    unfold fourierObsGen
    rw [← Finset.mul_sum, Finset.sum_comm]
    have hsplit :
        (∑ k : Fin (2 * m),
          ∑ j ∈ Finset.range m, (star (ζ ^ (k.1 * (2 * j + 1))) * (O k : ℂ)).re) =
          (m : ℝ) * O ⟨0, by omega⟩ - (m : ℝ) * O ⟨m, by omega⟩ := by
      have hterm :
          (∑ k : Fin (2 * m),
            ∑ j ∈ Finset.range m, (star (ζ ^ (k.1 * (2 * j + 1))) * (O k : ℂ)).re) =
            ∑ k : Fin (2 * m),
              if k.1 = 0 then (m : ℝ) * O k else if k.1 = m then -((m : ℝ) * O k) else 0 := by
        refine Finset.sum_congr rfl fun k _ => ?_
        rw [← re_sum_fin]
        exact hsum_odd_k k
      rw [hterm]
      let k0 : Fin (2 * m) := ⟨0, by omega⟩
      let km : Fin (2 * m) := ⟨m, by omega⟩
      have hne0m : k0 ≠ km := by
        intro h
        have hv := congrArg Fin.val h
        change 0 = m at hv
        omega
      rw [← Finset.add_sum_erase _ _ (Finset.mem_univ k0)]
      have hm_in : km ∈ Finset.univ.erase k0 := Finset.mem_erase.mpr ⟨hne0m.symm, Finset.mem_univ _⟩
      rw [← Finset.add_sum_erase _ _ hm_in]
      have hzero :
          ∑ k ∈ (Finset.univ.erase k0).erase km,
            (if k.1 = 0 then (m : ℝ) * O k else if k.1 = m then -((m : ℝ) * O k) else 0) = 0 := by
        refine Finset.sum_eq_zero fun k hk => ?_
        have hkm' := (Finset.mem_erase.mp hk).1
        have hk0' := (Finset.mem_erase.mp (Finset.mem_erase.mp hk).2).1
        have hv1 : k.1 ≠ 0 := fun h => hk0' (Fin.ext h)
        have hv2 : k.1 ≠ m := fun h => hkm' (Fin.ext h)
        simp [hv1, hv2]
      have hm_ne_0 : km.1 ≠ 0 := by change m ≠ 0; omega
      simp [k0, km, hm_ne_0, hzero]
      ring
    rw [hsplit]
    field_simp [hm_ne]
  have hFullSum :
      ∑ k : Fin (2 * m), O k =
        O ⟨0, by omega⟩ + O ⟨m, by omega⟩ +
          ∑ k ∈ Finset.univ.filter (fun k : Fin (2 * m) => k.1 ≠ 0 ∧ k.1 ≠ m), O k := by
    let k0 : Fin (2 * m) := ⟨0, by omega⟩
    let km : Fin (2 * m) := ⟨m, by omega⟩
    have hne0m : k0 ≠ km := by
      intro h
      have hv := congrArg Fin.val h
      change 0 = m at hv
      omega
    have hfilter :
        Finset.univ.filter (fun k : Fin (2 * m) => k.1 ≠ 0 ∧ k.1 ≠ m) =
          (Finset.univ.erase k0).erase km := by
      ext k
      simp only [Finset.mem_filter, Finset.mem_univ, true_and, Finset.mem_erase]
      constructor
      · rintro ⟨hk0, hkm⟩
        exact ⟨fun h => hkm (congrArg Fin.val h), fun h => hk0 (congrArg Fin.val h), trivial⟩
      · rintro ⟨hkm, hk0, _⟩
        exact ⟨fun h => hk0 (Fin.ext h), fun h => hkm (Fin.ext h)⟩
    rw [hfilter, ← Finset.add_sum_erase _ _ (Finset.mem_univ k0)]
    have hm_in : km ∈ Finset.univ.erase k0 := Finset.mem_erase.mpr ⟨hne0m.symm, Finset.mem_univ _⟩
    rw [← Finset.add_sum_erase _ _ hm_in]
    simp only [k0, km]
    ring
  rw [hIco, hEvenRange, hOddRange, hC0, hFullSum]
  field_simp [hm_ne, hm1_ne, hm2_ne]
  ring

/-- **Theorem 3d (Canonical Exponential Root Instantiation of `QR* - NQR` Orthogonality)**:
Instantiates `qrStar_sub_nqr_fourier_eq` with `ζ = exp(2πi / 2m)` for any even order `2m` (`m ≥ 2`). -/
theorem qrStar_sub_nqr_fourier_exp {m : ℕ} (hm : 2 ≤ m) (O : Fin (2 * m) → ℝ) :
    let ζ := Complex.exp (2 * Real.pi * Complex.I / ((2 * m : ℕ) : ℂ))
    ((1 / ((m : ℝ) - 1)) * ∑ j ∈ Finset.Ico 1 m, fourierObsGen m ζ O (2 * j)) -
      ((1 / (m : ℝ)) * ∑ j ∈ Finset.range m, fourierObsGen m ζ O (2 * j + 1)) =
      (1 / (m : ℝ)) *
        (O ⟨m, by omega⟩ -
          (1 / (2 * (m : ℝ) - 2)) *
            ∑ k ∈ Finset.univ.filter (fun k : Fin (2 * m) => k.1 ≠ 0 ∧ k.1 ≠ m), O k) := by
  intro ζ
  have hm_ne_c : ((2 * m : ℕ) : ℂ) ≠ 0 := by exact_mod_cast (by omega : 2 * m ≠ 0)
  have hζ_pow : ζ ^ (2 * m) = 1 := by
    unfold ζ
    rw [← Complex.exp_nat_mul]
    have harg :
        ((2 * m : ℕ) : ℂ) * (2 * Real.pi * Complex.I / ((2 * m : ℕ) : ℂ)) =
          2 * Real.pi * Complex.I := by
      field_simp [hm_ne_c]
    rw [harg, Complex.exp_two_pi_mul_I]
  have hζ_half : ζ ^ m = -1 := by
    unfold ζ
    rw [← Complex.exp_nat_mul]
    have harg :
        (m : ℂ) * (2 * Real.pi * Complex.I / ((2 * m : ℕ) : ℂ)) = Real.pi * Complex.I := by
      push_cast
      have hm_c : (m : ℂ) ≠ 0 := by exact_mod_cast (by omega : m ≠ 0)
      field_simp [hm_c]
    rw [harg, Complex.exp_pi_mul_I]
  have hζ_prim : ∀ k : ℕ, 0 < k → k < 2 * m → k ≠ m → ζ ^ (2 * k) ≠ 1 := by
    intro k hk0 hklt hkm hpow
    unfold ζ at hpow
    rw [← Complex.exp_nat_mul, Complex.exp_eq_one_iff] at hpow
    rcases hpow with ⟨n, hn⟩
    have hpiI : (2 : ℂ) * Real.pi * Complex.I ≠ 0 := by
      simp [Real.pi_ne_zero, Complex.I_ne_zero]
    have hscaled : ((2 * k : ℕ) : ℂ) * (2 * Real.pi * Complex.I / ((2 * m : ℕ) : ℂ)) =
        (((2 * k : ℕ) : ℂ) / ((2 * m : ℕ) : ℂ)) * (2 * Real.pi * Complex.I) := by ring
    rw [hscaled] at hn
    have hratio : ((2 * k : ℕ) : ℂ) / ((2 * m : ℕ) : ℂ) = (n : ℂ) :=
      mul_right_cancel₀ hpiI hn
    have hmul_c : ((2 * k : ℕ) : ℂ) = (n : ℂ) * ((2 * m : ℕ) : ℂ) := by
      calc ((2 * k : ℕ) : ℂ) = (((2 * k : ℕ) : ℂ) / ((2 * m : ℕ) : ℂ)) * ((2 * m : ℕ) : ℂ) := by
            field_simp [hm_ne_c]
        _ = (n : ℂ) * ((2 * m : ℕ) : ℂ) := by rw [hratio]
    have hmul_r : (2 * k : ℝ) = (n : ℝ) * (2 * m : ℝ) := by
      have hre := congrArg Complex.re hmul_c
      simpa using hre
    have hk_eq : (k : ℝ) = (n : ℝ) * (m : ℝ) := by linarith
    have hm_r_pos : (0 : ℝ) < (m : ℝ) := by exact_mod_cast (by omega : 0 < m)
    have hk_pos : (0 : ℝ) < (k : ℝ) := by exact_mod_cast hk0
    have hk_lt_r : (k : ℝ) < 2 * (m : ℝ) := by exact_mod_cast hklt
    have hn_pos : (0 : ℤ) < n := by
      have : (0 : ℝ) < (n : ℝ) := by nlinarith
      exact_mod_cast this
    have hn_lt : n < 2 := by
      have : (n : ℝ) < 2 := by nlinarith
      exact_mod_cast this
    have hn1 : n = 1 := by omega
    rw [hn1, Int.cast_one, one_mul] at hk_eq
    have hkn : k = m := by exact_mod_cast hk_eq
    exact hkm hkn
  exact qrStar_sub_nqr_fourier_eq hm ζ hζ_pow hζ_half hζ_prim O

end CooperonFourier

/-! ### Group 4: Hard Progression Cut Purely-Multiplicative Arrest -/

section ProgressionArrest

/-- **Theorem 4a (Zero Additive `+1` Edges in Any Arithmetic Progression `q ≥ 2`)**:
No pair `(n, n + 1)` ever shares the same residue class modulo `q ≥ 2`. -/
theorem progression_no_unit_add_step (q : ℕ) (hq : 2 ≤ q) (n : ℕ) :
    n % q ≠ (n + 1) % q := by
  have h1 : 1 % q = 1 := Nat.mod_eq_of_lt (by omega)
  have hnext : (n + 1) % q = (n % q + 1) % q := by
    rw [Nat.add_mod, h1]
  rw [hnext]
  have hr : n % q < q := Nat.mod_lt n (by omega)
  by_cases hlt : n % q + 1 < q
  · rw [Nat.mod_eq_of_lt hlt]
    omega
  · have heq : n % q + 1 = q := by omega
    rw [heq, Nat.mod_self]
    omega

/-- **Theorem 4b (Purely-Multiplicative Progression Arrest)**:
Inside any coprime progression `(a mod q)` (`q ≥ 2`, `gcd(a, q) = 1`), multiplying by `p`
stays in the same progression `a mod q` iff `p ≡ 1 [MOD q]`. -/
theorem progression_mult_iff_one_mod (q a n p : ℕ) (ha : Nat.Coprime a q) (_hq : 2 ≤ q)
    (hn : n ≡ a [MOD q]) :
    (p * n) ≡ a [MOD q] ↔ p ≡ 1 [MOD q] := by
  have hnq : (n : ZMod q) = (a : ZMod q) := (ZMod.natCast_eq_natCast_iff n a q).mpr hn
  have haUnit : IsUnit (a : ZMod q) := (ZMod.isUnit_iff_coprime a q).mpr ha
  rcases haUnit with ⟨u, hu⟩
  constructor
  · intro hpn
    have hpnq : ((p * n : ℕ) : ZMod q) = (a : ZMod q) :=
      (ZMod.natCast_eq_natCast_iff (p * n) a q).mpr hpn
    push_cast at hpnq
    rw [hnq, ← hu] at hpnq
    have h1 : (p : ZMod q) * (u : ZMod q) = (1 : ZMod q) * (u : ZMod q) := by simpa using hpnq
    have h2 := congrArg (fun x : ZMod q => x * ((u⁻¹ : (ZMod q)ˣ) : ZMod q)) h1
    have hp1 : (p : ZMod q) = (1 : ZMod q) := by
      simpa [mul_assoc] using h2
    exact (ZMod.natCast_eq_natCast_iff p 1 q).mp (by simpa using hp1)
  · intro hp1
    have hpq : (p : ZMod q) = 1 := by
      simpa using (ZMod.natCast_eq_natCast_iff p 1 q).mpr hp1
    have hpnq : ((p * n : ℕ) : ZMod q) = (a : ZMod q) := by
      push_cast
      rw [hpq, hnq, one_mul]
    exact (ZMod.natCast_eq_natCast_iff (p * n) a q).mp hpnq

end ProgressionArrest

end IncommensurateCut.NTCarry
