import Mathlib.Analysis.Matrix.PosDef
import Mathlib.LinearAlgebra.Matrix.Rank
import Mathlib.LinearAlgebra.Matrix.NonsingularInverse
import Mathlib.NumberTheory.Zsqrtd.GaussianInt
import Mathlib.Data.Complex.Basic
import Mathlib.Tactic.FinCases
import Mathlib.Tactic.Ring
import Mathlib.Tactic.NormNum

/-!
# Cut-Rank Holography, Definite-Regime Equality, and Explicit 4-Vertex Indefinite Counterexample

Formalizes Proposition 3.1b for a cut-coupling matrix `W : Matrix B E ℂ`, boundary Gram matrix
`G_cut := W * Wᴴ`, and folded self-energy `Sigma W K := W * K * Wᴴ`:
1. **Unconditional Rank Upper Bound**: For every `K : Matrix E E ℂ`,
   `Module.finrank ℂ (LinearMap.range (Sigma W K).toLin') ≤ Module.finrank ℂ (LinearMap.range G_cut.toLin')`.
2. **Definite-Regime Exact Equality**: If `K.PosDef` (or `(-K).PosDef`), then
   `LinearMap.ker (Sigma W K).toLin' = LinearMap.ker G_cut.toLin'` and
   `Module.finrank ℂ (LinearMap.range (Sigma W K).toLin') = Module.finrank ℂ (LinearMap.range G_cut.toLin')`.
3. **Explicit 4-Vertex Referee Counterexample at `E_0 = 1/2`**: Concrete Gaussian-integer matrices
   `W_ce : Matrix (Fin 1) (Fin 4) ℂ` (`!![1, 1, 1, I]`) and `H_EE_ce : Matrix (Fin 4) (Fin 4) ℂ`
   (single edge `{0, 1}` of weight `1`, isolated vertices `2, 3`) satisfying
   `IsUnit (H_EE_ce - (1/2 : ℂ) • 1)` and `W_ce * W_ceᴴ = !![4] ≠ 0`, yet
   `W_ce * (H_EE_ce - (1/2 : ℂ) • 1)⁻¹ * W_ceᴴ = 0`.
-/

namespace IncommensurateCut

open Matrix
open scoped ComplexOrder

section CutRankGeneral

variable {B E : Type*} [Fintype B] [Fintype E] [DecidableEq B]

/-- Boundary cut-overlap Gram matrix `G_cut = W * Wᴴ`. -/
def cutGram (W : Matrix B E ℂ) : Matrix B B ℂ :=
  W * Wᴴ

/-- Boundary self-energy channel `Σ(K) = W * K * Wᴴ`. -/
def cutSigma (W : Matrix B E ℂ) (K : Matrix E E ℂ) : Matrix B B ℂ :=
  W * K * Wᴴ

omit [Fintype E] [DecidableEq B] in
/-- Star-conjugate identity: `star (Wᴴ *ᵥ x) = (star x) ᵥ* W`. -/
lemma star_conjTranspose_mulVec (W : Matrix B E ℂ) (x : B → ℂ) :
    star (Wᴴ.mulVec x) = (star x) ᵥ* W := by
  ext e
  simp only [Pi.star_apply, Matrix.mulVec, Matrix.vecMul, dotProduct, Matrix.conjTranspose_apply,
    star_sum, star_mul', star_star]
  refine Finset.sum_congr rfl fun b _ => ?_
  ring

/-- Inner-product positivity on `E → ℂ`: `star y ⬝ᵥ y = 0 → y = 0`. -/
lemma eq_zero_of_star_dotProduct_self_eq_zero {y : E → ℂ} (hy : star y ⬝ᵥ y = 0) :
    y = 0 := by
  have hre : (∑ e : E, Complex.normSq (y e)) = 0 := by
    have h0 : (star y ⬝ᵥ y).re = 0 := by rw [hy]; simp
    have hsum : (star y ⬝ᵥ y).re = ∑ e : E, Complex.normSq (y e) := by
      simp only [dotProduct, Pi.star_apply, Complex.re_sum]
      refine Finset.sum_congr rfl fun e _ => ?_
      simp only [Complex.star_def, Complex.mul_re, Complex.conj_re, Complex.conj_im,
        Complex.normSq_apply]
      ring
    linarith
  ext e
  have hnonneg : ∀ i ∈ (Finset.univ : Finset E), 0 ≤ Complex.normSq (y i) :=
    fun i _ => Complex.normSq_nonneg (y i)
  have he0 : Complex.normSq (y e) = 0 :=
    (Finset.sum_eq_zero_iff_of_nonneg hnonneg).mp hre e (Finset.mem_univ e)
  exact Complex.normSq_eq_zero.mp he0

/-- Fundamental Gram kernel identity via inner products:
`ker (Wᴴ) = ker (W * Wᴴ)`. -/
theorem ker_conjTranspose_eq_ker_cutGram (W : Matrix B E ℂ) :
    LinearMap.ker (Matrix.toLin' Wᴴ) = LinearMap.ker (Matrix.toLin' (cutGram W)) := by
  ext x
  simp only [LinearMap.mem_ker, Matrix.toLin'_apply, cutGram]
  constructor
  · intro hx
    rw [← Matrix.mulVec_mulVec, hx, Matrix.mulVec_zero]
  · intro hx
    have hdot : star (Wᴴ.mulVec x) ⬝ᵥ (Wᴴ.mulVec x) = 0 := by
      rw [star_conjTranspose_mulVec, ← Matrix.dotProduct_mulVec, Matrix.mulVec_mulVec, hx,
        dotProduct_zero]
    exact eq_zero_of_star_dotProduct_self_eq_zero hdot

/-- Range inclusion: `range (W * K * Wᴴ) ≤ range W` for every `K`. -/
lemma range_cutSigma_le_range [DecidableEq E] (W : Matrix B E ℂ) (K : Matrix E E ℂ) :
    LinearMap.range (Matrix.toLin' (cutSigma W K)) ≤ LinearMap.range (Matrix.toLin' W) := by
  rintro y ⟨x, rfl⟩
  refine ⟨(K * Wᴴ).mulVec x, ?_⟩
  simp only [Matrix.toLin'_apply, cutSigma, Matrix.mulVec_mulVec, Matrix.mul_assoc]

/-- **Unconditional Cut-Rank Upper Bound (Proposition 3.1b, Part 1)**:
For every `W : Matrix B E ℂ` and every `K : Matrix E E ℂ`,
`finrank (range (W * K * Wᴴ)) ≤ finrank (range (W * Wᴴ))`. -/
theorem finrank_range_cutSigma_le_finrank_range_cutGram [DecidableEq E]
    (W : Matrix B E ℂ) (K : Matrix E E ℂ) :
    Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutSigma W K))) ≤
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutGram W))) := by
  have hle : Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutSigma W K))) ≤
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' W)) :=
    Submodule.finrank_mono (range_cutSigma_le_range W K)
  have hgram : Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutGram W))) =
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' W)) := by
    have h1 : Matrix.toLin' (cutGram W) = (cutGram W).mulVecLin := LinearMap.ext fun _ => rfl
    have h2 : Matrix.toLin' W = W.mulVecLin := LinearMap.ext fun _ => rfl
    rw [h1, h2]
    change (W * Wᴴ).rank = W.rank
    exact Matrix.rank_self_mul_conjTranspose W
  omega

/-- **Boundary-Cardinality Cut-Rank Ceiling (Proposition 3.3, Part 1)**:
`finrank (range (W * K * Wᴴ)) ≤ min |B| |E|`. -/
theorem finrank_range_cutSigma_le_min_card [DecidableEq E]
    (W : Matrix B E ℂ) (K : Matrix E E ℂ) :
    Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutSigma W K))) ≤
      min (Fintype.card B) (Fintype.card E) := by
  have hleW : Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutSigma W K))) ≤
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' W)) :=
    Submodule.finrank_mono (range_cutSigma_le_range W K)
  have hleB : Module.finrank ℂ (LinearMap.range (Matrix.toLin' W)) ≤ Fintype.card B := by
    calc Module.finrank ℂ (LinearMap.range (Matrix.toLin' W))
        ≤ Module.finrank ℂ (B → ℂ) := Submodule.finrank_le _
      _ = Fintype.card B := by simp
  have hleE : Module.finrank ℂ (LinearMap.range (Matrix.toLin' W)) ≤ Fintype.card E := by
    calc Module.finrank ℂ (LinearMap.range (Matrix.toLin' W))
        ≤ Module.finrank ℂ (E → ℂ) := LinearMap.finrank_range_le (Matrix.toLin' W)
      _ = Fintype.card E := by simp
  exact Nat.le_min.mpr ⟨hleW.trans hleB, hleW.trans hleE⟩

/-- **Definite-Regime Kernel Equality (Positive Definite)**:
If `K.PosDef`, then `ker (W * K * Wᴴ) = ker (W * Wᴴ)`. -/
theorem ker_cutSigma_eq_ker_cutGram_of_posDef
    (W : Matrix B E ℂ) {K : Matrix E E ℂ} (hK : K.PosDef) :
    LinearMap.ker (Matrix.toLin' (cutSigma W K)) = LinearMap.ker (Matrix.toLin' (cutGram W)) := by
  rw [← ker_conjTranspose_eq_ker_cutGram W]
  ext x
  simp only [LinearMap.mem_ker, Matrix.toLin'_apply, cutSigma]
  constructor
  · intro hx
    by_contra hne
    have hpos : 0 < star (Wᴴ.mulVec x) ⬝ᵥ (K.mulVec (Wᴴ.mulVec x)) :=
      hK.dotProduct_mulVec_pos hne
    have hzero : star (Wᴴ.mulVec x) ⬝ᵥ (K.mulVec (Wᴴ.mulVec x)) = 0 := by
      rw [star_conjTranspose_mulVec, ← Matrix.dotProduct_mulVec,
        Matrix.mulVec_mulVec, Matrix.mulVec_mulVec, hx, dotProduct_zero]
    rw [hzero] at hpos
    exact lt_irrefl 0 hpos
  · intro hx
    rw [← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec, hx,
      Matrix.mulVec_zero, Matrix.mulVec_zero]

/-- **Definite-Regime Kernel Equality (Negative Definite)**:
If `(-K).PosDef`, then `ker (W * K * Wᴴ) = ker (W * Wᴴ)`. -/
theorem ker_cutSigma_eq_ker_cutGram_of_neg_posDef
    (W : Matrix B E ℂ) {K : Matrix E E ℂ} (hK : (-K).PosDef) :
    LinearMap.ker (Matrix.toLin' (cutSigma W K)) = LinearMap.ker (Matrix.toLin' (cutGram W)) := by
  have hneg : LinearMap.ker (Matrix.toLin' (cutSigma W K)) =
      LinearMap.ker (Matrix.toLin' (cutSigma W (-K))) := by
    ext x
    simp only [LinearMap.mem_ker, Matrix.toLin'_apply, cutSigma, Matrix.mul_neg, Matrix.neg_mul,
      Matrix.neg_mulVec, neg_eq_zero]
  rw [hneg]
  exact ker_cutSigma_eq_ker_cutGram_of_posDef W hK

/-- **Definite-Regime Exact Rank Equality (Proposition 3.1b, Part 2 — Positive Definite)**:
If `K.PosDef`, then `finrank (range (W * K * Wᴴ)) = finrank (range (W * Wᴴ))`. -/
theorem finrank_range_cutSigma_eq_of_posDef
    (W : Matrix B E ℂ) {K : Matrix E E ℂ} (hK : K.PosDef) :
    Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutSigma W K))) =
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutGram W))) := by
  have h1 := LinearMap.finrank_range_add_finrank_ker (Matrix.toLin' (cutSigma W K))
  have h2 := LinearMap.finrank_range_add_finrank_ker (Matrix.toLin' (cutGram W))
  have hker := ker_cutSigma_eq_ker_cutGram_of_posDef W hK
  rw [hker] at h1
  omega

/-- **Definite-Regime Exact Rank Equality (Proposition 3.1b, Part 2 — Negative Definite)**:
If `(-K).PosDef`, then `finrank (range (W * K * Wᴴ)) = finrank (range (W * Wᴴ))`. -/
theorem finrank_range_cutSigma_eq_of_neg_posDef
    (W : Matrix B E ℂ) {K : Matrix E E ℂ} (hK : (-K).PosDef) :
    Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutSigma W K))) =
      Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutGram W))) := by
  have h1 := LinearMap.finrank_range_add_finrank_ker (Matrix.toLin' (cutSigma W K))
  have h2 := LinearMap.finrank_range_add_finrank_ker (Matrix.toLin' (cutGram W))
  have hker := ker_cutSigma_eq_ker_cutGram_of_neg_posDef W hK
  rw [hker] at h1
  omega

end CutRankGeneral

section ExplicitCounterexample

/-- Explicit `1 × 4` Gaussian-integer cut-coupling matrix `W_ℤ = [1, 1, 1, i]`. -/
def counterexampleW_Z : Matrix (Fin 1) (Fin 4) GaussianInt :=
  !![(1 : GaussianInt), 1, 1, ⟨0, 1⟩]

/-- Complex lift `W = !![1, 1, 1, Complex.I] : Matrix (Fin 1) (Fin 4) ℂ`. -/
def counterexampleW : Matrix (Fin 1) (Fin 4) ℂ :=
  !![(1 : ℂ), 1, 1, Complex.I]

/-- Verification that `counterexampleW` is the exact complex lift of `counterexampleW_Z`. -/
lemma counterexampleW_eq_map :
    counterexampleW_Z.map GaussianInt.toComplex = counterexampleW := by
  ext i j
  fin_cases i
  fin_cases j <;> simp [counterexampleW_Z, counterexampleW, GaussianInt.toComplex_def]

/-- Explicit `4 × 4` Hermitian Gaussian-integer exterior Hamiltonian `H_EE` with a single unit
edge `{0, 1}` and isolated vertices `{2, 3}`. -/
def counterexampleHEE_Z : Matrix (Fin 4) (Fin 4) GaussianInt :=
  !![0, 1, 0, 0;
     1, 0, 0, 0;
     0, 0, 0, 0;
     0, 0, 0, 0]

/-- Complex lift `H_EE : Matrix (Fin 4) (Fin 4) ℂ`. -/
def counterexampleHEE : Matrix (Fin 4) (Fin 4) ℂ :=
  !![(0 : ℂ), 1, 0, 0;
     1, 0, 0, 0;
     0, 0, 0, 0;
     0, 0, 0, 0]

/-- Verification that `counterexampleHEE_Z` is Hermitian and lifts to `counterexampleHEE`. -/
lemma counterexampleHEE_Z_hermitian : counterexampleHEE_Zᴴ = counterexampleHEE_Z := by
  apply Matrix.ext
  intro i j
  fin_cases i <;> fin_cases j <;> simp [counterexampleHEE_Z]

lemma counterexampleHEE_eq_map :
    counterexampleHEE_Z.map GaussianInt.toComplex = counterexampleHEE := by
  ext i j
  fin_cases i <;> fin_cases j <;> simp [counterexampleHEE_Z, counterexampleHEE]

/-- Explicit rational inverse of `H_EE - (1/2 : ℂ) • 1`. -/
noncomputable def counterexampleDInv : Matrix (Fin 4) (Fin 4) ℂ :=
  !![(2 / 3 : ℂ), 4 / 3, 0, 0;
     4 / 3, 2 / 3, 0, 0;
     0, 0, -2, 0;
     0, 0, 0, -2]

lemma counterexampleD_mul_inv :
    (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ)) * counterexampleDInv = 1 := by
  ext i j
  fin_cases i <;> fin_cases j <;>
    simp [counterexampleHEE, counterexampleDInv, Matrix.mul_apply, Fin.sum_univ_four] <;>
    norm_num

lemma counterexampleDInv_mul_D :
    counterexampleDInv * (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ)) = 1 := by
  ext i j
  fin_cases i <;> fin_cases j <;>
    simp [counterexampleHEE, counterexampleDInv, Matrix.mul_apply, Fin.sum_univ_four] <;>
    norm_num

/-- **Counterexample Part 1**: `H_EE - (1/2 : ℂ) • 1` is invertible (`IsUnit`), and its inverse
equals `counterexampleDInv`. -/
theorem counterexample_isUnit :
    IsUnit (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ)) :=
  ⟨⟨_, counterexampleDInv, counterexampleD_mul_inv, counterexampleDInv_mul_D⟩, rfl⟩

lemma counterexample_inv_eq :
    (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))⁻¹ = counterexampleDInv := by
  have hD : IsUnit (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ)).det :=
    (Matrix.isUnit_iff_isUnit_det _).mp counterexample_isUnit
  have hleft := Matrix.nonsing_inv_mul _ hD
  calc (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))⁻¹
      = (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))⁻¹ *
          ((counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ)) * counterexampleDInv) := by
          rw [counterexampleD_mul_inv, Matrix.mul_one]
    _ = ((counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))⁻¹ *
          (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))) * counterexampleDInv := by
          rw [Matrix.mul_assoc]
    _ = counterexampleDInv := by rw [hleft, Matrix.one_mul]

/-- **Counterexample Part 2**: The cut Gram matrix is `G_cut = W * Wᴴ = !![4] ≠ 0`. -/
theorem counterexample_cutGram_eq :
    cutGram counterexampleW = !![(4 : ℂ)] := by
  ext i j
  fin_cases i
  fin_cases j
  simp [cutGram, counterexampleW, Matrix.mul_apply, Fin.sum_univ_four]
  norm_num [Complex.I_sq]

theorem counterexample_cutGram_ne_zero :
    cutGram counterexampleW ≠ 0 := by
  rw [counterexample_cutGram_eq]
  intro h
  have h00 : (!![(4 : ℂ)] : Matrix (Fin 1) (Fin 1) ℂ) 0 0 = (0 : Matrix (Fin 1) (Fin 1) ℂ) 0 0 :=
    congrArg (fun M => M 0 0) h
  norm_num at h00

/-- **Counterexample Part 3 (Exact Indefinite Cancellation at `E_0 = 1/2`)**:
`W * (H_EE - (1/2 : ℂ) • 1)⁻¹ * Wᴴ = 0`, demonstrating strict rank collapse
`rank(Σ) = 0 < 1 = rank(G_cut)` when `(H_EE - E_0 I)⁻¹` is indefinite! -/
theorem counterexample_sigma_eq_zero :
    cutSigma counterexampleW
      (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))⁻¹ = 0 := by
  rw [cutSigma, counterexample_inv_eq]
  ext i j
  fin_cases i
  fin_cases j
  simp [counterexampleW, counterexampleDInv, Matrix.mul_apply, Fin.sum_univ_four]
  ring_nf
  norm_num [Complex.I_sq]

/-- Strict rank collapse corollary for the 4-vertex indefinite counterexample. -/
theorem counterexample_strict_rank_drop :
    Module.finrank ℂ (LinearMap.range (Matrix.toLin'
      (cutSigma counterexampleW
        (counterexampleHEE - (1 / 2 : ℂ) • (1 : Matrix (Fin 4) (Fin 4) ℂ))⁻¹))) <
    Module.finrank ℂ (LinearMap.range (Matrix.toLin' (cutGram counterexampleW))) := by
  rw [counterexample_sigma_eq_zero]
  have h0 : Module.finrank ℂ (LinearMap.range (Matrix.toLin' (0 : Matrix (Fin 1) (Fin 1) ℂ))) = 0 := by
    simp
  rw [h0]
  have hne : LinearMap.range (Matrix.toLin' (cutGram counterexampleW)) ≠ ⊥ := by
    intro hbot
    have hmem : (cutGram counterexampleW).mulVec (fun _ => (1 : ℂ)) ∈
        LinearMap.range (Matrix.toLin' (cutGram counterexampleW)) :=
      ⟨fun _ => 1, rfl⟩
    rw [hbot, Submodule.mem_bot] at hmem
    have h00 : ((cutGram counterexampleW).mulVec (fun _ => (1 : ℂ))) 0 = 0 :=
      congrFun hmem 0
    rw [counterexample_cutGram_eq] at h00
    simp [Matrix.mulVec, dotProduct] at h00
  exact Nat.pos_of_ne_zero fun h => hne (Submodule.finrank_eq_zero.mp h)

end ExplicitCounterexample

end IncommensurateCut
