import IncommensurateCut.CutRankHolography
import IncommensurateCut.Conjecture2.CayleyUnitary
import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.UniformCoverDivergence
import IncommensurateCut.Conjecture4.PoleMechanism
import Mathlib.Tactic

/-!
# Equipment Corollaries for Analytic Number Theory & Cut-Rank Holography (NT Round 5)

Formalizes five structural corollaries unifying Parts I–IV:
1. **Single-Unitary Collapse (`cayleyUnitaryZ_eq_mul_inv`, `cayleyUnitaryZ_unitary`,
   `cayleyUnitaryZ_skew_eq_pvResolvent`, `cayleyUnitaryZ_sym_eq_cauchyKernel`)**:
   A single unitary `U_z = (η I - i Δ)(η I + i Δ)⁻¹` encodes both the Cauchy PV resolvent
   `G_η(E₀) = (-i / 4η)(U_zᴴ - U_z)` and the Cauchy spectral kernel `η (Δ² + η² I)⁻¹`.
2. **Unconditional Upper-Half-Plane Cut-Rank Holography (`sub_uhp_mul_uhpResolvent`,
   `ker_uhpCutSigma_eq_ker_cutGram`, `finrank_range_uhpCutSigma_eq_cutGram`)**:
   At any complex energy `E₀ + iη` (`η ≠ 0`), Schur self-energy rank equals cut-Gram rank
   unconditionally via dissipative coercivity of `Im(vᴴ Σ(E₀ + iη) v)`.
3. **Squared-Connection `T`-Symmetry Criterion (`mu4_gauge_conj_iff_sq_coboundary`)**:
   For `H_{uv} ∈ {0, ±1, ±i}`, diagonal unitary time-reversal symmetry `Dᴴ H D = H̄` is
   equivalent to `(H_{uv})² = Λ̄_u Λ_v` on all nonzero edges.
4. **Eigenstate-Balanced `O(a₀)` Single-Pole Bianchi Cancellation
   (`singlePole_balanced_cechBianchi_linear`)**:
   Balancing patch scales against the resonant eigenstate density `⟨u₀|P_t|u₀⟩ = s_ref`
   annihilates both `O(a₀³)` and `O(a₀²)` terms in the Čech–Bianchi coboundary `d₂ Φ`.
5. **Discrete Green–Kubo MSD Identity (`discrete_green_kubo_trace_eq`)**:
   Exact algebraic equivalence between mean-square displacement `Tr((X_N - X)²) ` and the
   weighted sum of Heisenberg velocity autocorrelations `C_J(m)`.
-/

namespace IncommensurateCut.NTCarry

open Matrix IncommensurateCut IncommensurateCut.Conjecture2 IncommensurateCut.Conjecture4

/-! ### Group 1: Single-Unitary Collapse -/

section SingleUnitaryCollapse

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- Single unitary operator `U_z(H; E₀, η) = ((η I - i Δ)(η I - i Δ)) * (Δ² + η² I)⁻¹`. -/
noncomputable def cayleyUnitaryZ (H : Matrix n n ℂ) (E0 η : ℝ) : Matrix n n ℂ :=
  (((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
    ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0)) *
      (pvDenom H E0 η)⁻¹

omit [Fintype n] [DecidableEq n] in
private lemma smul_one_add_smul_mul {m : Type*} [Fintype m] [DecidableEq m]
    (a b c d : ℂ) (M : Matrix m m ℂ) :
    (a • (1 : Matrix m m ℂ) + b • M) * (c • (1 : Matrix m m ℂ) + d • M) =
      (a * c) • (1 : Matrix m m ℂ) + (a * d + b * c) • M + (b * d) • (M * M) := by
  ext i j
  simp only [Matrix.add_mul, Matrix.mul_add, Matrix.smul_mul, Matrix.mul_smul,
    Matrix.one_mul, Matrix.mul_one, Matrix.add_apply, Matrix.smul_apply, smul_eq_mul]
  ring

private lemma factor_add_mul_sub_eq_pvDenom (H : Matrix n n ℂ) (E0 η : ℝ) :
    ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) *
      ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) = pvDenom H E0 η := by
  unfold pvDenom
  rw [sub_eq_add_neg, ← neg_smul, smul_one_add_smul_mul]
  have h1 : (η : ℂ) * (-Complex.I) + Complex.I * (η : ℂ) = 0 := by ring
  have h2 : Complex.I * (-Complex.I) = 1 := by
    calc Complex.I * (-Complex.I) = -(Complex.I * Complex.I) := by ring
      _ = -(-1) := by rw [Complex.I_mul_I]
      _ = 1 := by norm_num
  have h3 : ((η : ℂ) * (η : ℂ)) = ((η ^ 2 : ℝ) : ℂ) := by simp [sq]
  rw [h1, h2, h3, zero_smul, one_smul, add_zero]
  abel

private lemma factor_sub_mul_add_eq_pvDenom (H : Matrix n n ℂ) (E0 η : ℝ) :
    ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
      ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) = pvDenom H E0 η := by
  unfold pvDenom
  rw [sub_eq_add_neg, ← neg_smul, smul_one_add_smul_mul]
  have h1 : (η : ℂ) * Complex.I + (-Complex.I) * (η : ℂ) = 0 := by ring
  have h2 : (-Complex.I) * Complex.I = 1 := by
    calc (-Complex.I) * Complex.I = -(Complex.I * Complex.I) := by ring
      _ = -(-1) := by rw [Complex.I_mul_I]
      _ = 1 := by norm_num
  have h3 : ((η : ℂ) * (η : ℂ)) = ((η ^ 2 : ℝ) : ℂ) := by simp [sq]
  rw [h1, h2, h3, zero_smul, one_smul, add_zero]
  abel

private lemma pvDenom_inv_comm_sub_add {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ)
    (hη : η ≠ 0) :
    (pvDenom H E0 η)⁻¹ * ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) =
      ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) * (pvDenom H E0 η)⁻¹ := by
  let D := pvDenom H E0 η
  have hcommΔ : pvDelta H E0 * D⁻¹ = D⁻¹ * pvDelta H E0 := pvDelta_comm_pvDenom_inv hH E0 η hη
  calc
    D⁻¹ * ((η : ℂ) • 1 + Complex.I • pvDelta H E0)
        = (η : ℂ) • D⁻¹ + Complex.I • (D⁻¹ * pvDelta H E0) := by
            simp only [Matrix.mul_add, Matrix.mul_smul, Matrix.mul_one]
    _ = (η : ℂ) • D⁻¹ + Complex.I • (pvDelta H E0 * D⁻¹) := by rw [hcommΔ]
    _ = ((η : ℂ) • 1 + Complex.I • pvDelta H E0) * D⁻¹ := by
            simp only [Matrix.add_mul, Matrix.smul_mul, Matrix.one_mul]

private lemma pvDenom_inv_comm_sub_sub {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ)
    (hη : η ≠ 0) :
    (pvDenom H E0 η)⁻¹ * ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) =
      ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) * (pvDenom H E0 η)⁻¹ := by
  let D := pvDenom H E0 η
  have hcommΔ : pvDelta H E0 * D⁻¹ = D⁻¹ * pvDelta H E0 := pvDelta_comm_pvDenom_inv hH E0 η hη
  calc
    D⁻¹ * ((η : ℂ) • 1 - Complex.I • pvDelta H E0)
        = (η : ℂ) • D⁻¹ - Complex.I • (D⁻¹ * pvDelta H E0) := by
            simp only [Matrix.mul_sub, Matrix.mul_smul, Matrix.mul_one]
    _ = (η : ℂ) • D⁻¹ - Complex.I • (pvDelta H E0 * D⁻¹) := by rw [hcommΔ]
    _ = ((η : ℂ) • 1 - Complex.I • pvDelta H E0) * D⁻¹ := by
            simp only [Matrix.sub_mul, Matrix.smul_mul, Matrix.one_mul]

private lemma inv_add_I_delta_eq {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0)⁻¹ =
      ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) * (pvDenom H E0 η)⁻¹ := by
  let B : Matrix n n ℂ := (η : ℂ) • 1 + Complex.I • pvDelta H E0
  let A : Matrix n n ℂ := (η : ℂ) • 1 - Complex.I • pvDelta H E0
  let D : Matrix n n ℂ := pvDenom H E0 η
  have hD_det : IsUnit D.det :=
    (Matrix.isUnit_iff_isUnit_det D).mp (isUnit_pvDenom hH E0 η hη)
  have hDDinv : D * D⁻¹ = 1 := Matrix.mul_nonsing_inv D hD_det
  have hDinvD : D⁻¹ * D = 1 := Matrix.nonsing_inv_mul D hD_det
  have hBA : B * A = D := factor_add_mul_sub_eq_pvDenom H E0 η
  have hAB : A * B = D := factor_sub_mul_add_eq_pvDenom H E0 η
  have hcommA : D⁻¹ * A = A * D⁻¹ := pvDenom_inv_comm_sub_sub hH E0 η hη
  have hRight : B * (A * D⁻¹) = 1 := by
    rw [← Matrix.mul_assoc, hBA, hDDinv]
  have hLeft : (A * D⁻¹) * B = 1 := by
    rw [← hcommA, Matrix.mul_assoc, hAB, hDinvD]
  have hB_unit : IsUnit B := ⟨⟨B, A * D⁻¹, hRight, hLeft⟩, rfl⟩
  have hB_det : IsUnit B.det := (Matrix.isUnit_iff_isUnit_det B).mp hB_unit
  have hB_left : B⁻¹ * B = 1 := Matrix.nonsing_inv_mul B hB_det
  calc B⁻¹ = B⁻¹ * 1 := (Matrix.mul_one _).symm
    _ = B⁻¹ * (B * (A * D⁻¹)) := by rw [hRight]
    _ = (B⁻¹ * B) * (A * D⁻¹) := (Matrix.mul_assoc _ _ _).symm
    _ = A * D⁻¹ := by rw [hB_left, Matrix.one_mul]

/-- **Corollary 1a**: `cayleyUnitaryZ H E0 η = (η I - i Δ)(η I + i Δ)⁻¹`. -/
theorem cayleyUnitaryZ_eq_mul_inv {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ)
    (hη : η ≠ 0) :
    cayleyUnitaryZ H E0 η =
      ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
        ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0)⁻¹ := by
  unfold cayleyUnitaryZ
  rw [inv_add_I_delta_eq hH E0 η hη, Matrix.mul_assoc]

omit [Fintype n] in
private lemma A_conjTranspose {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ) :
    ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0)ᴴ =
      (η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0 := by
  have hΔ := pvDelta_isHermitian hH E0
  simp only [Matrix.conjTranspose_sub, Matrix.conjTranspose_smul, Matrix.conjTranspose_one, hΔ.eq]
  have h1 : star (η : ℂ) = (η : ℂ) := Complex.conj_ofReal η
  have h2 : star Complex.I = -Complex.I := by simp
  rw [h1, h2, neg_smul, sub_neg_eq_add]

private lemma cayleyUnitaryZ_conjTranspose {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ)
    (hη : η ≠ 0) :
    (cayleyUnitaryZ H E0 η)ᴴ =
      (((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) *
        ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0)) *
          (pvDenom H E0 η)⁻¹ := by
  unfold cayleyUnitaryZ
  have hDinv := pvDenom_inv_isHermitian hH E0 η hη
  have hAh := A_conjTranspose hH E0 η
  have hcomm := pvDenom_inv_comm_sub_add hH E0 η hη
  calc
    ((((η : ℂ) • 1 - Complex.I • pvDelta H E0) * ((η : ℂ) • 1 - Complex.I • pvDelta H E0)) *
        (pvDenom H E0 η)⁻¹)ᴴ
        = (pvDenom H E0 η)⁻¹ *
            (((η : ℂ) • 1 + Complex.I • pvDelta H E0) *
              ((η : ℂ) • 1 + Complex.I • pvDelta H E0)) := by
            simp only [Matrix.conjTranspose_mul, hDinv.eq, hAh, Matrix.mul_assoc]
    _ = ((pvDenom H E0 η)⁻¹ * ((η : ℂ) • 1 + Complex.I • pvDelta H E0)) *
            ((η : ℂ) • 1 + Complex.I • pvDelta H E0) := by simp only [Matrix.mul_assoc]
    _ = (((η : ℂ) • 1 + Complex.I • pvDelta H E0) * (pvDenom H E0 η)⁻¹) *
            ((η : ℂ) • 1 + Complex.I • pvDelta H E0) := by rw [hcomm]
    _ = (((η : ℂ) • 1 + Complex.I • pvDelta H E0) *
            ((η : ℂ) • 1 + Complex.I • pvDelta H E0)) * (pvDenom H E0 η)⁻¹ := by
            rw [Matrix.mul_assoc, hcomm, ← Matrix.mul_assoc]

/-- **Corollary 1b (Strict Unitarity of `cayleyUnitaryZ`)**:
`(U_z)ᴴ * U_z = 1` and `U_z * (U_z)ᴴ = 1` for every Hermitian `H`, real `E₀`, and `η ≠ 0`. -/
theorem cayleyUnitaryZ_unitary {H : Matrix n n ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    (cayleyUnitaryZ H E0 η)ᴴ * cayleyUnitaryZ H E0 η = 1 ∧
      cayleyUnitaryZ H E0 η * (cayleyUnitaryZ H E0 η)ᴴ = 1 := by
  let A : Matrix n n ℂ := (η : ℂ) • 1 - Complex.I • pvDelta H E0
  let B : Matrix n n ℂ := (η : ℂ) • 1 + Complex.I • pvDelta H E0
  let D : Matrix n n ℂ := pvDenom H E0 η
  have hD_det : IsUnit D.det :=
    (Matrix.isUnit_iff_isUnit_det D).mp (isUnit_pvDenom hH E0 η hη)
  have hDDinv : D * D⁻¹ = 1 := Matrix.mul_nonsing_inv D hD_det
  have hBA : B * A = D := factor_add_mul_sub_eq_pvDenom H E0 η
  have hAB : A * B = D := factor_sub_mul_add_eq_pvDenom H E0 η
  have hcommB : D⁻¹ * B = B * D⁻¹ := pvDenom_inv_comm_sub_add hH E0 η hη
  have hcommA : D⁻¹ * A = A * D⁻¹ := pvDenom_inv_comm_sub_sub hH E0 η hη
  have hUz : cayleyUnitaryZ H E0 η = (A * A) * D⁻¹ := rfl
  have hUzh : (cayleyUnitaryZ H E0 η)ᴴ = (B * B) * D⁻¹ :=
    cayleyUnitaryZ_conjTranspose hH E0 η hη
  constructor
  · rw [hUzh, hUz]
    calc
      (B * B * D⁻¹) * (A * A * D⁻¹)
          = B * B * ((D⁻¹ * A) * A * D⁻¹) := by simp only [Matrix.mul_assoc]
      _ = B * B * ((A * D⁻¹) * A * D⁻¹) := by rw [hcommA]
      _ = B * (B * A) * ((D⁻¹ * A) * D⁻¹) := by simp only [Matrix.mul_assoc]
      _ = B * D * ((A * D⁻¹) * D⁻¹) := by rw [hBA, hcommA]
      _ = B * ((D * D⁻¹) * A) * D⁻¹ := by
            simp only [Matrix.mul_assoc, ← hcommA]
      _ = (B * A) * D⁻¹ := by rw [hDDinv, Matrix.one_mul]
      _ = D * D⁻¹ := by rw [hBA]
      _ = 1 := hDDinv
  · rw [hUzh, hUz]
    calc
      (A * A * D⁻¹) * (B * B * D⁻¹)
          = A * A * ((D⁻¹ * B) * B * D⁻¹) := by simp only [Matrix.mul_assoc]
      _ = A * A * ((B * D⁻¹) * B * D⁻¹) := by rw [hcommB]
      _ = A * (A * B) * ((D⁻¹ * B) * D⁻¹) := by simp only [Matrix.mul_assoc]
      _ = A * D * ((B * D⁻¹) * D⁻¹) := by rw [hAB, hcommB]
      _ = A * ((D * D⁻¹) * B) * D⁻¹ := by
            simp only [Matrix.mul_assoc, ← hcommB]
      _ = (A * B) * D⁻¹ := by rw [hDDinv, Matrix.one_mul]
      _ = D * D⁻¹ := by rw [hAB]
      _ = 1 := hDDinv

/-- **Corollary 1c (PV Resolvent Extraction from `U_z`)**:
`(-i / (4η)) • ((U_z)ᴴ - U_z) = pvResolvent H E0 η`. -/
theorem cayleyUnitaryZ_skew_eq_pvResolvent {H : Matrix n n ℂ} (hH : H.IsHermitian)
    (E0 η : ℝ) (hη : η ≠ 0) :
    (-Complex.I / (4 * (η : ℂ))) • ((cayleyUnitaryZ H E0 η)ᴴ - cayleyUnitaryZ H E0 η) =
      pvResolvent H E0 η := by
  have hUzh := cayleyUnitaryZ_conjTranspose hH E0 η hη
  have hUz : cayleyUnitaryZ H E0 η =
      (((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
        ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0)) * (pvDenom H E0 η)⁻¹ := rfl
  rw [hUzh]
  conv_lhs => rhs; rhs; rw [hUz]
  rw [← Matrix.sub_mul, ← Matrix.smul_mul]
  unfold pvResolvent
  congr 1
  have hηC : (η : ℂ) ≠ 0 := Complex.ofReal_ne_zero.mpr hη
  have hI2 : Complex.I * Complex.I = -1 := Complex.I_mul_I
  have hB2 := smul_one_add_smul_mul (η : ℂ) Complex.I (η : ℂ) Complex.I (pvDelta H E0)
  have hA2 : ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
      ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) =
      ((η : ℂ) * (η : ℂ)) • 1 + ((η : ℂ) * (-Complex.I) + (-Complex.I) * (η : ℂ)) • pvDelta H E0 +
        ((-Complex.I) * (-Complex.I)) • (pvDelta H E0 * pvDelta H E0) := by
    rw [sub_eq_add_neg, ← neg_smul, smul_one_add_smul_mul]
  have hdiff :
      (((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) *
          ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) -
        ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
          ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0))
        = (4 * (η : ℂ) * Complex.I) • pvDelta H E0 := by
    rw [hB2, hA2]
    ext i j
    simp only [Matrix.sub_apply, Matrix.add_apply, Matrix.smul_apply, smul_eq_mul]
    ring
  rw [hdiff, smul_smul]
  have hcoef : (-Complex.I / (4 * (η : ℂ))) * (4 * (η : ℂ) * Complex.I) = 1 := by
    calc
      (-Complex.I / (4 * (η : ℂ))) * (4 * (η : ℂ) * Complex.I)
          = (-(Complex.I * Complex.I)) * ((4 * (η : ℂ)) / (4 * (η : ℂ))) := by ring
      _ = (-(-1 : ℂ)) * 1 := by rw [hI2, div_self (mul_ne_zero (by norm_num) hηC)]
      _ = 1 := by ring
  rw [hcoef, one_smul]

/-- **Corollary 1d (Cauchy Kernel Extraction from `U_z`)**:
`(1 / (4η)) • (2 I + U_z + (U_z)ᴴ) = η • (Δ² + η² I)⁻¹`. -/
theorem cayleyUnitaryZ_sym_eq_cauchyKernel {H : Matrix n n ℂ} (hH : H.IsHermitian)
    (E0 η : ℝ) (hη : η ≠ 0) :
    ((1 : ℂ) / (4 * (η : ℂ))) •
        ((2 : ℂ) • (1 : Matrix n n ℂ) + cayleyUnitaryZ H E0 η + (cayleyUnitaryZ H E0 η)ᴴ) =
      (η : ℂ) • (pvDenom H E0 η)⁻¹ := by
  have hD_det : IsUnit (pvDenom H E0 η).det :=
    (Matrix.isUnit_iff_isUnit_det _).mp (isUnit_pvDenom hH E0 η hη)
  have hDDinv : pvDenom H E0 η * (pvDenom H E0 η)⁻¹ = 1 :=
    Matrix.mul_nonsing_inv _ hD_det
  have hUzh := cayleyUnitaryZ_conjTranspose hH E0 η hη
  have hUz : cayleyUnitaryZ H E0 η =
      (((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
        ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0)) * (pvDenom H E0 η)⁻¹ := rfl
  have h2 : (2 : ℂ) • (1 : Matrix n n ℂ) = ((2 : ℂ) • pvDenom H E0 η) * (pvDenom H E0 η)⁻¹ := by
    rw [Matrix.smul_mul, hDDinv]
  rw [hUzh]
  conv_lhs =>
    rhs
    lhs
    rw [h2, hUz]
  rw [← Matrix.add_mul, ← Matrix.add_mul, ← Matrix.smul_mul]
  have hηC : (η : ℂ) ≠ 0 := Complex.ofReal_ne_zero.mpr hη
  have hI2 : Complex.I * Complex.I = -1 := Complex.I_mul_I
  have hB2 := smul_one_add_smul_mul (η : ℂ) Complex.I (η : ℂ) Complex.I (pvDelta H E0)
  have hA2 : ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
      ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) =
      ((η : ℂ) * (η : ℂ)) • 1 + ((η : ℂ) * (-Complex.I) + (-Complex.I) * (η : ℂ)) • pvDelta H E0 +
        ((-Complex.I) * (-Complex.I)) • (pvDelta H E0 * pvDelta H E0) := by
    rw [sub_eq_add_neg, ← neg_smul, smul_one_add_smul_mul]
  have hsum :
      ((2 : ℂ) • pvDenom H E0 η +
        ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) *
          ((η : ℂ) • (1 : Matrix n n ℂ) - Complex.I • pvDelta H E0) +
        ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0) *
          ((η : ℂ) • (1 : Matrix n n ℂ) + Complex.I • pvDelta H E0)) =
        (4 * (η : ℂ) ^ 2) • (1 : Matrix n n ℂ) := by
    unfold pvDenom
    rw [hA2, hB2]
    ext i j
    simp only [Matrix.add_apply, Matrix.smul_apply, smul_eq_mul, Complex.ofReal_pow]
    let d2 : ℂ := (pvDelta H E0 * pvDelta H E0) i j
    let d1 : ℂ := pvDelta H E0 i j
    let o1 : ℂ := (1 : Matrix n n ℂ) i j
    change 2 * (d2 + (η : ℂ) ^ 2 * o1) +
        ((η : ℂ) * (η : ℂ) * o1 + ((η : ℂ) * (-Complex.I) + (-Complex.I) * (η : ℂ)) * d1 +
          (-Complex.I * -Complex.I) * d2) +
        ((η : ℂ) * (η : ℂ) * o1 + ((η : ℂ) * Complex.I + Complex.I * (η : ℂ)) * d1 +
          (Complex.I * Complex.I) * d2) =
      (4 * (η : ℂ) ^ 2) * o1
    calc
      2 * (d2 + (η : ℂ) ^ 2 * o1) +
          ((η : ℂ) * (η : ℂ) * o1 + ((η : ℂ) * (-Complex.I) + (-Complex.I) * (η : ℂ)) * d1 +
            (-Complex.I * -Complex.I) * d2) +
          ((η : ℂ) * (η : ℂ) * o1 + ((η : ℂ) * Complex.I + Complex.I * (η : ℂ)) * d1 +
            (Complex.I * Complex.I) * d2)
        = (2 + 2 * (Complex.I * Complex.I)) * d2 + (4 * (η : ℂ) ^ 2) * o1 := by ring
      _ = (4 * (η : ℂ) ^ 2) * o1 := by rw [hI2]; ring
  rw [hsum, smul_smul, Matrix.smul_mul, Matrix.one_mul]
  congr 1
  field_simp [hηC]

end SingleUnitaryCollapse

/-! ### Group 2: Unconditional Upper-Half-Plane Cut-Rank Holography -/

section UHPCutRankHolography

variable {B E : Type*} [Fintype B] [Fintype E] [DecidableEq B] [DecidableEq E]

/-- Upper-half-plane resolvent `(H_EE - (E₀ + iη) I)⁻¹` expressed rationally via `pvDenom`. -/
noncomputable def uhpResolvent (HEE : Matrix E E ℂ) (E0 η : ℝ) : Matrix E E ℂ :=
  (pvDelta HEE E0 + (Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ)) * (pvDenom HEE E0 η)⁻¹

/-- Upper-half-plane Schur self-energy channel `W * (H_EE - (E₀ + iη) I)⁻¹ * Wᴴ`. -/
noncomputable def uhpCutSigma (W : Matrix B E ℂ) (HEE : Matrix E E ℂ) (E0 η : ℝ) : Matrix B B ℂ :=
  cutSigma W (uhpResolvent HEE E0 η)

/-- **Corollary 2a**: `(H_EE - (E₀ + iη) I) * uhpResolvent HEE E0 η = 1` for every Hermitian `H_EE`
and `η ≠ 0`. -/
theorem sub_uhp_mul_uhpResolvent {HEE : Matrix E E ℂ} (hHEE : HEE.IsHermitian) (E0 η : ℝ)
    (hη : η ≠ 0) :
    (HEE - ((E0 : ℂ) + Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ)) *
        uhpResolvent HEE E0 η = 1 := by
  have hD_det : IsUnit (pvDenom HEE E0 η).det :=
    (Matrix.isUnit_iff_isUnit_det _).mp (isUnit_pvDenom hHEE E0 η hη)
  have hDDinv : pvDenom HEE E0 η * (pvDenom HEE E0 η)⁻¹ = 1 :=
    Matrix.mul_nonsing_inv _ hD_det
  have hsplit :
      HEE - ((E0 : ℂ) + Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ) =
        pvDelta HEE E0 - (Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ) := by
    unfold pvDelta
    rw [add_smul, sub_sub]
  have hI2 : Complex.I * Complex.I = -1 := Complex.I_mul_I
  have hprod :
      (pvDelta HEE E0 - (Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ)) *
          (pvDelta HEE E0 + (Complex.I * (η : ℂ)) • (1 : Matrix E E ℂ)) =
        pvDenom HEE E0 η := by
    unfold pvDenom
    ext i j
    simp only [Matrix.sub_mul, Matrix.mul_add, Matrix.smul_mul, Matrix.mul_smul,
      Matrix.one_mul, Matrix.mul_one, Matrix.add_apply, Matrix.sub_apply,
      Matrix.smul_apply, smul_eq_mul, Complex.ofReal_pow]
    let d2 : ℂ := (pvDelta HEE E0 * pvDelta HEE E0) i j
    let d1 : ℂ := pvDelta HEE E0 i j
    let o1 : ℂ := (1 : Matrix E E ℂ) i j
    change d2 - Complex.I * (η : ℂ) * d1 +
        Complex.I * (η : ℂ) * (d1 - Complex.I * (η : ℂ) * o1) =
      d2 + (η : ℂ) ^ 2 * o1
    calc
      d2 - Complex.I * (η : ℂ) * d1 +
          Complex.I * (η : ℂ) * (d1 - Complex.I * (η : ℂ) * o1)
        = d2 - (Complex.I * Complex.I) * (η : ℂ) ^ 2 * o1 := by ring
      _ = d2 + (η : ℂ) ^ 2 * o1 := by rw [hI2]; ring
  unfold uhpResolvent
  rw [hsplit, ← Matrix.mul_assoc, hprod, hDDinv]

omit [Fintype B] [DecidableEq B] in
private lemma uhp_quadForm_im {HEE : Matrix E E ℂ} (hHEE : HEE.IsHermitian) (E0 η : ℝ)
    (hη : η ≠ 0) (y : E → ℂ) :
    let w := (pvDenom HEE E0 η)⁻¹.mulVec y
    (star y ⬝ᵥ (uhpResolvent HEE E0 η).mulVec y).im =
      η * ((star ((pvDelta HEE E0).mulVec w) ⬝ᵥ (pvDelta HEE E0).mulVec w).re +
        η ^ 2 * (star w ⬝ᵥ w).re) := by
  intro w
  let Δ := pvDelta HEE E0
  let D := pvDenom HEE E0 η
  have hD_det : IsUnit D.det :=
    (Matrix.isUnit_iff_isUnit_det D).mp (isUnit_pvDenom hHEE E0 η hη)
  have hDDinv : D * D⁻¹ = 1 := Matrix.mul_nonsing_inv D hD_det
  have hy : y = D.mulVec w := by
    change y = D.mulVec (D⁻¹.mulVec y)
    rw [Matrix.mulVec_mulVec, hDDinv, Matrix.one_mulVec]
  have hΔ_herm : Δ.IsHermitian := pvDelta_isHermitian hHEE E0
  have hD_herm : D.IsHermitian := pvDenom_isHermitian hHEE E0 η
  have hDΔ_herm : (D * Δ).IsHermitian :=
    isHermitian_mul_of_comm hD_herm hΔ_herm (pvDelta_comm_pvDenom HEE E0 η).symm
  have hRw : (uhpResolvent HEE E0 η).mulVec y = Δ.mulVec w + (Complex.I * (η : ℂ)) • w := by
    calc (uhpResolvent HEE E0 η).mulVec y
        = ((Δ + (Complex.I * (η : ℂ)) • 1) * D⁻¹).mulVec y := rfl
      _ = (Δ + (Complex.I * (η : ℂ)) • 1).mulVec w := by
            rw [Matrix.mulVec_mulVec]
      _ = Δ.mulVec w + (Complex.I * (η : ℂ)) • w := by
            rw [Matrix.add_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec]
  have hstar_y : star y = (star w) ᵥ* D := by
    rw [hy]
    ext e
    simp only [Pi.star_apply, Matrix.mulVec, Matrix.vecMul, dotProduct, star_sum, star_mul']
    refine Finset.sum_congr rfl fun j _ => ?_
    have hji : star (D e j) = D j e := by
      have := congrArg (fun M : Matrix E E ℂ => M j e) hD_herm.eq
      simpa [Matrix.conjTranspose_apply] using this
    rw [hji, mul_comm]
  rw [hRw, dotProduct_add, dotProduct_smul, smul_eq_mul]
  have h1 : (star y ⬝ᵥ Δ.mulVec w).im = 0 := by
    rw [hstar_y, ← Matrix.dotProduct_mulVec, Matrix.mulVec_mulVec]
    exact im_dotProduct_mulVec_self_isHermitian hDΔ_herm w
  have h2 : star y ⬝ᵥ w = star w ⬝ᵥ D.mulVec w := by
    rw [hstar_y, ← Matrix.dotProduct_mulVec]
  rw [h2]
  have h2im : (star w ⬝ᵥ D.mulVec w).im = 0 := im_dotProduct_mulVec_self_isHermitian hD_herm w
  have hquad := pvDenom_quadForm_re hHEE E0 η w
  rw [Complex.add_im, h1, zero_add]
  have himI : (Complex.I * (η : ℂ) * (star w ⬝ᵥ D.mulVec w)).im =
      η * (star w ⬝ᵥ D.mulVec w).re := by
    simp [Complex.mul_im, h2im]
  rw [himI, ← hquad]

/-- **Corollary 2b (Unconditional UHP Kernel Holography)**:
For EVERY Hermitian `H_EE`, real `E₀`, and nonzero real `η ≠ 0`,
`ker(W * (H_EE - (E₀ + iη) I)⁻¹ * Wᴴ) = ker(W * Wᴴ)` unconditionally (no sign-definiteness needed). -/
theorem ker_uhpCutSigma_eq_ker_cutGram (W : Matrix B E ℂ) {HEE : Matrix E E ℂ}
    (hHEE : HEE.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    LinearMap.ker (Matrix.toLin' (uhpCutSigma W HEE E0 η)) =
      LinearMap.ker (Matrix.toLin' (cutGram W)) := by
  rw [← ker_conjTranspose_eq_ker_cutGram W]
  ext v
  simp only [LinearMap.mem_ker, Matrix.toLin'_apply, uhpCutSigma, cutSigma]
  constructor
  · intro hv
    have hdot : star v ⬝ᵥ (W * uhpResolvent HEE E0 η * Wᴴ).mulVec v = 0 := by
      rw [hv, dotProduct_zero]
    have him0 : (star (Wᴴ.mulVec v) ⬝ᵥ (uhpResolvent HEE E0 η).mulVec (Wᴴ.mulVec v)).im = 0 := by
      have heq : star (Wᴴ.mulVec v) ⬝ᵥ (uhpResolvent HEE E0 η).mulVec (Wᴴ.mulVec v) =
          star v ⬝ᵥ (W * uhpResolvent HEE E0 η * Wᴴ).mulVec v := by
        rw [star_conjTranspose_mulVec, ← Matrix.dotProduct_mulVec,
          Matrix.mulVec_mulVec, Matrix.mulVec_mulVec]
      rw [heq, hdot, Complex.zero_im]
    have hquad := uhp_quadForm_im hHEE E0 η hη (Wᴴ.mulVec v)
    rw [him0] at hquad
    have hsum0 :
        (star ((pvDelta HEE E0).mulVec ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v))) ⬝ᵥ
            (pvDelta HEE E0).mulVec ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v))).re +
          η ^ 2 * (star ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)) ⬝ᵥ
            (pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)).re = 0 := by
      exact (mul_eq_zero.mp hquad.symm).resolve_left hη
    have hn1 : 0 ≤ (star ((pvDelta HEE E0).mulVec ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v))) ⬝ᵥ
        (pvDelta HEE E0).mulVec ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v))).re :=
      dotProduct_star_self_re_nonneg _
    have hn2 : 0 ≤ η ^ 2 * (star ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)) ⬝ᵥ
        (pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)).re :=
      mul_nonneg (sq_pos_of_ne_zero hη).le (dotProduct_star_self_re_nonneg _)
    have hw_norm0 : (star ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)) ⬝ᵥ
        (pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)).re = 0 := by
      have hprod0 : η ^ 2 * (star ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)) ⬝ᵥ
          (pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)).re = 0 := by linarith
      exact (mul_eq_zero.mp hprod0).resolve_left (sq_pos_of_ne_zero hη).ne'
    have hw0 : (pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v) = 0 :=
      (dotProduct_star_self_re_eq_zero_iff _).mp hw_norm0
    have hD_det : IsUnit (pvDenom HEE E0 η).det :=
      (Matrix.isUnit_iff_isUnit_det _).mp (isUnit_pvDenom hHEE E0 η hη)
    have hDDinv : pvDenom HEE E0 η * (pvDenom HEE E0 η)⁻¹ = 1 :=
      Matrix.mul_nonsing_inv _ hD_det
    calc Wᴴ.mulVec v
        = (pvDenom HEE E0 η * (pvDenom HEE E0 η)⁻¹).mulVec (Wᴴ.mulVec v) := by
            rw [hDDinv, Matrix.one_mulVec]
      _ = (pvDenom HEE E0 η).mulVec ((pvDenom HEE E0 η)⁻¹.mulVec (Wᴴ.mulVec v)) :=
            (Matrix.mulVec_mulVec _ _ _).symm
      _ = 0 := by rw [hw0, Matrix.mulVec_zero]
  · intro hv
    rw [← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec, hv, Matrix.mulVec_zero, Matrix.mulVec_zero]

/-- **Corollary 2c (Unconditional UHP Rank Equality)**:
`rank(W * (H_EE - (E₀ + iη) I)⁻¹ * Wᴴ) = rank(W * Wᴴ)` for every Hermitian `H_EE` and `η ≠ 0`. -/
theorem finrank_range_uhpCutSigma_eq_cutGram (W : Matrix B E ℂ) {HEE : Matrix E E ℂ}
    (hHEE : HEE.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    Module.finrank ℂ (LinearMap.range (Matrix.toLin' (uhpCutSigma W HEE E0 η))) =
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutGram W))) := by
  have h1 := LinearMap.finrank_range_add_finrank_ker (Matrix.toLin' (uhpCutSigma W HEE E0 η))
  have h2 := LinearMap.finrank_range_add_finrank_ker (Matrix.toLin' (cutGram W))
  rw [ker_uhpCutSigma_eq_ker_cutGram W hHEE E0 η hη] at h1
  omega

end UHPCutRankHolography

/-! ### Group 3: Squared-Connection `T`-Symmetry Criterion -/

section SquaredConnectionTSymmetry

variable {V : Type*} [Fintype V] [DecidableEq V]

private lemma eq_fourth_root_cases {z : ℂ} (hz : z ^ 4 = 1) :
    z = 1 ∨ z = -1 ∨ z = Complex.I ∨ z = -Complex.I := by
  have hprod : (z - 1) * (z + 1) * (z - Complex.I) * (z + Complex.I) = 0 := by
    have hexp :
        (z - 1) * (z + 1) * (z - Complex.I) * (z + Complex.I) = z ^ 4 - 1 := by
      have hI2 : Complex.I ^ 2 = -1 := Complex.I_sq
      calc
        (z - 1) * (z + 1) * (z - Complex.I) * (z + Complex.I)
            = (z ^ 2 - 1) * (z ^ 2 - Complex.I ^ 2) := by ring
        _ = (z ^ 2 - 1) * (z ^ 2 + 1) := by rw [hI2]; ring
        _ = z ^ 4 - 1 := by ring
    rw [hexp, hz, sub_self]
  rcases mul_eq_zero.mp hprod with h123 | h4
  · rcases mul_eq_zero.mp h123 with h12 | h3
    · rcases mul_eq_zero.mp h12 with h1 | h2
      · exact Or.inl (sub_eq_zero.mp h1)
      · exact Or.inr (Or.inl (eq_neg_of_add_eq_zero_left h2))
    · exact Or.inr (Or.inr (Or.inl (sub_eq_zero.mp h3)))
  · exact Or.inr (Or.inr (Or.inr (eq_neg_of_add_eq_zero_left h4)))

private lemma mu4_entry_iff {z l1 l2 : ℂ} (hz4 : z ^ 4 = 1)
    (_hl1 : star l1 * l1 = 1) (_hl2 : star l2 * l2 = 1) :
    star l1 * z * l2 = star z ↔ z ^ 2 = star l1 * l2 := by
  have hc : star z * z = 1 ∧ z ^ 2 * z = star z := by
    rcases eq_fourth_root_cases hz4 with rfl | rfl | rfl | rfl
    · simp
    · simp
    · exact ⟨by simp, by simp [sq, Complex.I_mul_I]⟩
    · exact ⟨by simp, by simp [sq, Complex.I_mul_I]⟩
  rcases hc with ⟨hzz, hz2⟩
  constructor
  · intro h
    have hsz2_eq : star z * star z = z ^ 2 := by
      calc star z * star z = star z * (z ^ 2 * z) := by rw [hz2]
        _ = (star z * z) * z ^ 2 := by ring
        _ = z ^ 2 := by rw [hzz, one_mul]
    calc z ^ 2 = star z * star z := hsz2_eq.symm
      _ = (star l1 * z * l2) * star z := by rw [h]
      _ = (star l1 * l2) * (z * star z) := by ring
      _ = (star l1 * l2) * 1 := by rw [mul_comm z (star z), hzz]
      _ = star l1 * l2 := mul_one _
  · intro h
    calc star l1 * z * l2 = (star l1 * l2) * z := by ring
      _ = z ^ 2 * z := by rw [h]
      _ = star z := hz2

/-- **Corollary 3 (Squared-Connection `T`-Symmetry Criterion)**:
For a `μ₄ ∪ {0}`-weighted matrix `H` (`H_{uv} ∈ {0, ±1, ±i}`) and diagonal unitary gauge
`D = diag(Λ)`, `Dᴴ * H * D = H.map star` holds iff `H_{uv}² = Λ̄_u Λ_v` on all nonzero edges. -/
theorem mu4_gauge_conj_iff_sq_coboundary (H : Matrix V V ℂ)
    (hH : ∀ u v, H u v = 0 ∨ (H u v) ^ 4 = 1) (Λ : V → ℂ)
    (hΛ : ∀ u, star (Λ u) * Λ u = 1) :
    (Matrix.diagonal Λ)ᴴ * H * Matrix.diagonal Λ = H.map star ↔
      ∀ u v, H u v ≠ 0 → (H u v) ^ 2 = star (Λ u) * Λ v := by
  have hdiag_lhs : ∀ u v, ((Matrix.diagonal Λ)ᴴ * H * Matrix.diagonal Λ) u v =
      star (Λ u) * H u v * Λ v := by
    intro u v
    simp [Matrix.mul_apply, Matrix.diagonal_apply]
  constructor
  · intro hEq u v huv
    have h_entry : star (Λ u) * H u v * Λ v = star (H u v) := by
      have := congrFun (congrFun hEq u) v
      rw [hdiag_lhs] at this
      exact this
    have hz4 : (H u v) ^ 4 = 1 := (hH u v).resolve_left huv
    exact (mu4_entry_iff hz4 (hΛ u) (hΛ v)).mp h_entry
  · intro hCob
    ext u v
    rw [hdiag_lhs]
    simp only [Matrix.map_apply]
    by_cases huv : H u v = 0
    · simp [huv]
    · have hz4 : (H u v) ^ 4 = 1 := (hH u v).resolve_left huv
      exact (mu4_entry_iff hz4 (hΛ u) (hΛ v)).mpr (hCob u v huv)

end SquaredConnectionTSymmetry

/-! ### Group 4: Eigenstate-Balanced `O(a₀)` Single-Pole Bianchi Cancellation -/

section SinglePoleBianchiCancellation

variable {V ι : Type*} [Fintype V] [DecidableEq V] [Fintype ι]

/-- `a₀`-independent linear coefficient cochain for `G = a₀ |u₀⟩⟨u₀| + G_⊥`. -/
def singlePoleLinFlux (u0 : V → ℂ) (P : ι → Matrix V V ℂ) (G_perp : Matrix V V ℂ)
    (a b c : ι) : ℝ :=
  (Matrix.trace
    (P a * Matrix.vecMulVec u0 (star u0) * P c * G_perp * P b * G_perp +
     P a * G_perp * P c * Matrix.vecMulVec u0 (star u0) * P b * G_perp +
     P a * G_perp * P c * G_perp * P b * Matrix.vecMulVec u0 (star u0))).im

omit [Fintype V] [DecidableEq V] [Fintype ι] in
private lemma vecMulVec_eq_outerProj (u0 : V → ℂ) :
    Matrix.vecMulVec u0 (star u0) = outerProj u0 := by
  ext i j
  rfl

omit [DecidableEq V] [Fintype ι] in
private lemma im_quad_outerProj_swap {P : ι → Matrix V V ℂ} {G_perp : Matrix V V ℂ}
    (hP : ∀ t, (P t).IsHermitian) (hG : G_perp.IsHermitian) (u0 : V → ℂ) (x y : ι) :
    (Matrix.trace (outerProj u0 * P x * G_perp * P y)).im =
      -(Matrix.trace (outerProj u0 * P y * G_perp * P x)).im := by
  have hPi_herm : (outerProj u0).IsHermitian := by
    ext i j
    simp [Matrix.conjTranspose_apply, outerProj, mul_comm]
  have hadj : (outerProj u0 * P y * G_perp * P x)ᴴ = P x * G_perp * P y * outerProj u0 := by
    simp only [Matrix.conjTranspose_mul, hPi_herm.eq, (hP x).eq, (hP y).eq, hG.eq, Matrix.mul_assoc]
  have htr : Matrix.trace (outerProj u0 * P x * G_perp * P y) =
      Matrix.trace (outerProj u0 * P y * G_perp * P x)ᴴ := by
    rw [hadj]
    have hcyc : Matrix.trace (outerProj u0 * P x * G_perp * P y) =
        Matrix.trace (P x * G_perp * P y * outerProj u0) := by
      have h1 : outerProj u0 * P x * G_perp * P y = outerProj u0 * (P x * G_perp * P y) := by
        simp only [Matrix.mul_assoc]
      rw [h1, Matrix.trace_mul_comm]
    exact hcyc
  rw [htr, trace_conjTranspose_eq_star, RCLike.star_def, Complex.conj_im]

omit [DecidableEq V] [Fintype ι] in
private lemma outerProj_mul_mat_mul_outerProj (u0 : V → ℂ) (M : Matrix V V ℂ) :
    outerProj u0 * M * outerProj u0 = (star u0 ⬝ᵥ M.mulVec u0) • outerProj u0 := by
  ext i j
  simp only [Matrix.mul_apply, outerProj, Matrix.of_apply, Matrix.smul_apply, Matrix.mulVec,
    dotProduct, Pi.star_apply, smul_eq_mul, Finset.sum_mul, Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun r _ => Finset.sum_congr rfl fun k _ => ?_
  ring

omit [DecidableEq V] [Fintype ι] in
private lemma cechFlux_singlePole_split {u0 : V → ℂ} {P : ι → Matrix V V ℂ}
    {G_perp : Matrix V V ℂ} {s_ref : ℝ}
    (hP : ∀ t, (P t).IsHermitian) (hG : G_perp.IsHermitian)
    (hs : ∀ t, star u0 ⬝ᵥ (P t).mulVec u0 = (s_ref : ℂ)) (a0 : ℝ) (a b c : ι) :
    let θ : ι → ι → ℝ := fun x y =>
      s_ref * (Matrix.trace (outerProj u0 * P y * G_perp * P x)).im
    cechFlux P ((a0 : ℂ) • Matrix.vecMulVec u0 (star u0) + G_perp) a b c =
      a0 ^ 2 * cechCurl1 θ a b c + a0 * singlePoleLinFlux u0 P G_perp a b c +
        cechFlux P G_perp a b c := by
  intro θ
  rw [vecMulVec_eq_outerProj u0]
  unfold cechFlux singlePoleLinFlux
  rw [vecMulVec_eq_outerProj u0]
  set P0 : Matrix V V ℂ := outerProj u0
  set s : ℂ := (a0 : ℂ)
  have hexp :
      P a * (s • P0 + G_perp) * P c * (s • P0 + G_perp) * P b * (s • P0 + G_perp) =
        ((a0 ^ 3 : ℝ) : ℂ) • (P a * P0 * P c * P0 * P b * P0)
        + ((a0 ^ 2 : ℝ) : ℂ) •
            (P a * P0 * P c * P0 * P b * G_perp +
             P a * P0 * P c * G_perp * P b * P0 +
             P a * G_perp * P c * P0 * P b * P0)
        + s •
            (P a * P0 * P c * G_perp * P b * G_perp +
             P a * G_perp * P c * P0 * P b * G_perp +
             P a * G_perp * P c * G_perp * P b * P0)
        + P a * G_perp * P c * G_perp * P b * G_perp := by
    have hs2 : s * s = ((a0 ^ 2 : ℝ) : ℂ) := by simp only [s, Complex.ofReal_pow]; ring
    have hs3 : s * s * s = ((a0 ^ 3 : ℝ) : ℂ) := by simp only [s, Complex.ofReal_pow]; ring
    simp only [Matrix.mul_add, Matrix.add_mul, Matrix.mul_smul, Matrix.smul_mul,
      smul_add, smul_smul, Matrix.mul_assoc]
    rw [← mul_assoc s s s, hs3, hs2]
    abel
  rw [hexp, Matrix.trace_add, Matrix.trace_add, Matrix.trace_add, Complex.add_im, Complex.add_im,
    Complex.add_im, im_trace_real_smul (a0 ^ 3), im_trace_real_smul (a0 ^ 2),
    im_trace_real_smul a0]
  have hcube : (Matrix.trace (P a * P0 * P c * P0 * P b * P0)).im = 0 := by
    have h1 := rankOne_cechFlux_eq_zero hP u0 1 a b c
    simpa [cechFlux, P0] using h1
  have hquad1 :
      Matrix.trace (P a * P0 * P c * P0 * P b * G_perp) =
        (s_ref : ℂ) * Matrix.trace (P0 * P b * G_perp * P a) := by
    have hsplit : P a * P0 * P c * P0 * P b * G_perp =
        P a * (P0 * P c * P0) * P b * G_perp := by simp only [Matrix.mul_assoc]
    rw [hsplit, outerProj_mul_mat_mul_outerProj u0 (P c), hs c]
    have hsm : P a * ((s_ref : ℂ) • P0) * P b * G_perp =
        (s_ref : ℂ) • (P a * (P0 * P b * G_perp)) := by
      simp only [Matrix.mul_smul, Matrix.smul_mul, Matrix.mul_assoc]
    rw [hsm, Matrix.trace_smul, smul_eq_mul, Matrix.trace_mul_comm (P a) _]
  have hquad2 :
      Matrix.trace (P a * P0 * P c * G_perp * P b * P0) =
        (s_ref : ℂ) * Matrix.trace (P0 * P c * G_perp * P b) := by
    have hcyc : Matrix.trace (P a * P0 * P c * G_perp * P b * P0) =
        Matrix.trace (P b * (P0 * P a * P0) * P c * G_perp) := by
      have h1 : P a * P0 * P c * G_perp * P b * P0 =
          (P a * P0 * P c * G_perp) * (P b * P0) := by simp only [Matrix.mul_assoc]
      rw [h1, Matrix.trace_mul_comm]
      simp only [Matrix.mul_assoc]
    rw [hcyc, outerProj_mul_mat_mul_outerProj u0 (P a), hs a]
    have hsm : P b * ((s_ref : ℂ) • P0) * P c * G_perp =
        (s_ref : ℂ) • (P b * (P0 * P c * G_perp)) := by
      simp only [Matrix.mul_smul, Matrix.smul_mul, Matrix.mul_assoc]
    rw [hsm, Matrix.trace_smul, smul_eq_mul, Matrix.trace_mul_comm (P b) _]
  have hquad3 :
      Matrix.trace (P a * G_perp * P c * P0 * P b * P0) =
        (s_ref : ℂ) * Matrix.trace (P0 * P a * G_perp * P c) := by
    have hcyc : Matrix.trace (P a * G_perp * P c * P0 * P b * P0) =
        Matrix.trace ((P0 * P b * P0) * P a * G_perp * P c) := by
      have h1 : P a * G_perp * P c * P0 * P b * P0 =
          (P a * G_perp * P c) * (P0 * P b * P0) := by simp only [Matrix.mul_assoc]
      rw [h1, Matrix.trace_mul_comm]
      simp only [Matrix.mul_assoc]
    rw [hcyc, outerProj_mul_mat_mul_outerProj u0 (P b), hs b]
    have hsm : (s_ref : ℂ) • P0 * P a * G_perp * P c =
        (s_ref : ℂ) • (P0 * P a * G_perp * P c) := by
      simp only [Matrix.smul_mul]
    rw [hsm, Matrix.trace_smul, smul_eq_mul]
  have hq_im :
      (Matrix.trace (P a * P0 * P c * P0 * P b * G_perp +
        P a * P0 * P c * G_perp * P b * P0 +
        P a * G_perp * P c * P0 * P b * P0)).im = cechCurl1 θ a b c := by
    rw [Matrix.trace_add, Matrix.trace_add, Complex.add_im, Complex.add_im,
      hquad1, hquad2, hquad3]
    have hr : ∀ z : ℂ, ((s_ref : ℂ) * z).im = s_ref * z.im := fun z => by
      simp [Complex.mul_im]
    rw [hr, hr, hr, im_quad_outerProj_swap hP hG u0 a c]
    unfold cechCurl1
    simp only [θ, P0]
    ring
  rw [hcube, mul_zero, zero_add, hq_im]

omit [DecidableEq V] [Fintype ι] in
/-- **Corollary 4 (Eigenstate-Balanced `O(a₀)` Single-Pole Bianchi Cancellation)**:
When all cover patches equalize the resonant eigenstate probability `⟨u₀|P_t|u₀⟩ = s_ref`,
the Čech–Bianchi coboundary `d₂ Φ(a₀ |u₀⟩⟨u₀| + G_⊥)` is strictly affine in `a₀` (zero `a₀³` and
zero `a₀²` terms). -/
theorem singlePole_balanced_cechBianchi_linear {u0 : V → ℂ} {P : ι → Matrix V V ℂ}
    {G_perp : Matrix V V ℂ} {s_ref : ℝ}
    (hP : ∀ t, (P t).IsHermitian) (hG : G_perp.IsHermitian)
    (hs : ∀ t, star u0 ⬝ᵥ (P t).mulVec u0 = (s_ref : ℂ)) (a0 : ℝ) (a b c d : ι) :
    cechBianchi (cechFlux P ((a0 : ℂ) • Matrix.vecMulVec u0 (star u0) + G_perp)) a b c d =
      a0 * cechBianchi (singlePoleLinFlux u0 P G_perp) a b c d +
        cechBianchi (cechFlux P G_perp) a b c d := by
  let θ : ι → ι → ℝ := fun x y =>
    s_ref * (Matrix.trace (outerProj u0 * P y * G_perp * P x)).im
  have hfun :
      cechFlux P ((a0 : ℂ) • Matrix.vecMulVec u0 (star u0) + G_perp) =
        fun x y z =>
          a0 ^ 2 * cechCurl1 θ x y z + a0 * singlePoleLinFlux u0 P G_perp x y z +
            cechFlux P G_perp x y z := by
    funext x y z
    exact cechFlux_singlePole_split hP hG hs a0 x y z
  rw [hfun]
  have hcurl0 := cechBianchi_curl_eq_zero θ a b c d
  unfold cechBianchi cechCurl1 at hcurl0 ⊢
  linarith

end SinglePoleBianchiCancellation

/-! ### Group 5: Discrete Green–Kubo MSD Identity -/

section DiscreteGreenKubo

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- Heisenberg-evolved operator `X_k := (Uᴴ)^k * X * U^k`. -/
def heisenbergOp (U X : Matrix n n ℂ) (k : ℕ) : Matrix n n ℂ :=
  (Uᴴ) ^ k * X * U ^ k

/-- Discrete current (one-step displacement) `J := Uᴴ * X * U - X`. -/
def discreteCurrent (U X : Matrix n n ℂ) : Matrix n n ℂ :=
  heisenbergOp U X 1 - X

/-- Heisenberg velocity autocorrelation `C_J(m) := Tr(J * (Uᴴ)^m * J * U^m)`. -/
def currentAutocorr (U X : Matrix n n ℂ) (m : ℕ) : ℂ :=
  Matrix.trace (discreteCurrent U X * (Uᴴ) ^ m * discreteCurrent U X * U ^ m)

private lemma unitary_pow_right {U : Matrix n n ℂ} (hR : U * Uᴴ = 1) (k : ℕ) :
    U ^ k * (Uᴴ) ^ k = 1 := by
  induction k with
  | zero => simp
  | succ k ih =>
      rw [pow_succ, pow_succ']
      calc
        (U ^ k * U) * (Uᴴ * (Uᴴ) ^ k) = U ^ k * (U * Uᴴ) * (Uᴴ) ^ k := by
            simp only [Matrix.mul_assoc]
        _ = U ^ k * (Uᴴ) ^ k := by rw [hR, Matrix.mul_one]
        _ = 1 := ih

private lemma heisenberg_step_diff (U X : Matrix n n ℂ) (k : ℕ) :
    heisenbergOp U X (k + 1) - heisenbergOp U X k =
      (Uᴴ) ^ k * discreteCurrent U X * U ^ k := by
  unfold discreteCurrent heisenbergOp
  rw [pow_one, pow_one, pow_succ, pow_succ']
  simp only [Matrix.mul_sub, Matrix.sub_mul, Matrix.mul_assoc]

private lemma heisenberg_telescope (U X : Matrix n n ℂ) (N : ℕ) :
    heisenbergOp U X N - X =
      ∑ k ∈ Finset.range N, (Uᴴ) ^ k * discreteCurrent U X * U ^ k := by
  induction N with
  | zero =>
      rw [heisenbergOp, pow_zero, pow_zero, Matrix.one_mul, Matrix.mul_one, sub_self,
        Finset.range_zero, Finset.sum_empty]
  | succ N ih =>
      have hsplit : heisenbergOp U X (N + 1) - X =
          (heisenbergOp U X N - X) + (heisenbergOp U X (N + 1) - heisenbergOp U X N) := by abel
      rw [hsplit, ih, heisenberg_step_diff U X N, Finset.sum_range_succ]

private lemma current_step_trace_self {U X : Matrix n n ℂ} (hR : U * Uᴴ = 1) (N : ℕ) :
    Matrix.trace (((Uᴴ) ^ N * discreteCurrent U X * U ^ N) *
        ((Uᴴ) ^ N * discreteCurrent U X * U ^ N)) = currentAutocorr U X 0 := by
  let J := discreteCurrent U X
  calc
    Matrix.trace (((Uᴴ) ^ N * J * U ^ N) * ((Uᴴ) ^ N * J * U ^ N))
        = Matrix.trace ((Uᴴ) ^ N * (J * (U ^ N * (Uᴴ) ^ N) * J * U ^ N)) := by
            congr 1; simp only [Matrix.mul_assoc]
    _ = Matrix.trace ((J * J) * U ^ N * (Uᴴ) ^ N) := by
            rw [unitary_pow_right hR N, Matrix.mul_one, Matrix.trace_mul_comm]
    _ = Matrix.trace (J * J) := by
            rw [Matrix.mul_assoc, unitary_pow_right hR N, Matrix.mul_one]
    _ = currentAutocorr U X 0 := by
            simp [currentAutocorr, J]

private lemma current_step_trace_cross {U X : Matrix n n ℂ} (hR : U * Uᴴ = 1)
    {k N : ℕ} (hk : k ≤ N) :
    Matrix.trace (((Uᴴ) ^ k * discreteCurrent U X * U ^ k) *
        ((Uᴴ) ^ N * discreteCurrent U X * U ^ N)) = currentAutocorr U X (N - k) := by
  let J := discreteCurrent U X
  have hN : N = k + (N - k) := (Nat.add_sub_cancel' hk).symm
  have hpowL : U ^ k * (Uᴴ) ^ N = (Uᴴ) ^ (N - k) := by
    conv_lhs => rw [hN, pow_add]
    rw [← Matrix.mul_assoc, unitary_pow_right hR k, Matrix.one_mul]
  have hpowR : U ^ N * (Uᴴ) ^ k = U ^ (N - k) := by
    conv_lhs => rw [hN, add_comm, pow_add]
    rw [Matrix.mul_assoc, unitary_pow_right hR k, Matrix.mul_one]
  calc
    Matrix.trace (((Uᴴ) ^ k * J * U ^ k) * ((Uᴴ) ^ N * J * U ^ N))
        = Matrix.trace ((Uᴴ) ^ k * (J * (U ^ k * (Uᴴ) ^ N) * J * U ^ N)) := by
            congr 1; simp only [Matrix.mul_assoc]
    _ = Matrix.trace ((J * (Uᴴ) ^ (N - k) * J * U ^ N) * (Uᴴ) ^ k) := by
            rw [hpowL, Matrix.trace_mul_comm]
    _ = Matrix.trace (J * (Uᴴ) ^ (N - k) * J * (U ^ N * (Uᴴ) ^ k)) := by
            congr 1; simp only [Matrix.mul_assoc]
    _ = currentAutocorr U X (N - k) := by
            rw [hpowR]; rfl

/-- **Corollary 5 (Discrete Green–Kubo MSD Identity)**:
For unitary `U` and observable `X`, `Tr((X_N - X)²) = N C_J(0) + 2 ∑_{m=1}^{N-1} (N - m) C_J(m)`. -/
theorem discrete_green_kubo_trace_eq {U X : Matrix n n ℂ} (hR : U * Uᴴ = 1) (_hL : Uᴴ * U = 1)
    (N : ℕ) :
    Matrix.trace ((heisenbergOp U X N - X) * (heisenbergOp U X N - X)) =
      (N : ℂ) * currentAutocorr U X 0 +
        (2 : ℂ) * ∑ m ∈ Finset.Ico 1 N, ((N - m : ℕ) : ℂ) * currentAutocorr U X m := by
  induction N with
  | zero =>
      rw [heisenbergOp, pow_zero, pow_zero, Matrix.one_mul, Matrix.mul_one, sub_self,
        Matrix.zero_mul, Matrix.trace_zero]
      simp
  | succ N ih =>
      set D_N := heisenbergOp U X N - X
      set δ_N := (Uᴴ) ^ N * discreteCurrent U X * U ^ N
      have hnext : heisenbergOp U X (N + 1) - X = D_N + δ_N := by
        have hs : heisenbergOp U X (N + 1) - X =
            (heisenbergOp U X N - X) + (heisenbergOp U X (N + 1) - heisenbergOp U X N) := by abel
        rw [hs, heisenberg_step_diff U X N]
      rw [hnext, Matrix.add_mul, Matrix.mul_add, Matrix.mul_add,
        Matrix.trace_add, Matrix.trace_add, Matrix.trace_add]
      have hcomm : Matrix.trace (δ_N * D_N) = Matrix.trace (D_N * δ_N) :=
        Matrix.trace_mul_comm δ_N D_N
      have hself : Matrix.trace (δ_N * δ_N) = currentAutocorr U X 0 :=
        current_step_trace_self hR N
      have hcross :
          Matrix.trace (D_N * δ_N) =
            ∑ m ∈ Finset.Ico 1 (N + 1), currentAutocorr U X m := by
        rw [show D_N = ∑ k ∈ Finset.range N, (Uᴴ) ^ k * discreteCurrent U X * U ^ k from
          heisenberg_telescope U X N]
        rw [Finset.sum_mul, Matrix.trace_sum]
        have hstep :
            ∑ k ∈ Finset.range N,
                Matrix.trace (((Uᴴ) ^ k * discreteCurrent U X * U ^ k) * δ_N) =
              ∑ k ∈ Finset.range N, currentAutocorr U X (N - k) := by
          refine Finset.sum_congr rfl fun k hk => ?_
          have hkn : k ≤ N := (Finset.mem_range.mp hk).le
          exact current_step_trace_cross hR hkn
        rw [hstep]
        refine Finset.sum_bij (fun k _ => N - k) ?_ ?_ ?_ ?_
        · intro k hk
          have hklt : k < N := Finset.mem_range.mp hk
          exact Finset.mem_Ico.mpr ⟨by omega, by omega⟩
        · intro k₁ hk₁ k₂ hk₂ hEq
          have hk₁lt : k₁ < N := Finset.mem_range.mp hk₁
          have hk₂lt : k₂ < N := Finset.mem_range.mp hk₂
          omega
        · intro m hm
          rcases Finset.mem_Ico.mp hm with ⟨hm1, hmN⟩
          exact ⟨N - m, Finset.mem_range.mpr (by omega), by omega⟩
        · intro _ _; rfl
      have hsum_split :
          (∑ m ∈ Finset.Ico 1 N, ((N - m : ℕ) : ℂ) * currentAutocorr U X m) +
              (∑ m ∈ Finset.Ico 1 (N + 1), currentAutocorr U X m) =
            ∑ m ∈ Finset.Ico 1 (N + 1), ((N + 1 - m : ℕ) : ℂ) * currentAutocorr U X m := by
        rcases eq_or_ne N 0 with rfl | hN0
        · simp
        · have hIco : Finset.Ico 1 (N + 1) = insert N (Finset.Ico 1 N) := by
            ext m
            simp only [Finset.mem_insert, Finset.mem_Ico]
            omega
          have hN_not : N ∉ Finset.Ico 1 N := by simp
          rw [hIco, Finset.sum_insert hN_not, Finset.sum_insert hN_not]
          have hlast : ((N + 1 - N : ℕ) : ℂ) * currentAutocorr U X N = currentAutocorr U X N := by
            simp
          rw [hlast]
          have hinner :
              (∑ m ∈ Finset.Ico 1 N, ((N - m : ℕ) : ℂ) * currentAutocorr U X m) +
                  ∑ m ∈ Finset.Ico 1 N, currentAutocorr U X m =
                ∑ m ∈ Finset.Ico 1 N, ((N + 1 - m : ℕ) : ℂ) * currentAutocorr U X m := by
            rw [← Finset.sum_add_distrib]
            refine Finset.sum_congr rfl fun m hm => ?_
            have hmle : m ≤ N := (Finset.mem_Ico.mp hm).2.le
            have hcast : ((N + 1 - m : ℕ) : ℂ) = ((N - m : ℕ) : ℂ) + 1 := by
              rw [show N + 1 - m = (N - m) + 1 by omega]
              push_cast
              ring
            rw [hcast]
            ring
          calc
            (∑ m ∈ Finset.Ico 1 N, ↑(N - m) * currentAutocorr U X m) +
                (currentAutocorr U X N + ∑ x ∈ Finset.Ico 1 N, currentAutocorr U X x)
                = currentAutocorr U X N +
                    ((∑ m ∈ Finset.Ico 1 N, ↑(N - m) * currentAutocorr U X m) +
                      ∑ x ∈ Finset.Ico 1 N, currentAutocorr U X x) := by ring
            _ = currentAutocorr U X N +
                    ∑ x ∈ Finset.Ico 1 N, ↑(N + 1 - x) * currentAutocorr U X x := by
                    rw [hinner]
      rw [hcomm, hself, ih, hcross]
      push_cast
      linear_combination (2 : ℂ) * hsum_split

end DiscreteGreenKubo

end IncommensurateCut.NTCarry
