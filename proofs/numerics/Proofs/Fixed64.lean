-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s `Fixed`, the memory of our long sums (`crates/rezanova-bigint/src/fixed.rs`), in the build with 64-bit digits.
Its own digits have 32 bits in every build. Here: zero, the negative, and adding a shifted number. -/
import Aeneas
import Mathlib.Tactic
import Generated.Integer64
import Proofs.Digits
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits

set_option maxRecDepth 4096

namespace Fixed64

-- <digit size>
/-- A digit of a `BigInt`. -/
abbrev Limb := U64
local notation "BITS" => 64
-- </digit size>

abbrev Fix (D : Usize) := rezanova_bigint.fixed.Fixed D

/-- The number that the digits stand for. -/
def nat {D : Usize} (x : Fix D) : ℕ := num x.val

theorem w32 : UScalarTy.numBits .U32 = 32 := rfl
theorem digit : rezanova_bigint.fixed.DIGIT.val = 32 := by unfold rezanova_bigint.fixed.DIGIT; rfl
theorem mask : rezanova_bigint.fixed.MASK.val = 2^32 - 1 := by unfold rezanova_bigint.fixed.MASK; rfl
theorem len {D : Usize} (x : Fix D) : x.val.length = D.val := x.property
theorem nat_lt {D : Usize} (x : Fix D) : nat x < 2^(32 * D.val) := by have := num_lt x.val; rwa [len, w32] at this

theorem from32 (x : U32) : (core.convert.num.FromU64U32.from x).val = x.val := core.convert.num.FromU64U32.from_val_eq x
theorem to32 (x : U64) : (UScalar.cast .U32 x).val = x.val % 2^32 := by rw [UScalar.cast_val_eq]; rfl
theorem u64_size' : UScalar.size .U64 = 2^64 := by simp [UScalar.size_def]
theorem castU (x : U32) : (UScalar.cast .Usize x).val = x.val := by
  rw [UScalar.cast_val_eq]
  have h := digit_lt x; rw [w32] at h
  exact Nat.mod_eq_of_lt (lt_of_lt_of_le h (Nat.pow_le_pow_right (by norm_num) (by cases System.Platform.numBits_eq <;> simp_all [UScalarTy.numBits])))
theorem satU {x y : Usize} (h : x.val + y.val ≤ Usize.max) : (core.num.Usize.saturating_add x y).val = x.val + y.val := by
  have hm : UScalar.max .Usize = Usize.max := UScalar.max_USize_eq
  have hb : Usize.max < 2^UScalarTy.numBits .Usize := by rw [← hm, UScalar.max_def]; exact Nat.sub_lt (by positivity) (by norm_num)
  show (BitVec.ofNat _ (min (UScalar.max .Usize) (x.val + y.val))).toNat = _
  rw [hm, Nat.min_eq_right h, BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by omega)
theorem size32 : UScalar.size .U32 = 2^32 := by simp [UScalar.size_def]

theorem not32 (x : U32) : (~~~x).val = 2^32 - 1 - x.val := by
  show (~~~x.bv).toNat = _
  rw [BitVec.toNat_not]; rfl

/-! ### Lists of digits, one digit at a time -/

section
variable {l r : List U32} {i : ℕ}

theorem take_next (h : i < l.length) : num (l.take (i+1)) = num (l.take i) + 2^(32*i) * l[i].val := by
  rw [num_take_succ, dite_eq_left h, w32]

theorem take_step (h : i < l.length) (d : U32) : num ((l.set i d).take (i+1)) = num (l.take i) + 2^(32*i) * d.val := by
  rw [take_set _ _ _ h, num_append, w32, List.length_take, Nat.min_eq_left h.le, show num [d] = d.val by simp]

theorem drop_step (d : U32) : (l.set i d).drop (i+1) = l.drop (i+1) := List.drop_set_of_lt (by omega)

theorem drop_next (h : r.drop i = l.drop i) : r.drop (i+1) = l.drop (i+1) := by
  rw [← List.drop_drop, h, List.drop_drop]

theorem drop_get (h : r.drop i = l.drop i) (hr : i < r.length) (hl : i < l.length) : r[i] = l[i] := by
  have e := congrArg List.head? h
  rw [List.head?_drop, List.head?_drop, List.getElem?_eq_getElem hr, List.getElem?_eq_getElem hl] at e
  exact Option.some.inj e

theorem pow_next (i : ℕ) : 2^(32*(i+1)) = 2^(32*i) * 2^32 := by rw [← pow_add]; congr 1
theorem pow_next' (i : ℕ) : (2:ℤ)^(32*(i+1)) = 2^(32*i) * 2^32 := by rw [← pow_add]; congr 1
end

/-! ### Zero -/

theorem words_spec {D : Usize} (h0 : 0 < D.val) (he : D.val % 2 = 0) : rezanova_bigint.fixed.Fixed.WORDS D ⦃ w => w.val = D.val / 2 ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.WORDS core.num.Usize.is_multiple_of UScalar.is_multiple_of
  have h : D > 0#usize := (UScalar.lt_equiv _ _).mpr h0
  have hc := cast_len D
  simp only [massert, h, ↓reduceIte, bind_ok, lift, show (2#usize).val = 2 from rfl, he, beq_self_eq_true]
  step as ⟨w, hw⟩
  rw [hw, hc]

/-- Sizes of `Fixed` that we use: a whole number of 64-bit words, and not many. -/
def Size (D : Usize) : Prop := 0 < D.val ∧ D.val % 2 = 0 ∧ D.val ≤ 64

theorem zero_spec {D : Usize} (h : Size D) : windows.zero D ⦃ x => nat x = 0 ∧ ∀ d ∈ x.val, d.val = 0 ⦄ := by
  unfold windows.zero rezanova_bigint.fixed.Fixed.ZERO
  step with (words_spec h.1 h.2.1) as ⟨w, hw⟩
  have hp : w > 0#u64 := (UScalar.lt_equiv _ _).mpr (by have := h.1; have := h.2.1; show 0 < w.val; omega)
  simp only [massert, hp, ↓reduceIte, bind_ok, WP.spec_ok]
  have e : (Array.repeat D 0#u32).val = List.replicate D.val 0#u32 := by simp [Array.repeat]
  refine ⟨?_, fun d hd => ?_⟩
  · unfold nat; rw [e]; exact num_replicate_zero rfl _
  · rw [e] at hd; rw [(List.mem_replicate.mp hd).2]; rfl

/-! ### The negative -/

/-- `negate`: the number that x has to be added to for 2^(32·D). -/
theorem negate_spec {D : Usize} (x : Fix D) : rezanova_bigint.fixed.Fixed.negate x ⦃ r => nat r = (2^(32 * D.val) - nat x) % 2^(32 * D.val) ⦄ := by
  unfold rezanova_bigint.fixed.Fixed.negate rezanova_bigint.fixed.Fixed.negate_loop
  apply loop.spec_decr_nat (measure := fun (it, _, _) => D.val - it.start.val)
    (inv := fun (it, r, c) => it.end = D ∧ it.start.val ≤ D.val ∧ r.val.drop it.start.val = x.val.drop it.start.val ∧ c.val ≤ 1 ∧
      num (r.val.take it.start.val) + 2^(32 * it.start.val) * c.val + num (x.val.take it.start.val) = 2^(32 * it.start.val))
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold rezanova_bigint.fixed.Fixed.negate_loop.body
    simp only at h1 h2 h3 h4 h5 ⊢
    have hlx := len x; have hlr := len r; have hdg := digit
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < D.val := by rw [← h1]; omega
      simp only
      step as ⟨d, hd⟩
      have hdx : d = x.val[it.start.val]'(by omega) := by rw [hd]; exact drop_get h3 (by omega) (by omega)
      have hn : (~~~d).val = 2^32 - 1 - d.val := by exact not32 d
      have hdl := digit_lt d; rw [w32] at hdl
      have hf := from32 (~~~d)
      simp only [lift, bind_ok]
      step as ⟨t, ht⟩
      step as ⟨r', hr'⟩
      step as ⟨c', hc', _⟩
      rw [digit, Nat.shiftRight_eq_div_pow] at hc'
      have hrv : r'.val = r.val.set it.start.val (UScalar.cast .U32 t) := by rw [hr']; simp
      have ht32 := to32 t
      refine ⟨by rw [he]; exact h1, by omega, ?_, by omega, ?_, by omega⟩
      · rw [hrv, hs, drop_step]; exact drop_next h3
      · rw [hrv, hs, take_step (by omega), take_next (l := x.val) (by omega), pow_next, ← hdx]
        have e : (UScalar.cast .U32 t).val + 2^32 * c'.val + d.val + 1 = 2^32 + c.val := by omega
        zify at h5 e ⊢
        linear_combination h5 + (2:ℤ)^(32 * it.start.val) * e
    · obtain ⟨rfl, hs⟩ := ho
      have e : it.start.val = D.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e, List.take_of_length_le (by omega), List.take_of_length_le (by omega)] at h5
      have hl := nat_lt r
      show num r.val = (2^(32 * D.val) - num x.val) % _
      change num r.val < _ at hl
      have hc : c.val = 0 ∨ c.val = 1 := by omega
      rcases hc with hc | hc
      · rw [hc, Nat.mul_zero] at h5
        rw [Nat.mod_eq_of_lt (by omega)]; omega
      · rw [hc, Nat.mul_one] at h5
        rw [show 2^(32 * D.val) - num x.val = 2^(32 * D.val) by omega, Nat.mod_self]; omega
  · refine ⟨rfl, Nat.zero_le _, rfl, by simp, by simp⟩

/-! ### Adding and subtracting a shifted number -/

/-- Plus or minus. -/
def sg (minus : Bool) : ℤ := if minus then -1 else 1

/-- One digit: the new digit, and the carry or borrow in the bit above it. -/
theorem step_spec (x : U32) (v c : U64) (minus : Bool) (hv : v.val < 2^32) (hc : c.val ≤ 1) :
    rezanova_bigint.fixed.step x v c minus ⦃ t =>
      ((t.val % 2^32 : ℕ) : ℤ) + sg minus * 2^32 * ((t.val / 2^32 % 2 : ℕ) : ℤ) = x.val + sg minus * (v.val + c.val) ⦄ := by
  unfold rezanova_bigint.fixed.step
  have hx := digit_lt x; rw [w32] at hx
  have hf := from32 x
  cases minus
  · simp only [Bool.false_eq_true, ↓reduceIte, lift, bind_ok, sg]
    step as ⟨a, ha⟩
    step as ⟨t, ht⟩
    omega
  · simp only [↓reduceIte, lift, bind_ok, sg]
    rw [WP.spec_ok, core.num.U64.wrapping_sub_val_eq, core.num.U64.wrapping_sub_val_eq, hf, u64_size']
    omega

/-- The first loop of `add_shifted`: the digits of p, shifted by less than one digit, on top of `whole` digits. -/
theorem shifted_low {D P : Usize} (acc : Array U32 D) (p : Array U32 P) (n whole : Usize) (part : U32) (minus : Bool)
    (hn : n.val ≤ P.val) (hw : whole.val ≤ D.val) (hp : part.val < 32) (hD : D.val ≤ 64) :
    rezanova_bigint.fixed.add_shifted_loop0 acc p n minus whole part 0#u64 0#u64 0#usize ⦃ r => ∃ k,
      (k = n.val ∨ (k < n.val ∧ whole.val + k = D.val)) ∧ whole.val + k ≤ D.val ∧ r.1.val.drop (whole.val + k) = acc.val.drop (whole.val + k) ∧
      r.2.1.val < 2^part.val ∧ r.2.2.val ≤ 1 ∧
      ((num (r.1.val.take (whole.val + k)) : ℕ) : ℤ) + sg minus * 2^(32 * (whole.val + k)) * (r.2.1.val + r.2.2.val) =
        num (acc.val.take (whole.val + k)) + sg minus * 2^(32 * whole.val) * 2^part.val * num (p.val.take k) ⦄ := by
  unfold rezanova_bigint.fixed.add_shifted_loop0
  have hdg := digit; have hla := len acc; have hlp := len p
  apply loop.spec_decr_nat (measure := fun (_, _, _, k) => n.val - k.val)
    (inv := fun (r, sp, c, k) => k.val ≤ n.val ∧ whole.val + k.val ≤ D.val ∧ r.val.drop (whole.val + k.val) = acc.val.drop (whole.val + k.val) ∧
      sp.val < 2^part.val ∧ c.val ≤ 1 ∧
      ((num (r.val.take (whole.val + k.val)) : ℕ) : ℤ) + sg minus * 2^(32 * (whole.val + k.val)) * (sp.val + c.val) =
        num (acc.val.take (whole.val + k.val)) + sg minus * 2^(32 * whole.val) * 2^part.val * num (p.val.take k.val))
  · rintro ⟨r, sp, c, k⟩ ⟨h1, h2, h3, h4, h5, h6⟩
    unfold rezanova_bigint.fixed.add_shifted_loop0.body
    simp only at h1 h2 h3 h4 h5 h6 ⊢
    have hlr := len r
    split
    · next hk =>
      have hk : k.val < n.val := (UScalar.lt_equiv _ _).mp hk
      step as ⟨i, hi⟩
      split
      · next hiD =>
        have hiD : i.val < D.val := (UScalar.lt_equiv _ _).mp hiD
        step as ⟨d, hd⟩
        have hdl := digit_lt d; rw [w32] at hdl
        have hf := from32 d
        have hpp : 2^part.val ≤ 2^31 := Nat.pow_le_pow_right (by norm_num) (by omega)
        have hm : d.val * 2^part.val ≤ (2^32 - 1) * 2^part.val := Nat.mul_le_mul_right _ (by omega)
        have hv32 : (2^32 - 1) * 2^part.val + 2^part.val = 2^32 * 2^part.val := by omega
        simp only [lift, bind_ok]
        step with (shl_u64 (x := core.convert.num.FromU64U32.from d) (k := part) (by omega) (by rw [hf]; omega)) as ⟨a, ha⟩
        rw [hf] at ha
        have hv : (a ||| sp).val = d.val * 2^part.val + sp.val := by rw [UScalar.val_or, ha, or_low h4]
        generalize a ||| sp = v at hv ⊢
        step as ⟨sp', hsp, _⟩
        rw [hdg, Nat.shiftRight_eq_div_pow] at hsp
        step as ⟨x, hx⟩
        have hmk : (v &&& rezanova_bigint.fixed.MASK).val = v.val % 2^32 := by
          rw [UScalar.val_and, mask]; exact Nat.and_two_pow_sub_one_eq_mod _ _
        generalize v &&& rezanova_bigint.fixed.MASK = low at hmk ⊢
        step with (step_spec x low c minus (by omega) h5) as ⟨t, ht⟩
        step as ⟨r', hr'⟩
        step as ⟨q, hq, _⟩
        rw [hdg, Nat.shiftRight_eq_div_pow] at hq
        have hc1 : (q &&& 1#u64).val = q.val % 2 := by rw [UScalar.val_and]; exact Nat.and_one_is_mod _
        step as ⟨k', hk'⟩
        have hrv : r'.val = r.val.set i.val (UScalar.cast .U32 t) := by rw [hr']; simp
        have hxa : x = acc.val[whole.val + k.val]'(by omega) := by
          rw [hx]; simp only [hi]; exact drop_get h3 (by omega) (by omega)
        have hspl : sp'.val < 2^part.val := by
          rw [hsp]; exact Nat.div_lt_of_lt_mul (by omega)
        have e : whole.val + k'.val = whole.val + k.val + 1 := by omega
        refine ⟨by omega, by omega, ?_, hspl, by omega, ?_, by omega⟩
        · rw [hrv, hi, e, drop_step]; exact drop_next h3
        · rw [hrv, hi, e, hk', take_step (by omega), take_next (l := acc.val) (by omega), take_next (l := p.val) (by omega), pow_next', to32, hc1, hq, ← hxa]
          have hd : d.val = p.val[k.val].val := by rw [hd]
          rw [← hd]
          have e1 : (2:ℤ)^32 * sp'.val + low.val = d.val * 2^part.val + sp.val := by
            have : 2^32 * sp'.val + low.val = d.val * 2^part.val + sp.val := by omega
            exact_mod_cast this
          have e2 : (2:ℤ)^(32 * (whole.val + k.val)) = 2^(32 * whole.val) * 2^(32 * k.val) := by rw [← pow_add]; congr 1; ring
          push_cast at ht h6 ⊢
          rw [e2] at h6 ⊢
          linear_combination h6 + (2:ℤ)^(32 * whole.val) * 2^(32 * k.val) * ht + sg minus * (2:ℤ)^(32 * whole.val) * 2^(32 * k.val) * e1
      · next hiD =>
        have hiD : ¬ i.val < D.val := fun h => hiD ((UScalar.lt_equiv _ _).mpr h)
        rw [WP.spec_ok]
        exact ⟨k.val, Or.inr ⟨hk, by omega⟩, h2, h3, h4, h5, h6⟩
    · next hk =>
      have hk : ¬ k.val < n.val := fun h => hk ((UScalar.lt_equiv _ _).mpr h)
      rw [WP.spec_ok]
      exact ⟨k.val, Or.inl (by omega), h2, h3, h4, h5, h6⟩
  · refine ⟨Nat.zero_le _, by simpa using hw, rfl, by simp, by simp, by simp⟩

/-- What the first loop leaves is added to the digits above, as long as anything is left. -/
theorem shifted_high {D : Usize} (acc start : Array U32 D) (i0 : Usize) (minus : Bool) (sp0 c0 : U64) (V : ℤ)
    (hi : i0.val ≤ D.val) (hs : sp0.val < 2^32) (hc : c0.val ≤ 1) (hd : start.val.drop i0.val = acc.val.drop i0.val)
    (hV : ((num (start.val.take i0.val) : ℕ) : ℤ) + sg minus * 2^(32 * i0.val) * (sp0.val + c0.val) = num (acc.val.take i0.val) + V) :
    rezanova_bigint.fixed.add_shifted_loop1 start minus sp0 c0 i0 ⦃ r => (num r.val : ℤ) ≡ num acc.val + V [ZMOD 2^(32 * D.val)] ⦄ := by
  unfold rezanova_bigint.fixed.add_shifted_loop1
  have hdg := digit; have hla := len acc
  apply loop.spec_decr_nat (measure := fun (_, _, _, i) => D.val - i.val)
    (inv := fun (r, sp, c, i) => i.val ≤ D.val ∧ sp.val < 2^32 ∧ c.val ≤ 1 ∧ r.val.drop i.val = acc.val.drop i.val ∧
      ((num (r.val.take i.val) : ℕ) : ℤ) + sg minus * 2^(32 * i.val) * (sp.val + c.val) = num (acc.val.take i.val) + V)
  · rintro ⟨r, sp, c, i⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold rezanova_bigint.fixed.add_shifted_loop1.body
    simp only at h1 h2 h3 h4 h5 ⊢
    have hlr := len r
    have hor : (sp ||| c) != 0#u64 ↔ ¬ (sp.val = 0 ∧ c.val = 0) := by
      rw [bne_iff_ne, ne_eq, not_iff_not]
      constructor
      · intro h
        have h := congrArg UScalar.val h
        rw [UScalar.val_or] at h
        exact Nat.or_eq_zero_iff.mp h
      · rintro ⟨h, h'⟩
        apply UScalar.eq_of_val_eq; rw [UScalar.val_or, h, h']; rfl
    split
    · next hiD =>
      have hiD : i.val < D.val := (UScalar.lt_equiv _ _).mp hiD
      simp only [lift, bind_ok]
      split
      · next hne =>
        step as ⟨x, hx⟩
        step with (step_spec x sp c minus h2 h3) as ⟨t, ht⟩
        step as ⟨r', hr'⟩
        step as ⟨q, hq, _⟩
        rw [hdg, Nat.shiftRight_eq_div_pow] at hq
        have hc1 : (q &&& 1#u64).val = q.val % 2 := by rw [UScalar.val_and]; exact Nat.and_one_is_mod _
        step as ⟨i', hi'⟩
        have hrv : r'.val = r.val.set i.val (UScalar.cast .U32 t) := by rw [hr']; simp
        have hxa : x = acc.val[i.val]'(by omega) := by rw [hx]; exact drop_get h4 (by omega) (by omega)
        refine ⟨by omega, by simp, by omega, ?_, ?_, by omega⟩
        · rw [hrv, hi', drop_step]; exact drop_next h4
        · rw [hrv, hi', take_step (by omega), take_next (l := acc.val) (by omega), pow_next', to32, hc1, hq, ← hxa]
          rw [show (0#u64 : U64).val = 0 from rfl]
          push_cast at ht h5 ⊢
          linear_combination h5 + (2:ℤ)^(32 * i.val) * ht
      · next hne =>
        have h0 := not_not.mp (mt hor.mpr hne)
        rw [WP.spec_ok]
        rw [h0.1, h0.2] at h5
        have e : ∀ l : List U32, l.length = D.val → ((num l : ℕ) : ℤ) = num (l.take i.val) + 2^(32 * i.val) * num (l.drop i.val) := by
          intro l hl
          conv_lhs => rw [← List.take_append_drop i.val l, num_append, List.length_take, Nat.min_eq_left (by omega), w32]
          push_cast; rfl
        show ((num r.val : ℕ) : ℤ) ≡ num acc.val + V [ZMOD _]
        rw [e r.val hlr, e acc.val hla, h4]
        have : ((num (r.val.take i.val) : ℕ) : ℤ) = num (acc.val.take i.val) + V := by simpa using h5
        rw [this]
        exact Int.ModEq.rfl.trans (by rw [show ((num (acc.val.take i.val) : ℕ) : ℤ) + V + 2^(32 * i.val) * num (acc.val.drop i.val) =
          num (acc.val.take i.val) + 2^(32 * i.val) * num (acc.val.drop i.val) + V by ring])
    · next hiD =>
      have hiD : ¬ i.val < D.val := fun h => hiD ((UScalar.lt_equiv _ _).mpr h)
      have e : i.val = D.val := by omega
      rw [WP.spec_ok]
      rw [e, List.take_of_length_le (by omega), List.take_of_length_le (by omega)] at h5
      exact Int.modEq_iff_dvd.mpr ⟨sg minus * (sp.val + c.val), by linear_combination -h5⟩
  · exact ⟨hi, hs, hc, hd, hV⟩

/-- **`add_shifted`:** acc ± (the first n digits of p)·2^shift, modulo 2^(32·D). -/
theorem add_shifted_spec {D P : Usize} (acc : Array U32 D) (p : Array U32 P) (n : Usize) (shift : U32) (minus : Bool)
    (hn : n.val ≤ P.val) (hs : shift.val < 32 * D.val) (hD : D.val ≤ 64) (hP : P.val ≤ 64) :
    rezanova_bigint.fixed.add_shifted acc p n shift minus ⦃ r =>
      (num r.val : ℤ) ≡ num acc.val + sg minus * (num (p.val.take n.val) * 2^shift.val) [ZMOD 2^(32 * D.val)] ⦄ := by
  unfold rezanova_bigint.fixed.add_shifted
  have hdg := digit; have hla := len acc; have hlp := len p
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  step as ⟨w0, hw0⟩
  have hw0 : w0.val = shift.val / 32 := by rw [hw0, hdg]
  simp only [lift, bind_ok]
  have hw := castU w0
  generalize UScalar.cast .Usize w0 = whole at hw ⊢
  step as ⟨part, hpart⟩
  have hpart : part.val = shift.val % 32 := by rw [hpart, hdg]
  step with (shifted_low acc p n whole part minus hn (by omega) (by omega) hD) as ⟨acc1, sp, c, k, h1, h2, h3, h4, h5, h6⟩
  have hsat := satU (x := whole) (y := n) (by omega)
  have hpp : 2^part.val ≤ 2^32 := Nat.pow_le_pow_right (by norm_num) (by omega)
  have hS : (2:ℤ)^shift.val = 2^(32 * whole.val) * 2^part.val := by rw [← pow_add]; congr 1; omega
  rcases h1 with h1 | ⟨h1, h7⟩
  · -- All digits of p are in.
    rw [h1] at h2 h3 h6
    apply WP.spec_mono (shifted_high acc acc1 (core.num.Usize.saturating_add whole n) minus sp c
      (sg minus * (num (p.val.take n.val) * 2^shift.val)) (by omega) (by omega) h5 (by rw [hsat]; exact h3) (by rw [hsat, h6, hS]; ring))
    exact fun r h => h
  · -- The rest of p lies above the top of acc.
    have hexit : rezanova_bigint.fixed.add_shifted_loop1 acc1 minus sp c (core.num.Usize.saturating_add whole n) ⦃ r => r = acc1 ⦄ := by
      unfold rezanova_bigint.fixed.add_shifted_loop1
      apply loop.spec_decr_nat (measure := fun _ => 0) (inv := fun (r, _, _, i) => r = acc1 ∧ D.val ≤ i.val)
      · rintro ⟨r, sp', c', i⟩ ⟨g1, g2⟩
        unfold rezanova_bigint.fixed.add_shifted_loop1.body
        simp only at g1 g2 ⊢
        rw [ite_eq_right (fun h => absurd ((UScalar.lt_equiv _ _).mp h) (by omega)), WP.spec_ok]
        exact g1
      · exact ⟨rfl, by omega⟩
    apply WP.spec_mono hexit
    rintro r rfl
    have hl1 := len r
    rw [h7, List.take_of_length_le (by omega), List.take_of_length_le (by omega)] at h6
    have e : ((num (p.val.take n.val) : ℕ) : ℤ) = num (p.val.take k) + 2^(32 * k) * num ((p.val.take n.val).drop k) := by
      conv_lhs => rw [← List.take_append_drop k (p.val.take n.val), num_append, List.length_take, List.length_take, w32]
      rw [show min k (min n.val p.val.length) = k by omega, List.take_take, Nat.min_eq_left h1.le]
      push_cast; rfl
    have e2 : (2:ℤ)^(32 * D.val) = 2^(32 * whole.val) * 2^(32 * k) := by rw [← pow_add]; congr 1; omega
    rw [e, hS]
    rw [e2] at h6 ⊢
    exact Int.modEq_iff_dvd.mpr ⟨sg minus * (sp.val + c.val + num ((p.val.take n.val).drop k) * 2^part.val), by linear_combination -h6⟩

/-- **`add_shl`** and **`sub_shl`:** x ± a·2^shift, modulo 2^(32·D). -/
theorem add_shl_spec {D A : Usize} (x : Fix D) (a : Fix A) (shift : U32) (hA : A.val ≤ D.val) (hs : shift.val < 32 * D.val) (hD : D.val ≤ 64) :
    windows.add_shl x a shift ⦃ r => (nat r : ℤ) ≡ nat x + nat a * 2^shift.val [ZMOD 2^(32 * D.val)] ⦄ := by
  unfold windows.add_shl rezanova_bigint.fixed.Fixed.add_shl
  have h : D ≥ A := (UScalar.le_equiv _ _).mpr hA
  simp only [massert, h, ↓reduceIte, bind_ok]
  step with (add_shifted_spec x a A shift false le_rfl hs hD (by omega)) as ⟨r, hr⟩
  rw [List.take_of_length_le (by rw [len]), show sg false = 1 from rfl, one_mul] at hr
  exact hr

theorem sub_shl_spec {D A : Usize} (x : Fix D) (a : Fix A) (shift : U32) (hA : A.val ≤ D.val) (hs : shift.val < 32 * D.val) (hD : D.val ≤ 64) :
    windows.sub_shl x a shift ⦃ r => (nat r : ℤ) ≡ nat x - nat a * 2^shift.val [ZMOD 2^(32 * D.val)] ⦄ := by
  unfold windows.sub_shl rezanova_bigint.fixed.Fixed.sub_shl
  have h : D ≥ A := (UScalar.le_equiv _ _).mpr hA
  simp only [massert, h, ↓reduceIte, bind_ok]
  step with (add_shifted_spec x a A shift true le_rfl hs hD (by omega)) as ⟨r, hr⟩
  rw [List.take_of_length_le (by rw [len]), show sg true = -1 from rfl, neg_one_mul, ← sub_eq_add_neg] at hr
  exact hr

end Fixed64
