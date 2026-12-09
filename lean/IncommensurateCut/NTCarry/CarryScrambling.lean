import IncommensurateCut.SchurScarBound
import IncommensurateCut.Conjecture4.CechCurvature
import Mathlib.Data.Nat.Log
import Mathlib.Data.ZMod.Basic
import Mathlib.Data.Fin.Tuple.Basic
import Mathlib.Data.Fintype.Pi
import Mathlib.Algebra.BigOperators.Fin
import Mathlib.Data.Nat.GCD.Basic

/-!
# Arithmetic Carry-Scrambling vs. Multiplicative Gauge Triviality (NT Conjectures 1 & 2)

Formalizes the exact combinatorial and algebraic obstructions underlying Conjectures 1 and 2:

1. **Exact `ℕ` Multiplicative Cut-Boundary Bijection (`card_multBoundary_eq_card_dropMax`)**:
   On an `(r + 1)`-prime smooth integer cutoff `[0, B]^(r+1)` with `p_j ≤ p_max := p (Fin.last r)`,
   the multiplicative cut boundary `{v | prodVal p v ≤ X ∧ ∃ j, X < prodVal p v * p j}`
   is in exact cardinality bijection with the `r`-prime interior simplex
   `{u : Fin r → ℕ | prodVal_init p u ≤ X}` obtained by dropping `p_max`.

2. **Theorem A — Purely Multiplicative Abelian Gauge Reduction**:
   Without additive/order carry scrambling (`H_ord = 0`), any diagonal `±i` multiplicative Cayley
   operator `H_mult` on any cut `V = R ⊕ E` is unitarily equivalent via the diagonal valuation
   unitary `D = diag((-i)^{∑ v_j})` to a real symmetric (`+1`/`0`) operator. Hence both `Σ_dR(E₀)`
   and `H_eff(E₀)` become strictly real symmetric with zero Čech–Wilson flux (`cechFlux = 0`).

3. **Theorem B — Dirichlet Gauge Triviality & Euler Loop Holonomy**:
   Any completely multiplicative phase character `χ : ℕ → ℂ` on multiplicative edges is stripped
   identically by `D_χ = diag(star (χ x))`, leaving purely multiplicative spectra unchanged, while
   a closed additive-multiplicative Euler cycle `1 --(×p)--> p --> p-1 --> ... --> 1` preserves
   gauge-invariant loop holonomy `w_p * χ p`.

4. **Theorem C — Partial Carry Non-Scrambling, Torus Odometer Commutativity & Interleaving**:
   - `partialCarry_axisGauge_strips_phase`: if `S_succ` preserves prime exponent `v_{j₀}`, then
     `D_{j₀} = diag((-i)^{v_{j₀}})` commutes with `S_succ` and all shifts `j ≠ j₀` while
     stripping `±i` off axis `j₀`.
   - `odometer_topShift_comm` / `odometerMat_topShiftMat_comm`: on `(ZMod (L ^ (r + 1)))`,
     positional odometer stepping `x ↦ x + 1` commutes identically with top-axis shift
     `x ↦ x + L ^ r`.
   - `orderSucc_interleaving_criterion`: adjacent multiples `p * x_k`, `p * x_{k+1}` remain
     order-adjacent iff no smooth integer strictly interleaves `(p * x_k, p * x_{k+1})`.

5. **Theorem D — Interleaving Ratio, Unique Parallel Edge `(1, 2)` & `{1, 2, 3, 4}` Witness**:
   - `exists_two_three_smooth_between`: for `x ≥ 2` and `p ≥ 2`, there is always a `{2, 3}`-smooth
     integer strictly between `x` and `p * x`, so `(1, 2)` is the unique parallel edge (`x = 1, p = 2`).
   - `s2_witness_1234_*`: on `{1, 2, 3, 4}` under `S = {2, 3}`, `H` is Hermitian with `Tr(H³) = 6`
     (obstructing chiral particle-hole symmetry) and triangle holonomy `H₁₂ H₂₃ H₃₁ = -i`.
-/

namespace IncommensurateCut.NTCarry

open Matrix

/-! ### Section 1: Exact `ℕ` Multiplicative Cut-Boundary Bijection -/

section MultBoundaryBijection

/-- Prime-power product `∏_{j=0}^{r} p_j^{v_j}`. -/
def prodVal {r : ℕ} (p : Fin (r + 1) → ℕ) (v : Fin (r + 1) → ℕ) : ℕ :=
  ∏ j : Fin (r + 1), p j ^ v j

/-- Sub-product dropping the largest prime `p (Fin.last r)`: `∏_{j=0}^{r-1} p_j^{u_j}`. -/
def prodVal_init {r : ℕ} (p : Fin (r + 1) → ℕ) (u : Fin r → ℕ) : ℕ :=
  ∏ j : Fin r, p j.castSucc ^ u j

/-- Multiplicative cut boundary `{v ∈ [0, B]^(r+1) | prodVal p v ≤ X ∧ ∃ j, X < prodVal p v * p_j}`. -/
def multBoundary {r : ℕ} (p : Fin (r + 1) → ℕ) (X B : ℕ) : Finset (Fin (r + 1) → ℕ) :=
  (Fintype.piFinset (fun _ : Fin (r + 1) => Finset.Iic B)).filter
    (fun v => prodVal p v ≤ X ∧ ∃ j : Fin (r + 1), X < prodVal p v * p j)

/-- Dropped-prime interior simplex `{u ∈ [0, B]^r | prodVal_init p u ≤ X}`. -/
def dropMaxSimplex {r : ℕ} (p : Fin (r + 1) → ℕ) (X B : ℕ) : Finset (Fin r → ℕ) :=
  (Fintype.piFinset (fun _ : Fin r => Finset.Iic B)).filter
    (fun u => prodVal_init p u ≤ X)

lemma prodVal_eq_mul_last {r : ℕ} (p : Fin (r + 1) → ℕ) (v : Fin (r + 1) → ℕ) :
    prodVal p v = prodVal_init p (Fin.init v) * p (Fin.last r) ^ v (Fin.last r) := by
  rw [prodVal, prodVal_init, Fin.prod_univ_castSucc]
  rfl

lemma prodVal_snoc {r : ℕ} (p : Fin (r + 1) → ℕ) (u : Fin r → ℕ) (k : ℕ) :
    prodVal p (Fin.snoc u k) = prodVal_init p u * p (Fin.last r) ^ k := by
  rw [prodVal_eq_mul_last, Fin.init_snoc, Fin.snoc_last]

lemma prodVal_pos {r : ℕ} (p : Fin (r + 1) → ℕ) (hp : ∀ j, 1 < p j)
    (v : Fin (r + 1) → ℕ) : 0 < prodVal p v := by
  unfold prodVal
  exact Finset.prod_pos fun j _ => Nat.pow_pos (Nat.lt_trans Nat.zero_lt_one (hp j))

lemma prodVal_init_pos {r : ℕ} (p : Fin (r + 1) → ℕ) (hp : ∀ j, 1 < p j)
    (u : Fin r → ℕ) : 0 < prodVal_init p u := by
  unfold prodVal_init
  exact Finset.prod_pos fun j _ => Nat.pow_pos (Nat.lt_trans Nat.zero_lt_one (hp j.castSucc))

lemma exists_mul_gt_iff_last {r : ℕ} (p : Fin (r + 1) → ℕ)
    (hmax : ∀ j, p j ≤ p (Fin.last r)) (val X : ℕ) :
    (∃ j : Fin (r + 1), X < val * p j) ↔ X < val * p (Fin.last r) := by
  constructor
  · rintro ⟨j, hj⟩
    exact lt_of_lt_of_le hj (Nat.mul_le_mul_left val (hmax j))
  · intro h
    exact ⟨Fin.last r, h⟩

lemma nat_div_pos_of_pos_of_le {q X : ℕ} (hq : 0 < q) (hqX : q ≤ X) : 0 < X / q := by
  have hmod := Nat.div_add_mod X q
  have hrem := Nat.mod_lt X hq
  nlinarith

lemma log_div_eq_of_mul_pow_bounds {b q k X : ℕ} (hq : 0 < q)
    (hlo : q * b ^ k ≤ X) (hhi : X < q * b ^ (k + 1)) :
    Nat.log b (X / q) = k := by
  have h1 : b ^ k ≤ X / q := by
    have hmod := Nat.div_add_mod X q
    have hrem := Nat.mod_lt X hq
    by_contra hlt
    have hgt : X / q + 1 ≤ b ^ k := by omega
    have hm : q * (X / q + 1) ≤ q * b ^ k := Nat.mul_le_mul_left q hgt
    nlinarith
  have h2 : X / q < b ^ (k + 1) := by
    have hle : q * (X / q) ≤ X := Nat.mul_div_le X q
    nlinarith
  exact Nat.log_eq_of_pow_le_of_lt_pow h1 h2

lemma mul_pow_log_div_le {b q X : ℕ} (hq : 0 < q) (hqX : q ≤ X) :
    q * b ^ Nat.log b (X / q) ≤ X := by
  have hdiv_pos : X / q ≠ 0 := Nat.ne_of_gt (nat_div_pos_of_pos_of_le hq hqX)
  have hpow : b ^ Nat.log b (X / q) ≤ X / q := Nat.pow_log_le_self b hdiv_pos
  exact le_trans (Nat.mul_le_mul_left q hpow) (Nat.mul_div_le X q)

lemma lt_mul_pow_log_div_succ {b q X : ℕ} (hb : 1 < b) (hq : 0 < q) :
    X < q * b ^ (Nat.log b (X / q) + 1) := by
  have hlt : X / q < b ^ (Nat.log b (X / q) + 1) := Nat.lt_pow_succ_log_self hb (X / q)
  have hstep : X / q + 1 ≤ b ^ (Nat.log b (X / q) + 1) := hlt
  have hmod := Nat.div_add_mod X q
  have hrem := Nat.mod_lt X hq
  nlinarith

/-- **Exact Multiplicative Cut-Boundary Bijection**:
For `1 < p j ≤ p (Fin.last r)`, `1 ≤ X`, and box bound `∀ j, X < p j ^ B`, the multiplicative
cut boundary `{v | prodVal p v ≤ X ∧ ∃ j, X < prodVal p v * p j}` has the exact same cardinality
as the `r`-prime interior simplex `{u | prodVal_init p u ≤ X}` obtained by dropping `p (Fin.last r)`. -/
theorem card_multBoundary_eq_card_dropMax {r : ℕ} (p : Fin (r + 1) → ℕ)
    (hp : ∀ j, 1 < p j) (hmax : ∀ j, p j ≤ p (Fin.last r))
    (X B : ℕ) (hX : 1 ≤ X) (hB : ∀ j, X < p j ^ B) :
    (multBoundary p X B).card = (dropMaxSimplex p X B).card := by
  refine Finset.card_bij (fun v _ => Fin.init v) ?_ ?_ ?_
  · intro v hv
    simp only [multBoundary, Finset.mem_filter, Fintype.mem_piFinset, Finset.mem_Iic] at hv
    simp only [dropMaxSimplex, Finset.mem_filter, Fintype.mem_piFinset, Finset.mem_Iic]
    refine ⟨fun i => hv.1 i.castSucc, ?_⟩
    have hprod := prodVal_eq_mul_last p v
    have hpow : 1 ≤ p (Fin.last r) ^ v (Fin.last r) :=
      Nat.one_le_pow _ _ (Nat.zero_lt_of_lt (hp (Fin.last r)))
    have hinit_le : prodVal_init p (Fin.init v) ≤ prodVal p v := by
      rw [hprod]
      exact Nat.le_mul_of_pos_right _ hpow
    exact hinit_le.trans hv.2.1
  · intro v₁ hv₁ v₂ hv₂ hinit
    simp only [multBoundary, Finset.mem_filter] at hv₁ hv₂
    have hlog1 : v₁ (Fin.last r) =
        Nat.log (p (Fin.last r)) (X / prodVal_init p (Fin.init v₁)) := by
      have hq := prodVal_init_pos p hp (Fin.init v₁)
      have hlo : prodVal_init p (Fin.init v₁) * p (Fin.last r) ^ v₁ (Fin.last r) ≤ X := by
        rw [← prodVal_eq_mul_last]; exact hv₁.2.1
      have hgt : X < prodVal p v₁ * p (Fin.last r) :=
        (exists_mul_gt_iff_last p hmax (prodVal p v₁) X).mp hv₁.2.2
      have hhi : X < prodVal_init p (Fin.init v₁) * p (Fin.last r) ^ (v₁ (Fin.last r) + 1) := by
        rw [pow_succ, ← Nat.mul_assoc, ← prodVal_eq_mul_last]
        exact hgt
      exact (log_div_eq_of_mul_pow_bounds hq hlo hhi).symm
    have hlog2 : v₂ (Fin.last r) =
        Nat.log (p (Fin.last r)) (X / prodVal_init p (Fin.init v₂)) := by
      have hq := prodVal_init_pos p hp (Fin.init v₂)
      have hlo : prodVal_init p (Fin.init v₂) * p (Fin.last r) ^ v₂ (Fin.last r) ≤ X := by
        rw [← prodVal_eq_mul_last]; exact hv₂.2.1
      have hgt : X < prodVal p v₂ * p (Fin.last r) :=
        (exists_mul_gt_iff_last p hmax (prodVal p v₂) X).mp hv₂.2.2
      have hhi : X < prodVal_init p (Fin.init v₂) * p (Fin.last r) ^ (v₂ (Fin.last r) + 1) := by
        rw [pow_succ, ← Nat.mul_assoc, ← prodVal_eq_mul_last]
        exact hgt
      exact (log_div_eq_of_mul_pow_bounds hq hlo hhi).symm
    have hlast : v₁ (Fin.last r) = v₂ (Fin.last r) := by
      rw [hlog1, hlog2, hinit]
    calc
      v₁ = Fin.snoc (Fin.init v₁) (v₁ (Fin.last r)) := (Fin.snoc_init_self v₁).symm
      _ = Fin.snoc (Fin.init v₂) (v₂ (Fin.last r)) := by rw [hinit, hlast]
      _ = v₂ := Fin.snoc_init_self v₂
  · intro u hu
    simp only [dropMaxSimplex, Finset.mem_filter, Fintype.mem_piFinset, Finset.mem_Iic] at hu
    let k : ℕ := Nat.log (p (Fin.last r)) (X / prodVal_init p u)
    let v : Fin (r + 1) → ℕ := Fin.snoc u k
    have hb : 1 < p (Fin.last r) := hp (Fin.last r)
    have hq : 0 < prodVal_init p u := prodVal_init_pos p hp u
    have hle : prodVal p v ≤ X := by
      change prodVal p (Fin.snoc u k) ≤ X
      rw [prodVal_snoc]
      exact mul_pow_log_div_le hq hu.2
    have hgt : X < prodVal p v * p (Fin.last r) := by
      change X < prodVal p (Fin.snoc u k) * p (Fin.last r)
      rw [prodVal_snoc, Nat.mul_assoc, ← pow_succ]
      exact lt_mul_pow_log_div_succ hb hq
    have hk_le_B : k ≤ B := by
      have hpow_le_prod : p (Fin.last r) ^ k ≤ prodVal p v := by
        change p (Fin.last r) ^ k ≤ prodVal p (Fin.snoc u k)
        rw [prodVal_snoc]
        exact Nat.le_mul_of_pos_left _ hq
      have hpow_lt : p (Fin.last r) ^ k < p (Fin.last r) ^ B :=
        lt_of_le_of_lt (hpow_le_prod.trans hle) (hB (Fin.last r))
      exact le_of_lt ((Nat.pow_lt_pow_iff_right hb).mp hpow_lt)
    have _ : 1 ≤ X := hX
    refine ⟨v, ?_, by simp [v]⟩
    simp only [multBoundary, Finset.mem_filter, Fintype.mem_piFinset, Finset.mem_Iic]
    refine ⟨?_, hle, ⟨Fin.last r, hgt⟩⟩
    intro j
    refine Fin.lastCases ?_ ?_ j
    · simp only [v, Fin.snoc_last]; exact hk_le_B
    · intro i; simp only [v, Fin.snoc_castSucc]; exact hu.1 i

end MultBoundaryBijection

/-! ### Section 2: Theorem A — Purely Multiplicative Abelian Gauge Reduction -/

section MultGaugeReduction

open Classical

/-- Forward multiplicative step along prime axis `j`: `v = u + e_j`. -/
def isStep {r : ℕ} (u v : Fin r → ℕ) : Prop :=
  ∃ j : Fin r, v = Function.update u j (u j + 1)

lemma sum_eq_succ_of_isStep {r : ℕ} {u v : Fin r → ℕ} (h : isStep u v) :
    (∑ j : Fin r, v j) = (∑ j : Fin r, u j) + 1 := by
  rcases h with ⟨j₀, rfl⟩
  rw [← Finset.add_sum_erase Finset.univ (Function.update u j₀ (u j₀ + 1)) (Finset.mem_univ j₀),
    ← Finset.add_sum_erase Finset.univ u (Finset.mem_univ j₀), Function.update_self]
  have hrest :
      ∑ j ∈ Finset.univ.erase j₀, Function.update u j₀ (u j₀ + 1) j =
        ∑ j ∈ Finset.univ.erase j₀, u j := by
    refine Finset.sum_congr rfl fun j hj => ?_
    exact Function.update_of_ne (Finset.ne_of_mem_erase hj) _ u
  rw [hrest]
  omega

lemma isStep_asymm {r : ℕ} {u v : Fin r → ℕ} (huv : isStep u v) : ¬ isStep v u := by
  intro hvu
  have h1 := sum_eq_succ_of_isStep huv
  have h2 := sum_eq_succ_of_isStep hvu
  omega

/-- Rectangular chiral multiplicative hopping operator `H_mult` between two indexed exponent sets. -/
noncomputable def H_mult_rect {r : ℕ} {V₁ V₂ : Type*}
    (c₁ : V₁ → Fin r → ℕ) (c₂ : V₂ → Fin r → ℕ) : Matrix V₁ V₂ ℂ :=
  Matrix.of fun u v =>
    if isStep (c₁ u) (c₂ v) then Complex.I
    else if isStep (c₂ v) (c₁ u) then -Complex.I
    else 0

/-- Square chiral multiplicative hopping operator `H_mult` on `V` indexed by `c : V → Fin r → ℕ`. -/
noncomputable def H_mult {r : ℕ} {V : Type*} (c : V → Fin r → ℕ) : Matrix V V ℂ :=
  H_mult_rect c c

/-- Diagonal valuation unitary `D = diag(v ↦ (-i)^{∑ v_j})`. -/
noncomputable def multGauge {r : ℕ} {V : Type*} [DecidableEq V]
    (c : V → Fin r → ℕ) : Matrix V V ℂ :=
  Matrix.diagonal fun v => (-Complex.I) ^ (∑ j : Fin r, c v j)

lemma star_neg_I_pow (n : ℕ) : star ((-Complex.I) ^ n) = Complex.I ^ n := by
  induction n with
  | zero => simp
  | succ n ih =>
    rw [pow_succ, pow_succ, star_mul, ih]
    simp [mul_comm]

lemma star_neg_I_pow_mul_self (n : ℕ) :
    star ((-Complex.I) ^ n) * (-Complex.I) ^ n = 1 := by
  rw [star_neg_I_pow, ← mul_pow]
  have hI : Complex.I * (-Complex.I) = (1 : ℂ) := by
    calc Complex.I * (-Complex.I) = -(Complex.I * Complex.I) := by ring
      _ = -(-1) := by rw [Complex.I_mul_I]
      _ = 1 := by ring
  rw [hI, one_pow]

lemma neg_I_pow_mul_star_self (n : ℕ) :
    (-Complex.I) ^ n * star ((-Complex.I) ^ n) = 1 := by
  rw [mul_comm, star_neg_I_pow_mul_self]

lemma star_neg_I_pow_step_fwd (s : ℕ) :
    star ((-Complex.I) ^ s) * Complex.I * (-Complex.I) ^ (s + 1) = 1 := by
  calc
    star ((-Complex.I) ^ s) * Complex.I * (-Complex.I) ^ (s + 1)
        = (star ((-Complex.I) ^ s) * (-Complex.I) ^ s) * (Complex.I * (-Complex.I)) := by
            rw [pow_succ]; ring
    _ = 1 * 1 := by
            rw [star_neg_I_pow_mul_self]
            have hI : Complex.I * (-Complex.I) = (1 : ℂ) := by
              calc Complex.I * (-Complex.I) = -(Complex.I * Complex.I) := by ring
                _ = 1 := by rw [Complex.I_mul_I]; ring
            rw [hI]
    _ = 1 := mul_one 1

lemma star_neg_I_pow_step_rev (s : ℕ) :
    star ((-Complex.I) ^ (s + 1)) * (-Complex.I) * (-Complex.I) ^ s = 1 := by
  calc
    star ((-Complex.I) ^ (s + 1)) * (-Complex.I) * (-Complex.I) ^ s
        = (star ((-Complex.I) ^ (s + 1)) * (-Complex.I) ^ (s + 1)) := by
            rw [pow_succ]; ring
    _ = 1 := star_neg_I_pow_mul_self (s + 1)

/-- `multGauge c` is strictly unitary: `Dᴴ * D = 1` and `D * Dᴴ = 1`. -/
theorem multGauge_unitary {r : ℕ} {V : Type*} [Fintype V] [DecidableEq V]
    (c : V → Fin r → ℕ) :
    (multGauge c)ᴴ * multGauge c = 1 ∧ multGauge c * (multGauge c)ᴴ = 1 := by
  unfold multGauge
  rw [Matrix.diagonal_conjTranspose, Matrix.diagonal_mul_diagonal, Matrix.diagonal_mul_diagonal]
  constructor
  · ext u v
    simp only [Matrix.diagonal_apply, Pi.star_apply, Matrix.one_apply]
    split_ifs with h
    · exact star_neg_I_pow_mul_self _
    · rfl
  · ext u v
    simp only [Matrix.diagonal_apply, Pi.star_apply, Matrix.one_apply]
    split_ifs with h
    · exact neg_I_pow_mul_star_self _
    · rfl

lemma H_mult_rect_conjTranspose {r : ℕ} {V₁ V₂ : Type*}
    (c₁ : V₁ → Fin r → ℕ) (c₂ : V₂ → Fin r → ℕ) :
    (H_mult_rect c₁ c₂)ᴴ = H_mult_rect c₂ c₁ := by
  ext v u
  simp only [Matrix.conjTranspose_apply, H_mult_rect, Matrix.of_apply]
  by_cases huv : isStep (c₁ u) (c₂ v)
  · have hvu : ¬ isStep (c₂ v) (c₁ u) := isStep_asymm huv
    simp [huv, hvu]
  · by_cases hvu : isStep (c₂ v) (c₁ u)
    · simp [huv, hvu]
    · simp [huv, hvu]

lemma H_mult_isHermitian {r : ℕ} {V : Type*} (c : V → Fin r → ℕ) :
    (H_mult c).IsHermitian :=
  H_mult_rect_conjTranspose c c

lemma multGauge_conj_H_mult_rect_isReal {r : ℕ} {V₁ V₂ : Type*}
    [Fintype V₁] [Fintype V₂] [DecidableEq V₁] [DecidableEq V₂]
    (c₁ : V₁ → Fin r → ℕ) (c₂ : V₂ → Fin r → ℕ) :
    ((multGauge c₁)ᴴ * H_mult_rect c₁ c₂ * multGauge c₂).map star =
      (multGauge c₁)ᴴ * H_mult_rect c₁ c₂ * multGauge c₂ := by
  ext u v
  simp only [Matrix.map_apply, multGauge, Matrix.diagonal_conjTranspose, Matrix.mul_diagonal,
    Matrix.diagonal_mul, H_mult_rect, Matrix.of_apply, Pi.star_apply]
  by_cases huv : isStep (c₁ u) (c₂ v)
  · have hs := sum_eq_succ_of_isStep huv
    rw [if_pos huv, hs, star_neg_I_pow_step_fwd, star_one]
  · by_cases hvu : isStep (c₂ v) (c₁ u)
    · have hs := sum_eq_succ_of_isStep hvu
      rw [if_neg huv, if_pos hvu, hs, star_neg_I_pow_step_rev, star_one]
    · simp [huv, hvu]

/-- **Theorem A (Purely Multiplicative Gauge Reduction on `H_mult`)**:
Conjugating `H_mult` by the diagonal valuation unitary `D = multGauge c` produces a matrix
whose entries are strictly real (`+1` and `0`). -/
theorem multGauge_conj_isReal {r : ℕ} {V : Type*} [Fintype V] [DecidableEq V]
    (c : V → Fin r → ℕ) :
    ((multGauge c)ᴴ * H_mult c * multGauge c).map star =
      (multGauge c)ᴴ * H_mult c * multGauge c :=
  multGauge_conj_H_mult_rect_isReal c c

lemma matrix_map_star_mul {V₁ V₂ V₃ : Type*} [Fintype V₂]
    (A : Matrix V₁ V₂ ℂ) (B : Matrix V₂ V₃ ℂ) :
    (A * B).map star = A.map star * B.map star := by
  ext i j
  simp only [Matrix.map_apply, Matrix.mul_apply, star_sum, star_mul']

lemma isUnit_conj_by_unitary {E : Type*} [Fintype E] [DecidableEq E]
    (D A : Matrix E E ℂ) (hD_left : Dᴴ * D = 1) (hD_right : D * Dᴴ = 1)
    (hA : IsUnit A) :
    IsUnit (Dᴴ * A * D) ∧ (Dᴴ * A * D)⁻¹ = Dᴴ * A⁻¹ * D := by
  have hA_det : IsUnit A.det := (Matrix.isUnit_iff_isUnit_det A).mp hA
  have hA_right : A * A⁻¹ = 1 := Matrix.mul_nonsing_inv A hA_det
  have hA_left : A⁻¹ * A = 1 := Matrix.nonsing_inv_mul A hA_det
  let invM : Matrix E E ℂ := Dᴴ * A⁻¹ * D
  have hmul1 : (Dᴴ * A * D) * invM = 1 := by
    calc
      (Dᴴ * A * D) * (Dᴴ * A⁻¹ * D)
          = Dᴴ * A * (D * Dᴴ) * A⁻¹ * D := by simp only [Matrix.mul_assoc]
      _ = Dᴴ * (A * A⁻¹) * D := by rw [hD_right, Matrix.mul_one]; simp only [Matrix.mul_assoc]
      _ = Dᴴ * D := by rw [hA_right, Matrix.mul_one]
      _ = 1 := hD_left
  have hmul2 : invM * (Dᴴ * A * D) = 1 := by
    calc
      (Dᴴ * A⁻¹ * D) * (Dᴴ * A * D)
          = Dᴴ * A⁻¹ * (D * Dᴴ) * A * D := by simp only [Matrix.mul_assoc]
      _ = Dᴴ * (A⁻¹ * A) * D := by rw [hD_right, Matrix.mul_one]; simp only [Matrix.mul_assoc]
      _ = Dᴴ * D := by rw [hA_left, Matrix.mul_one]
      _ = 1 := hD_left
  have hunit : IsUnit (Dᴴ * A * D) :=
    ⟨⟨Dᴴ * A * D, invM, hmul1, hmul2⟩, rfl⟩
  refine ⟨hunit, ?_⟩
  have hdet : IsUnit (Dᴴ * A * D).det := (Matrix.isUnit_iff_isUnit_det _).mp hunit
  have hleft_inv := Matrix.nonsing_inv_mul (Dᴴ * A * D) hdet
  calc
    (Dᴴ * A * D)⁻¹
        = (Dᴴ * A * D)⁻¹ * ((Dᴴ * A * D) * invM) := by rw [hmul1, Matrix.mul_one]
    _ = ((Dᴴ * A * D)⁻¹ * (Dᴴ * A * D)) * invM := by simp only [Matrix.mul_assoc]
    _ = invM := by rw [hleft_inv, Matrix.one_mul]

lemma inv_map_star_of_map_star_eq {E : Type*} [Fintype E] [DecidableEq E]
    (A : Matrix E E ℂ) (hUnit : IsUnit A) (hReal : A.map star = A) :
    A⁻¹.map star = A⁻¹ := by
  have hdet : IsUnit A.det := (Matrix.isUnit_iff_isUnit_det A).mp hUnit
  have hright : A * A⁻¹ = 1 := Matrix.mul_nonsing_inv A hdet
  have hleft : A⁻¹ * A = 1 := Matrix.nonsing_inv_mul A hdet
  have hmul : A * A⁻¹.map star = 1 := by
    have h1 : (A * A⁻¹).map star = (1 : Matrix E E ℂ).map star := congrArg (·.map star) hright
    rw [matrix_map_star_mul, hReal] at h1
    have h1map : (1 : Matrix E E ℂ).map star = 1 := by
      ext i j
      simp [Matrix.one_apply, apply_ite]
    rwa [h1map] at h1
  calc
    A⁻¹.map star = (A⁻¹ * A) * A⁻¹.map star := by rw [hleft, Matrix.one_mul]
    _ = A⁻¹ * (A * A⁻¹.map star) := by rw [Matrix.mul_assoc]
    _ = A⁻¹ * 1 := by rw [hmul]
    _ = A⁻¹ := Matrix.mul_one _

lemma conj_schurSelfEnergy_eq {r : ℕ} {R E : Type*} [Fintype R] [Fintype E]
    [DecidableEq R] [DecidableEq E]
    (cR : R → Fin r → ℕ) (cE : E → Fin r → ℕ) (E0 : ℝ)
    (hD : IsUnit (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ))) :
    (multGauge cR)ᴴ *
        schurSelfEnergy (H_mult_rect cR cE) (H_mult_rect cE cR) (H_mult cE) (E0 : ℂ) *
        multGauge cR =
      ((multGauge cR)ᴴ * H_mult_rect cR cE * multGauge cE) *
        ((multGauge cE)ᴴ * H_mult cE * multGauge cE - (E0 : ℂ) • (1 : Matrix E E ℂ))⁻¹ *
        ((multGauge cE)ᴴ * H_mult_rect cE cR * multGauge cR) := by
  obtain ⟨hE_left, hE_right⟩ := multGauge_unitary cE
  have hK_conj :
      (multGauge cE)ᴴ * (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ)) * multGauge cE =
        (multGauge cE)ᴴ * H_mult cE * multGauge cE - (E0 : ℂ) • (1 : Matrix E E ℂ) := by
    simp only [Matrix.mul_sub, Matrix.sub_mul, Matrix.mul_smul, Matrix.smul_mul,
      Matrix.mul_one, hE_left]
  obtain ⟨_, hKinv⟩ := isUnit_conj_by_unitary (multGauge cE) _ hE_left hE_right hD
  rw [hK_conj] at hKinv
  unfold schurSelfEnergy
  calc
    (multGauge cR)ᴴ *
        (H_mult_rect cR cE * (H_mult cE - (E0 : ℂ) • 1)⁻¹ * H_mult_rect cE cR) *
        multGauge cR
        = (multGauge cR)ᴴ * H_mult_rect cR cE * (1 : Matrix E E ℂ) *
            (H_mult cE - (E0 : ℂ) • 1)⁻¹ * (1 : Matrix E E ℂ) * H_mult_rect cE cR *
            multGauge cR := by
            simp only [Matrix.mul_one, Matrix.mul_assoc]
    _ = ((multGauge cR)ᴴ * H_mult_rect cR cE * multGauge cE) *
          ((multGauge cE)ᴴ * (H_mult cE - (E0 : ℂ) • 1)⁻¹ * multGauge cE) *
          ((multGauge cE)ᴴ * H_mult_rect cE cR * multGauge cR) := by
            rw [← hE_right]
            simp only [Matrix.mul_assoc]
    _ = ((multGauge cR)ᴴ * H_mult_rect cR cE * multGauge cE) *
          ((multGauge cE)ᴴ * H_mult cE * multGauge cE - (E0 : ℂ) • 1)⁻¹ *
          ((multGauge cE)ᴴ * H_mult_rect cE cR * multGauge cR) := by
            rw [hKinv]

lemma matrix_inv_isHermitian {E : Type*} [Fintype E] [DecidableEq E]
    (A : Matrix E E ℂ) (hA_unit : IsUnit A) (hA_herm : A.IsHermitian) :
    A⁻¹.IsHermitian := by
  have hdet : IsUnit A.det := (Matrix.isUnit_iff_isUnit_det A).mp hA_unit
  have hleft : A⁻¹ * A = 1 := Matrix.nonsing_inv_mul A hdet
  have hright : A * A⁻¹ = 1 := Matrix.mul_nonsing_inv A hdet
  change A⁻¹ᴴ = A⁻¹
  have hprod : A⁻¹ᴴ * A = 1 := by
    calc
      A⁻¹ᴴ * A = A⁻¹ᴴ * Aᴴ := by rw [hA_herm.eq]
      _ = (A * A⁻¹)ᴴ := by rw [Matrix.conjTranspose_mul]
      _ = 1 := by rw [hright, Matrix.conjTranspose_one]
  calc
    A⁻¹ᴴ = A⁻¹ᴴ * (A * A⁻¹) := by rw [hright, Matrix.mul_one]
    _ = (A⁻¹ᴴ * A) * A⁻¹ := by rw [Matrix.mul_assoc]
    _ = A⁻¹ := by rw [hprod, Matrix.one_mul]

/-- **Theorem A (Real Symmetric Schur Self-Energy `Σ_dR(E₀)` under Valuation Gauge)**:
Under `D_R = multGauge cR`, the conjugated Schur self-energy `D_Rᴴ * Σ(E₀) * D_R` has strictly real
entries (`M.map star = M`) and is symmetric (`Mᵀ = M`). -/
theorem multGauge_schurSelfEnergy_isReal {r : ℕ} {R E : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (cR : R → Fin r → ℕ) (cE : E → Fin r → ℕ) (E0 : ℝ)
    (hD : IsUnit (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ))) :
    let Sigma := schurSelfEnergy (H_mult_rect cR cE) (H_mult_rect cE cR) (H_mult cE) (E0 : ℂ)
    let M := (multGauge cR)ᴴ * Sigma * multGauge cR
    M.map star = M ∧ Mᵀ = M := by
  intro Sigma M
  let A_E : Matrix E E ℂ :=
    (multGauge cE)ᴴ * H_mult cE * multGauge cE - (E0 : ℂ) • (1 : Matrix E E ℂ)
  obtain ⟨hE_left, hE_right⟩ := multGauge_unitary cE
  have hAE_eq : A_E = (multGauge cE)ᴴ * (H_mult cE - (E0 : ℂ) • 1) * multGauge cE := by
    simp only [A_E, Matrix.mul_sub, Matrix.sub_mul, Matrix.mul_smul, Matrix.smul_mul,
      Matrix.mul_one, hE_left]
  have hAE_unit : IsUnit A_E := by
    rw [hAE_eq]
    exact (isUnit_conj_by_unitary (multGauge cE) _ hE_left hE_right hD).1
  have hAE_real : A_E.map star = A_E := by
    ext i j
    have h1 := congrFun (congrFun (multGauge_conj_isReal cE) i) j
    simp only [A_E, Matrix.map_apply, Matrix.sub_apply, Matrix.smul_apply, Matrix.one_apply,
      smul_eq_mul] at h1 ⊢
    rw [star_sub, h1, star_mul]
    have hE0 : star (E0 : ℂ) = (E0 : ℂ) := Complex.conj_ofReal E0
    rw [hE0]
    split_ifs <;> simp
  have hAEinv_real : A_E⁻¹.map star = A_E⁻¹ :=
    inv_map_star_of_map_star_eq A_E hAE_unit hAE_real
  have hM_eq : M =
      ((multGauge cR)ᴴ * H_mult_rect cR cE * multGauge cE) * A_E⁻¹ *
        ((multGauge cE)ᴴ * H_mult_rect cE cR * multGauge cR) :=
    conj_schurSelfEnergy_eq cR cE E0 hD
  have hM_real : M.map star = M := by
    rw [hM_eq, matrix_map_star_mul, matrix_map_star_mul,
      multGauge_conj_H_mult_rect_isReal cR cE, hAEinv_real,
      multGauge_conj_H_mult_rect_isReal cE cR]
  have hSigma_herm : Sigma.IsHermitian := by
    change Sigmaᴴ = Sigma
    have hK_herm : (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ)).IsHermitian := by
      change (H_mult cE - (E0 : ℂ) • 1)ᴴ = H_mult cE - (E0 : ℂ) • 1
      rw [Matrix.conjTranspose_sub, (H_mult_isHermitian cE).eq, Matrix.conjTranspose_smul,
        Matrix.conjTranspose_one, RCLike.star_def, Complex.conj_ofReal]
    have hKinv_herm := matrix_inv_isHermitian _ hD hK_herm
    simp only [Sigma, schurSelfEnergy, Matrix.conjTranspose_mul, H_mult_rect_conjTranspose,
      hKinv_herm.eq, Matrix.mul_assoc]
  have hM_herm : M.IsHermitian := by
    change Mᴴ = M
    simp only [M, Matrix.conjTranspose_mul, Matrix.conjTranspose_conjTranspose, hSigma_herm.eq,
      Matrix.mul_assoc]
  have hM_symm : Mᵀ = M := by
    calc
      Mᵀ = (M.map star)ᵀ := by rw [hM_real]
      _ = Mᴴ := rfl
      _ = M := hM_herm.eq
  exact ⟨hM_real, hM_symm⟩

/-- **Theorem A (Real Symmetric `H_eff(E₀)` under Valuation Gauge)**:
For any `cR, cE` and invertible `H_EE - E₀ I`, `D_Rᴴ * H_eff(E₀) * D_R` is strictly real and
symmetric. -/
theorem multGauge_schurHeff_isReal {r : ℕ} {R E : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (cR : R → Fin r → ℕ) (cE : E → Fin r → ℕ) (E0 : ℝ)
    (hD : IsUnit (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ))) :
    let Heff := schurHeff (H_mult cR) (H_mult_rect cR cE) (H_mult_rect cE cR) (H_mult cE) (E0 : ℂ)
    let M := (multGauge cR)ᴴ * Heff * multGauge cR
    M.map star = M ∧ Mᵀ = M := by
  intro Heff M
  obtain ⟨hSig_real, hSig_symm⟩ := multGauge_schurSelfEnergy_isReal cR cE E0 hD
  have hRR_real := multGauge_conj_isReal cR
  have hRR_herm : ((multGauge cR)ᴴ * H_mult cR * multGauge cR).IsHermitian := by
    change ((multGauge cR)ᴴ * H_mult cR * multGauge cR)ᴴ = _
    simp only [Matrix.conjTranspose_mul, Matrix.conjTranspose_conjTranspose,
      (H_mult_isHermitian cR).eq, Matrix.mul_assoc]
  have hRR_symm : ((multGauge cR)ᴴ * H_mult cR * multGauge cR)ᵀ =
      (multGauge cR)ᴴ * H_mult cR * multGauge cR := by
    calc
      ((multGauge cR)ᴴ * H_mult cR * multGauge cR)ᵀ
          = (((multGauge cR)ᴴ * H_mult cR * multGauge cR).map star)ᵀ := by rw [hRR_real]
      _ = ((multGauge cR)ᴴ * H_mult cR * multGauge cR)ᴴ := rfl
      _ = (multGauge cR)ᴴ * H_mult cR * multGauge cR := hRR_herm.eq
  have hM_eq : M = (multGauge cR)ᴴ * H_mult cR * multGauge cR -
      (multGauge cR)ᴴ * schurSelfEnergy (H_mult_rect cR cE) (H_mult_rect cE cR) (H_mult cE) (E0 : ℂ) *
        multGauge cR := by
    simp only [M, Heff, schurHeff, Matrix.mul_sub, Matrix.sub_mul]
  constructor
  · rw [hM_eq]
    ext i j
    have h1 := congrFun (congrFun hRR_real i) j
    have h2 := congrFun (congrFun hSig_real i) j
    simp only [Matrix.map_apply, Matrix.sub_apply] at h1 h2 ⊢
    rw [star_sub, h1, h2]
  · rw [hM_eq, Matrix.transpose_sub, hRR_symm, hSig_symm]

lemma matrix_eq_map_ofReal_re_of_map_star {R : Type*} (M : Matrix R R ℂ)
    (hreal : M.map star = M) :
    M = (M.map Complex.re).map Complex.ofReal := by
  ext i j
  have h := congrFun (congrFun hreal i) j
  simp only [Matrix.map_apply] at h ⊢
  have him : -(M i j).im = (M i j).im := congrArg Complex.im h
  have him0 : (M i j).im = 0 := by linarith
  apply Complex.ext
  · simp
  · simp [him0]

/-- **Theorem A Corollary (Zero Čech–Wilson Flux for Purely Multiplicative `Σ_dR(E₀)`)**:
Via `Conjecture4.cechFlux_real_eq_zero`, the valuation-gauged Schur self-energy has identically zero
Čech–Wilson loop flux on any real patch projections `P_R`. -/
theorem multGauge_schurSelfEnergy_cechFlux_eq_zero {r : ℕ} {R E ι : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (cR : R → Fin r → ℕ) (cE : E → Fin r → ℕ) (E0 : ℝ)
    (hD : IsUnit (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ)))
    (P_R : ι → Matrix R R ℝ) (a b c : ι) :
    Conjecture4.cechFlux (fun x => (P_R x).map Complex.ofReal)
      ((multGauge cR)ᴴ *
        schurSelfEnergy (H_mult_rect cR cE) (H_mult_rect cE cR) (H_mult cE) (E0 : ℂ) *
        multGauge cR) a b c = 0 := by
  have hreal := (multGauge_schurSelfEnergy_isReal cR cE E0 hD).1
  exact Conjecture4.cechFlux_real_eq_zero (matrix_eq_map_ofReal_re_of_map_star _ hreal)
    (fun _ => rfl) a b c

/-- **Theorem A Corollary (Zero Čech–Wilson Flux for Purely Multiplicative `H_eff(E₀)`)**: -/
theorem multGauge_schurHeff_cechFlux_eq_zero {r : ℕ} {R E ι : Type*}
    [Fintype R] [Fintype E] [DecidableEq R] [DecidableEq E]
    (cR : R → Fin r → ℕ) (cE : E → Fin r → ℕ) (E0 : ℝ)
    (hD : IsUnit (H_mult cE - (E0 : ℂ) • (1 : Matrix E E ℂ)))
    (P_R : ι → Matrix R R ℝ) (a b c : ι) :
    Conjecture4.cechFlux (fun x => (P_R x).map Complex.ofReal)
      ((multGauge cR)ᴴ *
        schurHeff (H_mult cR) (H_mult_rect cR cE) (H_mult_rect cE cR) (H_mult cE) (E0 : ℂ) *
        multGauge cR) a b c = 0 := by
  have hreal := (multGauge_schurHeff_isReal cR cE E0 hD).1
  exact Conjecture4.cechFlux_real_eq_zero (matrix_eq_map_ofReal_re_of_map_star _ hreal)
    (fun _ => rfl) a b c

end MultGaugeReduction

/-! ### Section 3: Theorem B — Dirichlet Gauge Triviality & Euler Loop Holonomy -/

section DirichletAndEulerHolonomy

/-- Diagonal Dirichlet gauge `D_χ = diag(x ↦ star (χ (val x)))`. -/
def dirichletGauge {V : Type*} [DecidableEq V] (val : V → ℕ) (χ : ℕ → ℂ) : Matrix V V ℂ :=
  Matrix.diagonal fun x => star (χ (val x))

/-- **Theorem B(i) (Dirichlet Gauge Triviality on Multiplicative Edges)**:
Any completely multiplicative phase character `χ : ℕ → ℂ` on multiplicative edges `(x, p * x)`
or reverse edges `(p * y, y)` is stripped identically by the diagonal unitary `D_χ`. -/
theorem dirichletGauge_strips_mult_phase {V : Type*} [Fintype V] [DecidableEq V]
    (val : V → ℕ) (χ : ℕ → ℂ)
    (hχ_unit : ∀ x : V, star (χ (val x)) * χ (val x) = 1)
    (hχ_mul : ∀ a b : ℕ, χ (a * b) = χ a * χ b)
    (H_chi H_one : Matrix V V ℂ) (p : ℕ) (x y : V)
    (hEdge : (val y = p * val x ∧ H_chi x y = H_one x y * χ p) ∨
      (val x = p * val y ∧ H_chi x y = H_one x y * star (χ p))) :
    ((dirichletGauge val χ)ᴴ * H_chi * dirichletGauge val χ) x y = H_one x y := by
  unfold dirichletGauge
  rw [Matrix.diagonal_conjTranspose]
  simp only [Matrix.mul_diagonal, Matrix.diagonal_mul, Pi.star_apply, star_star]
  rcases hEdge with ⟨hval, hH⟩ | ⟨hval, hH⟩
  · rw [hH, hval]
    have h1 : χ p * χ (val x) = χ (p * val x) := (hχ_mul p (val x)).symm
    have h2 : χ (val x) * (H_one x y * χ p) * star (χ (p * val x)) =
        H_one x y * (star (χ (p * val x)) * χ (p * val x)) := by
      rw [← h1]; ring
    have hxy := hχ_unit y
    rw [hval] at hxy
    rw [h2, hxy, mul_one]
  · rw [hH, hval, hχ_mul p (val y)]
    have hx := hχ_unit x
    rw [hval, hχ_mul p (val y)] at hx
    have h1 : (χ p * χ (val y)) * (H_one x y * star (χ p)) * star (χ (val y)) =
        H_one x y * ((star (χ p) * star (χ (val y))) * (χ p * χ (val y))) := by ring
    rw [h1, ← star_mul', hx, mul_one]

/-- Additive unit-step return product from `p` down to `1`:
`∏_{k=0}^{m-1} star (g (k + 2)) * 1 * g (k + 1)`. -/
def eulerReturnProd (g : ℕ → ℂ) (m : ℕ) : ℂ :=
  ∏ k ∈ Finset.range m, (star (g (k + 2)) * (1 : ℂ) * g (k + 1))

/-- Gauge-transformed Euler loop product `(1 --(×p)--> p --(-1)--> p-1 --> ... --> 1)` under
any diagonal unitary gauge `g : ℕ → ℂ`. -/
def eulerCycleHolonomy (g : ℕ → ℂ) (p : ℕ) (w_p : ℂ) (χ : ℕ → ℂ) : ℂ :=
  (star (g 1) * (w_p * χ p) * g p) * eulerReturnProd g (p - 1)

lemma eulerReturnProd_eq (g : ℕ → ℂ) (hg : ∀ n : ℕ, star (g n) * g n = 1) (m : ℕ) :
    eulerReturnProd g m = star (g (m + 1)) * g 1 := by
  induction m with
  | zero =>
    unfold eulerReturnProd
    simp only [Finset.range_zero, Finset.prod_empty, zero_add]
    exact (hg 1).symm
  | succ m ih =>
    unfold eulerReturnProd at ih ⊢
    rw [Finset.prod_range_succ, ih]
    have hrew :
        (star (g (m + 1)) * g 1) * (star (g (m + 2)) * 1 * g (m + 1)) =
          star (g (m + 2)) * g 1 * (star (g (m + 1)) * g (m + 1)) := by ring
    change (star (g (m + 1)) * g 1) * (star (g (m + 2)) * 1 * g (m + 1)) =
        star (g (m + 2)) * g 1
    rw [hrew, hg (m + 1), mul_one]

/-- **Theorem B(ii) (Gauge-Invariant Euler Loop Holonomy)**:
For any diagonal unitary gauge `g : ℕ → ℂ`, stepping from `1` to `p` with weight `w_p * χ p`
and returning via additive `-1` steps of weight `1` yields exact holonomy `w_p * χ p`. -/
theorem eulerCycle_holonomy_eq (g : ℕ → ℂ) (hg : ∀ n : ℕ, star (g n) * g n = 1)
    (p : ℕ) (hp : 1 ≤ p) (w_p : ℂ) (χ : ℕ → ℂ) :
    eulerCycleHolonomy g p w_p χ = w_p * χ p := by
  unfold eulerCycleHolonomy
  rw [eulerReturnProd_eq g hg (p - 1), Nat.sub_add_cancel hp]
  calc
    (star (g 1) * (w_p * χ p) * g p) * (star (g p) * g 1)
        = (w_p * χ p) * (star (g p) * g p) * (star (g 1) * g 1) := by ring
    _ = (w_p * χ p) * 1 * 1 := by rw [hg p, hg 1]
    _ = w_p * χ p := by ring

end DirichletAndEulerHolonomy

/-! ### Section 4: Theorem C — Partial Carry Non-Scrambling & Odometer Commutativity -/

section PartialCarryAndOdometer

open Classical

/-- Axis-specific multiplicative hopping matrix along prime axis `j`. -/
noncomputable def H_axis {r : ℕ} {V : Type*} (c : V → Fin r → ℕ) (j : Fin r) : Matrix V V ℂ :=
  Matrix.of fun u v =>
    if c v = Function.update (c u) j (c u j + 1) then Complex.I
    else if c u = Function.update (c v) j (c v j + 1) then -Complex.I
    else 0

/-- Axis-specific diagonal valuation unitary `D_{j₀} = diag(v ↦ (-i)^{v_{j₀}})`. -/
noncomputable def axisGauge {r : ℕ} {V : Type*} [DecidableEq V]
    (c : V → Fin r → ℕ) (j₀ : Fin r) : Matrix V V ℂ :=
  Matrix.diagonal fun v => (-Complex.I) ^ (c v j₀)

/-- **Theorem C(i) (Partial-Carry Axis Gauge Stripping)**:
If `S_succ u v ≠ 0 → c u j₀ = c v j₀` (order-successor preserves prime exponent `j₀`),
then `D_{j₀} := axisGauge c j₀` is unitary, commutes with `S_succ` and all prime shifts
`H_axis c j` (`j ≠ j₀`), and turns `H_axis c j₀` strictly real. -/
theorem partialCarry_axisGauge_strips_phase {r : ℕ} {V : Type*} [Fintype V] [DecidableEq V]
    (c : V → Fin r → ℕ) (j₀ : Fin r) (S_succ : Matrix V V ℂ)
    (hS : ∀ u v : V, S_succ u v ≠ 0 → c u j₀ = c v j₀) :
    (axisGauge c j₀)ᴴ * axisGauge c j₀ = 1 ∧
      (axisGauge c j₀)ᴴ * S_succ * axisGauge c j₀ = S_succ ∧
      ((axisGauge c j₀)ᴴ * H_axis c j₀ * axisGauge c j₀).map star =
        (axisGauge c j₀)ᴴ * H_axis c j₀ * axisGauge c j₀ ∧
      (∀ j : Fin r, j ≠ j₀ →
        (axisGauge c j₀)ᴴ * H_axis c j * axisGauge c j₀ = H_axis c j) := by
  let D := axisGauge c j₀
  have hD_unit : Dᴴ * D = 1 := by
    ext u v
    simp only [D, axisGauge, Matrix.diagonal_conjTranspose, Matrix.diagonal_mul_diagonal,
      Matrix.diagonal_apply, Pi.star_apply, Matrix.one_apply]
    split_ifs with h
    · exact star_neg_I_pow_mul_self _
    · rfl
  have hS_eq : Dᴴ * S_succ * D = S_succ := by
    ext u v
    simp only [D, axisGauge, Matrix.diagonal_conjTranspose, Matrix.mul_diagonal,
      Matrix.diagonal_mul, Pi.star_apply]
    by_cases hzero : S_succ u v = 0
    · simp [hzero]
    · have hcoord := hS u v hzero
      rw [hcoord, mul_right_comm, star_neg_I_pow_mul_self, one_mul]
  have hJ0_real : (Dᴴ * H_axis c j₀ * D).map star = Dᴴ * H_axis c j₀ * D := by
    ext u v
    simp only [Matrix.map_apply, D, axisGauge, Matrix.diagonal_conjTranspose, Matrix.mul_diagonal,
      Matrix.diagonal_mul, H_axis, Matrix.of_apply, Pi.star_apply]
    by_cases hfwd : c v = Function.update (c u) j₀ (c u j₀ + 1)
    · have hcv : c v j₀ = c u j₀ + 1 := by rw [hfwd, Function.update_self]
      rw [if_pos hfwd, hcv, star_neg_I_pow_step_fwd, star_one]
    · by_cases hrev : c u = Function.update (c v) j₀ (c v j₀ + 1)
      · have hcu : c u j₀ = c v j₀ + 1 := by rw [hrev, Function.update_self]
        rw [if_neg hfwd, if_pos hrev, hcu, star_neg_I_pow_step_rev, star_one]
      · simp [hfwd, hrev]
  have hother : ∀ j : Fin r, j ≠ j₀ → Dᴴ * H_axis c j * D = H_axis c j := by
    intro j hj
    ext u v
    simp only [D, axisGauge, Matrix.diagonal_conjTranspose, Matrix.mul_diagonal,
      Matrix.diagonal_mul, H_axis, Matrix.of_apply, Pi.star_apply]
    by_cases hfwd : c v = Function.update (c u) j (c u j + 1)
    · have hcoord : c v j₀ = c u j₀ := by
        rw [hfwd, Function.update_of_ne (Ne.symm hj)]
      rw [if_pos hfwd, hcoord, mul_right_comm, star_neg_I_pow_mul_self, one_mul]
    · by_cases hrev : c u = Function.update (c v) j (c v j + 1)
      · have hcoord : c u j₀ = c v j₀ := by
          rw [hrev, Function.update_of_ne (Ne.symm hj)]
        rw [if_neg hfwd, if_pos hrev, hcoord, mul_right_comm, star_neg_I_pow_mul_self, one_mul]
      · simp [hfwd, hrev]
  exact ⟨hD_unit, hS_eq, hJ0_real, hother⟩

/-- Positional odometer increment `x ↦ x + 1` on `ZMod (L ^ (r + 1))`. -/
def odometerStep (L r : ℕ) (x : ZMod (L ^ (r + 1))) : ZMod (L ^ (r + 1)) :=
  x + 1

/-- Top-axis shift `x ↦ x + L ^ r` on `ZMod (L ^ (r + 1))`. -/
def topAxisShift (L r : ℕ) (x : ZMod (L ^ (r + 1))) : ZMod (L ^ (r + 1)) :=
  x + (L ^ r : ZMod (L ^ (r + 1)))

/-- **Theorem C(ii) (Positional Odometer Commutes with Top-Axis Shift)**:
Adding `1` and adding `L ^ r` in `ZMod (L ^ (r + 1))` commute identically (`[S_odo, T_top] = 0`). -/
theorem odometer_topShift_comm (L r : ℕ) (x : ZMod (L ^ (r + 1))) :
    odometerStep L r (topAxisShift L r x) = topAxisShift L r (odometerStep L r x) := by
  unfold odometerStep topAxisShift
  ring

/-- Matrix-level commutator `[S_odo, T_top] = 0` on `ZMod (L ^ (r + 1))` for `0 < L`. -/
theorem odometerMat_topShiftMat_comm (L r : ℕ) (hL : 0 < L) :
    let _ : NeZero (L ^ (r + 1)) := ⟨Nat.ne_of_gt (Nat.pow_pos hL)⟩
    let S_odo : Matrix (ZMod (L ^ (r + 1))) (ZMod (L ^ (r + 1))) ℂ :=
      Matrix.of fun u v => if v = odometerStep L r u then 1 else 0
    let T_top : Matrix (ZMod (L ^ (r + 1))) (ZMod (L ^ (r + 1))) ℂ :=
      Matrix.of fun u v => if v = topAxisShift L r u then 1 else 0
    S_odo * T_top = T_top * S_odo := by
  intro hNe S_odo T_top
  ext u v
  simp only [Matrix.mul_apply, S_odo, T_top, Matrix.of_apply]
  have hlhs :
      (∑ k : ZMod (L ^ (r + 1)),
          (if k = odometerStep L r u then (1 : ℂ) else 0) *
            (if v = topAxisShift L r k then (1 : ℂ) else 0)) =
        if v = topAxisShift L r (odometerStep L r u) then 1 else 0 := by
    rw [Finset.sum_eq_single (odometerStep L r u)]
    · simp
    · intro k _ hk
      simp [hk]
    · intro h
      exact absurd (Finset.mem_univ _) h
  have hrhs :
      (∑ k : ZMod (L ^ (r + 1)),
          (if k = topAxisShift L r u then (1 : ℂ) else 0) *
            (if v = odometerStep L r k then (1 : ℂ) else 0)) =
        if v = odometerStep L r (topAxisShift L r u) then 1 else 0 := by
    rw [Finset.sum_eq_single (topAxisShift L r u)]
    · simp
    · intro k _ hk
      simp [hk]
    · intro h
      exact absurd (Finset.mem_univ _) h
  rw [hlhs, hrhs, odometer_topShift_comm]

/-- **Theorem C(iii) (Order-Successor Interleaving Criterion)**:
In a strictly monotone sequence `x : Fin N → ℕ`, scaled elements `x k * p` (`x a`) and
`x (k + 1) * p` (`x b`) remain adjacent (`b = a + 1`) if and only if no smooth integer `x m`
strictly interleaves the interval `(x k * p, x (k + 1) * p)`. -/
theorem orderSucc_interleaving_criterion {N : ℕ} (x : Fin N → ℕ) (hx : StrictMono x)
    (p : ℕ) (hp : 2 ≤ p) (k : Fin N) (hk : k.val + 1 < N) (a b : Fin N)
    (ha : x a = x k * p) (hb : x b = x ⟨k.val + 1, hk⟩ * p) :
    b.val = a.val + 1 ↔
      ¬ ∃ m : Fin N, x k * p < x m ∧ x m < x ⟨k.val + 1, hk⟩ * p := by
  have hklt : k < ⟨k.val + 1, hk⟩ := Fin.mk_lt_mk.mpr (Nat.lt_succ_self k.val)
  have hxk_lt : x k < x ⟨k.val + 1, hk⟩ := hx hklt
  have hxa_lt_b : x a < x b := by
    rw [ha, hb]
    have hpos : 0 < p := by omega
    exact Nat.mul_lt_mul_of_pos_right hxk_lt hpos
  have hab : a < b := hx.lt_iff_lt.mp hxa_lt_b
  have hab_val : a.val < b.val := Fin.lt_def.mp hab
  constructor
  · intro heq ⟨m, hm1, hm2⟩
    rw [← ha] at hm1
    rw [← hb] at hm2
    have ham : a.val < m.val := Fin.lt_def.mp (hx.lt_iff_lt.mp hm1)
    have hmb : m.val < b.val := Fin.lt_def.mp (hx.lt_iff_lt.mp hm2)
    omega
  · intro hno
    by_contra hne
    have hlt : a.val + 1 < b.val := by omega
    let m : Fin N := ⟨a.val + 1, lt_trans hlt b.isLt⟩
    have ham : a < m := Fin.mk_lt_mk.mpr (Nat.lt_succ_self a.val)
    have hmb : m < b := Fin.mk_lt_mk.mpr hlt
    have hm1 : x k * p < x m := by rw [← ha]; exact hx ham
    have hm2 : x m < x ⟨k.val + 1, hk⟩ * p := by rw [← hb]; exact hx hmb
    exact hno ⟨m, hm1, hm2⟩

/-- Distributivity arithmetic separation on all integers: multiplying `n ↦ n + 1` by `p ≥ 2`
jumps by `p ≠ 1`, giving `O(1)` dense carry scrambling (`p * n + p ≠ p * n + 1`). -/
theorem allInt_distributivity_ne (p n : ℕ) (hp : 2 ≤ p) : p * n + p ≠ p * n + 1 := by
  omega

/-- Every consecutive pair `(n, n + 1)` on all integers is coprime (`Nat.Coprime n (n + 1)`). -/
theorem allInt_coprime_succ (n : ℕ) : Nat.Coprime n (n + 1) :=
  (Nat.coprime_self_add_right (m := n) (n := 1)).mpr (Nat.coprime_one_right n)

end PartialCarryAndOdometer

/-! ### Section 5: Theorem D — `{2, 3}` Interleaving, Unique Parallel Edge `(1, 2)` & `{1, 2, 3, 4}` Witness -/

section TwoThreeWitness

/-- **Theorem D(i) (Archimedean Interleaving on `{2, 3}`-Smooth Integers)**:
For every `x ≥ 2` and every `p ≥ 2`, there exists a `{2, 3}`-smooth integer `2^a * 3^b` lying
strictly between `x` and `p * x`. Thus for `{2, 3} ⊆ S`, carry-scrambling never vanishes along
an individual step `(x, p * x)` for `x ≥ 2`, even though `rho_comm ~ O(1 / ln X)` thins globally. -/
theorem exists_two_three_smooth_between (x p : ℕ) (hx : 2 ≤ x) (hp : 2 ≤ p) :
    ∃ a b : ℕ, x < 2 ^ a * 3 ^ b ∧ 2 ^ a * 3 ^ b < p * x := by
  let m : ℕ := Nat.log 2 x
  have hm_ge : 1 ≤ m := Nat.le_log_of_pow_le (by omega) (by simpa using hx)
  have hlow : 2 ^ m ≤ x := Nat.pow_log_le_self 2 (by omega)
  have hhigh : x < 2 ^ (m + 1) := Nat.lt_pow_succ_log_self (by omega) x
  by_cases heq : x = 2 ^ m
  · refine ⟨m - 1, 1, ?_, ?_⟩
    · have hm_eq : 2 ^ m = 2 ^ (m - 1) * 2 := by
        conv_lhs => rw [← Nat.sub_add_cancel hm_ge, pow_succ]
      have hpos : 0 < 2 ^ (m - 1) := Nat.pow_pos (by omega)
      nlinarith
    · have hm_eq : 2 ^ m = 2 ^ (m - 1) * 2 := by
        conv_lhs => rw [← Nat.sub_add_cancel hm_ge, pow_succ]
      have h2x : 2 ^ (m - 1) * 3 < 2 * x := by nlinarith
      nlinarith
  · refine ⟨m + 1, 0, ?_, ?_⟩
    · simp only [pow_zero, mul_one]; exact hhigh
    · have hgt : 2 ^ m < x := lt_of_le_of_ne hlow (Ne.symm heq)
      have h2m : 2 ^ (m + 1) = 2 * 2 ^ m := by rw [pow_succ, mul_comm]
      have hlt2x : 2 ^ (m + 1) < 2 * x := by nlinarith
      simp only [pow_zero, mul_one]
      nlinarith

/-- **Theorem D(ii) (Unique Parallel Edge `(1, 2)` for `{2, 3} ⊆ S`)**:
Up to arbitrary height, `(1, 2)` is the ONLY pair `(x, p * x)` with no strictly interleaving
`{2, 3}`-smooth integer. -/
theorem unique_parallel_edge_one_two (x p : ℕ) (hx : 1 ≤ x) (hp : 2 ≤ p)
    (hno : ¬ ∃ a b : ℕ, x < 2 ^ a * 3 ^ b ∧ 2 ^ a * 3 ^ b < p * x) :
    x = 1 ∧ p = 2 := by
  have hx1 : x = 1 := by
    by_contra hne
    have hx2 : 2 ≤ x := by omega
    exact hno (exists_two_three_smooth_between x p hx2 hp)
  have hp2 : p = 2 := by
    by_contra hne
    have hp3 : 3 ≤ p := by omega
    subst hx1
    apply hno
    refine ⟨1, 0, ?_, ?_⟩ <;> [norm_num; nlinarith]
  exact ⟨hx1, hp2⟩

/-- Explicit `4 × 4` Hermitian witness on `{1, 2, 3, 4}` under `S = {2, 3}`:
- Order-successor `+1`: `(1,2), (2,3), (3,4)` -> `(0,1), (1,2), (2,3)`
- Multiplicative `×2` (`+i / -i`): `1 → 2` `(0,1)` and `2 → 4` `(1,3)` (giving `1 + i` on `(0,1)`)
- Multiplicative `×3` (`+i / -i`): `1 → 3` `(0,2)`. -/
def H_1234 : Matrix (Fin 4) (Fin 4) ℂ :=
  Matrix.of fun i j =>
    match i.val, j.val with
    | 0, 1 => 1 + Complex.I
    | 1, 0 => 1 - Complex.I
    | 1, 2 => 1
    | 2, 1 => 1
    | 2, 3 => 1
    | 3, 2 => 1
    | 0, 2 => Complex.I
    | 2, 0 => -Complex.I
    | 1, 3 => Complex.I
    | 3, 1 => -Complex.I
    | _, _ => 0

lemma H_1234_apply (i j : Fin 4) :
    H_1234 i j =
      match i.val, j.val with
      | 0, 1 => 1 + Complex.I
      | 1, 0 => 1 - Complex.I
      | 1, 2 => 1
      | 2, 1 => 1
      | 2, 3 => 1
      | 3, 2 => 1
      | 0, 2 => Complex.I
      | 2, 0 => -Complex.I
      | 1, 3 => Complex.I
      | 3, 1 => -Complex.I
      | _, _ => 0 := rfl

/-- `H_1234` is strictly Hermitian. -/
theorem s2_witness_1234_isHermitian : H_1234.IsHermitian := by
  ext i j
  simp only [Matrix.conjTranspose_apply]
  fin_cases i <;> fin_cases j <;> (simp [H_1234_apply]; try ring)

/-- **Theorem D(iii) (`Tr(H_1234³) = 6`, Chiral Particle-Hole Obstruction)**:
Because `(1, 2, 3)` carries `Re((1 + i) * 1 * (-i)) = 1` per cycle orientation, the cubic trace
on `{1, 2, 3, 4}` equals `6 ≠ 0`. -/
theorem s2_witness_1234_trace_cube_eq_six :
    Matrix.trace (H_1234 * H_1234 * H_1234) = 6 := by
  simp only [Matrix.trace, Matrix.diag, Matrix.mul_apply, Fin.sum_univ_four]
  simp [H_1234_apply]
  ring_nf
  simp only [Complex.I_sq]
  norm_num

/-- **Theorem D(iv) (No Chiral Particle-Hole Conjugation `U * H * Uᴴ = -H`)**:
Any unitary `U` satisfies `Tr((U H Uᴴ)³) = Tr(H³) = 6 ≠ -6 = Tr((-H)³)`. -/
theorem s2_witness_1234_no_chiral_ph (U : Matrix (Fin 4) (Fin 4) ℂ) (hU : Uᴴ * U = 1) :
    U * H_1234 * Uᴴ ≠ -H_1234 := by
  intro hneg
  have htr_lhs :
      Matrix.trace ((U * H_1234 * Uᴴ) * (U * H_1234 * Uᴴ) * (U * H_1234 * Uᴴ)) = 6 := by
    have hassoc :
        (U * H_1234 * Uᴴ) * (U * H_1234 * Uᴴ) * (U * H_1234 * Uᴴ) =
          U * (H_1234 * (Uᴴ * U) * H_1234 * (Uᴴ * U) * H_1234) * Uᴴ := by
      simp only [Matrix.mul_assoc]
    rw [hassoc, hU, Matrix.mul_one, Matrix.mul_one]
    rw [Matrix.mul_assoc U, Matrix.trace_mul_comm]
    have hpull : (H_1234 * H_1234 * H_1234 * Uᴴ) * U =
        (H_1234 * H_1234 * H_1234) * (Uᴴ * U) := by
      simp only [Matrix.mul_assoc]
    rw [hpull, hU, Matrix.mul_one]
    exact s2_witness_1234_trace_cube_eq_six
  have htr_rhs : Matrix.trace ((-H_1234) * (-H_1234) * (-H_1234)) = -6 := by
    have hcube : (-H_1234) * (-H_1234) * (-H_1234) = -(H_1234 * H_1234 * H_1234) := by
      simp only [Matrix.neg_mul, Matrix.mul_neg, neg_neg]
    rw [hcube, Matrix.trace_neg, s2_witness_1234_trace_cube_eq_six]
  have heq : (6 : ℂ) = -6 := by
    calc
      (6 : ℂ) = Matrix.trace ((U * H_1234 * Uᴴ) * (U * H_1234 * Uᴴ) * (U * H_1234 * Uᴴ)) :=
          htr_lhs.symm
      _ = Matrix.trace ((-H_1234) * (-H_1234) * (-H_1234)) := by rw [hneg]
      _ = -6 := htr_rhs
  norm_num at heq

/-- **Theorem D(v) (Non-Real Wilson Holonomy on `{2, 3, 4}` inside `{1, 2, 3, 4}`)**:
The 3-cycle `2 → 3 → 4 → 2` carries exact loop holonomy `-i` (breaking time-reversal). -/
theorem s2_witness_1234_holonomy_eq_neg_I :
    H_1234 1 2 * H_1234 2 3 * H_1234 3 1 = -Complex.I := by
  simp [H_1234_apply]

end TwoThreeWitness

end IncommensurateCut.NTCarry
