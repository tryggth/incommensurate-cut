import IncommensurateCut.Conjecture4.PoleMechanism

/-!
# Conjecture 4 Round 2 Formalization Root Aggregator & Axiom Audit

Imports `IncommensurateCut.Conjecture4.PoleMechanism` (additive Round 2 extension; all 95 prior
Conjecture 1–4 Round 1 theorems remain untouched) and prints the exact axiom footprint of every
Round 2 theorem.
Permitted axioms: `{propext, Classical.choice, Quot.sound}` (or any subset thereof).
ZERO `sorryAx`, ZERO custom axioms.
-/

-- Theorem 5: Real-Axis Pole Mechanism, Identity-Shift Invariance & Rational Cauchy PV Resolvent
#print axioms IncommensurateCut.Conjecture4.cechFlux_add_real_smul_one
#print axioms IncommensurateCut.Conjecture4.rankOne_cechFlux_eq_zero
#print axioms IncommensurateCut.Conjecture4.rankTwo_uniform_cechFlux_is_exact
#print axioms IncommensurateCut.Conjecture4.rankTwo_uniform_cechBianchi_eq_zero
#print axioms IncommensurateCut.Conjecture4.pvDelta_isHermitian
#print axioms IncommensurateCut.Conjecture4.pvDenom_isHermitian
#print axioms IncommensurateCut.Conjecture4.pvDenom_quadForm_re
#print axioms IncommensurateCut.Conjecture4.isUnit_pvDenom
#print axioms IncommensurateCut.Conjecture4.pvDenom_inv_isHermitian
#print axioms IncommensurateCut.Conjecture4.pvResolvent_isHermitian
#print axioms IncommensurateCut.Conjecture4.pvResolvent_cechFlux_swap_bc
