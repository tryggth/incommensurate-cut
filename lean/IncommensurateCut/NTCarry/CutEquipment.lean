import IncommensurateCut.NTCarry.EquipmentCorollaries
import Mathlib.Algebra.Group.Subgroup.Lattice
import Mathlib.LinearAlgebra.Matrix.Block
import Mathlib.Tactic

/-!
# Algebraic Spine of the Traced Cut-Connection Equipment `E_Cut`

Formalizes the finite-dimensional block-matrix spine organizing Parts I–VI across five groups
(15 zero-`sorry` theorems):

1. **Herglotz Dissipative Passivity Floor Cleavage
   (`schur_mulVec_lift`, `schur_quadForm_eq_lift`, `schur_im_le_neg_eta`)**:
   Vertical Schur elimination preserves the quadratic form under harmonic lifting `w = (u, -M_EE⁻¹ M_ER u)`
   and strictly preserves any Herglotz passivity floor `Im(xᴴ M x) ≤ -η ‖x‖²` (`η ≥ 0`).
2. **Haynsworth Strict Vertical Schur Associativity
   (`isUnit_combined_ext_of_steps`, `schur_vertical_assoc`)**:
   Eliminating `E₂` followed by `E₁` on `(R ⊕ E₁) ⊕ E₂` equals eliminating `E₁ ⊕ E₂` in one step
   on `R ⊕ (E₁ ⊕ E₂)` via the explicit Banachiewicz block-LU factorization.
3. **Dual Cayley–Feedback vs. UHP Matched-Load Block Compression
   (`cayley_redheffer_feedback_eq`, `cayley_uhp_compression_eq`)**:
   On `U = cayleyUnitaryZ Δ 0 η = (ηI - iΔ)(ηI + iΔ)⁻¹`:
   - Closed lossless exterior loop (`ϕ_E = ψ_E`) yields the Redheffer / Joyal–Street–Verity unitary
     feedback trace `U_RR + U_RE (1 - U_EE)⁻¹ U_ER = cayleyUnitaryZ (Δ_RR - Δ_RE Δ_EE⁻¹ Δ_ER) 0 η`
     (valid when `Δ_EE` and `1 - U_EE` are invertible);
   - Absorbing matched exterior load (`ψ_E = 0`) yields unconditionally for all `η ≠ 0` the dissipative
     UHP block compression `U_RR = (ηI - i(Δ_RR - Σ_uhp))(ηI + i(Δ_RR - Σ_uhp))⁻¹`.
4. **Arity-2 Liouville Squaring, Meyer Stochastic Complement & Beck–Chevalley Defect
   (`modSqMat_one`, `modSqMat_rowSum_one`, `modSqMat_colSum_one`, `modSqMat_mul_defect`,
   `stochComplement_rowSum_one`, `beckChevalley_defect_rowSum_zero`)**:
   Elementwise modulus-squaring `|·|²` maps unitaries to doubly stochastic matrices with explicit
   off-diagonal interference defects, Meyer's stochastic complement preserves row sums `1`, and
   the trace-interchange Cooperon defect `Ξ_R` has identically zero row sums.
5. **Horizontal Resolvent Laxator & Simplicial Stabilizer Antitonicity
   (`resLink_comp_laxator`, `simplicialStabilizer_antitone`)**:
   Exact algebraic laxator for bare resolvent links and monotonic shrinking of simplex stabilizers.
-/

namespace IncommensurateCut.NTCarry

open Matrix IncommensurateCut IncommensurateCut.Conjecture4

/-! ### Shared Block-Matrix Helpers -/

section Helpers

private lemma mul_inv_of_isUnit_C {n : Type*} [Fintype n] [DecidableEq n]
    {A : Matrix n n ℂ} (hA : IsUnit A) : A * A⁻¹ = 1 :=
  Matrix.mul_nonsing_inv A ((Matrix.isUnit_iff_isUnit_det A).mp hA)

private lemma inv_mul_of_isUnit_C {n : Type*} [Fintype n] [DecidableEq n]
    {A : Matrix n n ℂ} (hA : IsUnit A) : A⁻¹ * A = 1 :=
  Matrix.nonsing_inv_mul A ((Matrix.isUnit_iff_isUnit_det A).mp hA)

private lemma inv_mul_of_isUnit_R {n : Type*} [Fintype n] [DecidableEq n]
    {A : Matrix n n ℝ} (hA : IsUnit A) : A⁻¹ * A = 1 :=
  Matrix.nonsing_inv_mul A ((Matrix.isUnit_iff_isUnit_det A).mp hA)

private lemma fromBlocks_mulVec_elim {R E : Type*} [Fintype R] [Fintype E]
    {K : Type*} [CommSemiring K]
    (A : Matrix R R K) (B : Matrix R E K) (C : Matrix E R K) (D : Matrix E E K)
    (u : R → K) (v : E → K) :
    (Matrix.fromBlocks A B C D).mulVec (Sum.elim u v) =
      Sum.elim (A.mulVec u + B.mulVec v) (C.mulVec u + D.mulVec v) := by
  ext x
  cases x with
  | inl r =>
    simp [Matrix.mulVec, dotProduct, Matrix.fromBlocks, Fintype.sum_sum_type]
  | inr e =>
    simp [Matrix.mulVec, dotProduct, Matrix.fromBlocks, Fintype.sum_sum_type]

private lemma star_elim_dotProduct_elim {R E : Type*} [Fintype R] [Fintype E]
    (u₁ u₂ : R → ℂ) (v₁ v₂ : E → ℂ) :
    star (Sum.elim u₁ v₁) ⬝ᵥ Sum.elim u₂ v₂ = (star u₁ ⬝ᵥ u₂) + (star v₁ ⬝ᵥ v₂) := by
  simp [dotProduct, Fintype.sum_sum_type]

private lemma dotProduct_star_self_re_nonneg_C {m : Type*} [Fintype m] (v : m → ℂ) :
    0 ≤ (star v ⬝ᵥ v).re := by
  have hsum : (star v ⬝ᵥ v).re = ∑ i : m, Complex.normSq (v i) := by
    simp only [dotProduct, Pi.star_apply, Complex.re_sum]
    refine Finset.sum_congr rfl fun i _ => ?_
    simp only [Complex.star_def, Complex.mul_re, Complex.conj_re, Complex.conj_im,
      Complex.normSq_apply]
    ring
  rw [hsum]
  exact Finset.sum_nonneg fun i _ => Complex.normSq_nonneg (v i)

private lemma isUnit_of_mulVec_eq_zero_C {n : Type*} [Fintype n] [DecidableEq n]
    {M : Matrix n n ℂ} (h : ∀ x : n → ℂ, M.mulVec x = 0 → x = 0) : IsUnit M := by
  have hinj : Function.Injective (Matrix.toLin' M) := by
    intro x y hxy
    have hsub : M.mulVec (x - y) = 0 := by
      rw [Matrix.mulVec_sub]
      exact sub_eq_zero.mpr hxy
    exact sub_eq_zero.mp (h (x - y) hsub)
  have hsurj : Function.Surjective (Matrix.toLin' M) :=
    LinearMap.injective_iff_surjective.mp hinj
  let e : (n → ℂ) ≃ₗ[ℂ] (n → ℂ) := LinearEquiv.ofBijective (Matrix.toLin' M) ⟨hinj, hsurj⟩
  let K : Matrix n n ℂ := LinearMap.toMatrix' e.symm.toLinearMap
  have hK : Matrix.toLin' K = e.symm.toLinearMap := LinearMap.toMatrix'.symm_apply_apply _
  have hMK : M * K = 1 := by
    apply LinearMap.toMatrix'.symm.injective
    change Matrix.toLin' (M * K) = Matrix.toLin' 1
    rw [Matrix.toLin'_mul, Matrix.toLin'_one]
    apply LinearMap.ext
    intro x
    rw [LinearMap.comp_apply, LinearMap.id_apply, hK]
    exact e.apply_symm_apply x
  have hKM : K * M = 1 := by
    apply LinearMap.toMatrix'.symm.injective
    change Matrix.toLin' (K * M) = Matrix.toLin' 1
    rw [Matrix.toLin'_mul, Matrix.toLin'_one]
    apply LinearMap.ext
    intro x
    rw [LinearMap.comp_apply, LinearMap.id_apply, hK]
    exact e.symm_apply_apply x
  exact ⟨⟨M, K, hMK, hKM⟩, rfl⟩

private lemma eq_of_mulVec_eq_C {m n : Type*} [Fintype n] [DecidableEq n]
    {A B : Matrix m n ℂ} (h : ∀ x : n → ℂ, A.mulVec x = B.mulVec x) : A = B := by
  ext i j
  have hj := congrFun (h (Pi.single j 1)) i
  simpa [Matrix.mulVec_single] using hj

end Helpers

/-! ### Group 1: Herglotz Dissipative Passivity Floor Cleavage -/

section HerglotzCleavage

variable {R E : Type*} [Fintype R] [Fintype E] [DecidableEq E]

/-- **Theorem 1a (Harmonic Schur Lift)**: For `w = (u, -M_EE⁻¹ M_ER u)`, the block matrix
`M = fromBlocks M_RR M_RE M_ER M_EE` maps `w` to `((M_RR - M_RE M_EE⁻¹ M_ER) u, 0)`. -/
theorem schur_mulVec_lift
    (MRR : Matrix R R ℂ) (MRE : Matrix R E ℂ) (MER : Matrix E R ℂ) (MEE : Matrix E E ℂ)
    (hEE : IsUnit MEE) (u : R → ℂ) :
    (Matrix.fromBlocks MRR MRE MER MEE).mulVec (Sum.elim u (-(MEE⁻¹).mulVec (MER.mulVec u))) =
      Sum.elim ((MRR - MRE * MEE⁻¹ * MER).mulVec u) 0 := by
  have hMEE_mul : MEE * MEE⁻¹ = 1 := mul_inv_of_isUnit_C hEE
  rw [fromBlocks_mulVec_elim]
  congr 1
  · rw [Matrix.mulVec_neg, Matrix.sub_mulVec, sub_eq_add_neg]
    congr 1
    rw [Matrix.mulVec_mulVec, Matrix.mulVec_mulVec, Matrix.mul_assoc]
  · rw [Matrix.mulVec_neg, Matrix.mulVec_mulVec, hMEE_mul, Matrix.one_mulVec, add_neg_cancel]

/-- **Theorem 1b (Quadratic-Form Conservation Under Schur Lift)**:
`wᴴ M w = uᴴ (M_RR - M_RE M_EE⁻¹ M_ER) u` for `w = (u, -M_EE⁻¹ M_ER u)`. -/
theorem schur_quadForm_eq_lift
    (MRR : Matrix R R ℂ) (MRE : Matrix R E ℂ) (MER : Matrix E R ℂ) (MEE : Matrix E E ℂ)
    (hEE : IsUnit MEE) (u : R → ℂ) :
    let v : E → ℂ := -(MEE⁻¹).mulVec (MER.mulVec u)
    let w : R ⊕ E → ℂ := Sum.elim u v
    star w ⬝ᵥ (Matrix.fromBlocks MRR MRE MER MEE).mulVec w =
      star u ⬝ᵥ (MRR - MRE * MEE⁻¹ * MER).mulVec u := by
  intro v w
  have hlift := schur_mulVec_lift MRR MRE MER MEE hEE u
  change star (Sum.elim u v) ⬝ᵥ (Matrix.fromBlocks MRR MRE MER MEE).mulVec (Sum.elim u v) = _
  rw [hlift, star_elim_dotProduct_elim, dotProduct_zero, add_zero]

/-- **Theorem 1c (Herglotz Passivity Floor Cleavage)**:
If `η ≥ 0` and `Im(xᴴ M x) ≤ -η ‖x‖²` for all `x : R ⊕ E → ℂ`, then the Schur complement
`S = M_RR - M_RE M_EE⁻¹ M_ER` inherits the exact same passivity floor `Im(uᴴ S u) ≤ -η ‖u‖²`. -/
theorem schur_im_le_neg_eta
    (MRR : Matrix R R ℂ) (MRE : Matrix R E ℂ) (MER : Matrix E R ℂ) (MEE : Matrix E E ℂ)
    (hEE : IsUnit MEE) {η : ℝ} (hη : 0 ≤ η)
    (hM : ∀ x : R ⊕ E → ℂ,
      (star x ⬝ᵥ (Matrix.fromBlocks MRR MRE MER MEE).mulVec x).im ≤ -η * (star x ⬝ᵥ x).re)
    (u : R → ℂ) :
    (star u ⬝ᵥ (MRR - MRE * MEE⁻¹ * MER).mulVec u).im ≤ -η * (star u ⬝ᵥ u).re := by
  let v : E → ℂ := -(MEE⁻¹).mulVec (MER.mulVec u)
  let w : R ⊕ E → ℂ := Sum.elim u v
  have hq : star w ⬝ᵥ (Matrix.fromBlocks MRR MRE MER MEE).mulVec w =
      star u ⬝ᵥ (MRR - MRE * MEE⁻¹ * MER).mulVec u :=
    schur_quadForm_eq_lift MRR MRE MER MEE hEE u
  have hw_bound := hM w
  rw [hq] at hw_bound
  have hnorm : (star w ⬝ᵥ w).re = (star u ⬝ᵥ u).re + (star v ⬝ᵥ v).re := by
    change (star (Sum.elim u v) ⬝ᵥ Sum.elim u v).re = _
    rw [star_elim_dotProduct_elim, Complex.add_re]
  rw [hnorm, mul_add] at hw_bound
  have hv_nn : 0 ≤ (star v ⬝ᵥ v).re := dotProduct_star_self_re_nonneg_C v
  have hηv : 0 ≤ η * (star v ⬝ᵥ v).re := mul_nonneg hη hv_nn
  linarith

end HerglotzCleavage

/-! ### Group 2: Haynsworth Strict Vertical Schur Associativity -/

section HaynsworthAssoc

/-- Horizontal row concatenation `[A, B] : Matrix R (E₁ ⊕ E₂) ℂ`. -/
def rowCat {A_t B_t C_t : Type*} (A : Matrix A_t B_t ℂ) (B : Matrix A_t C_t ℂ) :
    Matrix A_t (B_t ⊕ C_t) ℂ :=
  Matrix.of (fun r e => Sum.casesOn e (A r) (B r))

/-- Vertical column concatenation `[A; B] : Matrix (E₁ ⊕ E₂) R ℂ`. -/
def colCat {A_t B_t C_t : Type*} (A : Matrix A_t C_t ℂ) (B : Matrix B_t C_t ℂ) :
    Matrix (A_t ⊕ B_t) C_t ℂ :=
  Matrix.of (fun e c => Sum.casesOn e (fun a => A a c) (fun b => B b c))

private lemma rowCat_mul_fromBlocks {R E₁ E₂ : Type*} [Fintype E₁] [Fintype E₂]
    (A : Matrix R E₁ ℂ) (B : Matrix R E₂ ℂ)
    (X : Matrix E₁ E₁ ℂ) (Y : Matrix E₁ E₂ ℂ) (Z : Matrix E₂ E₁ ℂ) (W : Matrix E₂ E₂ ℂ) :
    rowCat A B * Matrix.fromBlocks X Y Z W = rowCat (A * X + B * Z) (A * Y + B * W) := by
  ext r e
  cases e with
  | inl e₁ =>
    simp [rowCat, Matrix.mul_apply, Matrix.fromBlocks, Fintype.sum_sum_type]
  | inr e₂ =>
    simp [rowCat, Matrix.mul_apply, Matrix.fromBlocks, Fintype.sum_sum_type]

private lemma fromBlocks_mul_colCat {R E₁ E₂ : Type*} [Fintype E₁] [Fintype E₂]
    (X : Matrix E₁ E₁ ℂ) (Y : Matrix E₁ E₂ ℂ) (Z : Matrix E₂ E₁ ℂ) (W : Matrix E₂ E₂ ℂ)
    (C : Matrix E₁ R ℂ) (D : Matrix E₂ R ℂ) :
    Matrix.fromBlocks X Y Z W * colCat C D = colCat (X * C + Y * D) (Z * C + W * D) := by
  ext e r
  cases e with
  | inl e₁ =>
    simp [colCat, Matrix.mul_apply, Matrix.fromBlocks, Fintype.sum_sum_type]
  | inr e₂ =>
    simp [colCat, Matrix.mul_apply, Matrix.fromBlocks, Fintype.sum_sum_type]

private lemma rowCat_mul_colCat {R E₁ E₂ : Type*} [Fintype E₁] [Fintype E₂]
    (A : Matrix R E₁ ℂ) (B : Matrix R E₂ ℂ) (C : Matrix E₁ R ℂ) (D : Matrix E₂ R ℂ) :
    rowCat A B * colCat C D = A * C + B * D := by
  ext r₁ r₂
  simp [rowCat, colCat, Matrix.mul_apply, Fintype.sum_sum_type]

private lemma colCat_mul_mat {A_t B_t C_t D_t : Type*} [Fintype C_t]
    (X : Matrix A_t C_t ℂ) (Y : Matrix B_t C_t ℂ) (K : Matrix C_t D_t ℂ) :
    colCat X Y * K = colCat (X * K) (Y * K) := by
  ext e d
  cases e <;> simp [colCat, Matrix.mul_apply]

private lemma colCat_mul_rowCat {A_t B_t C_t : Type*} [Fintype C_t]
    (X : Matrix A_t C_t ℂ) (Y : Matrix B_t C_t ℂ)
    (Z : Matrix C_t A_t ℂ) (W : Matrix C_t B_t ℂ) :
    colCat X Y * rowCat Z W = Matrix.fromBlocks (X * Z) (X * W) (Y * Z) (Y * W) := by
  ext x y
  cases x <;> cases y <;> simp [colCat, rowCat, Matrix.mul_apply, Matrix.fromBlocks]

/-- Explicit Banachiewicz inverse `R_mat * D_inv * L` of `fromBlocks M₁₁ M₁₂ M₂₁ M₂₂`. -/
private noncomputable def banachiewiczInv {E₁ E₂ : Type*}
    [Fintype E₁] [Fintype E₂] [DecidableEq E₁] [DecidableEq E₂]
    (M₁₁ : Matrix E₁ E₁ ℂ) (M₁₂ : Matrix E₁ E₂ ℂ)
    (M₂₁ : Matrix E₂ E₁ ℂ) (M₂₂ : Matrix E₂ E₂ ℂ) : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ :=
  let S₁₁ := M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁
  let L : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks 1 (-(M₁₂ * M₂₂⁻¹)) 0 1
  let R_mat : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks 1 0 (-(M₂₂⁻¹ * M₂₁)) 1
  let D_inv : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks S₁₁⁻¹ 0 0 M₂₂⁻¹
  R_mat * D_inv * L

private lemma fromBlocks_mul_banachiewiczInv {E₁ E₂ : Type*}
    [Fintype E₁] [Fintype E₂] [DecidableEq E₁] [DecidableEq E₂]
    (M₁₁ : Matrix E₁ E₁ ℂ) (M₁₂ : Matrix E₁ E₂ ℂ)
    (M₂₁ : Matrix E₂ E₁ ℂ) (M₂₂ : Matrix E₂ E₂ ℂ)
    (h₂₂ : IsUnit M₂₂) (hS₁₁ : IsUnit (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)) :
    Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ * banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ = 1 := by
  have h22_r : M₂₂ * M₂₂⁻¹ = 1 := mul_inv_of_isUnit_C h₂₂
  have hS_r : (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁) * (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)⁻¹ = 1 :=
    mul_inv_of_isUnit_C hS₁₁
  set S₁₁ := M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁
  let L : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks 1 (-(M₁₂ * M₂₂⁻¹)) 0 1
  let R_mat : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks 1 0 (-(M₂₂⁻¹ * M₂₁)) 1
  let D_inv : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks S₁₁⁻¹ 0 0 M₂₂⁻¹
  have hstep1 : Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ * R_mat = Matrix.fromBlocks S₁₁ M₁₂ 0 M₂₂ := by
    dsimp only [R_mat]
    rw [Matrix.fromBlocks_multiply]
    congr 1
    · rw [Matrix.mul_one, Matrix.mul_neg, ← sub_eq_add_neg, ← Matrix.mul_assoc]
    · rw [Matrix.mul_zero, Matrix.mul_one, zero_add]
    · rw [Matrix.mul_one, Matrix.mul_neg, ← Matrix.mul_assoc, h22_r, Matrix.one_mul, add_neg_cancel]
    · rw [Matrix.mul_zero, Matrix.mul_one, zero_add]
  have hstep2 : Matrix.fromBlocks S₁₁ M₁₂ 0 M₂₂ * D_inv =
      Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) (M₁₂ * M₂₂⁻¹) 0 (1 : Matrix E₂ E₂ ℂ) := by
    dsimp only [D_inv]
    rw [Matrix.fromBlocks_multiply]
    congr 1
    · rw [Matrix.mul_zero, add_zero, hS_r]
    · rw [Matrix.mul_zero, zero_add]
    · rw [Matrix.zero_mul, Matrix.mul_zero, add_zero]
    · rw [Matrix.zero_mul, zero_add, h22_r]
  have hstep3 : Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) (M₁₂ * M₂₂⁻¹) 0 (1 : Matrix E₂ E₂ ℂ) * L = 1 := by
    dsimp only [L]
    rw [Matrix.fromBlocks_multiply, ← Matrix.fromBlocks_one]
    congr 1
    · rw [Matrix.one_mul, Matrix.mul_zero, add_zero]
    · rw [Matrix.one_mul, Matrix.mul_one, neg_add_cancel]
    · rw [Matrix.zero_mul, Matrix.one_mul, add_zero]
    · rw [Matrix.zero_mul, Matrix.one_mul, zero_add]
  change Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ * (R_mat * D_inv * L) = 1
  calc
    Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ * (R_mat * D_inv * L)
        = ((Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ * R_mat) * D_inv) * L := by
            simp only [Matrix.mul_assoc]
    _ = (Matrix.fromBlocks S₁₁ M₁₂ 0 M₂₂ * D_inv) * L := by rw [hstep1]
    _ = Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) (M₁₂ * M₂₂⁻¹) 0 (1 : Matrix E₂ E₂ ℂ) * L := by
            rw [hstep2]
    _ = 1 := hstep3

private lemma banachiewiczInv_mul_fromBlocks {E₁ E₂ : Type*}
    [Fintype E₁] [Fintype E₂] [DecidableEq E₁] [DecidableEq E₂]
    (M₁₁ : Matrix E₁ E₁ ℂ) (M₁₂ : Matrix E₁ E₂ ℂ)
    (M₂₁ : Matrix E₂ E₁ ℂ) (M₂₂ : Matrix E₂ E₂ ℂ)
    (h₂₂ : IsUnit M₂₂) (hS₁₁ : IsUnit (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)) :
    banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ * Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ = 1 := by
  have h22_l : M₂₂⁻¹ * M₂₂ = 1 := inv_mul_of_isUnit_C h₂₂
  have hS_l : (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)⁻¹ * (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁) = 1 :=
    inv_mul_of_isUnit_C hS₁₁
  set S₁₁ := M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁
  let L : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks 1 (-(M₁₂ * M₂₂⁻¹)) 0 1
  let R_mat : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks 1 0 (-(M₂₂⁻¹ * M₂₁)) 1
  let D_inv : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ := Matrix.fromBlocks S₁₁⁻¹ 0 0 M₂₂⁻¹
  have hstep1 : L * Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ = Matrix.fromBlocks S₁₁ 0 M₂₁ M₂₂ := by
    dsimp only [L]
    rw [Matrix.fromBlocks_multiply]
    congr 1
    · rw [Matrix.one_mul, Matrix.neg_mul, ← sub_eq_add_neg]
    · rw [Matrix.one_mul, Matrix.neg_mul, Matrix.mul_assoc M₁₂ M₂₂⁻¹ M₂₂, h22_l, Matrix.mul_one,
        add_neg_cancel]
    · rw [Matrix.zero_mul, Matrix.one_mul, zero_add]
    · rw [Matrix.zero_mul, Matrix.one_mul, zero_add]
  have hstep2 : D_inv * Matrix.fromBlocks S₁₁ 0 M₂₁ M₂₂ =
      Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) 0 (M₂₂⁻¹ * M₂₁) (1 : Matrix E₂ E₂ ℂ) := by
    dsimp only [D_inv]
    rw [Matrix.fromBlocks_multiply]
    congr 1
    · rw [Matrix.zero_mul, add_zero, hS_l]
    · rw [Matrix.mul_zero, Matrix.zero_mul, add_zero]
    · rw [Matrix.zero_mul, zero_add]
    · rw [Matrix.zero_mul, zero_add, h22_l]
  have hstep3 : R_mat * Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) 0 (M₂₂⁻¹ * M₂₁) (1 : Matrix E₂ E₂ ℂ) = 1 := by
    dsimp only [R_mat]
    rw [Matrix.fromBlocks_multiply, ← Matrix.fromBlocks_one]
    congr 1
    · rw [Matrix.one_mul, Matrix.zero_mul, add_zero]
    · rw [Matrix.one_mul, Matrix.zero_mul, add_zero]
    · rw [Matrix.mul_one, Matrix.one_mul, neg_add_cancel]
    · rw [Matrix.mul_zero, Matrix.one_mul, zero_add]
  change (R_mat * D_inv * L) * Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ = 1
  calc
    (R_mat * D_inv * L) * Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂
        = R_mat * (D_inv * (L * Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)) := by
            simp only [Matrix.mul_assoc]
    _ = R_mat * (D_inv * Matrix.fromBlocks S₁₁ 0 M₂₁ M₂₂) := by rw [hstep1]
    _ = R_mat * Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) 0 (M₂₂⁻¹ * M₂₁) (1 : Matrix E₂ E₂ ℂ) := by
            rw [hstep2]
    _ = 1 := hstep3

/-- **Theorem 2a (Invertibility of Combined Exterior Block)**:
If `M₂₂` and the dressed intermediate Schur block `S₁₁ = M₁₁ - M₁₂ M₂₂⁻¹ M₂₁` are units,
then the combined exterior block `M_EE = fromBlocks M₁₁ M₁₂ M₂₁ M₂₂` is unconditionally a unit. -/
theorem isUnit_combined_ext_of_steps {E₁ E₂ : Type*}
    [Fintype E₁] [Fintype E₂] [DecidableEq E₁] [DecidableEq E₂]
    (M₁₁ : Matrix E₁ E₁ ℂ) (M₁₂ : Matrix E₁ E₂ ℂ)
    (M₂₁ : Matrix E₂ E₁ ℂ) (M₂₂ : Matrix E₂ E₂ ℂ)
    (h₂₂ : IsUnit M₂₂) (hS₁₁ : IsUnit (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)) :
    IsUnit (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂) :=
  ⟨⟨Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂,
    banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂,
    fromBlocks_mul_banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ h₂₂ hS₁₁,
    banachiewiczInv_mul_fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ h₂₂ hS₁₁⟩, rfl⟩

private lemma fromBlocks_inv_eq_banachiewiczInv {E₁ E₂ : Type*}
    [Fintype E₁] [Fintype E₂] [DecidableEq E₁] [DecidableEq E₂]
    (M₁₁ : Matrix E₁ E₁ ℂ) (M₁₂ : Matrix E₁ E₂ ℂ)
    (M₂₁ : Matrix E₂ E₁ ℂ) (M₂₂ : Matrix E₂ E₂ ℂ)
    (h₂₂ : IsUnit M₂₂) (hS₁₁ : IsUnit (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)) :
    (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)⁻¹ = banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ := by
  have hEE := isUnit_combined_ext_of_steps M₁₁ M₁₂ M₂₁ M₂₂ h₂₂ hS₁₁
  have hL := inv_mul_of_isUnit_C hEE
  have hR := fromBlocks_mul_banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ h₂₂ hS₁₁
  calc
    (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)⁻¹
        = (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)⁻¹ *
            (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂ * banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂) := by
            rw [hR, Matrix.mul_one]
    _ = ((Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)⁻¹ * Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂) *
            banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ := by rw [Matrix.mul_assoc]
    _ = banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ := by rw [hL, Matrix.one_mul]

/-- **Theorem 2b (Haynsworth Strict Vertical Schur Associativity)**:
Reassociating `M_left` on `(R ⊕ E₁) ⊕ E₂` to `M_right` on `R ⊕ (E₁ ⊕ E₂)` via `Equiv.sumAssoc`,
eliminating `E₂` followed by `E₁` equals eliminating `E₁ ⊕ E₂` in a single Schur step identically. -/
theorem schur_vertical_assoc {R E₁ E₂ : Type*}
    [Fintype E₁] [Fintype E₂] [DecidableEq E₁] [DecidableEq E₂]
    (M₀₀ : Matrix R R ℂ) (M₀₁ : Matrix R E₁ ℂ) (M₀₂ : Matrix R E₂ ℂ)
    (M₁₀ : Matrix E₁ R ℂ) (M₁₁ : Matrix E₁ E₁ ℂ) (M₁₂ : Matrix E₁ E₂ ℂ)
    (M₂₀ : Matrix E₂ R ℂ) (M₂₁ : Matrix E₂ E₁ ℂ) (M₂₂ : Matrix E₂ E₂ ℂ)
    (h₂₂ : IsUnit M₂₂) (hS₁₁ : IsUnit (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁)) :
    let M_left : Matrix ((R ⊕ E₁) ⊕ E₂) ((R ⊕ E₁) ⊕ E₂) ℂ :=
      Matrix.fromBlocks (Matrix.fromBlocks M₀₀ M₀₁ M₁₀ M₁₁)
        (colCat M₀₂ M₁₂) (rowCat M₂₀ M₂₁) M₂₂
    let M_right : Matrix (R ⊕ (E₁ ⊕ E₂)) (R ⊕ (E₁ ⊕ E₂)) ℂ :=
      Matrix.fromBlocks M₀₀ (rowCat M₀₁ M₀₂) (colCat M₁₀ M₂₀) (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)
    let S_step1 : Matrix (R ⊕ E₁) (R ⊕ E₁) ℂ :=
      Matrix.fromBlocks M₀₀ M₀₁ M₁₀ M₁₁ - colCat M₀₂ M₁₂ * M₂₂⁻¹ * rowCat M₂₀ M₂₁
    Matrix.reindex (Equiv.sumAssoc R E₁ E₂) (Equiv.sumAssoc R E₁ E₂) M_left = M_right ∧
      S_step1.toBlocks₁₁ - S_step1.toBlocks₁₂ * (S_step1.toBlocks₂₂)⁻¹ * S_step1.toBlocks₂₁ =
        M₀₀ - rowCat M₀₁ M₀₂ * (Matrix.fromBlocks M₁₁ M₁₂ M₂₁ M₂₂)⁻¹ * colCat M₁₀ M₂₀ := by
  intro M_left M_right S_step1
  constructor
  · ext x y
    rcases x with r | (e₁ | e₂) <;> rcases y with r' | (e₁' | e₂') <;>
      simp [M_left, M_right, rowCat, colCat, Matrix.fromBlocks, Equiv.sumAssoc]
  · have hstep1_blocks :
        S_step1 = Matrix.fromBlocks
          (M₀₀ - M₀₂ * M₂₂⁻¹ * M₂₀) (M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁)
          (M₁₀ - M₁₂ * M₂₂⁻¹ * M₂₀) (M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁) := by
      dsimp only [S_step1]
      rw [colCat_mul_mat, colCat_mul_rowCat]
      ext x y
      cases x <;> cases y <;> simp [Matrix.fromBlocks]
    rw [hstep1_blocks]
    simp only [Matrix.toBlocks_fromBlocks₁₁, Matrix.toBlocks_fromBlocks₁₂,
      Matrix.toBlocks_fromBlocks₂₁, Matrix.toBlocks_fromBlocks₂₂]
    rw [fromBlocks_inv_eq_banachiewiczInv M₁₁ M₁₂ M₂₁ M₂₂ h₂₂ hS₁₁]
    unfold banachiewiczInv
    set S₁₁ := M₁₁ - M₁₂ * M₂₂⁻¹ * M₂₁
    let L_mat : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ :=
      Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) (-(M₁₂ * M₂₂⁻¹)) 0 (1 : Matrix E₂ E₂ ℂ)
    let R_mat : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ :=
      Matrix.fromBlocks (1 : Matrix E₁ E₁ ℂ) 0 (-(M₂₂⁻¹ * M₂₁)) (1 : Matrix E₂ E₂ ℂ)
    let D_inv : Matrix (E₁ ⊕ E₂) (E₁ ⊕ E₂) ℂ :=
      Matrix.fromBlocks S₁₁⁻¹ 0 0 M₂₂⁻¹
    have hLcol : L_mat * colCat M₁₀ M₂₀ = colCat (M₁₀ - M₁₂ * M₂₂⁻¹ * M₂₀) M₂₀ := by
      dsimp only [L_mat]
      rw [fromBlocks_mul_colCat]
      simp only [Matrix.one_mul, Matrix.zero_mul, zero_add, Matrix.neg_mul, ← sub_eq_add_neg]
    have hRrow : rowCat M₀₁ M₀₂ * R_mat = rowCat (M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) M₀₂ := by
      dsimp only [R_mat]
      rw [rowCat_mul_fromBlocks]
      simp only [Matrix.mul_one, Matrix.mul_zero, zero_add, Matrix.mul_neg, ← sub_eq_add_neg,
        Matrix.mul_assoc]
    have hDrow : rowCat (M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) M₀₂ * D_inv =
        rowCat ((M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) * S₁₁⁻¹) (M₀₂ * M₂₂⁻¹) := by
      dsimp only [D_inv]
      rw [rowCat_mul_fromBlocks]
      simp only [Matrix.mul_zero, add_zero, zero_add]
    have hprod :
        rowCat M₀₁ M₀₂ * (R_mat * D_inv * L_mat) * colCat M₁₀ M₂₀ =
        (M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) * S₁₁⁻¹ * (M₁₀ - M₁₂ * M₂₂⁻¹ * M₂₀) + M₀₂ * M₂₂⁻¹ * M₂₀ := by
      calc
        rowCat M₀₁ M₀₂ * (R_mat * D_inv * L_mat) * colCat M₁₀ M₂₀
            = ((rowCat M₀₁ M₀₂ * R_mat) * D_inv) * (L_mat * colCat M₁₀ M₂₀) := by
              rw [Matrix.mul_assoc (rowCat M₀₁ M₀₂) (R_mat * D_inv * L_mat) (colCat M₁₀ M₂₀),
                Matrix.mul_assoc (R_mat * D_inv) L_mat (colCat M₁₀ M₂₀),
                ← Matrix.mul_assoc (rowCat M₀₁ M₀₂) (R_mat * D_inv) (L_mat * colCat M₁₀ M₂₀),
                ← Matrix.mul_assoc (rowCat M₀₁ M₀₂) R_mat D_inv]
        _ = rowCat ((M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) * S₁₁⁻¹) (M₀₂ * M₂₂⁻¹) *
              colCat (M₁₀ - M₁₂ * M₂₂⁻¹ * M₂₀) M₂₀ := by
              rw [hRrow, hDrow, hLcol]
        _ = (M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) * S₁₁⁻¹ * (M₁₀ - M₁₂ * M₂₂⁻¹ * M₂₀) + M₀₂ * M₂₂⁻¹ * M₂₀ := by
              rw [rowCat_mul_colCat]
    change M₀₀ - M₀₂ * M₂₂⁻¹ * M₂₀ -
        (M₀₁ - M₀₂ * M₂₂⁻¹ * M₂₁) * S₁₁⁻¹ * (M₁₀ - M₁₂ * M₂₂⁻¹ * M₂₀) =
      M₀₀ - rowCat M₀₁ M₀₂ * (R_mat * D_inv * L_mat) * colCat M₁₀ M₂₀
    rw [hprod]
    abel

end HaynsworthAssoc

/-! ### Group 3: Dual Cayley–Feedback vs. UHP Matched-Load Block Compression -/

section DualCayleyReduction

variable {R E : Type*} [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]

private lemma pvDelta_zero_eq {n : Type*} [DecidableEq n] (Δ : Matrix n n ℂ) :
    pvDelta Δ 0 = Δ := by
  simp [pvDelta]

private lemma isUnit_eta_add_I_mul_hermitian {n : Type*} [Fintype n] [DecidableEq n]
    {Δ : Matrix n n ℂ} (hΔ : Δ.IsHermitian) {η : ℝ} (hη : η ≠ 0) :
    IsUnit ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • Δ) := by
  let B : Matrix n n ℂ := (η : ℂ) • 1 + Complex.I • Δ
  let A : Matrix n n ℂ := (η : ℂ) • 1 - Complex.I • Δ
  let D : Matrix n n ℂ := pvDenom Δ 0 η
  have hD_unit : IsUnit D := isUnit_pvDenom hΔ 0 η hη
  have hDDinv : D * D⁻¹ = 1 := mul_inv_of_isUnit_C hD_unit
  have hDinvD : D⁻¹ * D = 1 := inv_mul_of_isUnit_C hD_unit
  have hBA : B * A = D := by
    dsimp only [B, A, D, pvDenom]
    rw [pvDelta_zero_eq]
    ext i j
    simp only [Matrix.add_mul, Matrix.mul_sub, Matrix.smul_mul, Matrix.mul_smul,
      Matrix.one_mul, Matrix.mul_one, Matrix.add_apply, Matrix.sub_apply, Matrix.smul_apply,
      smul_eq_mul, Complex.ofReal_pow]
    ring_nf
    rw [Complex.I_sq]
    ring
  have hAB : A * B = D := by
    dsimp only [B, A, D, pvDenom]
    rw [pvDelta_zero_eq]
    ext i j
    simp only [Matrix.sub_mul, Matrix.mul_add, Matrix.smul_mul, Matrix.mul_smul,
      Matrix.one_mul, Matrix.mul_one, Matrix.add_apply, Matrix.sub_apply, Matrix.smul_apply,
      smul_eq_mul, Complex.ofReal_pow]
    ring_nf
    rw [Complex.I_sq]
    ring
  have hcommΔ : Δ * D⁻¹ = D⁻¹ * Δ := by
    simpa [pvDelta_zero_eq] using pvDelta_comm_pvDenom_inv hΔ 0 η hη
  have hcommA : D⁻¹ * A = A * D⁻¹ := by
    dsimp only [A]
    simp only [Matrix.mul_sub, Matrix.sub_mul, Matrix.mul_smul, Matrix.smul_mul,
      Matrix.mul_one, Matrix.one_mul, hcommΔ]
  refine ⟨⟨B, A * D⁻¹, ?_, ?_⟩, rfl⟩
  · rw [← Matrix.mul_assoc, hBA, hDDinv]
  · rw [← hcommA, Matrix.mul_assoc, hAB, hDinvD]

private lemma cayleyUnitaryZ_zero_mul_add {n : Type*} [Fintype n] [DecidableEq n]
    {Δ : Matrix n n ℂ} (hΔ : Δ.IsHermitian) {η : ℝ} (hη : η ≠ 0) :
    cayleyUnitaryZ Δ 0 η * ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • Δ) =
      (η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • Δ := by
  have hU := cayleyUnitaryZ_eq_mul_inv hΔ 0 η hη
  rw [pvDelta_zero_eq] at hU
  have hB_unit := isUnit_eta_add_I_mul_hermitian hΔ hη
  rw [hU, Matrix.mul_assoc, inv_mul_of_isUnit_C hB_unit, Matrix.mul_one]

omit [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E] in
private lemma fromBlocks_isHermitian_blocks
    {ΔRR : Matrix R R ℂ} {ΔRE : Matrix R E ℂ} {ΔER : Matrix E R ℂ} {ΔEE : Matrix E E ℂ}
    (hΔ : (Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE).IsHermitian) :
    ΔRR.IsHermitian ∧ ΔEE.IsHermitian ∧ ΔER = ΔREᴴ := by
  have hconj := hΔ.eq
  rw [Matrix.fromBlocks_conjTranspose] at hconj
  refine ⟨?_, ?_, ?_⟩
  · rw [Matrix.IsHermitian]
    ext r₁ r₂
    exact congrArg (fun M : Matrix (R ⊕ E) (R ⊕ E) ℂ => M (Sum.inl r₁) (Sum.inl r₂)) hconj
  · rw [Matrix.IsHermitian]
    ext e₁ e₂
    exact congrArg (fun M : Matrix (R ⊕ E) (R ⊕ E) ℂ => M (Sum.inr e₁) (Sum.inr e₂)) hconj
  · ext e r
    exact (congrArg (fun M : Matrix (R ⊕ E) (R ⊕ E) ℂ => M (Sum.inr e) (Sum.inl r)) hconj).symm

/-- **Theorem 3a (Lossless Redheffer / Joyal–Street–Verity Unitary Feedback Trace)**:
On a Hermitian block Hamiltonian `Δ = fromBlocks Δ_RR Δ_RE Δ_ER Δ_EE` with `η ≠ 0`,
`IsUnit Δ_EE`, and `IsUnit (1 - U_EE)` (for `U = cayleyUnitaryZ Δ 0 η`), closing the exterior
port via the lossless loop `ϕ_E = ψ_E` yields the exact Cayley transform of the real-axis
Schur complement `Δ_eff = Δ_RR - Δ_RE Δ_EE⁻¹ Δ_ER`:
`U_RR + U_RE (1 - U_EE)⁻¹ U_ER = cayleyUnitaryZ Δ_eff 0 η`. -/
theorem cayley_redheffer_feedback_eq
    (ΔRR : Matrix R R ℂ) (ΔRE : Matrix R E ℂ) (ΔER : Matrix E R ℂ) (ΔEE : Matrix E E ℂ)
    (hΔ : (Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE).IsHermitian)
    {η : ℝ} (hη : η ≠ 0) (hΔEE : IsUnit ΔEE)
    (h1UEE : IsUnit (1 - (cayleyUnitaryZ (Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE) 0 η).toBlocks₂₂)) :
    let U := cayleyUnitaryZ (Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE) 0 η
    U.toBlocks₁₁ + U.toBlocks₁₂ * (1 - U.toBlocks₂₂)⁻¹ * U.toBlocks₂₁ =
      cayleyUnitaryZ (ΔRR - ΔRE * ΔEE⁻¹ * ΔER) 0 η := by
  intro U
  let Δ := Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE
  let Δ_eff := ΔRR - ΔRE * ΔEE⁻¹ * ΔER
  obtain ⟨hRR, hEE, hER⟩ := fromBlocks_isHermitian_blocks hΔ
  have hΔEE_inv_herm : (ΔEE⁻¹).IsHermitian := by
    rw [Matrix.IsHermitian]
    have hdet : IsUnit ΔEE.det := (Matrix.isUnit_iff_isUnit_det ΔEE).mp hΔEE
    have hmul : ΔEE * (ΔEE⁻¹)ᴴ = 1 := by
      calc
        ΔEE * (ΔEE⁻¹)ᴴ = ΔEEᴴ * (ΔEE⁻¹)ᴴ := by rw [hEE.eq]
        _ = (ΔEE⁻¹ * ΔEE)ᴴ := (Matrix.conjTranspose_mul _ _).symm
        _ = (1 : Matrix E E ℂ)ᴴ := by rw [Matrix.nonsing_inv_mul ΔEE hdet]
        _ = 1 := Matrix.conjTranspose_one
    calc
      (ΔEE⁻¹)ᴴ = (ΔEE⁻¹ * ΔEE) * (ΔEE⁻¹)ᴴ := by rw [Matrix.nonsing_inv_mul ΔEE hdet, Matrix.one_mul]
      _ = ΔEE⁻¹ * (ΔEE * (ΔEE⁻¹)ᴴ) := by rw [Matrix.mul_assoc]
      _ = ΔEE⁻¹ := by rw [hmul, Matrix.mul_one]
  have hΔeff_herm : Δ_eff.IsHermitian := by
    rw [Matrix.IsHermitian]
    dsimp only [Δ_eff]
    rw [Matrix.conjTranspose_sub, hRR.eq, Matrix.conjTranspose_mul, Matrix.conjTranspose_mul,
      hER, Matrix.conjTranspose_conjTranspose, hΔEE_inv_herm.eq, Matrix.mul_assoc]
  have hB_eff_unit : IsUnit ((η : ℂ) • (1 : Matrix R R ℂ) + Complex.I • Δ_eff) :=
    isUnit_eta_add_I_mul_hermitian hΔeff_herm hη
  have hU_eq : U * ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ) =
      (η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) - Complex.I • Δ :=
    cayleyUnitaryZ_zero_mul_add hΔ hη
  have hU_blocks : Matrix.fromBlocks U.toBlocks₁₁ U.toBlocks₁₂ U.toBlocks₂₁ U.toBlocks₂₂ = U :=
    Matrix.fromBlocks_toBlocks U
  have hmul_eq :
      (U.toBlocks₁₁ + U.toBlocks₁₂ * (1 - U.toBlocks₂₂)⁻¹ * U.toBlocks₂₁) *
        ((η : ℂ) • (1 : Matrix R R ℂ) + Complex.I • Δ_eff) =
      (η : ℂ) • (1 : Matrix R R ℂ) - Complex.I • Δ_eff := by
    apply eq_of_mulVec_eq_C
    intro wR
    let wE : E → ℂ := -(ΔEE⁻¹).mulVec (ΔER.mulVec wR)
    let w : R ⊕ E → ℂ := Sum.elim wR wE
    have hΔw : Δ.mulVec w = Sum.elim (Δ_eff.mulVec wR) 0 :=
      schur_mulVec_lift ΔRR ΔRE ΔER ΔEE hΔEE wR
    let ψR : R → ℂ := ((η : ℂ) • (1 : Matrix R R ℂ) + Complex.I • Δ_eff).mulVec wR
    let ϕR : R → ℂ := ((η : ℂ) • (1 : Matrix R R ℂ) - Complex.I • Δ_eff).mulVec wR
    let ψE : E → ℂ := (η : ℂ) • wE
    have hψ : (((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ).mulVec w) =
        Sum.elim ψR ψE := by
      rw [Matrix.add_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec, Matrix.smul_mulVec, hΔw]
      ext x
      cases x with
      | inl r =>
        simp [ψR, w, Matrix.add_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec]
      | inr e =>
        simp [ψE, w]
    have hϕ : (((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) - Complex.I • Δ).mulVec w) =
        Sum.elim ϕR ψE := by
      rw [Matrix.sub_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec, Matrix.smul_mulVec, hΔw]
      ext x
      cases x with
      | inl r =>
        simp [ϕR, w, Matrix.sub_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec]
      | inr e =>
        simp [ψE, w]
    have hUψ : U.mulVec (Sum.elim ψR ψE) = Sum.elim ϕR ψE := by
      rw [← hψ, Matrix.mulVec_mulVec, hU_eq, hϕ]
    rw [← hU_blocks, fromBlocks_mulVec_elim] at hUψ
    have hR_eq : U.toBlocks₁₁.mulVec ψR + U.toBlocks₁₂.mulVec ψE = ϕR := by
      ext r
      exact congrFun hUψ (Sum.inl r)
    have hE_eq : U.toBlocks₂₁.mulVec ψR + U.toBlocks₂₂.mulVec ψE = ψE := by
      ext e
      exact congrFun hUψ (Sum.inr e)
    have h1UEE_eq : (1 - U.toBlocks₂₂).mulVec ψE = U.toBlocks₂₁.mulVec ψR := by
      rw [Matrix.sub_mulVec, Matrix.one_mulVec]
      ext e
      have he := congrFun hE_eq e
      simp only [Pi.add_apply] at he
      simp only [Pi.sub_apply]
      linear_combination -he
    have hψE_sol : ψE = ((1 - U.toBlocks₂₂)⁻¹ * U.toBlocks₂₁).mulVec ψR := by
      have hinv := inv_mul_of_isUnit_C h1UEE
      calc
        ψE = ((1 - U.toBlocks₂₂)⁻¹ * (1 - U.toBlocks₂₂)).mulVec ψE := by
              rw [hinv, Matrix.one_mulVec]
        _ = (1 - U.toBlocks₂₂)⁻¹.mulVec ((1 - U.toBlocks₂₂).mulVec ψE) := by
              rw [Matrix.mulVec_mulVec]
        _ = (1 - U.toBlocks₂₂)⁻¹.mulVec (U.toBlocks₂₁.mulVec ψR) := by rw [h1UEE_eq]
        _ = ((1 - U.toBlocks₂₂)⁻¹ * U.toBlocks₂₁).mulVec ψR := by
              rw [Matrix.mulVec_mulVec]
    rw [← Matrix.mulVec_mulVec]
    change (U.toBlocks₁₁ + U.toBlocks₁₂ * (1 - U.toBlocks₂₂)⁻¹ * U.toBlocks₂₁).mulVec ψR = ϕR
    rw [Matrix.add_mulVec, Matrix.mul_assoc U.toBlocks₁₂, ← Matrix.mulVec_mulVec, ← hψE_sol, hR_eq]
  have hUeff := cayleyUnitaryZ_eq_mul_inv hΔeff_herm 0 η hη
  rw [pvDelta_zero_eq] at hUeff
  rw [hUeff]
  let LHS := U.toBlocks₁₁ + U.toBlocks₁₂ * (1 - U.toBlocks₂₂)⁻¹ * U.toBlocks₂₁
  let Beff := (η : ℂ) • (1 : Matrix R R ℂ) + Complex.I • Δ_eff
  change LHS = ((η : ℂ) • (1 : Matrix R R ℂ) - Complex.I • Δ_eff) * Beff⁻¹
  calc
    LHS = LHS * (Beff * Beff⁻¹) := by
          rw [mul_inv_of_isUnit_C hB_eff_unit, Matrix.mul_one]
    _ = (LHS * Beff) * Beff⁻¹ := (Matrix.mul_assoc LHS Beff Beff⁻¹).symm
    _ = ((η : ℂ) • (1 : Matrix R R ℂ) - Complex.I • Δ_eff) * Beff⁻¹ := by
          rw [hmul_eq]

/-- **Theorem 3b (Unconditional Dissipative UHP Matched-Load Block Compression)**:
For EVERY Hermitian block Hamiltonian `Δ = fromBlocks Δ_RR Δ_RE Δ_ER Δ_EE` and EVERY `η ≠ 0`,
imposing the absorbing matched-load exterior condition `ψ_E = 0` via `w_E = -R_uhp(Δ_EE, 0, η) Δ_ER w_R`
proves unconditionally that `B_uhp = η I + i (Δ_RR - Σ_uhp)` is invertible and that the upper-left
corner of `U = cayleyUnitaryZ Δ 0 η` equals the dissipative Cayley transform
`U_RR = (η I - i (Δ_RR - Σ_uhp)) (η I + i (Δ_RR - Σ_uhp))⁻¹`. -/
theorem cayley_uhp_compression_eq
    (ΔRR : Matrix R R ℂ) (ΔRE : Matrix R E ℂ) (ΔER : Matrix E R ℂ) (ΔEE : Matrix E E ℂ)
    (hΔ : (Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE).IsHermitian)
    {η : ℝ} (hη : η ≠ 0) :
    let U := cayleyUnitaryZ (Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE) 0 η
    let Sigma_uhp := ΔRE * uhpResolvent ΔEE 0 η * ΔER
    let A_uhp := (η : ℂ) • (1 : Matrix R R ℂ) - Complex.I • (ΔRR - Sigma_uhp)
    let B_uhp := (η : ℂ) • (1 : Matrix R R ℂ) + Complex.I • (ΔRR - Sigma_uhp)
    IsUnit B_uhp ∧ U.toBlocks₁₁ = A_uhp * B_uhp⁻¹ := by
  intro U Sigma_uhp A_uhp B_uhp
  let Δ := Matrix.fromBlocks ΔRR ΔRE ΔER ΔEE
  obtain ⟨_, hEE, _⟩ := fromBlocks_isHermitian_blocks hΔ
  have hRuhp : (ΔEE - (Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ)) * uhpResolvent ΔEE 0 η = 1 := by
    simpa using sub_uhp_mul_uhpResolvent hEE 0 η hη
  have hI_fac : Complex.I • (ΔEE - (Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ)) =
      (η : ℂ) • (1 : Matrix E E ℂ) + Complex.I • ΔEE := by
    ext e₁ e₂
    simp only [Matrix.smul_apply, Matrix.sub_apply, Matrix.add_apply, smul_eq_mul]
    ring_nf
    rw [Complex.I_sq]
    ring
  have hB_uhp_lift : ∀ wR : R → ℂ,
      let wE : E → ℂ := -(uhpResolvent ΔEE 0 η).mulVec (ΔER.mulVec wR)
      ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ).mulVec (Sum.elim wR wE) =
        Sum.elim (B_uhp.mulVec wR) 0 := by
    intro wR wE
    have hΔwR : (ΔRR.mulVec wR + ΔRE.mulVec wE) = (ΔRR - Sigma_uhp).mulVec wR := by
      dsimp only [wE, Sigma_uhp]
      rw [Matrix.mulVec_neg, Matrix.sub_mulVec, sub_eq_add_neg]
      congr 1
      rw [Matrix.mulVec_mulVec, Matrix.mulVec_mulVec, Matrix.mul_assoc]
    have hE_zero : (η : ℂ) • wE + Complex.I • (ΔER.mulVec wR + ΔEE.mulVec wE) = 0 := by
      have hlhs : (η : ℂ) • wE + Complex.I • (ΔER.mulVec wR + ΔEE.mulVec wE) =
          Complex.I • ΔER.mulVec wR +
            ((η : ℂ) • (1 : Matrix E E ℂ) + Complex.I • ΔEE).mulVec wE := by
        rw [Matrix.add_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec, Matrix.smul_mulVec, smul_add]
        abel
      rw [hlhs, ← hI_fac]
      dsimp only [wE]
      rw [Matrix.smul_mulVec, Matrix.mulVec_neg, Matrix.mulVec_mulVec, hRuhp, Matrix.one_mulVec,
        smul_neg, add_neg_cancel]
    rw [Matrix.add_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec, Matrix.smul_mulVec,
      fromBlocks_mulVec_elim]
    ext x
    cases x with
    | inl r =>
      have hr := congrFun hΔwR r
      simp only [Pi.add_apply, Pi.smul_apply, Sum.elim_inl] at hr ⊢
      change (η : ℂ) * wR r + Complex.I * (ΔRR.mulVec wR r + ΔRE.mulVec wE r) = B_uhp.mulVec wR r
      rw [hr]
      simp [B_uhp, Matrix.add_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec]
    | inr e =>
      have he := congrFun hE_zero e
      simp only [Pi.add_apply, Pi.smul_apply, Pi.zero_apply, Sum.elim_inr, smul_eq_mul] at he ⊢
      exact he
  have hB_uhp_unit : IsUnit B_uhp := by
    apply isUnit_of_mulVec_eq_zero_C
    intro wR hwR
    let wE : E → ℂ := -(uhpResolvent ΔEE 0 η).mulVec (ΔER.mulVec wR)
    have hψ0 : ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ).mulVec (Sum.elim wR wE) = 0 := by
      rw [hB_uhp_lift wR, hwR]
      ext x; cases x <;> rfl
    have hB_full := isUnit_eta_add_I_mul_hermitian hΔ hη
    have hw0 : Sum.elim wR wE = 0 := by
      calc
        Sum.elim wR wE
            = (((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ)⁻¹ *
                ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ)).mulVec (Sum.elim wR wE) := by
              rw [inv_mul_of_isUnit_C hB_full, Matrix.one_mulVec]
        _ = ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ)⁻¹.mulVec
              (((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ).mulVec (Sum.elim wR wE)) := by
              rw [Matrix.mulVec_mulVec]
        _ = 0 := by rw [hψ0, Matrix.mulVec_zero]
    ext r
    exact congrFun hw0 (Sum.inl r)
  have hU_eq : U * ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) + Complex.I • Δ) =
      (η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) - Complex.I • Δ :=
    cayleyUnitaryZ_zero_mul_add hΔ hη
  have hU_blocks : Matrix.fromBlocks U.toBlocks₁₁ U.toBlocks₁₂ U.toBlocks₂₁ U.toBlocks₂₂ = U :=
    Matrix.fromBlocks_toBlocks U
  have hURR_mul : U.toBlocks₁₁ * B_uhp = A_uhp := by
    apply eq_of_mulVec_eq_C
    intro wR
    let wE : E → ℂ := -(uhpResolvent ΔEE 0 η).mulVec (ΔER.mulVec wR)
    have hΔwR : (ΔRR.mulVec wR + ΔRE.mulVec wE) = (ΔRR - Sigma_uhp).mulVec wR := by
      dsimp only [wE, Sigma_uhp]
      rw [Matrix.mulVec_neg, Matrix.sub_mulVec, sub_eq_add_neg]
      congr 1
      rw [Matrix.mulVec_mulVec, Matrix.mulVec_mulVec, Matrix.mul_assoc]
    have hUψ : U.mulVec (Sum.elim (B_uhp.mulVec wR) 0) =
        ((η : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) - Complex.I • Δ).mulVec (Sum.elim wR wE) := by
      rw [← hB_uhp_lift wR, Matrix.mulVec_mulVec, hU_eq]
    rw [← hU_blocks, fromBlocks_mulVec_elim] at hUψ
    ext r
    have hr := congrFun hUψ (Sum.inl r)
    simp only [Sum.elim_inl, Matrix.mulVec_zero, add_zero] at hr
    rw [← Matrix.mulVec_mulVec, hr]
    rw [Matrix.sub_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec, Matrix.smul_mulVec,
      fromBlocks_mulVec_elim]
    have hΔr := congrFun hΔwR r
    simp only [Pi.sub_apply, Pi.add_apply, Pi.smul_apply, Sum.elim_inl] at hΔr ⊢
    change (η : ℂ) * wR r - Complex.I * (ΔRR.mulVec wR r + ΔRE.mulVec wE r) = A_uhp.mulVec wR r
    rw [hΔr]
    simp [A_uhp, Matrix.sub_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec]
  refine ⟨hB_uhp_unit, ?_⟩
  calc
    U.toBlocks₁₁ = U.toBlocks₁₁ * (B_uhp * B_uhp⁻¹) := by
          rw [mul_inv_of_isUnit_C hB_uhp_unit, Matrix.mul_one]
    _ = (U.toBlocks₁₁ * B_uhp) * B_uhp⁻¹ := (Matrix.mul_assoc U.toBlocks₁₁ B_uhp B_uhp⁻¹).symm
    _ = A_uhp * B_uhp⁻¹ := by rw [hURR_mul]

end DualCayleyReduction

/-! ### Group 4: Arity-2 Liouville Squaring, Meyer Stochastic Complement & Beck–Chevalley Defect -/

section LiouvilleStoch

/-- Elementwise modulus-squared real matrix `(modSqMat A)_{u, w} = |A_{u, w}|²`. -/
def modSqMat {V W : Type*} (A : Matrix V W ℂ) : Matrix V W ℝ :=
  Matrix.of (fun u w => Complex.normSq (A u w))

/-- C. D. Meyer's stochastic complement `P_RR + P_RE (I - P_EE)⁻¹ P_ER`. -/
noncomputable def stochComplement {R E : Type*} [Fintype E] [DecidableEq E]
    (PRR : Matrix R R ℝ) (PRE : Matrix R E ℝ) (PER : Matrix E R ℝ) (PEE : Matrix E E ℝ) :
    Matrix R R ℝ :=
  PRR + PRE * (1 - PEE)⁻¹ * PER

/-- **Theorem 4a**: `modSqMat` preserves the identity matrix. -/
theorem modSqMat_one {V : Type*} [DecidableEq V] :
    modSqMat (1 : Matrix V V ℂ) = (1 : Matrix V V ℝ) := by
  ext u v
  by_cases huv : u = v <;> simp [modSqMat, Matrix.one_apply, huv]

/-- **Theorem 4b**: Every right-unitary matrix (`U * Uᴴ = 1`) maps under `modSqMat` to a
row-stochastic matrix (`∑_v |U_{uv}|² = 1`). -/
theorem modSqMat_rowSum_one {V : Type*} [Fintype V] [DecidableEq V]
    {U : Matrix V V ℂ} (hU : U * Uᴴ = 1) (u : V) :
    ∑ v : V, modSqMat U u v = 1 := by
  have huu : (U * Uᴴ) u u = (1 : Matrix V V ℂ) u u := congrArg (fun M => M u u) hU
  have hre := congrArg Complex.re huu
  simp only [Matrix.mul_apply, Matrix.conjTranspose_apply, Matrix.one_apply_eq, Complex.one_re,
    Complex.re_sum] at hre
  rw [← hre]
  refine Finset.sum_congr rfl fun v _ => ?_
  simp only [modSqMat, Matrix.of_apply, Complex.star_def, Complex.mul_re, Complex.conj_re,
    Complex.conj_im, Complex.normSq_apply]
  ring

/-- **Theorem 4c**: Every left-unitary matrix (`Uᴴ * U = 1`) maps under `modSqMat` to a
column-stochastic matrix (`∑_u |U_{uv}|² = 1`). -/
theorem modSqMat_colSum_one {V : Type*} [Fintype V] [DecidableEq V]
    {U : Matrix V V ℂ} (hU : Uᴴ * U = 1) (v : V) :
    ∑ u : V, modSqMat U u v = 1 := by
  have hvv : (Uᴴ * U) v v = (1 : Matrix V V ℂ) v v := congrArg (fun M => M v v) hU
  have hre := congrArg Complex.re hvv
  simp only [Matrix.mul_apply, Matrix.conjTranspose_apply, Matrix.one_apply_eq, Complex.one_re,
    Complex.re_sum] at hre
  rw [← hre]
  refine Finset.sum_congr rfl fun u _ => ?_
  simp only [modSqMat, Matrix.of_apply, Complex.star_def, Complex.mul_re, Complex.conj_re,
    Complex.conj_im, Complex.normSq_apply]
  ring

/-- **Theorem 4d (Exact Liouville Interference Defect)**:
`| (A B)_{u, w} |² - (|A|² |B|²)_{u, w}` equals the exact sum of off-diagonal path-pair
interference cross terms `Re((A_{u v₁} B_{v₁ w}) * conj(A_{u v₂} B_{v₂ w}))`. -/
theorem modSqMat_mul_defect {U_t V W : Type*} [Fintype V] [DecidableEq V]
    (A : Matrix U_t V ℂ) (B : Matrix V W ℂ) (u : U_t) (w : W) :
    modSqMat (A * B) u w - (modSqMat A * modSqMat B) u w =
      ∑ v₁ : V, ∑ v₂ ∈ Finset.univ.erase v₁,
        ((A u v₁ * B v₁ w) * star (A u v₂ * B v₂ w)).re := by
  have hnsq : ∀ z : ℂ, Complex.normSq z = (z * star z).re := by
    intro z
    simp only [Complex.star_def, Complex.mul_re, Complex.conj_re, Complex.conj_im,
      Complex.normSq_apply]
    ring
  have h1 : modSqMat (A * B) u w =
      ∑ v₁ : V, ∑ v₂ : V, ((A u v₁ * B v₁ w) * star (A u v₂ * B v₂ w)).re := by
    simp only [modSqMat, Matrix.of_apply, Matrix.mul_apply, hnsq, star_sum,
      Finset.sum_mul, Finset.mul_sum, Complex.re_sum]
    rw [Finset.sum_comm]
  have h2 : (modSqMat A * modSqMat B) u w =
      ∑ v₁ : V, ((A u v₁ * B v₁ w) * star (A u v₁ * B v₁ w)).re := by
    simp only [Matrix.mul_apply, modSqMat, Matrix.of_apply]
    refine Finset.sum_congr rfl fun v₁ _ => ?_
    rw [← Complex.normSq_mul, hnsq]
  rw [h1, h2, ← Finset.sum_sub_distrib]
  refine Finset.sum_congr rfl fun v₁ _ => ?_
  have herase := Finset.add_sum_erase (Finset.univ : Finset V)
    (fun v₂ => ((A u v₁ * B v₁ w) * star (A u v₂ * B v₂ w)).re) (Finset.mem_univ v₁)
  linarith

/-- **Theorem 4e (Meyer Stochastic Complement Row-Sum Conservation)**:
If `P = fromBlocks P_RR P_RE P_ER P_EE` has all row sums equal to `1` and `1 - P_EE` is a unit,
then `stochComplement P_RR P_RE P_ER P_EE` has all row sums equal to `1`. -/
theorem stochComplement_rowSum_one {R E : Type*} [Fintype R] [Fintype E]
    [DecidableEq R] [DecidableEq E]
    (PRR : Matrix R R ℝ) (PRE : Matrix R E ℝ) (PER : Matrix E R ℝ) (PEE : Matrix E E ℝ)
    (hP : (Matrix.fromBlocks PRR PRE PER PEE).mulVec (fun _ => (1 : ℝ)) = fun _ => (1 : ℝ))
    (hEE : IsUnit (1 - PEE)) :
    (stochComplement PRR PRE PER PEE).mulVec (fun _ => (1 : ℝ)) = fun _ => (1 : ℝ) := by
  have helim : (fun _ : R ⊕ E => (1 : ℝ)) = Sum.elim (fun _ : R => (1 : ℝ)) (fun _ : E => (1 : ℝ)) := by
    ext x; cases x <;> rfl
  rw [helim, fromBlocks_mulVec_elim] at hP
  have hR_eq : PRR.mulVec (fun _ => (1 : ℝ)) + PRE.mulVec (fun _ => (1 : ℝ)) = fun _ => (1 : ℝ) := by
    ext r; exact congrFun hP (Sum.inl r)
  have hE_eq : PER.mulVec (fun _ => (1 : ℝ)) + PEE.mulVec (fun _ => (1 : ℝ)) = fun _ => (1 : ℝ) := by
    ext e; exact congrFun hP (Sum.inr e)
  have h1PEE : (1 - PEE).mulVec (fun _ => (1 : ℝ)) = PER.mulVec (fun _ => (1 : ℝ)) := by
    rw [Matrix.sub_mulVec, Matrix.one_mulVec]
    ext e
    have he := congrFun hE_eq e
    simp only [Pi.add_apply] at he
    simp only [Pi.sub_apply]
    linarith
  have h1E_sol : (fun _ : E => (1 : ℝ)) = ((1 - PEE)⁻¹ * PER).mulVec (fun _ => (1 : ℝ)) := by
    have hinv := inv_mul_of_isUnit_R hEE
    calc
      (fun _ : E => (1 : ℝ))
          = ((1 - PEE)⁻¹ * (1 - PEE)).mulVec (fun _ => (1 : ℝ)) := by
            rw [hinv, Matrix.one_mulVec]
      _ = (1 - PEE)⁻¹.mulVec ((1 - PEE).mulVec (fun _ => (1 : ℝ))) := by
            rw [Matrix.mulVec_mulVec]
      _ = (1 - PEE)⁻¹.mulVec (PER.mulVec (fun _ => (1 : ℝ))) := by rw [h1PEE]
      _ = ((1 - PEE)⁻¹ * PER).mulVec (fun _ => (1 : ℝ)) := by rw [Matrix.mulVec_mulVec]
  unfold stochComplement
  rw [Matrix.add_mulVec, Matrix.mul_assoc PRE, ← Matrix.mulVec_mulVec, ← h1E_sol, hR_eq]

/-- **Theorem 4f (Beck–Chevalley Trace-Interchange Defect Row-Sum Cancellation)**:
For a unitary `U = fromBlocks U_RR U_RE U_ER U_EE` whose Redheffer feedback reduction
`U_red = U_RR + U_RE (1 - U_EE)⁻¹ U_ER` is unitary (`U_red * U_redᴴ = 1`) and `1 - |U_EE|²` is
invertible, the Beck–Chevalley Cooperon defect `Ξ_R = |U_red|² - stochComplement(|U|²)` has
identically zero row sums (`Ξ_R · 1 = 0`). -/
theorem beckChevalley_defect_rowSum_zero {R E : Type*} [Fintype R] [Fintype E]
    [DecidableEq R] [DecidableEq E]
    (URR : Matrix R R ℂ) (URE : Matrix R E ℂ) (UER : Matrix E R ℂ) (UEE : Matrix E E ℂ)
    (hU : Matrix.fromBlocks URR URE UER UEE * (Matrix.fromBlocks URR URE UER UEE)ᴴ = 1)
    (_h1UEE : IsUnit (1 - UEE))
    (h1PEE : IsUnit (1 - modSqMat UEE))
    (hUred : (URR + URE * (1 - UEE)⁻¹ * UER) * (URR + URE * (1 - UEE)⁻¹ * UER)ᴴ = 1) :
    let U_red := URR + URE * (1 - UEE)⁻¹ * UER
    let Ξ_R := modSqMat U_red -
      stochComplement (modSqMat URR) (modSqMat URE) (modSqMat UER) (modSqMat UEE)
    Ξ_R.mulVec (fun _ => (1 : ℝ)) = 0 := by
  intro U_red Ξ_R
  have hmod_blocks :
      Matrix.fromBlocks (modSqMat URR) (modSqMat URE) (modSqMat UER) (modSqMat UEE) =
        modSqMat (Matrix.fromBlocks URR URE UER UEE) := by
    ext x y
    cases x <;> cases y <;> rfl
  have hP_ones :
      (Matrix.fromBlocks (modSqMat URR) (modSqMat URE) (modSqMat UER) (modSqMat UEE)).mulVec
        (fun _ => (1 : ℝ)) = fun _ => (1 : ℝ) := by
    rw [hmod_blocks]
    ext x
    simpa [Matrix.mulVec, dotProduct] using modSqMat_rowSum_one hU x
  have hstoch_ones := stochComplement_rowSum_one
    (modSqMat URR) (modSqMat URE) (modSqMat UER) (modSqMat UEE) hP_ones h1PEE
  have hred_ones : (modSqMat U_red).mulVec (fun _ => (1 : ℝ)) = fun _ => (1 : ℝ) := by
    ext r
    simpa [Matrix.mulVec, dotProduct] using modSqMat_rowSum_one hUred r
  dsimp only [Ξ_R]
  rw [Matrix.sub_mulVec, hred_ones, hstoch_ones, sub_self]

end LiouvilleStoch

/-! ### Group 5: Horizontal Resolvent Laxator & Simplicial Stabilizer Antitonicity -/

section HorizontalStructure

/-- **Theorem 5a (Horizontal Resolvent Link Laxator)**:
Exact algebraic difference between a direct resolvent link `V_bᴴ G V_a` and the factored
two-step link `(V_bᴴ G V_m)(V_mᴴ G V_a)` across an intermediate patch `P_m = V_m V_mᴴ`. -/
theorem resLink_comp_laxator {V A M_t B : Type*}
    [Fintype V] [Fintype M_t]
    (Va : Matrix V A ℂ) (Vm : Matrix V M_t ℂ) (Vb : Matrix V B ℂ) (G : Matrix V V ℂ) :
    (Vbᴴ * G * Va) - (Vbᴴ * G * Vm) * (Vmᴴ * G * Va) =
      Vbᴴ * (G - G * (Vm * Vmᴴ) * G) * Va := by
  simp only [Matrix.mul_sub, Matrix.sub_mul, Matrix.mul_assoc]

/-- **Theorem 5b (Simplicial Stabilizer Antitonicity)**:
Enlarging a simplex `σ₁ ⊆ σ₂` shrinks the joint cover stabilizer subgroup monotonically:
`⋂_{a ∈ σ₂} S_a ≤ ⋂_{a ∈ σ₁} S_a`. -/
theorem simplicialStabilizer_antitone {Γ ι : Type*} [Group Γ]
    (S : ι → Subgroup Γ) {σ₁ σ₂ : Finset ι} (h : σ₁ ⊆ σ₂) :
    (⨅ a ∈ σ₂, S a) ≤ (⨅ a ∈ σ₁, S a) := by
  exact biInf_mono h

end HorizontalStructure

end IncommensurateCut.NTCarry
