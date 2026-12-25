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

/-- The highest 64 bits fit a machine word. -/
private theorem high (z : ℤ) : z.natAbs * 2^64 / 2^(bits z) < 2^UScalarTy.U64.numBits := by
  apply Nat.div_lt_of_lt_mul
  exact Nat.mul_lt_mul_of_pos_right (lt_two_pow_bits z) (by positivity)

/-- A `Fixed` of the model: a number of 32·D bits. -/
abbrev Bits (D : Usize) := {n : ℕ // n < 2^(32 * D.val)}

theorem signed_lt {D n : ℕ} (h : n < 2^(32 * D)) : (signed D n).natAbs < 2^(32 * D) := by
  have h1 : (n : ℤ) < 2^(32 * D) := by exact_mod_cast h
  zify; rw [abs_lt]; unfold signed
  split
  · constructor <;> linarith [show (0:ℤ) ≤ n by positivity, show (0:ℤ) < 2^(32 * D) by positivity]
  · next g =>
    have g : (2:ℤ)^(32 * D) ≤ 2 * n := by exact_mod_cast not_lt.mp g
    constructor <;> linarith [show (0:ℤ) < 2^(32 * D) by positivity]

/-- What is left of a number modulo 2^(32·D). -/
def cut (D : Usize) (z : ℤ) : Bits D := ⟨(z % 2^(32 * D.val)).toNat, by
  have h1 := Int.emod_nonneg z (show (2:ℤ)^(32 * D.val) ≠ 0 by positivity)
  have h2 := Int.emod_lt_of_pos z (show (0:ℤ) < 2^(32 * D.val) by positivity)
  zify; rw [Int.toNat_of_nonneg h1]; exact h2⟩

theorem cut_congr (D : Usize) (z : ℤ) : ((cut D z).1 : ℤ) ≡ z [ZMOD 2^(32 * D.val)] := by
  show (((z % 2^(32 * D.val)).toNat : ℕ) : ℤ) ≡ z [ZMOD _]
  rw [Int.toNat_of_nonneg (Int.emod_nonneg z (by positivity))]
  exact Int.mod_modEq _ _

theorem cut_small (D : Usize) {n : ℕ} (h : n < 2^(32 * D.val)) : (cut D n).1 = n := by
  show ((n : ℤ) % 2^(32 * D.val)).toNat = n
  rw [Int.emod_eq_of_lt (by positivity) (by exact_mod_cast h)]; simp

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
  top_bits z := ok (UScalar.ofNatCore (z.natAbs * 2^64 / 2^(bits z)) (high z), decide (¬ 2^(bits z) ∣ z.natAbs * 2^64))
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
  Fix := Bits
  fix_zero D := ok ⟨0, by positivity⟩
  fix_from_abs D z := if h : z.natAbs < 2^(32 * D.val) then ok (some ⟨z.natAbs, h⟩) else ok none
  fix_set_mul {D _ _} _ a b := ok (cut D ((a.1 * b.1 : ℕ) : ℤ))
  fix_shr {D} x k := ok (true, ⟨x.1 / 2^k.val, lt_of_le_of_lt (Nat.div_le_self _ _) x.2⟩)
  fix_add_shl {D _} x a k := ok (cut D (x.1 + a.1 * 2^k.val))
  fix_sub_shl {D _} x a k := ok (cut D (x.1 - a.1 * 2^k.val))
  fix_to_bigint_signed {D} x := ok (signed D.val x.1)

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
    top_bits := fun _ => ⟨_, rfl, rfl, by simp⟩
    bit_len := fun h => ⟨_, dite_eq_left h, rfl⟩
    trailing_zeros := fun h => zeros h
    eq := fun _ _ => by simp [model]
    cmp := fun _ _ => rfl
    shl := fun _ hb => ⟨_, rfl, left hb, rfl⟩
    shr_floor := fun k h => ⟨_, rfl, lt_of_le_of_lt (bits_mono (Int.natAbs_ediv_le_natAbs _ _)) h, rfl⟩
    nat := fun x => x.1
    nat_lt := fun x => x.2
    fix_zero := fun _ => ⟨_, rfl, rfl⟩
    fix_from_abs := fun {D z} _ _ => by
      by_cases h : z.natAbs < 2^(32 * D.val)
      · exact ⟨some _, dite_eq_left h, rfl⟩
      · exact ⟨none, dite_eq_right h, by
          show 32 * D.val < bits z
          by_contra hc; exact h (bits_le.mp (not_lt.mp hc))⟩
    fix_set_mul := fun {D A B} _ a b h _ _ _ => ⟨_, rfl, cut_small D (by
      have := Nat.mul_lt_mul_of_lt_of_le a.2 b.2.le (by positivity)
      rwa [← pow_add, ← Nat.mul_add, ← h] at this)⟩
    fix_shr := fun _ _ _ => ⟨_, rfl, rfl⟩
    fix_add_shl := fun {D _} _ _ _ _ _ _ => ⟨_, rfl, cut_congr D _⟩
    fix_sub_shl := fun {D _} _ _ _ _ _ _ => ⟨_, rfl, cut_congr D _⟩
    fix_to_bigint_signed := fun {D} x hD => ⟨_, rfl, by
      have h := signed_lt x.2
      have : bits (signed D.val x.1) ≤ 32 * D.val := bits_le.mpr h
      have := hD.2.2
      show bits (signed D.val x.1) < 2^50
      omega, rfl⟩
    neg := fun {z} h => ⟨_, rfl, (bits_neg z).trans_lt h, rfl⟩
    add := fun _ _ hx hy => ⟨_, rfl, sum hx hy, rfl⟩
    sub := fun {x y} _ _ hx hy => ⟨_, rfl, sum hx ((bits_neg y).trans_le hy), rfl⟩
    mul := fun {x y} _ _ hb => ⟨_, rfl, lt_of_le_of_lt (bits_mul_le x y) (lt_of_le_of_lt hb (by norm_num)), rfl⟩
    long := trivial
    long_division := True
    div_rem_if := fun {x y} hx _ _ h0 _ => ⟨_, _, ite_eq_right h0, quotient y hx, rest y hx, rfl, rfl⟩}⟩

end Bigint
