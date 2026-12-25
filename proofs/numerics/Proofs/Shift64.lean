-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s shifts of digits (`nat/shift.rs`) and the sum its rounding shift needs (`nat/add.rs`), with 64-bit
digits (step B1 of the roadmap). -/
import Aeneas
import Mathlib.Tactic
import Proofs.Nat64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits

set_option maxRecDepth 4096

namespace Nat64
-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
local notation "ONE" => 1#u64
-- </digit size>

/-! ### `shl` -/

/-- One digit shifted by s bits: the part that stays, and the part that goes to the next digit. -/
private theorem split_shift {d s : ℕ} (hd : d < 2^BITS) (hs : s < BITS) :
    d * 2^s = (d * 2^s) % 2^BITS + 2^BITS * (d / 2^(BITS - s)) ∧ d / 2^(BITS - s) < 2^s := by
  have hp : (2:ℕ)^BITS = 2^(BITS - s) * 2^s := by rw [← pow_add]; congr 1; omega
  constructor
  · have : d * 2^s / 2^BITS = d / 2^(BITS - s) := by
      rw [hp]; exact Nat.mul_div_mul_right _ _ (by positivity)
    rw [← this]; exact (Nat.mod_add_div _ _).symm
  · rw [Nat.div_lt_iff_lt_mul (by positivity), Nat.mul_comm, ← hp]; exact hd

theorem shl_loop_spec (a : Slice Digit) (digits : Usize) (s : U32) (out : alloc.vec.Vec Digit)
    (hs : 0 < s.val ∧ s.val < BITS) (hm : a.length + 1 ≤ Usize.max) (hout : out.length = digits.val + a.length + 1)
    (hz : num (out.val.take digits.val) = 0) (hd : digits.val + a.length + 1 ≤ Usize.max) :
    rezanova_bigint.nat.shift.shl_loop ⟨⟨a, 0⟩, 0#usize⟩ digits s out ZERO ⦃ r =>
      r.1.length = out.length ∧
      num (r.1.val.take (digits.val + a.length)) + 2^(BITS * (digits.val + a.length)) * r.2.val =
        2^(BITS * digits.val) * (num a.val * 2^s.val) ⦄ := by
  obtain ⟨hs0, hs1⟩ := hs
  have hla : a.val.length = a.length := rfl
  unfold rezanova_bigint.nat.shift.shl_loop
  apply loop.spec_decr_nat
    (measure := fun x : core.iter.adapters.enumerate.Enumerate (core.slice.iter.Iter Digit) × alloc.vec.Vec Digit × Digit =>
      a.length - x.1.count.val)
    (inv := fun x => x.1.iter.slice = a ∧ x.1.iter.i = x.1.count.val ∧ x.1.count.val ≤ a.length ∧
      x.2.1.length = out.length ∧ x.2.2.val < 2^s.val ∧
      num (x.2.1.val.take (digits.val + x.1.count.val)) + 2^(BITS * (digits.val + x.1.count.val)) * x.2.2.val =
        2^(BITS * digits.val) * (num (a.val.take x.1.count.val) * 2^s.val))
  · rintro ⟨it, o, c⟩ ⟨h1, h2, h3, h4, h5, h6⟩
    simp only at h1 h2 h3 h4 h5 h6
    unfold rezanova_bigint.nat.shift.shl_loop.body
    step with (enumerate_next it h1 h2 h3 hm) as ⟨x, it', g1, g2, g3, g4⟩
    rcases g4 with ⟨hc, rfl, g4⟩ | ⟨hc, rfl⟩
    · generalize hdg : a.val[it.count.val] = d
      have hdl : d.val < 2^BITS := d.hBounds
      obtain ⟨e1, e2⟩ := split_shift hdl hs1
      have hlb := limb_bits
      have hol : o.val.length = out.length := h4
      step as ⟨i1, hi1, _⟩
      have hi1 : i1.val = (d.val * 2^s.val) % 2^BITS := by rw [hi1, Nat.shiftLeft_eq, digit_top]
      step as ⟨i2, hi2⟩
      step as ⟨y, back, hy, hback⟩
      step as ⟨v, hv, _⟩
      step as ⟨i4, hi4⟩
      step as ⟨c1, hc1, _⟩
      have hc1 : c1.val = d.val / 2^(BITS - s.val) := by rw [hc1, hi4, hlb, Nat.shiftRight_eq_div_pow]
      have hv : v.val = i1.val + c.val := by
        have hp : (2:ℕ)^BITS = 2^(BITS - s.val) * 2^s.val := by rw [← pow_add]; congr 1; omega
        have : i1.val = (d.val % 2^(BITS - s.val)) * 2^s.val := by rw [hi1, hp, Nat.mul_mod_mul_right]
        rw [hv, UScalar.val_or, this, or_low h5]
      have htake : ((back v).val.take (digits.val + it'.count.val)) = o.val.take (digits.val + it.count.val) ++ [v] := by
        rw [hback, alloc.vec.Vec.set_val_eq, hi2, g4, ← Nat.add_assoc]
        exact take_set _ _ _ (by omega)
      refine ⟨g1, g2, g3, ?_, by rw [hc1]; exact e2, ?_, by omega⟩
      · rw [hback]; simp [h4]
      · have hlen : (o.val.take (digits.val + it.count.val)).length = digits.val + it.count.val := by
          rw [List.length_take]; omega
        have hlen' : (a.val.take it.count.val).length = it.count.val := by rw [List.length_take]; omega
        have hpow : (2:ℕ)^(BITS * (digits.val + it'.count.val)) = 2^(BITS * (digits.val + it.count.val)) * 2^BITS := by
          rw [← pow_add]; congr 1; omega
        have hpow' : (2:ℕ)^(BITS * (digits.val + it.count.val)) = 2^(BITS * digits.val) * 2^(BITS * it.count.val) := by
          rw [← pow_add]; congr 1; omega
        rw [htake, num_append, hlen, num_cons, num_nil, hv, hc1, g4, ← List.take_append_getElem hc, num_append, hlen',
          num_cons, num_nil, hdg, ← g4, hpow, width]
        simp only [Nat.mul_zero, Nat.add_zero]
        calc _ = (num (o.val.take (digits.val + it.count.val)) + 2^(BITS * (digits.val + it.count.val)) * c.val) +
              2^(BITS * (digits.val + it.count.val)) * (i1.val + 2^BITS * (d.val / 2^(BITS - s.val))) := by ring
          _ = 2^(BITS * digits.val) * (num (a.val.take it.count.val) * 2^s.val) +
              2^(BITS * (digits.val + it.count.val)) * (d.val * 2^s.val) := by rw [h6, hi1, ← e1]
          _ = _ := by rw [hpow']; ring
    · rw [WP.spec_ok]
      refine ⟨h4, ?_⟩
      rw [hc, List.take_of_length_le (le_of_eq hla)] at h6
      exact h6
  · exact ⟨rfl, rfl, by simp, rfl, by simp, by simp [hz]⟩

theorem shl_spec (a : Slice Digit) (bits : U64) (ha : a.val ≠ [])
    (hl : bits.val / BITS + a.length + 1 < 2^31) :
    rezanova_bigint.nat.shift.shl a bits ⦃ r => num r.val = num a.val * 2^bits.val ∧ Clean r.val ∧
      r.length ≤ bits.val / BITS + a.length + 1 ⦄ := by
  unfold rezanova_bigint.nat.shift.shl
  have hne : a.length ≠ 0 := fun h => ha (List.length_eq_zero_iff.mp h)
  step as ⟨b, hb⟩
  have hb : b = false := by rw [← Bool.not_eq_true, hb]; exact hne
  simp only [hb, Bool.false_eq_true, ↓reduceIte]
  have hw : (core.convert.num.FromU64U32.from rezanova_bigint.limb.LIMB_BITS).val = BITS := by
    rw [core.convert.num.FromU64U32.from_val_eq]; exact limb_bits
  simp only [lift, bind_ok]
  step as ⟨q, hq⟩
  have hq : q.val = bits.val / BITS := by rw [hq, hw]
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  have hcq := cast_small (x := q) (by omega)
  have hca := cast_len a.len
  have hcm := cast_len core.num.Usize.MAX
  have hmv : core.num.Usize.MAX.val = Usize.max := by scalar_tac
  have hal : a.len.val = a.length := by scalar_tac
  generalize UScalar.cast .Usize q = digits at hcq
  step as ⟨i4, hi4⟩
  step
  step as ⟨r, hr⟩
  have hr : r.val = bits.val % BITS := by rw [hr, hw]
  have hrl : r.val < BITS := by rw [hr]; exact Nat.mod_lt _ (by norm_num)
  have hcr := cast_u32 (x := r) (by omega)
  generalize UScalar.cast .U32 r = s at hcr
  have hsplit : bits.val = BITS * digits.val + s.val := by rw [hcr, hcq, hq, hr]; exact (Nat.div_add_mod _ _).symm
  step as ⟨i8, hi8⟩
  step as ⟨i9, hi9⟩
  step as ⟨out, ho, hol⟩
  have hi9 : i9.val = digits.val + a.length + 1 := by rw [hi9, hi8, hal]
  have hzero : ∀ n, num (out.val.take n) = 0 := fun n => by
    rw [ho, List.take_replicate]; exact num_replicate_zero rfl _
  split
  · next hs0 =>
    have hs0 : s.val = 0 := by rw [hs0]; rfl
    step as ⟨i11, hi11⟩
    have hi11 : i11.val = digits.val + a.length := by rw [hi11, hal]
    have hstart : digits ≤ i11 := (UScalar.le_equiv _ _).mpr (by omega)
    step as ⟨s1, back, hs1, hs1l, hback⟩
    step as ⟨s2, hs2⟩
    have hbv : (back s2).val = out.val.take digits.val ++ a.val ++ out.val.drop (digits.val + a.length) := by
      rw [hback, hs2]
      show (Slice.setSlice! out.slice digits.val a.val).val = _
      rw [Slice.setSlice!_val]
      have hn : min a.val.length (out.slice.val.length - digits.val) = a.length := by
        have : out.slice.val.length = i9.val := hol
        have : a.val.length = a.length := rfl
        omega
      simp only [List.setSlice!]
      rw [hn, List.take_of_length_le (l := a.val) (le_refl _)]; rfl
    apply WP.spec_mono (trim_spec _)
    rintro v ⟨hv1, hv2, hv3⟩
    have hol' : out.val.length = i9.val := hol
    have hbl : (back s2).length = digits.val + a.length + 1 := by
      show (back s2).val.length = _
      rw [hbv, List.length_append, List.length_append, List.length_take, List.length_drop]
      have : a.val.length = a.length := rfl
      omega
    refine ⟨?_, hv2, by omega⟩
    have hd0 : num (out.val.drop (digits.val + a.length)) = 0 := by
      rw [ho, List.drop_replicate]; exact num_replicate_zero rfl _
    rw [hv1, hbv, num_append, num_append, hzero, hd0, List.length_take, Nat.min_eq_left (by omega), width, hsplit, hs0]
    simp only [Nat.mul_zero, Nat.add_zero, Nat.zero_add]
    ring
  · next hs0 =>
    have hs0 : s.val ≠ 0 := fun h => hs0 (UScalar.eq_of_val_eq (by rw [h]; rfl))
    simp only [core.slice.Slice.iter, core.iter.traits.iterator.Iterator.enumerate.trait_default,
      core.iter.traits.iterator.Iterator.enumerate.default, bind_ok]
    step with (shl_loop_spec a digits s out ⟨by omega, by omega⟩ (by omega) (by omega) (hzero _) (by omega)) as ⟨out1, carry, h1, h2⟩
    step as ⟨i12, hi12⟩
    step as ⟨y, back, hy, hback⟩
    have hi12 : i12.val = digits.val + a.length := by rw [hi12, hal]
    have h1' : out1.val.length = digits.val + a.length + 1 := by show out1.length = _; omega
    have hall : (back carry).val = out1.val.take (digits.val + a.length) ++ [carry] := by
      have h := take_set out1.val (digits.val + a.length) carry (by omega)
      rwa [List.take_of_length_le (by rw [List.length_set]; omega), ← hi12, ← alloc.vec.Vec.set_val_eq, ← hback, hi12] at h
    apply WP.spec_mono (trim_spec _)
    rintro v ⟨hv1, hv2, hv3⟩
    have hbl : (back carry).length = digits.val + a.length + 1 := by rw [hback]; simp; omega
    refine ⟨?_, hv2, by omega⟩
    rw [hv1, hall, num_append, num_cons, num_nil, Nat.mul_zero, Nat.add_zero, List.length_take, h1',
      Nat.min_eq_left (by omega), width, h2, hsplit, pow_add]
    ring

/-! ### `shr` -/

/-- Digit i of a number shifted right by s bits: the upper part of digit i, and the lower part of digit i + 1. -/
private theorem num_shr (l : List Digit) {s : ℕ} (hs : s < BITS) :
    num l / 2^s = (match l with
      | [] => 0
      | d :: t => d.val / 2^s + (num t % 2^s) * 2^(BITS - s) + 2^BITS * (num t / 2^s)) := by
  cases l with
  | nil => simp
  | cons d t =>
    have hp : (2:ℕ)^BITS = 2^s * 2^(BITS - s) := by rw [← pow_add]; congr 1; omega
    show (d.val + 2^BITS * num t) / 2^s = _
    have h1 : (d.val + 2^BITS * num t) / 2^s = d.val / 2^s + 2^(BITS - s) * num t := by
      rw [hp, Nat.mul_assoc, Nat.add_mul_div_left _ _ (by positivity)]
    rw [h1]
    conv_lhs => rw [← Nat.mod_add_div (num t) (2^s)]
    rw [hp]; ring

theorem shr_loop_spec (src : Slice Digit) (s : U32) (hs : 0 < s.val ∧ s.val < BITS) (out : alloc.vec.Vec Digit)
    (h0 : out.val = []) (hm : src.length + 1 ≤ Usize.max) (n : Usize) (hn : n.val = src.length) :
    rezanova_bigint.nat.shift.shr_loop { start := 0#usize, «end» := n } s src out ⦃ r =>
      num r.val = num src.val / 2^s.val ∧ r.length = src.length ⦄ := by
  obtain ⟨hs0, hs1⟩ := hs
  have hla : src.val.length = src.length := rfl
  have hlb := limb_bits
  unfold rezanova_bigint.nat.shift.shr_loop
  apply loop.spec_decr_nat
    (measure := fun x : core.ops.range.Range Usize × alloc.vec.Vec Digit => src.length - x.1.start.val)
    (inv := fun x => x.1.end = n ∧ x.1.start.val ≤ src.length ∧ x.2.length = x.1.start.val ∧
      num x.2.val + 2^(BITS * x.1.start.val) * (num (src.val.drop x.1.start.val) / 2^s.val) = num src.val / 2^s.val)
  · rintro ⟨it, o⟩ ⟨h1, h2, h3, h4⟩
    simp only at h1 h2 h3 h4
    unfold rezanova_bigint.nat.shift.shr_loop.body
    step as ⟨x, it', g1, g2⟩
    split at g1
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have hol : o.val.length = it.start.val := h3
      step as ⟨i1, hi1⟩
      have hsl : src.len.val = src.length := by scalar_tac
      have hdrop : src.val.drop it.start.val = src.val[it.start.val] :: src.val.drop (it.start.val + 1) :=
        (List.getElem_cons_drop (by omega)).symm
      generalize ht : src.val.drop (it.start.val + 1) = t at hdrop
      have hhi : (if i1 < src.len then do
            let i3 ← Slice.index_usize src i1
            let i4 ← rezanova_bigint.limb.LIMB_BITS - s
            i3 <<< i4
          else ok ZERO : Result Digit) ⦃ h => h.val = (num t % 2^s.val) * 2^(BITS - s.val) ⦄ := by
        split
        · next hc =>
          have hc : it.start.val + 1 < src.length := by
            have : i1.val < src.len.val := by scalar_tac
            omega
          step as ⟨e, he⟩
          step as ⟨k, hk⟩
          step as ⟨h, hh, _⟩
          have ht' : t = e :: src.val.drop (it.start.val + 1 + 1) := by
            rw [← ht, ← List.getElem_cons_drop (by omega : it.start.val + 1 < src.val.length), he]; simp [hi1]
          have hp : (2:ℕ)^BITS = 2^s.val * 2^(BITS - s.val) := by rw [← pow_add]; congr 1; omega
          have hm' : num t % 2^s.val = e.val % 2^s.val := by
            rw [ht', num_cons, width, hp, Nat.mul_assoc, Nat.add_mul_mod_self_left]
          rw [hh, Nat.shiftLeft_eq, digit_top, hk, hlb, hm', hp, Nat.mul_mod_mul_right]
        · next hc =>
          have hc : src.length ≤ it.start.val + 1 := by
            have : src.len.val ≤ i1.val := by scalar_tac
            omega
          rw [WP.spec_ok, ← ht, List.drop_eq_nil_of_le (by omega)]; simp
      step with hhi as ⟨h, hh⟩
      step as ⟨d, hd⟩
      step as ⟨i4, hi4, _⟩
      step as ⟨v, hv, _⟩
      have hd4 : i4.val = d.val / 2^s.val := by rw [hi4, Nat.shiftRight_eq_div_pow]
      have hd4l : i4.val < 2^(BITS - s.val) := by
        have hp : (2:ℕ)^BITS = 2^(BITS - s.val) * 2^s.val := by rw [← pow_add]; congr 1; omega
        have hdl : d.val < 2^BITS := d.hBounds
        rw [hd4, Nat.div_lt_iff_lt_mul (by positivity), ← hp]; exact hdl
      have hv : v.val = d.val / 2^s.val + (num t % 2^s.val) * 2^(BITS - s.val) := by
        rw [hv, UScalar.val_or, Nat.lor_comm, hh, or_low hd4l, hd4, Nat.add_comm]
      step as ⟨o', ho'⟩
      have hstep := num_shr (src.val.drop it.start.val) hs1
      rw [hdrop] at hstep
      simp only at hstep
      rw [← hd, ← hv] at hstep
      rw [hdrop, ← hd, hstep] at h4
      refine ⟨by rw [g2, h1], by omega, ?_, ?_, by omega⟩
      · show o'.val.length = _
        rw [ho', List.length_append, hol, g1]; rfl
      · have hpow : (2:ℕ)^(BITS * (it.start.val + 1)) = 2^(BITS * it.start.val) * 2^BITS := by rw [← pow_add]; congr 1
        rw [ho', g1, ht, num_append, hol, num_cons, num_nil, width, hpow, ← h4]
        ring
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have he : it.start.val = src.length := by omega
      rw [WP.spec_ok]
      rw [he, List.drop_eq_nil_of_le (le_of_eq hla)] at h4
      refine ⟨by rw [← h4]; simp, by rw [h3, he]⟩
  · refine ⟨rfl, by simp, by show out.val.length = _; rw [h0]; rfl, ?_⟩
    simp [h0]

theorem shr_spec (a : Slice Digit) (bits : U64) (hl : a.length + 1 ≤ Usize.max) :
    rezanova_bigint.nat.shift.shr a bits ⦃ r => num r.val = num a.val / 2^bits.val ∧ Clean r.val ∧
      r.length ≤ a.length ⦄ := by
  unfold rezanova_bigint.nat.shift.shr
  have hw : (core.convert.num.FromU64U32.from rezanova_bigint.limb.LIMB_BITS).val = BITS := by
    rw [core.convert.num.FromU64U32.from_val_eq]; exact limb_bits
  simp only [lift, bind_ok]
  step as ⟨q, hq⟩
  have hq : q.val = bits.val / BITS := by rw [hq, hw]
  have hal : a.len.val = a.length := by scalar_tac
  have hca := cast_len a.len
  have hla : a.val.length = a.length := rfl
  have hsplit := (Nat.div_add_mod bits.val BITS).symm
  split
  · next h =>
    have h : a.length ≤ q.val := by
      have : (UScalar.cast .U64 a.len).val ≤ q.val := (UScalar.le_equiv _ _).mp h
      omega
    rw [WP.spec_ok]
    refine ⟨?_, clean_nil, by simp⟩
    rw [Nat.div_eq_of_lt]
    · rfl
    · have h1 := num_lt a.val
      rw [width, hla] at h1
      exact lt_of_lt_of_le h1 (Nat.pow_le_pow_right (by norm_num) (by omega))
  · next h =>
    have h : q.val < a.length := by
      have : q.val < (UScalar.cast .U64 a.len).val := by
        by_contra h'; exact h ((UScalar.le_equiv _ _).mpr (not_lt.mp h'))
      omega
    have hcq : (UScalar.cast .Usize q).val = q.val := by
      have : q.val < 2^UScalarTy.Usize.numBits := by
        have := a.len.hBounds; omega
      rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt this
    generalize UScalar.cast .Usize q = digits at hcq
    step as ⟨r, hr⟩
    have hr : r.val = bits.val % BITS := by rw [hr, hw]
    have hrl : r.val < BITS := by rw [hr]; exact Nat.mod_lt _ (by norm_num)
    have hcr := cast_u32 (x := r) (by omega)
    generalize UScalar.cast .U32 r = s at hcr
    step as ⟨src, hsrc, hsl⟩
    have hsrc : src.val = a.val.drop digits.val := by rw [hsrc]
    have hsl : src.length = a.length - digits.val := by show src.val.length = _; rw [hsrc, List.length_drop, hla]
    have hnum : num src.val = num a.val / 2^(BITS * digits.val) := by rw [hsrc, num_drop, width]
    have hbits : bits.val = BITS * digits.val + s.val := by omega
    split
    · next hs0 =>
      have hs0 : s.val = 0 := by rw [hs0]; rfl
      step with (extend_spec CloneDigit clone_digit (alloc.vec.Vec.with_capacity Digit src.len) src (by
        show 0 + src.length ≤ Usize.max; omega)) as ⟨out1, ho⟩
      have ho : out1.val = src.val := by rw [ho]; rfl
      apply WP.spec_mono (trim_spec _)
      rintro v ⟨hv1, hv2, hv3⟩
      have hol : out1.length = src.length := by show out1.val.length = _; rw [ho]
      refine ⟨?_, hv2, by omega⟩
      rw [hv1, ho, hnum, hbits, hs0, Nat.add_zero]
    · next hs0 =>
      have hs0 : s.val ≠ 0 := fun h => hs0 (UScalar.eq_of_val_eq (by rw [h]; rfl))
      step with (shr_loop_spec src s ⟨by omega, by omega⟩ (alloc.vec.Vec.with_capacity Digit src.len) rfl
        (by omega) src.len (by scalar_tac)) as ⟨out1, h1, h2⟩
      apply WP.spec_mono (trim_spec _)
      rintro v ⟨hv1, hv2, hv3⟩
      refine ⟨?_, hv2, by omega⟩
      rw [hv1, h1, hnum, hbits, pow_add, Nat.div_div_eq_div_mul]

/-! ### `low_bits_nonzero` -/

theorem low_bits_nonzero_spec (a : Slice Digit) (bits : U64) (hl : a.length + 1 ≤ Usize.max) :
    rezanova_bigint.nat.shift.low_bits_nonzero a bits ⦃ r => r = decide (num a.val % 2^bits.val ≠ 0) ⦄ := by
  unfold rezanova_bigint.nat.shift.low_bits_nonzero
  have hw : (core.convert.num.FromU64U32.from rezanova_bigint.limb.LIMB_BITS).val = BITS := by
    rw [core.convert.num.FromU64U32.from_val_eq]; exact limb_bits
  have hla : a.val.length = a.length := rfl
  have hal : a.len.val = a.length := by scalar_tac
  have hca := cast_len a.len
  simp only [lift, bind_ok]
  step as ⟨q, hq⟩
  have hq : q.val = bits.val / BITS := by rw [hq, hw]
  step as ⟨r, hr⟩
  have hr : r.val = bits.val % BITS := by rw [hr, hw]
  have hrl : r.val < BITS := by rw [hr]; exact Nat.mod_lt _ (by norm_num)
  have hcr := cast_u32 (x := r) (by omega)
  generalize UScalar.cast .U32 r = s at hcr
  have hsplit := (Nat.div_add_mod bits.val BITS).symm
  have hwhole : (if q < UScalar.cast .U64 a.len then ok (UScalar.cast .Usize q) else ok a.len : Result Usize)
      ⦃ w => w.val = min q.val a.length ⦄ := by
    split
    · next h =>
      have h : q.val < a.length := by
        have : q.val < (UScalar.cast .U64 a.len).val := (UScalar.lt_equiv _ _).mp h
        omega
      have : q.val < 2^UScalarTy.Usize.numBits := by have := a.len.hBounds; omega
      rw [WP.spec_ok, UScalar.cast_val_eq, Nat.mod_eq_of_lt this]; omega
    · next h =>
      have h : a.length ≤ q.val := by
        by_contra h'; exact h ((UScalar.lt_equiv _ _).mpr (by omega))
      rw [WP.spec_ok]; omega
  step with hwhole as ⟨whole, hwh⟩
  unfold rezanova_bigint.nat.shift.low_bits_nonzero_loop
  apply loop.spec_decr_nat (measure := fun i : Usize => whole.val - i.val)
    (inv := fun i => i.val ≤ whole.val ∧ num (a.val.take i.val) = 0)
  · rintro i ⟨h1, h2⟩
    unfold rezanova_bigint.nat.shift.low_bits_nonzero_loop.body
    have hpow : bits.val = BITS * q.val + s.val := by omega
    split
    · next h =>
      have h : i.val < whole.val := (UScalar.lt_equiv _ _).mp h
      step as ⟨d, hd⟩
      have hsucc := num_take_succ a.val i.val
      rw [dite_eq_left (by omega), h2, Nat.zero_add, ← hd, width] at hsucc
      split
      · next hne =>
        have hne := digit_nonzero.mp hne
        rw [WP.spec_ok]
        show true = _
        symm; rw [decide_eq_true_iff]
        intro h0
        have hdvd : 2^(BITS * (i.val + 1)) ∣ num a.val :=
          dvd_trans (Nat.pow_dvd_pow 2 (by omega)) (Nat.dvd_of_mod_eq_zero h0)
        have := num_take a.val (i.val + 1)
        rw [width, Nat.mod_eq_zero_of_dvd hdvd, hsucc] at this
        have : 0 < 2^(BITS * i.val) * d.val := Nat.mul_pos (by positivity) (Nat.pos_of_ne_zero hne)
        omega
      · next hne =>
        have hz : d.val = 0 := by by_contra h'; exact hne (digit_nonzero.mpr h')
        step as ⟨j, hj⟩
        have hj : j.val = i.val + 1 := hj
        refine ⟨by omega, ?_, by omega⟩
        rw [hj, hsucc, hz, Nat.mul_zero]
    · next h =>
      have h : whole.val = i.val := by
        have : ¬ i.val < whole.val := fun h' => h ((UScalar.lt_equiv _ _).mpr h')
        omega
      rw [← h] at h2
      have hdone : ¬ whole.val < a.length → num a.val % 2^bits.val = 0 := fun h' => by
        rw [List.take_of_length_le (by omega)] at h2; rw [h2, Nat.zero_mod]
      have hrest : whole.val < a.length → num a.val % 2^bits.val =
          2^(BITS * whole.val) * ((if h : whole.val < a.val.length then (a.val[whole.val]).val else 0) % 2^s.val) := fun h' => by
        have hwq : whole.val = q.val := by omega
        have hs := split_at (l := a.val) (i := whole.val) (by omega)
        have hp : (2:ℕ)^BITS = 2^s.val * 2^(BITS - s.val) := by rw [← pow_add]; congr 1; omega
        conv_lhs => rw [hs, num_append, h2, List.length_take, Nat.min_eq_left (by omega), width, Nat.zero_add, hpow, ← hwq, pow_add,
          Nat.mul_mod_mul_left, num_cons, width, hp, Nat.mul_assoc, Nat.add_mul_mod_self_left]
        rw [dite_eq_left (by omega)]
      dsimp only
      by_cases hw' : whole.val < a.length
      · have hrest := hrest hw'
        rw [dite_eq_left (by omega)] at hrest
        rw [ite_eq_left ((UScalar.lt_equiv _ _).mpr (by omega))]
        by_cases hs0 : s.val = 0
        · have : ¬ s > 0#u32 := fun h' => by
            have : (0#u32).val < s.val := (UScalar.lt_equiv _ _).mp h'
            omega
          rw [ite_eq_right this, WP.spec_ok, hrest, hs0]; simp [Nat.mod_one]
        · have : s > 0#u32 := (UScalar.lt_equiv _ _).mpr (Nat.pos_of_ne_zero hs0)
          rw [ite_eq_left this]
          have hsB : s.val < BITS := by omega
          step as ⟨d, hd⟩
          step as ⟨p, hp, _⟩
          have hp : p.val = 2^s.val := by
            have : (2:ℕ)^s.val < 2^BITS := Nat.pow_lt_pow_right (by norm_num) hsB
            rw [hp, Nat.shiftLeft_eq, digit_top, Nat.one_mul, Nat.mod_eq_of_lt this]
          have : 1 ≤ p.val := by rw [hp]; exact Nat.one_le_two_pow
          step as ⟨p1, hp1⟩
          step as ⟨m, hm, _⟩
          have hm : m.val = d.val % 2^s.val := by
            rw [hm, UScalar.val_and, hp1, hp]; exact Nat.and_two_pow_sub_one_eq_mod _ _
          rw [← hd, ← hm] at hrest
          by_cases h0 : m.val = 0
          · rw [hrest, h0, digit_zero.mpr h0]; simp
          · have : (m != ZERO) = true := digit_nonzero.mpr h0
            rw [this, hrest]; symm; rw [decide_eq_true_iff]
            exact Nat.mul_ne_zero (by positivity) h0
      · rw [ite_eq_right (fun h' => hw' (by have := (UScalar.lt_equiv _ _).mp h'; omega)), WP.spec_ok, hdone hw']; simp
  · exact ⟨by simp, by simp⟩

/-! ### `add`: a sum of digits, for the shift that rounds down -/

theorem add_loop_spec (long short : Slice Digit) (out : alloc.vec.Vec Digit) (h0 : out.val = [])
    (hm : long.length + 1 ≤ Usize.max) (n : Usize) (hn : n.val = long.length) :
    rezanova_bigint.nat.add.add_loop { start := 0#usize, «end» := n } long short out ZERO ⦃ r =>
      r.1.length = long.length ∧ r.2.val ≤ 1 ∧
      num r.1.val + 2^(BITS * long.length) * r.2.val = num long.val + num (short.val.take long.length) ⦄ := by
  have hla : long.val.length = long.length := rfl
  unfold rezanova_bigint.nat.add.add_loop
  apply loop.spec_decr_nat
    (measure := fun x : core.ops.range.Range Usize × alloc.vec.Vec Digit × Digit => long.length - x.1.start.val)
    (inv := fun x => x.1.end = n ∧ x.1.start.val ≤ long.length ∧ x.2.1.length = x.1.start.val ∧ x.2.2.val ≤ 1 ∧
      num x.2.1.val + 2^(BITS * x.1.start.val) * x.2.2.val =
        num (long.val.take x.1.start.val) + num (short.val.take x.1.start.val))
  · rintro ⟨it, o, c⟩ ⟨h1, h2, h3, h4, h5⟩
    simp only at h1 h2 h3 h4 h5
    unfold rezanova_bigint.nat.add.add_loop.body
    step as ⟨x, it', g1, g2⟩
    split at g1
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have hol : o.val.length = it.start.val := h3
      step as ⟨a, ha⟩
      have hb : (if it.start < Slice.len short then Slice.index_usize short it.start else ok ZERO : Result Digit) ⦃ b =>
          b.val = if h : it.start.val < short.val.length then (short.val[it.start.val]).val else 0 ⦄ := by
        split
        · next hc =>
          have hc : it.start.val < short.val.length := (UScalar.lt_equiv _ _).mp hc
          step as ⟨b, hb⟩
          rw [dite_eq_left hc, hb]
        · next hc =>
          have hc : ¬ it.start.val < short.val.length := fun h' => hc ((UScalar.lt_equiv _ _).mpr h')
          rw [WP.spec_ok, dite_eq_right hc]; rfl
      step with hb as ⟨b, hb⟩
      step with (add_carry_spec a b c h4) as ⟨s, c', hs, hc'⟩
      step as ⟨o', ho'⟩
      have l1 := num_take_succ long.val it.start.val
      have l2 := num_take_succ short.val it.start.val
      rw [dite_eq_left (by omega), ← ha, width] at l1
      rw [← hb, width] at l2
      have hpow : (2:ℕ)^(BITS * (it.start.val + 1)) = 2^(BITS * it.start.val) * 2^BITS := by rw [← pow_add]; congr 1
      refine ⟨by rw [g2, h1], by omega, ?_, hc', ?_, by omega⟩
      · show o'.val.length = _
        rw [ho', List.length_append, hol, g1]; rfl
      · rw [ho', g1, num_append, hol, num_cons, num_nil, width, hpow, l1, l2]
        calc _ = num o.val + 2^(BITS * it.start.val) * (s.val + 2^BITS * c'.val) := by ring
          _ = (num o.val + 2^(BITS * it.start.val) * c.val) + 2^(BITS * it.start.val) * (a.val + b.val) := by rw [hs]; ring
          _ = _ := by rw [h5]; ring
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have he : it.start.val = long.length := by omega
      rw [WP.spec_ok]
      rw [he, List.take_of_length_le (le_of_eq hla)] at h5
      exact ⟨by rw [h3, he], h4, h5⟩
  · exact ⟨rfl, by simp, by show out.val.length = _; rw [h0]; rfl, by simp, by simp [h0]⟩

theorem add_spec (a b : Slice Digit) (ha : a.length + 1 ≤ Usize.max) (hb : b.length + 1 ≤ Usize.max) :
    rezanova_bigint.nat.add.add a b ⦃ r => num r.val = num a.val + num b.val ∧
      r.length ≤ max a.length b.length + 1 ⦄ := by
  have main : ∀ long short : Slice Digit, short.length ≤ long.length → long.length + 1 ≤ Usize.max → (do
      let i3 ← Slice.len long + 1#usize
      let (out1, carry) ← rezanova_bigint.nat.add.add_loop { start := 0#usize, «end» := Slice.len long } long short
        (alloc.vec.Vec.with_capacity Digit i3) ZERO
      if carry != ZERO then alloc.vec.Vec.push out1 carry else ok out1 : Result (alloc.vec.Vec Digit)) ⦃ r =>
        num r.val = num long.val + num short.val ∧ r.length ≤ long.length + 1 ⦄ := by
    intro long short hle hm
    have hls : (Slice.len long).val = long.length := by scalar_tac
    step as ⟨i3, _⟩
    step with (add_loop_spec long short (alloc.vec.Vec.with_capacity Digit i3) rfl hm (Slice.len long) hls) as ⟨out1, carry, h1, h2, h3⟩
    have h1' : out1.val.length = long.length := h1
    rw [List.take_of_length_le (by exact hle)] at h3
    split
    · next hc =>
      step as ⟨r, hr⟩
      refine ⟨?_, by show r.val.length ≤ _; rw [hr, List.length_append, h1']; rfl⟩
      rw [hr, num_append, h1', num_cons, num_nil, width, ← h3]; ring
    · next hc =>
      have hc : carry.val = 0 := by by_contra h'; exact hc (digit_nonzero.mpr h')
      rw [WP.spec_ok]
      rw [hc] at h3
      exact ⟨by omega, by omega⟩
  unfold rezanova_bigint.nat.add.add
  have hla : (Slice.len a).val = a.length := by scalar_tac
  have hlb : (Slice.len b).val = b.length := by scalar_tac
  dsimp only
  split
  · next h =>
    have h : (Slice.len b).val ≤ (Slice.len a).val := (UScalar.le_equiv _ _).mp h
    rw [bind_ok]
    apply WP.spec_mono (main a b (by omega) ha)
    rintro r ⟨h1, h2⟩; exact ⟨h1, by omega⟩
  · next h =>
    have h : ¬ (Slice.len b).val ≤ (Slice.len a).val := fun h' => h ((UScalar.le_equiv _ _).mpr h')
    rw [bind_ok]
    apply WP.spec_mono (main b a (by omega) hb)
    rintro r ⟨h1, h2⟩; exact ⟨by rw [h1, Nat.add_comm], by omega⟩

theorem add_one_spec (a : Slice Digit) (ha : a.length + 1 ≤ Usize.max) :
    rezanova_bigint.nat.add.add_limb a ONE ⦃ r => num r.val = num a.val + 1 ∧ r.length ≤ max a.length 1 + 1 ⦄ := by
  unfold rezanova_bigint.nat.add.add_limb
  have h1 : ¬ (ONE : Digit) = ZERO := fun h => by simpa using congrArg UScalar.val h
  rw [ite_eq_right h1]
  simp only [lift, bind_ok]
  apply WP.spec_mono (add_spec a _ ha (by scalar_tac))
  rintro r ⟨h1, h2⟩
  exact ⟨by rw [h1]; rfl, h2⟩

end Nat64
