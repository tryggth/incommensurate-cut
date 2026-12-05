import Mathlib.Algebra.BigOperators.Group.Finset.Basic
import Mathlib.Tactic

/-!
# Exact Discrete Lax Functoriality Defect & Nakajima–Zwanzig Memory-Kernel Identity

Over ANY associative unital ring `R` with an evolution element `U : R` and an idempotent
coarse-graining projector `P : R` (`P * P = P`):
1. Define the coarse-grained propagator `coarseProp U P n := P * U ^ n * P`,
   the one-step Lax functoriality defect
   `laxDefect U P n := coarseProp U P (n + 1) - coarseProp U P 1 * coarseProp U P n`,
   and the exact discrete Nakajima–Zwanzig memory kernel
   `nzKernel U P j := (P * U * (1 - P)) * ((1 - P) * U * (1 - P)) ^ j * ((1 - P) * U * P)`.
2. **Orthogonal Propagation Identity**:
   `(1 - P) * U ^ n * P = ∑ j ∈ Finset.range n, ((1 - P) * U * (1 - P)) ^ j * ((1 - P) * U * P) * coarseProp U P (n - 1 - j)`.
3. **Exact Discrete Lax-Defect / Nakajima–Zwanzig Theorem**:
   `laxDefect U P n = ∑ j ∈ Finset.range n, nzKernel U P j * coarseProp U P (n - 1 - j)`.
4. **Markovian Semigroup Closure Corollary**:
   If `∀ j < n, nzKernel U P j = 0`, then `laxDefect U P n = 0`
   (i.e. `coarseProp U P (n + 1) = coarseProp U P 1 * coarseProp U P n`),
   and `laxDefect U P 1 = nzKernel U P 0`.
-/

namespace IncommensurateCut.Conjecture2

section LaxNakajimaZwanzig

variable {R : Type*} [Ring R]

/-- Coarse-grained `n`-step propagator `A_n = P U^n P`. -/
def coarseProp (U P : R) (n : ℕ) : R :=
  P * U ^ n * P

/-- One-step Lax functoriality defect `A_{n+1} - A_1 A_n`. -/
def laxDefect (U P : R) (n : ℕ) : R :=
  coarseProp U P (n + 1) - coarseProp U P 1 * coarseProp U P n

/-- Discrete Nakajima–Zwanzig memory kernel `K_j = (P U Q)(Q U Q)^j (Q U P)` where `Q = 1 - P`. -/
def nzKernel (U P : R) (j : ℕ) : R :=
  (P * U * (1 - P)) * ((1 - P) * U * (1 - P)) ^ j * ((1 - P) * U * P)

/-- Complementary projector `Q = 1 - P` is idempotent. -/
lemma compl_idempotent {P : R} (hP : P * P = P) : (1 - P) * (1 - P) = 1 - P := by
  calc (1 - P) * (1 - P)
      = 1 - P - P + P * P := by noncomm_ring
    _ = 1 - P - P + P := by rw [hP]
    _ = 1 - P := by abel

/-- Orthogonality `(1 - P) * P = 0`. -/
lemma compl_mul_self_eq_zero {P : R} (hP : P * P = P) : (1 - P) * P = 0 := by
  calc (1 - P) * P = P - P * P := by noncomm_ring
    _ = P - P := by rw [hP]
    _ = 0 := sub_self P

/-- **Orthogonal Propagation Identity**:
`(1 - P) U^n P = ∑_{j=0}^{n-1} ((1 - P) U (1 - P))^j ((1 - P) U P) A_{n - 1 - j}`. -/
theorem orthog_prop_eq_sum (U P : R) (hP : P * P = P) (n : ℕ) :
    (1 - P) * U ^ n * P =
      ∑ j ∈ Finset.range n,
        ((1 - P) * U * (1 - P)) ^ j * ((1 - P) * U * P) * coarseProp U P (n - 1 - j) := by
  induction n with
  | zero =>
    simp [compl_mul_self_eq_zero hP]
  | succ m ih =>
    have hQ : (1 - P) * (1 - P) = 1 - P := compl_idempotent hP
    have hdecomp : (1 - P) * U ^ (m + 1) * P =
        ((1 - P) * U * P) * coarseProp U P m +
        ((1 - P) * U * (1 - P)) * ((1 - P) * U ^ m * P) := by
      have hpow : U ^ (m + 1) = U * U ^ m := pow_succ' U m
      rw [hpow]
      calc (1 - P) * (U * U ^ m) * P
          = (1 - P) * U * (P + (1 - P)) * U ^ m * P := by
              have h1 : P + (1 - P) = (1 : R) := by abel
              rw [h1, mul_one]
              simp only [mul_assoc]
        _ = (1 - P) * U * P * U ^ m * P + (1 - P) * U * (1 - P) * U ^ m * P := by
              noncomm_ring
        _ = (1 - P) * U * (P * P) * U ^ m * P +
              (1 - P) * U * ((1 - P) * (1 - P)) * U ^ m * P := by
              rw [hP, hQ]
        _ = ((1 - P) * U * P) * coarseProp U P m +
              ((1 - P) * U * (1 - P)) * ((1 - P) * U ^ m * P) := by
              simp only [coarseProp, mul_assoc]
    rw [hdecomp, ih, Finset.mul_sum, Finset.sum_range_succ']
    rw [add_comm]
    congr 1
    · refine Finset.sum_congr rfl fun j _ => ?_
      have hsucc : ((1 - P) * U * (1 - P)) ^ (j + 1) =
          ((1 - P) * U * (1 - P)) * ((1 - P) * U * (1 - P)) ^ j := pow_succ' _ j
      have hidx : m + 1 - 1 - (j + 1) = m - 1 - j := by omega
      rw [hsucc, hidx]
      simp only [mul_assoc]
    · simp [pow_zero]

/-- **Main Theorem 2a (Exact Discrete Lax-Defect / Nakajima–Zwanzig Identity)**:
`A_{n+1} - A_1 A_n = ∑_{j=0}^{n-1} K_j A_{n - 1 - j}`. -/
theorem laxDefect_eq_sum_nzKernel (U P : R) (hP : P * P = P) (n : ℕ) :
    laxDefect U P n =
      ∑ j ∈ Finset.range n, nzKernel U P j * coarseProp U P (n - 1 - j) := by
  have hQ : (1 - P) * (1 - P) = 1 - P := compl_idempotent hP
  have hsplit : coarseProp U P (n + 1) =
      coarseProp U P 1 * coarseProp U P n +
      (P * U * (1 - P)) * ((1 - P) * U ^ n * P) := by
    have hpow : U ^ (n + 1) = U * U ^ n := pow_succ' U n
    simp only [coarseProp, pow_one, hpow]
    calc P * (U * U ^ n) * P
        = P * U * (P + (1 - P)) * U ^ n * P := by
            have h1 : P + (1 - P) = (1 : R) := by abel
            rw [h1, mul_one]
            simp only [mul_assoc]
      _ = P * U * P * U ^ n * P + P * U * (1 - P) * U ^ n * P := by noncomm_ring
      _ = P * U * (P * P) * U ^ n * P + P * U * ((1 - P) * (1 - P)) * U ^ n * P := by
            rw [hP, hQ]
      _ = (P * U * P) * (P * U ^ n * P) + (P * U * (1 - P)) * ((1 - P) * U ^ n * P) := by
            simp only [mul_assoc]
  unfold laxDefect
  rw [hsplit, add_sub_cancel_left, orthog_prop_eq_sum U P hP n, Finset.mul_sum]
  refine Finset.sum_congr rfl fun j _ => ?_
  simp only [nzKernel, mul_assoc]

/-- **Main Theorem 2b (Markovian Semigroup Closure)**:
If all memory kernels `K_0, ..., K_{n-1}` vanish, then the Lax defect vanishes identically
(`A_{n+1} = A_1 A_n`). -/
theorem laxDefect_eq_zero_of_nzKernel_eq_zero (U P : R) (hP : P * P = P) (n : ℕ)
    (hK : ∀ j < n, nzKernel U P j = 0) :
    laxDefect U P n = 0 := by
  rw [laxDefect_eq_sum_nzKernel U P hP n]
  refine Finset.sum_eq_zero fun j hj => ?_
  rw [hK j (Finset.mem_range.mp hj), zero_mul]

/-- Corollary: Under vanishing memory kernels, `coarseProp U P (n + 1) = coarseProp U P 1 * coarseProp U P n`. -/
theorem coarseProp_succ_eq_mul_of_nzKernel_eq_zero (U P : R) (hP : P * P = P) (n : ℕ)
    (hK : ∀ j < n, nzKernel U P j = 0) :
    coarseProp U P (n + 1) = coarseProp U P 1 * coarseProp U P n :=
  sub_eq_zero.mp (laxDefect_eq_zero_of_nzKernel_eq_zero U P hP n hK)

/-- **Main Theorem 2c (Exact First-Step Memory Identity)**:
At `n = 1`, the Lax defect `A_2 - A_1^2` equals the zero-lag Nakajima–Zwanzig kernel `K_0`. -/
theorem nzKernel_zero_eq (U P : R) (hP : P * P = P) :
    laxDefect U P 1 = nzKernel U P 0 := by
  rw [laxDefect_eq_sum_nzKernel U P hP 1]
  simp only [Finset.sum_range_one, Nat.sub_self, coarseProp, pow_zero, mul_one, one_mul, nzKernel,
    mul_assoc, hP]

end LaxNakajimaZwanzig

end IncommensurateCut.Conjecture2
