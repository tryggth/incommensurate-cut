import Mathlib.LinearAlgebra.Matrix.NonsingularInverse
import Mathlib.LinearAlgebra.Matrix.Hermitian
import Mathlib.NumberTheory.Zsqrtd.GaussianInt
import Mathlib.Data.Complex.Basic
import Mathlib.Tactic

/-!
# Unconditional Cayley Unitarity & Resolvent Contractivity

For any finite Hermitian matrix `H : Matrix n n ℂ` (`Hᴴ = H`) and any real time step `τ : ℝ`:
1. **Pythagorean Norm Identity**:
   `‖(1 ± iτH) v‖² = ‖v‖² + τ² ‖H v‖²` for every `v : n → ℂ`.
2. **Unconditional Invertibility**:
   `1 + iτH` and `1 - iτH` are units (`IsUnit`) for ALL `τ : ℝ` (zero spectral-gap assumption).
3. **Resolvent Contractivity**:
   `‖(1 ± iτH)⁻¹ w‖² ≤ ‖w‖²` for every `w : n → ℂ`.
4. **Cayley Unitarity**:
   `U_τ := (1 - iτH) * (1 + iτH)⁻¹` satisfies `U_τᴴ * U_τ = 1` and `U_τ * U_τᴴ = 1`.
5. **Gaussian-Integer Specialization**:
   For any Hermitian Gaussian-integer matrix `A : Matrix n n GaussianInt` lifted to `ℂ` at
   `τ = 1 / 2`, `cayleyUnitary (A.map GaussianInt.toComplex) (1 / 2)` is strictly unitary.
-/

namespace IncommensurateCut.Conjecture2

open Matrix

section CayleyUnitarity

variable {n : Type*} [Fintype n] [DecidableEq n]

omit [DecidableEq n] in
/-- Real part of `star v ⬝ᵥ v` equals `∑ i, ((v i).re ^ 2 + (v i).im ^ 2)`. -/
lemma dotProduct_star_self_re (v : n → ℂ) :
    (star v ⬝ᵥ v).re = ∑ i : n, ((v i).re ^ 2 + (v i).im ^ 2) := by
  simp only [dotProduct, Pi.star_apply, Complex.re_sum, RCLike.star_def, Complex.mul_re,
    Complex.conj_re, Complex.conj_im]
  refine Finset.sum_congr rfl fun i _ => ?_
  ring

omit [DecidableEq n] in
/-- The Hermitian squared norm `(star v ⬝ᵥ v).re` is always nonnegative. -/
lemma dotProduct_star_self_re_nonneg (v : n → ℂ) :
    0 ≤ (star v ⬝ᵥ v).re := by
  rw [dotProduct_star_self_re]
  exact Finset.sum_nonneg fun i _ => by positivity

omit [DecidableEq n] in
/-- The Hermitian squared norm `(star v ⬝ᵥ v).re` vanishes iff `v = 0`. -/
lemma dotProduct_star_self_re_eq_zero_iff (v : n → ℂ) :
    (star v ⬝ᵥ v).re = 0 ↔ v = 0 := by
  constructor
  · intro h
    rw [dotProduct_star_self_re] at h
    have hall : ∀ i ∈ (Finset.univ : Finset n), (v i).re ^ 2 + (v i).im ^ 2 = 0 :=
      (Finset.sum_eq_zero_iff_of_nonneg (fun i _ => by positivity)).mp h
    funext i
    have hi := hall i (Finset.mem_univ i)
    have hre : (v i).re = 0 := by nlinarith
    have him : (v i).im = 0 := by nlinarith
    exact Complex.ext hre him
  · rintro rfl
    simp

omit [DecidableEq n] in
/-- For Hermitian `H`, `star (H *ᵥ v) ⬝ᵥ v = star v ⬝ᵥ H *ᵥ v`. -/
lemma dotProduct_star_mulVec_self_eq {H : Matrix n n ℂ} (hH : H.IsHermitian) (v : n → ℂ) :
    star (H.mulVec v) ⬝ᵥ v = star v ⬝ᵥ H.mulVec v := by
  simp only [dotProduct, mulVec, Pi.star_apply, star_sum, star_mul', Finset.sum_mul,
    Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun i _ => Finset.sum_congr rfl fun j _ => ?_
  have hij : star (H j i) = H i j := by
    have := congrArg (fun M : Matrix n n ℂ => M i j) hH.eq
    simpa [conjTranspose_apply] using this
  rw [hij]
  ring

/-- Quadratic norm identity for `1 + (I * τ) • H`:
`‖(1 + iτH) v‖² = ‖v‖² + τ² ‖H v‖²`. -/
theorem norm_sq_add_I_tau_mulVec {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) (v : n → ℂ) :
    (star ((1 + (Complex.I * (τ : ℂ)) • H).mulVec v) ⬝ᵥ
      ((1 + (Complex.I * (τ : ℂ)) • H).mulVec v)).re =
    (star v ⬝ᵥ v).re + τ ^ 2 * (star (H.mulVec v) ⬝ᵥ (H.mulVec v)).re := by
  set c : ℂ := Complex.I * (τ : ℂ)
  have hvec : (1 + c • H).mulVec v = v + c • H.mulVec v := by
    simp [Matrix.add_mulVec, Matrix.smul_mulVec]
  rw [hvec]
  have hstar_c : star c = -c := by
    simp [c, mul_comm]
  have hdot :
      star (v + c • H.mulVec v) ⬝ᵥ (v + c • H.mulVec v) =
        star v ⬝ᵥ v + c * (star v ⬝ᵥ H.mulVec v) +
        star c * (star (H.mulVec v) ⬝ᵥ v) +
        (star c * c) * (star (H.mulVec v) ⬝ᵥ H.mulVec v) := by
    simp only [star_add, star_smul, add_dotProduct, dotProduct_add, smul_dotProduct,
      dotProduct_smul, smul_eq_mul]
    ring
  rw [hdot, hstar_c, dotProduct_star_mulVec_self_eq hH v]
  have hcc : -c * c = ((τ ^ 2 : ℝ) : ℂ) := by
    simp only [c, Complex.ofReal_pow]
    calc -(Complex.I * (τ : ℂ)) * (Complex.I * (τ : ℂ))
        = -(Complex.I * Complex.I) * (τ : ℂ) ^ 2 := by ring
      _ = -(-1) * (τ : ℂ) ^ 2 := by rw [Complex.I_mul_I]
      _ = (τ : ℂ) ^ 2 := by ring
  have hcancel :
      star v ⬝ᵥ v + c * (star v ⬝ᵥ H.mulVec v) + -c * (star v ⬝ᵥ H.mulVec v) +
        (-c * c) * (star (H.mulVec v) ⬝ᵥ H.mulVec v) =
      star v ⬝ᵥ v + ((τ ^ 2 : ℝ) : ℂ) * (star (H.mulVec v) ⬝ᵥ H.mulVec v) := by
    rw [hcc]
    ring
  rw [hcancel, Complex.add_re, Complex.mul_re, Complex.ofReal_re, Complex.ofReal_im]
  ring

/-- Quadratic norm identity for `1 - (I * τ) • H`:
`‖(1 - iτH) v‖² = ‖v‖² + τ² ‖H v‖²`. -/
theorem norm_sq_sub_I_tau_mulVec {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) (v : n → ℂ) :
    (star ((1 - (Complex.I * (τ : ℂ)) • H).mulVec v) ⬝ᵥ
      ((1 - (Complex.I * (τ : ℂ)) • H).mulVec v)).re =
    (star v ⬝ᵥ v).re + τ ^ 2 * (star (H.mulVec v) ⬝ᵥ (H.mulVec v)).re := by
  have hrew : (1 : Matrix n n ℂ) - (Complex.I * (τ : ℂ)) • H =
      1 + (Complex.I * ((-τ : ℝ) : ℂ)) • H := by
    simp [sub_eq_add_neg]
  rw [hrew, norm_sq_add_I_tau_mulVec hH (-τ) v]
  ring

/-- Unconditional invertibility of `1 + iτH` for Hermitian `H` and arbitrary `τ : ℝ`. -/
theorem isUnit_one_add_I_tau_smul {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) :
    IsUnit ((1 : Matrix n n ℂ) + (Complex.I * (τ : ℂ)) • H) := by
  rw [Matrix.isUnit_iff_isUnit_det, isUnit_iff_ne_zero]
  intro hdet
  obtain ⟨v, hv_ne, hv_zero⟩ := Matrix.exists_mulVec_eq_zero_iff.mpr hdet
  have hnorm := norm_sq_add_I_tau_mulVec hH τ v
  rw [hv_zero] at hnorm
  simp only [star_zero, zero_dotProduct, Complex.zero_re] at hnorm
  have h1 : 0 ≤ (star v ⬝ᵥ v).re := dotProduct_star_self_re_nonneg v
  have h2 : 0 ≤ τ ^ 2 * (star (H.mulVec v) ⬝ᵥ (H.mulVec v)).re :=
    mul_nonneg (sq_nonneg τ) (dotProduct_star_self_re_nonneg (H.mulVec v))
  have hv0 : (star v ⬝ᵥ v).re = 0 := by linarith
  exact hv_ne ((dotProduct_star_self_re_eq_zero_iff v).mp hv0)

/-- Unconditional invertibility of `1 - iτH` for Hermitian `H` and arbitrary `τ : ℝ`. -/
theorem isUnit_one_sub_I_tau_smul {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) :
    IsUnit ((1 : Matrix n n ℂ) - (Complex.I * (τ : ℂ)) • H) := by
  have hrew : (1 : Matrix n n ℂ) - (Complex.I * (τ : ℂ)) • H =
      1 + (Complex.I * ((-τ : ℝ) : ℂ)) • H := by
    simp [sub_eq_add_neg]
  rw [hrew]
  exact isUnit_one_add_I_tau_smul hH (-τ)

/-- **Resolvent Contractivity (`+` branch)**:
`‖(1 + iτH)⁻¹ w‖² ≤ ‖w‖²` for every `w : n → ℂ`. -/
theorem resolvent_add_contractive {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) (w : n → ℂ) :
    (star (((1 + (Complex.I * (τ : ℂ)) • H)⁻¹).mulVec w) ⬝ᵥ
      (((1 + (Complex.I * (τ : ℂ)) • H)⁻¹).mulVec w)).re ≤ (star w ⬝ᵥ w).re := by
  let R : Matrix n n ℂ := 1 + (Complex.I * (τ : ℂ)) • H
  have hR_det : IsUnit R.det :=
    (Matrix.isUnit_iff_isUnit_det R).mp (isUnit_one_add_I_tau_smul hH τ)
  have hRRinv : R * R⁻¹ = 1 := Matrix.mul_nonsing_inv R hR_det
  let v : n → ℂ := R⁻¹.mulVec w
  have hRv : R.mulVec v = w := by
    change R.mulVec (R⁻¹.mulVec w) = w
    rw [Matrix.mulVec_mulVec, hRRinv, Matrix.one_mulVec]
  have hpyth := norm_sq_add_I_tau_mulVec hH τ v
  change (star (R.mulVec v) ⬝ᵥ R.mulVec v).re = _ at hpyth
  rw [hRv] at hpyth
  have hnonneg : 0 ≤ τ ^ 2 * (star (H.mulVec v) ⬝ᵥ (H.mulVec v)).re :=
    mul_nonneg (sq_nonneg τ) (dotProduct_star_self_re_nonneg (H.mulVec v))
  change (star v ⬝ᵥ v).re ≤ (star w ⬝ᵥ w).re
  linarith

/-- **Resolvent Contractivity (`-` branch)**:
`‖(1 - iτH)⁻¹ w‖² ≤ ‖w‖²` for every `w : n → ℂ`. -/
theorem resolvent_sub_contractive {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) (w : n → ℂ) :
    (star (((1 - (Complex.I * (τ : ℂ)) • H)⁻¹).mulVec w) ⬝ᵥ
      (((1 - (Complex.I * (τ : ℂ)) • H)⁻¹).mulVec w)).re ≤ (star w ⬝ᵥ w).re := by
  have hrew : (1 : Matrix n n ℂ) - (Complex.I * (τ : ℂ)) • H =
      1 + (Complex.I * ((-τ : ℝ) : ℂ)) • H := by
    simp [sub_eq_add_neg]
  rw [hrew]
  exact resolvent_add_contractive hH (-τ) w

/-- Rational Cayley propagator `U_τ(H) = (1 - iτH) * (1 + iτH)⁻¹`. -/
noncomputable def cayleyUnitary (H : Matrix n n ℂ) (τ : ℝ) : Matrix n n ℂ :=
  (1 - (Complex.I * (τ : ℂ)) • H) * (1 + (Complex.I * (τ : ℂ)) • H)⁻¹

/-- Conjugate transpose of `(1 + iτH)⁻¹` equals `(1 - iτH)⁻¹`. -/
lemma conjTranspose_inv_one_add_I_tau {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) :
    ((1 + (Complex.I * (τ : ℂ)) • H)⁻¹)ᴴ = (1 - (Complex.I * (τ : ℂ)) • H)⁻¹ := by
  let A : Matrix n n ℂ := 1 + (Complex.I * (τ : ℂ)) • H
  let B : Matrix n n ℂ := 1 - (Complex.I * (τ : ℂ)) • H
  have hAH : Aᴴ = B := by
    simp only [A, B, conjTranspose_add, conjTranspose_one, conjTranspose_smul, hH.eq]
    have hsc : star (Complex.I * (τ : ℂ)) = -(Complex.I * (τ : ℂ)) := by
      simp [mul_comm]
    rw [hsc, neg_smul, sub_eq_add_neg]
  have hA_det : IsUnit A.det :=
    (Matrix.isUnit_iff_isUnit_det A).mp (isUnit_one_add_I_tau_smul hH τ)
  have hB_det : IsUnit B.det :=
    (Matrix.isUnit_iff_isUnit_det B).mp (isUnit_one_sub_I_tau_smul hH τ)
  have hB_left : B⁻¹ * B = 1 := Matrix.nonsing_inv_mul B hB_det
  have hA_left : A⁻¹ * A = 1 := Matrix.nonsing_inv_mul A hA_det
  have hmul : B * (A⁻¹)ᴴ = 1 := by
    have h1 := congrArg Matrix.conjTranspose hA_left
    rw [Matrix.conjTranspose_mul, hAH, Matrix.conjTranspose_one] at h1
    exact h1
  calc (A⁻¹)ᴴ
      = (B⁻¹ * B) * (A⁻¹)ᴴ := by rw [hB_left, Matrix.one_mul]
    _ = B⁻¹ * (B * (A⁻¹)ᴴ) := by rw [Matrix.mul_assoc]
    _ = B⁻¹ := by rw [hmul, Matrix.mul_one]

/-- `(1 - iτH)` and `(1 + iτH)` commute. -/
lemma one_add_comm_one_sub (H : Matrix n n ℂ) (τ : ℝ) :
    (1 + (Complex.I * (τ : ℂ)) • H) * (1 - (Complex.I * (τ : ℂ)) • H) =
    (1 - (Complex.I * (τ : ℂ)) • H) * (1 + (Complex.I * (τ : ℂ)) • H) := by
  ext i j
  simp only [Matrix.add_mul, Matrix.mul_add, Matrix.sub_mul, Matrix.mul_sub,
    Matrix.one_mul, Matrix.mul_one, Matrix.smul_mul, Matrix.mul_smul,
    Matrix.add_apply, Matrix.sub_apply, Matrix.smul_apply, smul_eq_mul]
  ring

/-- `(1 - iτH)` commutes with `(1 + iτH)⁻¹`. -/
lemma one_sub_comm_inv_one_add {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) :
    (1 - (Complex.I * (τ : ℂ)) • H) * (1 + (Complex.I * (τ : ℂ)) • H)⁻¹ =
    (1 + (Complex.I * (τ : ℂ)) • H)⁻¹ * (1 - (Complex.I * (τ : ℂ)) • H) := by
  let A : Matrix n n ℂ := 1 + (Complex.I * (τ : ℂ)) • H
  let B : Matrix n n ℂ := 1 - (Complex.I * (τ : ℂ)) • H
  have hA_det : IsUnit A.det :=
    (Matrix.isUnit_iff_isUnit_det A).mp (isUnit_one_add_I_tau_smul hH τ)
  have hA_left : A⁻¹ * A = 1 := Matrix.nonsing_inv_mul A hA_det
  have hA_right : A * A⁻¹ = 1 := Matrix.mul_nonsing_inv A hA_det
  have hcomm : A * B = B * A := one_add_comm_one_sub H τ
  calc B * A⁻¹
      = (A⁻¹ * A) * B * A⁻¹ := by rw [hA_left, Matrix.one_mul]
    _ = A⁻¹ * (A * B) * A⁻¹ := by simp only [Matrix.mul_assoc]
    _ = A⁻¹ * (B * A) * A⁻¹ := by rw [hcomm]
    _ = A⁻¹ * B * (A * A⁻¹) := by simp only [Matrix.mul_assoc]
    _ = A⁻¹ * B := by rw [hA_right, Matrix.mul_one]

/-- **Main Theorem 1a (Left Unitarity of Cayley Propagator)**:
`U_τᴴ * U_τ = 1` for every Hermitian `H` and every `τ : ℝ`. -/
theorem cayleyUnitary_conjTranspose_mul_self {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) :
    (cayleyUnitary H τ)ᴴ * cayleyUnitary H τ = 1 := by
  let A : Matrix n n ℂ := 1 + (Complex.I * (τ : ℂ)) • H
  let B : Matrix n n ℂ := 1 - (Complex.I * (τ : ℂ)) • H
  have hBH : Bᴴ = A := by
    simp only [A, B, conjTranspose_sub, conjTranspose_one, conjTranspose_smul, hH.eq]
    have hsc : star (Complex.I * (τ : ℂ)) = -(Complex.I * (τ : ℂ)) := by
      simp [mul_comm]
    rw [hsc, neg_smul, sub_neg_eq_add]
  have hAinvH : (A⁻¹)ᴴ = B⁻¹ := conjTranspose_inv_one_add_I_tau hH τ
  have hA_det : IsUnit A.det :=
    (Matrix.isUnit_iff_isUnit_det A).mp (isUnit_one_add_I_tau_smul hH τ)
  have hB_det : IsUnit B.det :=
    (Matrix.isUnit_iff_isUnit_det B).mp (isUnit_one_sub_I_tau_smul hH τ)
  have hA_right : A * A⁻¹ = 1 := Matrix.mul_nonsing_inv A hA_det
  have hB_left : B⁻¹ * B = 1 := Matrix.nonsing_inv_mul B hB_det
  have hcomm : A * B = B * A := one_add_comm_one_sub H τ
  change (B * A⁻¹)ᴴ * (B * A⁻¹) = 1
  rw [Matrix.conjTranspose_mul, hAinvH, hBH]
  calc (B⁻¹ * A) * (B * A⁻¹)
      = B⁻¹ * (A * B) * A⁻¹ := by simp only [Matrix.mul_assoc]
    _ = B⁻¹ * (B * A) * A⁻¹ := by rw [hcomm]
    _ = (B⁻¹ * B) * (A * A⁻¹) := by simp only [Matrix.mul_assoc]
    _ = 1 := by rw [hB_left, hA_right, Matrix.one_mul]

/-- **Main Theorem 1b (Right Unitarity of Cayley Propagator)**:
`U_τ * U_τᴴ = 1` for every Hermitian `H` and every `τ : ℝ`. -/
theorem cayleyUnitary_mul_conjTranspose_self {H : Matrix n n ℂ} (hH : H.IsHermitian) (τ : ℝ) :
    cayleyUnitary H τ * (cayleyUnitary H τ)ᴴ = 1 := by
  let A : Matrix n n ℂ := 1 + (Complex.I * (τ : ℂ)) • H
  let B : Matrix n n ℂ := 1 - (Complex.I * (τ : ℂ)) • H
  have hBH : Bᴴ = A := by
    simp only [A, B, conjTranspose_sub, conjTranspose_one, conjTranspose_smul, hH.eq]
    have hsc : star (Complex.I * (τ : ℂ)) = -(Complex.I * (τ : ℂ)) := by
      simp [mul_comm]
    rw [hsc, neg_smul, sub_neg_eq_add]
  have hAinvH : (A⁻¹)ᴴ = B⁻¹ := conjTranspose_inv_one_add_I_tau hH τ
  have hA_det : IsUnit A.det :=
    (Matrix.isUnit_iff_isUnit_det A).mp (isUnit_one_add_I_tau_smul hH τ)
  have hB_det : IsUnit B.det :=
    (Matrix.isUnit_iff_isUnit_det B).mp (isUnit_one_sub_I_tau_smul hH τ)
  have hA_left : A⁻¹ * A = 1 := Matrix.nonsing_inv_mul A hA_det
  have hB_right : B * B⁻¹ = 1 := Matrix.mul_nonsing_inv B hB_det
  have hcomm_inv : B * A⁻¹ = A⁻¹ * B := one_sub_comm_inv_one_add hH τ
  change (B * A⁻¹) * (B * A⁻¹)ᴴ = 1
  rw [Matrix.conjTranspose_mul, hAinvH, hBH, hcomm_inv]
  calc (A⁻¹ * B) * (B⁻¹ * A)
      = A⁻¹ * (B * B⁻¹) * A := by simp only [Matrix.mul_assoc]
    _ = A⁻¹ * A := by rw [hB_right, Matrix.mul_one]
    _ = 1 := hA_left

omit [Fintype n] [DecidableEq n] in
/-- Lifting a Hermitian Gaussian-integer matrix `A` to `ℂ` yields a Hermitian complex matrix. -/
lemma gaussianInt_map_toComplex_isHermitian {A : Matrix n n GaussianInt} (hA : Aᴴ = A) :
    (A.map GaussianInt.toComplex).IsHermitian := by
  ext i j
  simp only [conjTranspose_apply, map_apply]
  have hij : star (A j i) = A i j := by
    have := congrArg (fun M : Matrix n n GaussianInt => M i j) hA
    simpa [conjTranspose_apply] using this
  rw [← hij]
  simp [GaussianInt.toComplex]

/-- **Main Theorem 1c (Gaussian-Integer Rational Cayley Unitarity at `τ = 1/2`)**:
For any finite Hermitian Gaussian-integer Hamiltonian `A : Matrix n n GaussianInt`,
the rational `ℚ(i)` Cayley operator at `τ = 1/2` is unconditionally invertible and unitary. -/
theorem gaussianInt_cayleyUnitary_half {A : Matrix n n GaussianInt} (hA : Aᴴ = A) :
    IsUnit ((1 : Matrix n n ℂ) + (Complex.I * ((1 / 2 : ℝ) : ℂ)) • A.map GaussianInt.toComplex) ∧
    (cayleyUnitary (A.map GaussianInt.toComplex) (1 / 2))ᴴ *
      cayleyUnitary (A.map GaussianInt.toComplex) (1 / 2) = 1 ∧
    cayleyUnitary (A.map GaussianInt.toComplex) (1 / 2) *
      (cayleyUnitary (A.map GaussianInt.toComplex) (1 / 2))ᴴ = 1 := by
  have hH := gaussianInt_map_toComplex_isHermitian hA
  exact ⟨isUnit_one_add_I_tau_smul hH (1 / 2),
    cayleyUnitary_conjTranspose_mul_self hH (1 / 2),
    cayleyUnitary_mul_conjTranspose_self hH (1 / 2)⟩

end CayleyUnitarity

end IncommensurateCut.Conjecture2
