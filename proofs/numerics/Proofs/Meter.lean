-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The work meter and the cost module of `rezanova-numerics` (`crates/rezanova-numerics/src/meter.rs`, `cost.rs`).

`f x ⦃ r => P ⦄` says: `f x` returns normally (no panic, no overflow) and its result `r` satisfies `P`. A function that
changes `self` returns the new `self` beside its result. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Saturate
import Generated.Numerics
open Aeneas Aeneas.Std Result
open numerics

namespace Meter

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

end Meter
