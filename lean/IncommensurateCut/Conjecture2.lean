import IncommensurateCut.Conjecture2.CayleyUnitary
import IncommensurateCut.Conjecture2.LaxMoriZwanzig
import IncommensurateCut.Conjecture2.CutFluxBound
import IncommensurateCut.Conjecture2.ChiralIsotropy

/-!
# Conjecture 2 Formalization Root Aggregator & Axiom Audit

Imports all four finite-`N` dynamical theorems of Conjecture 2 and prints the exact axiom
footprint of every headline theorem. Permitted axioms: `{propext, Classical.choice, Quot.sound}`
(or any subset thereof). ZERO `sorryAx`, ZERO custom axioms.
-/

-- Theorem 1: Unconditional Cayley Unitarity & Resolvent Contractivity
#print axioms IncommensurateCut.Conjecture2.norm_sq_add_I_tau_mulVec
#print axioms IncommensurateCut.Conjecture2.isUnit_one_add_I_tau_smul
#print axioms IncommensurateCut.Conjecture2.resolvent_add_contractive
#print axioms IncommensurateCut.Conjecture2.cayleyUnitary_conjTranspose_mul_self
#print axioms IncommensurateCut.Conjecture2.cayleyUnitary_mul_conjTranspose_self
#print axioms IncommensurateCut.Conjecture2.gaussianInt_cayleyUnitary_half

-- Theorem 2: Exact Discrete Lax-Defect & Nakajima-Zwanzig Memory Identity
#print axioms IncommensurateCut.Conjecture2.orthog_prop_eq_sum
#print axioms IncommensurateCut.Conjecture2.laxDefect_eq_sum_nzKernel
#print axioms IncommensurateCut.Conjecture2.laxDefect_eq_zero_of_nzKernel_eq_zero
#print axioms IncommensurateCut.Conjecture2.nzKernel_zero_eq

-- Theorem 3: Exact Discrete Cayley Continuity & Sharp Pauli Min-Cut Flux Ceiling
#print axioms IncommensurateCut.Conjecture2.cut_commutator_eq_zero_of_iff
#print axioms IncommensurateCut.Conjecture2.cayley_step_diff_eq
#print axioms IncommensurateCut.Conjecture2.cayley_discrete_continuity
#print axioms IncommensurateCut.Conjecture2.pauli_two_site_im_bound
#print axioms IncommensurateCut.Conjecture2.pauli_min_cut_flux_bound
#print axioms IncommensurateCut.Conjecture2.isPauliBounded_cayleyMidpoint
#print axioms IncommensurateCut.Conjecture2.pauli_min_cut_flux_bound_sharp

-- Theorem 4: Chiral Spinor Buffering (SO(3) Isotropy vs. Real 4/3 Anisotropy)
#print axioms IncommensurateCut.Conjecture2.blochJetChiral_zero_mulVec_vSym
#print axioms IncommensurateCut.Conjecture2.blochJetReal_zero_mulVec_vSym
#print axioms IncommensurateCut.Conjecture2.det_blochJetChiral_zero
#print axioms IncommensurateCut.Conjecture2.det_blochJetReal_zero
#print axioms IncommensurateCut.Conjecture2.chiral_secular_jet_vanishes_through_order_two
#print axioms IncommensurateCut.Conjecture2.quadChiral_orthogonal_invariant
#print axioms IncommensurateCut.Conjecture2.real_secular_jet_vanishes_through_order_three
#print axioms IncommensurateCut.Conjecture2.directional_curvature_ratio_real_four_thirds_vs_chiral_one
#print axioms IncommensurateCut.Conjecture2.blochJetChiral_zero_gapped_partners
#print axioms IncommensurateCut.Conjecture2.chiral_spinor_buffering_norm_sq_eq
