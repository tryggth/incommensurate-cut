import Mathlib.NumberTheory.Zsqrtd.GaussianInt
import Mathlib.LinearAlgebra.Matrix.Charpoly.Basic
import Mathlib.LinearAlgebra.Matrix.Charpoly.Coeff
import Mathlib.LinearAlgebra.Matrix.NonsingularInverse
import Mathlib.RingTheory.Polynomial.RationalRoot

/-!
# Arithmetic Resolvent Nonsingularity at `E_0 = 1/2`

For any finite Hermitian matrix `A` with entries in the Gaussian integers `ℤ[i] = Zsqrtd (-1)`:
1. The characteristic polynomial of `A` is fixed under complex conjugation (`starRingEnd ℤ[i]`).
2. Hence `A.charpoly` is the image of a **monic integer polynomial** `P : ℤ[X]`.
3. By the Rational Root Theorem (`den_dvd_of_is_root`), no rational number `q : ℚ` with `q.den ≠ 1`
   (in particular `q = 1 / 2`) can be a root of `P`.
4. Lifting `A` to `Matrix n n ℂ` via `GaussianInt.toComplex`, the shifted operator
   `A_ℂ - (1 / 2 : ℂ) • 1` has nonzero determinant and is therefore a unit (`IsUnit`).
-/

namespace IncommensurateCut

open Matrix Polynomial

section CharpolyReal

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- The characteristic polynomial of a Hermitian Gaussian-integer matrix is invariant under
coefficient-wise Gaussian conjugation `starRingEnd ℤ[i]`. -/
theorem charpoly_map_star_eq {A : Matrix n n GaussianInt} (hA : Aᴴ = A) :
    A.charpoly.map (starRingEnd GaussianInt) = A.charpoly := by
  have h1 : A.charpoly.map (starRingEnd GaussianInt) =
      (A.map (starRingEnd GaussianInt)).charpoly :=
    (Matrix.charpoly_map A (starRingEnd GaussianInt)).symm
  have h2 : (A.map (starRingEnd GaussianInt)).charpoly =
      ((A.map (starRingEnd GaussianInt))ᵀ).charpoly :=
    (Matrix.charpoly_transpose _).symm
  have h3 : (A.map (starRingEnd GaussianInt))ᵀ = Aᴴ :=
    Matrix.ext fun _ _ => rfl
  rw [h1, h2, h3, hA]

/-- Every star-invariant Gaussian integer has zero imaginary part and equals the cast of its
real part. -/
lemma gaussianInt_eq_intCast_re_of_star_eq {z : GaussianInt} (hz : star z = z) :
    ((z.re : ℤ) : GaussianInt) = z := by
  have him : -z.im = z.im := congrArg Zsqrtd.im hz
  have him0 : z.im = 0 := by omega
  ext
  · simp
  · simp [him0]

/-- The integer cast `ℤ →+* ℤ[i]` is injective. -/
lemma intCastRingHom_gaussianInt_injective :
    Function.Injective (Int.castRingHom GaussianInt) := by
  intro a b hab
  have hre : ((a : GaussianInt)).re = ((b : GaussianInt)).re := congrArg Zsqrtd.re hab
  simpa using hre

/-- Every Hermitian matrix over the Gaussian integers `ℤ[i]` has a monic integer characteristic
polynomial `P : ℤ[X]` whose image in `ℤ[i][X]` equals `A.charpoly`. -/
theorem exists_monic_int_charpoly {A : Matrix n n GaussianInt} (hA : Aᴴ = A) :
    ∃ P : ℤ[X], P.Monic ∧ A.charpoly = P.map (Int.castRingHom GaussianInt) := by
  have hstar := charpoly_map_star_eq hA
  let P : ℤ[X] := ∑ k ∈ A.charpoly.support, Polynomial.monomial k (A.charpoly.coeff k).re
  have hPcoeff : ∀ k : ℕ, P.coeff k = (A.charpoly.coeff k).re := by
    intro k
    simp only [P, Polynomial.finsetSum_coeff, Polynomial.coeff_monomial]
    rw [Finset.sum_ite_eq']
    split_ifs with hk
    · rfl
    · have hc0 : A.charpoly.coeff k = 0 := by
        simpa [Polynomial.mem_support_iff] using hk
      simp [hc0]
  have hmap : A.charpoly = P.map (Int.castRingHom GaussianInt) := by
    apply Polynomial.ext
    intro k
    rw [Polynomial.coeff_map, hPcoeff k]
    have hck : star (A.charpoly.coeff k) = A.charpoly.coeff k := by
      have := congrArg (fun p : GaussianInt[X] => p.coeff k) hstar
      simpa [Polynomial.coeff_map, starRingEnd_apply] using this
    exact (gaussianInt_eq_intCast_re_of_star_eq hck).symm
  have hMonic : P.Monic := by
    have hA_monic : A.charpoly.Monic := Matrix.charpoly_monic A
    rw [hmap] at hA_monic
    have hdeg : (P.map (Int.castRingHom GaussianInt)).natDegree = P.natDegree :=
      Polynomial.natDegree_map_eq_of_injective intCastRingHom_gaussianInt_injective P
    apply intCastRingHom_gaussianInt_injective
    have hlc := hA_monic.leadingCoeff
    rw [Polynomial.leadingCoeff, hdeg, Polynomial.coeff_map] at hlc
    rw [Polynomial.leadingCoeff, map_one]
    exact hlc
  exact ⟨P, hMonic, hmap⟩

end CharpolyReal

section RationalRootNonsingularity

/-- By the Rational Root Theorem (`den_dvd_of_is_root`), no rational number with denominator
`≠ 1` can be a root of a monic integer polynomial. -/
theorem aeval_ne_zero_of_monic_of_den_ne_one {P : ℤ[X]} (hP : P.Monic) {q : ℚ} (hq : q.den ≠ 1) :
    Polynomial.aeval q P ≠ 0 := by
  intro hroot
  have hden : (IsFractionRing.den ℤ q : ℤ) ∣ P.leadingCoeff := den_dvd_of_is_root hroot
  rw [hP.leadingCoeff] at hden
  obtain ⟨z, hz⟩ : IsLocalization.IsInteger ℤ q :=
    IsFractionRing.isInteger_of_isUnit_den (isUnit_of_dvd_one hden)
  have hq_eq : q = (z : ℚ) := hz.symm
  rw [hq_eq, Rat.den_intCast] at hq
  exact hq rfl

/-- Specialization to `q = 1 / 2`: no monic integer polynomial vanishes at `1 / 2`. -/
theorem aeval_half_ne_zero_of_monic {P : ℤ[X]} (hP : P.Monic) :
    Polynomial.aeval (1 / 2 : ℚ) P ≠ 0 :=
  aeval_ne_zero_of_monic_of_den_ne_one hP (by norm_num)

variable {n : Type*} [Fintype n] [DecidableEq n]

/-- Lifting a Hermitian Gaussian-integer matrix `A` to `ℂ`, the shifted matrix
`A_ℂ - (q : ℂ) • 1` has nonzero determinant for every non-integer rational `q : ℚ`. -/
theorem det_sub_rat_smul_ne_zero {A : Matrix n n GaussianInt} (hA : Aᴴ = A)
    {q : ℚ} (hq : q.den ≠ 1) :
    (A.map GaussianInt.toComplex - (q : ℂ) • (1 : Matrix n n ℂ)).det ≠ 0 := by
  obtain ⟨P, hP_monic, hP_map⟩ := exists_monic_int_charpoly hA
  let A_C : Matrix n n ℂ := A.map GaussianInt.toComplex
  have hchar_C : A_C.charpoly = P.map (Int.castRingHom ℂ) := by
    change (A.map GaussianInt.toComplex).charpoly = P.map (Int.castRingHom ℂ)
    rw [Matrix.charpoly_map, hP_map, Polynomial.map_map]
    congr 1
    ext x
    simp
  have heval_C : A_C.charpoly.eval (q : ℂ) = ((Polynomial.aeval q P : ℚ) : ℂ) := by
    rw [hchar_C, Polynomial.aeval_def, Polynomial.eval₂_eq_eval_map]
    have hcomp : (Int.castRingHom ℂ) = (Rat.castHom ℂ).comp (Int.castRingHom ℚ) := by
      ext x
      simp
    have hmap_rat : P.map (Int.castRingHom ℂ) = (P.map (Int.castRingHom ℚ)).map (Rat.castHom ℂ) := by
      rw [Polynomial.map_map, ← hcomp]
    rw [hmap_rat]
    have hcast : (q : ℂ) = (Rat.castHom ℂ) q := rfl
    rw [hcast, Polynomial.eval_map_apply]
    rfl
  have hne_rat : Polynomial.aeval q P ≠ 0 := aeval_ne_zero_of_monic_of_den_ne_one hP_monic hq
  have hne_C : A_C.charpoly.eval (q : ℂ) ≠ 0 := by
    rw [heval_C]
    exact_mod_cast hne_rat
  have hdet_pos : ((q : ℂ) • (1 : Matrix n n ℂ) - A_C).det ≠ 0 := by
    have hsc : Matrix.scalar n (q : ℂ) = (q : ℂ) • (1 : Matrix n n ℂ) := by
      ext i j
      by_cases hij : i = j <;> simp [Matrix.scalar, hij]
    rw [← hsc, ← Matrix.eval_charpoly]
    exact hne_C
  have hneg : A_C - (q : ℂ) • (1 : Matrix n n ℂ) = -((q : ℂ) • (1 : Matrix n n ℂ) - A_C) := by
    abel
  rw [show A.map GaussianInt.toComplex = A_C from rfl, hneg, Matrix.det_neg]
  exact mul_ne_zero (pow_ne_zero _ (by norm_num)) hdet_pos

/-- Main Theorem 1a: For any finite Hermitian Gaussian-integer matrix `A`, the resolvent operator
`A_ℂ - (1 / 2 : ℂ) • 1` has nonzero determinant. -/
theorem det_sub_half_ne_zero {A : Matrix n n GaussianInt} (hA : Aᴴ = A) :
    (A.map GaussianInt.toComplex - (1 / 2 : ℂ) • (1 : Matrix n n ℂ)).det ≠ 0 := by
  have h := det_sub_rat_smul_ne_zero hA (q := (1 / 2 : ℚ)) (by norm_num)
  simpa using h

/-- Main Theorem 1b: For any finite Hermitian Gaussian-integer matrix `A`, the resolvent operator
`A_ℂ - (1 / 2 : ℂ) • 1` is invertible (`IsUnit`). -/
theorem isUnit_sub_half {A : Matrix n n GaussianInt} (hA : Aᴴ = A) :
    IsUnit (A.map GaussianInt.toComplex - (1 / 2 : ℂ) • (1 : Matrix n n ℂ)) := by
  rw [Matrix.isUnit_iff_isUnit_det]
  exact isUnit_iff_ne_zero.mpr (det_sub_half_ne_zero hA)

end RationalRootNonsingularity

end IncommensurateCut
