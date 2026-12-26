-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Exact numbers m·2^e as mathematics: their one form, and the reference for every operation of `Dyadic`
(`docs/architecture/numerics/n1-spec.md` §2 to §4). No Rust here. The proofs in `Dyadic.lean` compare the program with
this file, so a mistake here would be a mistake nobody proves away: read it against the specification. The examples in
`Examples.lean` test it. -/
import Mathlib.Tactic
import Proofs.Bigint
open Bigint

namespace Exact

/-- The most bits a mantissa may have. -/
def B : ℕ := 2^28
/-- Exponents lie strictly between −X and X. -/
def X : ℤ := 2^62

/-- The pair m·2^e. -/
structure Num where
  m : ℤ
  e : ℤ
  deriving DecidableEq

/-- The number a pair stands for. -/
def Num.value (x : Num) : ℚ := x.m * (2:ℚ)^x.e

/-- The shortest form, in range: 0·2^0, or an odd mantissa. -/
def Num.Valid (x : Num) : Prop :=
  (x.m = 0 ∧ x.e = 0) ∨ (x.m % 2 = 1 ∧ bits x.m ≤ B ∧ -X < x.e ∧ x.e < X)

/-! ### Costs (§4) -/

structure Price where
  work : ℕ
  words : ℕ
  deriving DecidableEq

/-- The size of n bits in 64-bit words, at least 1. -/
def W (n : ℕ) : ℕ := max 1 ((n + 63) / 64)

/-- The work of a product of a and b words. -/
def P (a b : ℕ) : ℕ :=
  if min a b ≤ 56 then a * b
  else min (15 * max a b * Nat.sqrt (256 * min a b) / 32) (33 * (a + b) * (Nat.log2 (a + b) + 1) / 4)

def onePass (n : ℕ) : Price := ⟨16 + W n, W n⟩
def sumPrice (span : ℕ) : Price := ⟨16 + 2 * W span, 2 * W span⟩
def productPrice (a b : ℕ) : Price := ⟨16 + P (W a) (W b), W a + W b⟩

def divisionPrice (a b : ℕ) : Price := ⟨16 + W a + W b + 2 * P (W a) (W b), 2 * (W a + W b)⟩

/-- The public figures for plain integers, for every size a `u64` holds. Above 2^28 bits no budget covers the work. -/
def productFigure (a b : ℕ) : Price := if max a b ≤ B then productPrice a b else ⟨2^64 - 1, W a + W b⟩
def divisionFigure (a b : ℕ) : Price := if max a b ≤ B then divisionPrice a b else ⟨2^64 - 1, 2 * (W a + W b)⟩

/-! ### When an operation refuses (`none`) and what it charges (§3, §4) -/

/-- `new(m, e)`. -/
def newPrice (m e : ℤ) : Option Price :=
  if m = 0 then some (onePass 0)
  else if B < bits m ∨ e ≤ -X then none
  else if m % 2 = 1 ∧ X ≤ e then none
  else if m % 2 = 0 ∧ X ≤ e + bits m - 1 then none
  else some (onePass (bits m))

/-- The highest position either number reaches, less the lowest exponent, and one bit for the carry. -/
def span (x y : Num) : ℤ := max (x.e + bits x.m) (y.e + bits y.m) - min x.e y.e + 1

/-- `add` and `sub`. -/
def addPrice (x y : Num) : Option Price :=
  if x.m = 0 then some (onePass (bits y.m))
  else if y.m = 0 then some (onePass (bits x.m))
  else if x.e = y.e then
    if X ≤ x.e + max (bits x.m) (bits y.m) then none else some (sumPrice (max (bits x.m) (bits y.m) + 1))
  else if B < span x y then none else some (sumPrice (span x y).toNat)

/-- `midpoint`: the sum, whose exponent must have room for one step down. -/
def midpointPrice (x y : Num) : Option Price :=
  if x.e = 1 - X ∨ y.e = 1 - X then none else addPrice x y

/-- `mul`. -/
def mulPrice (x y : Num) : Option Price :=
  if x.m ≠ 0 ∧ y.m ≠ 0 ∧ (B < bits x.m + bits y.m ∨ X ≤ |x.e + y.e|) then none
  else some (productPrice (bits x.m) (bits y.m))

/-- `mul_int`. -/
def mulIntPrice (x : Num) (k : ℤ) : Option Price :=
  if x.m ≠ 0 ∧ k ≠ 0 ∧ (B < bits x.m + 64 ∨ X ≤ x.e + 63) then none
  else some ⟨16 + W (bits x.m), W (bits x.m) + 1⟩

/-- `mul_pow2`. -/
def mulPow2Price (x : Num) (k : ℤ) : Option Price :=
  if x.m ≠ 0 ∧ X ≤ |x.e + k| then none else some (onePass (bits x.m))

/-- `compare`, which never refuses by itself. -/
def comparePrice (x y : Num) : Price :=
  if x.m.sign ≠ y.m.sign ∨ x.m = 0 ∨ x.e + bits x.m ≠ y.e + bits y.m then ⟨16, 0⟩
  else if x.e = y.e then ⟨16 + W (max (bits x.m) (bits y.m)), 0⟩
  else ⟨16 + 2 * W (max (bits x.m) (bits y.m)), W (max (bits x.m) (bits y.m))⟩

/-- `from_ratio(n, d)`. -/
def fromRatioPrice (n d : ℤ) : Option Price :=
  if B < bits n ∨ B < bits d then none
  else some (divisionPrice (bits n) (bits d))

/-- `to_ratio`: the words of both results. -/
def toRatioPrice (x : Num) : Option Price :=
  if 0 ≤ x.e then
    if (B:ℤ) < bits x.m + x.e then none
    else some ⟨16 + (W (bits x.m + x.e.toNat) + W 1), W (bits x.m + x.e.toNat) + W 1⟩
  else if (B:ℤ) < 1 - x.e then none
  else some ⟨16 + (W (bits x.m) + W (1 + (-x.e).toNat)), W (bits x.m) + W (1 + (-x.e).toNat)⟩

/-! ### One form -/

theorem Num.Valid.odd {x : Num} (h : x.Valid) (h0 : x.m ≠ 0) : x.m % 2 = 1 := by
  rcases h with h | h
  · exact absurd h.1 h0
  · exact h.1

theorem value_zero_iff (x : Num) : x.value = 0 ↔ x.m = 0 := by
  have : (2:ℚ)^x.e ≠ 0 := by positivity
  simp [Num.value, this]

/-- m·2^a = n·2^b with m, n odd and a ≤ b forces a = b. -/
private theorem same_exponent {m n a b : ℤ} (hm : m % 2 = 1) (hab : a ≤ b)
    (h : (m:ℚ) * 2^a = n * 2^b) : a = b := by
  by_contra hne
  obtain ⟨k, hk⟩ : ∃ k : ℕ, b = a + (k + 1) := ⟨(b - a - 1).toNat, by omega⟩
  have two : (2:ℚ) ≠ 0 := by norm_num
  have ha : (2:ℚ)^a ≠ 0 := by positivity
  rw [hk, zpow_add₀ two, ← mul_assoc, mul_right_comm] at h
  have h' := mul_right_cancel₀ ha h
  have e : m = n * 2^(k+1) := by
    have : (m:ℚ) = ((n * 2^(k+1) : ℤ) : ℚ) := by push_cast; rw [h']; norm_cast
    exact_mod_cast this
  rw [e, pow_succ, ← mul_assoc] at hm
  omega

/-- **Each number has one form.** -/
theorem one_form {x y : Num} (hx : x.Valid) (hy : y.Valid) : x.value = y.value ↔ x = y := by
  refine ⟨fun h => ?_, fun h => by rw [h]⟩
  rcases x with ⟨m, e⟩; rcases y with ⟨n, f⟩
  by_cases hm : m = 0
  · have hn : n = 0 := by
      have := (value_zero_iff ⟨m, e⟩).mpr hm
      exact (value_zero_iff ⟨n, f⟩).mp (h ▸ this)
    subst hm; subst hn
    simp [Num.Valid] at hx hy
    simp [hx, hy]
  · have hn : n ≠ 0 := by
      intro hn
      have := (value_zero_iff ⟨n, f⟩).mpr hn
      exact hm ((value_zero_iff ⟨m, e⟩).mp (h.trans this))
    have h' : (m:ℚ) * 2^e = n * 2^f := h
    have hef : e = f := by
      rcases le_total e f with hle | hle
      · exact same_exponent (hx.odd hm) hle h'
      · exact (same_exponent (hy.odd hn) hle h'.symm).symm
    subst hef
    have hp : (2:ℚ)^e ≠ 0 := by positivity
    have : (m:ℚ) = n := mul_right_cancel₀ hp h'
    simp [show m = n by exact_mod_cast this]

end Exact
