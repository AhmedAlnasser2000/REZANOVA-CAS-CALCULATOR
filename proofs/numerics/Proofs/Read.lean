-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The readers of `Dyadic`, which cost nothing, and `compare`, which costs what `Exact.comparePrice` says. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-! ### Reading -/

theorem is_zero_exact {a : dyadic.Dyadic} (ha : Good H a) :
    dyadic.Dyadic.is_zero a = ok (decide (value H a = 0)) := by
  unfold dyadic.Dyadic.is_zero
  rw [show rezanova_bigint.repr.BigInt.is_zero a.mant = _ from H.is_zero ha.fine]
  congr 1; exact decide_eq_decide.mpr (value_zero_iff (num H a)).symm

/-- The value has the sign of the mantissa. -/
theorem sign_value (x : Num) : SignType.sign x.value = SignType.sign x.m := by
  have hp : (0:ℚ) < 2^x.e := by positivity
  rcases lt_trichotomy x.m 0 with h | h | h
  · have : x.value < 0 := mul_neg_of_neg_of_pos (by exact_mod_cast h) hp
    rw [sign_neg h, sign_neg this]
  · simp [Num.value, h]
  · have : 0 < x.value := mul_pos (by exact_mod_cast h) hp
    rw [sign_pos h, sign_pos this]

theorem signum_spec {a : dyadic.Dyadic} (ha : Good H a) :
    dyadic.Dyadic.signum a ⦃ s => s.val = (H.val a.mant).sign ⦄ := by
  unfold dyadic.Dyadic.signum
  obtain ⟨s, hs, hv⟩ := H.signum ha.fine
  rw [show rezanova_bigint.repr.BigInt.signum a.mant = ok s from hs, WP.spec_ok]; exact hv

/-- **`signum`** is −1, 0 or 1, as the value is negative, zero or positive. -/
theorem signum_value {a : dyadic.Dyadic} (ha : Good H a) :
    dyadic.Dyadic.signum a ⦃ s => s.val = (SignType.sign (value H a) : ℤ) ⦄ := by
  apply WP.spec_mono (signum_spec H ha)
  intro s hs
  rw [hs, show SignType.sign (value H a) = SignType.sign (H.val a.mant) from sign_value (num H a), Int.sign_eq_sign]

/-- `mantissa` and `exponent` give the two parts, and m·2^e is the value. -/
theorem parts_spec (a : dyadic.Dyadic) :
    dyadic.Dyadic.mantissa a = ok a.mant ∧ dyadic.Dyadic.exponent a = ok a.exp ∧
      value H a = (H.val a.mant : ℚ) * 2^a.exp.val := ⟨rfl, rfl, rfl⟩

theorem top_spec {a : dyadic.Dyadic} (ha : Good H a) :
    dyadic.Dyadic.top a ⦃ t => t.val = a.exp.val + bits (H.val a.mant) ⦄ := by
  unfold dyadic.Dyadic.top
  have hl := ha.bits_le; have he := ha.exp_lt
  step with (bit_len_spec H ha.fine) as ⟨n, hn, _⟩
  have hc := cast_up (k := n) (by omega)
  step as ⟨i, hi⟩
  rw [← hi] at hc
  step as ⟨t, ht⟩
  omega

/-- 2^(e + bits m − 1) ≤ |m·2^e| < 2^(e + bits m). -/
theorem value_between {x : Num} (h : x.m ≠ 0) :
    (2:ℚ)^(x.e + bits x.m - 1) ≤ |x.value| ∧ |x.value| < (2:ℚ)^(x.e + bits x.m) := by
  have two : (2:ℚ) ≠ 0 := by norm_num
  have hp : (0:ℚ) < 2^x.e := by positivity
  have hb := bits_pos h
  have ha : |x.value| = (x.m.natAbs : ℚ) * 2^x.e := by
    rw [Num.value, abs_mul, abs_of_pos hp, Nat.cast_natAbs, Int.cast_abs]
  have h1 : ((2^(bits x.m - 1) : ℕ) : ℚ) ≤ x.m.natAbs := by exact_mod_cast two_pow_le h
  have h2 : (x.m.natAbs : ℚ) < ((2^(bits x.m) : ℕ) : ℚ) := by exact_mod_cast lt_two_pow_bits x.m
  rw [ha]
  constructor
  · rw [show x.e + bits x.m - 1 = ((bits x.m - 1 : ℕ) : ℤ) + x.e by omega, zpow_add₀ two, zpow_natCast]
    push_cast at h1
    exact mul_le_mul_of_nonneg_right h1 hp.le
  · rw [add_comm, zpow_add₀ two, zpow_natCast]
    push_cast at h2
    exact mul_lt_mul_of_pos_right h2 hp

/-- **`floor_log2_abs`** is `None` for zero, and otherwise the k with 2^k ≤ |a| < 2^(k+1). -/
theorem floor_log2_abs_spec {a : dyadic.Dyadic} (ha : Good H a) :
    dyadic.Dyadic.floor_log2_abs a ⦃ r => match r with
      | none => value H a = 0
      | some k => value H a ≠ 0 ∧ (2:ℚ)^k.val ≤ |value H a| ∧ |value H a| < (2:ℚ)^(k.val + 1) ⦄ := by
  unfold dyadic.Dyadic.floor_log2_abs
  rw [is_zero_exact H ha, bind_ok]
  split
  · next h => simpa using h
  · next h =>
    have h : value H a ≠ 0 := by simpa using h
    have h0 : (num H a).m ≠ 0 := fun h' => h ((value_zero_iff _).mpr h')
    have hl := ha.bits_le; have he := ha.exp_lt
    step with (top_spec H ha) as ⟨t, ht⟩
    step as ⟨k, hk⟩
    have hb := value_between h0
    have e : (num H a).e + bits (num H a).m = t.val := ht.symm
    rw [e] at hb
    refine ⟨h, by rw [hk]; exact hb.1, by rw [hk, sub_add_cancel]; exact hb.2⟩

/-- **`==`** is equality of the numbers, because each number has one form. -/
theorem eq_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    dyadic.Dyadic.Insts.CoreCmpPartialEqDyadic.eq a b = ok (decide (value H a = value H b)) := by
  have key : value H a = value H b ↔ (a.exp = b.exp ∧ H.val a.mant = H.val b.mant) := by
    unfold value
    rw [one_form ha.2 hb.2]
    unfold num
    constructor
    · intro h
      injection h with h1 h2
      exact ⟨IScalar.eq_of_val_eq h2, h1⟩
    · rintro ⟨h1, h2⟩; rw [h1, h2]
  unfold dyadic.Dyadic.Insts.CoreCmpPartialEqDyadic.eq
  rw [show rezanova_bigint.repr.BigInt.Insts.CoreCmpPartialEqBigInt.eq a.mant b.mant = _ from H.eq ha.fine hb.fine]
  by_cases h : a.exp = b.exp
  · simp [h, key]
  · simp [h, key]

end Dyadics
