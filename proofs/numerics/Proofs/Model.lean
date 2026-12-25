-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The assumed facts about bigint can all hold at once: here is a model of them, made of Lean's own integers. Without such
a model, two facts could contradict each other, and then everything could be "proved". -/
import Aeneas
import Mathlib.Tactic
import Proofs.Bigint
open Aeneas Aeneas.Std Result

namespace Bigint

private theorem word (n : ℕ) (h : n < 2^50) : n < 2^UScalarTy.U64.numBits := by
  simp [UScalarTy.numBits]; omega

/-- How often 2 divides z. -/
private noncomputable def twos (z : ℤ) : ℕ := multiplicity 2 z

private theorem twos_spec {z : ℤ} (h : z ≠ 0) : (2:ℤ)^(twos z) ∣ z ∧ ¬ (2:ℤ)^(twos z + 1) ∣ z := by
  have hf : FiniteMultiplicity (2:ℤ) z := Int.finiteMultiplicity_iff.mpr ⟨by decide, h⟩
  exact ⟨pow_multiplicity_dvd 2 z, hf.not_pow_dvd_of_multiplicity_lt (Nat.lt_succ_self _)⟩

private theorem twos_lt {z : ℤ} (h : z ≠ 0) : twos z < bits z := by
  have h1 := bits_dvd_le (twos_spec h).1 h
  have h2 := bits_shift (z := 1) one_ne_zero (twos z)
  rw [one_mul, show bits 1 = 1 from by decide] at h2
  omega

/-- What fits a machine integer. -/
private theorem fits {z : ℤ} (h : -2^63 ≤ z ∧ z < 2^63) : IScalar.cMin .I64 ≤ z ∧ z ≤ IScalar.cMax .I64 := by
  have h1 : IScalar.cMin .I64 = -2^63 := by simp [IScalar.cMin, IScalar.rMin, I64.rMin]
  have h2 : IScalar.cMax .I64 = 2^63 - 1 := by simp [IScalar.cMax, IScalar.rMax, I64.rMax]
  rw [h1, h2]; omega

open Classical in
/-- Integers as Lean has them. A length that does not fit a machine word is a failure, as it would be in Rust. -/
noncomputable def model : Ops where
  T := ℤ
  zero := ok 0
  one := ok 1
  from_i64 k := ok k.val
  clone := ok
  is_zero z := ok (decide (z = 0))
  is_odd z := ok (decide (z % 2 = 1))
  signum z := ok (if z < 0 then (-1)#i32 else if z = 0 then 0#i32 else 1#i32)
  to_i64 z := if h : -2^63 ≤ z ∧ z < 2^63 then ok (some (IScalar.ofInt z (fits h))) else ok none
  bit_len z := if h : bits z < 2^50 then ok (UScalar.ofNatCore (bits z) (word _ h)) else fail .panic
  trailing_zeros z := if z = 0 then ok none
    else if h : twos z < 2^50 then ok (some (UScalar.ofNatCore (twos z) (word _ h))) else fail .panic
  eq x y := ok (decide (x = y))
  cmp x y := ok (compare x y)
  shl z k := ok (z * 2^k.val)
  shr_floor z k := ok (z / 2^k.val)
  neg z := ok (-z)
  add x y := ok (x + y)
  sub x y := ok (x - y)
  mul x y := ok (x * y)
  div_rem x y := if y = 0 then ok none else ok (some (Int.tdiv x y, Int.tmod x y))

private theorem bits_mono {x y : ℤ} (h : x.natAbs ≤ y.natAbs) : bits x ≤ bits y :=
  bits_le.mpr (lt_of_le_of_lt h (lt_two_pow_bits y))

private theorem small (k : I64) : bits k.val < 2^50 := by
  have : bits k.val ≤ 64 := by
    rw [bits_le]
    have h1 := k.hmin; have h2 := k.hmax
    simp [IScalarTy.numBits] at h1 h2
    omega
  omega

private theorem sign (z : ℤ) : (if z < 0 then (-1)#i32 else if z = 0 then 0#i32 else 1#i32).val = z.sign := by
  rcases lt_trichotomy z 0 with h | h | h
  · rw [ite_eq_left h, Int.sign_eq_neg_one_of_neg h]; rfl
  · subst h; rfl
  · rw [ite_eq_right (by omega), ite_eq_right (by omega), Int.sign_eq_one_of_pos h]; rfl

private theorem zeros {z : ℤ} (h : bits z < 2^50) : ∃ r, model.trailing_zeros z = ok r ∧
    match r with
    | none => z = 0
    | some t => z ≠ 0 ∧ (2:ℤ)^t.val ∣ z ∧ ¬ (2:ℤ)^(t.val + 1) ∣ z := by
  by_cases h0 : z = 0
  · exact ⟨none, ite_eq_left h0, h0⟩
  · have hs := twos_spec h0
    exact ⟨some _, (ite_eq_right h0).trans (dite_eq_left (lt_trans (twos_lt h0) h)), h0, hs.1, hs.2⟩

private theorem left {z : ℤ} {k : U64} (h : bits z + k.val ≤ 2^30) : bits (z * 2^k.val) < 2^50 := by
  by_cases h0 : z = 0
  · subst h0; simp [bits_zero]
  · rw [bits_shift h0]; omega

private theorem sum {x y : ℤ} (hx : bits x ≤ 2^30) (hy : bits y ≤ 2^30) : bits (x + y) < 2^50 := by
  have := bits_add_le hx hy
  omega

private theorem quotient {x : ℤ} (y : ℤ) (h : bits x < 2^50) : bits (Int.tdiv x y) < 2^50 :=
  lt_of_le_of_lt (bits_mono (by rw [Int.natAbs_tdiv]; exact Nat.div_le_self _ _)) h

private theorem rest {x : ℤ} (y : ℤ) (h : bits x < 2^50) : bits (Int.tmod x y) < 2^50 :=
  lt_of_le_of_lt (bits_mono (by rw [Int.natAbs_tmod]; exact Nat.mod_le _ _)) h

/-- **The facts hold in the model, so they do not contradict each other.** -/
theorem facts_consistent : Nonempty (Facts model) :=
  ⟨{val := fun z : ℤ => z
    fine := fun z : ℤ => bits z < 2^50
    size := fun h => h
    zero := ⟨(0:ℤ), rfl, by simp [bits_zero], rfl⟩
    one := ⟨(1:ℤ), rfl, by rw [show bits (1:ℤ) = 1 from by decide]; norm_num, rfl⟩
    from_i64 := fun k => ⟨k.val, rfl, small k, rfl⟩
    clone := fun _ => rfl
    is_zero := fun _ => by simp [model]
    is_odd := fun _ => by simp [model]
    signum := fun {z} _ => ⟨_, rfl, sign z⟩
    to_i64 := fun {z : ℤ} _ => by
      by_cases h : -2^63 ≤ z ∧ z < 2^63
      · exact ⟨some _, dite_eq_left h, IScalar.ofInt_val_eq _⟩
      · exact ⟨none, dite_eq_right h, h⟩
    bit_len := fun h => ⟨_, dite_eq_left h, rfl⟩
    trailing_zeros := fun h => zeros h
    eq := fun _ _ => by simp [model]
    cmp := fun _ _ => rfl
    shl := fun _ hb => ⟨_, rfl, left hb, rfl⟩
    shr_floor := fun k h => ⟨_, rfl, lt_of_le_of_lt (bits_mono (Int.natAbs_ediv_le_natAbs _ _)) h, rfl⟩
    neg := fun {z} h => ⟨_, rfl, (bits_neg z).trans_lt h, rfl⟩
    add := fun _ _ hx hy => ⟨_, rfl, sum hx hy, rfl⟩
    sub := fun {x y} _ _ hx hy => ⟨_, rfl, sum hx ((bits_neg y).trans_le hy), rfl⟩
    mul := fun {x y} _ _ hb => ⟨_, rfl, lt_of_le_of_lt (bits_mul_le x y) (lt_of_le_of_lt hb (by norm_num)), rfl⟩
    div_rem := fun {x y} hx _ _ _ h0 => ⟨_, _, ite_eq_right h0, quotient y hx, rest y hx, rfl, rfl⟩}⟩

end Bigint
