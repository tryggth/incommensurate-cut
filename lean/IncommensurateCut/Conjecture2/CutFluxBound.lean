import IncommensurateCut.Conjecture2.CayleyUnitary
import Mathlib.LinearAlgebra.Matrix.Trace
import Mathlib.Analysis.Complex.Basic
import Mathlib.Tactic

/-!
# Exact Discrete Cayley Continuity & Sharp Pauli Min-Cut Flux Ceiling

For any finite vertex set `V`, Hermitian Hamiltonian `H : Matrix V V ℂ`, and region `C : Finset V`
with diagonal projector `projC C`:
1. **Cut Localization Lemma**: `(projC C * H - H * projC C) u v = 0` whenever `u ∈ C ↔ v ∈ C`.
2. **Exact Discrete Cayley Continuity Identity**:
   For `ψ1 = cayleyUnitary H τ *ᵥ ψ0` and `ψmid = (1/2) • (ψ0 + ψ1)`,
   `ψ1 - ψ0 = -(2 τ i) • H *ᵥ ψmid` and
   `⟨ψ0, P_C ψ0⟩.re - ⟨ψ1, P_C ψ1⟩.re = 2 τ ⟨ψmid, i (P_C H - H P_C) ψmid⟩.re`.
3. **Sharp Pauli Min-Cut Flux Bound**:
   For any Hermitian density matrix `ρ` satisfying the Pauli exclusion bounds `0 ≤ ρ ≤ I`
   (`IsPauliBounded ρ`),
   `|Re(Tr(ρ * i (P_C H - H P_C)))| ≤ ∑ u ∈ C, ∑ v ∈ univ \ C, ‖H u v‖`.
4. **Cayley Midpoint Pauli Preservation**:
   `ρ_mid = (1 + iτH)⁻¹ ρ ((1 + iτH)⁻¹)ᴴ` preserves `IsPauliBounded` via resolvent contractivity.
5. **Sharpness Witness on `Fin 2`**:
   Concrete `2 × 2` Pauli-bounded state attaining exact equality `1 = ‖H 0 1‖`.
-/

namespace IncommensurateCut.Conjecture2

open Matrix

section CutFlux

variable {V : Type*} [Fintype V] [DecidableEq V]

/-- Diagonal orthogonal projector onto a finite vertex subset `C : Finset V`. -/
def projC (C : Finset V) : Matrix V V ℂ :=
  Matrix.diagonal (fun u => if u ∈ C then (1 : ℂ) else 0)

omit [Fintype V] in
lemma projC_isHermitian (C : Finset V) : (projC C).IsHermitian := by
  ext i j
  simp only [projC, conjTranspose_apply, diagonal_apply]
  by_cases h : i = j
  · subst h
    split_ifs <;> simp
  · have hji : j ≠ i := Ne.symm h
    simp [h, hji]

/-- **Cut Localization Lemma**: The commutator `P_C H - H P_C` vanishes identically on
interior-interior and exterior-exterior vertex pairs. -/
theorem cut_commutator_eq_zero_of_iff (C : Finset V) (H : Matrix V V ℂ) {u v : V}
    (huv : u ∈ C ↔ v ∈ C) :
    (projC C * H - H * projC C) u v = 0 := by
  simp only [Matrix.sub_apply, projC, diagonal_mul, mul_diagonal]
  by_cases hu : u ∈ C
  · have hv : v ∈ C := huv.mp hu
    simp [hu, hv]
  · have hv : v ∉ C := fun hv => hu (huv.mpr hv)
    simp [hu, hv]

/-- Midpoint identity `(1 + iτH) *ᵥ ψmid = ψ0` for `ψmid = (1/2) • (ψ0 + U_τ ψ0)`. -/
lemma one_add_mulVec_midpoint {H : Matrix V V ℂ} (hH : H.IsHermitian) (τ : ℝ) (ψ0 : V → ℂ) :
    (1 + (Complex.I * (τ : ℂ)) • H).mulVec
      ((1 / 2 : ℂ) • (ψ0 + (cayleyUnitary H τ).mulVec ψ0)) = ψ0 := by
  let A : Matrix V V ℂ := 1 + (Complex.I * (τ : ℂ)) • H
  let B : Matrix V V ℂ := 1 - (Complex.I * (τ : ℂ)) • H
  have hA_det : IsUnit A.det :=
    (Matrix.isUnit_iff_isUnit_det A).mp (isUnit_one_add_I_tau_smul hH τ)
  have hAAinv : A * A⁻¹ = 1 := Matrix.mul_nonsing_inv A hA_det
  have hcomm : A * B = B * A := one_add_comm_one_sub H τ
  have hAU : A * cayleyUnitary H τ = B := by
    change A * (B * A⁻¹) = B
    calc A * (B * A⁻¹) = (A * B) * A⁻¹ := by rw [Matrix.mul_assoc]
      _ = (B * A) * A⁻¹ := by rw [hcomm]
      _ = B * (A * A⁻¹) := by rw [Matrix.mul_assoc]
      _ = B := by rw [hAAinv, Matrix.mul_one]
  have hAB : A + B = (2 : ℂ) • (1 : Matrix V V ℂ) := by
    ext i j
    simp only [A, B, Matrix.add_apply, Matrix.sub_apply, Matrix.smul_apply, Matrix.one_apply, smul_eq_mul]
    ring
  calc A.mulVec ((1 / 2 : ℂ) • (ψ0 + (cayleyUnitary H τ).mulVec ψ0))
      = (1 / 2 : ℂ) • (A.mulVec ψ0 + (A * cayleyUnitary H τ).mulVec ψ0) := by
          rw [Matrix.mulVec_smul, Matrix.mulVec_add, Matrix.mulVec_mulVec]
    _ = (1 / 2 : ℂ) • ((A + B).mulVec ψ0) := by rw [hAU, ← Matrix.add_mulVec]
    _ = (1 / 2 : ℂ) • (((2 : ℂ) • (1 : Matrix V V ℂ)).mulVec ψ0) := by rw [hAB]
    _ = ψ0 := by
          rw [Matrix.smul_mulVec, Matrix.one_mulVec, smul_smul]
          norm_num

/-- Midpoint identity `(1 - iτH) *ᵥ ψmid = ψ1` for `ψ1 = U_τ ψ0`. -/
lemma one_sub_mulVec_midpoint {H : Matrix V V ℂ} (hH : H.IsHermitian) (τ : ℝ) (ψ0 : V → ℂ) :
    (1 - (Complex.I * (τ : ℂ)) • H).mulVec
      ((1 / 2 : ℂ) • (ψ0 + (cayleyUnitary H τ).mulVec ψ0)) = (cayleyUnitary H τ).mulVec ψ0 := by
  let ψ1 := (cayleyUnitary H τ).mulVec ψ0
  let ψmid := (1 / 2 : ℂ) • (ψ0 + ψ1)
  have hadd : (1 + (Complex.I * (τ : ℂ)) • H).mulVec ψmid = ψ0 :=
    one_add_mulVec_midpoint hH τ ψ0
  have hsum : (1 + (Complex.I * (τ : ℂ)) • H).mulVec ψmid +
      (1 - (Complex.I * (τ : ℂ)) • H).mulVec ψmid = (2 : ℂ) • ψmid := by
    rw [← Matrix.add_mulVec]
    have h2 : (1 + (Complex.I * (τ : ℂ)) • H) + (1 - (Complex.I * (τ : ℂ)) • H) =
        (2 : ℂ) • (1 : Matrix V V ℂ) := by
      ext i j
      simp only [Matrix.add_apply, Matrix.sub_apply, Matrix.smul_apply, Matrix.one_apply, smul_eq_mul]
      ring
    rw [h2, Matrix.smul_mulVec, Matrix.one_mulVec]
  have h2mid : (2 : ℂ) • ψmid = ψ0 + ψ1 := by
    simp only [ψmid, smul_smul]
    norm_num
  rw [hadd, h2mid] at hsum
  exact add_left_cancel hsum

/-- **Discrete Cayley Step Equation**: `ψ1 - ψ0 = -(2 τ i) • H *ᵥ ψmid`. -/
theorem cayley_step_diff_eq {H : Matrix V V ℂ} (hH : H.IsHermitian) (τ : ℝ) (ψ0 : V → ℂ) :
    (cayleyUnitary H τ).mulVec ψ0 - ψ0 =
      (-(2 * (τ : ℂ) * Complex.I)) •
        H.mulVec ((1 / 2 : ℂ) • (ψ0 + (cayleyUnitary H τ).mulVec ψ0)) := by
  set ψmid := (1 / 2 : ℂ) • (ψ0 + (cayleyUnitary H τ).mulVec ψ0)
  have h0 : ψ0 = ψmid + (Complex.I * (τ : ℂ)) • H.mulVec ψmid := by
    have := one_add_mulVec_midpoint hH τ ψ0
    simpa [Matrix.add_mulVec, Matrix.smul_mulVec, ψmid] using this.symm
  have h1 : (cayleyUnitary H τ).mulVec ψ0 = ψmid - (Complex.I * (τ : ℂ)) • H.mulVec ψmid := by
    have := one_sub_mulVec_midpoint hH τ ψ0
    simpa [Matrix.sub_mulVec, Matrix.smul_mulVec, ψmid] using this.symm
  ext i
  have h0i := congrFun h0 i
  have h1i := congrFun h1 i
  simp only [Pi.sub_apply, Pi.add_apply, Pi.smul_apply, smul_eq_mul] at h0i h1i ⊢
  rw [h1i, h0i]
  ring

omit [DecidableEq V] in
/-- Helper: `star (H *ᵥ a) ⬝ᵥ b = star a ⬝ᵥ H *ᵥ b` for Hermitian `H`. -/
lemma dotProduct_star_mulVec_left {H : Matrix V V ℂ} (hH : H.IsHermitian) (a b : V → ℂ) :
    star (H.mulVec a) ⬝ᵥ b = star a ⬝ᵥ H.mulVec b := by
  simp only [dotProduct, mulVec, Pi.star_apply, star_sum, star_mul', Finset.sum_mul,
    Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun i _ => Finset.sum_congr rfl fun j _ => ?_
  have hij : star (H j i) = H i j := by
    have := congrArg (fun M : Matrix V V ℂ => M i j) hH.eq
    simpa [conjTranspose_apply] using this
  rw [hij]
  ring

/-- **Main Theorem 3a (Exact Discrete Cayley Continuity Identity)**:
The exact one-step probability loss from region `C` equals `2 τ` times the midpoint cut-current
expectation `⟨ψmid, i (P_C H - H P_C) ψmid⟩.re`. -/
theorem cayley_discrete_continuity {H : Matrix V V ℂ} (hH : H.IsHermitian) (τ : ℝ)
    (C : Finset V) (ψ0 : V → ℂ) :
    let ψ1 := (cayleyUnitary H τ).mulVec ψ0
    let ψmid := (1 / 2 : ℂ) • (ψ0 + ψ1)
    (star ψ0 ⬝ᵥ (projC C).mulVec ψ0).re - (star ψ1 ⬝ᵥ (projC C).mulVec ψ1).re =
      2 * τ * (star ψmid ⬝ᵥ (Complex.I • (projC C * H - H * projC C)).mulVec ψmid).re := by
  intro ψ1 ψmid
  set c : ℂ := Complex.I * (τ : ℂ)
  set w : V → ℂ := H.mulVec ψmid
  have h0 : ψ0 = ψmid + c • w := by
    have := one_add_mulVec_midpoint hH τ ψ0
    simpa [Matrix.add_mulVec, Matrix.smul_mulVec, ψmid, c, w] using this.symm
  have h1 : ψ1 = ψmid - c • w := by
    have := one_sub_mulVec_midpoint hH τ ψ0
    simpa [Matrix.sub_mulVec, Matrix.smul_mulVec, ψmid, c, w] using this.symm
  have hstar_c : star c = -c := by simp [c, mul_comm]
  have hdiff_c :
      star ψ0 ⬝ᵥ (projC C).mulVec ψ0 - star ψ1 ⬝ᵥ (projC C).mulVec ψ1 =
        (2 * (τ : ℂ)) * (star ψmid ⬝ᵥ (Complex.I • (projC C * H - H * projC C)).mulVec ψmid) := by
    rw [h0, h1]
    have hexp :
        star (ψmid + c • w) ⬝ᵥ (projC C).mulVec (ψmid + c • w) -
        star (ψmid - c • w) ⬝ᵥ (projC C).mulVec (ψmid - c • w) =
          (2 * c) * (star ψmid ⬝ᵥ (projC C).mulVec w) +
          (2 * star c) * (star w ⬝ᵥ (projC C).mulVec ψmid) := by
      simp only [star_add, star_sub, star_smul, Matrix.mulVec_add, Matrix.mulVec_sub,
        Matrix.mulVec_smul, add_dotProduct, sub_dotProduct, dotProduct_add, dotProduct_sub,
        smul_dotProduct, dotProduct_smul, smul_eq_mul]
      ring
    rw [hexp, hstar_c]
    have hhw : star w ⬝ᵥ (projC C).mulVec ψmid = star ψmid ⬝ᵥ (H * projC C).mulVec ψmid := by
      rw [dotProduct_star_mulVec_left hH ψmid ((projC C).mulVec ψmid), Matrix.mulVec_mulVec]
    have hph : star ψmid ⬝ᵥ (projC C).mulVec w = star ψmid ⬝ᵥ (projC C * H).mulVec ψmid := by
      rw [Matrix.mulVec_mulVec]
    rw [hhw, hph]
    simp only [c, Matrix.smul_mulVec, Matrix.sub_mulVec, dotProduct_smul, dotProduct_sub,
      smul_eq_mul]
    ring
  have hre := congrArg Complex.re hdiff_c
  rw [Complex.sub_re, Complex.mul_re] at hre
  have h2t_re : (2 * (τ : ℂ)).re = 2 * τ := by simp
  have h2t_im : (2 * (τ : ℂ)).im = 0 := by simp
  rw [h2t_re, h2t_im] at hre
  linarith

/-- Fermionic Pauli operator bounds `0 ≤ ρ ≤ I` encoded in quadratic-form form. -/
def IsPauliBounded (ρ : Matrix V V ℂ) : Prop :=
  ∀ x : V → ℂ, 0 ≤ (star x ⬝ᵥ ρ.mulVec x).re ∧ (star x ⬝ᵥ ρ.mulVec x).re ≤ (star x ⬝ᵥ x).re

/-- **Two-Site Sharp Pauli Off-Diagonal Bound**:
For any Hermitian Pauli-bounded `ρ`, distinct vertices `u ≠ v`, and weight `w : ℂ`,
`|2 * (w * ρ v u).im| ≤ ‖w‖`. -/
theorem pauli_two_site_im_bound {ρ : Matrix V V ℂ} (hρH : ρ.IsHermitian)
    (hρP : IsPauliBounded ρ) {u v : V} (huv : u ≠ v) (w : ℂ) :
    |2 * (w * ρ v u).im| ≤ ‖w‖ := by
  by_cases hw : w = 0
  · simp [hw]
  have hw_pos : 0 < ‖w‖ := norm_pos_iff.mpr hw
  set ω : ℂ := Complex.I * star w / (‖w‖ : ℂ)
  have hstar_ω : star ω = -Complex.I * w / (‖w‖ : ℂ) := by
    simp only [ω, star_div₀, star_mul', Complex.star_def, Complex.conj_I, Complex.conj_ofReal,
      starRingEnd_self_apply]
  have hω_norm : star ω * ω = 1 := by
    rw [hstar_ω]
    have hww : w * star w = ((‖w‖ ^ 2 : ℝ) : ℂ) := by
      rw [Complex.star_def, Complex.mul_conj, Complex.normSq_eq_norm_sq, Complex.ofReal_pow]
    have hnorm_ne : (‖w‖ : ℂ) ≠ 0 := Complex.ofReal_ne_zero.mpr (ne_of_gt hw_pos)
    calc (-Complex.I * w / (‖w‖ : ℂ)) * (Complex.I * star w / (‖w‖ : ℂ))
        = (-(Complex.I * Complex.I)) * (w * star w) / ((‖w‖ : ℂ) * (‖w‖ : ℂ)) := by ring
      _ = 1 * ((‖w‖ ^ 2 : ℝ) : ℂ) / ((‖w‖ : ℂ) * (‖w‖ : ℂ)) := by
            rw [Complex.I_mul_I, hww]; norm_num
      _ = 1 := by
            rw [Complex.ofReal_pow, one_mul, sq]
            exact div_self (mul_ne_zero hnorm_ne hnorm_ne)
  let e_u : V → ℂ := Pi.single u 1
  let e_v : V → ℂ := Pi.single v 1
  let xp : V → ℂ := e_u + ω • e_v
  let xm : V → ℂ := e_u - ω • e_v
  have hvu : v ≠ u := huv.symm
  have hsum_uv : ∀ f : V → ℂ, (∀ k : V, k ≠ u → k ≠ v → f k = 0) →
      ∑ k : V, f k = f u + f v := by
    intro f hf
    rw [← Finset.add_sum_erase _ _ (Finset.mem_univ u)]
    rw [← Finset.add_sum_erase _ _ (Finset.mem_erase.mpr ⟨hvu, Finset.mem_univ v⟩)]
    have hrest : ∑ k ∈ (Finset.univ.erase u).erase v, f k = 0 := by
      refine Finset.sum_eq_zero fun k hk => ?_
      have hkv : k ≠ v := (Finset.mem_erase.mp hk).1
      have hku : k ≠ u := (Finset.mem_erase.mp (Finset.mem_erase.mp hk).2).1
      exact hf k hku hkv
    rw [hrest, add_zero]
  have hnorm_x : ∀ s : ℂ, star s * s = 1 → (star (e_u + s • e_v) ⬝ᵥ (e_u + s • e_v)).re = 2 := by
    intro s hs
    have hdot : star (e_u + s • e_v) ⬝ᵥ (e_u + s • e_v) = 1 + star s * s := by
      simp only [dotProduct, e_u, e_v, Pi.add_apply, Pi.smul_apply, Pi.star_apply, smul_eq_mul]
      rw [hsum_uv _ (fun k hku hkv => by
        simp [Pi.single_eq_of_ne hku, Pi.single_eq_of_ne hkv])]
      simp [Pi.single_eq_same, Pi.single_eq_of_ne huv, Pi.single_eq_of_ne hvu]
    rw [hdot, hs]
    norm_num
  have hquad_x : ∀ s : ℂ, star s * s = 1 →
      (star (e_u + s • e_v) ⬝ᵥ ρ.mulVec (e_u + s • e_v)).re =
        (ρ u u).re + (ρ v v).re + 2 * (star s * ρ v u).re := by
    intro s hs
    have hdot : star (e_u + s • e_v) ⬝ᵥ ρ.mulVec (e_u + s • e_v) =
        ρ u u + s * ρ u v + star s * ρ v u + (star s * s) * ρ v v := by
      have hmul : ∀ i, ρ.mulVec (e_u + s • e_v) i = ρ i u + s * ρ i v := by
        intro i
        simp only [mulVec, dotProduct, e_u, e_v, Pi.add_apply, Pi.smul_apply, smul_eq_mul]
        rw [hsum_uv _ (fun k hku hkv => by
          simp [Pi.single_eq_of_ne hku, Pi.single_eq_of_ne hkv])]
        simp [Pi.single_eq_same, Pi.single_eq_of_ne huv, Pi.single_eq_of_ne hvu, mul_comm]
      simp only [dotProduct, hmul, e_u, e_v, Pi.add_apply, Pi.smul_apply, Pi.star_apply,
        smul_eq_mul]
      rw [hsum_uv _ (fun k hku hkv => by
        simp [Pi.single_eq_of_ne hku, Pi.single_eq_of_ne hkv])]
      simp only [Pi.single_eq_same, Pi.single_eq_of_ne huv, Pi.single_eq_of_ne hvu,
        mul_zero, zero_add, add_zero, mul_one, star_one, one_mul]
      ring
    rw [hdot, hs, one_mul]
    have hρ_uv : ρ u v = star (ρ v u) := by
      have := congrArg (fun M : Matrix V V ℂ => M u v) hρH.eq
      simpa [conjTranspose_apply] using this.symm
    have hpair : (s * ρ u v).re = (star s * ρ v u).re := by
      rw [hρ_uv]
      have hconj : star (star s * ρ v u) = s * star (ρ v u) := by
        simp [mul_comm]
      rw [← hconj]
      exact Complex.conj_re (star s * ρ v u)
    simp only [Complex.add_re, hpair]
    ring
  have hneg_ω : star (-ω) * (-ω) = 1 := by
    rw [star_neg, neg_mul_neg]
    exact hω_norm
  have hp := hρP xp
  have hm := hρP xm
  have hxm_eq : xm = e_u + (-ω) • e_v := by
    simp only [xm, neg_smul, sub_eq_add_neg]
  rw [hnorm_x ω hω_norm, hquad_x ω hω_norm] at hp
  rw [hxm_eq, hnorm_x (-ω) hneg_ω, hquad_x (-ω) hneg_ω] at hm
  have hstar_neg : (star (-ω) * ρ v u).re = -(star ω * ρ v u).re := by
    simp
  rw [hstar_neg] at hm
  have hB_abs : |2 * (star ω * ρ v u).re| ≤ 1 := by
    rw [abs_le]
    constructor <;> linarith
  have hB_eval : (star ω * ρ v u).re = (w * ρ v u).im / ‖w‖ := by
    rw [hstar_ω]
    have heq : (-Complex.I * w / (‖w‖ : ℂ)) * ρ v u = (-Complex.I * (w * ρ v u)) / (‖w‖ : ℂ) := by
      ring
    rw [heq, Complex.div_ofReal_re]
    simp [Complex.mul_re]
  rw [hB_eval] at hB_abs
  have hrew : |2 * ((w * ρ v u).im / ‖w‖)| = |2 * (w * ρ v u).im| / ‖w‖ := by
    rw [← mul_div_assoc, abs_div, abs_of_pos hw_pos]
  rw [hrew, div_le_one hw_pos] at hB_abs
  exact hB_abs

/-- Exact cut expansion of `Re(Tr(ρ * i (P_C H - H P_C)))`. -/
lemma trace_cut_flux_re_eq {ρ H : Matrix V V ℂ} (hρH : ρ.IsHermitian) (hHH : H.IsHermitian)
    (C : Finset V) :
    (Matrix.trace (ρ * (Complex.I • (projC C * H - H * projC C)))).re =
      ∑ u ∈ C, ∑ v ∈ Finset.univ \ C, (-2 * (H u v * ρ v u).im) := by
  have htr : Matrix.trace (ρ * (Complex.I • (projC C * H - H * projC C))) =
      ∑ u : V, ∑ v : V,
        ρ v u * (Complex.I * ((if u ∈ C then (1 : ℂ) else 0) * H u v -
          H u v * (if v ∈ C then (1 : ℂ) else 0))) := by
    have hcomm_entry : ∀ u v : V,
        (projC C * H - H * projC C) u v =
          (if u ∈ C then (1 : ℂ) else 0) * H u v - H u v * (if v ∈ C then (1 : ℂ) else 0) := by
      intro u v
      simp only [Matrix.sub_apply, projC, diagonal_mul, mul_diagonal]
    simp only [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, hcomm_entry,
      smul_eq_mul]
    rw [Finset.sum_comm]
  rw [htr]
  have hsplit_u :
      (∑ u : V, ∑ v : V,
        ρ v u * (Complex.I * ((if u ∈ C then (1 : ℂ) else 0) * H u v -
          H u v * (if v ∈ C then (1 : ℂ) else 0)))) =
      (∑ u ∈ C, ∑ v ∈ Finset.univ \ C, Complex.I * (H u v * ρ v u)) +
      (∑ u ∈ Finset.univ \ C, ∑ v ∈ C, -(Complex.I * (H u v * ρ v u))) := by
    rw [← Finset.sum_sdiff (Finset.subset_univ C), add_comm]
    congr 1
    · refine Finset.sum_congr rfl fun u hu => ?_
      rw [← Finset.sum_sdiff (Finset.subset_univ C)]
      have hC0 : ∑ v ∈ C,
          ρ v u * (Complex.I * ((if u ∈ C then (1 : ℂ) else 0) * H u v -
            H u v * (if v ∈ C then (1 : ℂ) else 0))) = 0 :=
        Finset.sum_eq_zero fun v hv => by simp [hu, hv]
      rw [hC0, add_zero]
      refine Finset.sum_congr rfl fun v hv => ?_
      have hv_not : v ∉ C := (Finset.mem_sdiff.mp hv).2
      simp only [hu, hv_not, ↓reduceIte, one_mul, mul_zero, sub_zero]
      ring
    · refine Finset.sum_congr rfl fun u hu => ?_
      have hu_not : u ∉ C := (Finset.mem_sdiff.mp hu).2
      rw [← Finset.sum_sdiff (Finset.subset_univ C)]
      have hNC0 : ∑ v ∈ Finset.univ \ C,
          ρ v u * (Complex.I * ((if u ∈ C then (1 : ℂ) else 0) * H u v -
            H u v * (if v ∈ C then (1 : ℂ) else 0))) = 0 :=
        Finset.sum_eq_zero fun v hv => by
          have hv_not : v ∉ C := (Finset.mem_sdiff.mp hv).2
          simp [hu_not, hv_not]
      rw [hNC0, zero_add]
      refine Finset.sum_congr rfl fun v hv => ?_
      simp only [hu_not, hv, ↓reduceIte, zero_mul, mul_one, zero_sub]
      ring
  rw [hsplit_u]
  rw [Finset.sum_comm (s := Finset.univ \ C) (t := C)]
  rw [Complex.add_re, Complex.re_sum, Complex.re_sum, ← Finset.sum_add_distrib]
  refine Finset.sum_congr rfl fun u _ => ?_
  rw [Complex.re_sum, Complex.re_sum, ← Finset.sum_add_distrib]
  refine Finset.sum_congr rfl fun v _ => ?_
  have hH_vu : H v u = star (H u v) := by
    have := congrArg (fun M : Matrix V V ℂ => M v u) hHH.eq
    simpa [conjTranspose_apply] using this.symm
  have hρ_uv : ρ u v = star (ρ v u) := by
    have := congrArg (fun M : Matrix V V ℂ => M u v) hρH.eq
    simpa [conjTranspose_apply] using this.symm
  rw [hH_vu, hρ_uv]
  simp only [Complex.neg_re, Complex.mul_re, Complex.I_re, Complex.I_im, Complex.star_def,
    Complex.conj_re, Complex.conj_im, Complex.mul_im]
  ring

/-- **Main Theorem 3b (Sharp Pauli Min-Cut Flux Ceiling)**:
For any Hermitian Hamiltonian `H` and Hermitian Pauli-bounded state `0 ≤ ρ ≤ I`,
the total probability current across any cut `C` cannot exceed the cut capacity `∑_{u∈C, v∉C} ‖H u v‖`. -/
theorem pauli_min_cut_flux_bound {ρ H : Matrix V V ℂ} (hρH : ρ.IsHermitian) (hHH : H.IsHermitian)
    (hρP : IsPauliBounded ρ) (C : Finset V) :
    |(Matrix.trace (ρ * (Complex.I • (projC C * H - H * projC C)))).re| ≤
      ∑ u ∈ C, ∑ v ∈ Finset.univ \ C, ‖H u v‖ := by
  rw [trace_cut_flux_re_eq hρH hHH C]
  calc |∑ u ∈ C, ∑ v ∈ Finset.univ \ C, (-2 * (H u v * ρ v u).im)|
      ≤ ∑ u ∈ C, |∑ v ∈ Finset.univ \ C, (-2 * (H u v * ρ v u).im)| :=
        Finset.abs_sum_le_sum_abs _ _
    _ ≤ ∑ u ∈ C, ∑ v ∈ Finset.univ \ C, |-2 * (H u v * ρ v u).im| :=
        Finset.sum_le_sum fun u _ => Finset.abs_sum_le_sum_abs _ _
    _ ≤ ∑ u ∈ C, ∑ v ∈ Finset.univ \ C, ‖H u v‖ := by
        refine Finset.sum_le_sum fun u hu => Finset.sum_le_sum fun v hv => ?_
        have huv : u ≠ v := fun heq => (Finset.mem_sdiff.mp hv).2 (heq ▸ hu)
        have hneg : |-2 * (H u v * ρ v u).im| = |2 * (H u v * ρ v u).im| := by
          rw [show (-2 : ℝ) * (H u v * ρ v u).im = -(2 * (H u v * ρ v u).im) by ring, abs_neg]
        rw [hneg]
        exact pauli_two_site_im_bound hρH hρP huv (H u v)

/-- **Main Theorem 3c (Cayley Midpoint Preserves Pauli Bounds)**:
If `0 ≤ ρ ≤ I`, then the Cayley midpoint density matrix `ρ_mid = R⁻¹ * ρ * (R⁻¹)ᴴ`
(with `R = 1 + iτH`) is also Pauli-bounded (`0 ≤ ρ_mid ≤ I`). -/
theorem isPauliBounded_cayleyMidpoint {H ρ : Matrix V V ℂ} (hH : H.IsHermitian)
    (hρP : IsPauliBounded ρ) (τ : ℝ) :
    let Rinv : Matrix V V ℂ := (1 + (Complex.I * (τ : ℂ)) • H)⁻¹
    IsPauliBounded (Rinv * ρ * Rinvᴴ) := by
  intro Rinv x
  let y : V → ℂ := Rinvᴴ.mulVec x
  have hquad : star x ⬝ᵥ (Rinv * ρ * Rinvᴴ).mulVec x = star y ⬝ᵥ ρ.mulVec y := by
    have hmul : (Rinv * ρ * Rinvᴴ).mulVec x = Rinv.mulVec (ρ.mulVec y) := by
      simp only [y, Matrix.mul_assoc, Matrix.mulVec_mulVec]
    rw [hmul]
    set z : V → ℂ := ρ.mulVec y
    simp only [y, dotProduct, mulVec, Pi.star_apply, conjTranspose_apply, star_sum, star_mul',
      Finset.sum_mul, Finset.mul_sum, star_star]
    rw [Finset.sum_comm]
    refine Finset.sum_congr rfl fun i _ => Finset.sum_congr rfl fun j _ => ?_
    ring
  rw [hquad]
  have hy_pauli := hρP y
  have hRinvH : Rinvᴴ = (1 - (Complex.I * (τ : ℂ)) • H)⁻¹ :=
    conjTranspose_inv_one_add_I_tau hH τ
  have hcontr : (star y ⬝ᵥ y).re ≤ (star x ⬝ᵥ x).re := by
    change (star (Rinvᴴ.mulVec x) ⬝ᵥ Rinvᴴ.mulVec x).re ≤ (star x ⬝ᵥ x).re
    rw [hRinvH]
    exact resolvent_sub_contractive hH τ x
  exact ⟨hy_pauli.1, le_trans hy_pauli.2 hcontr⟩

/-- **Main Theorem 3d (Sharpness Witness on `Fin 2`)**:
The Pauli min-cut flux ceiling is attained with exact equality `1 = ‖H 0 1‖` on a 2-site hop. -/
theorem pauli_min_cut_flux_bound_sharp :
    let H : Matrix (Fin 2) (Fin 2) ℂ := !![0, 1; 1, 0]
    let ρ : Matrix (Fin 2) (Fin 2) ℂ := !![(1 / 2 : ℂ), Complex.I / 2; -(Complex.I / 2), 1 / 2]
    let C : Finset (Fin 2) := {0}
    H.IsHermitian ∧ ρ.IsHermitian ∧ IsPauliBounded ρ ∧
      |(Matrix.trace (ρ * (Complex.I • (projC C * H - H * projC C)))).re| =
        ∑ u ∈ C, ∑ v ∈ Finset.univ \ C, ‖H u v‖ := by
  intro H ρ C
  have hH_herm : H.IsHermitian := by
    ext i j
    fin_cases i <;> fin_cases j <;> simp [H]
  have hρ_herm : ρ.IsHermitian := by
    ext i j
    fin_cases i <;> fin_cases j <;> simp [ρ] <;> ring
  refine ⟨hH_herm, hρ_herm, ?_, ?_⟩
  · intro x
    have hquad : (star x ⬝ᵥ ρ.mulVec x).re =
        (1 / 2 : ℝ) * (((x 0).re - (x 1).im) ^ 2 + ((x 0).im + (x 1).re) ^ 2) := by
      simp [dotProduct, mulVec, Fin.sum_univ_two, ρ, Complex.add_re, Complex.add_im,
        Complex.mul_re, Complex.mul_im]
      ring
    have hnorm : (star x ⬝ᵥ x).re =
        (x 0).re ^ 2 + (x 0).im ^ 2 + (x 1).re ^ 2 + (x 1).im ^ 2 := by
      simp only [dotProduct, Fin.sum_univ_two, Pi.star_apply, Complex.add_re, Complex.mul_re,
        Complex.star_def, Complex.conj_re, Complex.conj_im]
      ring
    rw [hquad, hnorm]
    constructor
    · positivity
    · have hgap : 0 ≤ (1 / 2 : ℝ) * (((x 0).re + (x 1).im) ^ 2 + ((x 0).im - (x 1).re) ^ 2) := by
        positivity
      linarith
  · have hsdiff : (Finset.univ : Finset (Fin 2)) \ C = {1} := by decide
    have htr : (Matrix.trace (ρ * (Complex.I • (projC C * H - H * projC C)))).re = 1 := by
      rw [trace_cut_flux_re_eq hρ_herm hH_herm C, hsdiff]
      simp [C, H, ρ]
    have hcap : ∑ u ∈ C, ∑ v ∈ Finset.univ \ C, ‖H u v‖ = 1 := by
      rw [hsdiff]
      simp [C, H]
    rw [htr, hcap]
    norm_num

end CutFlux

end IncommensurateCut.Conjecture2
