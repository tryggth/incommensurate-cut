import IncommensurateCut.NTCarry.CarryScrambling
import Mathlib.Analysis.Real.Sqrt
import Mathlib.Data.Complex.Basic
import Mathlib.Data.Int.Interval

/-!
# Synthetic Dimension, Isosceles Planar Reduction & Boundary Invariants (`NT-ROUND-2`)

Formalizes the geometric and number-theoretic structural laws behind `NT-ROUND-2`:

1. **Rank-1 `S = {2}` Integrable Toeplitz Gauge Reduction (`rankOne_toeplitz_unitary`,
   `rankOne_toeplitz_gauge`)**:
   On `Fin M` with adjacency `H_{k, k+1} = 1 + i` and `H_{k+1, k} = 1 - i`, the diagonal unitary
   `D = diag(((1 - i) / √2)^k)` conjugates `H` into the real symmetric tridiagonal Toeplitz chain
   with hopping `√2` (integrable Poisson statistics, falsifying any `r = 1` GUE hypothesis).

2. **Exact Equal-Norm 2D Beurling Hexagonal Reduction (`isosceles_planar_relation`,
   `isosceles_ball_eq_hexBall`, `card_hexBall`, `isosceles_ball_card_le`)**:
   On `ℤ × ℤ` with lattice generators `e₁ = (1, 0)`, `e₂ = (0, 1)` and equal-norm isosceles chord
   `wIso = (1, -1)`, we have `e₁ - e₂ - wIso = 0`, and every radius-`R` L1 ball maps onto
   `{(a, b) | |a| + |b| + |a + b| ≤ 2R}` with exact cardinality `1 + 3 * R * (R + 1)`
   (quadratic `d_growth = 2` triangular lattice).

3. **Diophantine Chord Octahedral Injection (`diophantine_chord_octahedral_inj`,
   `card_diophantine_chord_ball`)**:
   Whenever the Archimedean chord vector `w = (-a, b)` satisfies `0 < a`, `0 < b`, and
   `2 * R < a + b`, the radius-`R` L1 ball in `ℤ³` embeds injectively into `ℤ²`, yielding full
   3D octahedral volume growth `|B_3(R)|` inside an interior neighborhood.

4. **Exact `{2, 3}` Exterior Boundary Identity (`twoPrime_unique_powTwo_in_extBoundary`,
   `card_twoPrime_extBoundary_eq_add_one`)**:
   For `X ≥ 1`, there is a unique pure power of `2` in `(X, 2X]`, giving
   `|∂_mult E_X({2, 3})| = |∂_mult R_X({2, 3})| + 1`.

5. **Bulk Carry-Defect Drop-Prime Bound (`carryDefect_inj_dropPrime`)**:
   Every bulk carry defect for prime `p ∈ S` in a monotone `S`-integer prefix injects into the
   `(S \ {p})`-integers up to `p * X_M`.
-/

namespace IncommensurateCut.NTCarry

open Matrix

/-! ### Section 1: Rank-1 `S = {2}` Integrable Toeplitz Gauge Reduction -/

section RankOneToeplitz

/-- Gauge phase factor `(1 - i) / √2` for `H_{k, k+1} = 1 + i`. -/
noncomputable def omegaToeplitz : ℂ :=
  (1 - Complex.I) / ((Real.sqrt 2 : ℝ) : ℂ)

/-- Rank-1 `S = {2}` adjacency + order Hamiltonian on `Fin M`: `H_{k, k+1} = 1 + i`. -/
def rankOneAdj (M : ℕ) : Matrix (Fin M) (Fin M) ℂ :=
  Matrix.of fun j k =>
    if j.1 + 1 = k.1 then (1 + Complex.I)
    else if k.1 + 1 = j.1 then (1 - Complex.I)
    else 0

/-- Diagonal valuation unitary `D = diag(ω^k)`. -/
noncomputable def rankOneGauge (M : ℕ) : Matrix (Fin M) (Fin M) ℂ :=
  Matrix.diagonal (fun k : Fin M => omegaToeplitz ^ (k : ℕ))

private lemma sqrt2_complex_ne_zero : ((Real.sqrt 2 : ℝ) : ℂ) ≠ 0 := by
  exact_mod_cast (Real.sqrt_ne_zero'.mpr (by norm_num : (0 : ℝ) < 2))

private lemma sqrt2_complex_sq : ((Real.sqrt 2 : ℝ) : ℂ) * ((Real.sqrt 2 : ℝ) : ℂ) = 2 := by
  have h : (Real.sqrt 2 : ℝ) * Real.sqrt 2 = 2 := Real.mul_self_sqrt (by norm_num : (0 : ℝ) ≤ 2)
  exact_mod_cast h

private lemma one_add_I_mul_one_sub_I : (1 + Complex.I) * (1 - Complex.I) = (2 : ℂ) := by
  apply Complex.ext
  · simp; norm_num
  · simp

private lemma star_omegaToeplitz :
    star omegaToeplitz = (1 + Complex.I) / ((Real.sqrt 2 : ℝ) : ℂ) := by
  unfold omegaToeplitz
  have hsqrt : star ((Real.sqrt 2 : ℝ) : ℂ) = ((Real.sqrt 2 : ℝ) : ℂ) := Complex.conj_ofReal _
  have hnum : star (1 - Complex.I) = 1 + Complex.I := by
    apply Complex.ext
    · simp
    · simp
  rw [star_div₀, hnum, hsqrt]

private lemma star_omega_mul_omega : star omegaToeplitz * omegaToeplitz = 1 := by
  rw [star_omegaToeplitz]
  unfold omegaToeplitz
  calc
    ((1 + Complex.I) / ((Real.sqrt 2 : ℝ) : ℂ)) * ((1 - Complex.I) / ((Real.sqrt 2 : ℝ) : ℂ))
        = ((1 + Complex.I) * (1 - Complex.I)) /
            (((Real.sqrt 2 : ℝ) : ℂ) * ((Real.sqrt 2 : ℝ) : ℂ)) := by ring
    _ = (2 : ℂ) / 2 := by rw [one_add_I_mul_one_sub_I, sqrt2_complex_sq]
    _ = 1 := div_self (by norm_num)

private lemma one_add_I_mul_omega :
    (1 + Complex.I) * omegaToeplitz = ((Real.sqrt 2 : ℝ) : ℂ) := by
  unfold omegaToeplitz
  rw [mul_div_assoc', one_add_I_mul_one_sub_I, ← sqrt2_complex_sq]
  exact mul_div_cancel_right₀ ((Real.sqrt 2 : ℝ) : ℂ) sqrt2_complex_ne_zero

private lemma star_omega_mul_one_sub_I :
    star omegaToeplitz * (1 - Complex.I) = ((Real.sqrt 2 : ℝ) : ℂ) := by
  rw [star_omegaToeplitz]
  rw [div_mul_eq_mul_div, one_add_I_mul_one_sub_I, ← sqrt2_complex_sq]
  exact mul_div_cancel_right₀ ((Real.sqrt 2 : ℝ) : ℂ) sqrt2_complex_ne_zero

private lemma rankOneGauge_conjTranspose (M : ℕ) :
    (rankOneGauge M)ᴴ = Matrix.diagonal (fun k : Fin M => star (omegaToeplitz ^ (k : ℕ))) := by
  ext i j
  by_cases hij : i = j
  · subst hij
    simp [rankOneGauge]
  · simp [rankOneGauge, hij, eq_comm]

/-- Unitarity of the Toeplitz gauge matrix: `Dᴴ * D = 1`. -/
theorem rankOne_toeplitz_unitary (M : ℕ) :
    (rankOneGauge M)ᴴ * rankOneGauge M = 1 := by
  rw [rankOneGauge_conjTranspose, rankOneGauge, Matrix.diagonal_mul_diagonal]
  ext j k
  by_cases hjk : j = k
  · subst hjk
    simp only [Matrix.diagonal_apply_eq, Matrix.one_apply_eq]
    rw [star_pow, ← mul_pow, star_omega_mul_omega, one_pow]
  · simp [hjk]

/-- Exact gauge equivalence between rank-1 `S = {2}` and the real tridiagonal Toeplitz chain
with constant hopping `√2`. -/
theorem rankOne_toeplitz_gauge (M : ℕ) (j k : Fin M) :
    ((rankOneGauge M)ᴴ * rankOneAdj M * rankOneGauge M) j k =
      if j.1 + 1 = k.1 ∨ k.1 + 1 = j.1 then ((Real.sqrt 2 : ℝ) : ℂ) else 0 := by
  have h_entry :
      ((rankOneGauge M)ᴴ * rankOneAdj M * rankOneGauge M) j k =
        star (omegaToeplitz ^ (j : ℕ)) * rankOneAdj M j k * omegaToeplitz ^ (k : ℕ) := by
    rw [rankOneGauge_conjTranspose, rankOneGauge, Matrix.mul_diagonal, Matrix.diagonal_mul]
  rw [h_entry]
  unfold rankOneAdj
  simp only [Matrix.of_apply]
  by_cases hjk : j.1 + 1 = k.1
  · rw [if_pos hjk, if_pos (Or.inl hjk), ← hjk, pow_succ, star_pow]
    calc
      (star omegaToeplitz) ^ (j : ℕ) * (1 + Complex.I) * (omegaToeplitz ^ (j : ℕ) * omegaToeplitz)
          = ((star omegaToeplitz) ^ (j : ℕ) * omegaToeplitz ^ (j : ℕ)) *
              ((1 + Complex.I) * omegaToeplitz) := by ring
      _ = 1 * ((Real.sqrt 2 : ℝ) : ℂ) := by
            rw [← mul_pow, star_omega_mul_omega, one_pow, one_add_I_mul_omega]
      _ = ((Real.sqrt 2 : ℝ) : ℂ) := one_mul _
  · by_cases hkj : k.1 + 1 = j.1
    · rw [if_neg hjk, if_pos hkj, if_pos (Or.inr hkj), ← hkj, star_pow, pow_succ]
      calc
        ((star omegaToeplitz) ^ (k : ℕ) * star omegaToeplitz) * (1 - Complex.I) *
            omegaToeplitz ^ (k : ℕ)
            = ((star omegaToeplitz) ^ (k : ℕ) * omegaToeplitz ^ (k : ℕ)) *
                (star omegaToeplitz * (1 - Complex.I)) := by ring
        _ = 1 * ((Real.sqrt 2 : ℝ) : ℂ) := by
              rw [← mul_pow, star_omega_mul_omega, one_pow, star_omega_mul_one_sub_I]
        _ = ((Real.sqrt 2 : ℝ) : ℂ) := one_mul _
    · rw [if_neg hjk, if_neg hkj, if_neg (fun h => h.elim hjk hkj)]
      simp

end RankOneToeplitz

/-! ### Section 2: Equal-Norm 2D Beurling Hexagonal Lattice Identity -/

section IsoscelesPlanar

/-- Planar generators `e₁, e₂` and equal-norm order-successor chord `wIso = (1, -1)`. -/
def e1Iso : ℤ × ℤ := (1, 0)
def e2Iso : ℤ × ℤ := (0, 1)
def wIso : ℤ × ℤ := (1, -1)

/-- Exact planar cycle relation `e₁ - e₂ - wIso = (0, 0)`. -/
theorem isosceles_planar_relation : e1Iso - e2Iso - wIso = (0, 0) := by
  ext <;> simp [e1Iso, e2Iso, wIso]

private lemma zabs_ite (x : ℤ) : |x| = if 0 ≤ x then x else -x := by
  by_cases h : 0 ≤ x
  · simp [abs_of_nonneg h, h]
  · simp [abs_of_nonpos (by omega : x ≤ 0), h]

private lemma zabs_le_iff (x n : ℤ) : |x| ≤ n ↔ -n ≤ x ∧ x ≤ n := abs_le

/-- Finite radius-`R` L1-ball in `ℤ³`. -/
noncomputable def l1Ball3 (R : ℕ) : Finset (ℤ × ℤ × ℤ) :=
  (Finset.Icc (-(R : ℤ)) R ×ˢ Finset.Icc (-(R : ℤ)) R ×ˢ Finset.Icc (-(R : ℤ)) R).filter
    (fun c => |c.1| + |c.2.1| + |c.2.2| ≤ (R : ℤ))

/-- Linear step map `c₁ e₁ + c₂ e₂ + c₃ wIso` in `ℤ²`. -/
def isoMap (c : ℤ × ℤ × ℤ) : ℤ × ℤ :=
  (c.1 + c.2.2, c.2.1 - c.2.2)

/-- Radius-`R` hexagonal ball `{ (a, b) | |a| + |b| + |a + b| ≤ 2 R }`. -/
noncomputable def hexBall (R : ℕ) : Finset (ℤ × ℤ) :=
  (Finset.Icc (-(R : ℤ)) R ×ˢ Finset.Icc (-(R : ℤ)) R).filter
    (fun p => |p.1| + |p.2| + |p.1 + p.2| ≤ 2 * (R : ℤ))

private lemma mem_l1Ball3 {R : ℕ} {c : ℤ × ℤ × ℤ} :
    c ∈ l1Ball3 R ↔ |c.1| + |c.2.1| + |c.2.2| ≤ (R : ℤ) := by
  unfold l1Ball3
  simp only [Finset.mem_filter, Finset.mem_product, Finset.mem_Icc]
  constructor
  · intro h; exact h.2
  · intro h
    have h1 := zabs_ite c.1
    have h2 := zabs_ite c.2.1
    have h3 := zabs_ite c.2.2
    refine ⟨⟨?_, ?_, ?_⟩, h⟩ <;> omega

private lemma mem_hexBall {R : ℕ} {p : ℤ × ℤ} :
    p ∈ hexBall R ↔ |p.1| + |p.2| + |p.1 + p.2| ≤ 2 * (R : ℤ) := by
  unfold hexBall
  simp only [Finset.mem_filter, Finset.mem_product, Finset.mem_Icc]
  constructor
  · intro h; exact h.2
  · intro h
    have h1 := zabs_ite p.1
    have h2 := zabs_ite p.2
    have h3 := zabs_ite (p.1 + p.2)
    refine ⟨⟨?_, ?_⟩, h⟩ <;> omega

private lemma median_l1_identity (a b : ℤ) :
    let m : ℤ := max (min 0 a) (min (max 0 a) (-b))
    2 * (|a - m| + |b + m| + |m|) = |a| + |b| + |a + b| := by
  dsimp only
  generalize hm_def : max (min 0 a) (min (max 0 a) (-b)) = m
  simp only [max_def, min_def] at hm_def
  have h1 := zabs_ite (a - m)
  have h2 := zabs_ite (b + m)
  have h3 := zabs_ite m
  have h4 := zabs_ite a
  have h5 := zabs_ite b
  have h6 := zabs_ite (a + b)
  split_ifs at hm_def <;> omega

/-- The image of the 3D L1-ball `l1Ball3 R` under `(e₁, e₂, wIso)` is identically `hexBall R`. -/
theorem isosceles_ball_eq_hexBall (R : ℕ) :
    (l1Ball3 R).image isoMap = hexBall R := by
  ext ⟨a, b⟩
  rw [Finset.mem_image, mem_hexBall]
  dsimp only
  constructor
  · rintro ⟨c, hc, hmap⟩
    rw [mem_l1Ball3] at hc
    unfold isoMap at hmap
    have ha : c.1 + c.2.2 = a := congrArg Prod.fst hmap
    have hb : c.2.1 - c.2.2 = b := congrArg Prod.snd hmap
    have hbd1 : |a| ≤ |c.1| + |c.2.2| := by rw [← ha]; exact abs_add_le c.1 c.2.2
    have hbd2 : |b| ≤ |c.2.1| + |c.2.2| := by rw [← hb]; exact abs_sub c.2.1 c.2.2
    have hbd3 : |a + b| ≤ |c.1| + |c.2.1| := by
      rw [show a + b = c.1 + c.2.1 by omega]
      exact abs_add_le c.1 c.2.1
    omega
  · intro hab
    let m : ℤ := max (min 0 a) (min (max 0 a) (-b))
    refine ⟨(a - m, b + m, m), ?_, ?_⟩
    · rw [mem_l1Ball3]
      dsimp only
      have hid := median_l1_identity a b
      dsimp only [m] at hid ⊢
      omega
    · simp [isoMap]

private def hexRingPoint (k : ℕ) (s : Fin 6) (t : Fin k) : ℤ × ℤ :=
  match s with
  | ⟨0, _⟩ => ((k : ℤ) - t.1, t.1)
  | ⟨1, _⟩ => (-(t.1 : ℤ), (k : ℤ))
  | ⟨2, _⟩ => (-(k : ℤ), (k : ℤ) - t.1)
  | ⟨3, _⟩ => (-((k : ℤ) - t.1), -(t.1 : ℤ))
  | ⟨4, _⟩ => ((t.1 : ℤ), -(k : ℤ))
  | ⟨5, _⟩ => ((k : ℤ), -((k : ℤ) - t.1))

private lemma hexRingPoint_sum {k : ℕ} (s : Fin 6) (t : Fin k) :
    let p := hexRingPoint k s t
    |p.1| + |p.2| + |p.1 + p.2| = 2 * (k : ℤ) := by
  have htk : (t.1 : ℤ) < k := Int.ofNat_lt.mpr t.isLt
  fin_cases s <;> dsimp [hexRingPoint] <;>
    simp only [zabs_ite] <;> split_ifs <;> omega

private lemma hexRingPoint_inj {k : ℕ} :
    Function.Injective (fun st : Fin 6 × Fin k => hexRingPoint k st.1 st.2) := by
  rintro ⟨s₁, t₁⟩ ⟨s₂, t₂⟩ h
  have ht1 : (t₁.1 : ℤ) < k := Int.ofNat_lt.mpr t₁.isLt
  have ht2 : (t₂.1 : ℤ) < k := Int.ofNat_lt.mpr t₂.isLt
  have hx := congrArg Prod.fst h
  have hy := congrArg Prod.snd h
  fin_cases s₁ <;> fin_cases s₂ <;> dsimp [hexRingPoint] at hx hy <;>
    first
    | omega
    | (have hteq : t₁ = t₂ := Fin.ext (by omega); subst hteq; rfl)

private lemma hexRing_equiv_image (k : ℕ) (hk : 1 ≤ k) :
    hexBall k \ hexBall (k - 1) =
      (Finset.univ : Finset (Fin 6 × Fin k)).image (fun st => hexRingPoint k st.1 st.2) := by
  ext ⟨a, b⟩
  rw [Finset.mem_sdiff, mem_hexBall, mem_hexBall, Finset.mem_image]
  dsimp only
  have ha_ite := zabs_ite a
  have hb_ite := zabs_ite b
  have hab_ite := zabs_ite (a + b)
  constructor
  · rintro ⟨hle, hgt⟩
    have heq : |a| + |b| + |a + b| = 2 * (k : ℤ) := by omega
    by_cases h1 : 0 < a ∧ 0 ≤ b
    · have ht : b.toNat < k := by omega
      refine ⟨(0, ⟨b.toNat, ht⟩), Finset.mem_univ _, ?_⟩
      dsimp [hexRingPoint]
      ext <;> omega
    · by_cases h2 : a ≤ 0 ∧ 0 < b ∧ 0 < a + b
      · have ht : (-a).toNat < k := by omega
        refine ⟨(1, ⟨(-a).toNat, ht⟩), Finset.mem_univ _, ?_⟩
        dsimp [hexRingPoint]
        ext <;> omega
      · by_cases h3 : a ≤ 0 ∧ 0 < b ∧ a + b ≤ 0
        · have ht : (k - b).toNat < k := by omega
          refine ⟨(2, ⟨(k - b).toNat, ht⟩), Finset.mem_univ _, ?_⟩
          dsimp [hexRingPoint]
          ext <;> omega
        · by_cases h4 : a < 0 ∧ b ≤ 0
          · have ht : (-b).toNat < k := by omega
            refine ⟨(3, ⟨(-b).toNat, ht⟩), Finset.mem_univ _, ?_⟩
            dsimp [hexRingPoint]
            ext <;> omega
          · by_cases h5 : 0 ≤ a ∧ b < 0 ∧ a + b < 0
            · have ht : a.toNat < k := by omega
              refine ⟨(4, ⟨a.toNat, ht⟩), Finset.mem_univ _, ?_⟩
              dsimp [hexRingPoint]
              ext <;> omega
            · have ha_pos : 0 < a := by omega
              have hb_neg : b < 0 := by omega
              have ht : (k + b).toNat < k := by omega
              refine ⟨(5, ⟨(k + b).toNat, ht⟩), Finset.mem_univ _, ?_⟩
              dsimp [hexRingPoint]
              ext <;> omega
  · rintro ⟨⟨s, t⟩, _, hst⟩
    have hs := hexRingPoint_sum s t
    dsimp only at hs
    rw [hst] at hs
    dsimp only at hs
    omega

/-- Exact centered hexagonal cardinality: `|(hexBall R)| = 1 + 3 * R * (R + 1)`. -/
theorem card_hexBall (R : ℕ) : (hexBall R).card = 1 + 3 * R * (R + 1) := by
  induction R with
  | zero =>
    have h0 : hexBall 0 = {(0, 0)} := by
      ext ⟨a, b⟩
      rw [mem_hexBall, Finset.mem_singleton]
      dsimp only
      have ha := zabs_ite a
      have hb := zabs_ite b
      have hab := zabs_ite (a + b)
      constructor
      · intro h; ext <;> omega
      · intro h; rcases Prod.ext_iff.mp h with ⟨rfl, rfl⟩; norm_num
    rw [h0, Finset.card_singleton]
  | succ R ih =>
    have hsub : hexBall R ⊆ hexBall (R + 1) := by
      intro p hp
      rw [mem_hexBall] at hp ⊢
      omega
    have hsdiff : hexBall (R + 1) \ hexBall R =
        (Finset.univ : Finset (Fin 6 × Fin (R + 1))).image
          (fun st => hexRingPoint (R + 1) st.1 st.2) := by
      simpa using hexRing_equiv_image (R + 1) (by omega)
    have hcard_shell : (hexBall (R + 1) \ hexBall R).card = 6 * (R + 1) := by
      rw [hsdiff, Finset.card_image_of_injective _ hexRingPoint_inj, Finset.card_univ,
        Fintype.card_prod, Fintype.card_fin, Fintype.card_fin]
    have hsplit : (hexBall (R + 1)).card =
        (hexBall (R + 1) \ hexBall R).card + (hexBall R).card := by
      have := Finset.card_sdiff_add_card_eq_card hsub
      omega
    rw [hsplit, hcard_shell, ih]
    ring

/-- Exact quadratic volume bound on the equal-norm 2D Beurling ball (`d_growth = 2`). -/
theorem isosceles_ball_card_le (R : ℕ) :
    ((l1Ball3 R).image isoMap).card ≤ 1 + 3 * R * (R + 1) := by
  rw [isosceles_ball_eq_hexBall, card_hexBall]

end IsoscelesPlanar

/-! ### Section 3: Diophantine Chord Octahedral Injection -/

section DiophantineChord

/-- Local linearized chart map `(c₁ - c₃ a, c₂ + c₃ b)` for chord `w = (-a, b)`. -/
def chordMap (a b : ℕ) (c : ℤ × ℤ × ℤ) : ℤ × ℤ :=
  (c.1 - c.2.2 * (a : ℤ), c.2.1 + c.2.2 * (b : ℤ))

/-- Whenever `0 < a`, `0 < b`, and `2 * R < a + b`, the 3D L1-ball of radius `R` injects
strictly into `ℤ²` under `(e₁, e₂, (-a, b))`. -/
theorem diophantine_chord_octahedral_inj (a b R : ℕ)
    (_ha : 0 < a) (_hb : 0 < b) (hgap : 2 * R < a + b) :
    Set.InjOn (chordMap a b) (l1Ball3 R : Set (ℤ × ℤ × ℤ)) := by
  intro c hc d hd hcd
  rw [Finset.mem_coe, mem_l1Ball3] at hc hd
  unfold chordMap at hcd
  have h1 : c.1 - c.2.2 * (a : ℤ) = d.1 - d.2.2 * (a : ℤ) := congrArg Prod.fst hcd
  have h2 : c.2.1 + c.2.2 * (b : ℤ) = d.2.1 + d.2.2 * (b : ℤ) := congrArg Prod.snd hcd
  have h_c1 := zabs_ite c.1
  have h_c2 := zabs_ite c.2.1
  have h_c3 := zabs_ite c.2.2
  have h_d1 := zabs_ite d.1
  have h_d2 := zabs_ite d.2.1
  have h_d3 := zabs_ite d.2.2
  have h_cd1 := zabs_ite (c.1 - d.1)
  have h_cd2 := zabs_ite (c.2.1 - d.2.1)
  have h_cd3 := zabs_ite (c.2.2 - d.2.2)
  have hd3_zero : c.2.2 - d.2.2 = 0 := by
    by_contra hnz
    have hpos : (1 : ℤ) ≤ |c.2.2 - d.2.2| := by omega
    have hnonneg : (0 : ℤ) ≤ (a : ℤ) + (b : ℤ) := by omega
    have hmul : (a : ℤ) + (b : ℤ) ≤ |c.2.2 - d.2.2| * ((a : ℤ) + (b : ℤ)) :=
      le_mul_of_one_le_left hnonneg hpos
    have ha0 : |(a : ℤ)| = (a : ℤ) := abs_of_nonneg (by omega)
    have hb0 : |(b : ℤ)| = (b : ℤ) := abs_of_nonneg (by omega)
    have heq1 : (c.2.2 - d.2.2) * (a : ℤ) = c.1 - d.1 := by linear_combination -h1
    have hmul_abs : |c.2.2 - d.2.2| * ((a : ℤ) + (b : ℤ)) =
        |c.1 - d.1| + |c.2.1 - d.2.1| := by
      calc
        |c.2.2 - d.2.2| * ((a : ℤ) + (b : ℤ))
            = |c.2.2 - d.2.2| * |(a : ℤ)| + |c.2.2 - d.2.2| * |(b : ℤ)| := by
              rw [ha0, hb0]; ring
        _ = |(c.2.2 - d.2.2) * (a : ℤ)| + |(c.2.2 - d.2.2) * (b : ℤ)| := by
              rw [← abs_mul, ← abs_mul]
        _ = |c.1 - d.1| + |c.2.1 - d.2.1| := by
              have hb' : (c.2.2 - d.2.2) * (b : ℤ) = -(c.2.1 - d.2.1) := by
                linear_combination h2
              rw [heq1, hb', abs_neg]
    have hsum_bd : (a : ℤ) + (b : ℤ) ≤ |c.1 - d.1| + |c.2.1 - d.2.1| := hmul_abs ▸ hmul
    omega
  have hc3_eq : c.2.2 = d.2.2 := by omega
  have h1' : c.1 = d.1 := by rw [hc3_eq] at h1; omega
  have h2' : c.2.1 = d.2.1 := by rw [hc3_eq] at h2; omega
  ext <;> [exact h1'; exact h2'; exact hc3_eq]

/-- Immediate cardinality corollary: full 3D octahedral ball cardinality is preserved in `ℤ²`. -/
theorem card_diophantine_chord_ball (a b R : ℕ)
    (ha : 0 < a) (hb : 0 < b) (hgap : 2 * R < a + b) :
    ((l1Ball3 R).image (chordMap a b)).card = (l1Ball3 R).card := by
  exact Finset.card_image_of_injOn (diophantine_chord_octahedral_inj a b R ha hb hgap)

end DiophantineChord

/-! ### Section 4: Exact `{2, 3}` Exterior Boundary Identity -/

section TwoPrimeBoundary

/-- Decidable predicate for `{2, 3}`-smooth integers. -/
def IsSmooth23 (n : ℕ) : Prop :=
  ∃ a ≤ n, ∃ b ≤ n, n = 2 ^ a * 3 ^ b

instance (n : ℕ) : Decidable (IsSmooth23 n) :=
  inferInstanceAs (Decidable (∃ a ≤ n, ∃ b ≤ n, n = 2 ^ a * 3 ^ b))

private lemma isSmooth23_iff_unbounded {n : ℕ} :
    IsSmooth23 n ↔ ∃ a b : ℕ, n = 2 ^ a * 3 ^ b := by
  constructor
  · rintro ⟨a, _, b, _, h⟩
    exact ⟨a, b, h⟩
  · rintro ⟨a, b, h⟩
    refine ⟨a, ?_, b, ?_, h⟩
    · have ha1 : a ≤ 2 ^ a := (Nat.lt_pow_self (by norm_num : 1 < 2)).le
      have hb1 : 1 ≤ 3 ^ b := Nat.one_le_pow b 3 (by norm_num)
      calc
        a ≤ 2 ^ a := ha1
        _ = 2 ^ a * 1 := (Nat.mul_one _).symm
        _ ≤ 2 ^ a * 3 ^ b := Nat.mul_le_mul_left _ hb1
        _ = n := h.symm
    · have hb1 : b ≤ 3 ^ b := (Nat.lt_pow_self (by norm_num : 1 < 3)).le
      have ha1 : 1 ≤ 2 ^ a := Nat.one_le_pow a 2 (by norm_num)
      calc
        b ≤ 3 ^ b := hb1
        _ = 1 * 3 ^ b := (Nat.one_mul _).symm
        _ ≤ 2 ^ a * 3 ^ b := Nat.mul_le_mul_right _ ha1
        _ = n := h.symm

/-- Interior `{2, 3}`-smooth integers `≤ X`. -/
def R23 (X : ℕ) : Finset ℕ :=
  (Finset.Icc 1 X).filter IsSmooth23

/-- Multiplicative boundary `∂_mult R_X({2, 3})` = `{x ∈ R_X | 3x > X}` (since `p_max = 3`). -/
def dR23 (X : ℕ) : Finset ℕ :=
  (R23 X).filter (fun x => X < 3 * x)

/-- Exterior cut-adjacent boundary `∂_mult E_X({2, 3})` = `{y ∈ (X, 3X] | ∃ x ∈ R_X, y = 2x ∨ y = 3x}`. -/
def dE23 (X : ℕ) : Finset ℕ :=
  (Finset.Icc (X + 1) (3 * X)).filter (fun y => ∃ x ∈ R23 X, y = 2 * x ∨ y = 3 * x)

/-- Uniqueness & existence of a pure power of `2` in `(X, 2X]`. -/
theorem twoPrime_unique_powTwo_in_extBoundary (X : ℕ) (hX : 1 ≤ X) :
    ∃! a : ℕ, X < 2 ^ a ∧ 2 ^ a ≤ 2 * X := by
  refine ⟨Nat.log 2 X + 1, ⟨?_, ?_⟩, ?_⟩
  · exact Nat.lt_pow_succ_log_self (by norm_num : 1 < 2) X
  · rw [pow_succ']
    exact Nat.mul_le_mul_left 2 (Nat.pow_log_le_self 2 (by omega))
  · intro a ⟨hlt, hle⟩
    by_contra hne
    rcases lt_or_gt_of_ne hne with hlt_a | hgt_a
    · have ha1 : a ≤ Nat.log 2 X := by omega
      have hpow : 2 ^ a ≤ 2 ^ Nat.log 2 X := Nat.pow_le_pow_right (by norm_num) ha1
      have hlog : 2 ^ Nat.log 2 X ≤ X := Nat.pow_log_le_self 2 (by omega)
      omega
    · have ha1 : Nat.log 2 X + 2 ≤ a := by omega
      have hpow : 2 ^ (Nat.log 2 X + 2) ≤ 2 ^ a := Nat.pow_le_pow_right (by norm_num) ha1
      have hsucc : X + 1 ≤ 2 ^ (Nat.log 2 X + 1) :=
        Nat.lt_pow_succ_log_self (by norm_num : 1 < 2) X
      have hmul : 2 * (X + 1) ≤ 2 ^ (Nat.log 2 X + 2) := by
        rw [show Nat.log 2 X + 2 = (Nat.log 2 X + 1) + 1 by ring, pow_succ']
        exact Nat.mul_le_mul_left 2 hsucc
      omega

private lemma pow_two_not_dvd_by_three (k : ℕ) : ¬ (3 ∣ 2 ^ k) := by
  intro hd
  have hp : Nat.Prime 3 := by norm_num
  have h2 := hp.dvd_of_dvd_pow hd
  omega

/-- Exact identity `|∂_mult E_X({2, 3})| = |∂_mult R_X({2, 3})| + 1` for every `X ≥ 1`. -/
theorem card_twoPrime_extBoundary_eq_add_one (X : ℕ) (hX : 1 ≤ X) :
    (dE23 X).card = (dR23 X).card + 1 := by
  set a0 : ℕ := Nat.log 2 X + 1
  have ha0_lt : X < 2 ^ a0 := Nat.lt_pow_succ_log_self (by norm_num : 1 < 2) X
  have ha0_le : 2 ^ a0 ≤ 2 * X := by
    simpa [a0, pow_succ'] using Nat.mul_le_mul_left 2 (Nat.pow_log_le_self 2 (by omega))
  have ha0_pred_le : 2 ^ (a0 - 1) ≤ X := by
    simpa [a0] using Nat.pow_log_le_self 2 (by omega)
  have ha0_pow_split : 2 ^ a0 = 2 * 2 ^ (a0 - 1) := by
    have : a0 = (a0 - 1) + 1 := by simp [a0]
    conv_lhs => rw [this, pow_succ']
  have hset : dE23 X = insert (2 ^ a0) ((dR23 X).image (fun x => 3 * x)) := by
    ext y
    rw [Finset.mem_insert, Finset.mem_image]
    unfold dE23 dR23 R23
    simp only [Finset.mem_filter, Finset.mem_Icc]
    constructor
    · rintro ⟨⟨hy1, hy2⟩, ⟨x, ⟨⟨hx1, hx2⟩, hsm⟩, hy_eq⟩⟩
      rcases hy_eq with rfl | rfl
      · rw [isSmooth23_iff_unbounded] at hsm
        rcases hsm with ⟨a, b, rfl⟩
        cases b with
        | zero =>
          left
          simp only [pow_zero, mul_one] at hy1 hx2 ⊢
          have hpow2 : 2 * 2 ^ a = 2 ^ (a + 1) := by ring
          rw [hpow2] at hy1 ⊢
          have hle2 : 2 ^ (a + 1) ≤ 2 * X := by omega
          have huniq := (twoPrime_unique_powTwo_in_extBoundary X hX).unique
            ⟨by omega, hle2⟩ ⟨ha0_lt, ha0_le⟩
          rw [huniq]
        | succ b' =>
          right
          refine ⟨2 ^ (a + 1) * 3 ^ b', ⟨⟨⟨?_, ?_⟩, ?_⟩, ?_⟩, ?_⟩
          · exact Nat.mul_pos (Nat.one_le_pow _ 2 (by norm_num)) (Nat.one_le_pow _ 3 (by norm_num))
          · have : 2 ^ (a + 1) * 3 ^ b' ≤ 2 ^ a * 3 ^ (b' + 1) := by
              have h1 : 2 ^ (a + 1) * 3 ^ b' = (2 ^ a * 3 ^ b') * 2 := by ring
              have h2 : 2 ^ a * 3 ^ (b' + 1) = (2 ^ a * 3 ^ b') * 3 := by ring
              omega
            omega
          · rw [isSmooth23_iff_unbounded]
            exact ⟨a + 1, b', rfl⟩
          · have hmul3 : 3 * (2 ^ (a + 1) * 3 ^ b') = 2 * (2 ^ a * 3 ^ (b' + 1)) := by ring
            omega
          · ring
      · right
        refine ⟨x, ⟨⟨⟨hx1, hx2⟩, hsm⟩, by omega⟩, rfl⟩
    · rintro (rfl | ⟨x, ⟨⟨⟨hx1, hx2⟩, hsm⟩, hgt⟩, rfl⟩)
      · refine ⟨⟨by omega, by omega⟩, ⟨2 ^ (a0 - 1), ⟨⟨?_, ha0_pred_le⟩, ?_⟩, Or.inl ?_⟩⟩
        · exact Nat.one_le_pow _ 2 (by norm_num)
        · rw [isSmooth23_iff_unbounded]
          exact ⟨a0 - 1, 0, by simp⟩
        · exact ha0_pow_split
      · exact ⟨⟨by omega, by omega⟩, ⟨x, ⟨⟨hx1, hx2⟩, hsm⟩, Or.inr rfl⟩⟩
  have hnotmem : 2 ^ a0 ∉ (dR23 X).image (fun x => 3 * x) := by
    rw [Finset.mem_image]
    rintro ⟨x, _, hx⟩
    exact pow_two_not_dvd_by_three a0 ⟨x, hx.symm⟩
  have hinj : Function.Injective (fun x : ℕ => 3 * x) := fun _ _ h => by
    dsimp only at h
    omega
  rw [hset, Finset.card_insert_of_notMem hnotmem, Finset.card_image_of_injective _ hinj]

end TwoPrimeBoundary

/-! ### Section 5: Bulk Carry-Defect Drop-Prime Upper Bound -/

section CarryDefectBound

open Classical in
/-- Predicate that `n ≥ 1` has all prime factors in `S`. -/
def IsPrimeSmooth (S : Finset ℕ) (n : ℕ) : Prop :=
  1 ≤ n ∧ ∀ q : ℕ, Nat.Prime q → q ∣ n → q ∈ S

private lemma isPrimeSmooth_of_dvd {S : Finset ℕ} {a b : ℕ}
    (ha : 1 ≤ a) (hdvd : a ∣ b) (hb : IsPrimeSmooth S b) : IsPrimeSmooth S a := by
  refine ⟨ha, fun q hq hqa => hb.2 q hq (dvd_trans hqa hdvd)⟩

private lemma not_dvd_of_interleave {M : ℕ} {S : Finset ℕ} {p : ℕ} (hp : Nat.Prime p)
    (x : Fin (M + 1) → ℕ) (hx : StrictMono x) (_hs : ∀ i, IsPrimeSmooth S (x i))
    (hprefix : ∀ z, IsPrimeSmooth S z → z ≤ x (Fin.last M) → ∃ i, x i = z)
    (k : Fin M) {y : ℕ} (hy : IsPrimeSmooth S y)
    (hlo : x k.castSucc * p < y) (hhi : y < x k.succ * p) : ¬ (p ∣ y) := by
  rintro ⟨z, rfl⟩
  have hz1 : 1 ≤ z := by
    by_contra hz0
    have : z = 0 := by omega
    rw [this, mul_zero] at hlo
    omega
  have hz_sm : IsPrimeSmooth S z := isPrimeSmooth_of_dvd hz1 ⟨p, mul_comm p z⟩ hy
  have hp_pos : 0 < p := hp.pos
  have hz_lt_succ : z < x k.succ := by
    rw [mul_comm (x k.succ) p] at hhi
    exact Nat.lt_of_mul_lt_mul_left hhi
  have hz_le_last : z ≤ x (Fin.last M) := by
    have hsucc_le : x k.succ ≤ x (Fin.last M) := hx.monotone (Fin.le_last _)
    omega
  rcases hprefix z hz_sm hz_le_last with ⟨i, rfl⟩
  have hlo' : x k.castSucc < x i := by
    rw [mul_comm (x k.castSucc) p] at hlo
    exact Nat.lt_of_mul_lt_mul_left hlo
  have hki1 : k.1 < i.1 := Fin.lt_def.mp (hx.lt_iff_lt.mp hlo')
  have hki2 : i.1 < k.1 + 1 := Fin.lt_def.mp (hx.lt_iff_lt.mp hz_lt_succ)
  omega

open Classical in
/-- Every bulk carry defect index `k : Fin M` for prime `p ∈ S` maps injectively into the
`(S \ {p})`-integers up to `p * x (Fin.last M)`. -/
theorem carryDefect_inj_dropPrime {M : ℕ} (S : Finset ℕ) (p : ℕ) (_hpS : p ∈ S)
    (hp : Nat.Prime p) (x : Fin (M + 1) → ℕ) (hx : StrictMono x)
    (hs : ∀ i, IsPrimeSmooth S (x i))
    (hprefix : ∀ z, IsPrimeSmooth S z → z ≤ x (Fin.last M) → ∃ i, x i = z) :
    (Finset.univ.filter (fun k : Fin M => ∃ y, IsPrimeSmooth S y ∧ x k.castSucc * p < y ∧ y < x k.succ * p)).card ≤
      ((Finset.Icc 1 (p * x (Fin.last M))).filter (fun y => IsPrimeSmooth (S.erase p) y)).card := by
  let defectSet := Finset.univ.filter (fun k : Fin M =>
    ∃ y, IsPrimeSmooth S y ∧ x k.castSucc * p < y ∧ y < x k.succ * p)
  let f : Fin M → ℕ := fun k =>
    if hk : k ∈ defectSet then Classical.choose ((Finset.mem_filter.mp hk).2) else 0
  refine Finset.card_le_card_of_injOn f ?_ ?_
  · intro k hk
    have hfk : f k = Classical.choose ((Finset.mem_filter.mp hk).2) := dif_pos hk
    have hy_spec : IsPrimeSmooth S (f k) ∧ x k.castSucc * p < f k ∧ f k < x k.succ * p := by
      rw [hfk]
      exact Classical.choose_spec ((Finset.mem_filter.mp hk).2)
    have hndvd := not_dvd_of_interleave hp x hx hs hprefix k hy_spec.1 hy_spec.2.1 hy_spec.2.2
    rw [Finset.mem_coe, Finset.mem_filter, Finset.mem_Icc]
    refine ⟨⟨hy_spec.1.1, ?_⟩, ⟨hy_spec.1.1, fun q hq hqy => ?_⟩⟩
    · have hsucc_le : x k.succ ≤ x (Fin.last M) := hx.monotone (Fin.le_last _)
      have hmul : x k.succ * p ≤ p * x (Fin.last M) := by
        rw [mul_comm p (x (Fin.last M))]
        exact Nat.mul_le_mul_right p hsucc_le
      exact le_trans (le_of_lt hy_spec.2.2) hmul
    · rw [Finset.mem_erase]
      exact ⟨fun hqp => by subst hqp; exact hndvd hqy, hy_spec.1.2 q hq hqy⟩
  · intro k₁ hk₁ k₂ hk₂ heq
    rw [Finset.mem_coe] at hk₁ hk₂
    have hfk1 : f k₁ = Classical.choose ((Finset.mem_filter.mp hk₁).2) := dif_pos hk₁
    have hfk2 : f k₂ = Classical.choose ((Finset.mem_filter.mp hk₂).2) := dif_pos hk₂
    have hs1 : IsPrimeSmooth S (f k₁) ∧ x k₁.castSucc * p < f k₁ ∧ f k₁ < x k₁.succ * p := by
      rw [hfk1]; exact Classical.choose_spec ((Finset.mem_filter.mp hk₁).2)
    have hs2 : IsPrimeSmooth S (f k₂) ∧ x k₂.castSucc * p < f k₂ ∧ f k₂ < x k₂.succ * p := by
      rw [hfk2]; exact Classical.choose_spec ((Finset.mem_filter.mp hk₂).2)
    by_contra hne
    rcases lt_or_gt_of_ne hne with h12 | h21
    · have hsc : k₁.succ ≤ k₂.castSucc := Fin.lt_def.mp h12
      have hmul : x k₁.succ * p ≤ x k₂.castSucc * p := Nat.mul_le_mul_right p (hx.monotone hsc)
      have hlt_y : f k₁ < f k₂ := lt_of_lt_of_le hs1.2.2 hmul |>.trans hs2.2.1
      omega
    · have hsc : k₂.succ ≤ k₁.castSucc := Fin.lt_def.mp h21
      have hmul : x k₂.succ * p ≤ x k₁.castSucc * p := Nat.mul_le_mul_right p (hx.monotone hsc)
      have hlt_y : f k₂ < f k₁ := lt_of_lt_of_le hs2.2.2 hmul |>.trans hs1.2.1
      omega

end CarryDefectBound

end IncommensurateCut.NTCarry
