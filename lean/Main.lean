import IncommensurateCut.ArithmeticResolvent
import IncommensurateCut.SchurScarBound
import IncommensurateCut.CutRankHolography
import IncommensurateCut.CommensurateSymmetry

/-!
# Axiom Verification Entrypoint (`Main.lean`)

Imports all four Conjecture 1 formalization modules and invokes `#print axioms` on every main
theorem so that `lake build` emits a complete, kernel-checked axiom audit permitting ONLY
the standard Lean foundations `{propext, Classical.choice, Quot.sound}`.
-/

-- Module 1: Arithmetic Resolvent Nonsingularity at E_0 = 1/2
#print axioms IncommensurateCut.charpoly_map_star_eq
#print axioms IncommensurateCut.exists_monic_int_charpoly
#print axioms IncommensurateCut.aeval_ne_zero_of_monic_of_den_ne_one
#print axioms IncommensurateCut.aeval_half_ne_zero_of_monic
#print axioms IncommensurateCut.det_sub_rat_smul_ne_zero
#print axioms IncommensurateCut.det_sub_half_ne_zero
#print axioms IncommensurateCut.isUnit_sub_half

-- Module 2: Schur Eigenvector Lift, Block Resolvent Restriction, and Spectral Scar Bound
#print axioms IncommensurateCut.schur_eigenvector_lift
#print axioms IncommensurateCut.block_resolvent_restriction
#print axioms IncommensurateCut.schur_spectral_scar_bound
#print axioms IncommensurateCut.schur_spectral_scar_bound_real

-- Module 3: Cut-Rank Holography, Definite Equality, and 4-Vertex Indefinite Counterexample
#print axioms IncommensurateCut.ker_conjTranspose_eq_ker_cutGram
#print axioms IncommensurateCut.finrank_range_cutSigma_le_finrank_range_cutGram
#print axioms IncommensurateCut.ker_cutSigma_eq_ker_cutGram_of_posDef
#print axioms IncommensurateCut.ker_cutSigma_eq_ker_cutGram_of_neg_posDef
#print axioms IncommensurateCut.finrank_range_cutSigma_eq_of_posDef
#print axioms IncommensurateCut.finrank_range_cutSigma_eq_of_neg_posDef
#print axioms IncommensurateCut.counterexample_isUnit
#print axioms IncommensurateCut.counterexample_cutGram_eq
#print axioms IncommensurateCut.counterexample_cutGram_ne_zero
#print axioms IncommensurateCut.counterexample_sigma_eq_zero
#print axioms IncommensurateCut.counterexample_strict_rank_drop

-- Module 4: Cut-Preserving Commensurate Symmetry Equivariance & Degeneracy Floor
#print axioms IncommensurateCut.permMatrix_comm_schurSelfEnergy
#print axioms IncommensurateCut.permMatrix_comm_schurHeff
#print axioms IncommensurateCut.eigenspace_isGInvariant
#print axioms IncommensurateCut.orbitSubspace_le_eigenspace
#print axioms IncommensurateCut.finrank_orbitSubspace_le_eigenspace
#print axioms IncommensurateCut.finrank_irred_le_eigenspace
