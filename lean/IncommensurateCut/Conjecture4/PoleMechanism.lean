import Mathlib.LinearAlgebra.Matrix.NonsingularInverse
import Mathlib.LinearAlgebra.Matrix.Hermitian
import Mathlib.LinearAlgebra.Matrix.Trace
import Mathlib.Data.Complex.Basic
import Mathlib.Tactic
import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.UniformCoverDivergence

/-!
# Real-Axis Pole Mechanism, Identity-Shift Invariance & Rational Cauchy PV Resolvent
(Conjecture 4, Round 2 — Theorem 5)

Formalizes the exact finite-`N` algebraic mechanism underlying real-axis micro-pole exactness
and rational Cauchy principal-value regularization for the Čech–Wilson 2-cochain
`cechFlux P G a b c := Im(Tr(P_a * G * P_c * G * P_b * G))`:

1. **Identity-Shift Invariance (`cechFlux_add_real_smul_one`)**:
   For Hermitian `G`, Hermitian pairwise-commuting projectors/operators `P x`
   (`P x * P y = P y * P x`), and any real scalar `α : ℝ`,
   `cechFlux P (G + (α : ℂ) • 1) a b c = cechFlux P G a b c`.
2. **Rank-1 Pole Vanishing (`rankOne_cechFlux_eq_zero`)**:
   For any Hermitian family `P`, vector `u : V → ℂ`, and `α : ℝ`,
   `cechFlux P ((α : ℂ) • outerProj u) a b c = 0`.
3. **Rank-2 Uniform-Patch Exactness & Bianchi Vanishing
   (`rankTwo_uniform_cechFlux_is_exact`, `rankTwo_uniform_cechBianchi_eq_zero`)**:
   If `u, v : V → ℂ` have patch-uniform diagonal weights
   `star u ⬝ᵥ (P x).mulVec u = (c1 : ℂ)` and `star v ⬝ᵥ (P x).mulVec v = (c2 : ℂ)` (`c1, c2 : ℝ`),
   then for any `α, β : ℝ`, the rank-2 Čech–Wilson flux
   `cechFlux P ((α : ℂ) • outerProj u + (β : ℂ) • outerProj v) a b c`
   equals the exact 1-coboundary `cechCurl1 θ a b c` with
   `θ x y = (α ^ 2 * β * c1 - α * β ^ 2 * c2) * ((star u ⬝ᵥ (P y).mulVec v) * (star v ⬝ᵥ (P x).mulVec u)).im`,
   and its Čech–Bianchi defect vanishes identically (`cechBianchi (...) a b c d = 0`).
4. **Rational Cauchy Principal-Value Resolvent (`isUnit_pvDenom`, `pvResolvent_isHermitian`)**:
   For any Hermitian `H : Matrix V V ℂ` and real `E0, η : ℝ` with `η ≠ 0`, setting
   `Δ := H - (E0 : ℂ) • 1` and `pvDenom := Δ * Δ + ((η ^ 2 : ℝ) : ℂ) • 1`,
   `pvDenom` is unconditionally invertible (`IsUnit pvDenom`) and the Cauchy principal-value
   resolvent `pvResolvent H E0 η := Δ * pvDenom⁻¹` is strictly Hermitian.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section PoleMechanism

variable {V ι : Type*} [Fintype V] [DecidableEq V]

/-! ### Helper Lemmas: Hermitian Traces & Dot-Product Adjoints -/

omit [DecidableEq V] in
/-- If `Tr(Mᴴ) = Tr(M)`, then `(Tr M).im = 0`. -/
lemma im_trace_eq_zero_of_trace_conjTranspose {M : Matrix V V ℂ}
    (h : Matrix.trace Mᴴ = Matrix.trace M) : (Matrix.trace M).im = 0 := by
  have hstar : star (Matrix.trace M) = Matrix.trace M := by
    rw [← trace_conjTranspose_eq_star, h]
  have him := congrArg Complex.im hstar
  simp only [RCLike.star_def, Complex.conj_im] at him
  linarith

omit [DecidableEq V] in
/-- Real scalar scaling multiplies `(Tr M).im` by `r`. -/
lemma im_trace_real_smul (r : ℝ) (M : Matrix V V ℂ) :
    (Matrix.trace ((r : ℂ) • M)).im = r * (Matrix.trace M).im := by
  rw [Matrix.trace_smul, smul_eq_mul, Complex.mul_im, Complex.ofReal_re, Complex.ofReal_im]
  ring

omit [DecidableEq V] in
/-- Product of commuting Hermitian matrices is Hermitian. -/
lemma isHermitian_mul_of_comm {A B : Matrix V V ℂ}
    (hA : A.IsHermitian) (hB : B.IsHermitian) (hcomm : A * B = B * A) :
    (A * B).IsHermitian := by
  rw [Matrix.IsHermitian, Matrix.conjTranspose_mul, hA.eq, hB.eq, hcomm]

omit [DecidableEq V] in
/-- Triple product of pairwise-commuting Hermitian matrices is Hermitian. -/
lemma isHermitian_mul_three_of_comm {A B C : Matrix V V ℂ}
    (hA : A.IsHermitian) (hB : B.IsHermitian) (hC : C.IsHermitian)
    (hAB : A * B = B * A) (hAC : A * C = C * A) (hBC : B * C = C * B) :
    (A * B * C).IsHermitian := by
  rw [Matrix.IsHermitian, Matrix.conjTranspose_mul, Matrix.conjTranspose_mul, hA.eq, hB.eq, hC.eq]
  calc
    C * (B * A) = C * (A * B) := by rw [hAB]
    _ = (C * A) * B := by rw [Matrix.mul_assoc]
    _ = (A * C) * B := by rw [hAC]
    _ = A * (C * B) := by rw [Matrix.mul_assoc]
    _ = A * (B * C) := by rw [hBC]
    _ = A * B * C := by rw [Matrix.mul_assoc]

omit [DecidableEq V] in
/-- The trace of a Hermitian matrix has vanishing imaginary part. -/
lemma im_trace_isHermitian {A : Matrix V V ℂ} (hA : A.IsHermitian) :
    (Matrix.trace A).im = 0 :=
  im_trace_eq_zero_of_trace_conjTranspose (by rw [hA.eq])

omit [DecidableEq V] in
/-- The trace of a product of two Hermitian matrices has vanishing imaginary part. -/
lemma im_trace_mul_isHermitian {A B : Matrix V V ℂ}
    (hA : A.IsHermitian) (hB : B.IsHermitian) :
    (Matrix.trace (A * B)).im = 0 := by
  apply im_trace_eq_zero_of_trace_conjTranspose
  rw [Matrix.conjTranspose_mul, hA.eq, hB.eq, Matrix.trace_mul_comm]

omit [DecidableEq V] in
/-- The trace of `A * G * B * G` for Hermitian `A, B, G` has vanishing imaginary part. -/
lemma im_trace_quad_isHermitian {A B G : Matrix V V ℂ}
    (hA : A.IsHermitian) (hB : B.IsHermitian) (hG : G.IsHermitian) :
    (Matrix.trace (A * G * B * G)).im = 0 := by
  apply im_trace_eq_zero_of_trace_conjTranspose
  have hadj : (A * G * B * G)ᴴ = (G * B * G) * A := by
    simp only [Matrix.conjTranspose_mul, hA.eq, hB.eq, hG.eq, Matrix.mul_assoc]
  rw [hadj, Matrix.trace_mul_comm]
  congr 1
  simp only [Matrix.mul_assoc]

/-! ### Theorem 5a: Identity-Shift Invariance of `cechFlux` -/

/-- **Main Theorem 5a (Identity-Shift Invariance of Čech–Wilson Flux)**:
For Hermitian `G`, Hermitian pairwise-commuting `P x` (`P x * P y = P y * P x`),
and any real scalar `α : ℝ`, shifting `G ↦ G + α I` leaves `cechFlux` identically unchanged. -/
theorem cechFlux_add_real_smul_one {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian)
    (hcomm : ∀ x y, P x * P y = P y * P x) (α : ℝ) (a b c : ι) :
    cechFlux P (G + (α : ℂ) • (1 : Matrix V V ℂ)) a b c = cechFlux P G a b c := by
  unfold cechFlux
  set s : ℂ := (α : ℂ)
  have hexp :
      P a * (G + s • 1) * P c * (G + s • 1) * P b * (G + s • 1) =
        P a * G * P c * G * P b * G
        + s • (P a * P c * G * P b * G)
        + s • (P a * G * P c * P b * G)
        + (s * s) • (P a * P c * P b * G)
        + s • (P a * G * P c * G * P b)
        + (s * s) • (P a * P c * G * P b)
        + (s * s) • (P a * G * P c * P b)
        + (s * (s * s)) • (P a * P c * P b) := by
    have hgrp :
        P a * (G + s • 1) * P c * (G + s • 1) * P b * (G + s • 1) =
          ((P a * (G + s • 1)) * (P c * (G + s • 1))) * (P b * (G + s • 1)) := by
      simp only [Matrix.mul_assoc]
    rw [hgrp]
    simp only [Matrix.mul_add, Matrix.add_mul, Matrix.mul_smul, Matrix.smul_mul,
      Matrix.mul_one, smul_add, smul_smul, mul_assoc, add_assoc]
  rw [hexp]
  simp only [Matrix.trace_add, Complex.add_im]
  -- Hermiticity of pairwise and triple products of commuting Hermitian operators
  have hba : (P b * P a).IsHermitian :=
    isHermitian_mul_of_comm (hP b) (hP a) (hcomm b a)
  have hcb : (P c * P b).IsHermitian :=
    isHermitian_mul_of_comm (hP c) (hP b) (hcomm c b)
  have hac : (P a * P c).IsHermitian :=
    isHermitian_mul_of_comm (hP a) (hP c) (hcomm a c)
  have hcba : (P c * P b * P a).IsHermitian :=
    isHermitian_mul_three_of_comm (hP c) (hP b) (hP a) (hcomm c b) (hcomm c a) (hcomm b a)
  have hbac : (P b * P a * P c).IsHermitian :=
    isHermitian_mul_three_of_comm (hP b) (hP a) (hP c) (hcomm b a) (hcomm b c) (hcomm a c)
  have hacb : (P a * P c * P b).IsHermitian :=
    isHermitian_mul_three_of_comm (hP a) (hP c) (hP b) (hcomm a c) (hcomm a b) (hcomm c b)
  -- Each of the 7 lower-order terms has vanishing imaginary trace
  have ht2 : (Matrix.trace (s • (P a * G * P c * G * P b))).im = 0 := by
    have htr : Matrix.trace (P a * G * P c * G * P b) =
        Matrix.trace ((P b * P a) * G * P c * G) := by
      rw [Matrix.trace_mul_comm]
      congr 1; simp only [Matrix.mul_assoc]
    rw [im_trace_real_smul α, htr, im_trace_quad_isHermitian hba (hP c) hG, mul_zero]
  have ht3 : (Matrix.trace (s • (P a * G * P c * P b * G))).im = 0 := by
    have htr : Matrix.trace (P a * G * P c * P b * G) =
        Matrix.trace (P a * G * (P c * P b) * G) := by
      congr 1; simp only [Matrix.mul_assoc]
    rw [im_trace_real_smul α, htr, im_trace_quad_isHermitian (hP a) hcb hG, mul_zero]
  have ht4 : (Matrix.trace (s • (P a * P c * G * P b * G))).im = 0 := by
    rw [im_trace_real_smul α, im_trace_quad_isHermitian hac (hP b) hG, mul_zero]
  have ht5 : (Matrix.trace ((s * s) • (P a * G * P c * P b))).im = 0 := by
    have hs2 : s * s = ((α * α : ℝ) : ℂ) := by simp [s]
    have htr : Matrix.trace (P a * G * P c * P b) =
        Matrix.trace ((P c * P b * P a) * G) := by
      have h1 : P a * G * P c * P b = (P a * G) * (P c * P b) := by
        simp only [Matrix.mul_assoc]
      rw [h1, Matrix.trace_mul_comm]
      congr 1; simp only [Matrix.mul_assoc]
    rw [hs2, im_trace_real_smul (α * α), htr, im_trace_mul_isHermitian hcba hG, mul_zero]
  have ht6 : (Matrix.trace ((s * s) • (P a * P c * G * P b))).im = 0 := by
    have hs2 : s * s = ((α * α : ℝ) : ℂ) := by simp [s]
    have htr : Matrix.trace (P a * P c * G * P b) =
        Matrix.trace ((P b * P a * P c) * G) := by
      rw [Matrix.trace_mul_comm]
      congr 1; simp only [Matrix.mul_assoc]
    rw [hs2, im_trace_real_smul (α * α), htr, im_trace_mul_isHermitian hbac hG, mul_zero]
  have ht7 : (Matrix.trace ((s * s) • (P a * P c * P b * G))).im = 0 := by
    have hs2 : s * s = ((α * α : ℝ) : ℂ) := by simp [s]
    rw [hs2, im_trace_real_smul (α * α), im_trace_mul_isHermitian hacb hG, mul_zero]
  have ht8 : (Matrix.trace ((s * (s * s)) • (P a * P c * P b))).im = 0 := by
    have hs3 : s * (s * s) = ((α * (α * α) : ℝ) : ℂ) := by simp [s]
    rw [hs3, im_trace_real_smul (α * (α * α)), im_trace_isHermitian hacb, mul_zero]
  rw [ht2, ht3, ht4, ht5, ht6, ht7, ht8]
  ring

/-! ### Theorem 5b–5d: Rank-1 Vanishing & Rank-2 Uniform-Patch Exactness -/

/-- Rank-1 outer product `|u⟩⟨u|` with entries `(u i) * star (u j)`. -/
def outerProj (u : V → ℂ) : Matrix V V ℂ :=
  Matrix.of fun i j => u i * star (u j)

omit [DecidableEq V] in
/-- Action of a matrix on a rank-1 outer product:
`(A * outerProj u) i k = (A.mulVec u i) * star (u k)`. -/
lemma mul_outerProj_apply (A : Matrix V V ℂ) (u : V → ℂ) (i k : V) :
    (A * outerProj u) i k = A.mulVec u i * star (u k) := by
  simp only [Matrix.mul_apply, outerProj, Matrix.of_apply, Matrix.mulVec, dotProduct,
    Finset.sum_mul]
  refine Finset.sum_congr rfl fun j _ => ?_
  ring

omit [DecidableEq V] in
/-- Master cyclic contraction identity for three rank-1 outer products:
`Tr(A * |u₁⟩⟨u₁| * B * |u₂⟩⟨u₂| * C * |u₃⟩⟨u₃|) = ⟨u₃|A|u₁⟩ ⟨u₁|B|u₂⟩ ⟨u₂|C|u₃⟩`. -/
lemma trace_mul_outerProj_three (A B C : Matrix V V ℂ) (u₁ u₂ u₃ : V → ℂ) :
    Matrix.trace (A * outerProj u₁ * B * outerProj u₂ * C * outerProj u₃) =
      (star u₃ ⬝ᵥ A.mulVec u₁) * (star u₁ ⬝ᵥ B.mulVec u₂) * (star u₂ ⬝ᵥ C.mulVec u₃) := by
  have hassoc :
      A * outerProj u₁ * B * outerProj u₂ * C * outerProj u₃ =
        ((A * outerProj u₁) * (B * outerProj u₂)) * (C * outerProj u₃) := by
    simp only [Matrix.mul_assoc]
  rw [hassoc]
  have h12 : ∀ i m, ((A * outerProj u₁) * (B * outerProj u₂)) i m =
      A.mulVec u₁ i * (star u₁ ⬝ᵥ B.mulVec u₂) * star (u₂ m) := by
    intro i m
    rw [Matrix.mul_apply]
    simp only [mul_outerProj_apply]
    have hdot : star u₁ ⬝ᵥ B.mulVec u₂ = ∑ k, star (u₁ k) * B.mulVec u₂ k := rfl
    rw [hdot, Finset.mul_sum, Finset.sum_mul]
    refine Finset.sum_congr rfl fun k _ => ?_
    ring
  have h123 : ∀ i n, (((A * outerProj u₁) * (B * outerProj u₂)) * (C * outerProj u₃)) i n =
      A.mulVec u₁ i * (star u₁ ⬝ᵥ B.mulVec u₂) * (star u₂ ⬝ᵥ C.mulVec u₃) * star (u₃ n) := by
    intro i n
    rw [Matrix.mul_apply]
    simp only [h12, mul_outerProj_apply]
    have hdot : star u₂ ⬝ᵥ C.mulVec u₃ = ∑ m, star (u₂ m) * C.mulVec u₃ m := rfl
    rw [hdot, Finset.mul_sum, Finset.sum_mul]
    refine Finset.sum_congr rfl fun m _ => ?_
    ring
  simp only [Matrix.trace, Matrix.diag, h123]
  have hdot3 : star u₃ ⬝ᵥ A.mulVec u₁ = ∑ i, star (u₃ i) * A.mulVec u₁ i := rfl
  rw [hdot3, Finset.sum_mul, Finset.sum_mul]
  refine Finset.sum_congr rfl fun i _ => ?_
  ring

omit [DecidableEq V] in
/-- For Hermitian `A`, `star (⟨u|A|v⟩) = ⟨v|A|u⟩`. -/
lemma star_dotProduct_mulVec_isHermitian {A : Matrix V V ℂ} (hA : A.IsHermitian)
    (u v : V → ℂ) :
    star (star u ⬝ᵥ A.mulVec v) = star v ⬝ᵥ A.mulVec u := by
  simp only [dotProduct, Matrix.mulVec, Pi.star_apply, star_sum, star_mul', star_star,
    Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun j _ => Finset.sum_congr rfl fun i _ => ?_
  have hji : star (A i j) = A j i := by
    have := congrArg (fun M : Matrix V V ℂ => M j i) hA.eq
    simpa [Matrix.conjTranspose_apply] using this
  rw [hji]
  ring

omit [DecidableEq V] in
/-- For Hermitian `A`, the Rayleigh expectation `⟨u|A|u⟩` has vanishing imaginary part. -/
lemma im_dotProduct_mulVec_self_isHermitian {A : Matrix V V ℂ} (hA : A.IsHermitian)
    (u : V → ℂ) :
    (star u ⬝ᵥ A.mulVec u).im = 0 := by
  have hstar := star_dotProduct_mulVec_isHermitian hA u u
  have him := congrArg Complex.im hstar
  simp only [RCLike.star_def, Complex.conj_im] at him
  linarith

omit [DecidableEq V] in
/-- **Main Theorem 5b (Rank-1 Pole Vanishing)**:
A single real-weighted eigenmode `α • |u⟩⟨u|` contributes zero Čech–Wilson flux for every
Hermitian cover family `P`. -/
theorem rankOne_cechFlux_eq_zero {P : ι → Matrix V V ℂ}
    (hP : ∀ x, (P x).IsHermitian) (u : V → ℂ) (α : ℝ) (a b c : ι) :
    cechFlux P ((α : ℂ) • outerProj u) a b c = 0 := by
  unfold cechFlux
  have hpull :
      P a * ((α : ℂ) • outerProj u) * P c * ((α : ℂ) • outerProj u) * P b * ((α : ℂ) • outerProj u) =
        ((α ^ 3 : ℝ) : ℂ) • (P a * outerProj u * P c * outerProj u * P b * outerProj u) := by
    simp only [Matrix.mul_smul, Matrix.smul_mul, smul_smul, Complex.ofReal_pow]
    congr 1
    ring
  rw [hpull, im_trace_real_smul (α ^ 3), trace_mul_outerProj_three]
  have ha : (star u ⬝ᵥ (P a).mulVec u).im = 0 := im_dotProduct_mulVec_self_isHermitian (hP a) u
  have hc : (star u ⬝ᵥ (P c).mulVec u).im = 0 := im_dotProduct_mulVec_self_isHermitian (hP c) u
  have hb : (star u ⬝ᵥ (P b).mulVec u).im = 0 := im_dotProduct_mulVec_self_isHermitian (hP b) u
  simp only [Complex.mul_im, Complex.mul_re, ha, hc, hb]
  ring

omit [DecidableEq V] in
/-- Antisymmetry of the imaginary cross-overlap `Im(⟨u|P_y|v⟩ ⟨v|P_x|u⟩)` under `x ↔ y`. -/
lemma im_crossOverlap_swap {P : ι → Matrix V V ℂ} (hP : ∀ x, (P x).IsHermitian)
    (u v : V → ℂ) (x y : ι) :
    ((star u ⬝ᵥ (P x).mulVec v) * (star v ⬝ᵥ (P y).mulVec u)).im =
      -((star u ⬝ᵥ (P y).mulVec v) * (star v ⬝ᵥ (P x).mulVec u)).im := by
  have hconj :
      star ((star u ⬝ᵥ (P y).mulVec v) * (star v ⬝ᵥ (P x).mulVec u)) =
        (star u ⬝ᵥ (P x).mulVec v) * (star v ⬝ᵥ (P y).mulVec u) := by
    rw [star_mul', star_dotProduct_mulVec_isHermitian (hP y) u v,
      star_dotProduct_mulVec_isHermitian (hP x) v u]
    ring
  rw [← hconj, RCLike.star_def, Complex.conj_im]

omit [DecidableEq V] in
/-- **Main Theorem 5c (Rank-2 Uniform-Patch Exactness)**:
For any rank-2 Hermitian resolvent `G₂ = α |u⟩⟨u| + β |v⟩⟨v|` (`α, β : ℝ`) whose eigenmodes
have patch-uniform diagonal weights `⟨u|P_x|u⟩ = c₁` and `⟨v|P_x|v⟩ = c₂` (`c₁, c₂ : ℝ`),
the Čech–Wilson flux is an exact Čech 1-coboundary `cechCurl1 θ a b c`. -/
theorem rankTwo_uniform_cechFlux_is_exact {P : ι → Matrix V V ℂ}
    (hP : ∀ x, (P x).IsHermitian) (u v : V → ℂ) (α β c1 c2 : ℝ)
    (hu : ∀ x, star u ⬝ᵥ (P x).mulVec u = (c1 : ℂ))
    (hv : ∀ x, star v ⬝ᵥ (P x).mulVec v = (c2 : ℂ))
    (a b c : ι) :
    cechFlux P ((α : ℂ) • outerProj u + (β : ℂ) • outerProj v) a b c =
      cechCurl1
        (fun x y =>
          (α ^ 2 * β * c1 - α * β ^ 2 * c2) *
            ((star u ⬝ᵥ (P y).mulVec v) * (star v ⬝ᵥ (P x).mulVec u)).im)
        a b c := by
  unfold cechFlux cechCurl1
  set U : Matrix V V ℂ := outerProj u
  set W : Matrix V V ℂ := outerProj v
  set sa : ℂ := (α : ℂ)
  set sb : ℂ := (β : ℂ)
  have hexp :
      P a * (sa • U + sb • W) * P c * (sa • U + sb • W) * P b * (sa • U + sb • W) =
        ((α ^ 3 : ℝ) : ℂ) • (P a * U * P c * U * P b * U)
        + ((β ^ 3 : ℝ) : ℂ) • (P a * W * P c * W * P b * W)
        + ((α ^ 2 * β : ℝ) : ℂ) • (P a * U * P c * U * P b * W)
        + ((α ^ 2 * β : ℝ) : ℂ) • (P a * U * P c * W * P b * U)
        + ((α ^ 2 * β : ℝ) : ℂ) • (P a * W * P c * U * P b * U)
        + ((α * β ^ 2 : ℝ) : ℂ) • (P a * U * P c * W * P b * W)
        + ((α * β ^ 2 : ℝ) : ℂ) • (P a * W * P c * U * P b * W)
        + ((α * β ^ 2 : ℝ) : ℂ) • (P a * W * P c * W * P b * U) := by
    have hcoeff1 : sa * sa * sa = ((α ^ 3 : ℝ) : ℂ) := by
      simp only [sa, Complex.ofReal_pow]; ring
    have hcoeff2 : sb * sb * sb = ((β ^ 3 : ℝ) : ℂ) := by
      simp only [sb, Complex.ofReal_pow]; ring
    have hcoeff3 : sa * sa * sb = ((α ^ 2 * β : ℝ) : ℂ) := by
      simp only [sa, sb, Complex.ofReal_mul, Complex.ofReal_pow]; ring
    have hcoeff4 : sa * sb * sa = ((α ^ 2 * β : ℝ) : ℂ) := by
      simp only [sa, sb, Complex.ofReal_mul, Complex.ofReal_pow]; ring
    have hcoeff5 : sb * sa * sa = ((α ^ 2 * β : ℝ) : ℂ) := by
      simp only [sa, sb, Complex.ofReal_mul, Complex.ofReal_pow]; ring
    have hcoeff6 : sa * sb * sb = ((α * β ^ 2 : ℝ) : ℂ) := by
      simp only [sa, sb, Complex.ofReal_mul, Complex.ofReal_pow]; ring
    have hcoeff7 : sb * sa * sb = ((α * β ^ 2 : ℝ) : ℂ) := by
      simp only [sa, sb, Complex.ofReal_mul, Complex.ofReal_pow]; ring
    have hcoeff8 : sb * sb * sa = ((α * β ^ 2 : ℝ) : ℂ) := by
      simp only [sa, sb, Complex.ofReal_mul, Complex.ofReal_pow]; ring
    simp only [Matrix.mul_add, Matrix.add_mul, Matrix.mul_smul, Matrix.smul_mul,
      smul_add, smul_smul, Matrix.mul_assoc]
    rw [← mul_assoc sa sa sa, hcoeff1, ← mul_assoc sb sb sb, hcoeff2,
      ← mul_assoc sa sa sb, hcoeff3, ← mul_assoc sa sb sa, hcoeff4,
      ← mul_assoc sb sa sa, hcoeff5, ← mul_assoc sa sb sb, hcoeff6,
      ← mul_assoc sb sa sb, hcoeff7, ← mul_assoc sb sb sa, hcoeff8]
    abel
  rw [hexp]
  dsimp only [U, W]
  simp only [Matrix.trace_add, Complex.add_im, im_trace_real_smul, trace_mul_outerProj_three,
    hu, hv]
  -- Simplify real-scalar factors inside `.im`
  have hreal_mul : ∀ (r : ℝ) (z : ℂ), ((r : ℂ) * z).im = r * z.im := fun r z => by
    simp [Complex.mul_im]
  have h_uuu : ((c1 : ℂ) * (c1 : ℂ) * (c1 : ℂ)).im = 0 := by
    simp [Complex.mul_im]
  have h_vvv : ((c2 : ℂ) * (c2 : ℂ) * (c2 : ℂ)).im = 0 := by
    simp [Complex.mul_im]
  have h_uuv :
      ((star v ⬝ᵥ (P a).mulVec u) * (c1 : ℂ) * (star u ⬝ᵥ (P b).mulVec v)).im =
        c1 * ((star u ⬝ᵥ (P b).mulVec v) * (star v ⬝ᵥ (P a).mulVec u)).im := by
    rw [show (star v ⬝ᵥ (P a).mulVec u) * (c1 : ℂ) * (star u ⬝ᵥ (P b).mulVec v) =
        (c1 : ℂ) * ((star u ⬝ᵥ (P b).mulVec v) * (star v ⬝ᵥ (P a).mulVec u)) by ring]
    exact hreal_mul c1 _
  have h_uvu :
      ((c1 : ℂ) * (star u ⬝ᵥ (P c).mulVec v) * (star v ⬝ᵥ (P b).mulVec u)).im =
        c1 * ((star u ⬝ᵥ (P c).mulVec v) * (star v ⬝ᵥ (P b).mulVec u)).im := by
    rw [mul_assoc]
    exact hreal_mul c1 _
  have h_vuu :
      ((star u ⬝ᵥ (P a).mulVec v) * (star v ⬝ᵥ (P c).mulVec u) * (c1 : ℂ)).im =
        -c1 * ((star u ⬝ᵥ (P c).mulVec v) * (star v ⬝ᵥ (P a).mulVec u)).im := by
    rw [mul_comm _ (c1 : ℂ), hreal_mul c1 _, im_crossOverlap_swap hP u v a c]
    ring
  have h_uvv :
      ((star v ⬝ᵥ (P a).mulVec u) * (star u ⬝ᵥ (P c).mulVec v) * (c2 : ℂ)).im =
        c2 * ((star u ⬝ᵥ (P c).mulVec v) * (star v ⬝ᵥ (P a).mulVec u)).im := by
    rw [show (star v ⬝ᵥ (P a).mulVec u) * (star u ⬝ᵥ (P c).mulVec v) * (c2 : ℂ) =
        (c2 : ℂ) * ((star u ⬝ᵥ (P c).mulVec v) * (star v ⬝ᵥ (P a).mulVec u)) by ring]
    exact hreal_mul c2 _
  have h_vuv :
      ((c2 : ℂ) * (star v ⬝ᵥ (P c).mulVec u) * (star u ⬝ᵥ (P b).mulVec v)).im =
        -c2 * ((star u ⬝ᵥ (P c).mulVec v) * (star v ⬝ᵥ (P b).mulVec u)).im := by
    rw [show (c2 : ℂ) * (star v ⬝ᵥ (P c).mulVec u) * (star u ⬝ᵥ (P b).mulVec v) =
        (c2 : ℂ) * ((star u ⬝ᵥ (P b).mulVec v) * (star v ⬝ᵥ (P c).mulVec u)) by ring]
    rw [hreal_mul c2 _, im_crossOverlap_swap hP u v b c]
    ring
  have h_vvu :
      ((star u ⬝ᵥ (P a).mulVec v) * (c2 : ℂ) * (star v ⬝ᵥ (P b).mulVec u)).im =
        -c2 * ((star u ⬝ᵥ (P b).mulVec v) * (star v ⬝ᵥ (P a).mulVec u)).im := by
    rw [show (star u ⬝ᵥ (P a).mulVec v) * (c2 : ℂ) * (star v ⬝ᵥ (P b).mulVec u) =
        (c2 : ℂ) * ((star u ⬝ᵥ (P a).mulVec v) * (star v ⬝ᵥ (P b).mulVec u)) by ring]
    rw [hreal_mul c2 _, im_crossOverlap_swap hP u v a b]
    ring
  rw [h_uuu, h_vvv, h_uuv, h_uvu, h_vuu, h_uvv, h_vuv, h_vvu]
  ring

omit [DecidableEq V] in
/-- **Main Theorem 5d (Rank-2 Uniform-Patch Čech–Bianchi Vanishing)**:
Under the hypotheses of `rankTwo_uniform_cechFlux_is_exact`, the Čech–Bianchi defect
`d₂ Φ` vanishes identically on every 4-tuple `(a, b, c, d)`. -/
theorem rankTwo_uniform_cechBianchi_eq_zero {P : ι → Matrix V V ℂ}
    (hP : ∀ x, (P x).IsHermitian) (u v : V → ℂ) (α β c1 c2 : ℝ)
    (hu : ∀ x, star u ⬝ᵥ (P x).mulVec u = (c1 : ℂ))
    (hv : ∀ x, star v ⬝ᵥ (P x).mulVec v = (c2 : ℂ))
    (a b c d : ι) :
    cechBianchi (cechFlux P ((α : ℂ) • outerProj u + (β : ℂ) • outerProj v)) a b c d = 0 := by
  let θ : ι → ι → ℝ := fun x y =>
    (α ^ 2 * β * c1 - α * β ^ 2 * c2) *
      ((star u ⬝ᵥ (P y).mulVec v) * (star v ⬝ᵥ (P x).mulVec u)).im
  have hEq :
      cechFlux P ((α : ℂ) • outerProj u + (β : ℂ) • outerProj v) = cechCurl1 θ := by
    funext x y z
    exact rankTwo_uniform_cechFlux_is_exact hP u v α β c1 c2 hu hv x y z
  rw [hEq]
  exact cechBianchi_curl_eq_zero θ a b c d

/-! ### Theorem 5e–5f: Unconditional Invertibility & Hermiticity of Cauchy PV Resolvent -/

/-- Shifted Hamiltonian `Δ := H - E0 • 1`. -/
def pvDelta (H : Matrix V V ℂ) (E0 : ℝ) : Matrix V V ℂ :=
  H - (E0 : ℂ) • (1 : Matrix V V ℂ)

/-- Rational Cauchy principal-value denominator `Δ² + η² • 1`. -/
def pvDenom (H : Matrix V V ℂ) (E0 η : ℝ) : Matrix V V ℂ :=
  pvDelta H E0 * pvDelta H E0 + ((η ^ 2 : ℝ) : ℂ) • (1 : Matrix V V ℂ)

/-- Rational Cauchy principal-value resolvent `G_η(E0) := Δ * (Δ² + η² • 1)⁻¹`. -/
noncomputable def pvResolvent (H : Matrix V V ℂ) (E0 η : ℝ) : Matrix V V ℂ :=
  pvDelta H E0 * (pvDenom H E0 η)⁻¹

omit [DecidableEq V] in
private lemma dotProduct_star_self_re_eq (v : V → ℂ) :
    (star v ⬝ᵥ v).re = ∑ i : V, ((v i).re ^ 2 + (v i).im ^ 2) := by
  simp only [dotProduct, Pi.star_apply, Complex.re_sum, RCLike.star_def, Complex.mul_re,
    Complex.conj_re, Complex.conj_im]
  refine Finset.sum_congr rfl fun i _ => ?_
  ring

omit [DecidableEq V] in
private lemma dotProduct_star_self_re_nonneg' (v : V → ℂ) :
    0 ≤ (star v ⬝ᵥ v).re := by
  rw [dotProduct_star_self_re_eq]
  exact Finset.sum_nonneg fun i _ => by positivity

omit [DecidableEq V] in
private lemma dotProduct_star_self_re_eq_zero_iff' (v : V → ℂ) :
    (star v ⬝ᵥ v).re = 0 ↔ v = 0 := by
  constructor
  · intro h
    rw [dotProduct_star_self_re_eq] at h
    have hall : ∀ i ∈ (Finset.univ : Finset V), (v i).re ^ 2 + (v i).im ^ 2 = 0 :=
      (Finset.sum_eq_zero_iff_of_nonneg (fun i _ => by positivity)).mp h
    funext i
    have hi := hall i (Finset.mem_univ i)
    have hre : (v i).re = 0 := by nlinarith
    have him : (v i).im = 0 := by nlinarith
    exact Complex.ext hre him
  · rintro rfl
    simp

omit [DecidableEq V] in
private lemma dotProduct_star_mulVec_eq {A : Matrix V V ℂ} (hA : A.IsHermitian)
    (u w : V → ℂ) :
    star (A.mulVec u) ⬝ᵥ w = star u ⬝ᵥ A.mulVec w := by
  simp only [dotProduct, Matrix.mulVec, Pi.star_apply, star_sum, star_mul',
    Finset.sum_mul, Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun i _ => Finset.sum_congr rfl fun j _ => ?_
  have hij : star (A j i) = A i j := by
    have := congrArg (fun M : Matrix V V ℂ => M i j) hA.eq
    simpa [Matrix.conjTranspose_apply] using this
  rw [hij]
  ring

omit [Fintype V] in
/-- `pvDelta H E0 = H - E0 • 1` is Hermitian whenever `H` is Hermitian. -/
theorem pvDelta_isHermitian {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 : ℝ) :
    (pvDelta H E0).IsHermitian := by
  unfold pvDelta
  rw [Matrix.IsHermitian, Matrix.conjTranspose_sub, Matrix.conjTranspose_smul,
    Matrix.conjTranspose_one, hH.eq]
  simp

/-- `pvDenom H E0 η = Δ² + η² • 1` is Hermitian whenever `H` is Hermitian. -/
theorem pvDenom_isHermitian {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 η : ℝ) :
    (pvDenom H E0 η).IsHermitian := by
  unfold pvDenom
  have hΔ := pvDelta_isHermitian hH E0
  rw [Matrix.IsHermitian, Matrix.conjTranspose_add, Matrix.conjTranspose_mul,
    Matrix.conjTranspose_smul, Matrix.conjTranspose_one, hΔ.eq]
  simp

/-- Positive-definite quadratic form identity for `pvDenom`:
`Re(vᴴ (Δ² + η² I) v) = ‖Δ v‖² + η² ‖v‖²`. -/
theorem pvDenom_quadForm_re {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (v : V → ℂ) :
    (star v ⬝ᵥ (pvDenom H E0 η).mulVec v).re =
      (star ((pvDelta H E0).mulVec v) ⬝ᵥ (pvDelta H E0).mulVec v).re +
        η ^ 2 * (star v ⬝ᵥ v).re := by
  have hΔ := pvDelta_isHermitian hH E0
  unfold pvDenom
  rw [Matrix.add_mulVec, ← Matrix.mulVec_mulVec, Matrix.smul_mulVec, Matrix.one_mulVec,
    dotProduct_add, dotProduct_smul, smul_eq_mul, ← dotProduct_star_mulVec_eq hΔ v ((pvDelta H E0).mulVec v)]
  simp only [Complex.add_re, Complex.mul_re, Complex.ofReal_re, Complex.ofReal_im]
  ring

/-- **Main Theorem 5e (Unconditional Invertibility of Cauchy PV Denominator)**:
For any Hermitian `H`, real `E0`, and nonzero real `η ≠ 0`, `Δ² + η² I` is a unit (`IsUnit`). -/
theorem isUnit_pvDenom {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    IsUnit (pvDenom H E0 η) := by
  rw [Matrix.isUnit_iff_isUnit_det, isUnit_iff_ne_zero]
  intro hdet
  obtain ⟨v, hv_ne, hv_zero⟩ := Matrix.exists_mulVec_eq_zero_iff.mpr hdet
  have hquad := pvDenom_quadForm_re hH E0 η v
  rw [hv_zero] at hquad
  simp only [dotProduct_zero, Complex.zero_re] at hquad
  have h1 : 0 ≤ (star ((pvDelta H E0).mulVec v) ⬝ᵥ (pvDelta H E0).mulVec v).re :=
    dotProduct_star_self_re_nonneg' _
  have hv_pos : 0 < (star v ⬝ᵥ v).re := by
    have hnn := dotProduct_star_self_re_nonneg' v
    have hne : (star v ⬝ᵥ v).re ≠ 0 := by
      intro h0
      exact hv_ne ((dotProduct_star_self_re_eq_zero_iff' v).mp h0)
    exact lt_of_le_of_ne hnn (Ne.symm hne)
  have hη2 : 0 < η ^ 2 := sq_pos_of_ne_zero hη
  have h2 : 0 < η ^ 2 * (star v ⬝ᵥ v).re := mul_pos hη2 hv_pos
  linarith

/-- The inverse `(Δ² + η² I)⁻¹` is Hermitian for Hermitian `H` and `η ≠ 0`. -/
theorem pvDenom_inv_isHermitian {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    ((pvDenom H E0 η)⁻¹).IsHermitian := by
  let D : Matrix V V ℂ := pvDenom H E0 η
  have hD_herm : D.IsHermitian := pvDenom_isHermitian hH E0 η
  have hD_det : IsUnit D.det :=
    (Matrix.isUnit_iff_isUnit_det D).mp (isUnit_pvDenom hH E0 η hη)
  have hD_left : D⁻¹ * D = 1 := Matrix.nonsing_inv_mul D hD_det
  have hmul : D * (D⁻¹)ᴴ = 1 := by
    have h1 := congrArg Matrix.conjTranspose hD_left
    rw [Matrix.conjTranspose_mul, hD_herm.eq, Matrix.conjTranspose_one] at h1
    exact h1
  rw [Matrix.IsHermitian]
  calc
    (D⁻¹)ᴴ = (D⁻¹ * D) * (D⁻¹)ᴴ := by rw [hD_left, Matrix.one_mul]
    _ = D⁻¹ * (D * (D⁻¹)ᴴ) := by rw [Matrix.mul_assoc]
    _ = D⁻¹ := by rw [hmul, Matrix.mul_one]

/-- `Δ` commutes with `Δ² + η² I`. -/
lemma pvDelta_comm_pvDenom (H : Matrix V V ℂ) (E0 η : ℝ) :
    pvDelta H E0 * pvDenom H E0 η = pvDenom H E0 η * pvDelta H E0 := by
  unfold pvDenom
  simp only [Matrix.mul_add, Matrix.add_mul, Matrix.mul_smul, Matrix.smul_mul,
    Matrix.mul_one, Matrix.one_mul, Matrix.mul_assoc]

/-- `Δ` commutes with `(Δ² + η² I)⁻¹`. -/
lemma pvDelta_comm_pvDenom_inv {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    pvDelta H E0 * (pvDenom H E0 η)⁻¹ = (pvDenom H E0 η)⁻¹ * pvDelta H E0 := by
  let D : Matrix V V ℂ := pvDenom H E0 η
  let Δ : Matrix V V ℂ := pvDelta H E0
  have hD_det : IsUnit D.det :=
    (Matrix.isUnit_iff_isUnit_det D).mp (isUnit_pvDenom hH E0 η hη)
  have hD_left : D⁻¹ * D = 1 := Matrix.nonsing_inv_mul D hD_det
  have hD_right : D * D⁻¹ = 1 := Matrix.mul_nonsing_inv D hD_det
  have hcomm : D * Δ = Δ * D := (pvDelta_comm_pvDenom H E0 η).symm
  calc
    Δ * D⁻¹ = (D⁻¹ * D) * Δ * D⁻¹ := by rw [hD_left, Matrix.one_mul]
    _ = D⁻¹ * (D * Δ) * D⁻¹ := by simp only [Matrix.mul_assoc]
    _ = D⁻¹ * (Δ * D) * D⁻¹ := by rw [hcomm]
    _ = D⁻¹ * Δ * (D * D⁻¹) := by simp only [Matrix.mul_assoc]
    _ = D⁻¹ * Δ := by rw [hD_right, Matrix.mul_one]

/-- **Main Theorem 5f (Exact Hermiticity of Rational Cauchy PV Resolvent)**:
For any Hermitian `H`, real `E0`, and nonzero real `η ≠ 0`,
`G_η(E0) = Δ * (Δ² + η² I)⁻¹` is strictly Hermitian. -/
theorem pvResolvent_isHermitian {H : Matrix V V ℂ} (hH : H.IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) :
    (pvResolvent H E0 η).IsHermitian := by
  unfold pvResolvent
  have hΔ := pvDelta_isHermitian hH E0
  have hDinv := pvDenom_inv_isHermitian hH E0 η hη
  rw [Matrix.IsHermitian, Matrix.conjTranspose_mul, hΔ.eq, hDinv.eq]
  exact (pvDelta_comm_pvDenom_inv hH E0 η hη).symm

/-- Corollary: The Cauchy PV resolvent `G_η(E0)` obeys exact `(b, c)` antisymmetry
for every Hermitian `H`, Hermitian cover `P`, real `E0`, and `η ≠ 0`. -/
theorem pvResolvent_cechFlux_swap_bc {P : ι → Matrix V V ℂ} {H : Matrix V V ℂ}
    (hH : H.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (E0 η : ℝ) (hη : η ≠ 0) (a b c : ι) :
    cechFlux P (pvResolvent H E0 η) a c b = -cechFlux P (pvResolvent H E0 η) a b c :=
  cechFlux_swap_bc (pvResolvent_isHermitian hH E0 η hη) hP a b c

end PoleMechanism

end IncommensurateCut.Conjecture4
