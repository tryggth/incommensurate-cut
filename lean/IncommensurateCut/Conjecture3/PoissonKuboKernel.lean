import Mathlib.Analysis.SpecificLimits.Normed
import Mathlib.Analysis.SpecialFunctions.Complex.Circle
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
import Mathlib.Tactic

/-!
# Exact Discrete Wiener–Khinchin / Poisson–Lorentzian Kernel Duality (Conjecture 3, Theorem 4)

For `r φ : ℝ` with `|r| < 1`, define the discrete Poisson–Lorentzian Kubo kernel
`poissonKernel r φ := (1 - r ^ 2) / (1 - 2 * r * Real.cos φ + r ^ 2)`.

1. **Circle-Chord Lorentzian Denominator (`poisson_denom_eq_sin_sq`)**:
   `1 - 2 * r * Real.cos φ + r ^ 2 = (1 - r) ^ 2 + 4 * r * Real.sin (φ / 2) ^ 2`.
2. **Uniform Positivity (`poisson_denom_ge_one_sub_abs_sq`, `poissonKernel_pos`)**:
   `(1 - |r|) ^ 2 ≤ 1 - 2 * r * Real.cos φ + r ^ 2` and `0 < poissonKernel r φ` for `|r| < 1`.
3. **Exact Discrete Wiener–Khinchin Cosine Series (`hasSum_poissonKernel`)**:
   `HasSum (fun k : ℕ => if k = 0 then (1 : ℝ) else 2 * r ^ k * Real.cos ((k : ℝ) * φ)) (poissonKernel r φ)`.
-/

namespace IncommensurateCut.Conjecture3

section PoissonKuboKernel

/-- Discrete Poisson–Lorentzian spectral kernel `P_r(φ) = (1 - r²) / (1 - 2r cos φ + r²)`. -/
noncomputable def poissonKernel (r φ : ℝ) : ℝ :=
  (1 - r ^ 2) / (1 - 2 * r * Real.cos φ + r ^ 2)

/-- **Main Theorem 4a(i) (Exact Circle-Chord Lorentzian Denominator)**:
`1 - 2r cos φ + r² = (1 - r)² + 4r sin²(φ / 2)`. -/
theorem poisson_denom_eq_sin_sq (r φ : ℝ) :
    1 - 2 * r * Real.cos φ + r ^ 2 = (1 - r) ^ 2 + 4 * r * Real.sin (φ / 2) ^ 2 := by
  have hcos_half : Real.cos φ = 1 - 2 * Real.sin (φ / 2) ^ 2 := by
    have h1 : Real.cos φ = Real.cos (φ / 2 + φ / 2) := by ring_nf
    rw [h1, Real.cos_add]
    have hpyth : Real.cos (φ / 2) ^ 2 = 1 - Real.sin (φ / 2) ^ 2 := by
      linarith [Real.sin_sq_add_cos_sq (φ / 2)]
    nlinarith
  rw [hcos_half]
  ring

/-- **Main Theorem 4a(ii) (Uniform Denominator Lower Bound)**:
`(1 - |r|)² ≤ 1 - 2r cos φ + r²` for all real `r, φ`. -/
theorem poisson_denom_ge_one_sub_abs_sq (r φ : ℝ) :
    (1 - |r|) ^ 2 ≤ 1 - 2 * r * Real.cos φ + r ^ 2 := by
  have hcos : |Real.cos φ| ≤ 1 := Real.abs_cos_le_one φ
  have hprod : r * Real.cos φ ≤ |r| := by
    calc r * Real.cos φ ≤ |r * Real.cos φ| := le_abs_self _
      _ = |r| * |Real.cos φ| := abs_mul r (Real.cos φ)
      _ ≤ |r| * 1 := mul_le_mul_of_nonneg_left hcos (abs_nonneg r)
      _ = |r| := mul_one |r|
  have hsq : |r| ^ 2 = r ^ 2 := sq_abs r
  nlinarith

/-- **Main Theorem 4a(iii) (Strict Positivity)**:
For `|r| < 1`, the Poisson–Lorentzian kernel `poissonKernel r φ` is strictly positive. -/
theorem poissonKernel_pos {r : ℝ} (hr : |r| < 1) (φ : ℝ) :
    0 < poissonKernel r φ := by
  unfold poissonKernel
  have hnum : 0 < 1 - r ^ 2 := by
    have hsq : r ^ 2 = |r| ^ 2 := (sq_abs r).symm
    rw [hsq]
    nlinarith [abs_nonneg r]
  have hden : 0 < 1 - 2 * r * Real.cos φ + r ^ 2 := by
    have hlb := poisson_denom_ge_one_sub_abs_sq r φ
    have hpos : 0 < (1 - |r|) ^ 2 := by nlinarith
    linarith
  exact div_pos hnum hden

/-- Real part of `((r : ℂ) * exp (I * φ)) ^ k` equals `r ^ k * cos (k * φ)`. -/
lemma re_pow_mul_exp_I (r φ : ℝ) (k : ℕ) :
    (((r : ℂ) * Complex.exp (Complex.I * (φ : ℂ))) ^ k).re =
      r ^ k * Real.cos ((k : ℝ) * φ) := by
  rw [mul_pow, ← Complex.exp_nat_mul]
  have harg : (k : ℂ) * (Complex.I * (φ : ℂ)) = (((k : ℝ) * φ : ℝ) : ℂ) * Complex.I := by
    push_cast
    ring
  rw [harg, Complex.exp_mul_I]
  rw [← Complex.ofReal_pow]
  simp only [Complex.mul_re, Complex.ofReal_re, Complex.ofReal_im,
    Complex.add_re, Complex.add_im,
    Complex.cos_ofReal_re, Complex.sin_ofReal_re, Complex.cos_ofReal_im, Complex.sin_ofReal_im,
    Complex.I_re, Complex.I_im]
  ring

/-- Real part of `2 * (1 - r e^{iφ})⁻¹ - 1` equals `poissonKernel r φ`. -/
lemma two_mul_re_inv_one_sub_sub_one {r : ℝ} (hr : |r| < 1) (φ : ℝ) :
    2 * ((1 - (r : ℂ) * Complex.exp (Complex.I * (φ : ℂ)))⁻¹).re - 1 =
      poissonKernel r φ := by
  let w : ℂ := 1 - (r : ℂ) * Complex.exp (Complex.I * (φ : ℂ))
  have hw_re : w.re = 1 - r * Real.cos φ := by
    have harg : Complex.I * (φ : ℂ) = (φ : ℂ) * Complex.I := mul_comm _ _
    simp only [w, harg, Complex.exp_mul_I, Complex.sub_re, Complex.one_re,
      Complex.mul_re, Complex.ofReal_re, Complex.ofReal_im,
      Complex.add_re, Complex.add_im, Complex.cos_ofReal_re, Complex.sin_ofReal_re,
      Complex.cos_ofReal_im, Complex.sin_ofReal_im, Complex.I_re, Complex.I_im]
    ring
  have hw_im : w.im = -(r * Real.sin φ) := by
    have harg : Complex.I * (φ : ℂ) = (φ : ℂ) * Complex.I := mul_comm _ _
    simp only [w, harg, Complex.exp_mul_I, Complex.sub_im, Complex.one_im,
      Complex.mul_im, Complex.ofReal_re, Complex.ofReal_im,
      Complex.add_re, Complex.add_im, Complex.cos_ofReal_re, Complex.sin_ofReal_re,
      Complex.cos_ofReal_im, Complex.sin_ofReal_im, Complex.I_re, Complex.I_im]
    ring
  have hns : Complex.normSq w = 1 - 2 * r * Real.cos φ + r ^ 2 := by
    rw [Complex.normSq_apply, hw_re, hw_im]
    have hpyth : Real.cos φ ^ 2 + Real.sin φ ^ 2 = 1 := by
      linarith [Real.sin_sq_add_cos_sq φ]
    nlinarith
  have hden_pos : 0 < 1 - 2 * r * Real.cos φ + r ^ 2 := by
    have hlb := poisson_denom_ge_one_sub_abs_sq r φ
    have hpos : 0 < (1 - |r|) ^ 2 := by nlinarith
    linarith
  have hden_ne : 1 - 2 * r * Real.cos φ + r ^ 2 ≠ 0 := ne_of_gt hden_pos
  change 2 * (w⁻¹).re - 1 = poissonKernel r φ
  rw [Complex.inv_re, hw_re, hns]
  unfold poissonKernel
  field_simp [hden_ne]
  ring

/-- **Main Theorem 4b (Exact Discrete Wiener–Khinchin / Poisson–Lorentzian Cosine Series)**:
For every `r` with `|r| < 1` and every real phase `φ`,
`1 + 2 ∑_{k=1}^∞ r^k cos(k φ) = (1 - r²) / (1 - 2r cos φ + r²)`. -/
theorem hasSum_poissonKernel {r : ℝ} (hr : |r| < 1) (φ : ℝ) :
    HasSum (fun k : ℕ => if k = 0 then (1 : ℝ) else 2 * r ^ k * Real.cos ((k : ℝ) * φ))
      (poissonKernel r φ) := by
  let z : ℂ := (r : ℂ) * Complex.exp (Complex.I * (φ : ℂ))
  have hz_norm : ‖z‖ < 1 := by
    have hexp : ‖Complex.exp (Complex.I * (φ : ℂ))‖ = 1 := by
      rw [mul_comm]
      exact Complex.norm_exp_ofReal_mul_I φ
    calc ‖z‖ = ‖(r : ℂ)‖ * ‖Complex.exp (Complex.I * (φ : ℂ))‖ := norm_mul _ _
      _ = |r| * 1 := by rw [Complex.norm_real, Real.norm_eq_abs, hexp]
      _ = |r| := mul_one _
      _ < 1 := hr
  have hgeom : HasSum (fun k : ℕ => z ^ k) (1 - z)⁻¹ :=
    hasSum_geometric_of_norm_lt_one hz_norm
  have hgeom_re : HasSum (fun k : ℕ => (z ^ k).re) ((1 - z)⁻¹).re :=
    Complex.reCLM.hasSum hgeom
  have htwo : HasSum (fun k : ℕ => 2 * (z ^ k).re) (2 * ((1 - z)⁻¹).re) :=
    hgeom_re.mul_left 2
  have hone : HasSum (fun k : ℕ => if k = 0 then (1 : ℝ) else 0) 1 :=
    hasSum_ite_eq 0 (1 : ℝ)
  have hsub := htwo.sub hone
  rw [two_mul_re_inv_one_sub_sub_one hr φ] at hsub
  refine hsub.congr_fun fun k => ?_
  rw [re_pow_mul_exp_I]
  by_cases hk : k = 0
  · subst hk
    simp
    norm_num
  · simp [hk, mul_assoc]

end PoissonKuboKernel

end IncommensurateCut.Conjecture3
