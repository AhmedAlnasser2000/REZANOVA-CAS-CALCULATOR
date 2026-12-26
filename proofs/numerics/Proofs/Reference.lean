-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The references for gate N2 (`docs/architecture/numerics/n2-spec.md`): when an operation on rounded numbers refuses, what
it charges, and what "rounded once" gives. No Rust here. The proofs compare the program with this file, so a mistake here
would be a mistake nobody proves away: read it against the specification. `ReferenceExamples.lean` tests it. -/
import Mathlib.Tactic
import Proofs.Exact
import Proofs.Rounding
open Bigint Rounding

namespace Exact

/-! ### What comes out -/

/-- **q rounded once to p bits.** There is exactly one such number (`Rounding.IsRnd.exists`, `IsRnd.unique`). -/
noncomputable def rnd (w : Way) (p : ℕ) (q : ℚ) : ℚ := (IsRnd.exists w p q).choose

theorem rnd_spec (w : Way) (p : ℕ) (q : ℚ) : IsRnd w p q (rnd w p q) := (IsRnd.exists w p q).choose_spec

theorem rnd_eq {w : Way} {p : ℕ} {q r : ℚ} (h : IsRnd w p q r) : r = rnd w p q := h.unique (rnd_spec w p q)

/-! ### When an operation refuses by itself, and what it charges (§7) -/

/-- Why an operation refuses by itself. -/
inductive Stop
  | range
  | zeroDivisor
  deriving DecidableEq

/-- What an operation charges, or why it refuses. -/
inductive Fee
  | refuse (why : Stop)
  | pay (price : Price)
  deriving DecidableEq

/-- A precision from 2 to 2^27 bits. -/
def Precise (p : ℕ) : Prop := 2 ≤ p ∧ p ≤ 2^27
instance (p : ℕ) : Decidable (Precise p) := inferInstanceAs (Decidable (_ ∧ _))

/-- An exponent far enough from the limits ±2^62. -/
def Inside (e : ℤ) : Prop := -2^62 + 2^30 < e ∧ e < 2^62 - 2^30
instance (e : ℤ) : Decidable (Inside e) := inferInstanceAs (Decidable (_ ∧ _))

/-- 0, or a number whose top is far enough from the limits. -/
def Central (x : Num) : Prop := x.m ≠ 0 → Inside (x.e + bits x.m)
instance (x : Num) : Decidable (Central x) := inferInstanceAs (Decidable (_ → _))

/-- Whether the lower of two numbers lies below every digit that can decide a rounding to p bits: t and e are the top and the
exponent of the higher one, l is the lower one's top. -/
def Far (t e l : ℤ) (p : ℕ) : Prop := l ≤ min e (t - p - 2)
instance (t e l : ℤ) (p : ℕ) : Decidable (Far t e l p) := inferInstanceAs (Decidable (_ ≤ _))

/-- A price, and the rounding of n bits. -/
def Price.rounding (a : Price) (n : ℕ) : Price := ⟨a.work + W n, a.words + W n⟩

/-- Rounding a number. -/
def roundFee (x : Num) (p : ℕ) : Fee :=
  if ¬ Precise p ∨ ¬ Central x then .refuse .range else .pay (Price.rounding ⟨16, 0⟩ (bits x.m))

/-- The length of the unrounded sum. -/
def roundedSpan (x y : Num) (p : ℕ) : ℤ :=
  if x.m = 0 then bits y.m
  else if y.m = 0 then bits x.m
  else if y.e + bits y.m ≤ x.e + bits x.m then
    if Far (x.e + bits x.m) x.e (y.e + bits y.m) p then max (bits x.m) (p + 2) + 2 else span x y
  else
    if Far (y.e + bits y.m) y.e (x.e + bits x.m) p then max (bits y.m) (p + 2) + 2 else span x y

/-- A sum or a difference. -/
def roundedSumFee (x y : Num) (p : ℕ) : Fee :=
  if ¬ Precise p ∨ ¬ Central x ∨ ¬ Central y ∨ B < roundedSpan x y p then .refuse .range
  else .pay ((sumPrice (roundedSpan x y p).toNat).rounding (roundedSpan x y p).toNat)

/-- A product. -/
def roundedMulFee (x y : Num) (p : ℕ) : Fee :=
  if ¬ Precise p ∨ B < bits x.m + bits y.m ∨ (x.m ≠ 0 ∧ y.m ≠ 0 ∧ ¬ Inside (x.e + y.e)) then .refuse .range
  else .pay ((productPrice (bits x.m) (bits y.m)).rounding (bits x.m + bits y.m))

/-- The length of the dividend of a quotient with p bits. -/
def dividend (m n : ℤ) (p : ℕ) : ℕ := max (bits m) (bits n + p + 2)

/-- A quotient. -/
def roundedDivFee (x y : Num) (p : ℕ) : Fee :=
  if ¬ Precise p then .refuse .range
  else if y.m = 0 then .refuse .zeroDivisor
  else if B < dividend x.m y.m p ∨ (x.m ≠ 0 ∧ ¬ Inside (x.e - y.e)) then .refuse .range
  else .pay ((divisionPrice (dividend x.m y.m p) (bits y.m)).rounding (p + 3))

/-- A fraction of two integers. -/
def roundedRatioFee (n d : ℤ) (p : ℕ) : Fee :=
  if ¬ Precise p ∨ B < bits n ∨ B < bits d then .refuse .range
  else if d = 0 then .refuse .zeroDivisor
  else if B < dividend n d p then .refuse .range
  else .pay ((divisionPrice (dividend n d p) (bits d)).rounding (p + 3))

/-- The nearest integer. -/
def nearestIntegerFee (x : Num) : Fee :=
  if 0 < x.e ∧ B < bits x.m + x.e then .refuse .range else .pay (sumPrice (bits x.m + x.e.toNat))

/-! ### Balls: a middle x with a radius r, and a middle y with a radius s. A radius is k·2^f with k = 0 or 30 bits. -/

/-- One fixed part more. -/
def Fee.fixed : Fee → Fee
  | .refuse s => .refuse s
  | .pay p => .pay ⟨p.work + 16, p.words⟩

/-- A radius that is 0, or stays far enough from the limits when its exponent moves by `shift`. -/
def Fits (r : Num) (shift : ℤ) : Prop := r.m ≠ 0 → Inside (r.e + shift)
instance (r : Num) (k : ℤ) : Decidable (Fits r k) := inferInstanceAs (Decidable (_ → _))

/-- A product with a radius that is 0, or stays far enough from the limits. -/
def PartFits (x r : Num) : Prop := x.m ≠ 0 → Fits r x.e
instance (x r : Num) : Decidable (PartFits x r) := inferInstanceAs (Decidable (_ → _))

def ballRatioFee (n d : ℤ) (p : ℕ) : Fee := (roundedRatioFee n d p).fixed

def ballRoundFee (x r : Num) (p : ℕ) : Fee := if ¬ Fits r 0 then .refuse .range else (roundFee x p).fixed

/-- A sum or a difference of two balls. -/
def ballSumFee (x r y s : Num) (p : ℕ) : Fee :=
  if ¬ Fits r 0 ∨ ¬ Fits s 0 then .refuse .range else (roundedSumFee x y p).fixed

def ballMulFee (x r y s : Num) (p : ℕ) : Fee :=
  if ¬ PartFits x s ∨ ¬ PartFits y r ∨ ¬ PartFits r s then .refuse .range else (roundedMulFee x y p).fixed

/-- x·2^k: the radius keeps its exponent and its top in range. -/
def ballMulPow2Fee (x r : Num) (k : ℤ) : Fee :=
  if (r.m ≠ 0 ∧ ¬ (-X < r.e + k ∧ r.e + k + 30 < X)) ∨ (x.m ≠ 0 ∧ X ≤ |x.e + k|) then .refuse .range
  else .pay (onePass (bits x.m))

/-- How often 2 divides m, for m ≠ 0. -/
def twos (m : ℤ) : ℕ := Nat.log2 (Nat.gcd m.natAbs (2^(bits m)))

/-- The same number in its shortest form. -/
def Num.short (x : Num) : Num := if x.m = 0 then ⟨0, 0⟩ else ⟨x.m / 2^(twos x.m), x.e + twos x.m⟩

theorem twos_spec {m : ℤ} (h : m ≠ 0) : m = m / 2^(twos m) * 2^(twos m) ∧ m / 2^(twos m) % 2 = 1 := by
  obtain ⟨t, o, ho, hm⟩ := Nat.exists_eq_two_pow_mul_odd (Int.natAbs_ne_zero.mpr h)
  have h1 : 2^t < 2^(bits m) := lt_of_le_of_lt (Nat.le_of_dvd (Int.natAbs_pos.mpr h) ⟨o, hm⟩) (lt_two_pow_bits m)
  have h2 : t < bits m := (Nat.pow_lt_pow_iff_right (by norm_num)).mp h1
  have h3 : twos m = t := by
    unfold twos
    rw [hm, Nat.Coprime.gcd_mul_right_cancel _ (Nat.Coprime.pow_right _ ho.coprime_two_right),
      Nat.gcd_eq_left (pow_dvd_pow 2 h2.le), Nat.log2_two_pow]
  have h4 : (2:ℤ)^t ∣ m := by rw [← Int.natAbs_dvd_natAbs, hm, Int.natAbs_pow]; exact ⟨o, rfl⟩
  rw [h3]
  refine ⟨(Int.ediv_mul_cancel h4).symm, ?_⟩
  have h5 : (m / 2^t).natAbs = o := by
    rw [Int.natAbs_ediv_of_dvd h4, hm, Int.natAbs_pow]
    exact Nat.mul_div_cancel_left _ (by positivity)
  obtain ⟨k, hk⟩ := ho
  omega

/-- The shortest form is the same number, in its one form if it is in range. -/
theorem short_spec {x : Num} (hb : bits x.m ≤ B) (he : x.m ≠ 0 → -X < x.e ∧ x.e + bits x.m < X + 1) : x.short.Valid ∧ x.short.value = x.value := by
  unfold Num.short
  split
  · next h => exact ⟨Or.inl ⟨rfl, rfl⟩, by simp [Num.value, h]⟩
  · next h =>
    obtain ⟨h1, h2⟩ := twos_spec h
    obtain ⟨e1, e2⟩ := he h
    have m0 : x.m / 2^(twos x.m) ≠ 0 := by omega
    have hbits : bits x.m = bits (x.m / 2^(twos x.m)) + twos x.m := by conv_lhs => rw [h1, bits_shift m0]
    have := bits_pos m0
    refine ⟨Or.inr ⟨h2, by show bits (x.m / 2^(twos x.m)) ≤ B; omega, by show -X < x.e + twos x.m; omega, by show x.e + twos x.m < X; omega⟩, ?_⟩
    show ((x.m / 2^(twos x.m) : ℤ) : ℚ) * 2^(x.e + (twos x.m : ℤ)) = x.m * 2^x.e
    rw [zpow_add₀ (by norm_num : (2:ℚ) ≠ 0), zpow_natCast]
    have : (x.m : ℚ) = ((x.m / 2^(twos x.m) * 2^(twos x.m) : ℤ) : ℚ) := by rw [← h1]
    rw [this]; push_cast; ring

/-- "Contains": a sum whose first 30 bits matter. -/
def containsFee (x y : Num) : Fee := roundedSumFee y x 30

/-- Comparison of two balls. -/
def ballCompareFee (x r y s : Num) : Fee := if ¬ Fits r 0 ∨ ¬ Fits s 0 then .refuse .range else roundedSumFee x y 30

/-- The sizes of a ball: |x| and its radius, added to 30 bits. -/
def ballSizeFee (x r : Num) : Fee := roundedSumFee x r.short 30

/-- A ball between two numbers: two sums, of p and of 30 bits. -/
def endsFee (low high : Num) (p : ℕ) : Fee :=
  match roundedSumFee low high p, roundedSumFee low high 30 with
  | .pay a, .pay b => .pay ⟨a.work + b.work + 16, a.words + b.words⟩
  | .refuse s, _ => .refuse s
  | _, .refuse s => .refuse s

/-- The lowest and the highest exponent that a number in the divisor's ball can have. -/
def least (y s : Num) : ℤ := if s.m = 0 then y.e else min y.e s.e
def most (y : Num) : ℤ := y.e + bits y.m + 1

/-- Every step of a quotient's radius stays far enough from the limits. -/
def QuotientFits (x r y s : Num) : Prop :=
  Inside (least y s) ∧ Inside (most y) ∧ Fits r (-least y s) ∧ Fits r (-most y) ∧
    (x.m ≠ 0 → s.m ≠ 0 → Inside (x.e - y.e) ∧ Inside (s.e + (x.e - y.e)) ∧ Inside (s.e + (x.e - y.e) - least y s) ∧
      Inside (s.e + (x.e - y.e) - most y))
instance (x r y s : Num) : Decidable (QuotientFits x r y s) := by unfold QuotientFits; infer_instance

/-- A quotient of two balls: `ZeroDivisor` when the divisor's ball contains 0. -/
def ballDivFee (x r y s : Num) (p : ℕ) : Fee :=
  if ¬ Precise p then .refuse .range
  else if ¬ s.value < |y.value| then .refuse .zeroDivisor
  else if ¬ QuotientFits x r y s then .refuse .range
  else (roundedDivFee x y p).fixed

end Exact
