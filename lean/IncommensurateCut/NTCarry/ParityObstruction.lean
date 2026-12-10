import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.CombinatorialHodge
import IncommensurateCut.Conjecture4.UniformCoverDivergence
import IncommensurateCut.Conjecture4.PoleMechanism
import IncommensurateCut.Conjecture4.ChiralTriangleFlux
import IncommensurateCut.NTCarry.CarryScrambling
import Mathlib.NumberTheory.ArithmeticFunction.Moebius
import Mathlib.Data.Nat.Squarefree
import Mathlib.LinearAlgebra.Matrix.Determinant.Basic

/-!
# Selberg Sieve Parity & Čech–Bianchi Obstruction (NT Conjecture 3)

Formalizes the exact algebraic, gauge-theoretic, and combinatorial mechanisms underlying
Conjecture 3 (Čech–Wilson curvature vs. 2-point bilinear sieve blindness and Liouville parity):

1. **All-Rank 1-Body & 2-Body Pair-Cluster Exactness (`Group 1`)**:
   - `allRank_oneBody_cechFlux_eq_zero`: Every diagonal 1-body eigenmode triple `(j, j, j)` has
     vanishing Čech–Wilson flux.
   - `allRank_pairCluster_trace_eq`: Exact reduction of the `C(M, 2)` 2-body pair-cluster flux
     to `Im Tr(Q(P_a) P_c G P_b + Q(P_b) P_a G P_c + Q(P_c) P_b G P_a)`.
   - `cechFlux_eq_pairCluster_add_threeBody`: Exact decomposition `Φ = Φ^{(2)} + Φ^{(3)}`.
   - `allRank_uniform_pairCluster_is_exact` & `allRank_uniform_pairCluster_bianchi_eq_zero`:
     Under patch-independent 1-point expectations `Re⟨u_j|P_t|u_j⟩ = c_j`, `Φ^{(2)} ∈ im(d₁)`
     is an exact Čech 1-coboundary and `d₂ Φ = d₂ Φ^{(3)}` isolates the pure 3-body sector.

2. **Exact `4 × 4` Non-Uniform Patch-Density Defect & Mean-Balanced Cure (`Group 2`)**:
   - `rankTwo_cechFlux_eq_det3` & `rankTwo_cechBianchi_eq_det4`: Exact `3 × 3` and `4 × 4`
     determinant laws exposing how raw patch-size variations leak into `d₂ Φ`.
   - `rankTwo_balancedNorm_cechBianchi_eq_zero`: Rescaling `P̂_t = (s_ref / s_t) P_t` renders row 2
     proportional to `(1, 1, 1, 1)` and annihilates the 2-body Bianchi leak identically.

3. **Liouville Parity Involution, Chowla Bridges & `{2, 3, 4}` Rational Witness (`Group 3`)**:
   - `liouvilleDiag_sq_eq_one`, `liouvilleDiag_isHermitian`, `multStep_anticommutes_liouville`,
     `equalParity_commutes_liouville`: Parity decomposition `H = H_- + H_+`.
   - `pvResolvent_zero_anticommutes` & `bipartite_pvZero_cechFlux_eq_zero`: Pure bipartite
     Cauchy PV resolvent at `E₀ = 0` is identically Čech–Wilson flat for diagonal patches.
   - `parityTwin_pvZero_bilinear_eq_and_flux_neg`: Parity-twin inversion `G' = -Γ G Γ` leaves
     every 2-point bilinear observable `Tr(P_a G P_b G)` invariant while negating `Φ`.
   - `arithTriangle_234_witness`: Exact rational `{2, 3, 4}` witness (`+1/64` vs `-1/64` flux,
     identical `1/16` bilinear matrix, `H³ = 3H`).

4. **Mertens Divisibility Nerve Identity (`Group 4`)**:
   - `divisibilityNerve_reducedEuler_eq_mertens`: Exact combinatorial identity linking the
     reduced Euler characteristic `1 - χ(N_div(X))` of the squarefree prime divisibility nerve
     to the Mertens function `∑_{n=1}^X μ(n)`.
-/

namespace IncommensurateCut.NTCarry

open Matrix IncommensurateCut.Conjecture4

/-! ### Group 1: All-Rank 1-Body & 2-Body Pair-Cluster Exactness -/

section PairClusterExactness

variable {V ι : Type*} [Fintype V] [DecidableEq V]

/-- Finite-rank Hermitian spectral operator `G = ∑ j, a_j |u_j⟩⟨u_j|`. -/
def spectralOp {M : ℕ} (a : Fin M → ℝ) (u : Fin M → (V → ℂ)) : Matrix V V ℂ :=
  ∑ j : Fin M, (a j : ℂ) • outerProj (u j)

/-- Pair-cluster operator `Q(P_t) = ∑ j, (a_j^2 Re⟨u_j|P_t|u_j⟩) |u_j⟩⟨u_j|`. -/
def pairClusterOp {M : ℕ} (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (P_t : Matrix V V ℂ) : Matrix V V ℂ :=
  ∑ j : Fin M, ((a j ^ 2 * Complex.re (star (u j) ⬝ᵥ P_t.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)

open Classical in
/-- Exact `C(M, 2)` 2-body pair-cluster sum `Φ^{(2)}` over triples with `card {j₁, j₂, j₃} = 2`. -/
noncomputable def pairClusterFlux {M : ℕ} (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (P_a P_b P_c : Matrix V V ℂ) : ℝ :=
  ∑ t ∈ (Finset.univ : Finset (Fin M × Fin M × Fin M)).filter
      (fun t => ({t.1, t.2.1, t.2.2} : Finset (Fin M)).card = 2),
    (a t.1 * a t.2.1 * a t.2.2) *
      Complex.im (Matrix.trace
        (P_a * outerProj (u t.1) * P_c * outerProj (u t.2.1) * P_b * outerProj (u t.2.2)))

open Classical in
/-- Pure 3-body sector `Φ^{(3)}` summed over distinct eigenstate triples `card {j₁, j₂, j₃} = 3`. -/
noncomputable def threeBodyFlux {M : ℕ} (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (P_a P_b P_c : Matrix V V ℂ) : ℝ :=
  ∑ t ∈ (Finset.univ : Finset (Fin M × Fin M × Fin M)).filter
      (fun t => ({t.1, t.2.1, t.2.2} : Finset (Fin M)).card = 3),
    (a t.1 * a t.2.1 * a t.2.2) *
      Complex.im (Matrix.trace
        (P_a * outerProj (u t.1) * P_c * outerProj (u t.2.1) * P_b * outerProj (u t.2.2)))

omit [Fintype V] [DecidableEq V] in
private lemma outerProj_isHermitian (v : V → ℂ) : (outerProj v).IsHermitian := by
  ext i j
  simp only [Matrix.conjTranspose_apply, outerProj, Matrix.of_apply, star_mul', star_star]
  ring

omit [Fintype V] [DecidableEq V] in
private lemma spectralOp_isHermitian {M : ℕ} (a : Fin M → ℝ) (u : Fin M → (V → ℂ)) :
    (spectralOp a u).IsHermitian := by
  ext i j
  simp only [spectralOp, Matrix.conjTranspose_apply, Matrix.sum_apply, Matrix.smul_apply,
    smul_eq_mul, star_sum, star_mul']
  refine Finset.sum_congr rfl fun k _ => ?_
  have hk := outerProj_isHermitian (u k)
  have hconj : star (outerProj (u k) j i) = outerProj (u k) i j := by
    have := congrArg (fun N : Matrix V V ℂ => N i j) hk.eq
    simpa [Matrix.conjTranspose_apply] using this
  rw [hconj, Complex.star_def, Complex.conj_ofReal]

omit [Fintype V] [DecidableEq V] in
private lemma complex_eq_ofReal_re_of_im_zero {z : ℂ} (hz : z.im = 0) :
    z = ((z.re : ℝ) : ℂ) :=
  Complex.ext rfl (by simp [hz])

omit [DecidableEq V] in
private lemma trace_outerProj_triple_A {M : ℕ} (P_a P_b P_c : Matrix V V ℂ)
    (hPa : P_a.IsHermitian) (u : Fin M → (V → ℂ)) (j k : Fin M) :
    Complex.im (Matrix.trace
      (P_a * outerProj (u j) * P_c * outerProj (u k) * P_b * outerProj (u j))) =
      Complex.im (Matrix.trace
        ((((Complex.re (star (u j) ⬝ᵥ P_a.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
          P_c * outerProj (u k) * P_b)) := by
  rw [trace_mul_outerProj_three]
  have ha_im : (star (u j) ⬝ᵥ P_a.mulVec (u j)).im = 0 :=
    im_dotProduct_mulVec_self_isHermitian hPa (u j)
  have ha_eq : star (u j) ⬝ᵥ P_a.mulVec (u j) =
      ((Complex.re (star (u j) ⬝ᵥ P_a.mulVec (u j)) : ℝ) : ℂ) :=
    complex_eq_ofReal_re_of_im_zero ha_im
  have hcyc :
      Matrix.trace (outerProj (u j) * P_c * outerProj (u k) * P_b) =
        Matrix.trace (P_c * outerProj (u k) * P_b * outerProj (u j)) := by
    have h1 : outerProj (u j) * P_c * outerProj (u k) * P_b =
        outerProj (u j) * (P_c * outerProj (u k) * P_b) := by
      simp only [Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
  have hsmul :
      ((((Complex.re (star (u j) ⬝ᵥ P_a.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
          P_c * outerProj (u k) * P_b) =
        ((Complex.re (star (u j) ⬝ᵥ P_a.mulVec (u j)) : ℝ) : ℂ) •
          (outerProj (u j) * P_c * outerProj (u k) * P_b) := by
    simp only [Matrix.smul_mul]
  have hr : Matrix.trace (P_c * outerProj (u k) * P_b * outerProj (u j)) =
      (star (u j) ⬝ᵥ P_c.mulVec (u k)) * (star (u k) ⬝ᵥ P_b.mulVec (u j)) := by
    have h1 : P_c * outerProj (u k) * P_b * outerProj (u j) =
        (P_c * outerProj (u k)) * (P_b * outerProj (u j)) := by
      simp only [Matrix.mul_assoc]
    rw [h1]
    have hmul_entry : ∀ i, ((P_c * outerProj (u k)) * (P_b * outerProj (u j))) i i =
        (star (u j i) * P_c.mulVec (u k) i) * (star (u k) ⬝ᵥ P_b.mulVec (u j)) := fun i => by
      rw [Matrix.mul_apply]
      simp_rw [mul_outerProj_apply]
      have hdot : star (u k) ⬝ᵥ P_b.mulVec (u j) = ∑ m, star (u k m) * P_b.mulVec (u j) m := rfl
      rw [hdot, Finset.mul_sum]
      refine Finset.sum_congr rfl fun m _ => ?_
      ring
    simp only [Matrix.trace, Matrix.diag]
    simp_rw [hmul_entry, ← Finset.sum_mul]
    rfl
  have hlhs :
      (star (u j) ⬝ᵥ P_a.mulVec (u j)) * (star (u j) ⬝ᵥ P_c.mulVec (u k)) *
          (star (u k) ⬝ᵥ P_b.mulVec (u j)) =
        ((Complex.re (star (u j) ⬝ᵥ P_a.mulVec (u j)) : ℝ) : ℂ) *
          ((star (u j) ⬝ᵥ P_c.mulVec (u k)) * (star (u k) ⬝ᵥ P_b.mulVec (u j))) := by
    nth_rw 1 [ha_eq]
    ring
  rw [hlhs, hsmul, Matrix.trace_smul, smul_eq_mul, hcyc, hr]

omit [DecidableEq V] in
private lemma trace_outerProj_triple_B {M : ℕ} (P_a P_b P_c : Matrix V V ℂ)
    (hPb : P_b.IsHermitian) (u : Fin M → (V → ℂ)) (j k : Fin M) :
    Complex.im (Matrix.trace
      (P_a * outerProj (u k) * P_c * outerProj (u j) * P_b * outerProj (u j))) =
      Complex.im (Matrix.trace
        ((((Complex.re (star (u j) ⬝ᵥ P_b.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
          P_a * outerProj (u k) * P_c)) := by
  have hrot :
      Matrix.trace (P_a * outerProj (u k) * P_c * outerProj (u j) * P_b * outerProj (u j)) =
        Matrix.trace (P_b * outerProj (u j) * P_a * outerProj (u k) * P_c * outerProj (u j)) := by
    have h1 : P_a * outerProj (u k) * P_c * outerProj (u j) * P_b * outerProj (u j) =
        (P_a * outerProj (u k) * P_c * outerProj (u j)) * (P_b * outerProj (u j)) := by
      simp only [Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
    congr 1
    simp only [Matrix.mul_assoc]
  rw [hrot]
  exact trace_outerProj_triple_A P_b P_c P_a hPb u j k

omit [DecidableEq V] in
private lemma trace_outerProj_triple_C {M : ℕ} (P_a P_b P_c : Matrix V V ℂ)
    (hPc : P_c.IsHermitian) (u : Fin M → (V → ℂ)) (j k : Fin M) :
    Complex.im (Matrix.trace
      (P_a * outerProj (u j) * P_c * outerProj (u j) * P_b * outerProj (u k))) =
      Complex.im (Matrix.trace
        ((((Complex.re (star (u j) ⬝ᵥ P_c.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
          P_b * outerProj (u k) * P_a)) := by
  have hrot :
      Matrix.trace (P_a * outerProj (u j) * P_c * outerProj (u j) * P_b * outerProj (u k)) =
        Matrix.trace (P_c * outerProj (u j) * P_b * outerProj (u k) * P_a * outerProj (u j)) := by
    have h1 : P_a * outerProj (u j) * P_c * outerProj (u j) * P_b * outerProj (u k) =
        (P_a * outerProj (u j)) * (P_c * outerProj (u j) * P_b * outerProj (u k)) := by
      simp only [Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
    congr 1
    simp only [Matrix.mul_assoc]
  rw [hrot]
  exact trace_outerProj_triple_A P_c P_a P_b hPc u j k

omit [DecidableEq V] in
/-- **Theorem 1a (All-Rank 1-Body Vanishing)**:
Every diagonal `(j, j, j)` outer-product triple has vanishing Čech–Wilson flux for Hermitian `P_a, P_b, P_c`. -/
theorem allRank_oneBody_cechFlux_eq_zero (P_a P_b P_c : Matrix V V ℂ)
    (hPa : P_a.IsHermitian) (hPb : P_b.IsHermitian) (hPc : P_c.IsHermitian)
    (v : V → ℂ) :
    Complex.im (Matrix.trace (P_a * outerProj v * P_c * outerProj v * P_b * outerProj v)) = 0 := by
  rw [trace_mul_outerProj_three]
  have ha : (star v ⬝ᵥ P_a.mulVec v).im = 0 := im_dotProduct_mulVec_self_isHermitian hPa v
  have hc : (star v ⬝ᵥ P_c.mulVec v).im = 0 := im_dotProduct_mulVec_self_isHermitian hPc v
  have hb : (star v ⬝ᵥ P_b.mulVec v).im = 0 := im_dotProduct_mulVec_self_isHermitian hPb v
  simp only [Complex.mul_im, Complex.mul_re, ha, hc, hb]
  ring

open Classical in
omit [DecidableEq V] in
/-- **Theorem 1b (`C(M, 2)` 2-Body Pair-Cluster Trace Identity)**:
The exact `C(M, 2)` sum over triples of cardinality 2 equals
`Im Tr(Q(P_a) P_c G P_b + Q(P_b) P_a G P_c + Q(P_c) P_b G P_a)`. -/
theorem allRank_pairCluster_trace_eq {M : ℕ} (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (P_a P_b P_c : Matrix V V ℂ)
    (hPa : P_a.IsHermitian) (hPb : P_b.IsHermitian) (hPc : P_c.IsHermitian) :
    pairClusterFlux a u P_a P_b P_c =
      Complex.im (Matrix.trace
        (pairClusterOp a u P_a * P_c * spectralOp a u * P_b +
         pairClusterOp a u P_b * P_a * spectralOp a u * P_c +
         pairClusterOp a u P_c * P_b * spectralOp a u * P_a)) := by
  let f : Fin M × Fin M × Fin M → ℝ := fun t =>
    (a t.1 * a t.2.1 * a t.2.2) *
      Complex.im (Matrix.trace
        (P_a * outerProj (u t.1) * P_c * outerProj (u t.2.1) * P_b * outerProj (u t.2.2)))
  let SA : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => t.2.2 = t.1 ∧ t.2.1 ≠ t.1)
  let SB : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => t.2.1 = t.2.2 ∧ t.1 ≠ t.2.1)
  let SC : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => t.2.1 = t.1 ∧ t.2.2 ≠ t.1)
  let S2 : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => ({t.1, t.2.1, t.2.2} : Finset (Fin M)).card = 2)
  have hS2_eq : S2 = SA ∪ (SB ∪ SC) := by
    ext ⟨j1, j2, j3⟩
    simp only [S2, SA, SB, SC, Finset.mem_union, Finset.mem_filter, Finset.mem_univ, true_and]
    by_cases h12 : j1 = j2 <;> by_cases h13 : j1 = j3 <;> by_cases h23 : j2 = j3
    · subst h12 h13; simp
    · exact absurd (h12.symm.trans h13) h23
    · exact absurd (h12.trans h23) h13
    · subst h12
      have hcard : ({j1, j1, j3} : Finset (Fin M)).card = 2 := by
        rw [show ({j1, j1, j3} : Finset (Fin M)) = {j1, j3} by ext x; simp]
        exact Finset.card_pair h13
      simp [h13, Ne.symm h13]
    · exact absurd (h13.trans h23.symm) h12
    · subst h13
      have hcard : ({j1, j2, j1} : Finset (Fin M)).card = 2 := by
        rw [show ({j1, j2, j1} : Finset (Fin M)) = {j1, j2} by ext x; simp [or_comm]]
        exact Finset.card_pair h12
      simp [h12, Ne.symm h12]
    · subst h23
      have hcard : ({j1, j2, j2} : Finset (Fin M)).card = 2 := by
        rw [show ({j1, j2, j2} : Finset (Fin M)) = {j1, j2} by ext x; simp]
        exact Finset.card_pair h12
      simp [h12]
    · have hmem1 : j1 ∉ ({j2, j3} : Finset (Fin M)) := by simp [h12, h13]
      have hcard : ({j1, j2, j3} : Finset (Fin M)).card = 3 := by
        rw [Finset.card_insert_of_notMem hmem1, Finset.card_pair h23]
      simp [hcard, eq_comm, h12, h13, h23]
  have hdisjAB : Disjoint SA SB := by
    rw [Finset.disjoint_filter]
    intro ⟨j1, j2, j3⟩ _ ⟨hA1, hA2⟩ ⟨hB1, _⟩
    exact hA2 (hB1.trans hA1)
  have hdisjAC : Disjoint SA SC := by
    rw [Finset.disjoint_filter]
    intro ⟨j1, j2, j3⟩ _ ⟨_, hA2⟩ ⟨hC1, _⟩
    exact hA2 hC1
  have hdisjBC : Disjoint SB SC := by
    rw [Finset.disjoint_filter]
    intro ⟨j1, j2, j3⟩ _ ⟨_, hB2⟩ ⟨hC1, _⟩
    exact hB2 hC1.symm
  have hdisjA_BC : Disjoint SA (SB ∪ SC) := Finset.disjoint_union_right.mpr ⟨hdisjAB, hdisjAC⟩
  have hsplit : pairClusterFlux a u P_a P_b P_c = (∑ t ∈ SA, f t) + (∑ t ∈ SB, f t) + (∑ t ∈ SC, f t) := by
    change ∑ t ∈ S2, f t = _
    rw [hS2_eq, Finset.sum_union hdisjA_BC, Finset.sum_union hdisjBC]
    ring
  let offDiag : Finset (Fin M × Fin M) := Finset.univ.filter (fun p : Fin M × Fin M => p.1 ≠ p.2)
  have hdiag_zero : ∀ j : Fin M, f (j, j, j) = 0 := fun j => by
    simp only [f]
    rw [allRank_oneBody_cechFlux_eq_zero P_a P_b P_c hPa hPb hPc (u j), mul_zero]
  have hSA : ∑ t ∈ SA, f t = ∑ j : Fin M, ∑ k : Fin M, f (j, k, j) := by
    have hbij : ∑ t ∈ SA, f t = ∑ p ∈ offDiag, f (p.1, p.2, p.1) := by
      refine (Finset.sum_bij (fun (p : Fin M × Fin M) _ => (p.1, p.2, p.1)) ?_ ?_ ?_ (fun _ _ => rfl)).symm
      · intro p hp
        simp only [offDiag, Finset.mem_filter, Finset.mem_univ, true_and] at hp
        simp only [SA, Finset.mem_filter, Finset.mem_univ, true_and]
        exact hp.symm
      · intro p _ q _ hpq
        simp only [Prod.mk.injEq] at hpq
        exact Prod.ext hpq.1 hpq.2.1
      · intro ⟨j1, j2, j3⟩ h
        simp only [SA, Finset.mem_filter, Finset.mem_univ, true_and] at h
        refine ⟨(j1, j2), ?_, Prod.ext rfl (Prod.ext rfl h.1.symm)⟩
        simp only [offDiag, Finset.mem_filter, Finset.mem_univ, true_and]
        exact h.2.symm
    rw [hbij]
    have hfull : ∑ p : Fin M × Fin M, f (p.1, p.2, p.1) = ∑ p ∈ offDiag, f (p.1, p.2, p.1) := by
      rw [← Finset.sum_filter_add_sum_filter_not Finset.univ (fun p : Fin M × Fin M => p.1 ≠ p.2)]
      have hzeros : ∑ p ∈ Finset.univ.filter (fun p : Fin M × Fin M => ¬ p.1 ≠ p.2),
          f (p.1, p.2, p.1) = 0 := by
        refine Finset.sum_eq_zero fun ⟨j1, j2⟩ h => ?_
        simp only [Finset.mem_filter, Finset.mem_univ, true_and, not_not] at h
        subst h
        exact hdiag_zero j1
      rw [hzeros, add_zero]
    rw [← hfull, Fintype.sum_prod_type]
  have hSB : ∑ t ∈ SB, f t = ∑ j : Fin M, ∑ k : Fin M, f (k, j, j) := by
    have hbij : ∑ t ∈ SB, f t = ∑ p ∈ offDiag, f (p.2, p.1, p.1) := by
      refine (Finset.sum_bij (fun (p : Fin M × Fin M) _ => (p.2, p.1, p.1)) ?_ ?_ ?_ (fun _ _ => rfl)).symm
      · intro p hp
        simp only [offDiag, Finset.mem_filter, Finset.mem_univ, true_and] at hp
        simp only [SB, Finset.mem_filter, Finset.mem_univ, true_and]
        exact hp.symm
      · intro p _ q _ hpq
        simp only [Prod.mk.injEq] at hpq
        exact Prod.ext hpq.2.1 hpq.1
      · intro ⟨j1, j2, j3⟩ h
        simp only [SB, Finset.mem_filter, Finset.mem_univ, true_and] at h
        refine ⟨(j2, j1), ?_, Prod.ext rfl (Prod.ext rfl h.1)⟩
        simp only [offDiag, Finset.mem_filter, Finset.mem_univ, true_and]
        exact h.2.symm
    rw [hbij]
    have hfull : ∑ p : Fin M × Fin M, f (p.2, p.1, p.1) = ∑ p ∈ offDiag, f (p.2, p.1, p.1) := by
      rw [← Finset.sum_filter_add_sum_filter_not Finset.univ (fun p : Fin M × Fin M => p.1 ≠ p.2)]
      have hzeros : ∑ p ∈ Finset.univ.filter (fun p : Fin M × Fin M => ¬ p.1 ≠ p.2),
          f (p.2, p.1, p.1) = 0 := by
        refine Finset.sum_eq_zero fun ⟨j1, j2⟩ h => ?_
        simp only [Finset.mem_filter, Finset.mem_univ, true_and, not_not] at h
        subst h
        exact hdiag_zero j1
      rw [hzeros, add_zero]
    rw [← hfull, Fintype.sum_prod_type]
  have hSC : ∑ t ∈ SC, f t = ∑ j : Fin M, ∑ k : Fin M, f (j, j, k) := by
    have hbij : ∑ t ∈ SC, f t = ∑ p ∈ offDiag, f (p.1, p.1, p.2) := by
      refine (Finset.sum_bij (fun (p : Fin M × Fin M) _ => (p.1, p.1, p.2)) ?_ ?_ ?_ (fun _ _ => rfl)).symm
      · intro p hp
        simp only [offDiag, Finset.mem_filter, Finset.mem_univ, true_and] at hp
        simp only [SC, Finset.mem_filter, Finset.mem_univ, true_and]
        exact hp.symm
      · intro p _ q _ hpq
        simp only [Prod.mk.injEq] at hpq
        exact Prod.ext hpq.1 hpq.2.2
      · intro ⟨j1, j2, j3⟩ h
        simp only [SC, Finset.mem_filter, Finset.mem_univ, true_and] at h
        refine ⟨(j1, j3), ?_, Prod.ext rfl (Prod.ext h.1.symm rfl)⟩
        simp only [offDiag, Finset.mem_filter, Finset.mem_univ, true_and]
        exact h.2.symm
    rw [hbij]
    have hfull : ∑ p : Fin M × Fin M, f (p.1, p.1, p.2) = ∑ p ∈ offDiag, f (p.1, p.1, p.2) := by
      rw [← Finset.sum_filter_add_sum_filter_not Finset.univ (fun p : Fin M × Fin M => p.1 ≠ p.2)]
      have hzeros : ∑ p ∈ Finset.univ.filter (fun p : Fin M × Fin M => ¬ p.1 ≠ p.2),
          f (p.1, p.1, p.2) = 0 := by
        refine Finset.sum_eq_zero fun ⟨j1, j2⟩ h => ?_
        simp only [Finset.mem_filter, Finset.mem_univ, true_and, not_not] at h
        subst h
        exact hdiag_zero j1
      rw [hzeros, add_zero]
    rw [← hfull, Fintype.sum_prod_type]
  have hsum_quad : ∀ (q g : Fin M → Matrix V V ℂ) (X Y : Matrix V V ℂ),
      (∑ j : Fin M, q j) * X * (∑ k : Fin M, g k) * Y =
        ∑ j : Fin M, ∑ k : Fin M, q j * X * g k * Y := by
    intro q g X Y
    rw [Finset.sum_mul, Finset.sum_mul]
    rw [Finset.sum_congr rfl fun j _ => ?_]
    · rw [Finset.sum_mul]
      refine Finset.sum_congr rfl fun j _ => Finset.sum_mul _ _ _
    · rw [Finset.mul_sum]
  have htermA :
      ∑ j : Fin M, ∑ k : Fin M, f (j, k, j) =
        Complex.im (Matrix.trace (pairClusterOp a u P_a * P_c * spectralOp a u * P_b)) := by
    unfold pairClusterOp spectralOp
    rw [hsum_quad _ _ P_c P_b, Matrix.trace_sum, Complex.im_sum]
    refine Finset.sum_congr rfl fun j _ => ?_
    rw [Matrix.trace_sum, Complex.im_sum]
    refine Finset.sum_congr rfl fun k _ => ?_
    simp only [f]
    rw [trace_outerProj_triple_A P_a P_b P_c hPa u j k]
    have hmat :
        ((a j ^ 2 * (star (u j) ⬝ᵥ P_a.mulVec (u j)).re : ℝ) : ℂ) • outerProj (u j) *
            P_c * ((a k : ℂ) • outerProj (u k)) * P_b =
          ((a j * a k * a j : ℝ) : ℂ) •
            ((((Complex.re (star (u j) ⬝ᵥ P_a.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
              P_c * outerProj (u k) * P_b) := by
      simp only [Matrix.smul_mul, Matrix.mul_smul, smul_smul, Complex.ofReal_mul, Complex.ofReal_pow]
      congr 1
      ring
    rw [hmat, im_trace_real_smul (a j * a k * a j)]
  have htermB :
      ∑ j : Fin M, ∑ k : Fin M, f (k, j, j) =
        Complex.im (Matrix.trace (pairClusterOp a u P_b * P_a * spectralOp a u * P_c)) := by
    unfold pairClusterOp spectralOp
    rw [hsum_quad _ _ P_a P_c, Matrix.trace_sum, Complex.im_sum]
    refine Finset.sum_congr rfl fun j _ => ?_
    rw [Matrix.trace_sum, Complex.im_sum]
    refine Finset.sum_congr rfl fun k _ => ?_
    simp only [f]
    rw [trace_outerProj_triple_B P_a P_b P_c hPb u j k]
    have hmat :
        ((a j ^ 2 * (star (u j) ⬝ᵥ P_b.mulVec (u j)).re : ℝ) : ℂ) • outerProj (u j) *
            P_a * ((a k : ℂ) • outerProj (u k)) * P_c =
          ((a k * a j * a j : ℝ) : ℂ) •
            ((((Complex.re (star (u j) ⬝ᵥ P_b.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
              P_a * outerProj (u k) * P_c) := by
      simp only [Matrix.smul_mul, Matrix.mul_smul, smul_smul, Complex.ofReal_mul, Complex.ofReal_pow]
      congr 1
      ring
    rw [hmat, im_trace_real_smul (a k * a j * a j)]
  have htermC :
      ∑ j : Fin M, ∑ k : Fin M, f (j, j, k) =
        Complex.im (Matrix.trace (pairClusterOp a u P_c * P_b * spectralOp a u * P_a)) := by
    unfold pairClusterOp spectralOp
    rw [hsum_quad _ _ P_b P_a, Matrix.trace_sum, Complex.im_sum]
    refine Finset.sum_congr rfl fun j _ => ?_
    rw [Matrix.trace_sum, Complex.im_sum]
    refine Finset.sum_congr rfl fun k _ => ?_
    simp only [f]
    rw [trace_outerProj_triple_C P_a P_b P_c hPc u j k]
    have hmat :
        ((a j ^ 2 * (star (u j) ⬝ᵥ P_c.mulVec (u j)).re : ℝ) : ℂ) • outerProj (u j) *
            P_b * ((a k : ℂ) • outerProj (u k)) * P_a =
          ((a j * a j * a k : ℝ) : ℂ) •
            ((((Complex.re (star (u j) ⬝ᵥ P_c.mulVec (u j)) : ℝ) : ℂ) • outerProj (u j)) *
              P_b * outerProj (u k) * P_a) := by
      simp only [Matrix.smul_mul, Matrix.mul_smul, smul_smul, Complex.ofReal_mul, Complex.ofReal_pow]
      congr 1
      ring
    rw [hmat, im_trace_real_smul (a j * a j * a k)]
  rw [hsplit, hSA, hSB, hSC, htermA, htermB, htermC]
  simp only [Matrix.trace_add, Complex.add_im]

open Classical in
omit [DecidableEq V] in
/-- **Theorem 1c (Full Exact Decomposition `Φ = Φ^{(2)} + Φ^{(3)}`)**:
For any finite-rank Hermitian operator `G = spectralOp a u` and Hermitian `P`, the full
Čech–Wilson flux splits cleanly into its `C(M, 2)` 2-body pair-cluster part plus its
pure `C(M, 3)` 3-body sector. -/
theorem cechFlux_eq_pairCluster_add_threeBody {M : ℕ} (P : ι → Matrix V V ℂ)
    (hP : ∀ t, (P t).IsHermitian) (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (a_i b_i c_i : ι) :
    cechFlux P (spectralOp a u) a_i b_i c_i =
      pairClusterFlux a u (P a_i) (P b_i) (P c_i) +
        threeBodyFlux a u (P a_i) (P b_i) (P c_i) := by
  unfold cechFlux pairClusterFlux threeBodyFlux spectralOp
  have hexp :
      P a_i * (∑ j : Fin M, (a j : ℂ) • outerProj (u j)) * P c_i *
          (∑ j : Fin M, (a j : ℂ) • outerProj (u j)) * P b_i *
          (∑ j : Fin M, (a j : ℂ) • outerProj (u j)) =
        ∑ t : Fin M × Fin M × Fin M, ((a t.1 * a t.2.1 * a t.2.2 : ℝ) : ℂ) •
          (P a_i * outerProj (u t.1) * P c_i * outerProj (u t.2.1) * P b_i * outerProj (u t.2.2)) := by
    have hmul1 :
        P a_i * (∑ j : Fin M, (a j : ℂ) • outerProj (u j)) =
          ∑ j1 : Fin M, P a_i * ((a j1 : ℂ) • outerProj (u j1)) := Finset.mul_sum _ _ _
    have hmul2 :
        (∑ j1 : Fin M, P a_i * ((a j1 : ℂ) • outerProj (u j1))) * P c_i *
            (∑ j2 : Fin M, (a j2 : ℂ) • outerProj (u j2)) =
          ∑ j1 : Fin M, ∑ j2 : Fin M,
            P a_i * ((a j1 : ℂ) • outerProj (u j1)) * P c_i * ((a j2 : ℂ) • outerProj (u j2)) := by
      rw [Finset.sum_mul, Finset.sum_mul]
      refine Finset.sum_congr rfl fun j1 _ => Finset.mul_sum _ _ _
    have hmul3 :
        (∑ j1 : Fin M, ∑ j2 : Fin M,
            P a_i * ((a j1 : ℂ) • outerProj (u j1)) * P c_i * ((a j2 : ℂ) • outerProj (u j2))) *
            P b_i * (∑ j3 : Fin M, (a j3 : ℂ) • outerProj (u j3)) =
          ∑ j1 : Fin M, ∑ j2 : Fin M, ∑ j3 : Fin M,
            ((a j1 * a j2 * a j3 : ℝ) : ℂ) •
              (P a_i * outerProj (u j1) * P c_i * outerProj (u j2) * P b_i * outerProj (u j3)) := by
      rw [Finset.sum_mul]
      have hs1 :
          (∑ j1 : Fin M, (∑ j2 : Fin M,
              P a_i * ((a j1 : ℂ) • outerProj (u j1)) * P c_i * ((a j2 : ℂ) • outerProj (u j2))) *
              P b_i) * (∑ j3 : Fin M, (a j3 : ℂ) • outerProj (u j3)) =
            ∑ j1 : Fin M, ∑ j2 : Fin M, ∑ j3 : Fin M,
              (P a_i * ((a j1 : ℂ) • outerProj (u j1)) * P c_i * ((a j2 : ℂ) • outerProj (u j2)) *
                P b_i) * ((a j3 : ℂ) • outerProj (u j3)) := by
        rw [Finset.sum_mul]
        refine Finset.sum_congr rfl fun j1 _ => ?_
        rw [Finset.sum_mul, Finset.sum_mul]
        refine Finset.sum_congr rfl fun j2 _ => Finset.mul_sum _ _ _
      rw [hs1]
      refine Finset.sum_congr rfl fun j1 _ => Finset.sum_congr rfl fun j2 _ =>
        Finset.sum_congr rfl fun j3 _ => ?_
      simp only [Matrix.mul_smul, Matrix.smul_mul, smul_smul, Complex.ofReal_mul]
      congr 1
      ring
    rw [hmul1, hmul2, hmul3]
    rw [Fintype.sum_prod_type]
    refine Finset.sum_congr rfl fun j1 _ => ?_
    rw [Fintype.sum_prod_type]
  rw [hexp, Matrix.trace_sum, Complex.im_sum]
  let f : Fin M × Fin M × Fin M → ℝ := fun t =>
    (a t.1 * a t.2.1 * a t.2.2) *
      Complex.im (Matrix.trace
        (P a_i * outerProj (u t.1) * P c_i * outerProj (u t.2.1) * P b_i * outerProj (u t.2.2)))
  have hterm :
      ∑ t : Fin M × Fin M × Fin M,
          Complex.im (Matrix.trace (((a t.1 * a t.2.1 * a t.2.2 : ℝ) : ℂ) •
            (P a_i * outerProj (u t.1) * P c_i * outerProj (u t.2.1) * P b_i *
              outerProj (u t.2.2)))) =
        ∑ t : Fin M × Fin M × Fin M, f t := by
    refine Finset.sum_congr rfl fun t _ => im_trace_real_smul _ _
  rw [hterm]
  let S1 : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => ({t.1, t.2.1, t.2.2} : Finset (Fin M)).card = 1)
  let S2 : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => ({t.1, t.2.1, t.2.2} : Finset (Fin M)).card = 2)
  let S3 : Finset (Fin M × Fin M × Fin M) :=
    Finset.univ.filter (fun t => ({t.1, t.2.1, t.2.2} : Finset (Fin M)).card = 3)
  have huniv : Finset.univ = S1 ∪ (S2 ∪ S3) := by
    ext ⟨j1, j2, j3⟩
    simp only [S1, S2, S3, Finset.mem_univ, Finset.mem_union, Finset.mem_filter, true_and,
      true_iff]
    have hle : ({j1, j2, j3} : Finset (Fin M)).card ≤ 3 := Finset.card_le_three
    have hpos : 0 < ({j1, j2, j3} : Finset (Fin M)).card :=
      Finset.card_pos.mpr ⟨j1, Finset.mem_insert_self _ _⟩
    omega
  have h12 : Disjoint S1 S2 := by rw [Finset.disjoint_filter]; intro t _ h1 h2; omega
  have h13 : Disjoint S1 S3 := by rw [Finset.disjoint_filter]; intro t _ h1 h3; omega
  have h23 : Disjoint S2 S3 := by rw [Finset.disjoint_filter]; intro t _ h2 h3; omega
  have h1_23 : Disjoint S1 (S2 ∪ S3) := Finset.disjoint_union_right.mpr ⟨h12, h13⟩
  have hS1_zero : ∑ t ∈ S1, f t = 0 := by
    refine Finset.sum_eq_zero fun ⟨j1, j2, j3⟩ h => ?_
    simp only [S1, Finset.mem_filter, Finset.mem_univ, true_and] at h
    have heq2 : j2 = j1 := by
      have hm : j2 ∈ ({j1, j2, j3} : Finset (Fin M)) := by simp
      have hm1 : j1 ∈ ({j1, j2, j3} : Finset (Fin M)) := by simp
      exact Finset.card_le_one.mp (le_of_eq h) j2 hm j1 hm1
    have heq3 : j3 = j1 := by
      have hm : j3 ∈ ({j1, j2, j3} : Finset (Fin M)) := by simp
      have hm1 : j1 ∈ ({j1, j2, j3} : Finset (Fin M)) := by simp
      exact Finset.card_le_one.mp (le_of_eq h) j3 hm j1 hm1
    subst heq2 heq3
    simp only [f]
    rw [allRank_oneBody_cechFlux_eq_zero (P a_i) (P b_i) (P c_i) (hP a_i) (hP b_i) (hP c_i),
      mul_zero]
  change ∑ t ∈ (Finset.univ : Finset (Fin M × Fin M × Fin M)), f t =
    (∑ t ∈ S2, f t) + (∑ t ∈ S3, f t)
  rw [huniv, Finset.sum_union h1_23, Finset.sum_union h23, hS1_zero, zero_add]

open Classical in
omit [DecidableEq V] in
/-- **Theorem 1d (Uniform 1-Point Exactness of `Φ^{(2)}`)**:
If every eigenmode's diagonal patch expectation is independent of patch index `t`,
then `pairClusterOp a u (P t) = Q₀` is independent of `t`, `Θ t₁ t₂ := Im Tr(Q₀ P_{t₂} G P_{t₁})`
is alternating (`Θ t₂ t₁ = -Θ t₁ t₂`), and `Φ^{(2)} = cechCurl1 Θ ∈ im(d₁)`. -/
theorem allRank_uniform_pairCluster_is_exact {M : ℕ} (P : ι → Matrix V V ℂ)
    (hP : ∀ t, (P t).IsHermitian) (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (c : Fin M → ℝ)
    (hc : ∀ t j, Complex.re (star (u j) ⬝ᵥ (P t).mulVec (u j)) = c j) :
    let Q₀ : Matrix V V ℂ := ∑ j : Fin M, ((a j ^ 2 * c j : ℝ) : ℂ) • outerProj (u j)
    let Θ : ι → ι → ℝ := fun t₁ t₂ =>
      Complex.im (Matrix.trace (Q₀ * P t₂ * spectralOp a u * P t₁))
    (∀ t₁ t₂, Θ t₂ t₁ = -Θ t₁ t₂) ∧
      (∀ x y z, pairClusterFlux a u (P x) (P y) (P z) = cechCurl1 Θ x y z) := by
  intro Q₀ Θ
  have hQ₀ : Q₀.IsHermitian := by
    ext i j
    simp only [Q₀, Matrix.conjTranspose_apply, Matrix.sum_apply, Matrix.smul_apply, smul_eq_mul,
      star_sum, star_mul']
    refine Finset.sum_congr rfl fun k _ => ?_
    have hk := outerProj_isHermitian (u k)
    have hconj : star (outerProj (u k) j i) = outerProj (u k) i j := by
      have := congrArg (fun N : Matrix V V ℂ => N i j) hk.eq
      simpa [Matrix.conjTranspose_apply] using this
    rw [hconj, Complex.star_def, Complex.conj_ofReal]
  have hG : (spectralOp a u).IsHermitian := spectralOp_isHermitian a u
  have hQ_eq : ∀ t, pairClusterOp a u (P t) = Q₀ := fun t => by
    unfold pairClusterOp
    refine Finset.sum_congr rfl fun j _ => ?_
    rw [hc t j]
  refine ⟨?_, ?_⟩
  · intro t₁ t₂
    have htr :
        Matrix.trace (Q₀ * P t₁ * spectralOp a u * P t₂) =
          Matrix.trace (Q₀ * P t₂ * spectralOp a u * P t₁)ᴴ := by
      have hadj : (Q₀ * P t₂ * spectralOp a u * P t₁)ᴴ =
          P t₁ * spectralOp a u * P t₂ * Q₀ := by
        simp only [Matrix.conjTranspose_mul, hQ₀.eq, (hP t₁).eq, (hP t₂).eq, hG.eq,
          Matrix.mul_assoc]
      have hcyc :
          Matrix.trace (Q₀ * P t₁ * spectralOp a u * P t₂) =
            Matrix.trace (P t₁ * spectralOp a u * P t₂ * Q₀) := by
        have h1 : Q₀ * P t₁ * spectralOp a u * P t₂ =
            Q₀ * (P t₁ * spectralOp a u * P t₂) := by
          simp only [Matrix.mul_assoc]
        rw [h1, Matrix.trace_mul_comm]
      rw [hcyc, ← hadj]
    dsimp only [Θ]
    rw [htr, trace_conjTranspose_eq_star, RCLike.star_def, Complex.conj_im]
  · intro x y z
    rw [allRank_pairCluster_trace_eq a u (P x) (P y) (P z) (hP x) (hP y) (hP z)]
    rw [hQ_eq x, hQ_eq y, hQ_eq z]
    simp only [Matrix.trace_add, Complex.add_im]
    unfold cechCurl1
    have hyz : Complex.im (Matrix.trace (Q₀ * P z * spectralOp a u * P y)) = Θ y z := rfl
    have hzx : Complex.im (Matrix.trace (Q₀ * P x * spectralOp a u * P z)) = -Θ x z := by
      have htr :
          Matrix.trace (Q₀ * P x * spectralOp a u * P z) =
            Matrix.trace (Q₀ * P z * spectralOp a u * P x)ᴴ := by
        have hadj : (Q₀ * P z * spectralOp a u * P x)ᴴ =
            P x * spectralOp a u * P z * Q₀ := by
          simp only [Matrix.conjTranspose_mul, hQ₀.eq, (hP x).eq, (hP z).eq, hG.eq,
            Matrix.mul_assoc]
        have hcyc :
            Matrix.trace (Q₀ * P x * spectralOp a u * P z) =
              Matrix.trace (P x * spectralOp a u * P z * Q₀) := by
          have h1 : Q₀ * P x * spectralOp a u * P z =
              Q₀ * (P x * spectralOp a u * P z) := by
            simp only [Matrix.mul_assoc]
          rw [h1, Matrix.trace_mul_comm]
        rw [hcyc, ← hadj]
      dsimp only [Θ]
      rw [htr, trace_conjTranspose_eq_star, RCLike.star_def, Complex.conj_im]
    have hxy : Complex.im (Matrix.trace (Q₀ * P y * spectralOp a u * P x)) = Θ x y := rfl
    rw [hyz, hzx, hxy]
    ring

open Classical in
omit [DecidableEq V] in
/-- **Theorem 1e (Čech–Bianchi Isolation of the 3-Body Sector)**:
When 1-point expectations `Re⟨u_j|P_t|u_j⟩ = c_j` are patch-uniform, `d₂ Φ^{(2)} = 0` identically
and `d₂ Φ = d₂ Φ^{(3)}`. -/
theorem allRank_uniform_pairCluster_bianchi_eq_zero {M : ℕ} (P : ι → Matrix V V ℂ)
    (hP : ∀ t, (P t).IsHermitian) (a : Fin M → ℝ) (u : Fin M → (V → ℂ))
    (c : Fin M → ℝ)
    (hc : ∀ t j, Complex.re (star (u j) ⬝ᵥ (P t).mulVec (u j)) = c j)
    (x y z w : ι) :
    cechBianchi (fun i j k => pairClusterFlux a u (P i) (P j) (P k)) x y z w = 0 ∧
      cechBianchi (cechFlux P (spectralOp a u)) x y z w =
        cechBianchi (fun i j k => threeBodyFlux a u (P i) (P j) (P k)) x y z w := by
  have hex := allRank_uniform_pairCluster_is_exact P hP a u c hc
  dsimp only at hex
  have hcurl :
      (fun i j k => pairClusterFlux a u (P i) (P j) (P k)) =
        cechCurl1 (fun t₁ t₂ => Complex.im (Matrix.trace
          ((∑ j : Fin M, ((a j ^ 2 * c j : ℝ) : ℂ) • outerProj (u j)) *
            P t₂ * spectralOp a u * P t₁))) := by
    funext i j k
    exact hex.2 i j k
  have hpb : cechBianchi (fun i j k => pairClusterFlux a u (P i) (P j) (P k)) x y z w = 0 := by
    rw [hcurl]
    exact cechBianchi_curl_eq_zero _ x y z w
  refine ⟨hpb, ?_⟩
  unfold cechBianchi at hpb ⊢
  rw [cechFlux_eq_pairCluster_add_threeBody P hP a u y z w,
    cechFlux_eq_pairCluster_add_threeBody P hP a u x z w,
    cechFlux_eq_pairCluster_add_threeBody P hP a u x y w,
    cechFlux_eq_pairCluster_add_threeBody P hP a u x y z]
  linarith

end PairClusterExactness

/-! ### Group 2: Exact `4 × 4` Non-Uniform Patch-Density Defect Determinant & Mean-Balanced Cure -/

section RankTwoDeterminantLaw

variable {V ι : Type*} [Fintype V] [DecidableEq V]

omit [DecidableEq V] in
/-- **Theorem 2a (Exact `3 × 3` Determinant Law for Rank-2 Non-Uniform Čech Flux)**:
For `G₂ = a₁ |u⟩⟨u| + a₂ |v⟩⟨v|` (`a₁, a₂ : ℝ`) and any Hermitian family `P`,
`cechFlux P G₂ a b c = det [[μ_a, μ_b, μ_c], [x_a, x_b, x_c], [y_a, y_b, y_c]]`. -/
theorem rankTwo_cechFlux_eq_det3 {P : ι → Matrix V V ℂ}
    (hP : ∀ t, (P t).IsHermitian) (u v : V → ℂ) (a₁ a₂ : ℝ) (a b c : ι) :
    let G₂ : Matrix V V ℂ := (a₁ : ℂ) • outerProj u + (a₂ : ℂ) • outerProj v
    let μ : ι → ℝ := fun t =>
      a₁ ^ 2 * a₂ * Complex.re (star u ⬝ᵥ (P t).mulVec u) -
        a₁ * a₂ ^ 2 * Complex.re (star v ⬝ᵥ (P t).mulVec v)
    let x : ι → ℝ := fun t => Complex.re (star u ⬝ᵥ (P t).mulVec v)
    let y : ι → ℝ := fun t => Complex.im (star u ⬝ᵥ (P t).mulVec v)
    cechFlux P G₂ a b c =
      Matrix.det (Matrix.of ![![μ a, μ b, μ c], ![x a, x b, x c], ![y a, y b, y c]]) := by
  intro G₂ μ x y
  unfold cechFlux
  set U : Matrix V V ℂ := outerProj u
  set W : Matrix V V ℂ := outerProj v
  set s1 : ℂ := (a₁ : ℂ)
  set s2 : ℂ := (a₂ : ℂ)
  have hexp :
      P a * (s1 • U + s2 • W) * P c * (s1 • U + s2 • W) * P b * (s1 • U + s2 • W) =
        ((a₁ ^ 3 : ℝ) : ℂ) • (P a * U * P c * U * P b * U)
        + ((a₂ ^ 3 : ℝ) : ℂ) • (P a * W * P c * W * P b * W)
        + ((a₁ ^ 2 * a₂ : ℝ) : ℂ) • (P a * U * P c * U * P b * W)
        + ((a₁ ^ 2 * a₂ : ℝ) : ℂ) • (P a * U * P c * W * P b * U)
        + ((a₁ ^ 2 * a₂ : ℝ) : ℂ) • (P a * W * P c * U * P b * U)
        + ((a₁ * a₂ ^ 2 : ℝ) : ℂ) • (P a * U * P c * W * P b * W)
        + ((a₁ * a₂ ^ 2 : ℝ) : ℂ) • (P a * W * P c * U * P b * W)
        + ((a₁ * a₂ ^ 2 : ℝ) : ℂ) • (P a * W * P c * W * P b * U) := by
    have c1 : s1 * s1 * s1 = ((a₁ ^ 3 : ℝ) : ℂ) := by dsimp [s1]; push_cast; ring
    have c2 : s2 * s2 * s2 = ((a₂ ^ 3 : ℝ) : ℂ) := by dsimp [s2]; push_cast; ring
    have c3 : s1 * s1 * s2 = ((a₁ ^ 2 * a₂ : ℝ) : ℂ) := by dsimp [s1, s2]; push_cast; ring
    have c4 : s1 * s2 * s1 = ((a₁ ^ 2 * a₂ : ℝ) : ℂ) := by dsimp [s1, s2]; push_cast; ring
    have c5 : s2 * s1 * s1 = ((a₁ ^ 2 * a₂ : ℝ) : ℂ) := by dsimp [s1, s2]; push_cast; ring
    have c6 : s1 * s2 * s2 = ((a₁ * a₂ ^ 2 : ℝ) : ℂ) := by dsimp [s1, s2]; push_cast; ring
    have c7 : s2 * s1 * s2 = ((a₁ * a₂ ^ 2 : ℝ) : ℂ) := by dsimp [s1, s2]; push_cast; ring
    have c8 : s2 * s2 * s1 = ((a₁ * a₂ ^ 2 : ℝ) : ℂ) := by dsimp [s1, s2]; push_cast; ring
    simp only [Matrix.mul_add, Matrix.add_mul, Matrix.mul_smul, Matrix.smul_mul,
      smul_add, smul_smul, Matrix.mul_assoc]
    rw [← mul_assoc s1 s1 s1, c1, ← mul_assoc s2 s2 s2, c2,
      ← mul_assoc s1 s1 s2, c3, ← mul_assoc s1 s2 s1, c4,
      ← mul_assoc s2 s1 s1, c5, ← mul_assoc s1 s2 s2, c6,
      ← mul_assoc s2 s1 s2, c7, ← mul_assoc s2 s2 s1, c8]
    abel
  have h1a : (Matrix.trace (P a * U * P c * U * P b * U)).im = 0 :=
    allRank_oneBody_cechFlux_eq_zero (P a) (P b) (P c) (hP a) (hP b) (hP c) u
  have h1b : (Matrix.trace (P a * W * P c * W * P b * W)).im = 0 :=
    allRank_oneBody_cechFlux_eq_zero (P a) (P b) (P c) (hP a) (hP b) (hP c) v
  let α : ι → ℝ := fun t => Complex.re (star u ⬝ᵥ (P t).mulVec u)
  let β : ι → ℝ := fun t => Complex.re (star v ⬝ᵥ (P t).mulVec v)
  have hα : ∀ t, star u ⬝ᵥ (P t).mulVec u = (α t : ℂ) := fun t =>
    complex_eq_ofReal_re_of_im_zero (im_dotProduct_mulVec_self_isHermitian (hP t) u)
  have hβ : ∀ t, star v ⬝ᵥ (P t).mulVec v = (β t : ℂ) := fun t =>
    complex_eq_ofReal_re_of_im_zero (im_dotProduct_mulVec_self_isHermitian (hP t) v)
  have huv : ∀ t, star u ⬝ᵥ (P t).mulVec v = (x t : ℂ) + (y t : ℂ) * Complex.I := fun t =>
    Complex.ext (by simp [x]) (by simp [y])
  have hvu : ∀ t, star v ⬝ᵥ (P t).mulVec u = (x t : ℂ) - (y t : ℂ) * Complex.I := fun t => by
    have hst := (star_dotProduct_mulVec_isHermitian (hP t) u v).symm
    rw [hst, huv t]
    simp [RCLike.star_def, sub_eq_add_neg]
  dsimp only [G₂]
  change (Matrix.trace (P a * (s1 • U + s2 • W) * P c * (s1 • U + s2 • W) * P b * (s1 • U + s2 • W))).im = _
  rw [hexp]
  simp only [Matrix.trace_add, Complex.add_im, im_trace_real_smul, h1a, h1b, mul_zero]
  dsimp only [U, W]
  simp only [trace_mul_outerProj_three, hα, hβ, huv, hvu]
  simp only [Complex.add_im, Complex.sub_im, Complex.mul_im, Complex.mul_re,
    Complex.add_re, Complex.sub_re, Complex.ofReal_re, Complex.ofReal_im, Complex.I_re,
    Complex.I_im, mul_zero, zero_mul, add_zero, sub_zero, mul_one, zero_sub]
  rw [Matrix.det_fin_three]
  simp only [Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.cons_val_two,
    Matrix.head_cons, Matrix.tail_cons, μ, α, β]
  ring

private lemma det_fin_four (A : Matrix (Fin 4) (Fin 4) ℝ) :
    Matrix.det A =
      A 0 0 * (A 1 1 * A 2 2 * A 3 3 - A 1 1 * A 2 3 * A 3 2 - A 1 2 * A 2 1 * A 3 3 +
          A 1 2 * A 2 3 * A 3 1 + A 1 3 * A 2 1 * A 3 2 - A 1 3 * A 2 2 * A 3 1) -
        A 0 1 * (A 1 0 * A 2 2 * A 3 3 - A 1 0 * A 2 3 * A 3 2 - A 1 2 * A 2 0 * A 3 3 +
          A 1 2 * A 2 3 * A 3 0 + A 1 3 * A 2 0 * A 3 2 - A 1 3 * A 2 2 * A 3 0) +
        A 0 2 * (A 1 0 * A 2 1 * A 3 3 - A 1 0 * A 2 3 * A 3 1 - A 1 1 * A 2 0 * A 3 3 +
          A 1 1 * A 2 3 * A 3 0 + A 1 3 * A 2 0 * A 3 1 - A 1 3 * A 2 1 * A 3 0) -
        A 0 3 * (A 1 0 * A 2 1 * A 3 2 - A 1 0 * A 2 2 * A 3 1 - A 1 1 * A 2 0 * A 3 2 +
          A 1 1 * A 2 2 * A 3 0 + A 1 2 * A 2 0 * A 3 1 - A 1 2 * A 2 1 * A 3 0) := by
  rw [Matrix.det_succ_row_zero, Fin.sum_univ_four]
  simp only [Matrix.det_fin_three, Matrix.submatrix_apply, Fin.val_zero, Fin.val_one, Fin.val_two,
    pow_zero, one_mul, pow_one, neg_mul, pow_two]
  have h01 : (0 : Fin 4).succAbove 0 = 1 := by decide
  have h02 : (0 : Fin 4).succAbove 1 = 2 := by decide
  have h03 : (0 : Fin 4).succAbove 2 = 3 := by decide
  have h10 : (1 : Fin 4).succAbove 0 = 0 := by decide
  have h12 : (1 : Fin 4).succAbove 1 = 2 := by decide
  have h13 : (1 : Fin 4).succAbove 2 = 3 := by decide
  have h20 : (2 : Fin 4).succAbove 0 = 0 := by decide
  have h21 : (2 : Fin 4).succAbove 1 = 1 := by decide
  have h23 : (2 : Fin 4).succAbove 2 = 3 := by decide
  have h30 : (3 : Fin 4).succAbove 0 = 0 := by decide
  have h31 : (3 : Fin 4).succAbove 1 = 1 := by decide
  have h32 : (3 : Fin 4).succAbove 2 = 2 := by decide
  have hs0 : Fin.succ (0 : Fin 3) = 1 := rfl
  have hs1 : Fin.succ (1 : Fin 3) = 2 := rfl
  have hs2 : Fin.succ (2 : Fin 3) = 3 := rfl
  rw [hs0, hs1, hs2, h01, h02, h03, h10, h12, h13, h20, h21, h23, h30, h31, h32]
  norm_num
  ring

omit [DecidableEq V] in
/-- **Theorem 2b (Exact `4 × 4` Non-Uniform Patch-Density Defect Determinant)**:
For rank-2 `G₂`, `(d₂ Φ)(a, b, c, d)` equals the exact `4 × 4` determinant whose row 0 is
`(1, 1, 1, 1)` and row 1 is `(μ_a, μ_b, μ_c, μ_d)`. -/
theorem rankTwo_cechBianchi_eq_det4 {P : ι → Matrix V V ℂ}
    (hP : ∀ t, (P t).IsHermitian) (u v : V → ℂ) (a₁ a₂ : ℝ) (a b c d : ι) :
    let G₂ : Matrix V V ℂ := (a₁ : ℂ) • outerProj u + (a₂ : ℂ) • outerProj v
    let μ : ι → ℝ := fun t =>
      a₁ ^ 2 * a₂ * Complex.re (star u ⬝ᵥ (P t).mulVec u) -
        a₁ * a₂ ^ 2 * Complex.re (star v ⬝ᵥ (P t).mulVec v)
    let x : ι → ℝ := fun t => Complex.re (star u ⬝ᵥ (P t).mulVec v)
    let y : ι → ℝ := fun t => Complex.im (star u ⬝ᵥ (P t).mulVec v)
    cechBianchi (cechFlux P G₂) a b c d =
      Matrix.det (Matrix.of ![![(1 : ℝ), 1, 1, 1], ![μ a, μ b, μ c, μ d],
        ![x a, x b, x c, x d], ![y a, y b, y c, y d]]) := by
  intro G₂ μ x y
  unfold cechBianchi
  rw [rankTwo_cechFlux_eq_det3 hP u v a₁ a₂ b c d,
    rankTwo_cechFlux_eq_det3 hP u v a₁ a₂ a c d,
    rankTwo_cechFlux_eq_det3 hP u v a₁ a₂ a b d,
    rankTwo_cechFlux_eq_det3 hP u v a₁ a₂ a b c]
  rw [det_fin_four]
  simp only [Matrix.det_fin_three, Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one,
    Matrix.cons_val_two, Matrix.cons_val_three, Matrix.head_cons, Matrix.tail_cons]
  ring

omit [DecidableEq V] in
/-- **Theorem 2c (Mean-Balanced Normalization Annihilates the 2-Body Bianchi Leak)**:
If raw 1-point expectations scale with positive patch sizes `s_t` (`α_t = s_t c_u`, `β_t = s_t c_v`),
rescaling `P̂_t = (s_ref / s_t) • P_t` renders `μ̂_t` constant and forces `d₂ Φ(P̂, G₂) = 0`. -/
theorem rankTwo_balancedNorm_cechBianchi_eq_zero {P : ι → Matrix V V ℂ}
    (hP : ∀ t, (P t).IsHermitian) (u v : V → ℂ) (a₁ a₂ : ℝ)
    (s : ι → ℝ) (hs : ∀ t, s t ≠ 0) (s_ref c_u c_v : ℝ)
    (hα : ∀ t, Complex.re (star u ⬝ᵥ (P t).mulVec u) = s t * c_u)
    (hβ : ∀ t, Complex.re (star v ⬝ᵥ (P t).mulVec v) = s t * c_v)
    (a b c d : ι) :
    let P_hat : ι → Matrix V V ℂ := fun t => ((s_ref / s t : ℝ) : ℂ) • P t
    let G₂ : Matrix V V ℂ := (a₁ : ℂ) • outerProj u + (a₂ : ℂ) • outerProj v
    cechBianchi (cechFlux P_hat G₂) a b c d = 0 := by
  intro P_hat G₂
  have hP_hat : ∀ t, (P_hat t).IsHermitian := fun t => by
    ext i j
    simp only [P_hat, Matrix.conjTranspose_apply, Matrix.smul_apply, smul_eq_mul, star_mul']
    have hconj : star ((P t) j i) = (P t) i j := by
      have := congrArg (fun M : Matrix V V ℂ => M i j) (hP t).eq
      simpa [Matrix.conjTranspose_apply] using this
    rw [hconj, Complex.star_def, Complex.conj_ofReal]
  have hmu : ∀ t,
      a₁ ^ 2 * a₂ * Complex.re (star u ⬝ᵥ (P_hat t).mulVec u) -
        a₁ * a₂ ^ 2 * Complex.re (star v ⬝ᵥ (P_hat t).mulVec v) =
      (a₁ ^ 2 * a₂ * c_u - a₁ * a₂ ^ 2 * c_v) * s_ref := fun t => by
    have hru : Complex.re (star u ⬝ᵥ (P_hat t).mulVec u) = s_ref * c_u := by
      simp only [P_hat, Matrix.smul_mulVec, dotProduct_smul, smul_eq_mul, Complex.mul_re,
        Complex.ofReal_re, Complex.ofReal_im, zero_mul, sub_zero]
      rw [hα t]
      field_simp [hs t]
    have hrv : Complex.re (star v ⬝ᵥ (P_hat t).mulVec v) = s_ref * c_v := by
      simp only [P_hat, Matrix.smul_mulVec, dotProduct_smul, smul_eq_mul, Complex.mul_re,
        Complex.ofReal_re, Complex.ofReal_im, zero_mul, sub_zero]
      rw [hβ t]
      field_simp [hs t]
    rw [hru, hrv]
    ring
  rw [rankTwo_cechBianchi_eq_det4 hP_hat u v a₁ a₂ a b c d, det_fin_four]
  simp only [Matrix.of_apply, Matrix.cons_val_zero, Matrix.cons_val_one, Matrix.cons_val_two,
    Matrix.cons_val_three, Matrix.head_cons, Matrix.tail_cons, hmu]
  ring

end RankTwoDeterminantLaw

/-! ### Group 3: Liouville Parity Involution, Chowla Bridges & `{2, 3, 4}` Rational Witness -/

section LiouvilleParityInvolution

variable {V ι : Type*} [Fintype V] [DecidableEq V]

/-- Diagonal Liouville parity involution `Γ = diag(x ↦ (-1)^{ω(x)})`. -/
def liouvilleDiag (ω : V → ℕ) : Matrix V V ℂ :=
  Matrix.diagonal fun x => ((-1 : ℂ) ^ (ω x))

/-- **Theorem 3a**: `Γ² = 1`. -/
theorem liouvilleDiag_sq_eq_one (ω : V → ℕ) :
    liouvilleDiag ω * liouvilleDiag ω = 1 := by
  ext i j
  simp only [liouvilleDiag, Matrix.diagonal_mul_diagonal, Matrix.diagonal_apply, Matrix.one_apply]
  split_ifs with h
  · rw [← pow_add, ← two_mul, pow_mul]
    norm_num
  · rfl

omit [Fintype V] in
/-- **Theorem 3b**: `Γ` is Hermitian (`Γᴴ = Γ`). -/
theorem liouvilleDiag_isHermitian (ω : V → ℕ) :
    (liouvilleDiag ω).IsHermitian := by
  ext i j
  simp only [liouvilleDiag, Matrix.conjTranspose_apply, Matrix.diagonal_apply]
  by_cases h : j = i
  · subst h; simp
  · rw [if_neg h, if_neg (Ne.symm h), star_zero]

private lemma liouville_conj_apply (ω : V → ℕ) (A : Matrix V V ℂ) (x y : V) :
    (liouvilleDiag ω * A * liouvilleDiag ω) x y =
      ((-1 : ℂ) ^ (ω x)) * A x y * ((-1 : ℂ) ^ (ω y)) := by
  simp only [liouvilleDiag, Matrix.diagonal_mul, Matrix.mul_diagonal]

/-- **Theorem 3c (Multiplicative Edges Anticommute with `Γ`)**:
Any step operator `T` strictly advancing `ω` by `+1` yields `Γ (T + Tᴴ) Γ = -(T + Tᴴ)`. -/
theorem multStep_anticommutes_liouville (ω : V → ℕ) (T : Matrix V V ℂ)
    (hT : ∀ x y, T x y ≠ 0 → ω y = ω x + 1) :
    liouvilleDiag ω * (T + Tᴴ) * liouvilleDiag ω = -(T + Tᴴ) := by
  ext x y
  rw [liouville_conj_apply, Matrix.neg_apply, Matrix.add_apply, Matrix.conjTranspose_apply]
  have h1 : ((-1 : ℂ) ^ ω x) * T x y * ((-1 : ℂ) ^ ω y) = -T x y := by
    by_cases hxy : T x y = 0
    · simp [hxy]
    · rw [hT x y hxy, pow_succ]
      have hsq : ((-1 : ℂ) ^ ω x) * ((-1 : ℂ) ^ ω x) = 1 := by
        rw [← pow_add, ← two_mul, pow_mul]; norm_num
      calc ((-1 : ℂ) ^ ω x) * T x y * (((-1 : ℂ) ^ ω x) * (-1))
          = -(((-1 : ℂ) ^ ω x) * ((-1 : ℂ) ^ ω x)) * T x y := by ring
        _ = -1 * T x y := by rw [hsq]
        _ = -T x y := by ring
  have h2 : ((-1 : ℂ) ^ ω x) * star (T y x) * ((-1 : ℂ) ^ ω y) = -star (T y x) := by
    by_cases hyx : T y x = 0
    · simp [hyx]
    · rw [hT y x hyx, pow_succ]
      have hsq : ((-1 : ℂ) ^ ω y) * ((-1 : ℂ) ^ ω y) = 1 := by
        rw [← pow_add, ← two_mul, pow_mul]; norm_num
      calc ((-1 : ℂ) ^ ω y * (-1)) * star (T y x) * ((-1 : ℂ) ^ ω y)
          = -(((-1 : ℂ) ^ ω y) * ((-1 : ℂ) ^ ω y)) * star (T y x) := by ring
        _ = -1 * star (T y x) := by rw [hsq]
        _ = -star (T y x) := by ring
  calc ((-1 : ℂ) ^ ω x) * (T x y + star (T y x)) * ((-1 : ℂ) ^ ω y)
      = ((-1 : ℂ) ^ ω x) * T x y * ((-1 : ℂ) ^ ω y) +
          ((-1 : ℂ) ^ ω x) * star (T y x) * ((-1 : ℂ) ^ ω y) := by ring
    _ = -T x y + -star (T y x) := by rw [h1, h2]
    _ = -(T x y + star (T y x)) := by ring

/-- **Theorem 3d (Chowla Equal-Parity Bridges Commute with `Γ`)**:
Any bridge matrix `S` connecting vertices with equal Liouville parity satisfies `Γ S Γ = S`. -/
theorem equalParity_commutes_liouville (ω : V → ℕ) (S : Matrix V V ℂ)
    (hS : ∀ x y, S x y ≠ 0 → (-1 : ℂ) ^ (ω x) = (-1 : ℂ) ^ (ω y)) :
    liouvilleDiag ω * S * liouvilleDiag ω = S := by
  ext x y
  rw [liouville_conj_apply]
  by_cases hxy : S x y = 0
  · simp [hxy]
  · rw [← hS x y hxy]
    have hsq : ((-1 : ℂ) ^ ω x) * ((-1 : ℂ) ^ ω x) = 1 := by
      rw [← pow_add, ← two_mul, pow_mul]; norm_num
    calc ((-1 : ℂ) ^ ω x) * S x y * ((-1 : ℂ) ^ ω x)
        = (((-1 : ℂ) ^ ω x) * ((-1 : ℂ) ^ ω x)) * S x y := by ring
      _ = 1 * S x y := by rw [hsq]
      _ = S x y := one_mul _

/-- **Theorem 3e (Zero-Energy PV Resolvent Preserves Anticommutation)**:
If `Γ H Γ = -H` (`Γ = liouvilleDiag ω`), then the Cauchy PV resolvent at `E₀ = 0` also
anticommutes with `Γ`: `Γ pvResolvent H 0 η Γ = -pvResolvent H 0 η`. -/
theorem pvResolvent_zero_anticommutes (ω : V → ℕ) {H : Matrix V V ℂ}
    (hH : H.IsHermitian) (η : ℝ) (hη : η ≠ 0)
    (hanti : liouvilleDiag ω * H * liouvilleDiag ω = -H) :
    liouvilleDiag ω * pvResolvent H 0 η * liouvilleDiag ω = -pvResolvent H 0 η := by
  let Γ := liouvilleDiag ω
  have hΓ2 : Γ * Γ = 1 := liouvilleDiag_sq_eq_one ω
  have hΔ0 : pvDelta H 0 = H := by unfold pvDelta; simp
  let D := pvDenom H 0 η
  have hD_def : D = H * H + ((η ^ 2 : ℝ) : ℂ) • (1 : Matrix V V ℂ) := by
    dsimp only [D]; unfold pvDenom; rw [hΔ0]
  have hD_conj : Γ * D * Γ = D := by
    rw [hD_def, Matrix.mul_add, Matrix.add_mul, Matrix.mul_smul, Matrix.smul_mul,
      Matrix.mul_one, hΓ2]
    have hHH : Γ * (H * H) * Γ = H * H := by
      calc Γ * (H * H) * Γ
          = (Γ * H) * (Γ * Γ) * (H * Γ) := by
              rw [hΓ2, Matrix.mul_one]
              simp only [Matrix.mul_assoc]
        _ = (Γ * H * Γ) * (Γ * H * Γ) := by simp only [Matrix.mul_assoc]
        _ = (-H) * (-H) := by rw [hanti]
        _ = H * H := by simp
    rw [hHH]
  have hD_comm : Γ * D = D * Γ := by
    calc Γ * D = Γ * D * (Γ * Γ) := by rw [hΓ2, Matrix.mul_one]
      _ = (Γ * D * Γ) * Γ := by simp only [Matrix.mul_assoc]
      _ = D * Γ := by rw [hD_conj]
  have hD_det : IsUnit D.det :=
    (Matrix.isUnit_iff_isUnit_det D).mp (isUnit_pvDenom hH 0 η hη)
  have hD_left : D⁻¹ * D = 1 := Matrix.nonsing_inv_mul D hD_det
  have hD_right : D * D⁻¹ = 1 := Matrix.mul_nonsing_inv D hD_det
  have hDinv_comm : Γ * D⁻¹ = D⁻¹ * Γ := by
    calc Γ * D⁻¹ = (D⁻¹ * D) * Γ * D⁻¹ := by rw [hD_left, Matrix.one_mul]
      _ = D⁻¹ * (D * Γ) * D⁻¹ := by simp only [Matrix.mul_assoc]
      _ = D⁻¹ * (Γ * D) * D⁻¹ := by rw [← hD_comm]
      _ = D⁻¹ * Γ * (D * D⁻¹) := by simp only [Matrix.mul_assoc]
      _ = D⁻¹ * Γ := by rw [hD_right, Matrix.mul_one]
  have hDinv_conj : Γ * D⁻¹ * Γ = D⁻¹ := by
    rw [hDinv_comm, Matrix.mul_assoc, hΓ2, Matrix.mul_one]
  unfold pvResolvent
  rw [hΔ0]
  calc Γ * (H * D⁻¹) * Γ
      = (Γ * H) * (Γ * Γ) * (D⁻¹ * Γ) := by
          rw [hΓ2, Matrix.mul_one]
          simp only [Matrix.mul_assoc]
    _ = (Γ * H * Γ) * (Γ * D⁻¹ * Γ) := by simp only [Matrix.mul_assoc]
    _ = (-H) * D⁻¹ := by rw [hanti, hDinv_conj]
    _ = -(H * D⁻¹) := by simp

private lemma liouvilleDiag_comm_diagonal (ω : V → ℕ) (d : V → ℂ) :
    liouvilleDiag ω * Matrix.diagonal d = Matrix.diagonal d * liouvilleDiag ω := by
  simp only [liouvilleDiag, Matrix.diagonal_mul_diagonal]
  congr 1; funext x; ring

/-- **Theorem 3f & 3g (Parity-Twin Bilinear Blindness & Signed Flux Flip)**:
Under parity-twin inversion `G' = -Γ G Γ` (`Γ = liouvilleDiag ω`), every diagonal observable
family `P` sees the exact same 2-point bilinear overlap `Tr(P_a G' P_b G') = Tr(P_a G P_b G)`
while the 3-point Čech–Wilson flux flips sign (`Φ(G') = -Φ(G)`). -/
theorem parityTwin_pvZero_bilinear_eq_and_flux_neg (ω : V → ℕ) (G : Matrix V V ℂ)
    (P : ι → Matrix V V ℂ) (hdiag : ∀ t, ∃ d : V → ℂ, P t = Matrix.diagonal d) :
    let G' : Matrix V V ℂ := -(liouvilleDiag ω * G * liouvilleDiag ω)
    (∀ a b, Matrix.trace (P a * G' * P b * G') = Matrix.trace (P a * G * P b * G)) ∧
      (∀ a b c, cechFlux P G' a b c = -cechFlux P G a b c) := by
  intro G'
  let Γ := liouvilleDiag ω
  have hΓ2 : Γ * Γ = 1 := liouvilleDiag_sq_eq_one ω
  have hcomm : ∀ t, P t * Γ = Γ * P t := fun t => by
    rcases hdiag t with ⟨d, hd⟩
    rw [hd, liouvilleDiag_comm_diagonal]
  have hcomm' : ∀ t, Γ * P t = P t * Γ := fun t => (hcomm t).symm
  refine ⟨?_, ?_⟩
  · intro a b
    have hmat : P a * G' * P b * G' = Γ * (P a * G * P b * G) * Γ := by
      dsimp only [G']
      calc P a * -(Γ * G * Γ) * P b * -(Γ * G * Γ)
          = (P a * Γ) * G * (Γ * P b * Γ) * G * Γ := by
              simp only [Matrix.mul_neg, Matrix.neg_mul, neg_neg, Matrix.mul_assoc]
        _ = (Γ * P a) * G * (P b * (Γ * Γ)) * G * Γ := by
              rw [hcomm a, hcomm' b, Matrix.mul_assoc (P b) Γ Γ]
        _ = Γ * (P a * G * P b * G) * Γ := by
              rw [hΓ2, Matrix.mul_one]; simp only [Matrix.mul_assoc]
    rw [hmat, Matrix.trace_mul_comm, ← Matrix.mul_assoc, hΓ2, Matrix.one_mul]
  · intro a b c
    unfold cechFlux
    have hmat : P a * G' * P c * G' * P b * G' = -(Γ * (P a * G * P c * G * P b * G) * Γ) := by
      dsimp only [G']
      calc P a * -(Γ * G * Γ) * P c * -(Γ * G * Γ) * P b * -(Γ * G * Γ)
          = -((P a * Γ) * G * (Γ * P c * Γ) * G * (Γ * P b * Γ) * G * Γ) := by
              simp only [Matrix.mul_neg, Matrix.neg_mul, neg_neg, Matrix.mul_assoc]
        _ = -((Γ * P a) * G * (P c * (Γ * Γ)) * G * (P b * (Γ * Γ)) * G * Γ) := by
              rw [hcomm a, hcomm' c, hcomm' b, Matrix.mul_assoc (P c) Γ Γ,
                Matrix.mul_assoc (P b) Γ Γ]
        _ = -(Γ * (P a * G * P c * G * P b * G) * Γ) := by
              simp only [hΓ2, Matrix.mul_one, Matrix.mul_assoc]
    rw [hmat, Matrix.trace_neg, Complex.neg_im, Matrix.trace_mul_comm, ← Matrix.mul_assoc,
      hΓ2, Matrix.one_mul]

/-- **Theorem 3h (Exact Bipartite Zero-Energy PV Flatness)**:
If `Γ G Γ = -G`, then for any diagonal cover `P`, `cechFlux P G a b c = 0`. -/
theorem bipartite_pvZero_cechFlux_eq_zero (ω : V → ℕ) (G : Matrix V V ℂ)
    (P : ι → Matrix V V ℂ) (hdiag : ∀ t, ∃ d : V → ℂ, P t = Matrix.diagonal d)
    (hanti : liouvilleDiag ω * G * liouvilleDiag ω = -G) (a b c : ι) :
    cechFlux P G a b c = 0 := by
  have htw := (parityTwin_pvZero_bilinear_eq_and_flux_neg ω G P hdiag).2 a b c
  have hG' : -(liouvilleDiag ω * G * liouvilleDiag ω) = G := by rw [hanti, neg_neg]
  rw [hG'] at htw
  linarith

/-- The `{2, 3, 4}` integer witness matrix (`H_{01}=H_{12}=1`, `H_{02}=+i`, Hermitian conjugates below). -/
def H_234 : Matrix (Fin 3) (Fin 3) ℂ :=
  ![![0, 1, Complex.I], ![1, 0, 1], ![-Complex.I, 1, 0]]

private lemma H_234_apply (i j : Fin 3) :
    H_234 i j =
      match i.val, j.val with
      | 0, 1 => 1
      | 1, 0 => 1
      | 1, 2 => 1
      | 2, 1 => 1
      | 0, 2 => Complex.I
      | 2, 0 => -Complex.I
      | _, _ => 0 := by
  fin_cases i <;> fin_cases j <;> simp [H_234]

private lemma P_tri_eq_diagonal (a : Fin 3) :
    P_tri a = Matrix.diagonal (fun i : Fin 3 => if i = a then (1 : ℂ) else 0) := by
  ext i j
  simp only [P_tri, Matrix.of_apply, Matrix.diagonal_apply]
  by_cases hij : i = j
  · subst hij; simp
  · simp [hij]; intro h1 h2; exact hij (h1.trans h2.symm)

/-- **Theorem 3i (Exact Rational `{2, 3, 4}` Arithmetic Triangle Witness)**:
On `{2, 3, 4}` (`ω = [1, 1, 2]`), `H_234` is Hermitian with `H³ = 3H`, `G₁ = (1/4) H_234` solves
`(H² + I)⁻¹ H` (`η = 1`), its parity twin `G₁' = -Γ G₁ Γ` produces the exact same off-diagonal
2-point matrix `1/16` while flipping `cechFlux` from `+1/64` to `-1/64`. -/
theorem arithTriangle_234_witness :
    let ω : Fin 3 → ℕ := fun i => ![1, 1, 2] i
    let Γ := liouvilleDiag ω
    let G₁ : Matrix (Fin 3) (Fin 3) ℂ := ((1 / 4 : ℝ) : ℂ) • H_234
    let G₁' : Matrix (Fin 3) (Fin 3) ℂ := -(Γ * G₁ * Γ)
    H_234.IsHermitian ∧
      H_234 * H_234 * H_234 = (3 : ℂ) • H_234 ∧
      G₁ * (H_234 * H_234 + 1) = H_234 ∧
      (∀ a b : Fin 3, a ≠ b →
        Matrix.trace (P_tri a * G₁ * P_tri b * G₁) = (1 / 16 : ℂ) ∧
        Matrix.trace (P_tri a * G₁' * P_tri b * G₁') = (1 / 16 : ℂ)) ∧
      cechFlux P_tri G₁ 0 1 2 = 1 / 64 ∧
      cechFlux P_tri G₁' 0 1 2 = -1 / 64 := by
  intro ω Γ G₁ G₁'
  have hHerm : H_234.IsHermitian := by
    ext i j
    simp only [Matrix.conjTranspose_apply]
    fin_cases i <;> fin_cases j <;> simp [H_234_apply]
  have hCube : H_234 * H_234 * H_234 = (3 : ℂ) • H_234 := by
    ext i j
    simp only [Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul, Fin.sum_univ_three]
    fin_cases i <;> fin_cases j <;>
      simp [H_234_apply] <;> ring_nf
  have hRes : G₁ * (H_234 * H_234 + 1) = H_234 := by
    dsimp only [G₁]
    rw [Matrix.smul_mul, Matrix.mul_add, Matrix.mul_one, ← Matrix.mul_assoc, hCube]
    ext i j
    simp only [Matrix.smul_apply, Matrix.add_apply, smul_eq_mul]
    push_cast
    ring
  have hFlux : cechFlux P_tri G₁ 0 1 2 = 1 / 64 := by
    unfold cechFlux
    dsimp only [G₁]
    simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
      Fin.sum_univ_three, P_tri, H_234_apply]
    norm_num
  have hdiagP : ∀ t : Fin 3, ∃ d : Fin 3 → ℂ, P_tri t = Matrix.diagonal d := fun t =>
    ⟨_, P_tri_eq_diagonal t⟩
  have hTwin := parityTwin_pvZero_bilinear_eq_and_flux_neg ω G₁ P_tri hdiagP
  dsimp only at hTwin
  have hBil : ∀ a b : Fin 3, a ≠ b →
      Matrix.trace (P_tri a * G₁ * P_tri b * G₁) = (1 / 16 : ℂ) ∧
      Matrix.trace (P_tri a * G₁' * P_tri b * G₁') = (1 / 16 : ℂ) := by
    intro a b hab
    have h1 : Matrix.trace (P_tri a * G₁ * P_tri b * G₁) = (1 / 16 : ℂ) := by
      dsimp only [G₁]
      fin_cases a <;> fin_cases b
      · exact absurd rfl hab
      · simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
          Fin.sum_univ_three, P_tri, H_234_apply]; norm_num
      · simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
          Fin.sum_univ_three, P_tri, H_234_apply]; ring_nf; simp [Complex.I_sq]; norm_num
      · simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
          Fin.sum_univ_three, P_tri, H_234_apply]; norm_num
      · exact absurd rfl hab
      · simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
          Fin.sum_univ_three, P_tri, H_234_apply]; norm_num
      · simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
          Fin.sum_univ_three, P_tri, H_234_apply]; ring_nf; simp [Complex.I_sq]; norm_num
      · simp [Matrix.trace, Matrix.diag, Matrix.mul_apply, Matrix.smul_apply, smul_eq_mul,
          Fin.sum_univ_three, P_tri, H_234_apply]; norm_num
      · exact absurd rfl hab
    refine ⟨h1, ?_⟩
    rw [hTwin.1 a b, h1]
  have hFlux' : cechFlux P_tri G₁' 0 1 2 = -1 / 64 := by
    rw [hTwin.2 0 1 2, hFlux]
    norm_num
  exact ⟨hHerm, hCube, hRes, hBil, hFlux, hFlux'⟩

end LiouvilleParityInvolution

/-! ### Group 4: Mertens Divisibility Nerve Identity -/

section MertensNerve

/-- Primes up to `X`. -/
def primesUpTo (X : ℕ) : Finset ℕ :=
  (Finset.Icc 2 X).filter Nat.Prime

/-- Squarefree prime-simplex divisibility nerve `N_div(X)`: non-empty sets `σ ⊆ Primes(X)` with `∏ p ∈ σ, p ≤ X`. -/
def divisibilityNerve (X : ℕ) : Finset (Finset ℕ) :=
  (primesUpTo X).powerset.filter (fun σ => σ.Nonempty ∧ (∏ p ∈ σ, p) ≤ X)

private lemma squarefree_finset_prod_of_prime (σ : Finset ℕ) (hσ : ∀ p ∈ σ, p.Prime) :
    Squarefree (∏ p ∈ σ, p) := by
  classical
  induction σ using Finset.induction with
  | empty => simp
  | @insert a s has ih =>
    have ha : a.Prime := hσ a (Finset.mem_insert_self a s)
    have hs : ∀ p ∈ s, p.Prime := fun p hp => hσ p (Finset.mem_insert_of_mem hp)
    rw [Finset.prod_insert has]
    have hcop : Nat.Coprime a (∏ p ∈ s, p) := by
      refine Nat.Coprime.prod_right fun q hq => ?_
      have hq_prime : q.Prime := hs q hq
      have hne : a ≠ q := fun heq => has (heq ▸ hq)
      exact ha.coprime_iff_not_dvd.mpr fun hdvd =>
        hne ((hq_prime.dvd_iff_eq ha.ne_one).mp hdvd).symm
    exact (Nat.squarefree_mul hcop).mpr ⟨ha.squarefree, ih hs⟩

private lemma two_le_prod_of_nonempty_prime (σ : Finset ℕ) (hne : σ.Nonempty)
    (hσ : ∀ p ∈ σ, p.Prime) : 2 ≤ ∏ p ∈ σ, p := by
  classical
  rcases hne with ⟨a, ha⟩
  rw [← Finset.mul_prod_erase σ (fun p => p) ha]
  have ha2 : 2 ≤ a := (hσ a ha).two_le
  have hrest : 1 ≤ ∏ p ∈ σ.erase a, p :=
    Finset.one_le_prod' fun p hp => (hσ p (Finset.mem_of_mem_erase hp)).one_lt.le
  nlinarith

private lemma cardFactors_eq_primeFactors_card_of_squarefree {n : ℕ} (hn : Squarefree n) :
    ArithmeticFunction.cardFactors n = n.primeFactors.card := by
  rw [ArithmeticFunction.cardFactors_apply, ← Nat.toFinset_factors, List.card_toFinset,
    hn.nodup_primeFactorsList.dedup]

open Classical in
/-- **Theorem 4 (Mertens Divisibility Nerve Identity)**:
For every `X ≥ 1`, the reduced Euler characteristic `1 - χ(N_div(X))` of the divisibility
nerve over `R_X = {1, ..., X}` equals the exact Mertens sum `∑_{n=1}^X μ(n)`. -/
theorem divisibilityNerve_reducedEuler_eq_mertens (X : ℕ) (hX : 1 ≤ X) :
    (1 : ℤ) - ∑ σ ∈ divisibilityNerve X, ((-1 : ℤ) ^ (σ.card - 1)) =
      ∑ n ∈ Finset.Icc 1 X, (ArithmeticFunction.moebius n : ℤ) := by
  have hIcc : Finset.Icc 1 X = insert 1 (Finset.Icc 2 X) := by
    ext n
    simp only [Finset.mem_insert, Finset.mem_Icc]
    omega
  have h1_notMem : (1 : ℕ) ∉ Finset.Icc 2 X := by simp
  rw [hIcc, Finset.sum_insert h1_notMem, ArithmeticFunction.moebius_apply_one]
  let SF : Finset ℕ := (Finset.Icc 2 X).filter Squarefree
  have hSF :
      ∑ n ∈ Finset.Icc 2 X, (ArithmeticFunction.moebius n : ℤ) =
        ∑ n ∈ SF, (ArithmeticFunction.moebius n : ℤ) := by
    rw [← Finset.sum_filter_add_sum_filter_not (Finset.Icc 2 X) Squarefree]
    have hzero :
        ∑ n ∈ (Finset.Icc 2 X).filter (fun n => ¬ Squarefree n),
            (ArithmeticFunction.moebius n : ℤ) = 0 := by
      refine Finset.sum_eq_zero fun n hn => ?_
      rw [Finset.mem_filter] at hn
      exact ArithmeticFunction.moebius_eq_zero_of_not_squarefree hn.2
    rw [hzero, add_zero]
  rw [hSF]
  have hbij :
      ∑ n ∈ SF, (ArithmeticFunction.moebius n : ℤ) =
        - ∑ σ ∈ divisibilityNerve X, ((-1 : ℤ) ^ (σ.card - 1)) := by
    have hsum_eq :
        ∑ σ ∈ divisibilityNerve X, (-((-1 : ℤ) ^ (σ.card - 1))) =
          ∑ n ∈ SF, (ArithmeticFunction.moebius n : ℤ) := by
      refine Finset.sum_nbij (fun σ => ∏ p ∈ σ, p) ?_ ?_ ?_ ?_
      · intro σ hσ
        rw [divisibilityNerve, Finset.mem_filter, Finset.mem_powerset] at hσ
        rcases hσ with ⟨hσ_sub, hσ_ne, hσ_le⟩
        have hp : ∀ p ∈ σ, p.Prime := fun p hpσ => by
          have hm := hσ_sub hpσ
          rw [primesUpTo, Finset.mem_filter] at hm
          exact hm.2
        dsimp only [SF]
        rw [Finset.mem_filter, Finset.mem_Icc]
        exact ⟨⟨two_le_prod_of_nonempty_prime σ hσ_ne hp, hσ_le⟩,
          squarefree_finset_prod_of_prime σ hp⟩
      · intro σ₁ hσ₁ σ₂ hσ₂ heq
        rw [Finset.mem_coe, divisibilityNerve, Finset.mem_filter, Finset.mem_powerset] at hσ₁ hσ₂
        have hp1 : ∀ p ∈ σ₁, p.Prime := fun p hp => by
          have hm := hσ₁.1 hp
          rw [primesUpTo, Finset.mem_filter] at hm
          exact hm.2
        have hp2 : ∀ p ∈ σ₂, p.Prime := fun p hp => by
          have hm := hσ₂.1 hp
          rw [primesUpTo, Finset.mem_filter] at hm
          exact hm.2
        have heqf : (∏ p ∈ σ₁, p).primeFactors = (∏ p ∈ σ₂, p).primeFactors :=
          congrArg Nat.primeFactors heq
        rwa [Nat.primeFactors_prod hp1, Nat.primeFactors_prod hp2] at heqf
      · intro n hn
        rw [Finset.mem_coe, Finset.mem_filter, Finset.mem_Icc] at hn
        rcases hn with ⟨⟨hn2, hnX⟩, hn_sq⟩
        refine ⟨n.primeFactors, ?_, Nat.prod_primeFactors_of_squarefree hn_sq⟩
        rw [Finset.mem_coe, divisibilityNerve, Finset.mem_filter, Finset.mem_powerset]
        have hn_pos : 0 < n := by omega
        refine ⟨fun p hp => ?_, Nat.nonempty_primeFactors.mpr (by omega), ?_⟩
        · have hp_pr := Nat.prime_of_mem_primeFactors hp
          have hp_dvd := Nat.dvd_of_mem_primeFactors hp
          have hp_le : p ≤ n := Nat.le_of_dvd hn_pos hp_dvd
          rw [primesUpTo, Finset.mem_filter, Finset.mem_Icc]
          exact ⟨⟨hp_pr.two_le, hp_le.trans hnX⟩, hp_pr⟩
        · rw [Nat.prod_primeFactors_of_squarefree hn_sq]
          exact hnX
      · intro σ hσ
        rw [divisibilityNerve, Finset.mem_filter, Finset.mem_powerset] at hσ
        rcases hσ with ⟨hσ_sub, hσ_ne, _⟩
        have hp : ∀ p ∈ σ, p.Prime := fun p h => by
          have hm := hσ_sub h
          rw [primesUpTo, Finset.mem_filter] at hm
          exact hm.2
        have hsq : Squarefree (∏ p ∈ σ, p) := squarefree_finset_prod_of_prime σ hp
        rw [ArithmeticFunction.moebius_apply_of_squarefree hsq,
          cardFactors_eq_primeFactors_card_of_squarefree hsq,
          Nat.primeFactors_prod hp]
        have hpos : 1 ≤ σ.card := Finset.Nonempty.card_pos hσ_ne
        cases hσ_c : σ.card with
        | zero => omega
        | succ k => simp [pow_succ]
    rw [← hsum_eq, Finset.sum_neg_distrib]
  rw [hbij]
  ring

end MertensNerve

end IncommensurateCut.NTCarry
