import IncommensurateCut.ArithmeticResolvent
import Mathlib.LinearAlgebra.Matrix.SchurComplement
import Mathlib.Analysis.Real.Sqrt
import Mathlib.Data.Complex.Basic
import Mathlib.Tactic

/-!
# Twisted Bass–Ihara Pencil, Dart Algebra & Rational `u₀ = 2/5` Nonsingularity (NT Round 5)

Formalizes the finite directed dart algebra and determinant identity underlying twisted
non-backtracking / Bass–Ihara zeta operators with gauge weights `ω : D → ℂ`:
1. **Involutive Dart Algebra (`dartInv_sq_eq_one`, `target_mul_dartInv_eq_source`,
   `source_mul_conj_eq_deg`, `target_mul_source_conj_eq_adj`, `bass_factorization`)**:
   Establishes `J_ω² = 1`, `T_ω J_ω = S`, `S Sᴴ = D_deg`, `T_ω Sᴴ = H_ω`, and Bass's exact
   factorization `(1 - u B_ω)(1 - u J_ω) = (1 - u²) 1 - u Sᴴ (T_ω - u S)`.
2. **Twisted Bass–Ihara Determinant Identity (`twisted_bass_ihara_det`)**:
   `(1 - u²)^|V| det(1 - u B_ω) det(1 - u J_ω) = (1 - u²)^|D| det(1 - u H_ω + u² (D_deg - 1))`.
3. **6-Regular Ramanujan Circle & Rational `u₀ = 2/5` Nonsingularity
   (`sixRegular_joukowski_ramanujan_half`, `ihara_twoFifths_isUnit`, `ihara_twoFifths_pencil_isUnit`)**:
   Shows `|u₀|² = 1/5` on the 6-regular Ramanujan circle solves `u₀⁻¹ + 5 u₀ = 1/2`, and proves
   via `ArithmeticResolvent` (`det_sub_rat_smul_ne_zero` at `25/2`) that the rational real-axis
   Bass–Ihara pencil at `u₀ = 2/5` is unconditionally invertible for any Hermitian `ℤ[i]` pair `(A, D)`.
-/

namespace IncommensurateCut.NTCarry

open Matrix IncommensurateCut

section DartAlgebraAndBassIhara

variable {V D : Type*} [Fintype V] [DecidableEq V] [Fintype D] [DecidableEq D]

/-- Source incidence matrix `S_{vd} = 1_{s(d) = v}`. -/
def sourceMat (s : D → V) : Matrix V D ℂ :=
  Matrix.of fun v d => if s d = v then 1 else 0

/-- Twisted target incidence matrix `(T_ω)_{vd} = ω(d) 1_{t(d) = v}`. -/
def twistedTargetMat (t : D → V) (ω : D → ℂ) : Matrix V D ℂ :=
  Matrix.of fun v d => if t d = v then ω d else 0

/-- Twisted dart-reversal involution matrix `(J_ω)_{d₁ d₂} = ω(d₂) 1_{d₁ = ι(d₂)}`. -/
def dartInvMat (ι : D → D) (ω : D → ℂ) : Matrix D D ℂ :=
  Matrix.of fun d₁ d₂ => if d₁ = ι d₂ then ω d₂ else 0

/-- Out-degree diagonal matrix `(D_deg)_{vv} = #{d ∈ D | s(d) = v}`. -/
def degMat (s : D → V) : Matrix V V ℂ :=
  Matrix.diagonal fun v => ((Finset.univ.filter fun d => s d = v).card : ℂ)

/-- Twisted multigraph adjacency matrix `(H_ω)_{v₁ v₂} = ∑_{s(d)=v₂, t(d)=v₁} ω(d)`. -/
def twistedAdjMat (s t : D → V) (ω : D → ℂ) : Matrix V V ℂ :=
  Matrix.of fun v₁ v₂ => ∑ d : D, if s d = v₂ ∧ t d = v₁ then ω d else 0

/-- Twisted Hashimoto non-backtracking matrix `(B_ω)_{d₁ d₂} = ω(d₂) 1_{s(d₁) = t(d₂) ∧ d₁ ≠ ι(d₂)}`. -/
def hashimotoMat (s t : D → V) (ι : D → D) (ω : D → ℂ) : Matrix D D ℂ :=
  Matrix.of fun d₁ d₂ => if s d₁ = t d₂ ∧ d₁ ≠ ι d₂ then ω d₂ else 0

omit [Fintype V] [DecidableEq V] in
/-- **Dart Identity 1**: `J_ω * J_ω = 1` when `ι(ι d) = d` and `ω(ι d) ω(d) = 1`. -/
theorem dartInv_sq_eq_one (ι : D → D) (ω : D → ℂ)
    (hι_inv : ∀ d, ι (ι d) = d) (hω_mul : ∀ d, ω (ι d) * ω d = 1) :
    dartInvMat ι ω * dartInvMat ι ω = 1 := by
  ext d₁ d₂
  simp only [Matrix.mul_apply, dartInvMat, Matrix.of_apply, Matrix.one_apply]
  have hsingle : ∀ k ∈ (Finset.univ : Finset D), k ≠ ι d₂ →
      (if d₁ = ι k then ω k else 0) * (if k = ι d₂ then ω d₂ else 0) = 0 := by
    intro k _ hk
    simp [hk]
  rw [Finset.sum_eq_single (ι d₂) hsingle (fun h => False.elim (h (Finset.mem_univ _)))]
  rw [if_pos rfl, hι_inv]
  by_cases h : d₁ = d₂
  · subst h; simp [hω_mul]
  · simp [h]

omit [Fintype V] in
/-- **Dart Identity 2**: `T_ω * J_ω = S` when `s(ι d) = t(d)` and `ω(ι d) ω(d) = 1`. -/
theorem target_mul_dartInv_eq_source (s t : D → V) (ι : D → D) (ω : D → ℂ)
    (hι_inv : ∀ d, ι (ι d) = d) (hι_st : ∀ d, s (ι d) = t d)
    (hω_mul : ∀ d, ω (ι d) * ω d = 1) :
    twistedTargetMat t ω * dartInvMat ι ω = sourceMat s := by
  ext v d₂
  simp only [Matrix.mul_apply, twistedTargetMat, dartInvMat, sourceMat, Matrix.of_apply]
  have hsingle : ∀ k ∈ (Finset.univ : Finset D), k ≠ ι d₂ →
      (if t k = v then ω k else 0) * (if k = ι d₂ then ω d₂ else 0) = 0 := by
    intro k _ hk
    simp [hk]
  rw [Finset.sum_eq_single (ι d₂) hsingle (fun h => False.elim (h (Finset.mem_univ _)))]
  rw [if_pos rfl]
  have hst : t (ι d₂) = s d₂ := by simpa [hι_inv] using (hι_st (ι d₂)).symm
  rw [hst]
  by_cases hs : s d₂ = v
  · simp [hs, hω_mul]
  · simp [hs]

omit [Fintype V] [DecidableEq D] in
/-- **Dart Identity 3**: `S * Sᴴ = D_deg`. -/
theorem source_mul_conj_eq_deg (s : D → V) :
    sourceMat s * (sourceMat s)ᴴ = degMat s := by
  ext v₁ v₂
  simp only [Matrix.mul_apply, Matrix.conjTranspose_apply, sourceMat, degMat, Matrix.of_apply,
    Matrix.diagonal_apply]
  by_cases hv : v₁ = v₂
  · subst hv
    simp only [Finset.card_filter]
    push_cast
    refine Finset.sum_congr rfl fun d _ => ?_
    by_cases hs : s d = v₁ <;> simp [hs]
  · simp only [if_neg hv]
    refine Finset.sum_eq_zero fun d _ => ?_
    by_cases hs1 : s d = v₁ <;> by_cases hs2 : s d = v₂
    · exact False.elim (hv (hs1.symm.trans hs2))
    · simp [hs1, hv]
    · simp [hs2, Ne.symm hv]
    · simp [hs1, hs2]

omit [Fintype V] [DecidableEq D] in
/-- **Dart Identity 4**: `T_ω * Sᴴ = H_ω`. -/
theorem target_mul_source_conj_eq_adj (s t : D → V) (ω : D → ℂ) :
    twistedTargetMat t ω * (sourceMat s)ᴴ = twistedAdjMat s t ω := by
  ext v₁ v₂
  simp only [Matrix.mul_apply, Matrix.conjTranspose_apply, twistedTargetMat, sourceMat,
    twistedAdjMat, Matrix.of_apply]
  refine Finset.sum_congr rfl fun d _ => ?_
  by_cases hs : s d = v₂ <;> by_cases ht : t d = v₁ <;> simp [hs, ht]

omit [Fintype D] in
private lemma hashimoto_add_dartInv_eq (s t : D → V) (ι : D → D) (ω : D → ℂ)
    (hι_st : ∀ d, s (ι d) = t d) :
    hashimotoMat s t ι ω + dartInvMat ι ω = (sourceMat s)ᴴ * twistedTargetMat t ω := by
  ext d₁ d₂
  simp only [Matrix.add_apply, Matrix.mul_apply, Matrix.conjTranspose_apply,
    hashimotoMat, dartInvMat, sourceMat, twistedTargetMat, Matrix.of_apply]
  have hsingle : ∀ v ∈ (Finset.univ : Finset V), v ≠ s d₁ →
      star (if s d₁ = v then (1 : ℂ) else 0) * (if t d₂ = v then ω d₂ else 0) = 0 := by
    intro v _ hv
    simp [Ne.symm hv]
  rw [Finset.sum_eq_single (s d₁) hsingle (fun h => False.elim (h (Finset.mem_univ _)))]
  rw [if_pos rfl, star_one, one_mul]
  by_cases heq : d₁ = ι d₂
  · subst heq
    have hst : t d₂ = s (ι d₂) := (hι_st d₂).symm
    simp [hst]
  · by_cases hst : t d₂ = s d₁
    · simp [hst.symm, heq]
    · simp [hst, Ne.symm hst, heq]

/-- **Dart Identity 5 (Bass Factorization)**:
`(1 - u B_ω)(1 - u J_ω) = (1 - u²) 1 - u Sᴴ (T_ω - u S)`. -/
theorem bass_factorization (s t : D → V) (ι : D → D) (ω : D → ℂ)
    (hι_inv : ∀ d, ι (ι d) = d) (hι_st : ∀ d, s (ι d) = t d)
    (hω_mul : ∀ d, ω (ι d) * ω d = 1) (u : ℂ) :
    ((1 : Matrix D D ℂ) - u • hashimotoMat s t ι ω) *
        ((1 : Matrix D D ℂ) - u • dartInvMat ι ω) =
      (1 - u ^ 2) • (1 : Matrix D D ℂ) -
        u • ((sourceMat s)ᴴ * (twistedTargetMat t ω - u • sourceMat s)) := by
  let S := sourceMat s
  let T := twistedTargetMat t ω
  let J := dartInvMat ι ω
  let B := hashimotoMat s t ι ω
  have hBJ : B + J = Sᴴ * T := hashimoto_add_dartInv_eq s t ι ω hι_st
  have hB : B = Sᴴ * T - J := eq_sub_of_add_eq hBJ
  have hTJ : T * J = S := target_mul_dartInv_eq_source s t ι ω hι_inv hι_st hω_mul
  have hJJ : J * J = 1 := dartInv_sq_eq_one ι ω hι_inv hω_mul
  have hmulBJ : B * J = Sᴴ * S - 1 := by
    rw [hB, Matrix.sub_mul, Matrix.mul_assoc, hTJ, hJJ]
  calc
    (1 - u • B) * (1 - u • J)
        = 1 - u • (B + J) + (u * u) • (B * J) := by
            ext i j
            simp only [Matrix.sub_mul, Matrix.mul_sub, Matrix.one_mul, Matrix.mul_one,
              Matrix.smul_mul, Matrix.mul_smul, Matrix.add_apply, Matrix.sub_apply,
              Matrix.smul_apply, smul_eq_mul]
            ring
    _ = 1 - u • (Sᴴ * T) + (u * u) • (Sᴴ * S - 1) := by rw [hBJ, hmulBJ]
    _ = (1 - u ^ 2) • (1 : Matrix D D ℂ) - u • (Sᴴ * (T - u • S)) := by
            ext i j
            simp only [Matrix.mul_sub, Matrix.mul_smul, Matrix.add_apply, Matrix.sub_apply,
              Matrix.smul_apply, Matrix.one_apply, smul_eq_mul]
            ring

/-- **Twisted Bass–Ihara Determinant Identity**:
For every directed dart graph with `1 - u² ≠ 0`:
`(1 - u²)^|V| det(1 - u B_ω) det(1 - u J_ω) = (1 - u²)^|D| det(1 - u H_ω + u² (D_deg - 1))`. -/
theorem twisted_bass_ihara_det (s t : D → V) (ι : D → D) (ω : D → ℂ)
    (hι_inv : ∀ d, ι (ι d) = d) (hι_st : ∀ d, s (ι d) = t d)
    (hω_mul : ∀ d, ω (ι d) * ω d = 1) (u : ℂ) (hu : 1 - u ^ 2 ≠ 0) :
    (1 - u ^ 2) ^ Fintype.card V *
        ((1 - u • hashimotoMat s t ι ω).det * (1 - u • dartInvMat ι ω).det) =
      (1 - u ^ 2) ^ Fintype.card D *
        (1 - u • twistedAdjMat s t ω + u ^ 2 • (degMat s - 1)).det := by
  let S := sourceMat s
  let T := twistedTargetMat t ω
  let A : Matrix D D ℂ := (1 - u ^ 2) • 1
  let C : Matrix V D ℂ := T - u • S
  let Bblk : Matrix D V ℂ := u • Sᴴ
  let M : Matrix (D ⊕ V) (D ⊕ V) ℂ := Matrix.fromBlocks A Bblk C 1
  have hlhs : M.det = (1 - u • hashimotoMat s t ι ω).det * (1 - u • dartInvMat ι ω).det := by
    have h1 := Matrix.det_fromBlocks_one₂₂ A Bblk C
    have h2 : A - Bblk * C =
        (1 - u ^ 2) • (1 : Matrix D D ℂ) - u • (Sᴴ * (T - u • S)) := by
      dsimp only [A, Bblk, C]
      rw [Matrix.smul_mul]
    rw [← bass_factorization s t ι ω hι_inv hι_st hω_mul u] at h2
    rw [show M = Matrix.fromBlocks A Bblk C 1 from rfl, h1, h2, Matrix.det_mul]
  let c : ℂ := 1 - u ^ 2
  have hAinv_eq1 : A * (c⁻¹ • (1 : Matrix D D ℂ)) = 1 := by
    dsimp only [A, c]
    rw [Matrix.smul_mul, Matrix.mul_smul, smul_smul, Matrix.one_mul, mul_inv_cancel₀ hu, one_smul]
  have hAinv_eq2 : (c⁻¹ • (1 : Matrix D D ℂ)) * A = 1 := by
    dsimp only [A, c]
    rw [Matrix.smul_mul, Matrix.mul_smul, smul_smul, Matrix.one_mul, inv_mul_cancel₀ hu, one_smul]
  let invA : Invertible A := ⟨c⁻¹ • 1, hAinv_eq2, hAinv_eq1⟩
  have hrhs : M.det = c ^ Fintype.card D *
      (1 - (u * c⁻¹) • (twistedAdjMat s t ω - u • degMat s)).det := by
    rw [show M = Matrix.fromBlocks A Bblk C 1 from rfl,
      @Matrix.det_fromBlocks₁₁ D V ℂ _ _ _ _ _ A Bblk C 1 invA]
    have hdetA : A.det = c ^ Fintype.card D := by
      dsimp only [A, c]
      rw [Matrix.det_smul, Matrix.det_one, mul_one]
    have hCSB : C * (@Invertible.invOf (Matrix D D ℂ) _ _ A invA) * Bblk =
        (u * c⁻¹) • (twistedAdjMat s t ω - u • degMat s) := by
      dsimp only [C, Bblk]
      have hinvOfA : @Invertible.invOf (Matrix D D ℂ) _ _ A invA = c⁻¹ • (1 : Matrix D D ℂ) := rfl
      rw [hinvOfA, Matrix.mul_smul _ u Sᴴ, Matrix.mul_smul _ c⁻¹ _, Matrix.mul_one,
        Matrix.smul_mul, smul_smul, mul_comm u c⁻¹]
      have hsub : (T - u • S) * Sᴴ = twistedAdjMat s t ω - u • degMat s := by
        rw [Matrix.sub_mul, Matrix.smul_mul, target_mul_source_conj_eq_adj,
          source_mul_conj_eq_deg]
      rw [hsub]
    rw [hdetA, hCSB]
  have hscale :
      c ^ Fintype.card V * (1 - (u * c⁻¹) • (twistedAdjMat s t ω - u • degMat s)).det =
        (1 - u • twistedAdjMat s t ω + u ^ 2 • (degMat s - 1)).det := by
    rw [← Matrix.det_smul]
    congr 1
    calc
      c • (1 - (u * c⁻¹) • (twistedAdjMat s t ω - u • degMat s))
          = c • (1 : Matrix V V ℂ) - (c * (u * c⁻¹)) • (twistedAdjMat s t ω - u • degMat s) := by
              rw [smul_sub, smul_smul]
      _ = (1 - u ^ 2) • (1 : Matrix V V ℂ) - u • (twistedAdjMat s t ω - u • degMat s) := by
              rw [show c * (u * c⁻¹) = u by rw [mul_comm u c⁻¹, ← mul_assoc, mul_inv_cancel₀ hu, one_mul]]
      _ = 1 - u • twistedAdjMat s t ω + u ^ 2 • (degMat s - 1) := by
              rw [smul_sub, smul_sub, smul_smul, sub_smul, one_smul, ← sq]
              abel
  calc
    c ^ Fintype.card V * ((1 - u • hashimotoMat s t ι ω).det * (1 - u • dartInvMat ι ω).det)
        = c ^ Fintype.card V * M.det := by rw [hlhs]
    _ = c ^ Fintype.card V * (c ^ Fintype.card D *
          (1 - (u * c⁻¹) • (twistedAdjMat s t ω - u • degMat s)).det) := by rw [hrhs]
    _ = c ^ Fintype.card D * (c ^ Fintype.card V *
          (1 - (u * c⁻¹) • (twistedAdjMat s t ω - u • degMat s)).det) := by ring
    _ = c ^ Fintype.card D * (1 - u • twistedAdjMat s t ω + u ^ 2 • (degMat s - 1)).det := by
          rw [hscale]

end DartAlgebraAndBassIhara

/-! ### Group 3: 6-Regular Ramanujan Circle & Rational `u₀ = 2/5` Nonsingularity -/

section SixRegularAndTwoFifths

/-- **Bass–Ihara 6-Regular Ramanujan Equivalence**:
On the `(d-1) = 5` Ramanujan circle `|u₀|² = 1/5`, the complex parameter
`u₀ = (1 + i√79) / 20` solves `u₀⁻¹ + 5 u₀ = 1/2`. -/
theorem sixRegular_joukowski_ramanujan_half :
    let u0 : ℂ := ((1 : ℂ) + Complex.I * (Real.sqrt 79 : ℂ)) / 20
    Complex.normSq u0 = 1 / 5 ∧ u0⁻¹ + 5 * u0 = (1 / 2 : ℂ) := by
  intro u0
  have hsqrt : Real.sqrt 79 ^ 2 = 79 := Real.sq_sqrt (by norm_num)
  have hre : u0.re = 1 / 20 := by
    simp [u0, Complex.add_re, Complex.mul_re]
  have him : u0.im = Real.sqrt 79 / 20 := by
    simp [u0, Complex.add_im, Complex.mul_im]
  have hnsq : Complex.normSq u0 = 1 / 5 := by
    rw [Complex.normSq_apply, hre, him]
    nlinarith [hsqrt]
  have hu0_ne : u0 ≠ 0 := by
    intro h0
    rw [h0, Complex.normSq_zero] at hnsq
    norm_num at hnsq
  have hstar_prod : u0 * star u0 = ((Complex.normSq u0 : ℝ) : ℂ) := by
    apply Complex.ext
    · simp only [Complex.mul_re, RCLike.star_def, Complex.conj_re, Complex.conj_im,
        Complex.ofReal_re, Complex.normSq_apply]
      ring
    · simp only [Complex.mul_im, RCLike.star_def, Complex.conj_re, Complex.conj_im,
        Complex.ofReal_im]
      ring
  have hinv_mul : u0 * (5 * star u0) = 1 := by
    rw [← mul_assoc, mul_comm u0 5, mul_assoc, hstar_prod, hnsq]
    norm_num
  have hinv : u0⁻¹ = 5 * star u0 := by
    calc u0⁻¹ = u0⁻¹ * 1 := (mul_one _).symm
      _ = u0⁻¹ * (u0 * (5 * star u0)) := by rw [hinv_mul]
      _ = (u0⁻¹ * u0) * (5 * star u0) := (mul_assoc _ _ _).symm
      _ = 5 * star u0 := by rw [inv_mul_cancel₀ hu0_ne, one_mul]
  refine ⟨hnsq, ?_⟩
  rw [hinv]
  apply Complex.ext
  · simp [u0, Complex.add_re, Complex.mul_re]
    norm_num
  · simp [u0, Complex.add_im, Complex.mul_im]
    ring

variable {E : Type*} [Fintype E] [DecidableEq E]

/-- **Rational `u₀ = 2/5` Ihara Nonsingularity (`5 A - 2 (D - 1) - 25/2 • 1`)**:
For any Hermitian Gaussian-integer matrices `A_Z` and degree matrix `D_Z`, lifting `5 A - 2(D - 1)`
shifted by `25 / 2` is unconditionally invertible (`den(25/2) = 2 ≠ 1`). -/
theorem ihara_twoFifths_isUnit {A_Z D_Z : Matrix E E GaussianInt}
    (hA : A_Zᴴ = A_Z) (hD : D_Zᴴ = D_Z) :
    IsUnit ((5 : ℂ) • (A_Z.map GaussianInt.toComplex) -
      (2 : ℂ) • (D_Z.map GaussianInt.toComplex - 1) - (25 / 2 : ℂ) • 1) := by
  let K_Z : Matrix E E GaussianInt := (5 : GaussianInt) • A_Z - (2 : GaussianInt) • (D_Z - 1)
  have hK_herm : K_Zᴴ = K_Z := by
    dsimp only [K_Z]
    rw [Matrix.conjTranspose_sub, Matrix.conjTranspose_smul, Matrix.conjTranspose_smul,
      Matrix.conjTranspose_sub, Matrix.conjTranspose_one, hA, hD]
    have h5 : star (5 : GaussianInt) = 5 := by ext <;> simp
    have h2 : star (2 : GaussianInt) = 2 := by ext <;> simp
    rw [h5, h2]
  have hK_map :
      K_Z.map GaussianInt.toComplex =
        (5 : ℂ) • (A_Z.map GaussianInt.toComplex) -
          (2 : ℂ) • (D_Z.map GaussianInt.toComplex - 1) := by
    ext i j
    by_cases hij : i = j <;> simp [K_Z, hij, GaussianInt.toComplex_def] <;> ring
  have hdet := det_sub_rat_smul_ne_zero hK_herm (q := (25 / 2 : ℚ)) (by norm_num)
  have h25 : ((25 / 2 : ℚ) : ℂ) = (25 / 2 : ℂ) := by norm_num
  rw [hK_map, h25] at hdet
  rw [Matrix.isUnit_iff_isUnit_det]
  exact isUnit_iff_ne_zero.mpr hdet

/-- **Rational `u₀ = 2/5` Twisted Bass–Ihara Pencil Invertibility**:
`1 - (2/5) A + (2/5)² (D - 1)` is unconditionally invertible for Hermitian `ℤ[i]` `(A, D)`. -/
theorem ihara_twoFifths_pencil_isUnit {A_Z D_Z : Matrix E E GaussianInt}
    (hA : A_Zᴴ = A_Z) (hD : D_Zᴴ = D_Z) :
    IsUnit ((1 : Matrix E E ℂ) - (2 / 5 : ℂ) • (A_Z.map GaussianInt.toComplex) +
      ((2 / 5 : ℂ) ^ 2) • (D_Z.map GaussianInt.toComplex - 1)) := by
  have hU := ihara_twoFifths_isUnit hA hD
  have hdetU :
      ((5 : ℂ) • (A_Z.map GaussianInt.toComplex) -
        (2 : ℂ) • (D_Z.map GaussianInt.toComplex - 1) - (25 / 2 : ℂ) • 1).det ≠ 0 :=
    isUnit_iff_ne_zero.mp ((Matrix.isUnit_iff_isUnit_det _).mp hU)
  have hrel :
      (1 : Matrix E E ℂ) - (2 / 5 : ℂ) • (A_Z.map GaussianInt.toComplex) +
        ((2 / 5 : ℂ) ^ 2) • (D_Z.map GaussianInt.toComplex - 1) =
      (-2 / 25 : ℂ) • ((5 : ℂ) • (A_Z.map GaussianInt.toComplex) -
        (2 : ℂ) • (D_Z.map GaussianInt.toComplex - 1) - (25 / 2 : ℂ) • 1) := by
    ext i j
    simp only [Matrix.add_apply, Matrix.sub_apply, Matrix.smul_apply, smul_eq_mul]
    ring
  rw [Matrix.isUnit_iff_isUnit_det, hrel, Matrix.det_smul, isUnit_iff_ne_zero]
  exact mul_ne_zero (pow_ne_zero _ (by norm_num)) hdetU

end SixRegularAndTwoFifths

end IncommensurateCut.NTCarry
