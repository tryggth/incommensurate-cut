import IncommensurateCut.Conjecture4.CechCurvature
import Mathlib.NumberTheory.Zsqrtd.GaussianInt

/-!
# Exact `-64 / 121` Non-Vanishing `ℤ[i]` Chiral Triangle Witness at `E₀ = 1/2`
(Conjecture 4, Theorem 4)

Formalizes the minimal `3 × 3` Hermitian Gaussian-integer chiral 3-cycle `H_tri`
(`H_{01} = H_{12} = H_{20} = +i`, lifted from `GaussianInt`) with singleton vertex
projections `P_tri 0, P_tri 1, P_tri 2` at rational shift `E₀ = 1/2`:

1. Exact Hermitian Gaussian-integer lift `H_tri` (`H_tri_isHermitian`).
2. Exact rational inverse `G_tri = -2·I + (4/11)·H_tri + (8/11)·H_tri²` proving
   `IsUnit (H_tri - (1 / 2 : ℂ) • 1)` (`G_tri_left_inv`, `G_tri_right_inv`,
   `isUnit_H_tri_sub_half`).
3. Exact non-vanishing Čech–Wilson flux:
   `cechFlux P_tri G_tri 0 1 2 = -(64 / 121 : ℝ)` (`≠ 0`), certifying that bare
   `ℚ(i)` resolvent curvature is strictly non-trivial with zero auxiliary scaffolding.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section ChiralTriangleFlux

/-- Minimal `3 × 3` chiral 3-cycle adjacency matrix over `GaussianInt`:
`H_{01} = H_{12} = H_{20} = +i`, `H_{10} = H_{21} = H_{02} = -i`. -/
def H_tri_gauss : Matrix (Fin 3) (Fin 3) GaussianInt :=
  Matrix.of fun i j =>
    match i.val, j.val with
    | 0, 1 => ⟨0, 1⟩
    | 1, 2 => ⟨0, 1⟩
    | 2, 0 => ⟨0, 1⟩
    | 1, 0 => ⟨0, -1⟩
    | 2, 1 => ⟨0, -1⟩
    | 0, 2 => ⟨0, -1⟩
    | _, _ => ⟨0, 0⟩

/-- Complex lift `H_tri` of the exact `ℤ[i]` chiral 3-cycle. -/
def H_tri : Matrix (Fin 3) (Fin 3) ℂ :=
  H_tri_gauss.map GaussianInt.toComplex

/-- Exact closed-form rational resolvent `G_tri = (H_tri - (1/2) I)⁻¹`. -/
noncomputable def G_tri : Matrix (Fin 3) (Fin 3) ℂ :=
  (-2 : ℂ) • (1 : Matrix (Fin 3) (Fin 3) ℂ) +
    (4 / 11 : ℂ) • H_tri +
    (8 / 11 : ℂ) • (H_tri * H_tri)

/-- Singleton coordinate projectors `P_tri a = |a⟩⟨a|` on `Fin 3`. -/
def P_tri (a : Fin 3) : Matrix (Fin 3) (Fin 3) ℂ :=
  Matrix.of fun i j => if i = a ∧ j = a then 1 else 0

lemma toComplex_I : GaussianInt.toComplex ⟨0, 1⟩ = Complex.I := by
  simp [GaussianInt.toComplex]

lemma toComplex_neg_I : GaussianInt.toComplex ⟨0, -1⟩ = -Complex.I := by
  simp [GaussianInt.toComplex]

lemma toComplex_zero : GaussianInt.toComplex ⟨0, 0⟩ = 0 := by
  simp [GaussianInt.toComplex]

/-- Entrywise evaluation helper for `H_tri`. -/
lemma H_tri_apply (i j : Fin 3) :
    H_tri i j =
      match i.val, j.val with
      | 0, 1 => Complex.I
      | 1, 2 => Complex.I
      | 2, 0 => Complex.I
      | 1, 0 => -Complex.I
      | 2, 1 => -Complex.I
      | 0, 2 => -Complex.I
      | _, _ => 0 := by
  fin_cases i <;> fin_cases j <;>
    simp [H_tri, H_tri_gauss, toComplex_I, toComplex_neg_I, toComplex_zero]

/-- `H_tri` is strictly Hermitian (`H_triᴴ = H_tri`). -/
theorem H_tri_isHermitian : H_tri.IsHermitian := by
  ext i j
  simp only [Matrix.conjTranspose_apply]
  fin_cases i <;> fin_cases j <;> simp [H_tri_apply]

/-- `G_tri` is strictly Hermitian (`G_triᴴ = G_tri`). -/
theorem G_tri_isHermitian : G_tri.IsHermitian := by
  unfold G_tri
  ext i j
  simp only [Matrix.conjTranspose_apply, Matrix.add_apply, Matrix.smul_apply, Matrix.one_apply,
    Matrix.mul_apply, Fin.sum_univ_three, smul_eq_mul]
  fin_cases i <;> fin_cases j <;> simp [H_tri_apply]

/-- **Main Theorem 4a(i) (Exact Left Inverse)**:
`G_tri * (H_tri - (1 / 2) • 1) = 1`. -/
theorem G_tri_left_inv : G_tri * (H_tri - (1 / 2 : ℂ) • 1) = 1 := by
  ext i j
  unfold G_tri
  simp only [Matrix.mul_apply, Matrix.sub_apply, Matrix.add_apply, Matrix.smul_apply,
    Matrix.one_apply, Fin.sum_univ_three, smul_eq_mul]
  fin_cases i <;> fin_cases j <;>
    simp [H_tri_apply] <;> ring_nf <;> simp [Complex.I_sq] <;> norm_num

/-- **Main Theorem 4a(ii) (Exact Right Inverse)**:
`(H_tri - (1 / 2) • 1) * G_tri = 1`. -/
theorem G_tri_right_inv : (H_tri - (1 / 2 : ℂ) • 1) * G_tri = 1 := by
  ext i j
  unfold G_tri
  simp only [Matrix.mul_apply, Matrix.sub_apply, Matrix.add_apply, Matrix.smul_apply,
    Matrix.one_apply, Fin.sum_univ_three, smul_eq_mul]
  fin_cases i <;> fin_cases j <;>
    simp [H_tri_apply] <;> ring_nf <;> simp [Complex.I_sq] <;> norm_num

/-- **Main Theorem 4a(iii) (Invertibility at `E₀ = 1/2`)**:
`IsUnit (H_tri - (1 / 2 : ℂ) • 1)`. -/
theorem isUnit_H_tri_sub_half : IsUnit (H_tri - (1 / 2 : ℂ) • 1) :=
  ⟨⟨H_tri - (1 / 2 : ℂ) • 1, G_tri, G_tri_right_inv, G_tri_left_inv⟩, rfl⟩

/-- Entrywise values of `G_tri` on the reverse cycle `(0, 2), (2, 1), (1, 0)`. -/
lemma G_tri_entries_rev :
    G_tri 0 2 = (-8 - 4 * Complex.I) / 11 ∧
    G_tri 2 1 = (-8 - 4 * Complex.I) / 11 ∧
    G_tri 1 0 = (-8 - 4 * Complex.I) / 11 := by
  refine ⟨?_, ?_, ?_⟩ <;>
    (unfold G_tri;
     simp only [Matrix.add_apply, Matrix.smul_apply, Matrix.one_apply, Matrix.mul_apply,
       Fin.sum_univ_three, smul_eq_mul, H_tri_apply];
     ring_nf;
     simp;
     ring)

/-- Left multiplication by singleton projector `P_tri a` isolates row `a`. -/
lemma P_tri_mul_apply (a : Fin 3) (M : Matrix (Fin 3) (Fin 3) ℂ) (i j : Fin 3) :
    (P_tri a * M) i j = if i = a then M a j else 0 := by
  simp only [Matrix.mul_apply, P_tri, Matrix.of_apply]
  by_cases hi : i = a
  · subst hi
    simp only [true_and, ite_true]
    rw [Finset.sum_eq_single i]
    · simp
    · intro k _ hki
      simp [hki]
    · intro h
      exact absurd (Finset.mem_univ i) h
  · simp [hi]

/-- Trace of `P_tri a * M` isolates the `(a, a)` diagonal entry `M a a`. -/
lemma trace_P_tri_mul (a : Fin 3) (M : Matrix (Fin 3) (Fin 3) ℂ) :
    Matrix.trace (P_tri a * M) = M a a := by
  simp only [Matrix.trace, Matrix.diag, P_tri_mul_apply]
  rw [Finset.sum_eq_single a]
  · simp
  · intro i _ hia
    simp [hia]
  · intro h
    exact absurd (Finset.mem_univ a) h

/-- Entrywise rank-1 factorization `(G * (P_tri a * M)) i j = G i a * M a j`. -/
lemma mul_P_tri_mul_apply (G M : Matrix (Fin 3) (Fin 3) ℂ) (a i j : Fin 3) :
    (G * (P_tri a * M)) i j = G i a * M a j := by
  rw [Matrix.mul_apply]
  simp only [P_tri_mul_apply]
  rw [Finset.sum_eq_single a]
  · simp
  · intro k _ hka
    simp [hka]
  · intro h
    exact absurd (Finset.mem_univ a) h

/-- **Main Theorem 4b (Exact `-64 / 121` Non-Vanishing `ℤ[i]` Chiral Triangle Flux)**:
`cechFlux P_tri G_tri 0 1 2 = -(64 / 121 : ℝ)`. -/
theorem chiral_triangle_cechFlux_eq :
    cechFlux P_tri G_tri 0 1 2 = -(64 / 121 : ℝ) := by
  unfold cechFlux
  have htr :
      Matrix.trace (P_tri 0 * G_tri * P_tri 2 * G_tri * P_tri 1 * G_tri) =
        G_tri 0 2 * G_tri 2 1 * G_tri 1 0 := by
    have hassoc :
        P_tri 0 * G_tri * P_tri 2 * G_tri * P_tri 1 * G_tri =
          P_tri 0 * (G_tri * (P_tri 2 * (G_tri * (P_tri 1 * G_tri)))) := by
      simp only [Matrix.mul_assoc]
    rw [hassoc, trace_P_tri_mul, mul_P_tri_mul_apply, mul_P_tri_mul_apply, mul_assoc]
  rw [htr]
  obtain ⟨h02, h21, h10⟩ := G_tri_entries_rev
  rw [h02, h21, h10]
  have hprod :
      ((-8 - 4 * Complex.I) / 11) * ((-8 - 4 * Complex.I) / 11) * ((-8 - 4 * Complex.I) / 11) =
        (-128 / 1331 : ℂ) + (-(64 / 121 : ℝ) : ℂ) * Complex.I := by
    apply Complex.ext
    · simp only [Complex.add_re, Complex.mul_re, Complex.sub_re, Complex.div_ofNat_re,
        Complex.ofReal_re, Complex.ofReal_im, Complex.I_re, Complex.I_im,
        Complex.neg_re, Complex.mul_im, Complex.sub_im, Complex.div_ofNat_im, Complex.neg_im]
      norm_num
    · simp only [Complex.add_im, Complex.mul_im, Complex.sub_im, Complex.div_ofNat_im,
        Complex.ofReal_re, Complex.ofReal_im, Complex.I_re, Complex.I_im,
        Complex.neg_im, Complex.mul_re, Complex.sub_re, Complex.div_ofNat_re, Complex.neg_re]
      norm_num
  rw [hprod]
  simp only [Complex.add_im, Complex.div_ofNat_im, Complex.neg_im, Complex.ofReal_im,
    Complex.mul_im, Complex.I_re, Complex.I_im]
  norm_num

/-- Corollary: `cechFlux P_tri G_tri 0 1 2 ≠ 0`. -/
theorem chiral_triangle_cechFlux_ne_zero :
    cechFlux P_tri G_tri 0 1 2 ≠ 0 := by
  rw [chiral_triangle_cechFlux_eq]
  norm_num

end ChiralTriangleFlux

end IncommensurateCut.Conjecture4
