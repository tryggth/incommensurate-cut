import Mathlib.LinearAlgebra.Matrix.Trace
import Mathlib.Analysis.Complex.Basic
import Mathlib.Tactic

/-!
# Exact Unitary Autocorrelation & Eigenbasis Sum Rule (Conjecture 3, Theorem 1)

Given a finite unitary operator `U = V * diagonal z * Vᴴ` (`Vᴴ * V = 1`, `V * Vᴴ = 1`,
`∀ a, star (z a) * z a = 1`) and any observable `O : Matrix n n ℂ`, write
`eigMat V O := Vᴴ * O * V`.

1. **Unitary Power Diagonalization (`pow_eq_diag`, `conjTranspose_pow_eq_diag`)**:
   `U ^ k = V * diagonal (fun a => (z a) ^ k) * Vᴴ` and
   `(Uᴴ) ^ k = V * diagonal (fun a => (star (z a)) ^ k) * Vᴴ`.
2. **Exact Finite-`N` Spectral-Dynamical Bridge (`spectral_dynamical_bridge`)**:
   For every `k : ℕ`,
   `trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) = (∑ a, ‖eigMat V O a a‖ ^ 2) + ∑ a, ∑ b ∈ univ.erase a, ‖eigMat V O a b‖ ^ 2 * (z a * star (z b)) ^ k`.
3. **Exact Eigenbasis Parseval Sum Rule (`eigenbasis_parseval_sum_rule`)**:
   At `k = 0`,
   `(∑ a, ‖eigMat V O a a‖ ^ 2) + (∑ a, ∑ b ∈ univ.erase a, ‖eigMat V O a b‖ ^ 2) = (trace (Oᴴ * O)).re`.
-/

namespace IncommensurateCut.Conjecture3

open Matrix

section SpectralBridge

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- Representation of an operator `O` in the unitary eigenbasis `V`: `Vᴴ * O * V`. -/
def eigMat (V O : Matrix n n ℂ) : Matrix n n ℂ :=
  Vᴴ * O * V

/-- `star w * w = ((‖w‖ ^ 2 : ℝ) : ℂ)` for every complex scalar `w`. -/
lemma star_mul_self_eq_norm_sq (w : ℂ) :
    star w * w = ((‖w‖ ^ 2 : ℝ) : ℂ) := by
  rw [RCLike.star_def, Complex.conj_mul', Complex.ofReal_pow]

/-- `w * star w = ((‖w‖ ^ 2 : ℝ) : ℂ)` for every complex scalar `w`. -/
lemma mul_star_self_eq_norm_sq (w : ℂ) :
    w * star w = ((‖w‖ ^ 2 : ℝ) : ℂ) := by
  rw [mul_comm, star_mul_self_eq_norm_sq]

omit [DecidableEq n] in
/-- Adjoint of `eigMat V O` equals `eigMat V (Oᴴ)`. -/
lemma eigMat_conjTranspose (V O : Matrix n n ℂ) :
    (eigMat V O)ᴴ = eigMat V Oᴴ := by
  simp only [eigMat, Matrix.conjTranspose_mul, Matrix.conjTranspose_conjTranspose, Matrix.mul_assoc]

/-- Exact diagonalization of integer powers `U ^ k` under unitary similarity. -/
theorem pow_eq_diag {U V : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ) (k : ℕ) :
    U ^ k = V * Matrix.diagonal (fun a => (z a) ^ k) * Vᴴ := by
  induction k with
  | zero =>
    simp only [pow_zero]
    have hdiag1 : Matrix.diagonal (fun _ : n => (1 : ℂ)) = (1 : Matrix n n ℂ) :=
      Matrix.diagonal_one
    rw [hdiag1, Matrix.mul_one, hV_right]
  | succ m ih =>
    rw [pow_succ, ih, hU]
    calc (V * Matrix.diagonal (fun a => z a ^ m) * Vᴴ) * (V * Matrix.diagonal z * Vᴴ)
        = V * Matrix.diagonal (fun a => z a ^ m) * (Vᴴ * V) * Matrix.diagonal z * Vᴴ := by
            simp only [Matrix.mul_assoc]
      _ = V * (Matrix.diagonal (fun a => z a ^ m) * Matrix.diagonal z) * Vᴴ := by
            rw [hV_left, Matrix.mul_one]
            simp only [Matrix.mul_assoc]
      _ = V * Matrix.diagonal (fun a => z a ^ (m + 1)) * Vᴴ := by
            have hdiag :
                Matrix.diagonal (fun a => z a ^ m) * Matrix.diagonal z =
                  Matrix.diagonal (fun a => z a ^ (m + 1)) := by
              rw [Matrix.diagonal_mul_diagonal]
              rfl
            rw [hdiag]

/-- Adjoint of `U = V * diagonal z * Vᴴ` is `V * diagonal (star ∘ z) * Vᴴ`. -/
lemma conjTranspose_eq_diag {U V : Matrix n n ℂ} {z : n → ℂ}
    (hU : U = V * Matrix.diagonal z * Vᴴ) :
    Uᴴ = V * Matrix.diagonal (fun a => star (z a)) * Vᴴ := by
  rw [hU]
  simp only [Matrix.conjTranspose_mul, Matrix.conjTranspose_conjTranspose,
    Matrix.diagonal_conjTranspose, Matrix.mul_assoc]
  rfl

/-- Exact diagonalization of adjoint powers `(Uᴴ) ^ k`. -/
theorem conjTranspose_pow_eq_diag {U V : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ) (k : ℕ) :
    (Uᴴ) ^ k = V * Matrix.diagonal (fun a => (star (z a)) ^ k) * Vᴴ :=
  pow_eq_diag hV_left hV_right (conjTranspose_eq_diag hU) k

/-- Exact expansion of `trace (Aᴴ * diagonal d1 * A * diagonal d2)`. -/
lemma trace_conjTranspose_mul_diag_mul_diag (A : Matrix n n ℂ) (d1 d2 : n → ℂ) :
    Matrix.trace (Aᴴ * Matrix.diagonal d1 * A * Matrix.diagonal d2) =
      ∑ a : n, ∑ b : n, ((‖A a b‖ ^ 2 : ℝ) : ℂ) * (d1 a * d2 b) := by
  have hassoc : Aᴴ * Matrix.diagonal d1 * A * Matrix.diagonal d2 =
      (Aᴴ * (Matrix.diagonal d1 * A)) * Matrix.diagonal d2 := by
    simp only [Matrix.mul_assoc]
  rw [hassoc]
  simp only [Matrix.trace, Matrix.diag, Matrix.mul_diagonal]
  have hexp :
      ∑ b : n, (Aᴴ * (Matrix.diagonal d1 * A)) b b * d2 b =
        ∑ b : n, ∑ a : n, ((‖A a b‖ ^ 2 : ℝ) : ℂ) * (d1 a * d2 b) := by
    refine Finset.sum_congr rfl fun b _ => ?_
    rw [Matrix.mul_apply, Finset.sum_mul]
    refine Finset.sum_congr rfl fun a _ => ?_
    simp only [Matrix.diagonal_mul, Matrix.conjTranspose_apply]
    calc star (A a b) * (d1 a * A a b) * d2 b
        = (star (A a b) * A a b) * (d1 a * d2 b) := by ring
      _ = ((‖A a b‖ ^ 2 : ℝ) : ℂ) * (d1 a * d2 b) := by rw [star_mul_self_eq_norm_sq]
  rw [hexp, Finset.sum_comm]

/-- **Main Theorem 1a (Exact Finite-`N` Spectral-Dynamical Bridge Identity)**:
For every `k : ℕ`, the unitary autocorrelation `Tr(Oᴴ U^k O (Uᴴ)^k)` splits exactly into
the time-independent diagonal ETH sum plus the oscillating off-diagonal eigenphase sum. -/
theorem spectral_dynamical_bridge {U V : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hz : ∀ a, star (z a) * z a = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ) (O : Matrix n n ℂ) (k : ℕ) :
    Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
      (∑ a : n, ((‖eigMat V O a a‖ ^ 2 : ℝ) : ℂ)) +
        ∑ a : n, ∑ b ∈ Finset.univ.erase a,
          ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) * (z a * star (z b)) ^ k := by
  let d1 : n → ℂ := fun a => (z a) ^ k
  let d2 : n → ℂ := fun a => (star (z a)) ^ k
  have hUk : U ^ k = V * Matrix.diagonal d1 * Vᴴ := pow_eq_diag hV_left hV_right hU k
  have hUhk : (Uᴴ) ^ k = V * Matrix.diagonal d2 * Vᴴ :=
    conjTranspose_pow_eq_diag hV_left hV_right hU k
  have htrace :
      Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
        Matrix.trace ((eigMat V O)ᴴ * Matrix.diagonal d1 * eigMat V O * Matrix.diagonal d2) := by
    rw [hUk, hUhk, eigMat_conjTranspose]
    have hassoc :
        Oᴴ * (V * Matrix.diagonal d1 * Vᴴ) * O * (V * Matrix.diagonal d2 * Vᴴ) =
          (Oᴴ * V * Matrix.diagonal d1 * Vᴴ * O * V * Matrix.diagonal d2) * Vᴴ := by
      simp only [Matrix.mul_assoc]
    rw [hassoc, Matrix.trace_mul_comm]
    congr 1
    simp only [eigMat, Matrix.mul_assoc]
  rw [htrace, trace_conjTranspose_mul_diag_mul_diag]
  rw [← Finset.sum_add_distrib]
  refine Finset.sum_congr rfl fun a _ => ?_
  rw [← Finset.add_sum_erase Finset.univ _ (Finset.mem_univ a)]
  have hdiag_term : d1 a * d2 a = 1 := by
    simp only [d1, d2, ← mul_pow]
    have hza : z a * star (z a) = 1 := by rw [mul_comm]; exact hz a
    rw [hza, one_pow]
  rw [hdiag_term, mul_one]
  congr 1
  refine Finset.sum_congr rfl fun b _ => ?_
  simp only [d1, d2, ← mul_pow]

/-- **Main Theorem 1b (Exact Eigenbasis Parseval Sum Rule)**:
Evaluating the spectral-dynamical bridge at `k = 0` yields the exact real Parseval identity. -/
theorem eigenbasis_parseval_sum_rule {U V : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hz : ∀ a, star (z a) * z a = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ) (O : Matrix n n ℂ) :
    (∑ a : n, ‖eigMat V O a a‖ ^ 2) +
        (∑ a : n, ∑ b ∈ Finset.univ.erase a, ‖eigMat V O a b‖ ^ 2) =
      (Matrix.trace (Oᴴ * O)).re := by
  have h0 := spectral_dynamical_bridge hV_left hV_right hz hU O 0
  simp only [pow_zero, mul_one] at h0
  have hre := congrArg Complex.re h0
  simp only [Complex.add_re, Complex.re_sum, Complex.ofReal_re] at hre
  exact hre.symm

end SpectralBridge

end IncommensurateCut.Conjecture3
