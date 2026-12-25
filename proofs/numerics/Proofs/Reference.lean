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

end Exact
