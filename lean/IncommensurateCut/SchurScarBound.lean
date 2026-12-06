import Mathlib.Analysis.Matrix.Spectrum
import Mathlib.LinearAlgebra.Matrix.Block
import Mathlib.LinearAlgebra.Matrix.NonsingularInverse
import Mathlib.Data.Matrix.Block

/-!
# Schur Eigenvector Lift, Block Resolvent Restriction, and Spectral Scar Bound

Formalizes Proposition 3.1a for finite block matrices
`H = Matrix.fromBlocks H_RR H_RE H_ER H_EE` with shifted exterior block `D = H_EE - E0 • 1`:
1. **Schur Eigenvector Lift Lemma**: Every eigenvector `v` of `H_eff = H_RR - H_RE * D⁻¹ * H_ER`
   lifts via `w = -(D⁻¹ * H_ER) *ᵥ v` to a vector `Sum.elim v w` satisfying
   `(H - E0 • 1) *ᵥ (Sum.elim v w) = Sum.elim ((lam - E0) • v) 0`.
2. **Block Resolvent Restriction Identity**: When `D`, `H - E0 • 1`, and `H_eff - E0 • 1` are
   invertible, the `R × R` upper-left block of `(H - E0 • 1)⁻¹` equals `(H_eff - E0 • 1)⁻¹`.
3. **Unconditional Spectral Scar Bound**: If `H` is Hermitian and every eigenvalue of `H` lies at
   distance at least `δ ≥ 0` from `E0 : ℝ`, then every eigenvalue `lam` of `H_eff` satisfies
   `δ ≤ ‖lam - (E0 : ℂ)‖` (and `δ ≤ |lam - E0|` for real `lam`).
-/

namespace IncommensurateCut

open Matrix

section SchurAlgebra

variable {R E : Type*} [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]

/-- Boundary Schur self-energy `Σ(E0) = H_RE * (H_EE - E0 • 1)⁻¹ * H_ER`. -/
noncomputable def schurSelfEnergy (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ)
    (H_EE : Matrix E E ℂ) (E0 : ℂ) : Matrix R R ℂ :=
  H_RE * (H_EE - E0 • (1 : Matrix E E ℂ))⁻¹ * H_ER

/-- Effective interior Hamiltonian `H_eff(E0) = H_RR - Σ(E0)`. -/
noncomputable def schurHeff (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ)
    (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ) (E0 : ℂ) : Matrix R R ℂ :=
  H_RR - schurSelfEnergy H_RE H_ER H_EE E0

omit [Fintype R] [Fintype E] in
/-- Block decomposition of the shifted full operator `H - E0 • 1`. -/
lemma fromBlocks_sub_smul_one (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ)
    (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ) (E0 : ℂ) :
    Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ) =
      Matrix.fromBlocks (H_RR - E0 • 1) H_RE H_ER (H_EE - E0 • 1) := by
  ext (i | i) (j | j) <;> simp [Matrix.one_apply]

/-- **Schur Eigenvector Lift Lemma**: An eigenvector `v` of `H_eff` with eigenvalue `lam` lifts
to `Sum.elim v w`, where `w = -(D⁻¹ * H_ER) *ᵥ v`, so that `(H - E0 • 1)` annihilates the exterior
block and scales the interior block by `lam - E0`. -/
theorem schur_eigenvector_lift
    (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ)
    (E0 lam : ℂ) (v : R → ℂ)
    (hD : IsUnit (H_EE - E0 • (1 : Matrix E E ℂ)))
    (hv : (schurHeff H_RR H_RE H_ER H_EE E0).mulVec v = lam • v) :
    (Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)).mulVec
      (Sum.elim v (-(((H_EE - E0 • (1 : Matrix E E ℂ))⁻¹ * H_ER).mulVec v))) =
      Sum.elim ((lam - E0) • v) 0 := by
  let D : Matrix E E ℂ := H_EE - E0 • (1 : Matrix E E ℂ)
  have hD_det : IsUnit D.det := (Matrix.isUnit_iff_isUnit_det D).mp hD
  have hDDinv : D * D⁻¹ = 1 := Matrix.mul_nonsing_inv D hD_det
  rw [fromBlocks_sub_smul_one, Matrix.fromBlocks_mulVec]
  simp only [Sum.elim_comp_inl, Sum.elim_comp_inr]
  congr 1
  · have htop : (H_RR - E0 • (1 : Matrix R R ℂ)).mulVec v +
        H_RE.mulVec (-((D⁻¹ * H_ER).mulVec v)) =
        (schurHeff H_RR H_RE H_ER H_EE E0).mulVec v - E0 • v := by
      simp only [schurHeff, schurSelfEnergy, D, Matrix.sub_mulVec, Matrix.smul_mulVec,
        Matrix.one_mulVec, Matrix.mulVec_neg, Matrix.mulVec_mulVec, Matrix.mul_assoc]
      abel
    rw [htop, hv, sub_smul]
  · have hbot : H_ER.mulVec v + D.mulVec (-((D⁻¹ * H_ER).mulVec v)) = 0 := by
      rw [Matrix.mulVec_neg, Matrix.mulVec_mulVec, ← Matrix.mul_assoc, hDDinv, Matrix.one_mul]
      abel
    exact hbot

/-- **Block Resolvent Restriction Identity**: When `D = H_EE - E0 • 1`, `H - E0 • 1`, and
`H_eff - E0 • 1` are all units, the `R × R` upper-left block of `(H - E0 • 1)⁻¹` equals
`(H_eff - E0 • 1)⁻¹`. -/
theorem block_resolvent_restriction
    (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ)
    (E0 : ℂ)
    (hD : IsUnit (H_EE - E0 • (1 : Matrix E E ℂ)))
    (hH : IsUnit (Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)))
    (hS : IsUnit (schurHeff H_RR H_RE H_ER H_EE E0 - E0 • (1 : Matrix R R ℂ))) :
    ((Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ))⁻¹).toBlocks₁₁ =
      (schurHeff H_RR H_RE H_ER H_EE E0 - E0 • (1 : Matrix R R ℂ))⁻¹ := by
  let A : Matrix R R ℂ := H_RR - E0 • 1
  let D : Matrix E E ℂ := H_EE - E0 • 1
  let S : Matrix R R ℂ := schurHeff H_RR H_RE H_ER H_EE E0 - E0 • 1
  let M : Matrix (R ⊕ E) (R ⊕ E) ℂ :=
    Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)
  have hM_eq : M = Matrix.fromBlocks A H_RE H_ER D := fromBlocks_sub_smul_one H_RR H_RE H_ER H_EE E0
  have hS_eq : A - H_RE * D⁻¹ * H_ER = S := by
    simp only [A, D, S, schurHeff, schurSelfEnergy]
    abel
  have hDDinv : D * D⁻¹ = 1 :=
    Matrix.mul_nonsing_inv D ((Matrix.isUnit_iff_isUnit_det D).mp hD)
  have hSSinv : S * S⁻¹ = 1 :=
    Matrix.mul_nonsing_inv S ((Matrix.isUnit_iff_isUnit_det S).mp hS)
  have hMMinv : M⁻¹ * M = 1 :=
    Matrix.nonsing_inv_mul M ((Matrix.isUnit_iff_isUnit_det M).mp hH)
  let N : Matrix (R ⊕ E) (R ⊕ E) ℂ :=
    Matrix.fromBlocks
      S⁻¹
      (-(S⁻¹ * H_RE * D⁻¹))
      (-(D⁻¹ * H_ER * S⁻¹))
      (D⁻¹ + D⁻¹ * H_ER * S⁻¹ * H_RE * D⁻¹)
  have hMN : M * N = 1 := by
    rw [hM_eq, ← Matrix.fromBlocks_one]
    simp only [N, Matrix.fromBlocks_multiply]
    congr 1
    · -- Top-left block: A * S⁻¹ + H_RE * (-(D⁻¹ * H_ER * S⁻¹)) = 1
      calc A * S⁻¹ + H_RE * -(D⁻¹ * H_ER * S⁻¹)
          = (A - H_RE * D⁻¹ * H_ER) * S⁻¹ := by
            rw [Matrix.mul_neg, ← sub_eq_add_neg, ← Matrix.mul_assoc, ← Matrix.mul_assoc,
              ← Matrix.sub_mul]
        _ = S * S⁻¹ := by rw [hS_eq]
        _ = 1 := hSSinv
    · -- Top-right block: A * (-(S⁻¹ * H_RE * D⁻¹)) + H_RE * (D⁻¹ + D⁻¹ * H_ER * S⁻¹ * H_RE * D⁻¹) = 0
      calc A * -(S⁻¹ * H_RE * D⁻¹) + H_RE * (D⁻¹ + D⁻¹ * H_ER * S⁻¹ * H_RE * D⁻¹)
          = H_RE * D⁻¹ - (A - H_RE * D⁻¹ * H_ER) * S⁻¹ * H_RE * D⁻¹ := by
            simp only [Matrix.mul_neg, Matrix.mul_add, Matrix.sub_mul, Matrix.mul_assoc]
            abel
        _ = H_RE * D⁻¹ - (S * S⁻¹) * H_RE * D⁻¹ := by rw [hS_eq]
        _ = H_RE * D⁻¹ - H_RE * D⁻¹ := by rw [hSSinv, Matrix.one_mul]
        _ = 0 := sub_self _
    · -- Bottom-left block: H_ER * S⁻¹ + D * (-(D⁻¹ * H_ER * S⁻¹)) = 0
      calc H_ER * S⁻¹ + D * -(D⁻¹ * H_ER * S⁻¹)
          = H_ER * S⁻¹ - (D * D⁻¹) * H_ER * S⁻¹ := by
            simp only [Matrix.mul_neg, Matrix.mul_assoc, sub_eq_add_neg]
        _ = H_ER * S⁻¹ - H_ER * S⁻¹ := by rw [hDDinv, Matrix.one_mul]
        _ = 0 := sub_self _
    · -- Bottom-right block: H_ER * (-(S⁻¹ * H_RE * D⁻¹)) + D * (D⁻¹ + D⁻¹ * H_ER * S⁻¹ * H_RE * D⁻¹) = 1
      calc H_ER * -(S⁻¹ * H_RE * D⁻¹) + D * (D⁻¹ + D⁻¹ * H_ER * S⁻¹ * H_RE * D⁻¹)
          = H_ER * -(S⁻¹ * H_RE * D⁻¹) + (D * D⁻¹ + (D * D⁻¹) * H_ER * S⁻¹ * H_RE * D⁻¹) := by
            simp only [Matrix.mul_add, Matrix.mul_assoc]
        _ = H_ER * -(S⁻¹ * H_RE * D⁻¹) + (1 + H_ER * S⁻¹ * H_RE * D⁻¹) := by
            rw [hDDinv, Matrix.one_mul]
        _ = 1 := by
            simp only [Matrix.mul_neg, Matrix.mul_assoc]
            abel
  have hMinv_eq : M⁻¹ = N := by
    calc M⁻¹ = M⁻¹ * (M * N) := by rw [hMN, Matrix.mul_one]
      _ = (M⁻¹ * M) * N := by rw [Matrix.mul_assoc]
      _ = N := by rw [hMMinv, Matrix.one_mul]
  change M⁻¹.toBlocks₁₁ = S⁻¹
  rw [hMinv_eq]
  rfl

/-- **Schur Complement Nonsingularity Deduction (Proposition 3.2, Part 1)**:
Invertibility of `H - E0 • 1` and `H_EE - E0 • 1` automatically implies invertibility of
`H_eff(E0) - E0 • 1` (eliminating `IsUnit (H_eff - E0 • 1)` as a separate hypothesis). -/
theorem isUnit_schurHeff_sub
    (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ)
    (E0 : ℂ)
    (hD : IsUnit (H_EE - E0 • (1 : Matrix E E ℂ)))
    (hH : IsUnit (Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ))) :
    IsUnit (schurHeff H_RR H_RE H_ER H_EE E0 - E0 • (1 : Matrix R R ℂ)) := by
  let S : Matrix R R ℂ := schurHeff H_RR H_RE H_ER H_EE E0 - E0 • (1 : Matrix R R ℂ)
  let M : Matrix (R ⊕ E) (R ⊕ E) ℂ :=
    Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)
  rw [← Matrix.mulVec_injective_iff_isUnit]
  intro u₁ u₂ hu
  have hsub : S.mulVec (u₁ - u₂) = 0 := by
    rw [Matrix.mulVec_sub, hu, sub_self]
  have hv : (schurHeff H_RR H_RE H_ER H_EE E0).mulVec (u₁ - u₂) = E0 • (u₁ - u₂) := by
    have h1 : (schurHeff H_RR H_RE H_ER H_EE E0).mulVec (u₁ - u₂) - E0 • (u₁ - u₂) = 0 := by
      simpa [S, Matrix.sub_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec] using hsub
    exact sub_eq_zero.mp h1
  let w : E → ℂ := -(((H_EE - E0 • (1 : Matrix E E ℂ))⁻¹ * H_ER).mulVec (u₁ - u₂))
  have hlift := schur_eigenvector_lift H_RR H_RE H_ER H_EE E0 E0 (u₁ - u₂) hD hv
  have hM0 : M.mulVec (Sum.elim (u₁ - u₂) w) = M.mulVec 0 := by
    rw [Matrix.mulVec_zero]
    have hzero : Sum.elim ((E0 - E0) • (u₁ - u₂)) (0 : E → ℂ) = 0 := by
      ext x
      cases x <;> simp
    simpa [M, w, hzero] using hlift
  have hinjM : Function.Injective M.mulVec := Matrix.mulVec_injective_iff_isUnit.mpr hH
  have helim0 : Sum.elim (u₁ - u₂) w = 0 := hinjM hM0
  funext r
  have hr : (u₁ - u₂) r = 0 := by
    have := congrFun helim0 (Sum.inl r)
    simpa using this
  exact sub_eq_zero.mp hr

/-- **Unconditional Block Resolvent Restriction Identity**:
Deduces `IsUnit (H_eff(E0) - E0 • 1)` automatically from `hD` and `hH` and equates the
`R × R` upper-left block of `(H - E0 • 1)⁻¹` to `(H_eff(E0) - E0 • 1)⁻¹`. -/
theorem block_resolvent_restriction_of_isUnit
    (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ)
    (E0 : ℂ)
    (hD : IsUnit (H_EE - E0 • (1 : Matrix E E ℂ)))
    (hH : IsUnit (Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ))) :
    ((Matrix.fromBlocks H_RR H_RE H_ER H_EE - E0 • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ))⁻¹).toBlocks₁₁ =
      (schurHeff H_RR H_RE H_ER H_EE E0 - E0 • (1 : Matrix R R ℂ))⁻¹ :=
  block_resolvent_restriction H_RR H_RE H_ER H_EE E0 hD hH
    (isUnit_schurHeff_sub H_RR H_RE H_ER H_EE E0 hD hH)

end SchurAlgebra

section SpectralScarBound

variable {R E : Type*} [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]

/-- **Unconditional Bulk Gap-Scar Theorem (Proposition 3.1a)**:
If the full block operator `H = fromBlocks H_RR H_RE H_ER H_EE` is Hermitian and every eigenvalue
of `H` lies at distance at least `δ ≥ 0` from `E0 : ℝ`, then every eigenvalue `lam` of the Schur
effective Hamiltonian `H_eff(E0)` satisfies `δ ≤ ‖lam - (E0 : ℂ)‖`. -/
theorem schur_spectral_scar_bound
    (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ)
    (hHerm : (Matrix.fromBlocks H_RR H_RE H_ER H_EE).IsHermitian)
    (E0 δ : ℝ) (hδ : 0 ≤ δ)
    (hD : IsUnit (H_EE - (E0 : ℂ) • (1 : Matrix E E ℂ)))
    (lam : ℂ) (v : R → ℂ) (hv_ne : v ≠ 0)
    (hv : (schurHeff H_RR H_RE H_ER H_EE (E0 : ℂ)).mulVec v = lam • v)
    (hgap : ∀ i : R ⊕ E, δ ≤ |hHerm.eigenvalues i - E0|) :
    δ ≤ ‖lam - (E0 : ℂ)‖ := by
  let H : Matrix (R ⊕ E) (R ⊕ E) ℂ := Matrix.fromBlocks H_RR H_RE H_ER H_EE
  let w : E → ℂ := -(((H_EE - (E0 : ℂ) • (1 : Matrix E E ℂ))⁻¹ * H_ER).mulVec v)
  let u_vec : R ⊕ E → ℂ := Sum.elim v w
  have hlift : (H - (E0 : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)).mulVec u_vec =
      Sum.elim ((lam - (E0 : ℂ)) • v) 0 :=
    schur_eigenvector_lift H_RR H_RE H_ER H_EE (E0 : ℂ) lam v hD hv
  let u : EuclideanSpace ℂ (R ⊕ E) := WithLp.toLp 2 u_vec
  let T : EuclideanSpace ℂ (R ⊕ E) →ₗ[ℂ] EuclideanSpace ℂ (R ⊕ E) :=
    Matrix.toEuclideanLin (H - (E0 : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ))
  let b : OrthonormalBasis (R ⊕ E) ℂ (EuclideanSpace ℂ (R ⊕ E)) := hHerm.eigenvectorBasis
  -- Action of T on each eigenvector basis element b i
  have hTb : ∀ i : R ⊕ E,
      T (b i) = ((hHerm.eigenvalues i - E0 : ℝ) : ℂ) • b i := by
    intro i
    apply PiLp.ext
    intro j
    have heig := hHerm.mulVec_eigenvectorBasis i
    have hmul : (H - (E0 : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)).mulVec ⇑(b i) =
        ((hHerm.eigenvalues i - E0 : ℝ) : ℂ) • ⇑(b i) := by
      rw [Matrix.sub_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec]
      change H *ᵥ ⇑(hHerm.eigenvectorBasis i) - (E0 : ℂ) • ⇑(hHerm.eigenvectorBasis i) = _
      rw [heig]
      ext k
      simp [b, sub_mul]
    change ((H - (E0 : ℂ) • (1 : Matrix (R ⊕ E) (R ⊕ E) ℂ)).mulVec ⇑(b i)) j =
      (((hHerm.eigenvalues i - E0 : ℝ) : ℂ) • b i) j
    rw [hmul]
    rfl
  -- Expand u and T u in the orthonormal eigenbasis b
  have hTu_eq : T u = ∑ i : R ⊕ E,
      (((hHerm.eigenvalues i - E0 : ℝ) : ℂ) * b.repr u i) • b i := by
    conv_lhs => rw [← b.sum_repr u]
    rw [map_sum]
    refine Finset.sum_congr rfl fun i _ => ?_
    rw [map_smul, hTb i, smul_smul, mul_comm]
  have hrepr_Tu : ∀ i : R ⊕ E,
      b.repr (T u) i = ((hHerm.eigenvalues i - E0 : ℝ) : ℂ) * b.repr u i := by
    intro i
    rw [hTu_eq, map_sum]
    cases i <;> simp [b.repr_self, Pi.single_apply]
  -- Spectral lower bound: δ^2 * ‖u‖^2 ≤ ‖T u‖^2
  have hnorm_u_sq : ‖u‖ ^ 2 = ∑ i : R ⊕ E, ‖b.repr u i‖ ^ 2 := by
    rw [← b.repr.norm_map u, EuclideanSpace.norm_sq_eq]
  have hnorm_Tu_sq : ‖T u‖ ^ 2 =
      ∑ i : R ⊕ E, |hHerm.eigenvalues i - E0| ^ 2 * ‖b.repr u i‖ ^ 2 := by
    rw [← b.repr.norm_map (T u), EuclideanSpace.norm_sq_eq]
    refine Finset.sum_congr rfl fun i _ => ?_
    rw [hrepr_Tu i, norm_mul, mul_pow, Complex.norm_real, Real.norm_eq_abs]
  have hspec_lb : δ ^ 2 * ‖u‖ ^ 2 ≤ ‖T u‖ ^ 2 := by
    rw [hnorm_u_sq, hnorm_Tu_sq, Finset.mul_sum]
    refine Finset.sum_le_sum fun i _ => ?_
    have hsq : δ ^ 2 ≤ |hHerm.eigenvalues i - E0| ^ 2 := by
      nlinarith [hgap i, abs_nonneg (hHerm.eigenvalues i - E0)]
    exact mul_le_mul_of_nonneg_right hsq (sq_nonneg _)
  -- Coordinate evaluation of ‖u‖^2 and ‖T u‖^2
  let S_v : ℝ := ∑ r : R, ‖v r‖ ^ 2
  have hu_ge_Sv : S_v ≤ ‖u‖ ^ 2 := by
    rw [EuclideanSpace.norm_sq_eq, Fintype.sum_sum_type]
    have hw_nonneg : 0 ≤ ∑ e : E, ‖w e‖ ^ 2 := Finset.sum_nonneg fun _ _ => sq_nonneg _
    simpa [S_v, u, u_vec] using le_add_of_nonneg_right (a := S_v) hw_nonneg
  have hTu_eq_Sv : ‖T u‖ ^ 2 = ‖lam - (E0 : ℂ)‖ ^ 2 * S_v := by
    have hTu_coord : T u = WithLp.toLp 2 (Sum.elim ((lam - (E0 : ℂ)) • v) 0) := by
      apply PiLp.ext
      intro j
      exact congrFun hlift j
    rw [hTu_coord, EuclideanSpace.norm_sq_eq, Fintype.sum_sum_type]
    simp only [Sum.elim_inl, Sum.elim_inr, Pi.smul_apply, smul_eq_mul, Pi.zero_apply,
      norm_zero, ne_eq, OfNat.ofNat_ne_zero, not_false_eq_true, zero_pow, Finset.sum_const_zero,
      add_zero, norm_mul, mul_pow, ← Finset.mul_sum]
    rfl
  -- Strict positivity of S_v from v ≠ 0
  have hSv_pos : 0 < S_v := by
    have hex : ∃ r : R, v r ≠ 0 := by
      by_contra hall
      push Not at hall
      exact hv_ne (funext hall)
    obtain ⟨r0, hr0⟩ := hex
    have hterm : 0 < ‖v r0‖ ^ 2 := sq_pos_of_pos (norm_pos_iff.mpr hr0)
    exact Finset.sum_pos' (fun r _ => sq_nonneg (‖v r‖)) ⟨r0, Finset.mem_univ r0, hterm⟩
  -- Combine inequalities and cancel S_v > 0
  have hsq_le : δ ^ 2 * S_v ≤ ‖lam - (E0 : ℂ)‖ ^ 2 * S_v := by
    calc δ ^ 2 * S_v ≤ δ ^ 2 * ‖u‖ ^ 2 := mul_le_mul_of_nonneg_left hu_ge_Sv (sq_nonneg δ)
      _ ≤ ‖T u‖ ^ 2 := hspec_lb
      _ = ‖lam - (E0 : ℂ)‖ ^ 2 * S_v := hTu_eq_Sv
  have hsq : δ ^ 2 ≤ ‖lam - (E0 : ℂ)‖ ^ 2 := le_of_mul_le_mul_right hsq_le hSv_pos
  nlinarith [norm_nonneg (lam - (E0 : ℂ))]

/-- Real-eigenvalue corollary of Proposition 3.1a: for any real eigenvalue `lam : ℝ` of `H_eff`,
`δ ≤ |lam - E0|`. -/
theorem schur_spectral_scar_bound_real
    (H_RR : Matrix R R ℂ) (H_RE : Matrix R E ℂ) (H_ER : Matrix E R ℂ) (H_EE : Matrix E E ℂ)
    (hHerm : (Matrix.fromBlocks H_RR H_RE H_ER H_EE).IsHermitian)
    (E0 δ lam : ℝ) (hδ : 0 ≤ δ)
    (hD : IsUnit (H_EE - (E0 : ℂ) • (1 : Matrix E E ℂ)))
    (v : R → ℂ) (hv_ne : v ≠ 0)
    (hv : (schurHeff H_RR H_RE H_ER H_EE (E0 : ℂ)).mulVec v = (lam : ℂ) • v)
    (hgap : ∀ i : R ⊕ E, δ ≤ |hHerm.eigenvalues i - E0|) :
    δ ≤ |lam - E0| := by
  have h := schur_spectral_scar_bound H_RR H_RE H_ER H_EE hHerm E0 δ hδ hD (lam : ℂ) v hv_ne hv hgap
  have hnorm : ‖(lam : ℂ) - (E0 : ℂ)‖ = |lam - E0| := by
    rw [← Complex.ofReal_sub, Complex.norm_real, Real.norm_eq_abs]
  rwa [hnorm] at h

end SpectralScarBound

end IncommensurateCut
