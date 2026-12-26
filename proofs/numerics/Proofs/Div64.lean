-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s basic division of digits, with 64-bit digits (`crates/rezanova-bigint/src/limb.rs`; step B2). -/
import Aeneas
import Mathlib.Tactic
import Proofs.Division
import Proofs.DivisionThree
import Proofs.Nat64
open Aeneas Aeneas.Std Result
open integer64 rezanova_bigint Digits

set_option maxRecDepth 4096

namespace Div64

-- <digit size>
abbrev Digit := U64
abbrev Wide := U128
local notation "BITS" => 64
local notation "ZERO" => 0#u64
local notation "ONE" => 1#u64
local notation "DIGIT" => UScalarTy.U64
local notation "wrapAdd" => core.num.U64.wrapping_add
local notation "wrapSub" => core.num.U64.wrapping_sub
local notation "wrapMul" => core.num.U64.wrapping_mul
local notation "overAdd" => core.num.U64.overflowing_add
local notation "overSub" => core.num.U64.overflowing_sub
local notation "ofBool" => core.convert.num.FromU64Bool.from
local notation "widen" => core.convert.num.FromU128U64.from
theorem wrapAdd_val (a b : Digit) : (wrapAdd a b).val = (a.val + b.val) % UScalar.size DIGIT := core.num.U64.wrapping_add_val_eq a b
theorem wrapSub_val (a b : Digit) : (wrapSub a b).val = (a.val + (UScalar.size DIGIT - b.val)) % UScalar.size DIGIT := core.num.U64.wrapping_sub_val_eq a b
theorem wrapMul_val (a b : Digit) : (wrapMul a b).val = (a.val * b.val) % UScalar.size DIGIT := core.num.U64.wrapping_mul_val_eq a b
local notation "overAdd_eq" => core.num.U64.overflowing_add_eq
local notation "overSub_eq" => core.num.U64.overflowing_sub_eq
theorem widen_val (a : Digit) : (widen a).val = a.val := core.convert.num.FromU128U64.from_val_eq a
-- </digit size>

theorem digit_size : UScalar.size DIGIT = 2^BITS := by simp [UScalar.size_def]

theorem limb_bits : limb.LIMB_BITS.val = BITS := by unfold limb.LIMB_BITS; rfl

theorem digit_lt (a : Digit) : a.val < 2^BITS := a.hBounds

theorem wadd (a b : Digit) : (wrapAdd a b).val = (a.val + b.val) % 2^BITS := by
  rw [wrapAdd_val, digit_size]
theorem wsub (a b : Digit) : (wrapSub a b).val = (a.val + (2^BITS - b.val)) % 2^BITS := by
  rw [wrapSub_val, digit_size]
theorem wmul (a b : Digit) : (wrapMul a b).val = (a.val * b.val) % 2^BITS := by
  rw [wrapMul_val, digit_size]

/-- `a·b + c + d` in two digits. -/
theorem mul_add2_spec (a b c d : Digit) : limb.mul_add2 a b c d ⦃ r => r.1.val + r.2.val * 2^BITS = a.val * b.val + c.val + d.val ⦄ := by
  unfold limb.mul_add2
  have hab : a.val * b.val ≤ (2^BITS - 1) * (2^BITS - 1) := Nat.mul_le_mul (by have := digit_lt a; omega) (by have := digit_lt b; omega)
  have hc := digit_lt c; have hd := digit_lt d
  simp only [lift]
  step as ⟨i2, h2⟩
  step as ⟨i4, h4⟩
  step as ⟨p, hp⟩
  step as ⟨i7, h7⟩
  · rw [limb_bits]; norm_num
  simp only [widen_val] at h2 h4 hp
  rw [limb_bits, Nat.shiftRight_eq_div_pow] at h7
  simp only [UScalar.cast_val_eq, UScalarTy.numBits]
  rw [h7, Nat.mod_eq_of_lt (a := p.val / 2^BITS) (Nat.div_lt_of_lt_mul (by omega))]
  omega

theorem mul_wide_spec (a b : Digit) : limb.mul_wide a b ⦃ r => r.2.val * 2^BITS + r.1.val = a.val * b.val ⦄ := by
  unfold limb.mul_wide
  have ha := digit_lt a; have hb := digit_lt b
  have hp : a.val * b.val ≤ (2^BITS - 1) * (2^BITS - 1) := Nat.mul_le_mul (by omega) (by omega)
  have c1 := widen_val a
  have c2 := widen_val b
  simp only [lift, bind_ok]
  step as ⟨p, hp'⟩
  rw [c1, c2] at hp'
  have hlb : limb.LIMB_BITS.val < 2*BITS := by rw [limb_bits]; norm_num
  step as ⟨h, hh, _⟩
  have hh : h.val = p.val / 2^BITS := by rw [hh, Nat.shiftRight_eq_div_pow, limb_bits]
  have e1 : (UScalar.cast DIGIT p).val = p.val % 2^BITS := by rw [UScalar.cast_val_eq]; rfl
  have e2 : (UScalar.cast DIGIT h).val = p.val / 2^BITS := by
    rw [UScalar.cast_val_eq, hh]; exact Nat.mod_eq_of_lt (by rw [hp']; show _ < 2^BITS; omega)
  show (UScalar.cast DIGIT h).val * 2^BITS + (UScalar.cast DIGIT p).val = _
  rw [e1, e2, ← hp']; omega

theorem add_2_spec (h1 l1 h2 l2 : Digit) : limb.add_2 h1 l1 h2 l2 ⦃ r =>
    r.1.val * 2^BITS + r.2.val = (h1.val * 2^BITS + l1.val + (h2.val * 2^BITS + l2.val)) % (2^BITS * 2^BITS) ⦄ := by
  unfold limb.add_2
  have e := overAdd_eq l1 l2
  have b1 := digit_lt l1; have b2 := digit_lt l2; have b3 := digit_lt h1; have b4 := digit_lt h2
  have sz : UScalar.size DIGIT = 2^BITS := digit_size
  have mx : UScalar.max DIGIT = 2^BITS - 1 := by simp [UScalar.max_def]
  generalize overAdd l1 l2 = p at e ⊢
  obtain ⟨l, c⟩ := p
  have cv : (ofBool c).val = if c = true then 1 else 0 := by cases c <;> rfl
  dsimp only at e
  simp only [lift, bind_ok]
  refine (WP.spec_ok (wrapAdd (wrapAdd h1 h2) (ofBool c), l)).mpr ?_
  show (wrapAdd (wrapAdd h1 h2) (ofBool c)).val * 2^BITS + l.val = _
  rw [wadd, wadd, cv]
  split at e
  · obtain ⟨e1, rfl⟩ := e; rw [ite_eq_left rfl]; omega
  · obtain ⟨e1, rfl⟩ := e; rw [ite_eq_right (by simp)]; omega

/-- A difference that wraps, as an integer. -/
theorem wrap_sub (a b : ℕ) : (((a + (2^BITS - b % 2^BITS)) % 2^BITS : ℕ) : ℤ) = ((a:ℤ) - b) % 2^BITS := by omega

/-- The reciprocal of a normalized digit: ⌊(B² − 1) / d⌋ − B. -/
def IsReciprocal (d v : Digit) : Prop := v.val + 2^BITS = (2^(2*BITS) - 1) / d.val

theorem reciprocal_word_spec {d : Digit} (hd : 2^(BITS-1) ≤ d.val) : limb.reciprocal_word d ⦃ v => IsReciprocal d v ⦄ := by
  unfold limb.reciprocal_word
  have hb := digit_lt d
  have c1 := widen_val d
  have hlb := limb_bits
  step as ⟨i, hi⟩
  have hi : i.val = BITS - 1 := by omega
  step as ⟨i1, hi1, _⟩
  have hi1 : i1.val = 1 := by
    rw [hi1, Nat.shiftRight_eq_div_pow, hi]
    apply le_antisymm
    · exact Nat.lt_succ_iff.mp (Nat.div_lt_of_lt_mul (by omega))
    · exact (Nat.le_div_iff_mul_le (by norm_num)).mpr (by omega)
  have : i1 = ONE := UScalar.eq_of_val_eq hi1
  simp only [massert, this, ↓reduceIte, bind_ok, lift]
  have d0 : (widen d).val ≠ 0 := by omega
  step as ⟨q, hq⟩
  have hq : q.val = (2^(2*BITS) - 1) / d.val := by rw [hq, c1]; rfl
  show (UScalar.cast DIGIT q).val + 2^BITS = _
  -- The quotient lies from B to 2B − 1.
  have q1 : 2^BITS ≤ (2^(2*BITS) - 1) / d.val := (Nat.le_div_iff_mul_le (by omega)).mpr (by
    calc 2^BITS * d.val ≤ 2^BITS * (2^BITS - 1) := Nat.mul_le_mul_left _ (by omega)
      _ ≤ 2^(2*BITS) - 1 := by norm_num)
  have q2 : (2^(2*BITS) - 1) / d.val < 2 * 2^BITS := Nat.div_lt_of_lt_mul (by
    calc 2^(2*BITS) - 1 < 2^(BITS-1) * (2 * 2^BITS) := by norm_num
      _ ≤ d.val * (2 * 2^BITS) := Nat.mul_le_mul_right _ hd)
  have e : (UScalar.cast DIGIT q).val = q.val % 2^BITS := by rw [UScalar.cast_val_eq]; rfl
  rw [e, hq]; omega

/-- **`div_2by1`** divides two digits by a normalized one: the quotient and the remainder are exact. -/
theorem div_2by1_spec {u1 u0 d v : Digit} (hd : 2^(BITS-1) ≤ d.val) (hu : u1.val < d.val) (hv : IsReciprocal d v) :
    limb.div_2by1 u1 u0 d v ⦃ r => r.1.val * d.val + r.2.val = u1.val * 2^BITS + u0.val ∧ r.2.val < d.val ⦄ := by
  unfold limb.div_2by1
  have bd := digit_lt d; have b0 := digit_lt u0; have b1 := digit_lt u1; have bv := digit_lt v
  have hlt : u1 < d := (UScalar.lt_equiv _ _).mpr hu
  simp only [massert, hlt, ↓reduceIte, bind_ok]
  step with mul_wide_spec as ⟨lo, hi, hm⟩
  simp only [lift, bind_ok]
  step with add_2_spec as ⟨h, l, hs⟩
  have hu1 : (wrapAdd u1 ONE).val = u1.val + 1 := by
    rw [wadd]; exact Nat.mod_eq_of_lt (by show u1.val + 1 < 2^BITS; omega)
  rw [hu1, hm] at hs
  have e := DivDigit.two_by_one (B := 2^BITS) (d := d.val) (v := v.val) (u1 := u1.val) (u0 := u0.val) (h := h.val) (l := l.val)
    (r0 := (wrapSub u0 (wrapMul h d)).val) (by omega) bd hu b0
    (by rw [show (2:ℕ)^BITS * 2^BITS = 2^(2*BITS) by norm_num]; exact hv) hs (digit_lt l) (digit_lt h) (by rw [wsub, wmul])
  generalize wrapSub u0 (wrapMul h d) = r0 at e ⊢
  -- The same branches.
  have g1 : r0 > l ↔ l.val < r0.val := UScalar.lt_equiv _ _
  have hfirst : (if r0 > l then ok (wrapSub h ONE, wrapAdd r0 d) else ok (h, r0) : Result (Digit × Digit)) ⦃ s =>
      s.1.val = (if l.val < r0.val then (h.val + (2^BITS - 1)) % 2^BITS else h.val) ∧
      s.2.val = (if l.val < r0.val then (r0.val + d.val) % 2^BITS else r0.val) ⦄ := by
    by_cases g : l.val < r0.val
    · rw [ite_eq_left (g1.mpr g), ite_eq_left g, ite_eq_left g, WP.spec_ok]; exact ⟨wsub _ _, wadd _ _⟩
    · rw [ite_eq_right (mt g1.mp g), ite_eq_right g, ite_eq_right g, WP.spec_ok]; exact ⟨rfl, rfl⟩
  step with hfirst as ⟨q, r, hq, hr⟩
  dsimp only at e
  rw [← hq, ← hr] at e
  have g2 : r ≥ d ↔ d.val ≤ r.val := UScalar.le_equiv _ _
  split
  · next g =>
    have g := g2.mp g
    rw [ite_eq_left g, ite_eq_left g] at e
    step as ⟨r2, hr2⟩
    rw [wadd, hr2]; exact e
  · next g =>
    have g := mt g2.mpr g
    rw [ite_eq_right g, ite_eq_right g] at e
    rw [WP.spec_ok]; exact e

/-! ### Three digits by two -/

/-- The number of two digits. -/
def two (h l : Digit) : ℤ := (h.val : ℤ) * 2^BITS + l.val

theorem sub_2_spec (h1 l1 h2 l2 : Digit) : limb.sub_2 h1 l1 h2 l2 ⦃ r => two r.1 r.2 ≡ two h1 l1 - two h2 l2 [ZMOD ((2^BITS * 2^BITS : ℕ) : ℤ)] ⦄ := by
  unfold limb.sub_2 two
  have e := overSub_eq l1 l2
  have b1 := digit_lt l1; have b2 := digit_lt l2; have b3 := digit_lt h1; have b4 := digit_lt h2
  have sz : UScalar.size DIGIT = 2^BITS := digit_size
  generalize overSub l1 l2 = p at e ⊢
  obtain ⟨l, c⟩ := p
  have cv : (ofBool c).val = if c = true then 1 else 0 := by cases c <;> rfl
  dsimp only at e
  simp only [lift, bind_ok]
  refine (WP.spec_ok (wrapSub (wrapSub h1 h2) (ofBool c), l)).mpr ?_
  show ((wrapSub (wrapSub h1 h2) (ofBool c)).val : ℤ) * 2^BITS + l.val ≡ _ [ZMOD _]
  rw [wsub, wsub, cv]
  rw [Int.modEq_iff_dvd]
  split at e
  · obtain ⟨e1, rfl⟩ := e; rw [ite_eq_left rfl]
    by_cases g : h1.val < h2.val + 1
    · exact ⟨-1, by push_cast; omega⟩
    · exact ⟨0, by push_cast; omega⟩
  · obtain ⟨e1, rfl⟩ := e; rw [ite_eq_right (by simp)]
    by_cases g : h1.val < h2.val
    · exact ⟨-1, by push_cast; omega⟩
    · exact ⟨0, by push_cast; omega⟩

/-- The reciprocal of a normalized two-digit divisor: ⌊(B³ − 1) / d⌋ − B. -/
def IsReciprocal3 (d1 d0 v : Digit) : Prop := v.val + 2^BITS = (2^BITS * 2^BITS * 2^BITS - 1) / (d1.val * 2^BITS + d0.val)

theorem two_lt {a b : ℕ} (ha : a < 2^BITS) (hb : b < 2^BITS) : a * 2^BITS + b < 2^BITS * 2^BITS := by omega

/-- **`div_3by2`** divides three digits by a normalized two-digit number: the quotient and the remainder are exact. -/
theorem div_3by2_spec {u2 u1 u0 d1 d0 v : Digit} (hd : 2^(BITS-1) ≤ d1.val) (hu : u2.val * 2^BITS + u1.val < d1.val * 2^BITS + d0.val)
    (hv : IsReciprocal3 d1 d0 v) : limb.div_3by2 u2 u1 u0 d1 d0 v ⦃ r =>
      r.1.val * (d1.val * 2^BITS + d0.val) + (r.2.1.val * 2^BITS + r.2.2.val) = (u2.val * 2^BITS + u1.val) * 2^BITS + u0.val ∧
      r.2.1.val * 2^BITS + r.2.2.val < d1.val * 2^BITS + d0.val ⦄ := by
  unfold limb.div_3by2
  have b1 := digit_lt u1; have b0 := digit_lt u0; have b2 := digit_lt u2; have bd1 := digit_lt d1; have bd0 := digit_lt d0
  obtain ⟨d, hdd⟩ : ∃ d, d = d1.val * 2^BITS + d0.val := ⟨_, rfl⟩
  have hv : v.val + 2^BITS = (2^BITS * 2^BITS * 2^BITS - 1) / d := by rw [hdd]; exact hv
  rw [← hdd] at hu
  step with mul_wide_spec as ⟨m0, m1, hm⟩
  step with add_2_spec as ⟨q, q0, hs⟩
  rw [hm] at hs
  have hfit := DivDigit.sum_fits (B := 2^BITS) (by norm_num) hv hu
  rw [Nat.mod_eq_of_lt hfit] at hs
  simp only [lift, bind_ok]
  step with sub_2_spec as ⟨x1, x0, hx⟩
  step with mul_wide_spec as ⟨t0, t1, ht⟩
  step with sub_2_spec as ⟨y1, y0, hy⟩
  have by1 := digit_lt y1; have by0 := digit_lt y0; have bq := digit_lt q; have bq0 := digit_lt q0
  have n1 : 2^BITS ≤ d := by
    have : 1 * 2^BITS ≤ d1.val * 2^BITS := Nat.mul_le_mul_right _ (by omega)
    omega
  have n2 : 2^BITS * 2^BITS ≤ 2 * d := by
    have : 2^BITS * 2^BITS ≤ 2 * d1.val * 2^BITS := Nat.mul_le_mul_right _ (by omega)
    rw [Nat.mul_assoc] at this; omega
  have n3 : d < 2^BITS * 2^BITS := by rw [hdd]; exact two_lt bd1 bd0
  have n4 := two_lt by1 by0
  -- The candidate remainder.
  have hR : ((y1.val * 2^BITS + y0.val : ℕ) : ℤ) ≡ ((u2.val : ℤ) * ((2^BITS : ℕ) : ℤ) + u1.val) * ((2^BITS : ℕ) : ℤ) + u0.val - (q.val + 1) * (d : ℤ)
      [ZMOD ((2^BITS * 2^BITS : ℕ) : ℤ)] := by
    have h1 : ((wrapSub u1 (wrapMul d1 q)).val : ℤ) ≡ (u1.val : ℤ) - d1.val * q.val [ZMOD ((2:ℤ)^BITS)] := by
      rw [wsub, wmul, wrap_sub]; push_cast; exact Int.mod_modEq _ _
    have e2 : ((2^BITS * 2^BITS : ℕ) : ℤ) = (2:ℤ)^BITS * 2^BITS := by norm_num
    rw [e2] at hx hy ⊢
    have ht' : two t1 t0 = (d0.val : ℤ) * q.val := by unfold two; exact_mod_cast ht
    rw [ht'] at hy
    have key := DivDigit.rest_congr (B := (2:ℤ)^BITS) (d1 := d1.val) (d0 := d0.val) (u2 := u2.val) (u1 := u1.val) (u0 := u0.val) (q := q.val) h1 hx hy
    unfold two at key
    rw [hdd]; push_cast; exact key
  have e := DivDigit.three_by_two (B := 2^BITS) (d := d) (v := v.val) (u2 := u2.val) (u1 := u1.val) (u0 := u0.val) (q := q.val) (q0 := q0.val)
    (R := y1.val * 2^BITS + y0.val) (by norm_num) n1 n2 n3 b1 b0 hu hv hs bq0 hR n4
  -- The program takes the same branches.
  have hq2 : (wrapAdd q ONE).val = (q.val + 1) % 2^BITS := wadd _ _
  generalize wrapAdd q ONE = q2 at hq2 ⊢
  have g1 : y1 ≥ q0 ↔ q0.val * 2^BITS ≤ y1.val * 2^BITS + y0.val := by
    rw [show (y1 ≥ q0) ↔ q0.val ≤ y1.val from UScalar.le_equiv _ _]; omega
  have hfirst : (if y1 ≥ q0 then do
        let (r14, r03) ← limb.add_2 y1 y0 d1 d0
        ok (r14, r03, wrapSub q2 ONE)
      else ok (y1, y0, q2) : Result (Digit × Digit × Digit)) ⦃ s =>
      s.1.val * 2^BITS + s.2.1.val = (if q0.val * 2^BITS ≤ y1.val * 2^BITS + y0.val then (y1.val * 2^BITS + y0.val + d) % (2^BITS * 2^BITS) else y1.val * 2^BITS + y0.val) ∧
      s.2.2.val = (if q0.val * 2^BITS ≤ y1.val * 2^BITS + y0.val then ((q.val + 1) % 2^BITS + (2^BITS - 1)) % 2^BITS else (q.val + 1) % 2^BITS) ⦄ := by
    by_cases g : q0.val * 2^BITS ≤ y1.val * 2^BITS + y0.val
    · simp only [ite_eq_left (g1.mpr g), ite_eq_left g]
      step with add_2_spec as ⟨r14, r03, hr⟩
      exact ⟨by rw [hr, hdd], by rw [wsub, hq2]; rfl⟩
    · simp only [ite_eq_right (mt g1.mp g), ite_eq_right g, WP.spec_ok]
      exact ⟨trivial, hq2⟩
  step with hfirst as ⟨s1, s0, q3, hS, hQ⟩
  have bs1 := digit_lt s1; have bs0 := digit_lt s0
  have n5 := two_lt bs1 bs0
  dsimp only at e
  rw [← hS, ← hQ] at e
  -- The second correction, in the three ways the program asks.
  have g2 : (s1 > d1 ∨ (s1 = d1 ∧ s0 ≥ d0)) ↔ d ≤ s1.val * 2^BITS + s0.val := by
    rw [show (s1 > d1) ↔ d1.val < s1.val from UScalar.lt_equiv _ _, show (s0 ≥ d0) ↔ d0.val ≤ s0.val from UScalar.le_equiv _ _,
      show (s1 = d1) ↔ s1.val = d1.val from ⟨fun h => by rw [h], fun h => UScalar.eq_of_val_eq h⟩]
    omega
  have hlast : d ≤ s1.val * 2^BITS + s0.val → (do
        let (r14, r03) ← limb.sub_2 s1 s0 d1 d0
        ok (wrapAdd q3 ONE, r14, r03) : Result (Digit × Digit × Digit)) ⦃ r =>
      r.1.val * d + (r.2.1.val * 2^BITS + r.2.2.val) = (u2.val * 2^BITS + u1.val) * 2^BITS + u0.val ∧ r.2.1.val * 2^BITS + r.2.2.val < d ⦄ := by
    intro g
    rw [ite_eq_left g, ite_eq_left g] at e
    step with sub_2_spec as ⟨r14, r03, hr⟩
    have br1 := digit_lt r14; have br0 := digit_lt r03
    have n6 := two_lt br1 br0
    -- The difference does not wrap.
    have hval : r14.val * 2^BITS + r03.val = s1.val * 2^BITS + s0.val - d := by
      have h1 : two s1 s0 - two d1 d0 = ((s1.val * 2^BITS + s0.val - d : ℕ) : ℤ) := by
        unfold two; rw [Nat.cast_sub g, hdd]; push_cast; ring
      have h2 : two r14 r03 = ((r14.val * 2^BITS + r03.val : ℕ) : ℤ) := by unfold two; push_cast; rfl
      rw [h1, h2] at hr
      have h3 := (Int.natCast_modEq_iff.mp hr)
      have h4 : s1.val * 2^BITS + s0.val - d < 2^BITS * 2^BITS := lt_of_le_of_lt (Nat.sub_le _ _) n5
      exact Nat.ModEq.eq_of_lt_of_lt h3 n6 h4
    rw [hval, wadd]; exact e
  have hstay : ¬ d ≤ s1.val * 2^BITS + s0.val →
      q3.val * d + (s1.val * 2^BITS + s0.val) = (u2.val * 2^BITS + u1.val) * 2^BITS + u0.val ∧ s1.val * 2^BITS + s0.val < d := by
    intro g; rw [ite_eq_right g, ite_eq_right g] at e; exact e
  rw [← hdd]
  split
  · next h => exact hlast (g2.mp (Or.inl h))
  · next h =>
    split
    · next h' =>
      split
      · next h'' => exact hlast (g2.mp (Or.inr ⟨h', h''⟩))
      · next h'' =>
        rw [WP.spec_ok]
        exact hstay (mt g2.mpr (by rintro (h1 | h1); exacts [h h1, h'' h1.2]))
    · next h' =>
      rw [WP.spec_ok]
      exact hstay (mt g2.mpr (by rintro (h1 | h1); exacts [h h1, h' h1.1]))

theorem down {v : Digit} (h : 1 ≤ v.val) : (wrapSub v ONE).val = v.val - 1 := by
  have := digit_lt v
  rw [wsub, show (ONE).val = 1 from rfl]; omega

/-- **`reciprocal_3by2`** is the reciprocal of a normalized two-digit divisor. -/
theorem reciprocal_3by2_spec {d1 d0 : Digit} (hd : 2^(BITS-1) ≤ d1.val) : limb.reciprocal_3by2 d1 d0 ⦃ v => IsReciprocal3 d1 d0 v ⦄ := by
  unfold limb.reciprocal_3by2
  have b1 := digit_lt d1; have b0 := digit_lt d0
  have ge : ∀ x y : Digit, (x ≥ y) ↔ y.val ≤ x.val := fun _ _ => UScalar.le_equiv _ _
  have lt : ∀ x y : Digit, (x < y) ↔ x.val < y.val := fun _ _ => UScalar.lt_equiv _ _
  step with (reciprocal_word_spec hd) as ⟨v, hv⟩
  have hv : v.val + 2^BITS = (2^BITS * 2^BITS - 1) / d1.val := by rw [show (2:ℕ)^BITS * 2^BITS = 2^(2*BITS) by rw [← pow_add]]; exact hv
  have m := DivDigit.middle_stage (B := 2^BITS) (by omega) b1 b0 hv
  simp only [lift, bind_ok]
  have hp : (wrapAdd (wrapMul d1 v) d0).val = (d1.val * v.val % 2^BITS + d0.val) % 2^BITS := by rw [wadd, wmul]
  generalize wrapAdd (wrapMul d1 v) d0 = p at hp ⊢
  dsimp only at m
  rw [← hp] at m
  obtain ⟨m1, m2, m3⟩ := m
  -- The first stage.
  have first : (if p < d0 then do
        let (v3, p2) ← (if p ≥ d1 then ok (wrapSub (wrapSub v ONE) ONE, wrapSub p d1)
          else ok (wrapSub v ONE, p) : Result (Digit × Digit))
        ok (v3, wrapSub p2 d1)
      else ok (v, p) : Result (Digit × Digit)) ⦃ r => DivDigit.Middle (2^BITS) d1.val d0.val r.1.val r.2.val ⦄ := by
    split
    · next h =>
      have h := (lt _ _).mp h
      split
      · next h' =>
        have h' := (ge _ _).mp h'
        obtain ⟨g1, g2⟩ := m3 h h'
        have d1' := down (v := v) (by omega)
        have d2' := down (v := wrapSub v ONE) (by omega)
        rw [bind_ok]
        refine (WP.spec_ok _).mpr ?_
        show DivDigit.Middle _ _ _ (wrapSub (wrapSub v ONE) ONE).val
          (wrapSub (wrapSub p d1) d1).val
        have hs : (wrapSub p d1).val = p.val - d1.val := by have := digit_lt p; rw [wsub]; omega
        rw [d2', d1', wsub, hs, show v.val - 1 - 1 = v.val - 2 by omega]; exact g2
      · next h' =>
        have h' := mt (ge _ _).mpr h'
        obtain ⟨g1, g2⟩ := m2 h h'
        rw [bind_ok]
        refine (WP.spec_ok _).mpr ?_
        show DivDigit.Middle _ _ _ (wrapSub v ONE).val (wrapSub p d1).val
        rw [down g1, wsub]; exact g2
    · next h => rw [WP.spec_ok]; exact m1 (mt (lt _ _).mpr h)
  step with first as ⟨w, q, hw⟩
  -- The second stage.
  step with mul_wide_spec as ⟨t0, t1, ht⟩
  have l := DivDigit.low_stage (B := 2^BITS) (d1 := d1.val) (d0 := d0.val) (by omega) b1 b0 hw (t1 := t1.val) (t0 := t0.val)
    (by rw [Nat.mul_comm, ← ht]) (digit_lt t0)
  have hq : (wrapAdd q t1).val = (q.val + t1.val) % 2^BITS := wadd _ _
  generalize wrapAdd q t1 = q2 at hq ⊢
  dsimp only at l
  rw [← hq] at l
  obtain ⟨l1, l2, l3⟩ := l
  have bq := digit_lt q2; have bt := digit_lt t0
  have gd : (q2 > d1 ∨ (q2 = d1 ∧ t0 ≥ d0)) ↔ d1.val * 2^BITS + d0.val ≤ q2.val * 2^BITS + t0.val := by
    rw [show (q2 > d1) ↔ d1.val < q2.val from UScalar.lt_equiv _ _, ge,
      show (q2 = d1) ↔ q2.val = d1.val from ⟨fun h => by rw [h], fun h => UScalar.eq_of_val_eq h⟩]
    omega
  have two : q2 < t1 → d1.val * 2^BITS + d0.val ≤ q2.val * 2^BITS + t0.val →
      IsReciprocal3 d1 d0 (wrapSub (wrapSub w ONE) ONE) := by
    intro h h'
    obtain ⟨g1, g2⟩ := l3 ((lt _ _).mp h) h'
    have d1' := down (v := w) (by omega)
    have d2' := down (v := wrapSub w ONE) (by omega)
    show _ + 2^BITS = _
    rw [d2', d1', show w.val - 1 - 1 = w.val - 2 by omega]; exact g2
  have one : q2 < t1 → ¬ d1.val * 2^BITS + d0.val ≤ q2.val * 2^BITS + t0.val → IsReciprocal3 d1 d0 (wrapSub w ONE) := by
    intro h h'
    obtain ⟨g1, g2⟩ := l2 ((lt _ _).mp h) h'
    show _ + 2^BITS = _
    rw [down g1]; exact g2
  split
  · next h =>
    split
    · next h' => rw [WP.spec_ok]; exact two h (gd.mp (Or.inl h'))
    · next h' =>
      split
      · next h2 =>
        split
        · next h3 => rw [WP.spec_ok]; exact two h (gd.mp (Or.inr ⟨h2, h3⟩))
        · next h3 => rw [WP.spec_ok]; exact one h (mt gd.mpr (by rintro (g | g); exacts [h' g, h3 g.2]))
      · next h2 => rw [WP.spec_ok]; exact one h (mt gd.mpr (by rintro (g | g); exacts [h' g, h2 g.1]))
  · next h => rw [WP.spec_ok]; exact l1 (mt (lt _ _).mpr h)

/-! ### A multiple of the divisor, subtracted in place -/

theorem width : UScalarTy.numBits DIGIT = BITS := rfl

/-- Subtracting a digit and a borrow of at most 1. -/
theorem sub_borrow_spec (a b c : Digit) (hc : c.val ≤ 1) : limb.sub_borrow a b c ⦃ r =>
    r.1.val + b.val + c.val = a.val + 2^BITS * r.2.val ∧ r.2.val ≤ 1 ⦄ := by
  unfold limb.sub_borrow
  have h1 := overSub_eq a b
  have h2 := overSub_eq (overSub a b).1 c
  have ha := digit_lt a; have hb := digit_lt b
  simp only [digit_size] at h1 h2
  have cv : ∀ x : Bool, (ofBool x).val = if x = true then 1 else 0 := by intro x; cases x <;> rfl
  have key : (overSub (overSub a b).1 c).1.val + b.val + c.val = a.val + 2^BITS * (ofBool ((overSub a b).2 || (overSub (overSub a b).1 c).2)).val ∧
      (ofBool ((overSub a b).2 || (overSub (overSub a b).1 c).2)).val ≤ 1 := by
    rw [cv]
    generalize overSub a b = p at h1 h2 ⊢
    obtain ⟨s1, c1⟩ := p
    dsimp only at h1 h2 ⊢
    generalize overSub s1 c = p at h2 ⊢
    obtain ⟨s2, c2⟩ := p
    dsimp only at h2 ⊢
    by_cases g1 : a.val < b.val <;> by_cases g2 : s1.val < c.val
    · rw [ite_eq_left g1] at h1; rw [ite_eq_left g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; exfalso; omega
    · rw [ite_eq_left g1] at h1; rw [ite_eq_right g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_false, ↓reduceIte]; omega
    · rw [ite_eq_right g1] at h1; rw [ite_eq_left g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_true, ↓reduceIte]; omega
    · rw [ite_eq_right g1] at h1; rw [ite_eq_right g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_self, Bool.false_eq_true, ↓reduceIte]; omega
  simp only [lift, bind_ok]
  exact (WP.spec_ok ((overSub (overSub a b).1 c).1, ofBool ((overSub a b).2 || (overSub (overSub a b).1 c).2))).mpr key

/-- One digit of the subtraction, as numbers: P is the weight of the digit. -/
theorem sub_step {B P W W' D m w d lo hi carry borrow diff b : ℕ} (h : W' + D * m = W + P * (carry + borrow))
    (h1 : lo + hi * B = d * m + carry) (h2 : diff + lo + borrow = w + B * b) :
    W' + P * diff + (D + P * d) * m = W + P * w + B * P * (hi + b) := by
  zify at h h1 h2 ⊢
  linear_combination h - (P:ℤ) * h1 + (P:ℤ) * h2

/-- The loop of `submul`: the digits of d·m, subtracted from the lowest digits of w. -/
theorem submul_low (w d : Slice Digit) (m : Digit) (n : Usize) (hn : n.val = d.val.length) (hw : d.val.length ≤ w.val.length) :
    nat.div.submul_loop { start := 0#usize, «end» := n } w d m ZERO ZERO ⦃ r =>
      r.1.val.length = w.val.length ∧ r.1.val.drop d.val.length = w.val.drop d.val.length ∧ r.2.2.val ≤ 1 ∧
      num (r.1.val.take d.val.length) + num d.val * m.val = num (w.val.take d.val.length) + 2^(BITS * d.val.length) * (r.2.1.val + r.2.2.val) ⦄ := by
  unfold nat.div.submul_loop
  apply loop.spec_decr_nat (measure := fun (it, _, _, _) => d.val.length - it.start.val)
    (inv := fun (it, r, c, b) => it.end.val = d.val.length ∧ it.start.val ≤ d.val.length ∧ r.val.length = w.val.length ∧
      r.val.drop it.start.val = w.val.drop it.start.val ∧ b.val ≤ 1 ∧
      num (r.val.take it.start.val) + num (d.val.take it.start.val) * m.val =
        num (w.val.take it.start.val) + 2^(BITS * it.start.val) * (c.val + b.val))
  · rintro ⟨it, r, c, b⟩ ⟨h1, h2, h3, h4, h5, h6⟩
    unfold nat.div.submul_loop.body
    simp only at h1 h2 h3 h4 h5 h6 ⊢
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < d.val.length := by omega
      have hiw : it.start.val < w.val.length := by omega
      have hir : it.start.val < r.val.length := by omega
      simp only
      step as ⟨x, hx⟩
      step with (mul_add2_spec x m c ZERO) as ⟨lo, hi', hlo⟩
      step as ⟨y, hy⟩
      step with (sub_borrow_spec y lo b h5) as ⟨diff, b', hdiff, hb'⟩
      step as ⟨r', hr'⟩
      have hx : x.val = d.val[it.start.val].val := by rw [hx]
      have hyw : y.val = w.val[it.start.val].val := by
        have e := congrArg List.head? h4
        rw [List.head?_drop, List.head?_drop, List.getElem?_eq_getElem hir, List.getElem?_eq_getElem hiw] at e
        rw [hy]; exact congrArg UScalar.val (Option.some.inj e)
      have hrv : r'.val = r.val.set it.start.val diff := by rw [hr']; simp
      have hlo : lo.val + hi'.val * 2^BITS = d.val[it.start.val].val * m.val + c.val := by rw [hlo, hx]; simp
      refine ⟨by rw [he]; exact h1, by omega, by rw [hrv, List.length_set]; exact h3, ?_, hb', ?_, by omega⟩
      · rw [hrv, hs, List.drop_set_of_lt (by omega)]
        rw [← List.drop_drop, h4, List.drop_drop]
      · rw [hrv, hs, take_set _ _ _ hir, num_append, num_take_succ, num_take_succ, dite_eq_left hi, dite_eq_left hiw, width, List.length_take,
          Nat.min_eq_left hir.le, show num [diff] = diff.val by simp, show BITS * (it.start.val + 1) = BITS + BITS * it.start.val by ring, pow_add]
        rw [hyw] at hdiff
        exact sub_step h6 hlo hdiff
    · obtain ⟨rfl, hs⟩ := ho
      have e : it.start.val = d.val.length := by omega
      simp only [WP.spec_ok]
      rw [e] at h4 h6
      rw [List.take_length] at h6
      exact ⟨h3, h4, h5, h6⟩
  · refine ⟨hn, Nat.zero_le _, rfl, rfl, by simp, by simp⟩

/-- **`submul`:** w − d·m on one digit more than d has; the borrow says whether that is below 0, and then the digits are
those of w − d·m + B^(n+1). -/
theorem submul_spec (w d : Slice Digit) (m : Digit) (hw : w.val.length = d.val.length + 1) :
    nat.div.submul w d m ⦃ r => r.2.val.length = w.val.length ∧ r.1.val ≤ 1 ∧
      num r.2.val + num d.val * m.val = num w.val + 2^(BITS * w.val.length) * r.1.val ⦄ := by
  unfold nat.div.submul
  have hlen : (Slice.len d).val = d.val.length := by simp
  generalize Slice.len d = n at hlen ⊢
  dsimp only
  step with (submul_low w d m n hlen (by omega)) as ⟨w1, c, b, h1, h2, h3, h4⟩
  have hn1 : n.val < w1.val.length := by omega
  have hnw : d.val.length < w.val.length := by omega
  step as ⟨y, hy⟩
  step with (sub_borrow_spec y c b h3) as ⟨diff, b1, hdiff, hb1⟩
  step as ⟨w2, hw2⟩
  have hyw : y.val = w.val[d.val.length].val := by
    have e := congrArg List.head? h2
    rw [List.head?_drop, List.head?_drop, List.getElem?_eq_getElem (by omega), List.getElem?_eq_getElem hnw] at e
    rw [hy]; simp only [hlen]; exact congrArg UScalar.val (Option.some.inj e)
  have hw2 : w2.val = w1.val.set d.val.length diff := by rw [hw2]; simp [hlen]
  have hlw : w2.val.length = w.val.length := by rw [hw2, List.length_set]; exact h1
  refine ⟨hlw, hb1, ?_⟩
  have e1 : num w2.val = num (w1.val.take d.val.length) + 2^(BITS * d.val.length) * diff.val := by
    rw [show w2.val = w2.val.take (d.val.length + 1) by rw [List.take_of_length_le (by omega)], hw2,
      take_set _ _ _ (by omega), num_append, width, List.length_take, Nat.min_eq_left (by omega), show num [diff] = diff.val by simp]
  have e2 : num w.val = num (w.val.take d.val.length) + 2^(BITS * d.val.length) * y.val := by
    conv_lhs => rw [show w.val = w.val.take (d.val.length + 1) by rw [List.take_of_length_le (by omega)]]
    rw [num_take_succ, dite_eq_left hnw, width, hyw]
  have e3 := sub_step (B := 2^BITS) (d := 0) (lo := c.val) (hi := 0) h4 (by simp) hdiff
  rw [Nat.mul_zero, Nat.add_zero, Nat.zero_add] at e3
  rw [e1, e2, hw, show BITS * (d.val.length + 1) = BITS + BITS * d.val.length by ring, pow_add]
  exact e3

end Div64
