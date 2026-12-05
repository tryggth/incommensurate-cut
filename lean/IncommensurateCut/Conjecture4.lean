import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.UniformCoverDivergence
import IncommensurateCut.Conjecture4.CombinatorialHodge
import IncommensurateCut.Conjecture4.ChiralTriangleFlux

/-!
# Conjecture 4 Formalization Root Aggregator & Axiom Audit

Imports all four finite-`N` Čech–Wilson curvature and combinatorial 2-Hodge theorems of
Conjecture 4 and prints the exact axiom footprint of every headline theorem.
Permitted axioms: `{propext, Classical.choice, Quot.sound}` (or any subset thereof).
ZERO `sorryAx`, ZERO custom axioms.
-/

-- Theorem 1: Bare Resolvent Holonomy, Local U(M_a) Gauge Invariance & Alternating 2-Cochain
#print axioms IncommensurateCut.Conjecture4.trace_wilsonLoop_eq_proj
#print axioms IncommensurateCut.Conjecture4.wilsonLoop_gauge_conj
#print axioms IncommensurateCut.Conjecture4.trace_wilsonLoop_gauge_invariant
#print axioms IncommensurateCut.Conjecture4.im_trace_wilsonLoop_gauge_invariant
#print axioms IncommensurateCut.Conjecture4.cechFlux_cyclic
#print axioms IncommensurateCut.Conjecture4.cechFlux_swap_bc
#print axioms IncommensurateCut.Conjecture4.cechFlux_swap_ab
#print axioms IncommensurateCut.Conjecture4.cechFlux_swap_ac
#print axioms IncommensurateCut.Conjecture4.cechFlux_self_ab
#print axioms IncommensurateCut.Conjecture4.cechFlux_self_bc
#print axioms IncommensurateCut.Conjecture4.cechFlux_self_ac
#print axioms IncommensurateCut.Conjecture4.cechFlux_real_eq_zero

-- Theorem 2: Uniform k-Fold Cover Divergence & Čech–Bianchi Coboundary Identities
#print axioms IncommensurateCut.Conjecture4.sum_cechFlux_uniform_cover
#print axioms IncommensurateCut.Conjecture4.cechBianchi_curl_eq_zero
#print axioms IncommensurateCut.Conjecture4.cechCoboundary3_bianchi_eq_zero

-- Theorem 3: Eckmann Combinatorial 2-Hodge Orthogonal Decomposition & Homological Cycle Pairing
#print axioms IncommensurateCut.Conjecture4.exact_orthog_coexact
#print axioms IncommensurateCut.Conjecture4.hodgeLap2_ker_iff
#print axioms IncommensurateCut.Conjecture4.hodge_pythagorean_norm
#print axioms IncommensurateCut.Conjecture4.cycle_pairing_homology_invariant

-- Theorem 4: Exact -64/121 Non-Vanishing Z[i] Chiral Triangle Witness at E_0 = 1/2
#print axioms IncommensurateCut.Conjecture4.H_tri_isHermitian
#print axioms IncommensurateCut.Conjecture4.G_tri_isHermitian
#print axioms IncommensurateCut.Conjecture4.G_tri_left_inv
#print axioms IncommensurateCut.Conjecture4.G_tri_right_inv
#print axioms IncommensurateCut.Conjecture4.isUnit_H_tri_sub_half
#print axioms IncommensurateCut.Conjecture4.chiral_triangle_cechFlux_eq
#print axioms IncommensurateCut.Conjecture4.chiral_triangle_cechFlux_ne_zero
