import IncommensurateCut.Conjecture4.CechCurvature

/-!
# Uniform `k`-Fold Cover Divergence & Čech–Bianchi Coboundary Identities (Conjecture 4, Theorem 2)

1. **Uniform `k`-Fold Cover Divergence Identity (`sum_cechFlux_uniform_cover`)**:
   If a finite cover `{P_a}_{a ∈ ι}` satisfies `∑ a, P a = (k : ℂ) • 1` (`k : ℝ`), then
   `∑ a : ι, cechFlux P G a b c = k * (Matrix.trace (P c * G * P b * (G * G))).im`.
2. **Exact Čech Cochain Complex Identities (`cechBianchi_curl_eq_zero`, `cechCoboundary3_bianchi_eq_zero`)**:
   - `d₂ (d₁ θ) = 0` for every 1-cochain `θ : ι → ι → ℝ`.
   - `d₃ (d₂ Φ) = 0` for every 2-cochain `Φ : ι → ι → ι → ℝ`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section UniformCoverDivergence

variable {V ι : Type*} [Fintype V] [DecidableEq V] [Fintype ι]

/-- Čech 1-coboundary `(d₁ θ)(a, b, c) = θ(b, c) - θ(a, c) + θ(a, b)`. -/
def cechCurl1 (θ : ι → ι → ℝ) (a b c : ι) : ℝ :=
  θ b c - θ a c + θ a b

/-- Čech–Bianchi 2-coboundary `(d₂ Φ)(a, b, c, d) = Φ(b,c,d) - Φ(a,c,d) + Φ(a,b,d) - Φ(a,b,c)`. -/
def cechBianchi (Φ : ι → ι → ι → ℝ) (a b c d : ι) : ℝ :=
  Φ b c d - Φ a c d + Φ a b d - Φ a b c

/-- Čech 3-coboundary `(d₃ Ψ)(a, b, c, d, e)`. -/
def cechCoboundary3 (Ψ : ι → ι → ι → ι → ℝ) (a b c d e : ι) : ℝ :=
  Ψ b c d e - Ψ a c d e + Ψ a b d e - Ψ a b c e + Ψ a b c d

/-- **Main Theorem 2a (Uniform `k`-Fold Cover Divergence Identity)**:
If `∑ a : ι, P a = (k : ℂ) • 1` for real `k`, then summing `cechFlux P G a b c` over all
patches `a` collapses to `k * Im(Tr(P c * G * P b * G²))`. -/
theorem sum_cechFlux_uniform_cover {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ} {k : ℝ}
    (hcover : ∑ a : ι, P a = (k : ℂ) • (1 : Matrix V V ℂ)) (b c : ι) :
    ∑ a : ι, cechFlux P G a b c =
      k * (Matrix.trace (P c * G * P b * (G * G))).im := by
  unfold cechFlux
  set M : Matrix V V ℂ := G * P c * G * P b * G
  have hsum_im :
      ∑ a : ι, (Matrix.trace (P a * G * P c * G * P b * G)).im =
        (∑ a : ι, Matrix.trace (P a * M)).im := by
    rw [Complex.im_sum]
    refine Finset.sum_congr rfl fun a _ => ?_
    congr 1
    simp only [M, Matrix.mul_assoc]
  rw [hsum_im]
  have htr_sum :
      ∑ a : ι, Matrix.trace (P a * M) = Matrix.trace ((∑ a : ι, P a) * M) := by
    rw [Finset.sum_mul]
    simp only [Matrix.trace, Matrix.diag, Matrix.sum_apply]
    rw [Finset.sum_comm]
  rw [htr_sum, hcover, Matrix.smul_mul, Matrix.one_mul, Matrix.trace_smul, smul_eq_mul]
  have htr_cyc : Matrix.trace M = Matrix.trace (P c * G * P b * (G * G)) := by
    have h1 : M = G * (P c * G * P b * G) := by simp only [M, Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
    congr 1
    simp only [Matrix.mul_assoc]
  rw [htr_cyc, Complex.mul_im, Complex.ofReal_re, Complex.ofReal_im, zero_mul, add_zero]

omit [Fintype V] [DecidableEq V] [Fintype ι] in
/-- **Main Theorem 2b (`d₂ ∘ d₁ = 0`)**:
Every exact 2-cochain `d₁ θ` has identically vanishing Čech–Bianchi defect. -/
theorem cechBianchi_curl_eq_zero (θ : ι → ι → ℝ) (a b c d : ι) :
    cechBianchi (cechCurl1 θ) a b c d = 0 := by
  unfold cechBianchi cechCurl1
  ring

omit [Fintype V] [DecidableEq V] [Fintype ι] in
/-- **Main Theorem 2c (`d₃ ∘ d₂ = 0`)**:
The 3-coboundary of every Čech–Bianchi defect `d₂ Φ` vanishes identically. -/
theorem cechCoboundary3_bianchi_eq_zero (Φ : ι → ι → ι → ℝ) (a b c d e : ι) :
    cechCoboundary3 (cechBianchi Φ) a b c d e = 0 := by
  unfold cechCoboundary3 cechBianchi
  ring

end UniformCoverDivergence

end IncommensurateCut.Conjecture4
