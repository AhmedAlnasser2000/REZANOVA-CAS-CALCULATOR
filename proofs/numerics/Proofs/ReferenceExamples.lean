-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Tests of the references of gate N2 (`Rounding.lean`, `Reference.lean`, `BallReference.lean`), written by hand from the
specification: cases a right statement must accept, and cases it must reject. -/
import Mathlib.Tactic
import Proofs.BallReference
open Bigint Exact Rounding

namespace ReferenceExamples

/-! ### Rounding once -/

private theorem top_five : top 5 = 3 := by
  have := top_int (m := 5) (by norm_num) 0
  rw [show bits 5 = 3 by decide] at this; simpa using this

/-- 5 = 2.5 · 2^1 to 2 bits, by hand. -/
private theorem five (w : Way) (r : ℚ) (n : ℤ) (h : r = n * 2) : IsRnd w 2 5 r ↔ Takes w (5/2) n := by
  have g : (2:ℚ)^(top 5 - ((2:ℕ):ℤ)) = 2 := by rw [top_five]; norm_num
  constructor
  · rintro (⟨h', _⟩ | ⟨_, m, hr, hm⟩)
    · norm_num at h'
    · rw [g] at hr hm
      have : (m:ℚ) = n := by linarith
      rwa [show m = n by exact_mod_cast this] at hm
  · intro hm; exact Or.inr ⟨by norm_num, n, by rw [g]; exact h, by rw [g]; exact hm⟩

-- 5 lies in the middle of 4 and 6: to nearest gives the even one, 4 = 2·2; up gives 6, down gives 4; nothing else is accepted.
example : IsRnd .near 2 5 4 := (five .near 4 2 (by norm_num)).mpr (Or.inr ⟨by norm_num, by norm_num⟩)
example : ¬ IsRnd .near 2 5 6 := fun h => by
  rcases (five .near 6 3 (by norm_num)).mp h with h | ⟨_, h⟩ <;> norm_num at h
example : IsRnd .up 2 5 6 := (five .up 6 3 (by norm_num)).mpr ⟨by norm_num, by norm_num, by norm_num⟩
example : ¬ IsRnd .up 2 5 4 := fun h => by have := ((five .up 4 2 (by norm_num)).mp h).1; norm_num at this
example : IsRnd .down 2 5 4 := (five .down 4 2 (by norm_num)).mpr ⟨by norm_num, by norm_num, by norm_num⟩
example : ¬ IsRnd .down 2 5 6 := fun h => by have := ((five .down 6 3 (by norm_num)).mp h).1; norm_num at this
-- The same number with another sign is not a rounding, and 5 itself has too many bits.
example : ¬ IsRnd .up 2 5 (-6) := fun h => by have := ((five .up (-6) (-3) (by norm_num)).mp h).2.2; norm_num at this
example : ¬ IsRnd .near 2 5 5 := fun h => by
  obtain ⟨n, e, hq, hn⟩ := h.short (by norm_num)
  have hb := Short.bits_le (p := 2) (m := 5) (e := 0) (by norm_num) (by norm_num) ⟨n, e, by rw [← hq]; norm_num, hn⟩
  exact absurd hb (by decide)
-- 0 is rounded to 0 only.
example : IsRnd .near 2 0 0 ∧ ¬ IsRnd .up 2 0 1 := ⟨Or.inl ⟨rfl, rfl⟩, by rintro (⟨_, h⟩ | ⟨h, _⟩) <;> norm_num at h⟩

/-! ### Fees -/

-- Precisions from 2 to 2^27.
example : roundFee ⟨5, 0⟩ 1 = .refuse .range ∧ roundFee ⟨5, 0⟩ 2 = .pay ⟨17, 1⟩ := by decide
example : roundFee ⟨5, 0⟩ (2^27) = .pay ⟨17, 1⟩ ∧ roundFee ⟨5, 0⟩ (2^27 + 1) = .refuse .range := by decide
-- The top must stay 2^30 away from the limits, on both sides; 0 is always in range.
example : roundFee ⟨1, 2^62 - 2^30 - 2⟩ 53 = .pay ⟨17, 1⟩ ∧ roundFee ⟨1, 2^62 - 2^30 - 1⟩ 53 = .refuse .range := by decide
example : roundFee ⟨1, -2^62 + 2^30⟩ 53 = .pay ⟨17, 1⟩ ∧ roundFee ⟨1, -2^62 + 2^30 - 1⟩ 53 = .refuse .range := by decide
example : roundFee ⟨0, 0⟩ 53 = .pay ⟨17, 1⟩ := by decide
-- A sum: 3·W(span) and 16. Far apart it costs no more, however large the gap; a gap just too small to be far may be too long.
example : roundedSumFee ⟨3, 0⟩ ⟨1, 0⟩ 53 = .pay ⟨19, 3⟩ ∧ roundedSumFee ⟨1, 64⟩ ⟨1, 0⟩ 64 = .pay ⟨22, 6⟩ := by decide
example : roundedSumFee ⟨1, 10^12⟩ ⟨1, 0⟩ 53 = .pay ⟨19, 3⟩ ∧ roundedSumFee ⟨1, 0⟩ ⟨-1, 10^12⟩ 53 = .pay ⟨19, 3⟩ := by decide
example : roundedSpan ⟨1, 10^12⟩ ⟨1, 0⟩ 100 = 104 ∧ roundedSpan ⟨2^200 + 1, 10^12⟩ ⟨1, 0⟩ 100 = 203 := by decide
-- The boundary at p = 53: far when the low top, 1, is at most min(e, e + 1 − 55).
example : Far 56 55 1 53 ∧ roundedSpan ⟨1, 55⟩ ⟨1, 0⟩ 53 = 57 := by decide
example : ¬ Far 55 54 1 53 ∧ roundedSpan ⟨1, 54⟩ ⟨1, 0⟩ 53 = 56 := by decide
example : roundedSumFee ⟨0, 0⟩ ⟨1, 0⟩ 53 = .pay ⟨19, 3⟩ := by decide
-- Products and quotients.
example : roundedMulFee ⟨3, 5⟩ ⟨-7, -9⟩ 53 = .pay ⟨18, 3⟩ := by decide
example : roundedMulFee ⟨1, 2^61⟩ ⟨1, 2^61⟩ 53 = .refuse .range ∧ roundedMulFee ⟨1, 2^61⟩ ⟨0, 0⟩ 53 = .pay ⟨18, 3⟩ := by decide
example : roundedDivFee ⟨3, 0⟩ ⟨0, 0⟩ 53 = .refuse .zeroDivisor ∧ roundedDivFee ⟨3, 0⟩ ⟨0, 0⟩ 1 = .refuse .range := by decide
example : roundedDivFee ⟨3, 0⟩ ⟨7, 0⟩ 53 = .pay ⟨21, 5⟩ ∧ dividend 3 7 53 = 58 := by decide
example : roundedRatioFee 5 0 53 = .refuse .zeroDivisor ∧ roundedRatioFee 0 7 53 = .pay ⟨21, 5⟩ := by decide
-- The nearest integer: the length of the result, or of the number itself.
example : nearestIntegerFee ⟨3, -5⟩ = .pay ⟨18, 2⟩ ∧ nearestIntegerFee ⟨1, 2^28 - 1⟩ = .pay ⟨16 + 2 * 2^22, 2 * 2^22⟩ ∧
    nearestIntegerFee ⟨1, 2^28⟩ = .refuse .range := by decide

/-! ### Fees of balls: 16 more, and the radii in range -/

example : ballSumFee ⟨3, 0⟩ ⟨2^29, -60⟩ ⟨1, 0⟩ ⟨0, 0⟩ 53 = .pay ⟨35, 3⟩ := by decide
example : ballSumFee ⟨3, 0⟩ ⟨2^29, 2^62 - 2^30⟩ ⟨1, 0⟩ ⟨0, 0⟩ 53 = .refuse .range := by decide
-- A radius near the limit may be scaled as long as its exponent and its top stay in range (the mistake found on 2026-12-25).
example : ballMulPow2Fee ⟨0, 0⟩ ⟨2^29, 0⟩ (2^62 - 31) = .pay ⟨17, 1⟩ ∧ ballMulPow2Fee ⟨0, 0⟩ ⟨2^29, 0⟩ (2^62 - 30) = .refuse .range := by decide
example : ballMulPow2Fee ⟨0, 0⟩ ⟨2^29, 0⟩ (1 - 2^62) = .pay ⟨17, 1⟩ ∧ ballMulPow2Fee ⟨0, 0⟩ ⟨2^29, 0⟩ (-2^62) = .refuse .range := by decide
-- The shortest form: 12·2^0 = 3·2^2, and 2^29·2^0 = 1·2^29.
example : (⟨12, 0⟩ : Num).short = ⟨3, 2⟩ ∧ (⟨2^29, 0⟩ : Num).short = ⟨1, 29⟩ ∧ (⟨0, 7⟩ : Num).short = ⟨0, 0⟩ := by decide

/-! ### Balls -/

-- 3 ± 1 has 2 and 4, and 2.5, but not 4.5.
example : (⟨3, 1⟩ : Disc).Has 2 ∧ (⟨3, 1⟩ : Disc).Has 4 ∧ (⟨3, 1⟩ : Disc).Has (5/2) ∧ ¬ (⟨3, 1⟩ : Disc).Has (9/2) := by
  unfold Disc.Has; norm_num [abs_le]
-- Signs: decided, 0, and not decided; 1 ± 1 touches 0, so it is not decided.
example : signOf ⟨3, 1⟩ = some 1 ∧ signOf ⟨-3, 1⟩ = some (-1) ∧ signOf ⟨0, 0⟩ = some 0 ∧ signOf ⟨1, 1⟩ = none ∧ signOf ⟨0, 1⟩ = none := by
  unfold signOf; norm_num

end ReferenceExamples
