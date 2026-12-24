-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The work meter and the cost module of `rezanova-numerics` (`crates/rezanova-numerics/src/meter.rs`, `cost.rs`).

`f x ⦃ r => P ⦄` says: `f x` returns normally (no panic, no overflow) and its result `r` satisfies `P`. A function that
changes `self` returns the new `self` beside its result. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Generated.Meters
open Aeneas Aeneas.Std Result
open numerics

namespace Meter

/-- The most a 64-bit amount can hold. -/
abbrev top : ℕ := 2^64 - 1

/-- Rounding up a division by 64, in whole numbers. -/
private theorem ceil_64 (n : ℕ) : ⌈(n : ℚ) / 64⌉₊ = (n + 63) / 64 := by
  apply le_antisymm
  · rw [Nat.ceil_le, div_le_iff₀ (by norm_num)]
    have : n ≤ (n + 63) / 64 * 64 := by omega
    exact_mod_cast this
  · rw [Nat.div_le_iff_le_mul_add_pred (by norm_num)]
    have h := Nat.le_ceil ((n : ℚ) / 64)
    rw [div_le_iff₀ (by norm_num)] at h
    have : n ≤ ⌈(n : ℚ) / 64⌉₊ * 64 := by exact_mod_cast h
    omega

/-- Rust's `saturating_add` on 64-bit words. -/
private theorem saturating_add_val (a b : U64) :
    (core.num.U64.saturating_add a b).val = min (a.val + b.val) top := by
  have hmax : UScalar.max .U64 = top := by rw [UScalar.max_def]; rfl
  simp only [core.num.U64.saturating_add, UScalar.saturating_add, UScalar.val, hmax]
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt]
  · exact min_comm _ _
  · exact lt_of_le_of_lt (min_le_left _ _) (by norm_num)

/-- A size is the number of whole 64-bit words that hold the bits, and at least 1. -/
theorem words_of_bits_spec (bits : U64) :
    cost.words_of_bits bits ⦃ r => r.val = max 1 ⌈(bits.val : ℚ) / 64⌉₊ ⦄ := by
  unfold cost.words_of_bits
  split
  · rename_i small
    have h : bits.val ≤ 64 := by scalar_tac
    simp [ceil_64, show (bits.val + 63) / 64 ≤ 1 by omega]
  · rename_i large
    have h : 64 < bits.val := by scalar_tac
    step as ⟨i, hi⟩
    step as ⟨q, hq⟩
    step as ⟨r, hr⟩
    rw [ceil_64]
    simp_all
    omega

/-- The size of an integer is the size of its bit length. (`bit_len` is `rezanova-bigint`'s: ASSUMPTIONS.md, A1.) -/
theorem words_spec (x : rezanova_bigint.repr.BigInt) (bits : U64)
    (h : rezanova_bigint.repr.BigInt.bit_len x = ok bits) :
    cost.words x ⦃ r => r.val = max 1 ⌈(bits.val : ℚ) / 64⌉₊ ⦄ := by
  unfold cost.words
  rw [h]
  simpa using words_of_bits_spec bits

/-- Two costs add up in both amounts, and each stops at the top instead of wrapping. -/
theorem plus_spec (a b : rezanova_bigint.cost.Cost) :
    cost.plus a b ⦃ r =>
      r.work.val = min (a.work.val + b.work.val) top ∧ r.words.val = min (a.words.val + b.words.val) top ⦄ := by
  unfold cost.plus
  simp [lift, saturating_add_val]

/-! ### `rezanova-bigint`'s three meters, which this crate offers under its own name -/

/-- `Unmetered` accepts every charge. -/
theorem unmetered_charge_spec (m : meters.rezanova_bigint.cost.Unmetered) (c : meters.rezanova_bigint.cost.Cost) :
    meters.rezanova_bigint.cost.Unmetered.Insts.Rezanova_bigintCostMeter.charge m c ⦃ (answer, _) => answer = .Ok () ⦄ := by
  simp [meters.rezanova_bigint.cost.Unmetered.Insts.Rezanova_bigintCostMeter.charge]

/-- `Counting` accepts every charge and adds it to its totals, which stop at the top. -/
theorem counting_charge_spec (m : meters.rezanova_bigint.cost.Counting) (c : meters.rezanova_bigint.cost.Cost) :
    meters.rezanova_bigint.cost.Counting.Insts.Rezanova_bigintCostMeter.charge m c ⦃ (answer, m') =>
      answer = .Ok () ∧
      m'.work.val = min (m.work.val + c.work.val) top ∧
      m'.words.val = min (m.words.val + c.words.val) top ⦄ := by
  unfold meters.rezanova_bigint.cost.Counting.Insts.Rezanova_bigintCostMeter.charge
  simp [lift, saturating_add_val]

/-- Rust's `checked_sub` on 64-bit words, with the case that gives nothing first. -/
private theorem checked_sub_cases (a b : U64) :
    (a.val < b.val ∧ U64.checked_sub a b = none) ∨ (∃ d, U64.checked_sub a b = some d ∧ d.val + b.val = a.val) := by
  have h := U64.checked_sub_bv_spec a b
  cases hd : U64.checked_sub a b with
  | none => rw [hd] at h; exact Or.inl ⟨h, rfl⟩
  | some d => rw [hd] at h; obtain ⟨h1, h2, -⟩ := h; exact Or.inr ⟨d, rfl, by omega⟩

/-- `Budget`:
- a charge that both amounts cover is accepted, and exactly its cost is taken;
- a refused charge takes nothing;
- it is refused for `Work` if the work is short, and for `Memory` if only the words are.

The amounts are natural numbers, so "exactly its cost is taken" also says that no amount goes below zero. -/
theorem budget_charge_spec (m : meters.rezanova_bigint.cost.Budget) (c : meters.rezanova_bigint.cost.Cost) :
    meters.rezanova_bigint.cost.Budget.Insts.Rezanova_bigintCostMeter.charge m c ⦃ (answer, m') =>
      (c.work.val ≤ m.work_left.val ∧ c.words.val ≤ m.words_left.val →
        answer = .Ok () ∧
        m'.work_left.val + c.work.val = m.work_left.val ∧
        m'.words_left.val + c.words.val = m.words_left.val) ∧
      (m.work_left.val < c.work.val → answer = .Err .Work ∧ m' = m) ∧
      (c.work.val ≤ m.work_left.val ∧ m.words_left.val < c.words.val → answer = .Err .Memory ∧ m' = m) ⦄ := by
  unfold meters.rezanova_bigint.cost.Budget.Insts.Rezanova_bigintCostMeter.charge
  rcases checked_sub_cases m.work_left c.work with ⟨h, e⟩ | ⟨d, e, h⟩
  · simp [lift, e, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual, core.convert.FromSame]
    omega
  · rcases checked_sub_cases m.words_left c.words with ⟨h', e'⟩ | ⟨d', e', h'⟩
    · simp [lift, e, e', core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
        core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual, core.convert.FromSame]
      omega
    · simp [lift, e, e', core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch]
      omega

end Meter
