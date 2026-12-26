-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The three work meters of `rezanova-bigint` (`cost.rs`), which our crate offers under its own name. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Saturate
import Generated.Meters
open Aeneas Aeneas.Std Result

namespace Meter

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
