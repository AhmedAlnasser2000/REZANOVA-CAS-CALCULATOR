-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Sums of 64-bit amounts that stop at the top instead of wrapping. -/
import Aeneas
import Mathlib.Tactic
open Aeneas Aeneas.Std Result

namespace Meter

/-- The most a 64-bit amount can hold. -/
abbrev top : ℕ := 2^64 - 1

/-- Rust's `saturating_add` on 64-bit words. -/
theorem saturating_add_val (a b : U64) :
    (core.num.U64.saturating_add a b).val = min (a.val + b.val) top := by
  have hmax : UScalar.max .U64 = top := by rw [UScalar.max_def]; rfl
  simp only [core.num.U64.saturating_add, UScalar.saturating_add, UScalar.val, hmax]
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt]
  · exact min_comm _ _
  · exact lt_of_le_of_lt (min_le_left _ _) (by norm_num)

end Meter
