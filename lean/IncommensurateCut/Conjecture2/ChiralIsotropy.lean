import Mathlib.LinearAlgebra.Matrix.Determinant.Basic
import Mathlib.Data.Complex.Basic
import Mathlib.Analysis.Real.Sqrt
import Mathlib.Tactic

/-!
# Chiral Spinor Buffering: Exact `SO(3)` Acoustic Isotropy vs. Real `4/3` Anisotropy

Formalizes the microscopic algebraic mechanism behind the emergent `SO(3)` hydrodynamic isotropy
observed on the 3D crystal `c3_m = (ℤ/mℤ)³ ⋊ C₃`:
1. Defines the exact 2nd-order Taylor-jet `3 × 3` Bloch symbols `blochJetChiral` and `blochJetReal`
   around `k = 0`.
2. Proves at `k = 0` that the symmetric acoustic spinor `v_sym = ![1, 1, 1]` is a simple
   non-degenerate eigenvector with eigenvalue `2` in Chiral (partners at `2 ± 2√3`, secular
   derivative `-12 ≠ 0`) and `6` in Real (degenerate partners at `0`, secular derivative `36 ≠ 0`).
3. **Exact Secular-Jet Isotropy Theorem (Chiral)**:
   For `lamChiral t kx ky kz = 2 - (2/3) t (kx + ky + kz) - (1/3) t² (kx² + ky² + kz²)`,
   the secular determinant `det(lamChiral • 1 - blochJetChiral(t k))` is divisible by `t³`,
   proving the quadratic dispersion is the exact `SO(3)`-invariant form `-(1/3)(kx² + ky² + kz²)`.
4. **Exact Secular-Jet `4/3` Anisotropy Theorem (Real)**:
   For `lamReal t kx ky kz = 6 - (5/9) t² (kx² + ky² + kz²) - (1/9) t² (kx ky + ky kz + kz kx)`,
   the secular determinant is divisible by `t⁴` (hence `t³`), and its directional curvature ratio
   along `(1, 1, 1)/√3` vs `(1, -1, 0)/√2` equals `4 / 3` (compared to `1` in Chiral).
5. **Chiral Spinor Buffering Cancellation**:
   Proves `‖⟨v_plus, H₁(k) v_sym⟩‖² = ‖⟨v_minus, H₁(k) v_sym⟩‖²` where `v_plus, v_minus` are the
   exact `2 ± 2√3` chiral partners, explaining why their opposite energy denominators `±2√3` cancel
   the anisotropic 2nd-order perturbation term identically.
-/

namespace IncommensurateCut.Conjecture2

open Matrix

section BlochJets

noncomputable section

/-- Exact 2nd-order Taylor jet of the `3 × 3` Chiral Bloch Hamiltonian of `c3_m` at `k = (kx, ky, kz)`. -/
def blochJetChiral (kx ky kz : ℝ) : Matrix (Fin 3) (Fin 3) ℂ :=
  !![(2 - kx ^ 2 : ℂ), (-kx : ℂ) + Complex.I * (2 - kx ^ 2 / 2 : ℂ),
      (-kz : ℂ) - Complex.I * (2 - kz ^ 2 / 2 : ℂ);
     (-kx : ℂ) - Complex.I * (2 - kx ^ 2 / 2 : ℂ), (2 - ky ^ 2 : ℂ),
      (-ky : ℂ) + Complex.I * (2 - ky ^ 2 / 2 : ℂ);
     (-kz : ℂ) + Complex.I * (2 - kz ^ 2 / 2 : ℂ),
      (-ky : ℂ) - Complex.I * (2 - ky ^ 2 / 2 : ℂ), (2 - kz ^ 2 : ℂ)]

/-- Exact 2nd-order Taylor jet of the `3 × 3` Real Bloch Hamiltonian of `c3_m` at `k = (kx, ky, kz)`. -/
def blochJetReal (kx ky kz : ℝ) : Matrix (Fin 3) (Fin 3) ℂ :=
  !![(2 - kx ^ 2 : ℂ), (2 - kx ^ 2 / 2 : ℂ) + Complex.I * (kx : ℂ),
      (2 - kz ^ 2 / 2 : ℂ) - Complex.I * (kz : ℂ);
     (2 - kx ^ 2 / 2 : ℂ) - Complex.I * (kx : ℂ), (2 - ky ^ 2 : ℂ),
      (2 - ky ^ 2 / 2 : ℂ) + Complex.I * (ky : ℂ);
     (2 - kz ^ 2 / 2 : ℂ) + Complex.I * (kz : ℂ),
      (2 - ky ^ 2 / 2 : ℂ) - Complex.I * (ky : ℂ), (2 - kz ^ 2 : ℂ)]

/-- Symmetric acoustic spinor `v_sym = ![1, 1, 1]`. -/
def vSym : Fin 3 → ℂ := ![1, 1, 1]

/-- First-order Chiral velocity operator `H₁(k)` (real symmetric). -/
def chiralH1 (kx ky kz : ℝ) : Matrix (Fin 3) (Fin 3) ℂ :=
  !![0, -(kx : ℂ), -(kz : ℂ);
     -(kx : ℂ), 0, -(ky : ℂ);
     -(kz : ℂ), -(ky : ℂ), 0]

/-- Primitive cube root of unity `ω = -1/2 + i √3 / 2`. -/
def omega3 : ℂ :=
  (-1 / 2 : ℂ) + ((Real.sqrt 3 / 2 : ℝ) : ℂ) * Complex.I

/-- Upper gapped chiral spinor `v_+ = ![1, ω², ω]` (eigenvalue `2 + 2√3`). -/
def vPlus : Fin 3 → ℂ := ![1, omega3 ^ 2, omega3]

/-- Lower gapped chiral spinor `v_- = ![1, ω, ω²]` (eigenvalue `2 - 2√3`). -/
def vMinus : Fin 3 → ℂ := ![1, omega3, omega3 ^ 2]

/-- Chiral acoustic 2nd-order dispersion branch `λ_C(t k)`. -/
def lamChiral (t kx ky kz : ℝ) : ℝ :=
  2 - (2 / 3 : ℝ) * t * (kx + ky + kz) - (1 / 3 : ℝ) * t ^ 2 * (kx ^ 2 + ky ^ 2 + kz ^ 2)

/-- Real acoustic 2nd-order dispersion branch `λ_R(t k)`. -/
def lamReal (t kx ky kz : ℝ) : ℝ :=
  6 - (5 / 9 : ℝ) * t ^ 2 * (kx ^ 2 + ky ^ 2 + kz ^ 2) -
    (1 / 9 : ℝ) * t ^ 2 * (kx * ky + ky * kz + kz * kx)

/-- Quadratic dispersion form of Chiral `c3_m`. -/
def quadChiral (kx ky kz : ℝ) : ℝ :=
  -(1 / 3 : ℝ) * (kx ^ 2 + ky ^ 2 + kz ^ 2)

/-- Quadratic dispersion form of Real `c3_m`. -/
def quadReal (kx ky kz : ℝ) : ℝ :=
  -(5 / 9 : ℝ) * (kx ^ 2 + ky ^ 2 + kz ^ 2) - (1 / 9 : ℝ) * (kx * ky + ky * kz + kz * kx)

/-- At `k = 0`, `v_sym` is an exact eigenvector of Chiral `H_0` with eigenvalue `2`. -/
theorem blochJetChiral_zero_mulVec_vSym :
    (blochJetChiral 0 0 0).mulVec vSym = (2 : ℂ) • vSym := by
  ext i
  fin_cases i <;>
    simp [blochJetChiral, vSym, mulVec, dotProduct, Fin.sum_univ_three]

/-- At `k = 0`, `v_sym` is an exact eigenvector of Real `H_0` with eigenvalue `6`. -/
theorem blochJetReal_zero_mulVec_vSym :
    (blochJetReal 0 0 0).mulVec vSym = (6 : ℂ) • vSym := by
  ext i
  fin_cases i <;>
    simp [blochJetReal, vSym, mulVec, dotProduct, Fin.sum_univ_three] <;> norm_num

/-- Exact characteristic determinant of Chiral `H_0`: `(λ - 2)((λ - 2)² - 12)`
(simple root at `λ = 2` with derivative `-12 ≠ 0`). -/
theorem det_blochJetChiral_zero (lam : ℂ) :
    (lam • (1 : Matrix (Fin 3) (Fin 3) ℂ) - blochJetChiral 0 0 0).det =
      (lam - 2) * ((lam - 2) ^ 2 - 12) := by
  rw [Matrix.det_fin_three]
  simp [blochJetChiral]
  apply Complex.ext
  · simp [Complex.add_re, Complex.sub_re, Complex.mul_re, Complex.mul_im,
      Complex.I_re, Complex.I_im, pow_succ]
    ring
  · simp [Complex.add_im, Complex.sub_im, Complex.mul_re, Complex.mul_im,
      Complex.I_re, Complex.I_im, pow_succ]
    ring

/-- Exact characteristic determinant of Real `H_0`: `(λ - 6) λ²`
(simple root at `λ = 6` with derivative `36 ≠ 0`). -/
theorem det_blochJetReal_zero (lam : ℂ) :
    (lam • (1 : Matrix (Fin 3) (Fin 3) ℂ) - blochJetReal 0 0 0).det =
      (lam - 6) * lam ^ 2 := by
  rw [Matrix.det_fin_three]
  simp [blochJetReal]
  ring

/-- Explicit cubic remainder polynomial for the Chiral secular-jet determinant. -/
def chiralSecularRemainder (t kx ky kz : ℝ) : ℂ :=
  (-26 / 27 : ℂ) * (kz : ℂ) ^ 3 +
  (4 / 9 : ℂ) * (ky : ℂ) * (kz : ℂ) ^ 2 +
  (4 / 9 : ℂ) * (ky : ℂ) ^ 2 * (kz : ℂ) +
  (-26 / 27 : ℂ) * (ky : ℂ) ^ 3 +
  (4 / 9 : ℂ) * (kx : ℂ) * (kz : ℂ) ^ 2 +
  (2 / 9 : ℂ) * (kx : ℂ) * (ky : ℂ) * (kz : ℂ) +
  (4 / 9 : ℂ) * (kx : ℂ) * (ky : ℂ) ^ 2 +
  (4 / 9 : ℂ) * (kx : ℂ) ^ 2 * (kz : ℂ) +
  (4 / 9 : ℂ) * (kx : ℂ) ^ 2 * (ky : ℂ) +
  (-26 / 27 : ℂ) * (kx : ℂ) ^ 3 +
  (-1 / 3 : ℂ) * (t : ℂ) * (kz : ℂ) ^ 4 +
  (1 / 3 : ℂ) * (t : ℂ) * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (-1 / 3 : ℂ) * (t : ℂ) * (ky : ℂ) ^ 4 +
  (1 / 3 : ℂ) * (t : ℂ) * (kx : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (1 / 3 : ℂ) * (t : ℂ) * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 2 +
  (-1 / 3 : ℂ) * (t : ℂ) * (kx : ℂ) ^ 4 +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (kz : ℂ) ^ 5 +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) * (kz : ℂ) ^ 4 +
  (-2 / 9 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 3 +
  (-2 / 9 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 3 * (kz : ℂ) ^ 2 +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 4 * (kz : ℂ) +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 5 +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (kz : ℂ) ^ 4 +
  (-13 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) ^ 4 +
  (-2 / 9 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (kz : ℂ) ^ 3 +
  (-13 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) * (kz : ℂ) ^ 2 +
  (-13 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 2 * (kz : ℂ) +
  (-2 / 9 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 3 +
  (-2 / 9 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 3 * (kz : ℂ) ^ 2 +
  (-2 / 9 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 3 * (ky : ℂ) ^ 2 +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 4 * (kz : ℂ) +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 4 * (ky : ℂ) +
  (7 / 18 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 5 +
  (17 / 108 : ℂ) * (t : ℂ) ^ 3 * (kz : ℂ) ^ 6 +
  (-5 / 18 : ℂ) * (t : ℂ) ^ 3 * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 4 +
  (-1 / 36 : ℂ) * (t : ℂ) ^ 3 * (ky : ℂ) ^ 4 * (kz : ℂ) ^ 2 +
  (17 / 108 : ℂ) * (t : ℂ) ^ 3 * (ky : ℂ) ^ 6 +
  (-1 / 36 : ℂ) * (t : ℂ) ^ 3 * (kx : ℂ) ^ 2 * (kz : ℂ) ^ 4 +
  (4 / 9 : ℂ) * (t : ℂ) ^ 3 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (-5 / 18 : ℂ) * (t : ℂ) ^ 3 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 4 +
  (-5 / 18 : ℂ) * (t : ℂ) ^ 3 * (kx : ℂ) ^ 4 * (kz : ℂ) ^ 2 +
  (-1 / 36 : ℂ) * (t : ℂ) ^ 3 * (kx : ℂ) ^ 4 * (ky : ℂ) ^ 2 +
  (17 / 108 : ℂ) * (t : ℂ) ^ 3 * (kx : ℂ) ^ 6

/-- Explicit quartic remainder polynomial for the Real secular-jet determinant. -/
def realSecularRemainder (t kx ky kz : ℝ) : ℂ :=
  (-62 / 27 : ℂ) * (kz : ℂ) ^ 4 +
  (13 / 27 : ℂ) * (ky : ℂ) * (kz : ℂ) ^ 3 +
  (14 / 9 : ℂ) * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (13 / 27 : ℂ) * (ky : ℂ) ^ 3 * (kz : ℂ) +
  (-62 / 27 : ℂ) * (ky : ℂ) ^ 4 +
  (13 / 27 : ℂ) * (kx : ℂ) * (kz : ℂ) ^ 3 +
  (-2 / 9 : ℂ) * (kx : ℂ) * (ky : ℂ) * (kz : ℂ) ^ 2 +
  (-2 / 9 : ℂ) * (kx : ℂ) * (ky : ℂ) ^ 2 * (kz : ℂ) +
  (13 / 27 : ℂ) * (kx : ℂ) * (ky : ℂ) ^ 3 +
  (14 / 9 : ℂ) * (kx : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (-2 / 9 : ℂ) * (kx : ℂ) ^ 2 * (ky : ℂ) * (kz : ℂ) +
  (14 / 9 : ℂ) * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 2 +
  (13 / 27 : ℂ) * (kx : ℂ) ^ 3 * (kz : ℂ) +
  (13 / 27 : ℂ) * (kx : ℂ) ^ 3 * (ky : ℂ) +
  (-62 / 27 : ℂ) * (kx : ℂ) ^ 4 +
  (805 / 2916 : ℂ) * (t : ℂ) ^ 2 * (kz : ℂ) ^ 6 +
  (47 / 972 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) * (kz : ℂ) ^ 5 +
  (-64 / 243 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 4 +
  (-52 / 729 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 3 * (kz : ℂ) ^ 3 +
  (-13 / 972 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 4 * (kz : ℂ) ^ 2 +
  (47 / 972 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 5 * (kz : ℂ) +
  (805 / 2916 : ℂ) * (t : ℂ) ^ 2 * (ky : ℂ) ^ 6 +
  (47 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (kz : ℂ) ^ 5 +
  (31 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) * (kz : ℂ) ^ 4 +
  (-22 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 3 +
  (-22 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) ^ 3 * (kz : ℂ) ^ 2 +
  (31 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) ^ 4 * (kz : ℂ) +
  (47 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) * (ky : ℂ) ^ 5 +
  (-13 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (kz : ℂ) ^ 4 +
  (-22 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) * (kz : ℂ) ^ 3 +
  (121 / 324 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 2 * (kz : ℂ) ^ 2 +
  (-22 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 3 * (kz : ℂ) +
  (-64 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 2 * (ky : ℂ) ^ 4 +
  (-52 / 729 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 3 * (kz : ℂ) ^ 3 +
  (-22 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 3 * (ky : ℂ) * (kz : ℂ) ^ 2 +
  (-22 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 3 * (ky : ℂ) ^ 2 * (kz : ℂ) +
  (-52 / 729 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 3 * (ky : ℂ) ^ 3 +
  (-64 / 243 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 4 * (kz : ℂ) ^ 2 +
  (31 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 4 * (ky : ℂ) * (kz : ℂ) +
  (-13 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 4 * (ky : ℂ) ^ 2 +
  (47 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 5 * (kz : ℂ) +
  (47 / 972 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 5 * (ky : ℂ) +
  (805 / 2916 : ℂ) * (t : ℂ) ^ 2 * (kx : ℂ) ^ 6

/-- **Main Theorem 4a (Exact Chiral Secular-Jet Isotropy Theorem)**:
The `t^0`, `t^1`, and `t^2` terms of `det(lamChiral • 1 - blochJetChiral(t k))` vanish
identically, proving the quadratic Chiral acoustic dispersion is `-(1/3)(kx² + ky² + kz²)`. -/
theorem chiral_secular_jet_vanishes_through_order_two (t kx ky kz : ℝ) :
    ((lamChiral t kx ky kz : ℂ) • (1 : Matrix (Fin 3) (Fin 3) ℂ) -
      blochJetChiral (t * kx) (t * ky) (t * kz)).det =
      (t : ℂ) ^ 3 * chiralSecularRemainder t kx ky kz := by
  rw [Matrix.det_fin_three]
  simp only [Matrix.sub_apply, Matrix.smul_apply, Matrix.one_apply, blochJetChiral, lamChiral,
    chiralSecularRemainder, Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one,
    Matrix.cons_val_two, Matrix.head_cons, Matrix.tail_cons, smul_eq_mul, Fin.isValue, ↓reduceIte]
  push_cast
  apply Complex.ext
  · simp [Complex.add_re, Complex.sub_re, Complex.mul_re, Complex.mul_im,
      Complex.I_re, Complex.I_im, pow_succ]
    ring
  · simp [Complex.add_im, Complex.sub_im, Complex.mul_re, Complex.mul_im,
      Complex.I_re, Complex.I_im, pow_succ]
    ring

/-- **Main Theorem 4b (Exact `SO(3)` Rotational Invariance of Chiral Quadratic Dispersion)**:
For EVERY real orthogonal matrix `O` (`Oᵀ * O = 1`), `quadChiral (O *ᵥ k) = quadChiral k`. -/
theorem quadChiral_orthogonal_invariant (O : Matrix (Fin 3) (Fin 3) ℝ) (hO : Oᵀ * O = 1)
    (k : Fin 3 → ℝ) :
    quadChiral (O.mulVec k 0) (O.mulVec k 1) (O.mulVec k 2) =
      quadChiral (k 0) (k 1) (k 2) := by
  have hnorm : O.mulVec k ⬝ᵥ O.mulVec k = k ⬝ᵥ k := by
    calc O.mulVec k ⬝ᵥ O.mulVec k
        = (k ᵥ* Oᵀ) ⬝ᵥ O.mulVec k := by rw [Matrix.vecMul_transpose]
      _ = k ⬝ᵥ (Oᵀ.mulVec (O.mulVec k)) := by rw [← Matrix.dotProduct_mulVec]
      _ = k ⬝ᵥ (Oᵀ * O).mulVec k := by rw [Matrix.mulVec_mulVec]
      _ = k ⬝ᵥ k := by rw [hO, Matrix.one_mulVec]
  unfold quadChiral
  have hsum : O.mulVec k 0 ^ 2 + O.mulVec k 1 ^ 2 + O.mulVec k 2 ^ 2 =
      k 0 ^ 2 + k 1 ^ 2 + k 2 ^ 2 := by
    have := hnorm
    simp only [dotProduct, Fin.sum_univ_three] at this
    linarith [sq (O.mulVec k 0), sq (O.mulVec k 1), sq (O.mulVec k 2),
      sq (k 0), sq (k 1), sq (k 2)]
  rw [hsum]

/-- **Main Theorem 4c (Exact Real Secular-Jet `4/3` Anisotropy Theorem)**:
The `t^0`, `t^1`, `t^2`, and `t^3` terms of `det(lamReal • 1 - blochJetReal(t k))` vanish
identically, fixing the Real acoustic quadratic form to
`-(5/9)(kx² + ky² + kz²) - (1/9)(kx ky + ky kz + kz kx)`. -/
theorem real_secular_jet_vanishes_through_order_three (t kx ky kz : ℝ) :
    ((lamReal t kx ky kz : ℂ) • (1 : Matrix (Fin 3) (Fin 3) ℂ) -
      blochJetReal (t * kx) (t * ky) (t * kz)).det =
      (t : ℂ) ^ 4 * realSecularRemainder t kx ky kz := by
  rw [Matrix.det_fin_three]
  simp only [Matrix.sub_apply, Matrix.smul_apply, Matrix.one_apply, blochJetReal, lamReal,
    realSecularRemainder, Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one,
    Matrix.cons_val_two, Matrix.head_cons, Matrix.tail_cons, smul_eq_mul, Fin.isValue, ↓reduceIte]
  push_cast
  apply Complex.ext
  · simp [Complex.add_re, Complex.sub_re, Complex.mul_re, Complex.mul_im,
      Complex.I_re, Complex.I_im, pow_succ]
    ring
  · simp [Complex.add_im, Complex.sub_im, Complex.mul_re, Complex.mul_im,
      Complex.I_re, Complex.I_im, pow_succ]
    ring

/-- **Main Theorem 4d (Exact Directional Curvature Ratios: Real `4/3` vs. Chiral `1`)**:
Along unit screw-axis `e_∥ = (1,1,1)/√3` vs transverse `e_⊥ = (1,-1,0)/√2`:
- Real: `quadReal e_∥ = -2/3`, `quadReal e_⊥ = -1/2`, ratio = `4 / 3`.
- Chiral: `quadChiral e_∥ = -1/3`, `quadChiral e_⊥ = -1/3`, ratio = `1`. -/
theorem directional_curvature_ratio_real_four_thirds_vs_chiral_one :
    let s3 : ℝ := Real.sqrt 3
    let s2 : ℝ := Real.sqrt 2
    quadReal (1 / s3) (1 / s3) (1 / s3) = -(2 / 3 : ℝ) ∧
    quadReal (1 / s2) (-(1 / s2)) 0 = -(1 / 2 : ℝ) ∧
    quadReal (1 / s3) (1 / s3) (1 / s3) / quadReal (1 / s2) (-(1 / s2)) 0 = (4 / 3 : ℝ) ∧
    quadChiral (1 / s3) (1 / s3) (1 / s3) = -(1 / 3 : ℝ) ∧
    quadChiral (1 / s2) (-(1 / s2)) 0 = -(1 / 3 : ℝ) ∧
    quadChiral (1 / s3) (1 / s3) (1 / s3) / quadChiral (1 / s2) (-(1 / s2)) 0 = 1 := by
  intro s3 s2
  have hs3 : s3 ^ 2 = 3 := Real.sq_sqrt (by norm_num)
  have hs2 : s2 ^ 2 = 2 := Real.sq_sqrt (by norm_num)
  have hqr_par : quadReal (1 / s3) (1 / s3) (1 / s3) = -(2 / 3 : ℝ) := by
    unfold quadReal
    have h1 : (1 / s3) ^ 2 = 1 / 3 := by rw [div_pow, one_pow, hs3]
    have h2 : (1 / s3) * (1 / s3) = 1 / 3 := by rw [← sq, h1]
    rw [h1, h2]
    ring
  have hqr_perp : quadReal (1 / s2) (-(1 / s2)) 0 = -(1 / 2 : ℝ) := by
    unfold quadReal
    have h1 : (1 / s2) ^ 2 = 1 / 2 := by rw [div_pow, one_pow, hs2]
    have h2 : (-(1 / s2)) ^ 2 = 1 / 2 := by rw [neg_sq, h1]
    have h3 : (1 / s2) * (-(1 / s2)) = -(1 / 2) := by
      rw [mul_neg, ← sq, h1]
    rw [h1, h2, h3]
    ring
  have hqc_par : quadChiral (1 / s3) (1 / s3) (1 / s3) = -(1 / 3 : ℝ) := by
    unfold quadChiral
    have h1 : (1 / s3) ^ 2 = 1 / 3 := by rw [div_pow, one_pow, hs3]
    rw [h1]
    ring
  have hqc_perp : quadChiral (1 / s2) (-(1 / s2)) 0 = -(1 / 3 : ℝ) := by
    unfold quadChiral
    have h1 : (1 / s2) ^ 2 = 1 / 2 := by rw [div_pow, one_pow, hs2]
    have h2 : (-(1 / s2)) ^ 2 = 1 / 2 := by rw [neg_sq, h1]
    rw [h1, h2]
    ring
  refine ⟨hqr_par, hqr_perp, ?_, hqc_par, hqc_perp, ?_⟩
  · rw [hqr_par, hqr_perp]; norm_num
  · rw [hqc_par, hqc_perp]; norm_num

/-- Cube root of unity identities for `ω = -1/2 + i √3 / 2`. -/
lemma omega3_sq_eq : omega3 ^ 2 = (-1 / 2 : ℂ) - ((Real.sqrt 3 / 2 : ℝ) : ℂ) * Complex.I := by
  have hsq : Real.sqrt 3 * Real.sqrt 3 = 3 := Real.mul_self_sqrt (by norm_num)
  apply Complex.ext
  · simp [omega3, pow_two, Complex.add_re, Complex.mul_re, Complex.I_re, Complex.I_im]
    nlinarith [hsq]
  · simp [omega3, pow_two, Complex.add_im, Complex.mul_im, Complex.I_re, Complex.I_im]
    ring

lemma omega3_cube_eq : omega3 ^ 3 = 1 := by
  have hsq : Real.sqrt 3 * Real.sqrt 3 = 3 := Real.mul_self_sqrt (by norm_num)
  rw [pow_succ, omega3_sq_eq]
  apply Complex.ext
  · simp [omega3, Complex.add_re, Complex.sub_re, Complex.mul_re, Complex.I_re, Complex.I_im]
    nlinarith [hsq]
  · simp [omega3, Complex.add_im, Complex.sub_im, Complex.mul_im, Complex.I_re, Complex.I_im]
    ring

lemma star_omega3_eq : star omega3 = omega3 ^ 2 := by
  rw [omega3_sq_eq]
  apply Complex.ext <;> simp [omega3]

/-- Exact eigenvalues of the gapped chiral partners `v_+` (`2 + 2√3`) and `v_-` (`2 - 2√3`) at `k = 0`. -/
theorem blochJetChiral_zero_gapped_partners :
    (blochJetChiral 0 0 0).mulVec vPlus = ((2 + 2 * Real.sqrt 3 : ℝ) : ℂ) • vPlus ∧
    (blochJetChiral 0 0 0).mulVec vMinus = ((2 - 2 * Real.sqrt 3 : ℝ) : ℂ) • vMinus := by
  have hsq : Real.sqrt 3 * Real.sqrt 3 = 3 := Real.mul_self_sqrt (by norm_num)
  constructor
  · ext i
    fin_cases i <;>
      simp only [blochJetChiral, vPlus, mulVec, dotProduct, Fin.sum_univ_three, Pi.smul_apply,
        smul_eq_mul, Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one,
        Matrix.cons_val_two, Matrix.head_cons, Matrix.tail_cons] <;>
      rw [omega3_sq_eq] <;>
      simp only [omega3] <;>
      (apply Complex.ext <;>
        simp [Complex.add_re, Complex.add_im, Complex.sub_re, Complex.sub_im,
          Complex.mul_re, Complex.mul_im, Complex.I_re, Complex.I_im] <;>
        nlinarith [hsq])
  · ext i
    fin_cases i <;>
      simp only [blochJetChiral, vMinus, mulVec, dotProduct, Fin.sum_univ_three, Pi.smul_apply,
        smul_eq_mul, Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one,
        Matrix.cons_val_two, Matrix.head_cons, Matrix.tail_cons] <;>
      rw [omega3_sq_eq] <;>
      simp only [omega3] <;>
      (apply Complex.ext <;>
        simp [Complex.add_re, Complex.add_im, Complex.sub_re, Complex.sub_im,
          Complex.mul_re, Complex.mul_im, Complex.I_re, Complex.I_im] <;>
        nlinarith [hsq])

/-- **Main Theorem 4e (Chiral Spinor Buffering Matrix-Element Symmetry)**:
Because `v_- = star v_+` and `H₁(k)` is real symmetric,
`‖⟨v_+, H₁(k) v_sym⟩‖² = ‖⟨v_-, H₁(k) v_sym⟩‖²` for every `k = (kx, ky, kz)`.
Combined with the symmetric energy denominators `±2√3`, the anisotropic 2nd-order cross-term
cancels identically. -/
theorem chiral_spinor_buffering_norm_sq_eq (kx ky kz : ℝ) :
    ‖star vPlus ⬝ᵥ (chiralH1 kx ky kz).mulVec vSym‖ ^ 2 =
      ‖star vMinus ⬝ᵥ (chiralH1 kx ky kz).mulVec vSym‖ ^ 2 := by
  have hconj : star (star vPlus ⬝ᵥ (chiralH1 kx ky kz).mulVec vSym) =
      star vMinus ⬝ᵥ (chiralH1 kx ky kz).mulVec vSym := by
    simp only [dotProduct, mulVec, Fin.sum_univ_three, Pi.star_apply, vPlus, vMinus, vSym,
      chiralH1, Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.cons_val_two,
      Matrix.head_cons, Matrix.tail_cons, star_mul', star_add, star_neg, star_zero,
      star_one, Complex.star_def, Complex.conj_ofReal, map_one]
    have hst1 : (starRingEnd ℂ) omega3 = omega3 ^ 2 := star_omega3_eq
    rw [hst1]
    simp only [starRingEnd_self_apply]
  rw [← hconj, norm_star]

end

end BlochJets

end IncommensurateCut.Conjecture2
