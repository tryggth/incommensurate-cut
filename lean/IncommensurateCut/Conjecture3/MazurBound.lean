import IncommensurateCut.Conjecture3.SpectralBridge
import Mathlib.Analysis.SpecificLimits.Basic
import Mathlib.Algebra.Order.BigOperators.Group.Finset
import Mathlib.Tactic

/-!
# Non-Degenerate Cesàro Ergodic Theorem & Commuting-Charge Mazur Lower Bound (Conjecture 3, Theorem 2)

1. **Geometric Phase Cancellation (`norm_geom_sum_le`, `tendsto_cesaro_geom_zero`)**:
   For any unit-modulus complex phase `w : ℂ` with `‖w‖ = 1` and `w ≠ 1`,
   `‖∑ k ∈ Finset.range T, w ^ k‖ ≤ 2 / ‖1 - w‖` for all `T : ℕ`, so the Cesàro average
   `((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, w ^ k` converges to `0` as `T → ∞`.
2. **Main Theorem 2a (`tendsto_cesaro_diagonal_eth`)**:
   If `U = V * diagonal z * Vᴴ` is unitary with a non-degenerate spectrum (`Function.Injective z`),
   then the infinite-time Cesàro average of `Tr(Oᴴ U^k O (Uᴴ)^k)` converges identically to the
   diagonal ETH sum `∑ a, ‖eigMat V O a a‖²`.
3. **Main Theorem 2b (`eigMat_offdiag_eq_zero_of_comm`, `mazur_commuting_charge_lower_bound`)**:
   If `Q` commutes with a non-degenerate unitary `U` (`U * Q = Q * U`), then `eigMat V Q` is
   strictly diagonal and satisfies the finite-`N` Mazur Cauchy–Schwarz inequality
   `‖Tr(Qᴴ O)‖² ≤ (∑ a, ‖eigMat V Q a a‖²) * (∑ a, ‖eigMat V O a a‖²)`.
-/

namespace IncommensurateCut.Conjecture3

open Matrix Filter

section GeometricCesaro

/-- Elementary finite geometric sum identity `(1 - w) * ∑_{k < T} w^k = 1 - w^T`. -/
lemma one_sub_mul_geom_sum (w : ℂ) (T : ℕ) :
    (1 - w) * ∑ k ∈ Finset.range T, w ^ k = 1 - w ^ T := by
  induction T with
  | zero => simp
  | succ m ih =>
    rw [Finset.sum_range_succ, mul_add, ih, pow_succ]
    ring

/-- **Geometric Phase Cancellation Bound**:
For `‖w‖ = 1` and `w ≠ 1`, `‖∑_{k < T} w^k‖ ≤ 2 / ‖1 - w‖` uniformly in `T : ℕ`. -/
theorem norm_geom_sum_le {w : ℂ} (hw : ‖w‖ = 1) (hne : w ≠ 1) (T : ℕ) :
    ‖∑ k ∈ Finset.range T, w ^ k‖ ≤ 2 / ‖1 - w‖ := by
  have h1w_ne : (1 : ℂ) - w ≠ 0 := sub_ne_zero.mpr hne.symm
  have h1w_pos : 0 < ‖(1 : ℂ) - w‖ := norm_pos_iff.mpr h1w_ne
  rw [le_div_iff₀ h1w_pos, mul_comm]
  calc ‖(1 : ℂ) - w‖ * ‖∑ k ∈ Finset.range T, w ^ k‖
      = ‖(1 - w) * ∑ k ∈ Finset.range T, w ^ k‖ := (norm_mul _ _).symm
    _ = ‖(1 : ℂ) - w ^ T‖ := by rw [one_sub_mul_geom_sum]
    _ ≤ ‖(1 : ℂ)‖ + ‖w ^ T‖ := norm_sub_le _ _
    _ = 1 + ‖w‖ ^ T := by rw [norm_one, norm_pow]
    _ = 2 := by rw [hw, one_pow]; norm_num

/-- **Cesàro Vanishing of Oscillating Off-Diagonal Phases**:
For `‖w‖ = 1` and `w ≠ 1`, `(1 / T) ∑_{k < T} w^k → 0` as `T → ∞`. -/
theorem tendsto_cesaro_geom_zero {w : ℂ} (hw : ‖w‖ = 1) (hne : w ≠ 1) :
    Tendsto (fun T : ℕ => ((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, w ^ k) atTop (nhds 0) := by
  rw [tendsto_zero_iff_norm_tendsto_zero]
  have hupper : Tendsto (fun T : ℕ => ((T : ℝ))⁻¹ * (2 / ‖(1 : ℂ) - w‖)) atTop (nhds 0) := by
    have hinv : Tendsto (fun T : ℕ => ((T : ℝ))⁻¹) atTop (nhds 0) :=
      tendsto_inv_atTop_zero.comp tendsto_natCast_atTop_atTop
    simpa [zero_mul] using hinv.mul_const (2 / ‖(1 : ℂ) - w‖)
  refine squeeze_zero (fun T => norm_nonneg _) (fun T => ?_) hupper
  rw [norm_mul, norm_inv, Complex.norm_natCast]
  exact mul_le_mul_of_nonneg_left (norm_geom_sum_le hw hne T) (inv_nonneg.mpr (Nat.cast_nonneg T))

end GeometricCesaro

section MazurAndErgodic

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- Unit-modulus helper: `star w * w = 1` implies `‖w‖ = 1`. -/
lemma norm_eq_one_of_star_mul_self {w : ℂ} (hw : star w * w = 1) : ‖w‖ = 1 := by
  have hsq : ‖w‖ ^ 2 = 1 := by
    have h1 := congrArg Complex.re hw
    rw [star_mul_self_eq_norm_sq, Complex.ofReal_re, Complex.one_re] at h1
    exact h1
  nlinarith [norm_nonneg w]

omit [Fintype n] [DecidableEq n] in
/-- Distinct unit-modulus eigenvalues `z b ≠ z a` satisfy `‖z a * star (z b)‖ = 1` and
`z a * star (z b) ≠ 1`. -/
lemma unit_phase_ratio_ne_one_of_ne {z : n → ℂ} (hz : ∀ a, star (z a) * z a = 1)
    {a b : n} (hne : z b ≠ z a) :
    ‖z a * star (z b)‖ = 1 ∧ z a * star (z b) ≠ 1 := by
  have hna : ‖z a‖ = 1 := norm_eq_one_of_star_mul_self (hz a)
  have hnb : ‖z b‖ = 1 := norm_eq_one_of_star_mul_self (hz b)
  refine ⟨?_, ?_⟩
  · rw [norm_mul, norm_star, hna, hnb, mul_one]
  · intro heq
    have hzb : z a = z b := by
      calc z a = z a * 1 := (mul_one _).symm
        _ = z a * (star (z b) * z b) := by rw [hz b]
        _ = (z a * star (z b)) * z b := by rw [mul_assoc]
        _ = 1 * z b := by rw [heq]
        _ = z b := one_mul _
    exact hne hzb.symm

omit [Fintype n] [DecidableEq n] in
/-- Distinct unit-modulus eigenvalues `z a ≠ z b` satisfy `‖z a * star (z b)‖ = 1` and
`z a * star (z b) ≠ 1`. -/
lemma unit_phase_ratio_ne_one {z : n → ℂ} (hz : ∀ a, star (z a) * z a = 1)
    (hinj : Function.Injective z) {a b : n} (hab : a ≠ b) :
    ‖z a * star (z b)‖ = 1 ∧ z a * star (z b) ≠ 1 :=
  unit_phase_ratio_ne_one_of_ne hz (fun h => hab (hinj h.symm))

/-- **Main Theorem 2a' (Unconditional Degenerate-Spectrum Cesàro ETH Limit)**:
For ANY unitary `U = V * diagonal z * Vᴴ` (with arbitrary spectral degeneracies, WITHOUT
assuming `Function.Injective z`), the infinite-time Cesàro average of `Tr(Oᴴ U^k O (Uᴴ)^k)`
converges identically to the degenerate-block sum
`∑ a, ∑ b ∈ univ.filter (fun b => z b = z a), ‖eigMat V O a b‖²`. -/
theorem tendsto_cesaro_degenerate_eth {U V : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hz : ∀ a, star (z a) * z a = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ) (O : Matrix n n ℂ) :
    Tendsto
      (fun T : ℕ => ((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T,
        Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k))
      atTop
      (nhds (∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => z b = z a),
        ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ))) := by
  let degSum : ℂ :=
    ∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => z b = z a), ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ)
  have hterm : ∀ k : ℕ,
      Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
        degSum +
          ∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => ¬ z b = z a),
            ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) * (z a * star (z b)) ^ k := by
    intro k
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
    rw [← Finset.sum_filter_add_sum_filter_not Finset.univ (fun b => z b = z a)]
    congr 1
    · refine Finset.sum_congr rfl fun b hb => ?_
      have hba : z b = z a := (Finset.mem_filter.mp hb).2
      have hphase : d1 a * d2 b = 1 := by
        simp only [d1, d2, ← mul_pow, hba]
        have hza : z a * star (z a) = 1 := by rw [mul_comm]; exact hz a
        rw [hza, one_pow]
      rw [hphase, mul_one]
    · refine Finset.sum_congr rfl fun b _ => ?_
      simp only [d1, d2, ← mul_pow]
  have hrewrite : ∀ T : ℕ,
      ((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
        (((T : ℂ))⁻¹ * (T : ℂ) * degSum) +
          ∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => ¬ z b = z a),
            ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) *
              (((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, (z a * star (z b)) ^ k) := by
    intro T
    have hsum :
        ∑ k ∈ Finset.range T, Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
          (T : ℂ) * degSum +
            ∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => ¬ z b = z a),
              ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) * ∑ k ∈ Finset.range T, (z a * star (z b)) ^ k := by
      have h1 :
          ∑ k ∈ Finset.range T, Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
            ∑ k ∈ Finset.range T, (degSum +
              ∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => ¬ z b = z a),
                ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) * (z a * star (z b)) ^ k) :=
        Finset.sum_congr rfl fun k _ => hterm k
      rw [h1, Finset.sum_add_distrib]
      congr 1
      · simp [Finset.sum_const, nsmul_eq_mul]
      · rw [Finset.sum_comm]
        refine Finset.sum_congr rfl fun a _ => ?_
        rw [Finset.sum_comm]
        refine Finset.sum_congr rfl fun b _ => ?_
        rw [← Finset.mul_sum]
    rw [hsum, mul_add]
    congr 1
    · ring
    · rw [Finset.mul_sum]
      refine Finset.sum_congr rfl fun a _ => ?_
      rw [Finset.mul_sum]
      refine Finset.sum_congr rfl fun b _ => ?_
      ring
  have hdeg_lim : Tendsto (fun T : ℕ => ((T : ℂ))⁻¹ * (T : ℂ) * degSum) atTop (nhds degSum) := by
    refine tendsto_const_nhds.congr' ?_
    filter_upwards [eventually_ge_atTop 1] with T hT
    have hT0 : (T : ℂ) ≠ 0 := Nat.cast_ne_zero.mpr (by omega)
    rw [inv_mul_cancel₀ hT0, one_mul]
  have hoff_lim :
      Tendsto
        (fun T : ℕ => ∑ a : n, ∑ b ∈ Finset.univ.filter (fun b => ¬ z b = z a),
          ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) *
            (((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, (z a * star (z b)) ^ k))
        atTop (nhds 0) := by
    have h0 : (0 : ℂ) =
        ∑ _a : n, ∑ _b ∈ Finset.univ.filter (fun b => ¬ z b = z _a), (0 : ℂ) := by simp
    rw [h0]
    refine tendsto_finsetSum Finset.univ fun a _ => ?_
    refine tendsto_finsetSum (Finset.univ.filter (fun b => ¬ z b = z a)) fun b hb => ?_
    have hne : z b ≠ z a := (Finset.mem_filter.mp hb).2
    obtain ⟨hnorm, hne1⟩ := unit_phase_ratio_ne_one_of_ne hz hne
    have hmul := (tendsto_cesaro_geom_zero hnorm hne1).const_mul ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ)
    rw [mul_zero] at hmul
    exact hmul
  have htot := hdeg_lim.add hoff_lim
  rw [add_zero] at htot
  exact htot.congr (fun T => (hrewrite T).symm)

/-- **Main Theorem 2a (Exact Non-Degenerate Cesàro Diagonal ETH Limit)**:
Under unitary diagonalization `U = V * diagonal z * Vᴴ` with non-degenerate spectrum
(`Function.Injective z`), the infinite-time Cesàro average of `Tr(Oᴴ U^k O (Uᴴ)^k)`
converges to the exact diagonal ETH sum `∑ a, ‖eigMat V O a a‖²`. -/
theorem tendsto_cesaro_diagonal_eth {U V : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hz : ∀ a, star (z a) * z a = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ)
    (hinj : Function.Injective z) (O : Matrix n n ℂ) :
    Tendsto
      (fun T : ℕ => ((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T,
        Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k))
      atTop
      (nhds (∑ a : n, ((‖eigMat V O a a‖ ^ 2 : ℝ) : ℂ))) := by
  let diagSum : ℂ := ∑ a : n, ((‖eigMat V O a a‖ ^ 2 : ℝ) : ℂ)
  have hrewrite : ∀ T : ℕ,
      ((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
        (((T : ℂ))⁻¹ * (T : ℂ) * diagSum) +
          ∑ a : n, ∑ b ∈ Finset.univ.erase a,
            ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) *
              (((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, (z a * star (z b)) ^ k) := by
    intro T
    have hsum :
        ∑ k ∈ Finset.range T, Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
          (T : ℂ) * diagSum +
            ∑ a : n, ∑ b ∈ Finset.univ.erase a,
              ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) * ∑ k ∈ Finset.range T, (z a * star (z b)) ^ k := by
      have h1 :
          ∑ k ∈ Finset.range T, Matrix.trace (Oᴴ * U ^ k * O * (Uᴴ) ^ k) =
            ∑ k ∈ Finset.range T, (diagSum +
              ∑ a : n, ∑ b ∈ Finset.univ.erase a,
                ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) * (z a * star (z b)) ^ k) := by
        refine Finset.sum_congr rfl fun k _ => ?_
        exact spectral_dynamical_bridge hV_left hV_right hz hU O k
      rw [h1, Finset.sum_add_distrib]
      congr 1
      · simp [Finset.sum_const, nsmul_eq_mul]
      · rw [Finset.sum_comm]
        refine Finset.sum_congr rfl fun a _ => ?_
        rw [Finset.sum_comm]
        refine Finset.sum_congr rfl fun b _ => ?_
        rw [← Finset.mul_sum]
    rw [hsum, mul_add]
    congr 1
    · ring
    · rw [Finset.mul_sum]
      refine Finset.sum_congr rfl fun a _ => ?_
      rw [Finset.mul_sum]
      refine Finset.sum_congr rfl fun b _ => ?_
      ring
  have hdiag_lim : Tendsto (fun T : ℕ => ((T : ℂ))⁻¹ * (T : ℂ) * diagSum) atTop (nhds diagSum) := by
    refine tendsto_const_nhds.congr' ?_
    filter_upwards [eventually_ge_atTop 1] with T hT
    have hT0 : (T : ℂ) ≠ 0 := Nat.cast_ne_zero.mpr (by omega)
    rw [inv_mul_cancel₀ hT0, one_mul]
  have hoff_lim :
      Tendsto
        (fun T : ℕ => ∑ a : n, ∑ b ∈ Finset.univ.erase a,
          ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ) *
            (((T : ℂ))⁻¹ * ∑ k ∈ Finset.range T, (z a * star (z b)) ^ k))
        atTop (nhds 0) := by
    have h0 : (0 : ℂ) = ∑ _a : n, ∑ _b ∈ Finset.univ.erase _a, (0 : ℂ) := by simp
    rw [h0]
    refine tendsto_finsetSum Finset.univ fun a _ => ?_
    refine tendsto_finsetSum (Finset.univ.erase a) fun b hb => ?_
    have hab : a ≠ b := (Finset.ne_of_mem_erase hb).symm
    obtain ⟨hnorm, hne⟩ := unit_phase_ratio_ne_one hz hinj hab
    have hmul := (tendsto_cesaro_geom_zero hnorm hne).const_mul ((‖eigMat V O a b‖ ^ 2 : ℝ) : ℂ)
    rw [mul_zero] at hmul
    exact hmul
  have htot := hdiag_lim.add hoff_lim
  rw [add_zero] at htot
  exact htot.congr (fun T => (hrewrite T).symm)

/-- **Block-Diagonalization of Commuting Charges (Arbitrary Spectrum)**:
Any operator `Q` commuting with a unitary `U = V * diagonal z * Vᴴ` vanishes on all
distinct-eigenvalue matrix elements `z a ≠ z b` (without assuming `Function.Injective z`). -/
theorem eigMat_eq_zero_of_comm_of_ne {U V Q : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ)
    (hcomm : U * Q = Q * U) {a b : n} (hzne : z a ≠ z b) :
    eigMat V Q a b = 0 := by
  have hdiag_comm : Matrix.diagonal z * eigMat V Q = eigMat V Q * Matrix.diagonal z := by
    have hL : Vᴴ * (U * Q) * V = Matrix.diagonal z * eigMat V Q := by
      rw [hU]
      calc Vᴴ * ((V * Matrix.diagonal z * Vᴴ) * Q) * V
          = (Vᴴ * V) * Matrix.diagonal z * (Vᴴ * Q * V) := by simp only [Matrix.mul_assoc]
        _ = Matrix.diagonal z * eigMat V Q := by rw [hV_left, Matrix.one_mul]; rfl
    have hR : Vᴴ * (Q * U) * V = eigMat V Q * Matrix.diagonal z := by
      rw [hU]
      calc Vᴴ * (Q * (V * Matrix.diagonal z * Vᴴ)) * V
          = (Vᴴ * Q * V) * Matrix.diagonal z * (Vᴴ * V) := by simp only [Matrix.mul_assoc]
        _ = eigMat V Q * Matrix.diagonal z := by rw [hV_left, Matrix.mul_one]; rfl
    rw [← hL, ← hR, hcomm]
  have hentry := congrArg (fun M : Matrix n n ℂ => M a b) hdiag_comm
  simp only [Matrix.diagonal_mul, Matrix.mul_diagonal] at hentry
  have hdiff : (z a - z b) * eigMat V Q a b = 0 := by
    calc (z a - z b) * eigMat V Q a b
        = z a * eigMat V Q a b - eigMat V Q a b * z b := by ring
      _ = 0 := sub_eq_zero.mpr hentry
  have hsub_ne : z a - z b ≠ 0 := sub_ne_zero.mpr hzne
  exact (mul_eq_zero.mp hdiff).resolve_left hsub_ne

/-- **Diagonalization of Commuting Charges**:
Any operator `Q` commuting with a non-degenerate unitary `U = V * diagonal z * Vᴴ`
is strictly diagonal in the eigenbasis `V`. -/
theorem eigMat_offdiag_eq_zero_of_comm {U V Q : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (_hV_right : V * Vᴴ = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ)
    (hinj : Function.Injective z)
    (hcomm : U * Q = Q * U) {a b : n} (hab : a ≠ b) :
    eigMat V Q a b = 0 :=
  eigMat_eq_zero_of_comm_of_ne hV_left hU hcomm (fun h => hab (hinj h))

/-- **Main Theorem 2b' (Unconditional Degenerate Commuting-Charge Mazur Lower Bound)**:
For ANY conserved charge `Q` commuting with a unitary `U = V * diagonal z * Vᴴ`
(with arbitrary spectral degeneracies, WITHOUT assuming `Function.Injective z`),
`‖Tr(Qᴴ O)‖² ≤ (Tr(Qᴴ Q)).re * ∑_{z p.1 = z p.2} ‖eigMat V O p.1 p.2‖²`. -/
theorem mazur_commuting_charge_degenerate_lower_bound {U V Q O : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ)
    (hcomm : U * Q = Q * U) :
    ‖Matrix.trace (Qᴴ * O)‖ ^ 2 ≤
      (Matrix.trace (Qᴴ * Q)).re *
        (∑ p ∈ (Finset.univ : Finset (n × n)).filter (fun p => z p.1 = z p.2),
          ‖eigMat V O p.1 p.2‖ ^ 2) := by
  let S : Finset (n × n) := (Finset.univ : Finset (n × n)).filter (fun p => z p.1 = z p.2)
  have htrace_eig : ∀ A B : Matrix n n ℂ,
      Matrix.trace (Aᴴ * B) = Matrix.trace ((eigMat V A)ᴴ * eigMat V B) := by
    intro A B
    rw [eigMat_conjTranspose]
    calc Matrix.trace (Aᴴ * B)
        = Matrix.trace (Aᴴ * (V * Vᴴ) * B * (V * Vᴴ)) := by
            rw [hV_right, Matrix.mul_one, Matrix.mul_one]
      _ = Matrix.trace ((Aᴴ * V * Vᴴ * B * V) * Vᴴ) := by simp only [Matrix.mul_assoc]
      _ = Matrix.trace (Vᴴ * (Aᴴ * V * Vᴴ * B * V)) := Matrix.trace_mul_comm _ _
      _ = Matrix.trace (eigMat V Aᴴ * eigMat V B) := by
            congr 1
            simp only [eigMat, Matrix.mul_assoc]
  have htrace_prod : ∀ A B : Matrix n n ℂ,
      Matrix.trace (Aᴴ * B) = ∑ p : n × n, star (eigMat V A p.1 p.2) * eigMat V B p.1 p.2 := by
    intro A B
    rw [htrace_eig A B]
    simp only [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.conjTranspose_apply]
    rw [Finset.sum_comm, ← Fintype.sum_prod_type']
  have htrace_S :
      Matrix.trace (Qᴴ * O) = ∑ p ∈ S, star (eigMat V Q p.1 p.2) * eigMat V O p.1 p.2 := by
    rw [htrace_prod Q O]
    have hsplit :=
      (Finset.sum_filter_add_sum_filter_not (Finset.univ : Finset (n × n))
        (fun p : n × n => z p.1 = z p.2)
        (fun p : n × n => star (eigMat V Q p.1 p.2) * eigMat V O p.1 p.2)).symm
    rw [hsplit]
    have hoff_zero :
        ∑ p ∈ (Finset.univ : Finset (n × n)).filter (fun p => ¬ z p.1 = z p.2),
          star (eigMat V Q p.1 p.2) * eigMat V O p.1 p.2 = 0 := by
      refine Finset.sum_eq_zero fun p hp => ?_
      have hne : z p.1 ≠ z p.2 := (Finset.mem_filter.mp hp).2
      have hq0 := eigMat_eq_zero_of_comm_of_ne hV_left hU hcomm hne
      rw [hq0, star_zero, zero_mul]
    rw [hoff_zero, add_zero]
  have hQ_norm :
      (∑ p ∈ S, ‖eigMat V Q p.1 p.2‖ ^ 2) ≤ (Matrix.trace (Qᴴ * Q)).re := by
    have hfull : (Matrix.trace (Qᴴ * Q)).re = ∑ p : n × n, ‖eigMat V Q p.1 p.2‖ ^ 2 := by
      rw [htrace_prod Q Q]
      simp only [star_mul_self_eq_norm_sq, Complex.re_sum, Complex.ofReal_re]
    rw [hfull]
    exact Finset.sum_le_univ_sum_of_nonneg fun p => sq_nonneg _
  have hnorm_le :
      ‖Matrix.trace (Qᴴ * O)‖ ≤ ∑ p ∈ S, ‖eigMat V Q p.1 p.2‖ * ‖eigMat V O p.1 p.2‖ := by
    rw [htrace_S]
    calc ‖∑ p ∈ S, star (eigMat V Q p.1 p.2) * eigMat V O p.1 p.2‖
        ≤ ∑ p ∈ S, ‖star (eigMat V Q p.1 p.2) * eigMat V O p.1 p.2‖ := norm_sum_le _ _
      _ = ∑ p ∈ S, ‖eigMat V Q p.1 p.2‖ * ‖eigMat V O p.1 p.2‖ := by
            refine Finset.sum_congr rfl fun p _ => ?_
            rw [norm_mul, norm_star]
  have hO_nonneg : 0 ≤ ∑ p ∈ S, ‖eigMat V O p.1 p.2‖ ^ 2 :=
    Finset.sum_nonneg fun p _ => sq_nonneg _
  calc ‖Matrix.trace (Qᴴ * O)‖ ^ 2
      ≤ (∑ p ∈ S, ‖eigMat V Q p.1 p.2‖ * ‖eigMat V O p.1 p.2‖) ^ 2 :=
          pow_le_pow_left₀ (norm_nonneg _) hnorm_le 2
    _ ≤ (∑ p ∈ S, ‖eigMat V Q p.1 p.2‖ ^ 2) * (∑ p ∈ S, ‖eigMat V O p.1 p.2‖ ^ 2) :=
          Finset.sum_mul_sq_le_sq_mul_sq S
            (fun p => ‖eigMat V Q p.1 p.2‖) (fun p => ‖eigMat V O p.1 p.2‖)
    _ ≤ (Matrix.trace (Qᴴ * Q)).re * (∑ p ∈ S, ‖eigMat V O p.1 p.2‖ ^ 2) :=
          mul_le_mul_of_nonneg_right hQ_norm hO_nonneg

/-- **Main Theorem 2b (Commuting-Charge Mazur Lower Bound)**:
For any conserved charge `Q` commuting with a non-degenerate unitary `U = V * diagonal z * Vᴴ`,
`‖Tr(Qᴴ O)‖² ≤ (∑ a, ‖eigMat V Q a a‖²) * (∑ a, ‖eigMat V O a a‖²)`. -/
theorem mazur_commuting_charge_lower_bound {U V Q O : Matrix n n ℂ} {z : n → ℂ}
    (hV_left : Vᴴ * V = 1) (hV_right : V * Vᴴ = 1)
    (hU : U = V * Matrix.diagonal z * Vᴴ)
    (hinj : Function.Injective z)
    (hcomm : U * Q = Q * U) :
    ‖Matrix.trace (Qᴴ * O)‖ ^ 2 ≤
      (∑ a : n, ‖eigMat V Q a a‖ ^ 2) * (∑ a : n, ‖eigMat V O a a‖ ^ 2) := by
  have htrace_eig : Matrix.trace (Qᴴ * O) = Matrix.trace ((eigMat V Q)ᴴ * eigMat V O) := by
    rw [eigMat_conjTranspose]
    calc Matrix.trace (Qᴴ * O)
        = Matrix.trace (Qᴴ * (V * Vᴴ) * O * (V * Vᴴ)) := by
            rw [hV_right, Matrix.mul_one, Matrix.mul_one]
      _ = Matrix.trace ((Qᴴ * V * Vᴴ * O * V) * Vᴴ) := by simp only [Matrix.mul_assoc]
      _ = Matrix.trace (Vᴴ * (Qᴴ * V * Vᴴ * O * V)) := Matrix.trace_mul_comm _ _
      _ = Matrix.trace (eigMat V Qᴴ * eigMat V O) := by
            congr 1
            simp only [eigMat, Matrix.mul_assoc]
  have htrace_diag :
      Matrix.trace (Qᴴ * O) = ∑ a : n, star (eigMat V Q a a) * eigMat V O a a := by
    rw [htrace_eig]
    simp only [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.conjTranspose_apply]
    refine Finset.sum_congr rfl fun a _ => ?_
    refine Finset.sum_eq_single a (fun b _ hba => ?_) (fun h => absurd (Finset.mem_univ a) h)
    have hzero := eigMat_offdiag_eq_zero_of_comm hV_left hV_right hU hinj hcomm hba
    rw [hzero, star_zero, zero_mul]
  have hnorm_le :
      ‖Matrix.trace (Qᴴ * O)‖ ≤ ∑ a : n, ‖eigMat V Q a a‖ * ‖eigMat V O a a‖ := by
    rw [htrace_diag]
    calc ‖∑ a : n, star (eigMat V Q a a) * eigMat V O a a‖
        ≤ ∑ a : n, ‖star (eigMat V Q a a) * eigMat V O a a‖ := norm_sum_le _ _
      _ = ∑ a : n, ‖eigMat V Q a a‖ * ‖eigMat V O a a‖ := by
            refine Finset.sum_congr rfl fun a _ => ?_
            rw [norm_mul, norm_star]
  calc ‖Matrix.trace (Qᴴ * O)‖ ^ 2
      ≤ (∑ a : n, ‖eigMat V Q a a‖ * ‖eigMat V O a a‖) ^ 2 :=
          pow_le_pow_left₀ (norm_nonneg _) hnorm_le 2
    _ ≤ (∑ a : n, ‖eigMat V Q a a‖ ^ 2) * (∑ a : n, ‖eigMat V O a a‖ ^ 2) :=
          Finset.sum_mul_sq_le_sq_mul_sq Finset.univ
            (fun a => ‖eigMat V Q a a‖) (fun a => ‖eigMat V O a a‖)

end MazurAndErgodic

end IncommensurateCut.Conjecture3
