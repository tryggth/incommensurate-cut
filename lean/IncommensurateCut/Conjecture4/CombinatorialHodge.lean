import Mathlib.LinearAlgebra.Matrix.DotProduct
import Mathlib.Tactic

/-!
# Eckmann Combinatorial 2-Hodge Orthogonal Decomposition & Homological Cycle Pairing
(Conjecture 4, Theorem 3)

For finite real coboundary matrices `D1 : Matrix (Fin n2) (Fin n1) ℝ` and
`D2 : Matrix (Fin n3) (Fin n2) ℝ` forming a cochain complex (`D2 * D1 = 0`), define the
combinatorial 2-Hodge Laplacian `hodgeLap2 D1 D2 := D1 * D1ᵀ + D2ᵀ * D2`.

1. **Exact–Coexact Orthogonality (`exact_orthog_coexact`)**:
   `(D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0`.
2. **Harmonic Kernel Characterization (`hodgeLap2_ker_iff`)**:
   `(hodgeLap2 D1 D2).mulVec γ = 0 ↔ D1ᵀ.mulVec γ = 0 ∧ D2.mulVec γ = 0`.
3. **Pythagorean 2-Hodge Decomposition (`hodge_pythagorean_norm`)**:
   If `Φ = D1.mulVec α + D2ᵀ.mulVec β + γ` with `(hodgeLap2 D1 D2).mulVec γ = 0`, then
   `Φ ⬝ᵥ Φ = (D1.mulVec α) ⬝ᵥ (D1.mulVec α) + (D2ᵀ.mulVec β) ⬝ᵥ (D2ᵀ.mulVec β) + γ ⬝ᵥ γ`.
4. **Homological Slice Invariance & Exact-Cycle Vanishing (`cycle_pairing_homology_invariant`)**:
   For closed 2-cycles `Z0, Z1` (`D1ᵀ.mulVec Z0 = 0`, `D1ᵀ.mulVec Z1 = 0`) differing by a
   3-boundary (`Z1 - Z0 = D2ᵀ.mulVec η`), every closed/harmonic 2-cochain `γ` (`D2.mulVec γ = 0`)
   satisfies `γ ⬝ᵥ Z1 = γ ⬝ᵥ Z0`, and every exact 2-cochain satisfies `(D1.mulVec α) ⬝ᵥ Z0 = 0`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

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
`Δ₂ γ = 0 ↔ D₁ᵀ γ = 0 ∧ D₂ γ = 0` (simultaneously divergence-free and Bianchi-closed). -/
theorem hodgeLap2_ker_iff
    (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ) (γ : Fin n2 → ℝ) :
    (hodgeLap2 D1 D2).mulVec γ = 0 ↔ D1ᵀ.mulVec γ = 0 ∧ D2.mulVec γ = 0 := by
  constructor
  · intro h
    have hquad : γ ⬝ᵥ ((hodgeLap2 D1 D2).mulVec γ) = 0 := by
      rw [h, dotProduct_zero]
    have hexpand :
        γ ⬝ᵥ ((hodgeLap2 D1 D2).mulVec γ) =
          (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) + (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) := by
      unfold hodgeLap2
      rw [Matrix.add_mulVec, dotProduct_add, ← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec]
      have h1 : γ ⬝ᵥ (D1.mulVec (D1ᵀ.mulVec γ)) = (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) := by
        rw [dotProduct_comm, dotProduct_mulVec_transpose]
      have h2 : γ ⬝ᵥ (D2ᵀ.mulVec (D2.mulVec γ)) = (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) := by
        rw [dotProduct_transpose_mulVec]
      rw [h1, h2]
    rw [hexpand] at hquad
    have hnn1 : 0 ≤ (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) := dotProduct_self_nonneg _
    have hnn2 : 0 ≤ (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) := dotProduct_self_nonneg _
    have h01 : (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) = 0 := by linarith
    have h02 : (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) = 0 := by linarith
    exact ⟨(dotProduct_self_eq_zero_iff _).mp h01, (dotProduct_self_eq_zero_iff _).mp h02⟩
  · rintro ⟨h1, h2⟩
    unfold hodgeLap2
    rw [Matrix.add_mulVec, ← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec, h1, h2,
      Matrix.mulVec_zero, Matrix.mulVec_zero, add_zero]

/-- **Main Theorem 3c (Pythagorean 2-Hodge Norm Identity)**:
Every 2-cochain decomposition `Φ = D₁ α + D₂ᵀ β + γ` with `Δ₂ γ = 0` obeys the exact
orthogonal Pythagorean sum of squared norms. -/
theorem hodge_pythagorean_norm
    {D1 : Matrix (Fin n2) (Fin n1) ℝ} {D2 : Matrix (Fin n3) (Fin n2) ℝ}
    (h_complex : D2 * D1 = 0)
    (Φ γ : Fin n2 → ℝ) (α : Fin n1 → ℝ) (β : Fin n3 → ℝ)
    (hdecomp : Φ = D1.mulVec α + D2ᵀ.mulVec β + γ)
    (hharm : (hodgeLap2 D1 D2).mulVec γ = 0) :
    Φ ⬝ᵥ Φ =
      (D1.mulVec α) ⬝ᵥ (D1.mulVec α) +
      (D2ᵀ.mulVec β) ⬝ᵥ (D2ᵀ.mulVec β) +
      γ ⬝ᵥ γ := by
  obtain ⟨hγ1, hγ2⟩ := (hodgeLap2_ker_iff D1 D2 γ).mp hharm
  have hab : (D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0 := exact_orthog_coexact h_complex α β
  have hag : (D1.mulVec α) ⬝ᵥ γ = 0 := by
    rw [dotProduct_mulVec_transpose, hγ1, dotProduct_zero]
  have hbg : (D2ᵀ.mulVec β) ⬝ᵥ γ = 0 := by
    rw [dotProduct_comm, dotProduct_transpose_mulVec, hγ2, zero_dotProduct]
  have hba : (D2ᵀ.mulVec β) ⬝ᵥ (D1.mulVec α) = 0 := by rw [dotProduct_comm, hab]
  have hga : γ ⬝ᵥ (D1.mulVec α) = 0 := by rw [dotProduct_comm, hag]
  have hgb : γ ⬝ᵥ (D2ᵀ.mulVec β) = 0 := by rw [dotProduct_comm, hbg]
  rw [hdecomp]
  simp only [add_dotProduct, dotProduct_add, hab, hag, hbg, hba, hga, hgb, add_zero, zero_add]

/-- **Main Theorem 3d (Homological Cycle-Pairing Invariance & Exact-Cycle Vanishing)**:
If `Z0, Z1` are closed 2-cycles (`D1ᵀ Z0 = 0`, `D1ᵀ Z1 = 0`) in the same homology class
(`Z1 - Z0 = D2ᵀ η`), then every closed/harmonic 2-cochain `γ` (`D2 γ = 0`) has identical
period on `Z0` and `Z1`, and every exact 2-cochain `D1 α` pairs to zero with `Z0`. -/
theorem cycle_pairing_homology_invariant
    (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ)
    (Z0 Z1 γ : Fin n2 → ℝ) (α : Fin n1 → ℝ) (η : Fin n3 → ℝ)
    (hZ0 : D1ᵀ.mulVec Z0 = 0) (_hZ1 : D1ᵀ.mulVec Z1 = 0)
    (hhom : Z1 - Z0 = D2ᵀ.mulVec η) (hclosed : D2.mulVec γ = 0) :
    γ ⬝ᵥ Z1 = γ ⬝ᵥ Z0 ∧ (D1.mulVec α) ⬝ᵥ Z0 = 0 := by
  constructor
  · have hdiff : γ ⬝ᵥ (Z1 - Z0) = 0 := by
      rw [hhom, dotProduct_transpose_mulVec, hclosed, zero_dotProduct]
    rw [dotProduct_sub] at hdiff
    linarith
  · rw [dotProduct_mulVec_transpose, hZ0, dotProduct_zero]

end CombinatorialHodge

end IncommensurateCut.Conjecture4
