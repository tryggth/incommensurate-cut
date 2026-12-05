import Mathlib.LinearAlgebra.Matrix.Trace
import Mathlib.LinearAlgebra.Matrix.Hermitian
import Mathlib.Data.Complex.Basic
import Mathlib.Tactic

/-!
# Bare Resolvent Holonomy, Local `U(M_a)` Gauge Invariance & Alternating 2-Cochain Theorem
(Conjecture 4, Theorem 1)

Given a finite vertex type `V`, finite patch Hilbert types `Ra, Rb, Rc`, isometric frame
inclusions `Va : Matrix V Ra ℂ`, `Vb : Matrix V Rb ℂ`, `Vc : Matrix V Rc ℂ`, and a bare
Hermitian resolvent `G : Matrix V V ℂ`:

1. **Bare Resolvent Overlap Link & Triangle Holonomy**:
   - `resLink Vb Va G := Vbᴴ * G * Va`
   - `wilsonLoop Va Vb Vc G := resLink Va Vc G * resLink Vc Vb G * resLink Vb Va G`
   - `cechFlux P G a b c := (Matrix.trace (P a * G * P c * G * P b * G)).im`
2. **Projector Trace Identity (`trace_wilsonLoop_eq_proj`)**:
   `Tr(W_{abc}) = Tr((Va Vaᴴ) G (Vc Vcᴴ) G (Vb Vbᴴ) G)`.
3. **Exact Local Non-Abelian `U(M_a)` Gauge Covariance & Invariance**
   (`wilsonLoop_gauge_conj`, `trace_wilsonLoop_gauge_invariant`, `im_trace_wilsonLoop_gauge_invariant`):
   Under independent local unitary frame rotations `Va' = Va * Ωa`, `Vb' = Vb * Ωb`,
   `Vc' = Vc * Ωc`, the holonomy transforms covariantly (`W'_{abc} = Ωaᴴ * W_{abc} * Ωa`),
   leaving its trace and scalar Wilson loop flux strictly invariant.
4. **Alternating Čech 2-Cochain Symmetries**
   (`cechFlux_cyclic`, `cechFlux_swap_bc`, `cechFlux_swap_ab`, `cechFlux_swap_ac`,
   `cechFlux_self_ab`, `cechFlux_self_bc`, `cechFlux_self_ac`):
   For Hermitian `G` and Hermitian `P a`, `cechFlux P G` is cyclic and strictly alternating.
5. **Time-Reversal Real Flatness (`cechFlux_real_eq_zero`)**:
   If `G` and all `P a` are real matrices embedded into `ℂ`, then `cechFlux P G a b c = 0`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section CechCurvature

variable {V Ra Rb Rc ι : Type*}
  [Fintype V] [DecidableEq V]
  [Fintype Ra] [DecidableEq Ra]
  [Fintype Rb] [DecidableEq Rb]
  [Fintype Rc] [DecidableEq Rc]

/-- Bare resolvent overlap link `S_{ba} := Vbᴴ * G * Va` between patches `a` and `b`. -/
def resLink (Vb : Matrix V Rb ℂ) (Va : Matrix V Ra ℂ) (G : Matrix V V ℂ) : Matrix Rb Ra ℂ :=
  Vbᴴ * G * Va

/-- Bare 3-cut triangle holonomy `W_{abc} := S_{ac} * S_{cb} * S_{ba}` acting on patch `a`. -/
def wilsonLoop (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ)
    (G : Matrix V V ℂ) : Matrix Ra Ra ℂ :=
  resLink Va Vc G * resLink Vc Vb G * resLink Vb Va G

/-- Scalar Čech–Wilson loop flux `Φ_{abc} := Im(Tr(P_a * G * P_c * G * P_b * G))`. -/
def cechFlux (P : ι → Matrix V V ℂ) (G : Matrix V V ℂ) (a b c : ι) : ℝ :=
  (Matrix.trace (P a * G * P c * G * P b * G)).im

omit [DecidableEq V] [DecidableEq Ra] [DecidableEq Rb] [DecidableEq Rc] in
/-- **Main Theorem 1a (Projector Trace Identity)**:
`Tr(W_{abc}) = Tr((Va * Vaᴴ) * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G)`. -/
theorem trace_wilsonLoop_eq_proj (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ)
    (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ) :
    Matrix.trace (wilsonLoop Va Vb Vc G) =
      Matrix.trace ((Va * Vaᴴ) * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G) := by
  unfold wilsonLoop resLink
  calc
    Matrix.trace (Vaᴴ * G * Vc * (Vcᴴ * G * Vb) * (Vbᴴ * G * Va))
        = Matrix.trace ((Vaᴴ * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G) * Va) := by
            congr 1; simp only [Matrix.mul_assoc]
    _ = Matrix.trace (Va * (Vaᴴ * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G)) :=
            Matrix.trace_mul_comm _ _
    _ = Matrix.trace ((Va * Vaᴴ) * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G) := by
            congr 1; simp only [Matrix.mul_assoc]

omit [DecidableEq V] [DecidableEq Ra] in
/-- **Main Theorem 1b (Non-Abelian Local Gauge Covariance)**:
Under local unitary frame rotations `Va' = Va * Ωa`, `Vb' = Vb * Ωb`, `Vc' = Vc * Ωc`
(`Ωb * Ωbᴴ = 1`, `Ωc * Ωcᴴ = 1`), the 3-cut holonomy transforms by exact conjugation
`W'_{abc} = Ωaᴴ * W_{abc} * Ωa`. -/
theorem wilsonLoop_gauge_conj
    (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ)
    (Ωa : Matrix Ra Ra ℂ) (Ωb : Matrix Rb Rb ℂ) (Ωc : Matrix Rc Rc ℂ)
    (hΩb : Ωb * Ωbᴴ = 1) (hΩc : Ωc * Ωcᴴ = 1) :
    wilsonLoop (Va * Ωa) (Vb * Ωb) (Vc * Ωc) G =
      Ωaᴴ * wilsonLoop Va Vb Vc G * Ωa := by
  unfold wilsonLoop resLink
  simp only [Matrix.conjTranspose_mul]
  calc
    Ωaᴴ * Vaᴴ * G * (Vc * Ωc) * (Ωcᴴ * Vcᴴ * G * (Vb * Ωb)) * (Ωbᴴ * Vbᴴ * G * (Va * Ωa))
        = Ωaᴴ * Vaᴴ * G * Vc * (Ωc * Ωcᴴ) * Vcᴴ * G * Vb * (Ωb * Ωbᴴ) * Vbᴴ * G * Va * Ωa := by
            simp only [Matrix.mul_assoc]
    _ = Ωaᴴ * (Vaᴴ * G * Vc * (Vcᴴ * G * Vb) * (Vbᴴ * G * Va)) * Ωa := by
            rw [hΩc, hΩb]
            simp only [Matrix.mul_one, Matrix.mul_assoc]

omit [DecidableEq V] in
/-- **Main Theorem 1c (Local `U(M_a)` Gauge Invariance of `Tr(W_{abc})`)**:
For unitary `Ωa, Ωb, Ωc`, `Tr(W'_{abc}) = Tr(W_{abc})`. -/
theorem trace_wilsonLoop_gauge_invariant
    (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ)
    (Ωa : Matrix Ra Ra ℂ) (Ωb : Matrix Rb Rb ℂ) (Ωc : Matrix Rc Rc ℂ)
    (hΩa_right : Ωa * Ωaᴴ = 1) (hΩb : Ωb * Ωbᴴ = 1) (hΩc : Ωc * Ωcᴴ = 1) :
    Matrix.trace (wilsonLoop (Va * Ωa) (Vb * Ωb) (Vc * Ωc) G) =
      Matrix.trace (wilsonLoop Va Vb Vc G) := by
  rw [wilsonLoop_gauge_conj Va Vb Vc G Ωa Ωb Ωc hΩb hΩc]
  rw [Matrix.mul_assoc, Matrix.trace_mul_comm]
  rw [Matrix.mul_assoc, hΩa_right, Matrix.mul_one]

omit [DecidableEq V] in
/-- Corollary: Exact local `U(M_a)` gauge invariance of the scalar Wilson loop flux `Im(Tr(W_{abc}))`. -/
theorem im_trace_wilsonLoop_gauge_invariant
    (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ)
    (Ωa : Matrix Ra Ra ℂ) (Ωb : Matrix Rb Rb ℂ) (Ωc : Matrix Rc Rc ℂ)
    (hΩa_right : Ωa * Ωaᴴ = 1) (hΩb : Ωb * Ωbᴴ = 1) (hΩc : Ωc * Ωcᴴ = 1) :
    (Matrix.trace (wilsonLoop (Va * Ωa) (Vb * Ωb) (Vc * Ωc) G)).im =
      (Matrix.trace (wilsonLoop Va Vb Vc G)).im := by
  rw [trace_wilsonLoop_gauge_invariant Va Vb Vc G Ωa Ωb Ωc hΩa_right hΩb hΩc]

omit [DecidableEq V] in
/-- **Cyclic Symmetry**: `cechFlux P G b c a = cechFlux P G a b c`. -/
theorem cechFlux_cyclic (P : ι → Matrix V V ℂ) (G : Matrix V V ℂ) (a b c : ι) :
    cechFlux P G b c a = cechFlux P G a b c := by
  unfold cechFlux
  have htr :
      Matrix.trace (P b * G * P a * G * P c * G) =
        Matrix.trace (P a * G * P c * G * P b * G) := by
    have h1 : P b * G * P a * G * P c * G = (P b * G) * (P a * G * P c * G) := by
      simp only [Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
    congr 1
    simp only [Matrix.mul_assoc]
  rw [htr]

omit [DecidableEq V] in
/-- Helper: `Tr(Mᴴ) = star (Tr M)` for any square complex matrix `M`. -/
lemma trace_conjTranspose_eq_star (M : Matrix V V ℂ) :
    Matrix.trace Mᴴ = star (Matrix.trace M) := by
  simp only [Matrix.trace, Matrix.diag, Matrix.conjTranspose_apply, star_sum]

omit [DecidableEq V] in
/-- **Main Theorem 1d (Antisymmetry under `(b, c)` Transposition)**:
For Hermitian `G` and Hermitian `P`, swapping `b` and `c` negates `cechFlux`. -/
theorem cechFlux_swap_bc {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b c : ι) :
    cechFlux P G a c b = -cechFlux P G a b c := by
  unfold cechFlux
  have hadj :
      (P a * G * P c * G * P b * G)ᴴ = G * P b * G * P c * G * P a := by
    simp only [Matrix.conjTranspose_mul, hG.eq, (hP a).eq, (hP b).eq, (hP c).eq,
      Matrix.mul_assoc]
  have htr :
      Matrix.trace (P a * G * P b * G * P c * G) =
        Matrix.trace (P a * G * P c * G * P b * G)ᴴ := by
    calc
      Matrix.trace (P a * G * P b * G * P c * G)
          = Matrix.trace (P a * (G * P b * G * P c * G)) := by
              congr 1; simp only [Matrix.mul_assoc]
      _ = Matrix.trace ((G * P b * G * P c * G) * P a) :=
              Matrix.trace_mul_comm _ _
      _ = Matrix.trace (P a * G * P c * G * P b * G)ᴴ := by rw [hadj]
  rw [htr, trace_conjTranspose_eq_star, RCLike.star_def, Complex.conj_im]

omit [DecidableEq V] in
/-- Antisymmetry under `(a, b)` transposition. -/
theorem cechFlux_swap_ab {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b c : ι) :
    cechFlux P G b a c = -cechFlux P G a b c := by
  calc
    cechFlux P G b a c = cechFlux P G c b a := cechFlux_cyclic P G c b a
    _ = cechFlux P G a c b := cechFlux_cyclic P G a c b
    _ = -cechFlux P G a b c := cechFlux_swap_bc hG hP a b c

omit [DecidableEq V] in
/-- Antisymmetry under `(a, c)` transposition. -/
theorem cechFlux_swap_ac {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b c : ι) :
    cechFlux P G c b a = -cechFlux P G a b c := by
  calc
    cechFlux P G c b a = cechFlux P G a c b := cechFlux_cyclic P G a c b
    _ = -cechFlux P G a b c := cechFlux_swap_bc hG hP a b c

omit [DecidableEq V] in
/-- Diagonal vanishing (`a = b`). -/
theorem cechFlux_self_ab {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a c : ι) :
    cechFlux P G a a c = 0 := by
  have h := cechFlux_swap_ab hG hP a a c
  linarith

omit [DecidableEq V] in
/-- Diagonal vanishing (`b = c`). -/
theorem cechFlux_self_bc {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b : ι) :
    cechFlux P G a b b = 0 := by
  have h := cechFlux_swap_bc hG hP a b b
  linarith

omit [DecidableEq V] in
/-- Diagonal vanishing (`a = c`). -/
theorem cechFlux_self_ac {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b : ι) :
    cechFlux P G a b a = 0 := by
  have h := cechFlux_swap_ac hG hP a b a
  linarith

omit [DecidableEq V] in
/-- Helper: `Matrix.map Complex.ofReal` commutes with matrix multiplication. -/
lemma map_ofReal_mul (A B : Matrix V V ℝ) :
    A.map Complex.ofReal * B.map Complex.ofReal = (A * B).map Complex.ofReal := by
  ext i j
  simp only [Matrix.mul_apply, Matrix.map_apply, Complex.ofReal_sum, Complex.ofReal_mul]

omit [DecidableEq V] in
/-- **Main Theorem 1e (Time-Reversal Real Flatness)**:
If `G` and all `P a` are real matrices embedded into `ℂ`, then `cechFlux P G a b c = 0`. -/
theorem cechFlux_real_eq_zero {P_R : ι → Matrix V V ℝ} {G_R : Matrix V V ℝ}
    {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G = G_R.map Complex.ofReal)
    (hP : ∀ x, P x = (P_R x).map Complex.ofReal) (a b c : ι) :
    cechFlux P G a b c = 0 := by
  unfold cechFlux
  rw [hG, hP a, hP b, hP c]
  rw [map_ofReal_mul, map_ofReal_mul, map_ofReal_mul, map_ofReal_mul, map_ofReal_mul]
  have htr :
      Matrix.trace ((P_R a * G_R * P_R c * G_R * P_R b * G_R).map Complex.ofReal) =
        ((Matrix.trace (P_R a * G_R * P_R c * G_R * P_R b * G_R) : ℝ) : ℂ) := by
    simp only [Matrix.trace, Matrix.diag, Matrix.map_apply, Complex.ofReal_sum]
  rw [htr, Complex.ofReal_im]

end CechCurvature

end IncommensurateCut.Conjecture4
