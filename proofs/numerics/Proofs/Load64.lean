-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s `Fixed` with 64-bit digits in `BigInt`: shifting down, and the way from a `BigInt` and back
(`crates/rezanova-bigint/src/fixed.rs`). -/
import Aeneas
import Mathlib.Tactic
import Generated.Integer64
import Proofs.BigInt64
import Proofs.Fixed64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Fixed64

set_option maxRecDepth 4096

namespace Load64

/-! ### Digits by their position -/

/-- Digit j; 0 above the top. -/
def dig (l : List U32) (j : ℕ) : ℕ := num (l.drop j) % 2^32

theorem dig_lt {l : List U32} {j : ℕ} (h : j < l.length) : dig l j = l[j].val := by
  unfold dig
  have := digit_lt l[j]; rw [w32] at this
  rw [List.drop_eq_getElem_cons h, num_cons, w32, Nat.add_mul_mod_self_left, Nat.mod_eq_of_lt this]

theorem dig_ge {l : List U32} {j : ℕ} (h : l.length ≤ j) : dig l j = 0 := by
  unfold dig; rw [List.drop_of_length_le h, num_nil, Nat.zero_mod]

theorem dig_eq (l : List U32) (j : ℕ) : dig l j = num l / 2^(32*j) % 2^32 := by unfold dig; rw [num_drop, w32]

theorem dig_same {l r : List U32} {i j : ℕ} (h : r.drop i = l.drop i) (hj : i ≤ j) : dig r j = dig l j := by
  unfold dig; rw [show j = i + (j - i) by omega, ← List.drop_drop, ← List.drop_drop, h]

/-- Two neighbouring digits are the lowest 64 bits from there. -/
theorem dig_two (l : List U32) (j : ℕ) : dig l (j+1) * 2^32 + dig l j = num l / 2^(32*j) % 2^64 := by
  rw [dig_eq, dig_eq, pow_next, ← Nat.div_div_eq_div_mul]
  generalize num l / 2^(32*j) = m
  omega

/-! ### Shifting down -/

theorem leading_zeros_u32 (d : U32) : (core.num.U32.leading_zeros d).val = 32 - bits (d.val : ℤ) := by
  have hlt := digit_lt d; rw [w32] at hlt
  unfold bits
  split
  · next h =>
    have h : d.val = 0 := by exact_mod_cast h
    have hb : d.bv = 0 := by apply BitVec.eq_of_toNat_eq; exact h
    show (BitVec.leadingZeros d.bv).toNat = _
    rw [hb]; rfl
  · next h =>
    have h : d.val ≠ 0 := by exact_mod_cast h
    have hb : d.bv ≠ 0 := by intro hb; apply h; simp [UScalar.val, hb]
    have hl : Nat.log2 d.val < 32 := (Nat.log2_lt h).mpr hlt
    have e : Nat.log 2 d.bv.toNat = Nat.log2 d.val := by rw [Nat.log2_eq_log_two]; rfl
    have w : (32 - Nat.log2 d.val - 1) % 2^32 = 32 - (Nat.log2 d.val + 1) := by omega
    show (BitVec.leadingZeros d.bv).toNat = _
    simp only [BitVec.leadingZeros, hb, ↓reduceIte, e]
    exact (BitVec.toNat_ofNat _ _).trans w

theorem low_zeros_total (x : U32) (h : x.val ≠ 0) : rezanova_bigint.fixed.low_zeros x ⦃ z => z.val < 32 ⦄ := by
  unfold rezanova_bigint.fixed.low_zeros
  have hdg := digit
  have hx := digit_lt x; rw [w32] at hx
  step as ⟨i, hi⟩
  simp only [lift, bind_ok]
  have hv : (x &&& core.num.U32.wrapping_sub 0#u32 x).val ≠ 0 := by
    obtain ⟨t, q, hq⟩ := odd_part h
    rw [UScalar.val_and, core.num.U32.wrapping_sub_val_eq, size32, show (0#u32 : U32).val = 0 from rfl, Nat.zero_add,
      Nat.mod_eq_of_lt (by omega), hq, lowest_bit (by rw [← hq]; exact hx)]
    positivity
  have hl := leading_zeros_u32 (x &&& core.num.U32.wrapping_sub 0#u32 x)
  have hp := bits_pos (z := ((x &&& core.num.U32.wrapping_sub 0#u32 x).val : ℤ)) (by exact_mod_cast hv)
  step as ⟨z, hz⟩
  omega

/-- `trailing_zeros` always answers. Our code does not use what it says. -/
theorem trailing_zeros_total {D : Usize} (x : Fix D) (hD : D.val ≤ 64) : rezanova_bigint.fixed.Fixed.trailing_zeros x ⦃ _ => True ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.trailing_zeros rezanova_bigint.fixed.Fixed.trailing_zeros_loop
  have hdg := digit
  apply loop.spec_decr_nat (measure := fun (it, _) => D.val - it.start.val) (inv := fun (it, _) => it.end = D ∧ it.start.val ≤ D.val)
  · rintro ⟨it, r⟩ ⟨h1, h2⟩
    unfold rezanova_bigint.fixed.Fixed.trailing_zeros_loop.body
    simp only at h1 h2 ⊢
    have hlr := len r
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < D.val := by rw [← h1]; omega
      simp only
      step as ⟨d, hd⟩
      split
      · next hne =>
        have hne : d.val ≠ 0 := fun h => (bne_iff_ne.mp hne) (UScalar.eq_of_val_eq (by rw [h]; rfl))
        have hc : (UScalar.cast .U32 it.start).val ≤ 64 := by
          rw [UScalar.cast_val_eq]; exact le_trans (Nat.mod_le _ _) (by omega)
        simp only [lift, bind_ok]
        generalize UScalar.cast .U32 it.start = c at hc ⊢
        step as ⟨a, ha⟩
        step with (low_zeros_total d hne) as ⟨z, hz⟩
        step as ⟨s, hs⟩
      · next hne =>
        rw [WP.spec_ok]
        exact ⟨⟨by rw [he]; exact h1, by omega⟩, by omega⟩
    · obtain ⟨rfl, hs⟩ := ho
      simp only [WP.spec_ok]
  · exact ⟨rfl, Nat.zero_le _⟩

/-- **`shr`:** the quotient by 2^bits, rounded down. -/
theorem shr_spec {D : Usize} (x : Fix D) (b : U32) (hD : D.val ≤ 64) : windows.shr x b ⦃ r => nat r.2 = nat x / 2^b.val ⦄ := by
  unfold windows.shr rezanova_bigint.fixed.Fixed.shr
  have hdg := digit; have hlx := len x
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  have hb := digit_lt b; rw [w32] at hb
  step with (trailing_zeros_total x hD) as ⟨o⟩
  have hlost : core.option.Option.is_some_and (rezanova_bigint.fixed.Fixed.shr.closure.Insts.CoreOpsFunctionFnOnceTupleU32Bool D) o b ⦃ _ => True ⦄ := by
    cases o <;> simp [core.option.Option.is_some_and, rezanova_bigint.fixed.Fixed.shr.closure.Insts.CoreOpsFunctionFnOnceTupleU32Bool.call_once]
  step with hlost as ⟨lost⟩
  step as ⟨w0, hw0⟩
  have hw0 : w0.val = b.val / 32 := by rw [hw0, hdg]
  simp only [lift, bind_ok]
  have hw := castU w0
  generalize UScalar.cast .Usize w0 = whole at hw ⊢
  step as ⟨part, hpart⟩
  have hpart : part.val = b.val % 32 := by rw [hpart, hdg]
  sorry

end Load64
