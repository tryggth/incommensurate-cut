-- Root library aggregating all 17 zero-sorry Lean 4 formalization modules across Parts I-IV.

-- Part I: Spectral Rigidity, Schur Scar Bound, Cut-Rank Holography & Commensurate Symmetry
import IncommensurateCut.ArithmeticResolvent
import IncommensurateCut.SchurScarBound
import IncommensurateCut.CutRankHolography
import IncommensurateCut.CommensurateSymmetry

-- Part II: Rational Cayley Hydrodynamics, Lax-Mori-Zwanzig Memory, Pauli Cut Flux & Chiral Isotropy
import IncommensurateCut.Conjecture2.CayleyUnitary
import IncommensurateCut.Conjecture2.LaxMoriZwanzig
import IncommensurateCut.Conjecture2.CutFluxBound
import IncommensurateCut.Conjecture2.ChiralIsotropy

-- Part III: Eigenstate Thermalization, Unconditional Degenerate Mazur Bound & Kubo-Poisson Duality
import IncommensurateCut.Conjecture3.SpectralBridge
import IncommensurateCut.Conjecture3.MazurBound
import IncommensurateCut.Conjecture3.CoarseCellBridge
import IncommensurateCut.Conjecture3.PoissonKuboKernel

-- Part IV: Cech-Wilson Curvature, Uniform Cover Divergence, Eckmann 2-Hodge & Pole Mechanism
import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.UniformCoverDivergence
import IncommensurateCut.Conjecture4.CombinatorialHodge
import IncommensurateCut.Conjecture4.ChiralTriangleFlux
import IncommensurateCut.Conjecture4.PoleMechanism

-- NT Conjectures 1, 2 & 3: Carry-Scrambling, Synthetic Dimension, Parity & Cech-Bianchi Obstruction
import IncommensurateCut.NTCarry.CarryScrambling
import IncommensurateCut.NTCarry.SyntheticDimension
import IncommensurateCut.NTCarry.ParityObstruction
