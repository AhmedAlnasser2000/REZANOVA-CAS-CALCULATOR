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

-- <digit size>
/-- A digit of a `BigInt`. -/
abbrev Limb := U64
local notation "BITS" => 64
local notation "ZERO" => 0#u64
local notation "LIMB" => UScalarTy.U64
-- </digit size>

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
  have hlt : d.val < 2^32 := d.hBounds
  have e : core.num.U32.leading_zeros d = ⟨BitVec.leadingZeros d.bv⟩ := rfl
  unfold bits
  split
  · next h =>
    have h : d.val = 0 := by exact_mod_cast h
    have hb : d.bv = 0 := by apply BitVec.eq_of_toNat_eq; exact h
    rw [e, hb]; rfl
  · next h =>
    have h : d.val ≠ 0 := by exact_mod_cast h
    have hb : d.bv ≠ 0 := by intro hb; apply h; simp [UScalar.val, hb]
    have hl : Nat.log2 d.val < 32 := (Nat.log2_lt h).mpr hlt
    have e' : Nat.log 2 d.bv.toNat = Nat.log2 d.val := by rw [Nat.log2_eq_log_two]; rfl
    have w : (32 - Nat.log2 d.val - 1) % 2^32 = 32 - (Nat.log2 d.val + 1) := by omega
    simp only [e, UScalar.val, BitVec.leadingZeros, hb, ↓reduceIte, e']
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
  all_goals omega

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
        exact ⟨by rw [he]; exact h1, by show it'.start.val ≤ D.val; omega, by show D.val - it'.start.val < D.val - it.start.val; omega⟩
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
  have hN := nat_lt x
  set N := nat x
  -- Digit by digit from below; what is read lies at or above what is written.
  have hloop : rezanova_bigint.fixed.Fixed.shr_loop { start := 0#usize, «end» := D } x whole part ⦃ r => nat r = N / 2^b.val ⦄ := by
    unfold rezanova_bigint.fixed.Fixed.shr_loop
    apply loop.spec_decr_nat (measure := fun (it, _) => D.val - it.start.val)
      (inv := fun (it, r) => it.end = D ∧ it.start.val ≤ D.val ∧ r.val.drop it.start.val = x.val.drop it.start.val ∧
        num (r.val.take it.start.val) = N / 2^b.val % 2^(32 * it.start.val))
    · rintro ⟨it, r⟩ ⟨h1, h2, h3, h4⟩
      unfold rezanova_bigint.fixed.Fixed.shr_loop.body
      simp only at h1 h2 h3 h4 ⊢
      have hlr := len r
      step as ⟨o, it', ho, he⟩
      split at ho
      · obtain ⟨rfl, hs⟩ := ho
        have hi : it.start.val < D.val := by rw [← h1]; omega
        simp only
        step as ⟨i1, hi1⟩
        -- The two digits that make up the new one.
        have hlow : (if whole < i1 then do
              let i2 ← it.start + whole
              let i3 ← Array.index_usize r i2
              let low1 ← lift (core.convert.num.FromU64U32.from i3)
              ok (r, low1)
            else ok (r, 0#u64) : Result (Fix D × U64)) ⦃ p => p.1 = r ∧ p.2.val = dig x.val (it.start.val + whole.val) ⦄ := by
          split
          · next h =>
            have h := (UScalar.lt_equiv _ _).mp h
            step as ⟨i2, hi2⟩
            step as ⟨d, hd⟩
            simp only [lift, bind_ok, WP.spec_ok]
            refine ⟨trivial, ?_⟩
            rw [from32, hd, ← dig_same h3 (by omega), dig_lt (by omega)]; simp only [hi2]
          · next h =>
            have h : ¬ whole.val < i1.val := fun h' => h ((UScalar.lt_equiv _ _).mpr h')
            rw [WP.spec_ok]; exact ⟨rfl, by rw [dig_ge (by omega)]; rfl⟩
        step with hlow as ⟨r1, low, hr1, hlowv⟩
        subst hr1
        step as ⟨i2, hi2⟩
        have hhigh : (if whole < i2 then do
              let i3 ← it.start + whole
              let i4 ← i3 + 1#usize
              let i5 ← Array.index_usize r1 i4
              let high1 ← lift (core.convert.num.FromU64U32.from i5)
              ok (r1, high1)
            else ok (r1, 0#u64) : Result (Fix D × U64)) ⦃ p => p.1 = r1 ∧ p.2.val = dig x.val (it.start.val + whole.val + 1) ⦄ := by
          split
          · next h =>
            have h := (UScalar.lt_equiv _ _).mp h
            step as ⟨i3, hi3⟩
            step as ⟨i4, hi4⟩
            step as ⟨d, hd⟩
            simp only [lift, bind_ok, WP.spec_ok]
            refine ⟨trivial, ?_⟩
            rw [from32, hd, ← dig_same h3 (by omega), dig_lt (by omega)]; simp only [hi4, hi3]
          · next h =>
            have h : ¬ whole.val < i2.val := fun h' => h ((UScalar.lt_equiv _ _).mpr h')
            rw [WP.spec_ok]; exact ⟨rfl, by rw [dig_ge (by omega)]; rfl⟩
        step with hhigh as ⟨r2, high, hr2, hhighv⟩
        subst hr2
        have hl32 : low.val < 2^32 := by rw [hlowv]; exact Nat.mod_lt _ (by positivity)
        have hh32 : high.val < 2^32 := by rw [hhighv]; exact Nat.mod_lt _ (by positivity)
        step with (shl_u64 (x := high) (k := rezanova_bigint.fixed.DIGIT) (by omega) (by rw [hdg]; omega)) as ⟨a, ha⟩
        rw [hdg] at ha
        simp only [lift, bind_ok]
        have hv : (a ||| low).val = N / 2^(32 * (it.start.val + whole.val)) % 2^64 := by
          rw [UScalar.val_or, ha, or_low hl32, hhighv, hlowv]; exact dig_two _ _
        generalize a ||| low = v at hv ⊢
        step as ⟨q, hq, _⟩
        step as ⟨r', hr'⟩
        have hrv : r'.val = r2.val.set it.start.val (UScalar.cast .U32 q) := by rw [hr']; simp
        have hnew : (UScalar.cast .U32 q).val = N / 2^b.val / 2^(32 * it.start.val) % 2^32 := by
          have hpp : 2^64 = 2^part.val * (2^32 * 2^(32 - part.val)) := by rw [← pow_add, ← pow_add]; congr 1; omega
          have hbb : 2^b.val * 2^(32 * it.start.val) = 2^(32 * (it.start.val + whole.val)) * 2^part.val := by
            rw [← pow_add, ← pow_add]; congr 1; omega
          rw [to32, hq, Nat.shiftRight_eq_div_pow, hv, hpp, Nat.mod_mul_right_div_self, Nat.mod_mul_right_mod, Nat.div_div_eq_div_mul,
            Nat.div_div_eq_div_mul, hbb]
        refine ⟨by rw [he]; exact h1, by omega, ?_, ?_, by omega⟩
        · rw [hrv, hs, drop_step]; exact drop_next h3
        · rw [hrv, hs, take_step (by omega), h4, hnew, pow_next, Nat.mod_mul]
      · obtain ⟨rfl, hs⟩ := ho
        have e : it.start.val = D.val := by rw [← h1] at h2 ⊢; omega
        simp only [WP.spec_ok]
        rw [e, List.take_of_length_le (by omega)] at h4
        show num r.val = _
        rw [h4]; exact Nat.mod_eq_of_lt (lt_of_le_of_lt (Nat.div_le_self _ _) hN)
    · exact ⟨rfl, Nat.zero_le _, rfl, by simp [Nat.mod_one]⟩
  step with hloop as ⟨r, hr⟩
  exact hr

/-! ### From a `BigInt` -/

theorem limb_size : UScalarTy.numBits LIMB = BITS := rfl

/-- Writing over a digit that is 0. -/
theorem num_fill {l : List U32} {i : ℕ} (d : U32) (h : i < l.length) (h0 : l[i].val = 0) :
    num (l.set i d) = num l + 2^(32*i) * d.val := by
  have := num_set l d h
  rw [h0, Nat.mul_zero, Nat.add_zero, w32] at this; exact this

/-- `BITS / 32` digits of `Fixed` make up one digit of a `BigInt`. -/
theorem from_limbs_spec {D : Usize} (limbs : Slice Limb) (hD : Size D) (hl : BITS / 32 * limbs.val.length ≤ D.val) :
    rezanova_bigint.fixed.Fixed.from_limbs D limbs ⦃ r => nat r = num limbs.val ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.from_limbs
  have hz : rezanova_bigint.fixed.Fixed.ZERO D ⦃ x => nat x = 0 ∧ ∀ d ∈ x.val, d.val = 0 ⦄ := zero_spec hD
  step with hz as ⟨out, z1, z2⟩
  have hdg := digit; have hlb := Nat64.limb_bits
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  obtain ⟨hD1, hD2, hD3⟩ := hD
  have hln : (Slice.len limbs).val = limbs.val.length := by simp
  generalize Slice.len limbs = n at hln ⊢
  unfold rezanova_bigint.fixed.Fixed.from_limbs_loop
  apply loop.spec_decr_nat (measure := fun (it, _) => n.val - it.start.val)
    (inv := fun (it, r) => it.end = n ∧ it.start.val ≤ n.val ∧ nat r = num (limbs.val.take it.start.val) ∧
      ∀ j, (h : j < r.val.length) → BITS / 32 * it.start.val ≤ j → r.val[j].val = 0)
  · rintro ⟨it, r⟩ ⟨h1, h2, h3, h4⟩
    unfold rezanova_bigint.fixed.Fixed.from_limbs_loop.body
    simp only at h1 h2 h3 h4 ⊢
    have hlr := len r
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < n.val := by rw [← h1]; omega
      simp only
      step as ⟨d, hd⟩
      step with (Nat64.to_u64_spec d) as ⟨w, hw⟩
      have hnext : num (limbs.val.take (it.start.val + 1)) = num (limbs.val.take it.start.val) + 2^(BITS * it.start.val) * d.val := by
        rw [num_take_succ, dite_eq_left (by omega), limb_size, hd]
      split
      · next h =>
        have h := congrArg UScalar.val h
        rw [hlb, hdg] at h
        -- One digit for one: only in the build with 32-bit digits.
        first
        | exfalso; omega
        | simp only [lift, bind_ok]
          step as ⟨r', hr'⟩
          have hrv : r'.val = r.val.set it.start.val (UScalar.cast .U32 w) := by rw [hr']; simp
          have hdl := digit_lt d; rw [limb_size] at hdl
          refine ⟨by rw [he]; exact h1, by omega, ?_, ?_, by omega⟩
          · show num r'.val = _
            rw [hrv, num_fill _ (by omega) (h4 _ (by omega) (by omega)), hs, hnext, to32, hw, Nat.mod_eq_of_lt hdl]
            exact congrArg (· + _) h3
          · intro j hj hj'
            simp only [hrv] at hj ⊢
            rw [List.getElem_set_ne (by omega)]
            exact h4 j (by simpa using hj) (by omega)
      · next h =>
        -- Two digits for one: only in the build with 64-bit digits.
        first
        | exfalso; apply h; apply UScalar.eq_of_val_eq; rw [hlb, hdg]; done
        | step as ⟨i2, hi2⟩
          simp only [lift, bind_ok]
          step as ⟨a, ha⟩
          step as ⟨q, hq, _⟩
          rw [hdg, Nat.shiftRight_eq_div_pow] at hq
          step as ⟨i5, hi5⟩
          step as ⟨r', hr'⟩
          have hav : a.val = r.val.set i2.val (UScalar.cast .U32 w) := by rw [ha]; simp
          have hrv : r'.val = a.val.set i5.val (UScalar.cast .U32 q) := by rw [hr']; simp
          have hla := len a
          have hdl := digit_lt d; rw [limb_size] at hdl
          have ha5 : (a.val[i5.val]'(by omega)).val = 0 := by
            simp only [hav]
            rw [List.getElem_set_ne (by omega)]
            exact h4 _ (by omega) (by omega)
          refine ⟨by rw [he]; exact h1, by omega, ?_, ?_, by omega⟩
          · show num r'.val = _
            rw [hrv, num_fill _ (by omega) ha5, hav, num_fill _ (by omega) (h4 _ (by omega) (by omega)), hs, hnext, to32, to32, hq, hw, hi5, hi2, pow_next]
            have e : (2:ℕ)^(32 * (2 * it.start.val)) = 2^(BITS * it.start.val) := by congr 1; omega
            have h3 : num r.val = _ := h3
            rw [e, h3, Nat.add_assoc, Nat.mul_assoc, ← Nat.mul_add]
            congr 2
            rw [Nat.mod_eq_of_lt (a := d.val / 2^32) (by omega)]; omega
          · intro j hj hj'
            simp only [hrv, hav] at hj ⊢
            rw [List.getElem_set_ne (by omega), List.getElem_set_ne (by omega)]
            exact h4 j (by simpa using hj) (by omega)
    · obtain ⟨rfl, hs⟩ := ho
      have e : it.start.val = n.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [h3, e, List.take_of_length_le (by omega)]
  · exact ⟨rfl, Nat.zero_le _, by simpa using z1, fun j h _ => z2 _ (List.getElem_mem h)⟩

theorem bits_spec {D : Usize} (hD : Size D) : rezanova_bigint.fixed.Fixed.BITS D ⦃ b => b.val = 32 * D.val ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.BITS
  obtain ⟨h1, h2, h3⟩ := hD
  step with (words_spec h1 h2) as ⟨w, hw⟩
  have hc := to32 w
  simp only [lift, bind_ok]
  step as ⟨b, hb⟩
  omega

/-- **`from_abs`:** the size of a number, whatever its sign, if it fits. -/
theorem from_abs_spec {D : Usize} (hD : Size D) {x : BigInt64.Big} (h : BigInt64.Fine x) :
    windows.from_abs D x ⦃ r => match r with
      | none => 32 * D.val < bits (BigInt64.val x)
      | some y => nat y = (BigInt64.val x).natAbs ⦄ := by
  unfold windows.from_abs rezanova_bigint.fixed.Fixed.from_abs
  obtain ⟨n, hn, hnv⟩ := BigInt64.bit_len_fact h
  rw [show rezanova_bigint.repr.BigInt.bit_len x = ok n from hn, bind_ok]
  step with (bits_spec hD) as ⟨b, hb⟩
  have hf := core.convert.num.FromU64U32.from_val_eq b
  simp only [lift, bind_ok]
  split
  · next g =>
    have g := (UScalar.lt_equiv _ _).mp g
    rw [WP.spec_ok]; show 32 * D.val < _; omega
  · next g =>
    have g : ¬ (core.convert.num.FromU64U32.from b).val < n.val := fun g' => g ((UScalar.lt_equiv _ _).mpr g')
    obtain ⟨m, s, hp, hs, hsv, hsc, hsl⟩ := BigInt64.parts_spec h
    rw [hp, bind_ok]
    change ((do let s ← rezanova_bigint.repr.Mag.slice m; let f ← rezanova_bigint.fixed.Fixed.from_limbs D s; ok (some f)) : Result (Option (Fix D))) ⦃ _ ⦄
    rw [hs, bind_ok]
    have hlen : BITS / 32 * s.val.length ≤ D.val := by
      rcases empty_or_top s.val with h0 | ⟨l, d, h0⟩
      · rw [h0]; simp
      · have hd := clean_concat.mp (h0 ▸ hsc)
        have h1 := bits_concat l hd
        rw [← h0, hsv, bits_natAbs, limb_size] at h1
        have h2 := bits_pos (z := (d.val : ℤ)) (by exact_mod_cast hd)
        have h3 := hD.2.1
        rw [h0, List.length_append, List.length_singleton]
        omega
    step with (from_limbs_spec s hD hlen) as ⟨f, hf⟩
    rw [hf, hsv]

/-! ### Back to a `BigInt` -/

/-- The number that 32·D bits stand for in two's complement. -/
def signed (D n : ℕ) : ℤ := if 2 * n < 2^(32 * D) then n else n - 2^(32 * D)

theorem is_negative_spec {D : Usize} (x : Fix D) (hD : Size D) :
    rezanova_bigint.fixed.Fixed.is_negative x ⦃ b => b = true ↔ ¬ 2 * nat x < 2^(32 * D.val) ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.is_negative
  have hdg := digit; have hlx := len x
  obtain ⟨h1, -, -⟩ := hD
  step as ⟨i, hi⟩
  step as ⟨d, hd⟩
  step as ⟨k, hk⟩
  step as ⟨t, ht, _⟩
  have ht : t.val = d.val / 2^31 := by rw [ht, Nat.shiftRight_eq_div_pow, hk, hdg]
  -- x = (what is below) + 2^(32·(D − 1))·d.
  have e : nat x = num (x.val.take i.val) + 2^(32 * i.val) * d.val := by
    have h := take_next (l := x.val) (i := i.val) (by omega)
    rw [List.take_of_length_le (by omega)] at h
    rw [hd]; exact h
  have hlow := num_lt (x.val.take i.val)
  rw [w32, List.length_take, Nat.min_eq_left (by omega)] at hlow
  have hdl := digit_lt d; rw [w32] at hdl
  have hp : 2^(32 * D.val) = 2 * (2^(32 * i.val) * 2^31) := by rw [← pow_add, ← pow_succ']; congr 1; omega
  have key : (¬ 2 * nat x < 2^(32 * D.val)) ↔ 2^31 ≤ d.val := by
    rw [e, hp]
    constructor
    · intro h
      by_contra hc
      have : 2^(32 * i.val) * (d.val + 1) ≤ 2^(32 * i.val) * 2^31 := Nat.mul_le_mul_left _ (by omega)
      rw [Nat.mul_add, Nat.mul_one] at this
      omega
    · intro h hc
      have : 2^(32 * i.val) * 2^31 ≤ 2^(32 * i.val) * d.val := Nat.mul_le_mul_left _ h
      omega
  rw [key, bne_iff_ne, ne_eq]
  constructor
  · intro h; by_contra hc; exact h (UScalar.eq_of_val_eq (by rw [ht, Nat.div_eq_of_lt (by omega)]; rfl))
  · intro h hc
    have : t.val = 0 := by rw [hc]; rfl
    rw [ht] at this
    have := (Nat.div_eq_zero_iff.mp this); omega

theorem take_sign_spec {D : Usize} (x : Fix D) (hD : Size D) :
    rezanova_bigint.fixed.Fixed.take_sign x ⦃ r => (if r.1 = true then -(nat r.2 : ℤ) else nat r.2) = signed D.val (nat x) ∧ 2 * nat r.2 ≤ 2^(32 * D.val) ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.take_sign
  have hx := nat_lt x
  step with (is_negative_spec x hD) as ⟨b, hb⟩
  split
  · next h =>
    step with (negate_spec x) as ⟨r, hr⟩
    have hn := hb.mp h
    have hp : 0 < 2^(32 * D.val) := by positivity
    rw [Nat.mod_eq_of_lt (by omega)] at hr
    have h : b = true := h
    rw [h]
    refine ⟨?_, by show 2 * nat r ≤ _; omega⟩
    unfold signed
    rw [ite_eq_right hn, ite_eq_left rfl]
    show -((nat r : ℕ) : ℤ) = _
    rw [hr, Nat.cast_sub hx.le]; push_cast; ring
  · next h =>
    have hn := not_not.mp (mt hb.mpr h)
    rw [WP.spec_ok]
    refine ⟨?_, hn.le⟩
    unfold signed
    rw [ite_eq_right h, ite_eq_left hn]

theorem num_push (l : List Limb) (d : Limb) : num (l ++ [d]) = num l + 2^(BITS * l.length) * d.val := by
  rw [num_append, limb_size, show num [d] = d.val by simp]

/-- `big`: the digits as a `BigInt`, with a sign. -/
theorem big_spec {D : Usize} (x : Fix D) (negative : Bool) (hD : Size D) :
    rezanova_bigint.fixed.Fixed.big x negative ⦃ r => BigInt64.Fine r ∧ BigInt64.val r = if negative then -(nat x : ℤ) else nat x ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.big
  have hdg := digit; have hlb := Nat64.limb_bits; have hlx := len x; have hN := nat_lt x
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  obtain ⟨hD1, hD2, hD3⟩ := hD
  -- What the loops write.
  have last : ∀ mag : alloc.vec.Vec Limb, num mag.val = nat x →
      rezanova_bigint.repr.BigInt.from_parts negative mag ⦃ r => BigInt64.Fine r ∧ BigInt64.val r = if negative then -(nat x : ℤ) else nat x ⦄ := by
    intro mag h
    have hb : bits (num mag.val : ℤ) < 2^50 := by
      have : bits (num mag.val : ℤ) ≤ 32 * D.val := by rw [bits_le, Int.natAbs_natCast, h]; exact hN
      omega
    have := BigInt64.from_parts_spec negative mag (n := D.val) (by rw [h]; exact lt_of_lt_of_le hN (Nat.pow_le_pow_right (by norm_num) (by omega))) (by omega) hb
    rwa [h] at this
  have hempty : (alloc.vec.Vec.with_capacity Limb D).val = [] := by simp [alloc.vec.Vec.with_capacity]
  dsimp only
  split
  · next h =>
    have h := congrArg UScalar.val h
    rw [hlb, hdg] at h
    first
    | exfalso; omega
    | have hloop : rezanova_bigint.fixed.Fixed.big_loop0 { start := 0#usize, «end» := D } x (alloc.vec.Vec.with_capacity Limb D) ⦃ mag => num mag.val = nat x ⦄ := by
        unfold rezanova_bigint.fixed.Fixed.big_loop0
        apply loop.spec_decr_nat (measure := fun (it, _, _) => D.val - it.start.val)
          (inv := fun (it, r, mag) => it.end = D ∧ it.start.val ≤ D.val ∧ r = x ∧ mag.val.length = it.start.val ∧ num mag.val = num (x.val.take it.start.val))
        · rintro ⟨it, r, mag⟩ ⟨h1, h2, h3, h4, h5⟩
          unfold rezanova_bigint.fixed.Fixed.big_loop0.body
          simp only at h1 h2 h3 h4 h5 ⊢
          subst h3
          step as ⟨o, it', ho, he⟩
          split at ho
          · obtain ⟨rfl, hs⟩ := ho
            have hi : it.start.val < D.val := by rw [← h1]; omega
            simp only
            step as ⟨d, hd⟩
            have hdl := digit_lt d; rw [w32] at hdl
            have hf := from32 d
            simp only [lift, bind_ok]
            step with (Nat64.low_digit_spec _) as ⟨l, hl⟩
            step as ⟨mag', hm⟩
            refine ⟨by rw [he]; exact h1, by omega, by rw [hm]; simp; omega, ?_, by omega⟩
            rw [hm, num_push, hs, take_next (by omega), h4, h5, hl, hf, Nat.mod_eq_of_lt hdl, hd]
          · obtain ⟨rfl, hs⟩ := ho
            have e : it.start.val = D.val := by rw [← h1] at h2 ⊢; omega
            simp only [WP.spec_ok]
            rw [h5, e, List.take_of_length_le (by omega)]; rfl
        · exact ⟨rfl, Nat.zero_le _, rfl, by rw [hempty]; rfl, by rw [hempty]; simp⟩
      step with hloop as ⟨mag, hmag⟩
      exact last mag hmag
  · next h =>
    first
    | exfalso; apply h; apply UScalar.eq_of_val_eq; rw [hlb, hdg]; done
    | step as ⟨half, hhalf⟩
      have hloop : rezanova_bigint.fixed.Fixed.big_loop1 { start := 0#usize, «end» := half } x (alloc.vec.Vec.with_capacity Limb D) ⦃ mag => num mag.val = nat x ⦄ := by
        unfold rezanova_bigint.fixed.Fixed.big_loop1
        apply loop.spec_decr_nat (measure := fun (it, _, _) => half.val - it.start.val)
          (inv := fun (it, r, mag) => it.end = half ∧ it.start.val ≤ half.val ∧ r = x ∧ mag.val.length = it.start.val ∧
            num mag.val = num (x.val.take (2 * it.start.val)))
        · rintro ⟨it, r, mag⟩ ⟨h1, h2, h3, h4, h5⟩
          unfold rezanova_bigint.fixed.Fixed.big_loop1.body
          simp only at h1 h2 h3 h4 h5 ⊢
          subst h3
          step as ⟨o, it', ho, he⟩
          split at ho
          · obtain ⟨rfl, hs⟩ := ho
            have hi : it.start.val < half.val := by rw [← h1]; omega
            simp only
            step as ⟨i1, hi1⟩
            step as ⟨a, ha⟩
            simp only [lift, bind_ok]
            step as ⟨i4, hi4⟩
            step as ⟨b, hb⟩
            have hal := digit_lt a; rw [w32] at hal
            have hbl := digit_lt b; rw [w32] at hbl
            have hfa := from32 a; have hfb := from32 b
            step with (shl_u64 (x := core.convert.num.FromU64U32.from b) (k := rezanova_bigint.fixed.DIGIT) (by omega) (by rw [hdg]; omega)) as ⟨c, hc⟩
            rw [hdg, hfb] at hc
            have hv : (core.convert.num.FromU64U32.from a ||| c).val = b.val * 2^32 + a.val := by
              rw [UScalar.val_or, hc, hfa, Nat.or_comm, or_low hal]
            generalize core.convert.num.FromU64U32.from a ||| c = v at hv ⊢
            step with (Nat64.low_digit_spec v) as ⟨l, hl⟩
            step as ⟨mag', hm⟩
            refine ⟨by rw [he]; exact h1, by omega, by rw [hm]; simp; omega, ?_, by omega⟩
            have e : (2:ℕ)^(BITS * it.start.val) = 2^(32 * (2 * it.start.val)) := by congr 1; omega
            have ga : r.val[2 * it.start.val]'(by omega) = a := by rw [ha]; simp only [hi1]
            have gb : r.val[2 * it.start.val + 1]'(by omega) = b := by rw [hb]; simp only [hi4, hi1]
            rw [hm, num_push, hs, show 2 * (it.start.val + 1) = 2 * it.start.val + 1 + 1 by ring, take_next (by omega), take_next (by omega), h4, h5, hl, hv,
              Nat.mod_eq_of_lt (by omega), ga, gb, e, pow_next]
            ring
          · obtain ⟨rfl, hs⟩ := ho
            have e : it.start.val = half.val := by rw [← h1] at h2 ⊢; omega
            simp only [WP.spec_ok]
            rw [h5, e, List.take_of_length_le (by omega)]; rfl
        · exact ⟨rfl, Nat.zero_le _, rfl, by rw [hempty]; rfl, by rw [hempty]; simp⟩
      step with hloop as ⟨mag, hmag⟩
      exact last mag hmag

/-- **`to_bigint_signed`:** the number that the digits stand for in two's complement. -/
theorem to_bigint_signed_spec {D : Usize} (x : Fix D) (hD : Size D) :
    windows.to_bigint_signed x ⦃ r => BigInt64.Fine r ∧ BigInt64.val r = signed D.val (nat x) ⦄ := by
  unfold windows.to_bigint_signed rezanova_bigint.fixed.Fixed.to_bigint_signed
  step with (take_sign_spec x hD) as ⟨b, y, h1, h2⟩
  step with (big_spec y b hD) as ⟨r, h3, h4⟩
  exact ⟨h3, by rw [h4]; exact h1⟩

end Load64
