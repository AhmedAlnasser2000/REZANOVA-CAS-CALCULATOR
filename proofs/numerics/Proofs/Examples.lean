-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Tests of the references in `Exact.lean`, written by hand from the specification before anything was proved about the
program. A proof is only as good as its statement (IronSpec, OSDI 2024): these are cases a right statement must accept,
and cases it must reject. -/
import Mathlib.Tactic
import Proofs.Exact
open Bigint Exact

namespace Examples

-- Bit lengths and words.
example : bits 0 = 0 ∧ bits 1 = 1 ∧ bits (-1) = 1 ∧ bits 255 = 8 ∧ bits (-256) = 9 := by decide
example : W 0 = 1 ∧ W 64 = 1 ∧ W 65 = 2 := by decide

-- `new`: 12 = 3·2^2 is accepted; the limits of the exponent from both sides; an even mantissa may move it up.
example : newPrice 12 0 = some ⟨17, 1⟩ := by decide
example : newPrice 0 (10^30) = some ⟨17, 1⟩ := by decide
example : newPrice 1 (2^62 - 1) = some ⟨17, 1⟩ ∧ newPrice 1 (2^62) = none := by decide
example : newPrice (-3) (1 - 2^62) = some ⟨17, 1⟩ ∧ newPrice 1 (-2^62) = none := by decide
example : newPrice 2 (2^62 - 2) = some ⟨17, 1⟩ ∧ newPrice 2 (2^62 - 1) = none := by decide
example : newPrice 6 (2^62 - 3) = some ⟨17, 1⟩ ∧ newPrice 6 (2^62 - 2) = none := by decide

-- `add`: 3·2^1 + 1; adding zero costs nothing for the gap, however large; a gap up to the size limit.
example : addPrice ⟨3, 1⟩ ⟨1, 0⟩ = some ⟨18, 2⟩ := by decide
example : addPrice ⟨0, 0⟩ ⟨1, 10^12⟩ = some ⟨17, 1⟩ ∧ addPrice ⟨1, 10^12⟩ ⟨0, 0⟩ = some ⟨17, 1⟩ := by decide
example : addPrice ⟨1, 10^12⟩ ⟨1, 0⟩ = none := by decide
example : addPrice ⟨1, 64⟩ ⟨1, 0⟩ = some ⟨20, 4⟩ := by decide
example : (addPrice ⟨1, 2^28 - 2⟩ ⟨1, 0⟩).isSome ∧ addPrice ⟨1, 2^28 - 1⟩ ⟨1, 0⟩ = none := by decide
example : (addPrice ⟨1, 2^62 - 2⟩ ⟨1, 2^62 - 2⟩).isSome ∧ addPrice ⟨1, 2^62 - 1⟩ ⟨1, 2^62 - 1⟩ = none := by decide

-- `mul`, `mul_int`, `mul_pow2`: exponents add up; zero is never out of range.
example : mulPrice ⟨-3, 5⟩ ⟨7, -9⟩ = some ⟨17, 2⟩ := by decide
example : mulPrice ⟨1, 2^62 - 1⟩ ⟨1, 1⟩ = none ∧ (mulPrice ⟨1, 2^62 - 1⟩ ⟨0, 0⟩).isSome := by decide
example : mulPrice ⟨1, 1 - 2^62⟩ ⟨1, -1⟩ = none ∧ (mulPrice ⟨1, 2^62 - 1⟩ ⟨1, 1 - 2^62⟩).isSome := by decide
example : (mulIntPrice ⟨1, 2^62 - 64⟩ (-2^63)).isSome ∧ mulIntPrice ⟨1, 2^62 - 63⟩ 1 = none := by decide
example : mulPow2Price ⟨3, 5⟩ (-2^63) = none ∧ mulPow2Price ⟨0, 0⟩ (-2^63) = some ⟨17, 1⟩ := by decide

-- `compare`: signs, then top bits, then digits, then digits after a shift.
example : comparePrice ⟨3, 0⟩ ⟨-3, 0⟩ = ⟨16, 0⟩ ∧ comparePrice ⟨3, 10^12⟩ ⟨3, 0⟩ = ⟨16, 0⟩ := by decide
example : comparePrice ⟨5, 0⟩ ⟨7, 0⟩ = ⟨17, 0⟩ ∧ comparePrice ⟨5, 0⟩ ⟨3, 1⟩ = ⟨18, 1⟩ := by decide
example : comparePrice ⟨0, 0⟩ ⟨0, 0⟩ = ⟨16, 0⟩ := by decide

-- Fractions.
example : fromRatioPrice 6 3 = some ⟨20, 4⟩ ∧ fromRatioPrice 1 0 = some ⟨20, 4⟩ := by decide
example : toRatioPrice ⟨5, -3⟩ = some ⟨18, 2⟩ ∧ toRatioPrice ⟨0, 0⟩ = some ⟨18, 2⟩ := by decide
example : (toRatioPrice ⟨1, 2^28 - 1⟩).isSome ∧ toRatioPrice ⟨1, 2^28⟩ = none := by decide
example : (toRatioPrice ⟨1, 1 - 2^28⟩).isSome ∧ toRatioPrice ⟨1, -2^28⟩ = none := by decide

-- Products: words², then the two bounds. The root of 256·57 is 120, that of 256·1875 is 692.
example : P 56 56 = 3136 ∧ P 1 100000 = 100000 := by decide
example : P 57 57 = 15 * 57 * 120 / 32 := by
  have : Nat.sqrt (256 * 57) = 120 := (Nat.eq_sqrt.mpr (by norm_num)).symm
  simp [P, this]
example : P 1875 1875 = 33 * 3750 * 12 / 4 := by
  have : Nat.sqrt (256 * 1875) = 692 := (Nat.eq_sqrt.mpr (by norm_num)).symm
  simp [P, this]

-- Forms: 6·2^1 stands for the same number as 3·2^2, but only one of them is valid. So is only one zero.
example : (⟨6, 1⟩ : Num).value = (⟨3, 2⟩ : Num).value := by norm_num [Num.value]
example : (⟨3, 2⟩ : Num).Valid ∧ ¬ (⟨6, 1⟩ : Num).Valid ∧ ¬ (⟨0, 1⟩ : Num).Valid ∧ (⟨0, 0⟩ : Num).Valid := by
  simp only [Num.Valid]; decide
example : ¬ (⟨1, 2^62⟩ : Num).Valid ∧ (⟨-7, 1 - 2^62⟩ : Num).Valid := by simp only [Num.Valid]; decide

end Examples
