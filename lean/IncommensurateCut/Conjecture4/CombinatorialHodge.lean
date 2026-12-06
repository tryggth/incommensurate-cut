import Mathlib.Analysis.InnerProductSpace.PiL2
import Mathlib.LinearAlgebra.Matrix.DotProduct
import Mathlib.Tactic

/-!
# Eckmann Combinatorial 2-Hodge Orthogonal Decomposition & Homological Cycle Pairing
(Conjecture 4, Theorem 3)

For finite real coboundary matrices `D1 : Matrix (Fin n2) (Fin n1) ℝ` and
`D2 : Matrix (Fin n3) (Fin n2) ℝ` forming a cochain complex (`D2 * D1 = 0`), define the
combinatorial 2-Hodge Laplacian `hodgeLap2 D1 D2 := D1 * D1ᵀ + D2ᵀ * D2`.
Throughout, `α : Fin n1 → ℝ` denotes a 1-cochain, `β : Fin n3 → ℝ` denotes a 3-cochain,
and `h : Fin n2 → ℝ` denotes a harmonic (or closed) 2-cochain.

1. **Exact–Coexact Orthogonality (`exact_orthog_coexact`)**:
   `(D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0`.
2. **Harmonic Kernel Characterization (`hodgeLap2_ker_iff`)**:
   `(hodgeLap2 D1 D2).mulVec h = 0 ↔ D1ᵀ.mulVec h = 0 ∧ D2.mulVec h = 0`.
3. **Eckmann 2-Hodge Existence Theorem (`exists_hodge_decomposition`)**:
   For every `Φ : Fin n2 → ℝ`, there exist `α : Fin n1 → ℝ`, `β : Fin n3 → ℝ`, and
   `h : Fin n2 → ℝ` with `(hodgeLap2 D1 D2).mulVec h = 0` and
   `Φ = D1.mulVec α + D2ᵀ.mulVec β + h`.
4. **Pythagorean 2-Hodge Decomposition (`hodge_pythagorean_norm`)**:
   If `Φ = D1.mulVec α + D2ᵀ.mulVec β + h` with `(hodgeLap2 D1 D2).mulVec h = 0`, then
   `Φ ⬝ᵥ Φ = (D1.mulVec α) ⬝ᵥ (D1.mulVec α) + (D2ᵀ.mulVec β) ⬝ᵥ (D2ᵀ.mulVec β) + h ⬝ᵥ h`.
5. **Homological Slice Invariance & Exact-Cycle Vanishing (`cycle_pairing_homology_invariant`)**:
   If `Z0` is a closed 2-cycle (`D1ᵀ.mulVec Z0 = 0`) and `Z1 - Z0 = D2ᵀ.mulVec β` is a
   3-boundary, then every closed/harmonic 2-cochain `h` (`D2.mulVec h = 0`) satisfies
   `h ⬝ᵥ Z1 = h ⬝ᵥ Z0`, and every exact 2-cochain satisfies `(D1.mulVec α) ⬝ᵥ Z0 = 0`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix WithLp

section CombinatorialHodge

variable {n1 n2 n3 : ℕ}

/-- Eckmann's combinatorial 2-Hodge Laplacian `Δ₂ := D₁ D₁ᵀ + D₂ᵀ D₂`. -/
def hodgeLap2 (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ) :
    Matrix (Fin n2) (Fin n2) ℝ :=
  D1 * D1ᵀ + D2ᵀ * D2

/-- Adjoint identity for real matrices: `(A *ᵥ x) ⬝ᵥ y = x ⬝ᵥ (Aᵀ *ᵥ y)`. -/
lemma dotProduct_mulVec_transpose {m k : ℕ} (A : Matrix (Fin m) (Fin k) ℝ)
    (x : Fin k → ℝ) (y : Fin m → ℝ) :
    (A.mulVec x) ⬝ᵥ y = x ⬝ᵥ (Aᵀ.mulVec y) := by
  simp only [dotProduct, Matrix.mulVec, Matrix.transpose_apply, Finset.sum_mul, Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun j _ => Finset.sum_congr rfl fun i _ => ?_
  ring

/-- Reverse adjoint identity: `x ⬝ᵥ (Aᵀ *ᵥ y) = (A *ᵥ x) ⬝ᵥ y`. -/
lemma dotProduct_transpose_mulVec {m k : ℕ} (A : Matrix (Fin m) (Fin k) ℝ)
    (x : Fin k → ℝ) (y : Fin m → ℝ) :
    x ⬝ᵥ (Aᵀ.mulVec y) = (A.mulVec x) ⬝ᵥ y :=
  (dotProduct_mulVec_transpose A x y).symm

/-- Nonnegativity of real Euclidean squared norm `v ⬝ᵥ v ≥ 0`. -/
lemma dotProduct_self_nonneg {m : ℕ} (v : Fin m → ℝ) : 0 ≤ v ⬝ᵥ v := by
  simp only [dotProduct]
  exact Finset.sum_nonneg fun i _ => mul_self_nonneg (v i)

/-- Real Euclidean squared norm vanishes iff the vector is identically zero. -/
lemma dotProduct_self_eq_zero_iff {m : ℕ} (v : Fin m → ℝ) : v ⬝ᵥ v = 0 ↔ v = 0 := by
  constructor
  · intro h
    simp only [dotProduct] at h
    have hall : ∀ i ∈ (Finset.univ : Finset (Fin m)), v i * v i = 0 :=
      (Finset.sum_eq_zero_iff_of_nonneg (fun i _ => mul_self_nonneg (v i))).mp h
    funext i
    exact mul_self_eq_zero.mp (hall i (Finset.mem_univ i))
  · rintro rfl
    simp

/-- **Main Theorem 3a (Exact–Coexact Orthogonality)**:
Whenever `D2 * D1 = 0`, `im(D1) ⊥ im(D2ᵀ)`. -/
theorem exact_orthog_coexact
    {D1 : Matrix (Fin n2) (Fin n1) ℝ} {D2 : Matrix (Fin n3) (Fin n2) ℝ}
    (h_complex : D2 * D1 = 0) (α : Fin n1 → ℝ) (β : Fin n3 → ℝ) :
    (D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0 := by
  rw [dotProduct_transpose_mulVec D2 (D1.mulVec α) β, Matrix.mulVec_mulVec, h_complex,
    Matrix.zero_mulVec, zero_dotProduct]

/-- **Main Theorem 3b (Harmonic Kernel Characterization)**:
`Δ₂ h = 0 ↔ D₁ᵀ h = 0 ∧ D₂ h = 0` (simultaneously divergence-free and Bianchi-closed). -/
theorem hodgeLap2_ker_iff
    (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ) (h : Fin n2 → ℝ) :
    (hodgeLap2 D1 D2).mulVec h = 0 ↔ D1ᵀ.mulVec h = 0 ∧ D2.mulVec h = 0 := by
  constructor
  · intro hker
    have hquad : h ⬝ᵥ ((hodgeLap2 D1 D2).mulVec h) = 0 := by
      rw [hker, dotProduct_zero]
    have hexpand :
        h ⬝ᵥ ((hodgeLap2 D1 D2).mulVec h) =
          (D1ᵀ.mulVec h) ⬝ᵥ (D1ᵀ.mulVec h) + (D2.mulVec h) ⬝ᵥ (D2.mulVec h) := by
      unfold hodgeLap2
      rw [Matrix.add_mulVec, dotProduct_add, ← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec]
      have h1 : h ⬝ᵥ (D1.mulVec (D1ᵀ.mulVec h)) = (D1ᵀ.mulVec h) ⬝ᵥ (D1ᵀ.mulVec h) := by
        rw [dotProduct_comm, dotProduct_mulVec_transpose]
      have h2 : h ⬝ᵥ (D2ᵀ.mulVec (D2.mulVec h)) = (D2.mulVec h) ⬝ᵥ (D2.mulVec h) := by
        rw [dotProduct_transpose_mulVec]
      rw [h1, h2]
    rw [hexpand] at hquad
    have hnn1 : 0 ≤ (D1ᵀ.mulVec h) ⬝ᵥ (D1ᵀ.mulVec h) := dotProduct_self_nonneg _
    have hnn2 : 0 ≤ (D2.mulVec h) ⬝ᵥ (D2.mulVec h) := dotProduct_self_nonneg _
    have h01 : (D1ᵀ.mulVec h) ⬝ᵥ (D1ᵀ.mulVec h) = 0 := by linarith
    have h02 : (D2.mulVec h) ⬝ᵥ (D2.mulVec h) = 0 := by linarith
    exact ⟨(dotProduct_self_eq_zero_iff _).mp h01, (dotProduct_self_eq_zero_iff _).mp h02⟩
  · rintro ⟨h1, h2⟩
    unfold hodgeLap2
    rw [Matrix.add_mulVec, ← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec, h1, h2,
      Matrix.mulVec_zero, Matrix.mulVec_zero, add_zero]

/-- **Main Theorem 3e (Eckmann Combinatorial 2-Hodge Existence Theorem)**:
For any finite real cochain complex `D2 * D1 = 0`, every 2-cochain `Φ : Fin n2 → ℝ`
admits an exact orthogonal Hodge decomposition `Φ = D₁ α + D₂ᵀ β + h` with `Δ₂ h = 0`. -/
theorem exists_hodge_decomposition
    {D1 : Matrix (Fin n2) (Fin n1) ℝ} {D2 : Matrix (Fin n3) (Fin n2) ℝ}
    (h_complex : D2 * D1 = 0) (Φ : Fin n2 → ℝ) :
    ∃ (α : Fin n1 → ℝ) (β : Fin n3 → ℝ) (h : Fin n2 → ℝ),
      (hodgeLap2 D1 D2).mulVec h = 0 ∧ Φ = D1.mulVec α + D2ᵀ.mulVec β + h := by
  let E1 : Submodule ℝ (EuclideanSpace ℝ (Fin n2)) := LinearMap.range D1.toEuclideanLin
  let E2 : Submodule ℝ (EuclideanSpace ℝ (Fin n2)) := LinearMap.range D2ᵀ.toEuclideanLin
  let v : EuclideanSpace ℝ (Fin n2) := toLp 2 Φ
  let u1 : EuclideanSpace ℝ (Fin n2) := E1.starProjection v
  let r1 : EuclideanSpace ℝ (Fin n2) := v - u1
  let u2 : EuclideanSpace ℝ (Fin n2) := E2.starProjection r1
  let h_lp : EuclideanSpace ℝ (Fin n2) := r1 - u2
  obtain ⟨x, hx⟩ : u1 ∈ E1 := Submodule.starProjection_apply_mem E1 v
  obtain ⟨y, hy⟩ : u2 ∈ E2 := Submodule.starProjection_apply_mem E2 r1
  have hr1_orth : r1 ∈ E1ᗮ := Submodule.sub_starProjection_mem_orthogonal v
  have hh_orth : h_lp ∈ E2ᗮ := Submodule.sub_starProjection_mem_orthogonal r1
  have hx' : ofLp u1 = D1.mulVec (ofLp x) := by
    rw [← hx]
    rfl
  have hy' : ofLp u2 = D2ᵀ.mulVec (ofLp y) := by
    rw [← hy]
    rfl
  have hr1_ker : D1ᵀ.mulVec (ofLp r1) = 0 := by
    have hmem : D1.toEuclideanLin (toLp 2 (D1ᵀ.mulVec (ofLp r1))) ∈ E1 := ⟨_, rfl⟩
    have hin : inner ℝ (D1.toEuclideanLin (toLp 2 (D1ᵀ.mulVec (ofLp r1)))) r1 = 0 :=
      (Submodule.mem_orthogonal E1 r1).mp hr1_orth _ hmem
    have hdot : (D1.mulVec (D1ᵀ.mulVec (ofLp r1))) ⬝ᵥ (ofLp r1) = 0 := by
      simpa [PiLp.inner_apply, dotProduct, mul_comm] using hin
    rw [dotProduct_mulVec_transpose] at hdot
    exact (dotProduct_self_eq_zero_iff _).mp hdot
  have hh_ker2 : D2.mulVec (ofLp h_lp) = 0 := by
    have hmem : D2ᵀ.toEuclideanLin (toLp 2 (D2.mulVec (ofLp h_lp))) ∈ E2 := ⟨_, rfl⟩
    have hin : inner ℝ (D2ᵀ.toEuclideanLin (toLp 2 (D2.mulVec (ofLp h_lp)))) h_lp = 0 :=
      (Submodule.mem_orthogonal E2 h_lp).mp hh_orth _ hmem
    have hdot : (D2ᵀ.mulVec (D2.mulVec (ofLp h_lp))) ⬝ᵥ (ofLp h_lp) = 0 := by
      simpa [PiLp.inner_apply, dotProduct, mul_comm] using hin
    rw [dotProduct_comm, dotProduct_transpose_mulVec] at hdot
    exact (dotProduct_self_eq_zero_iff _).mp hdot
  have hh_ker1 : D1ᵀ.mulVec (ofLp h_lp) = 0 := by
    have hh_sub : ofLp h_lp = ofLp r1 - D2ᵀ.mulVec (ofLp y) := by
      rw [← hy']
      rfl
    have hcompT : D1ᵀ * D2ᵀ = 0 := by
      rw [← Matrix.transpose_mul, h_complex, Matrix.transpose_zero]
    rw [hh_sub, Matrix.mulVec_sub, hr1_ker, Matrix.mulVec_mulVec, hcompT, Matrix.zero_mulVec,
      sub_zero]
  refine ⟨ofLp x, ofLp y, ofLp h_lp, (hodgeLap2_ker_iff D1 D2 _).mpr ⟨hh_ker1, hh_ker2⟩, ?_⟩
  have hsum : v = u1 + u2 + h_lp := by
    simp [r1, h_lp]
  have hsum' : Φ = ofLp u1 + ofLp u2 + ofLp h_lp := congrArg ofLp hsum
  rw [hx', hy'] at hsum'
  exact hsum'

/-- **Main Theorem 3c (Pythagorean 2-Hodge Norm Identity)**:
Every 2-cochain decomposition `Φ = D₁ α + D₂ᵀ β + h` with `Δ₂ h = 0` obeys the exact
orthogonal Pythagorean sum of squared norms. -/
theorem hodge_pythagorean_norm
    {D1 : Matrix (Fin n2) (Fin n1) ℝ} {D2 : Matrix (Fin n3) (Fin n2) ℝ}
    (h_complex : D2 * D1 = 0)
    (Φ h : Fin n2 → ℝ) (α : Fin n1 → ℝ) (β : Fin n3 → ℝ)
    (hdecomp : Φ = D1.mulVec α + D2ᵀ.mulVec β + h)
    (hharm : (hodgeLap2 D1 D2).mulVec h = 0) :
    Φ ⬝ᵥ Φ =
      (D1.mulVec α) ⬝ᵥ (D1.mulVec α) +
      (D2ᵀ.mulVec β) ⬝ᵥ (D2ᵀ.mulVec β) +
      h ⬝ᵥ h := by
  obtain ⟨hh1, hh2⟩ := (hodgeLap2_ker_iff D1 D2 h).mp hharm
  have hab : (D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0 := exact_orthog_coexact h_complex α β
  have hah : (D1.mulVec α) ⬝ᵥ h = 0 := by
    rw [dotProduct_mulVec_transpose, hh1, dotProduct_zero]
  have hbh : (D2ᵀ.mulVec β) ⬝ᵥ h = 0 := by
    rw [dotProduct_comm, dotProduct_transpose_mulVec, hh2, zero_dotProduct]
  have hba : (D2ᵀ.mulVec β) ⬝ᵥ (D1.mulVec α) = 0 := by rw [dotProduct_comm, hab]
  have hha : h ⬝ᵥ (D1.mulVec α) = 0 := by rw [dotProduct_comm, hah]
  have hhb : h ⬝ᵥ (D2ᵀ.mulVec β) = 0 := by rw [dotProduct_comm, hbh]
  rw [hdecomp]
  simp only [add_dotProduct, dotProduct_add, hab, hah, hbh, hba, hha, hhb, add_zero, zero_add]

/-- **Main Theorem 3d (Homological Cycle-Pairing Invariance & Exact-Cycle Vanishing)**:
If `Z0` is a closed 2-cycle (`D1ᵀ Z0 = 0`) and `Z1 - Z0 = D2ᵀ β` is a 3-boundary,
then every closed/harmonic 2-cochain `h` (`D2 h = 0`) has identical period on `Z0` and `Z1`,
and every exact 2-cochain `D1 α` pairs to zero with `Z0`. -/
theorem cycle_pairing_homology_invariant
    (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ)
    (Z0 Z1 h : Fin n2 → ℝ) (α : Fin n1 → ℝ) (β : Fin n3 → ℝ)
    (hZ0 : D1ᵀ.mulVec Z0 = 0)
    (hhom : Z1 - Z0 = D2ᵀ.mulVec β) (hclosed : D2.mulVec h = 0) :
    h ⬝ᵥ Z1 = h ⬝ᵥ Z0 ∧ (D1.mulVec α) ⬝ᵥ Z0 = 0 := by
  constructor
  · have hdiff : h ⬝ᵥ (Z1 - Z0) = 0 := by
      rw [hhom, dotProduct_transpose_mulVec, hclosed, zero_dotProduct]
    rw [dotProduct_sub] at hdiff
    linarith
  · rw [dotProduct_mulVec_transpose, hZ0, dotProduct_zero]

end CombinatorialHodge

end IncommensurateCut.Conjecture4
