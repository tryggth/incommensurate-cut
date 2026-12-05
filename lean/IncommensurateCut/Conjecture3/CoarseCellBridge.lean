import Mathlib.LinearAlgebra.Matrix.Trace
import Mathlib.Analysis.Complex.Basic
import Mathlib.Tactic

/-!
# Exact Coarse-to-Microscopic Liouville Propagator Bridge (Conjecture 3, Theorem 3)

Given a finite vertex set `V`, finite macro-cell set `α`, cell assignment `cellOf : V → α`,
any matrix `W : Matrix V V ℂ` (instantiated at `W = U ^ k`), and any cell-level function
`f : α → ℂ`:
- Define the lifted microscopic diagonal observable
  `liftCellDiag cellOf f := Matrix.diagonal (fun u => f (cellOf u))`.
- Define the exact coarse-grained inter-cell transition weight
  `cellTransWeight cellOf W c1 c2 := ∑ u ∈ univ.filter (cellOf · = c1), ∑ v ∈ univ.filter (cellOf · = c2), ‖W u v‖ ^ 2`.

**Main Theorem 3 (`coarse_cell_fourier_bridge`)**:
`Matrix.trace ((liftCellDiag cellOf f)ᴴ * W * (liftCellDiag cellOf f) * Wᴴ) = ∑ c1 : α, ∑ c2 : α, star (f c1) * f c2 * ((cellTransWeight cellOf W c1 c2 : ℝ) : ℂ)`.
-/

namespace IncommensurateCut.Conjecture3

open Matrix

section CoarseCellBridge

variable {V α : Type*} [Fintype V] [DecidableEq V] [Fintype α] [DecidableEq α]

/-- Lift a cell-level scalar function `f : α → ℂ` to a microscopic diagonal matrix on `V`. -/
def liftCellDiag (cellOf : V → α) (f : α → ℂ) : Matrix V V ℂ :=
  Matrix.diagonal (fun u => f (cellOf u))

/-- Total transition weight from macro-cell `c2` to macro-cell `c1` under `W`:
`∑_{u ∈ C_{c1}} ∑_{v ∈ C_{c2}} ‖W u v‖²`. -/
noncomputable def cellTransWeight (cellOf : V → α) (W : Matrix V V ℂ) (c1 c2 : α) : ℝ :=
  ∑ u ∈ Finset.univ.filter (fun u => cellOf u = c1),
    ∑ v ∈ Finset.univ.filter (fun v => cellOf v = c2),
      ‖W u v‖ ^ 2

/-- **Main Theorem 3 (Exact Coarse-to-Microscopic Fourier Bridge)**:
The microscopic Liouville autocorrelation `Tr(Fᴴ W F Wᴴ)` of any cell-constant diagonal
observable `F = liftCellDiag cellOf f` equals the exact coarse-grained cell bilinear form
weighted by `cellTransWeight cellOf W`. -/
theorem coarse_cell_fourier_bridge (cellOf : V → α) (W : Matrix V V ℂ) (f : α → ℂ) :
    Matrix.trace ((liftCellDiag cellOf f)ᴴ * W * (liftCellDiag cellOf f) * Wᴴ) =
      ∑ c1 : α, ∑ c2 : α,
        star (f c1) * f c2 * ((cellTransWeight cellOf W c1 c2 : ℝ) : ℂ) := by
  have hlhs :
      Matrix.trace ((liftCellDiag cellOf f)ᴴ * W * (liftCellDiag cellOf f) * Wᴴ) =
        ∑ u : V, ∑ v : V,
          star (f (cellOf u)) * f (cellOf v) * ((‖W u v‖ ^ 2 : ℝ) : ℂ) := by
    simp only [liftCellDiag, Matrix.diagonal_conjTranspose, Matrix.trace, Matrix.diag]
    refine Finset.sum_congr rfl fun u _ => ?_
    rw [Matrix.mul_apply]
    refine Finset.sum_congr rfl fun v _ => ?_
    simp only [Matrix.mul_diagonal, Matrix.diagonal_mul, Matrix.conjTranspose_apply, Pi.star_apply]
    have hnorm : W u v * star (W u v) = ((‖W u v‖ ^ 2 : ℝ) : ℂ) := by
      rw [RCLike.star_def, Complex.mul_conj', Complex.ofReal_pow]
    calc star (f (cellOf u)) * W u v * f (cellOf v) * star (W u v)
        = star (f (cellOf u)) * f (cellOf v) * (W u v * star (W u v)) := by ring
      _ = star (f (cellOf u)) * f (cellOf v) * ((‖W u v‖ ^ 2 : ℝ) : ℂ) := by rw [hnorm]
  rw [hlhs]
  rw [← Finset.sum_fiberwise_of_maps_to (s := Finset.univ) (t := Finset.univ) (g := cellOf)
    (fun _ _ => Finset.mem_univ _)]
  refine Finset.sum_congr rfl fun c1 _ => ?_
  have hinner :
      ∑ u ∈ Finset.univ.filter (fun u => cellOf u = c1),
        ∑ v : V, star (f (cellOf u)) * f (cellOf v) * ((‖W u v‖ ^ 2 : ℝ) : ℂ) =
      ∑ u ∈ Finset.univ.filter (fun u => cellOf u = c1),
        ∑ c2 : α, ∑ v ∈ Finset.univ.filter (fun v => cellOf v = c2),
          star (f (cellOf u)) * f (cellOf v) * ((‖W u v‖ ^ 2 : ℝ) : ℂ) := by
    refine Finset.sum_congr rfl fun u _ => ?_
    rw [← Finset.sum_fiberwise_of_maps_to (s := Finset.univ) (t := Finset.univ) (g := cellOf)
      (fun _ _ => Finset.mem_univ _)]
  rw [hinner, Finset.sum_comm]
  refine Finset.sum_congr rfl fun c2 _ => ?_
  simp only [cellTransWeight, Complex.ofReal_sum, Finset.mul_sum]
  refine Finset.sum_congr rfl fun u hu => ?_
  have hcu : cellOf u = c1 := (Finset.mem_filter.mp hu).2
  refine Finset.sum_congr rfl fun v hv => ?_
  have hcv : cellOf v = c2 := (Finset.mem_filter.mp hv).2
  rw [hcu, hcv]

end CoarseCellBridge

end IncommensurateCut.Conjecture3
