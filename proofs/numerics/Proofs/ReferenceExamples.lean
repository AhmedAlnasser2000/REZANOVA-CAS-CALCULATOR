-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Tests of the references of gate N2 (`Rounding.lean`, `Reference.lean`, `BallReference.lean`, `SumReference.lean`,
`LogReference.lean`), written by hand from the specification: cases a right statement must accept, and cases it must reject. -/
import Mathlib.Tactic
import Proofs.BallReference
import Proofs.SumReference
import Proofs.LogReference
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

/-! ### Long sums -/

-- Cut toward zero, on both sides; a number that ends above the window's end stays whole.
example : cutTo 7 0 1 = 3 ∧ cutTo (-7) 0 1 = -3 ∧ cutTo 5 3 1 = 20 ∧ cutTo 1 0 5 = 0 ∧ cutTo (-1) 0 5 = 0 := by decide
-- Units are rounded up: 15/4 is 4, 16/4 is 4, and any part that is not 0 counts at least 1.
example : units 3 5 2 = 4 ∧ units 4 4 2 = 4 ∧ units 1 1 20 = 1 ∧ units 0 5 2 = 0 := by unfold units; norm_num [Int.ceil_eq_iff]

/-- 3·5 with radii 0 and 1·2^−4. -/
private def term : Term := ⟨⟨3, 0⟩, ⟨0, 0⟩, ⟨5, 1⟩, ⟨2^29, -33⟩⟩
-- The top of 3 is 2 and that of 5·2 is 4, so the product's is 6; the radius of 5·2 has the top −3, and times 3 it is −1.
example : term.top = ((6 : ℤ) : WithBot ℤ) ∧ term.spread = ((-1 : ℤ) : WithBot ℤ) ∧ term.length = 5 := by decide
-- 15·2 loses something from 2^2 on, and nothing at 2^1.
example : term.Loses 2 ∧ ¬ term.Loses 1 ∧ term.cut 1 = 15 ∧ term.cut 2 = 7 := by decide

/-- A start and products 1·1. -/
private def ones (start : ℤ) : ℕ → Term := fun i => if i = 0 then ⟨⟨start, 0⟩, ⟨0, 0⟩, ⟨1, 0⟩, ⟨0, 0⟩⟩ else ⟨⟨1, 0⟩, ⟨0, 0⟩, ⟨1, 0⟩, ⟨0, 0⟩⟩
-- A start that is 0 does not count. Two products of top 2 at 53 bits: the window ends at 2 − (53 + 2 + 2).
example : firstOf (ones 0) = 1 ∧ firstOf (ones 7) = 0 ∧ (counted (ones 0) 2).card = 2 ∧ (counted (ones 7) 2).card = 3 := by decide
example : lowOf (counted (ones 0) 2) (ones 0) 53 = -55 ∧ unitOf (counted (ones 0) 2) (ones 0) = 0 := by decide
-- The prices of the fixed cases: 57 and 7 for the rounded sum, 89 and 7 for balls, 108 and 10 for its three partial sums.
example : windowWords 53 2 = 1 ∧ windowWords 60 2 = 2 := by decide
example : 16 + 1 + 2 * ((ones 0 1).price 0 1).work = 57 ∧ 1 + 2 * ((ones 0 1).price 0 1).words = 7 ∧ 16 + 1 + 2 * ((ones 0 1).price 16 1).work = 89 := by decide
example : partsPrice (ones 0) 2 53 ⟨57, 7⟩ = ⟨108, 10⟩ ∧ partsPrice (ones 0) 1 53 ⟨20, 3⟩ = ⟨20, 3⟩ := by decide
-- No product costs 16 and is 0; a precision of 1 is refused, and so are more than 2^26 products.
example : roundedSumOfFee (ones 0) 0 53 = .pay ⟨16, 0⟩ ∧ roundedSumOfFee (ones 0) 0 1 = .refuse .range := by
  constructor
  · unfold roundedSumOfFee callFee; rw [ite_eq_right (by decide), ite_eq_left (by decide)]
  · unfold roundedSumOfFee callFee; rw [ite_eq_left (by decide)]
example : roundedSumOfFee (ones 0) (2^26 + 1) 53 = .refuse .range := by
  unfold roundedSumOfFee callFee counted
  rw [ite_eq_left (Or.inr (by rw [Nat.card_Ico, show firstOf (ones 0) = 1 by decide]; norm_num))]
-- Two factors at the limit are refused, whatever stands beside them (the mistake found on 2026-12-25).
example : ¬ TopInside ((2^63 : ℤ) : WithBot ℤ) ∧ TopInside ((0 : ℤ) : WithBot ℤ) ∧ TopInside ⊥ := by
  refine ⟨fun h => ?_, fun e h => ?_, fun e h => absurd h WithBot.bot_ne_coe⟩
  · have := h _ rfl; unfold Inside at this; norm_num at this
  · rw [← WithBot.coe_inj.mp h]; decide

/-! ### The logarithm -/

-- The prices of the fixed cases, and 1 to 1,024 places.
example : logFee ⟨1, 0⟩ ⟨0, 0⟩ 1 = .pay ⟨79, 19⟩ ∧ logFee ⟨3, 0⟩ ⟨0, 0⟩ 8 = .pay ⟨233, 75⟩ := by decide
example : logFee ⟨1, 0⟩ ⟨0, 0⟩ 0 = .refuse .range ∧ logFee ⟨1, 0⟩ ⟨0, 0⟩ 1025 = .refuse .range := by decide
-- log₂ 8 = 3 to 1 place: 3 and 2.5 are lower bounds, 3.5 and 2.25 are not.
example : LogLow ⟨8, 0⟩ 1 3 ∧ LogLow ⟨8, 0⟩ 1 (5/2) ∧ ¬ LogLow ⟨8, 0⟩ 1 (7/2) ∧ ¬ LogLow ⟨8, 0⟩ 1 (9/4) := by
  have h : Real.logb 2 (|((8 : ℚ) : ℝ)| - ((0 : ℚ) : ℝ)) = 3 := by
    rw [show |((8 : ℚ) : ℝ)| - ((0 : ℚ) : ℝ) = (2:ℝ)^(3:ℝ) by norm_num, Real.logb_rpow (by norm_num) (by norm_num)]
  unfold LogLow
  simp only [h]
  refine ⟨⟨⟨12, by norm_num⟩, by norm_num, by norm_num⟩, ⟨⟨10, by norm_num⟩, by norm_num, by norm_num⟩, fun h' => ?_, fun h' => ?_⟩
  · have := h'.2.1; norm_num at this
  · have := h'.2.2; norm_num at this

end ReferenceExamples
