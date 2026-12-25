-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `BigInt`'s own division (`crates/rezanova-bigint/src/division.rs`), with 64-bit digits: two signs, and the digits divided
(step B2). -/
import Aeneas
import Mathlib.Tactic
import Proofs.DivWhole64
import Proofs.Signed64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Nat64

set_option maxRecDepth 4096

namespace BigInt64
-- <digit size>
local notation "BITS" => 64
-- </digit size>

/-- Such a division is short in digits too. -/
theorem short_digits {a b : Slice Digit} {x y : ℤ} (ha : Clean a.val) (hb : Clean b.val) (hx : num a.val = x.natAbs) (hy : num b.val = y.natAbs)
    (h : ShortDivision x y) : DivWhole64.Short a.length b.length := by
  have hlimit : rezanova_bigint.nat.thresholds.set.DIV_BZ.val = 95 := by unfold rezanova_bigint.nat.thresholds.set.DIV_BZ; rfl
  have long : ∀ {l : Slice Digit} {z : ℤ}, Clean l.val → num l.val = z.natAbs → l.length ≤ (bits z + (BITS - 1)) / BITS ∧ bits z ≤ BITS * l.length := by
    intro l z hc hz
    constructor
    · refine clean_length hc ?_
      rw [hz, width]
      exact (lt_two_pow_bits z).trans_le (Nat.pow_le_pow_right (by norm_num) (by omega))
    · rw [bits_le, ← hz]; exact num_lt l.val
  obtain ⟨a1, a2⟩ := long ha hx
  obtain ⟨b1, b2⟩ := long hb hy
  unfold DivWhole64.Short
  rw [hlimit]
  unfold ShortDivision at h
  omega

/-! ### Signs -/

theorem tdiv_signs (x y : ℤ) : signedNat (decide (x < 0) != decide (y < 0)) (x.natAbs / y.natAbs) = Int.tdiv x y := by
  unfold signedNat
  rcases lt_or_ge x 0 with hx | hx <;> rcases lt_or_ge y 0 with hy | hy
  · have ex : x = -(x.natAbs : ℤ) := by omega
    have ey : y = -(y.natAbs : ℤ) := by omega
    conv_rhs => rw [ex, ey, Int.neg_tdiv, Int.tdiv_neg, neg_neg, ← Int.ofNat_tdiv]
    simp [hx, hy]
  · have ex : x = -(x.natAbs : ℤ) := by omega
    have ey : y = (y.natAbs : ℤ) := by omega
    conv_rhs => rw [ex, ey, Int.neg_tdiv, ← Int.ofNat_tdiv]
    simp [hx, hy]
  · have ex : x = (x.natAbs : ℤ) := by omega
    have ey : y = -(y.natAbs : ℤ) := by omega
    conv_rhs => rw [ex, ey, Int.tdiv_neg, ← Int.ofNat_tdiv]
    simp [hx, hy]
  · have ex : x = (x.natAbs : ℤ) := by omega
    have ey : y = (y.natAbs : ℤ) := by omega
    conv_rhs => rw [ex, ey, ← Int.ofNat_tdiv]
    simp [not_lt.mpr hx, not_lt.mpr hy]

theorem tmod_sign (x y : ℤ) : signedNat (decide (x < 0)) (x.natAbs % y.natAbs) = Int.tmod x y := by
  have key : ∀ m : ℕ, ((m % y.natAbs : ℕ) : ℤ) = Int.tmod m y := fun m => by
    rcases lt_or_ge y 0 with hy | hy
    · have ey : y = -(y.natAbs : ℤ) := by omega
      conv_rhs => rw [ey, Int.tmod_neg, ← Int.ofNat_tmod]
    · have ey : y = (y.natAbs : ℤ) := by omega
      conv_rhs => rw [ey, ← Int.ofNat_tmod]
  unfold signedNat
  rw [key]
  rcases lt_or_ge x 0 with hx | hx
  · have ex : x = -(x.natAbs : ℤ) := by omega
    conv_rhs => rw [ex, Int.neg_tmod]
    simp [hx]
  · have ex : x = (x.natAbs : ℤ) := by omega
    conv_rhs => rw [ex]
    simp [hx]

theorem is_one_fact {x : Big} (h : Fine x) : rezanova_bigint.repr.BigInt.is_one x = ok (decide (val x = 1)) := by
  unfold rezanova_bigint.repr.BigInt.is_one
  cases x with
  | Small v =>
    dsimp only
    split
    · rfl
    · next h1 =>
      have : ¬ v.val = 1 := fun h' => h1 (IScalar.eq_of_val_eq h')
      simp [val, this]
  | Large neg mag =>
    have h1 := large_pos h
    have : ¬ val (rezanova_bigint.repr.Repr.Large neg mag) = 1 := by
      show ¬ (if neg then -(num mag.val : ℤ) else num mag.val) = 1
      split <;> omega
    simp [this]

theorem ok_inj {α : Type} {a b : α} (h : (ok a : Result α) = ok b) : a = b := by simpa using h

theorem i64_div (x y : I64) : match I64.checked_div x y with
    | some q => q.val = Int.tdiv x.val y.val
    | none => True := by
  have h := core.num.checked_div_IScalar_bv_spec x y
  rw [show I64.checked_div x y = core.num.checked_div_IScalar x y from rfl]
  generalize core.num.checked_div_IScalar x y = o at h ⊢
  cases o with
  | none => trivial
  | some q => exact h.2.2.1

/-- The multiple of the divisor lies between 0 and the dividend. -/
theorem small_remainder (v w : I64) : Int.tdiv v.val w.val * w.val + Int.tmod v.val w.val = v.val ∧
    (v.val < 0 → v.val ≤ Int.tdiv v.val w.val * w.val ∧ Int.tdiv v.val w.val * w.val ≤ 0) ∧
    (0 ≤ v.val → 0 ≤ Int.tdiv v.val w.val * w.val ∧ Int.tdiv v.val w.val * w.val ≤ v.val) := by
  have h1 := Int.tdiv_mul_add_tmod v.val w.val
  have h2 := tmod_sign v.val w.val
  have h3 := Nat.mod_le v.val.natAbs w.val.natAbs
  unfold signedNat at h2
  refine ⟨h1, fun h => ?_, fun h => ?_⟩
  · simp only [h, decide_true, ↓reduceIte] at h2; omega
  · simp only [not_lt.mpr h, decide_false, Bool.false_eq_true, ↓reduceIte] at h2; omega

/-! ### Quotient and remainder -/

/-- **`BigInt`'s division is exact:** the quotient rounded toward zero, and its remainder. For a short divisor or a short
quotient without any assumption. -/
theorem quotient_and_remainder_fact {x y : Big} (hx : Fine x) (hy : Fine y) (bx : bits (val x) ≤ 2^30) (h0 : val y ≠ 0)
    (hs : DivWhole64.Covered (ShortDivision (val x) (val y))) :
    ∃ q r, integer64.integers.quotient_and_remainder x y = ok (some (q, r)) ∧ Fine q ∧ Fine r ∧
      val q = Int.tdiv (val x) (val y) ∧ val r = Int.tmod (val x) (val y) := by
  suffices h : integer64.integers.quotient_and_remainder x y ⦃ o => ∃ q r, o = some (q, r) ∧ Fine q ∧ Fine r ∧
      val q = Int.tdiv (val x) (val y) ∧ val r = Int.tmod (val x) (val y) ⦄ by
    obtain ⟨o, h1, q, r, h2, h3⟩ := of_spec h
    exact ⟨q, r, by rw [h1, h2], h3⟩
  obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec hx
  obtain ⟨m', s', q1, q2, q3, q4, q5⟩ := parts_spec hy
  have hzy : rezanova_bigint.repr.BigInt.is_zero y = ok (decide (val y = 0)) := is_zero_fact hy
  have hcx : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x := clone_fact x
  obtain ⟨z, z0, z1, z2⟩ := zero_fact
  have z0 : rezanova_bigint.repr.BigInt.ZERO = z := by
    have : integer64.integers.zero = ok rezanova_bigint.repr.BigInt.ZERO := rfl
    rw [z0] at this; exact (ok_inj this).symm
  have by_parts : (do
      let b2 ← rezanova_bigint.repr.BigInt.is_one y
      if b2 then do
        let bi ← rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x
        ok (some (bi, rezanova_bigint.repr.BigInt.ZERO))
      else do
        let (an, m) ← rezanova_bigint.repr.BigInt.parts x
        let (bn, m1) ← rezanova_bigint.repr.BigInt.parts y
        let s ← rezanova_bigint.repr.Mag.slice m
        let s1 ← rezanova_bigint.repr.Mag.slice m1
        let (q, r) ← rezanova_bigint.nat.div.div_rem s s1
        let bi ← rezanova_bigint.repr.BigInt.from_parts (an != bn) q
        let bi1 ← rezanova_bigint.repr.BigInt.from_parts an r
        ok (some (bi, bi1)) : Result (Option (Big × Big))) ⦃ o => ∃ q r, o = some (q, r) ∧ Fine q ∧ Fine r ∧
      val q = Int.tdiv (val x) (val y) ∧ val r = Int.tmod (val x) (val y) ⦄ := by
    rw [is_one_fact hy, bind_ok]
    by_cases y1 : val y = 1
    · rw [ite_eq_left (by simp [y1]), hcx, bind_ok, WP.spec_ok, z0]
      exact ⟨x, z, rfl, hx, z1, by rw [y1, Int.tdiv_one], by rw [y1, Int.tmod_one, z2]⟩
    rw [ite_eq_right (by simp [y1]), p1, bind_ok]
    change Bind.bind (rezanova_bigint.repr.BigInt.parts y) _ ⦃ _ ⦄
    rw [q1, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m) _ ⦃ _ ⦄
    rw [p2, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m') _ ⦃ _ ⦄
    rw [q2, Aeneas.Std.bind_tc_ok]
    have hbs : bits (num s.val : ℤ) ≤ 2^30 + 1 := by rw [p3, bits_natAbs]; omega
    step with (DivWhole64.div_rem_spec s s' p4 q4 (by rw [q3]; omega) p5 (Or.imp_left (short_digits p4 q4 p3 q3) hs)) as ⟨q, r, hd⟩
    obtain ⟨d1, d2, d3, d4⟩ := hd
    step with (from_parts_short (decide (val x < 0) != decide (val y < 0)) q d3 (bits_mono hbs (Nat.div_le_self _ _))) as ⟨w, w1, w2⟩
    step with (from_parts_short (decide (val x < 0)) r d4 (bits_mono hbs (Nat.mod_le _ _))) as ⟨u, u1, u2⟩
    exact ⟨w, u, rfl, w1, u1, by rw [w2, p3, q3, tdiv_signs], by rw [u2, p3, q3, tmod_sign]⟩
  unfold integer64.integers.quotient_and_remainder rezanova_bigint.division.BigInt.checked_div_rem_trunc
  rw [hzy, bind_ok, ite_eq_right (by simp [h0])]
  cases x with
  | Large neg mag => cases y <;> simpa [rezanova_bigint.repr.BigInt.small] using by_parts
  | Small v =>
    cases y with
    | Large neg mag => simpa [rezanova_bigint.repr.BigInt.small] using by_parts
    | Small w =>
      simp only [rezanova_bigint.repr.BigInt.small, bind_ok, lift]
      split
      · next h1 =>
        have h1 : w.val = 1 := by rw [h1]; rfl
        obtain ⟨k, k0, k1, k2⟩ := from_i64_fact v
        rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from v = ok k from k0, bind_ok, WP.spec_ok, z0]
        have hw : val (rezanova_bigint.repr.Repr.Small w) = 1 := h1
        exact ⟨k, z, rfl, k1, z1, by rw [hw, Int.tdiv_one, k2]; rfl, by rw [hw, Int.tmod_one, z2]⟩
      · have hc := i64_div v w
        generalize I64.checked_div v w = o at hc ⊢
        cases o with
        | none => exact by_parts
        | some r =>
          have hc : r.val = Int.tdiv v.val w.val := hc
          have hsum := small_remainder v w
          have hv := i64_range v
          obtain ⟨k, k0, k1, k2⟩ := from_i64_fact r
          dsimp only
          rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from r = ok k from k0, bind_ok]
          rw [← hc] at hsum
          step as ⟨i, hi⟩
          step as ⟨i1, hi1⟩
          obtain ⟨n, n0, n1, n2⟩ := from_i64_fact i1
          rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from i1 = ok n from n0, bind_ok, WP.spec_ok]
          refine ⟨k, n, rfl, k1, n1, by rw [k2, hc]; rfl, ?_⟩
          rw [n2, hi1, hi]
          show _ = Int.tmod v.val w.val
          omega

/-! ### The quotient and the side of the exact value -/

/-- On which side of the quotient the exact fraction lies: none without a remainder, otherwise away from zero. -/
theorem side (x y : ℤ) (h0 : y ≠ 0) : compare ((x : ℚ) / y) (Int.tdiv x y : ℤ) =
    if Int.tmod x y = 0 then .eq else if (decide (x < 0) != decide (y < 0)) then .lt else .gt := by
  have hy : (y : ℚ) ≠ 0 := by exact_mod_cast h0
  have e : (x : ℚ) / y - (Int.tdiv x y : ℤ) = (Int.tmod x y : ℤ) / y := by
    have h := congrArg (Int.cast : ℤ → ℚ) (Int.tdiv_mul_add_tmod x y)
    push_cast at h ⊢
    field_simp
    linarith
  have hr := tmod_sign x y
  unfold signedNat at hr
  split
  · next h =>
    rw [h, Int.cast_zero, zero_div] at e
    exact compare_eq_iff_eq.mpr (by linarith)
  · next h =>
    split
    · next hs =>
      apply compare_lt_iff_lt.mpr
      have : ((Int.tmod x y : ℤ) : ℚ) / y < 0 := by
        rcases lt_or_ge x 0 with hx | hx <;> rcases lt_or_ge y 0 with hy' | hy'
        · simp [hx, hy'] at hs
        · simp only [hx, decide_true, ↓reduceIte] at hr
          exact div_neg_of_neg_of_pos (by exact_mod_cast (by omega : Int.tmod x y < 0)) (by exact_mod_cast (by omega : 0 < y))
        · simp only [not_lt.mpr hx, decide_false, Bool.false_eq_true, ↓reduceIte] at hr
          exact div_neg_of_pos_of_neg (by exact_mod_cast (by omega : 0 < Int.tmod x y)) (by exact_mod_cast hy')
        · simp [not_lt.mpr hx, not_lt.mpr hy'] at hs
      linarith
    · next hs =>
      apply compare_gt_iff_gt.mpr
      have : 0 < ((Int.tmod x y : ℤ) : ℚ) / y := by
        rcases lt_or_ge x 0 with hx | hx <;> rcases lt_or_ge y 0 with hy' | hy'
        · simp only [hx, decide_true, ↓reduceIte] at hr
          exact div_pos_of_neg_of_neg (by exact_mod_cast (by omega : Int.tmod x y < 0)) (by exact_mod_cast hy')
        · simp [hx, not_lt.mpr hy'] at hs
        · simp [not_lt.mpr hx, hy'] at hs
        · simp only [not_lt.mpr hx, decide_false, Bool.false_eq_true, ↓reduceIte] at hr
          exact div_pos (by exact_mod_cast (by omega : 0 < Int.tmod x y)) (by exact_mod_cast (by omega : 0 < y))
      linarith

/-- **The quotient rounded toward zero, and how the exact fraction compares with it.** For a short divisor or a short quotient
without any assumption. -/
theorem quotient_fact {x y : Big} (hx : Fine x) (hy : Fine y) (bx : bits (val x) ≤ 2^30) (h0 : val y ≠ 0)
    (hs : DivWhole64.Covered (ShortDivision (val x) (val y))) :
    ∃ q o, integer64.integers.quotient x y = ok (some (q, o)) ∧ Fine q ∧ val q = Int.tdiv (val x) (val y) ∧
      o = compare ((val x : ℚ) / val y) (val q) := by
  suffices h : integer64.integers.quotient x y ⦃ r => ∃ q o, r = some (q, o) ∧ Fine q ∧ val q = Int.tdiv (val x) (val y) ∧
      o = if Int.tmod (val x) (val y) = 0 then .eq else if (decide (val x < 0) != decide (val y < 0)) then .lt else .gt ⦄ by
    obtain ⟨r, h1, q, o, h2, h3, h4, h5⟩ := of_spec h
    exact ⟨q, o, by rw [h1, h2], h3, h4, by rw [h5, h4, side _ _ h0]⟩
  obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec hx
  obtain ⟨m', s', q1, q2, q3, q4, q5⟩ := parts_spec hy
  have hzy : rezanova_bigint.repr.BigInt.is_zero y = ok (decide (val y = 0)) := is_zero_fact hy
  have hcx : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x := clone_fact x
  have horder : (if (decide (val x < 0) != decide (val y < 0)) = true then ok Ordering.lt else ok Ordering.gt : Result Ordering) =
      ok (if (decide (val x < 0) != decide (val y < 0)) = true then Ordering.lt else Ordering.gt) := by split <;> rfl
  generalize hbeyond : (if (decide (val x < 0) != decide (val y < 0)) = true then Ordering.lt else Ordering.gt) = beyond at horder
  have by_parts : (do
      let b4 ← rezanova_bigint.repr.BigInt.is_one y
      if b4 then do
        let bi ← rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x
        ok (some (bi, Ordering.eq))
      else do
        let (an, m) ← rezanova_bigint.repr.BigInt.parts x
        let (bn, m1) ← rezanova_bigint.repr.BigInt.parts y
        let s ← rezanova_bigint.repr.Mag.slice m
        let s1 ← rezanova_bigint.repr.Mag.slice m1
        let (q, left) ← rezanova_bigint.nat.div.div_left s s1
        let order1 ← if left then ok beyond else ok Ordering.eq
        let bi ← rezanova_bigint.repr.BigInt.from_parts (an != bn) q
        ok (some (bi, order1)) : Result (Option (Big × Ordering))) ⦃ r => ∃ q o, r = some (q, o) ∧ Fine q ∧
      val q = Int.tdiv (val x) (val y) ∧ o = if Int.tmod (val x) (val y) = 0 then .eq else beyond ⦄ := by
    rw [is_one_fact hy, bind_ok]
    by_cases y1 : val y = 1
    · rw [ite_eq_left (by simp [y1]), hcx, bind_ok, WP.spec_ok]
      exact ⟨x, .eq, rfl, hx, by rw [y1, Int.tdiv_one], by rw [y1, Int.tmod_one]; rfl⟩
    rw [ite_eq_right (by simp [y1]), p1, bind_ok]
    change Bind.bind (rezanova_bigint.repr.BigInt.parts y) _ ⦃ _ ⦄
    rw [q1, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m) _ ⦃ _ ⦄
    rw [p2, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m') _ ⦃ _ ⦄
    rw [q2, Aeneas.Std.bind_tc_ok]
    have hbs : bits (num s.val : ℤ) ≤ 2^30 + 1 := by rw [p3, bits_natAbs]; omega
    step with (DivWhole64.div_left_spec s s' p4 q4 (by rw [q3]; omega) p5 (Or.imp_left (short_digits p4 q4 p3 q3) hs)) as ⟨q, left, hd⟩
    obtain ⟨d1, d2, d3⟩ := hd
    have hz : Int.tmod (val x) (val y) = 0 ↔ num s.val % num s'.val = 0 := by
      rw [← tmod_sign, ← p3, ← q3]; unfold signedNat; split <;> omega
    have hl : (if left = true then ok beyond else ok Ordering.eq : Result Ordering) =
        ok (if Int.tmod (val x) (val y) = 0 then Ordering.eq else beyond) := by
      have d3 : left = decide (num s.val % num s'.val ≠ 0) := d3
      rw [d3]
      by_cases h : num s.val % num s'.val = 0
      · simp [h, hz.mpr h]
      · have h' : ¬ Int.tmod (val x) (val y) = 0 := fun h' => h (hz.mp h')
        simp [h, h']
    rw [hl, bind_ok]
    step with (from_parts_short (decide (val x < 0) != decide (val y < 0)) q d2 (bits_mono hbs (Nat.div_le_self _ _))) as ⟨w, w1, w2⟩
    exact ⟨w, _, rfl, w1, by rw [w2, p3, q3, tdiv_signs], rfl⟩
  unfold integer64.integers.quotient rezanova_bigint.division.BigInt.checked_div_trunc_cmp
  rw [hzy, bind_ok, ite_eq_right (by simp [h0]), is_negative_eq x hx, bind_ok, is_negative_eq y hy, bind_ok, horder, bind_ok]
  cases x with
  | Large neg mag => cases y <;> simpa [rezanova_bigint.repr.BigInt.small] using by_parts
  | Small v =>
    cases y with
    | Large neg mag => simpa [rezanova_bigint.repr.BigInt.small] using by_parts
    | Small w =>
      simp only [rezanova_bigint.repr.BigInt.small, bind_ok, lift]
      have hc := i64_div v w
      generalize I64.checked_div v w = o at hc ⊢
      cases o with
      | none => exact by_parts
      | some r =>
        have hc : r.val = Int.tdiv v.val w.val := hc
        have hsum := small_remainder v w
        have hv := i64_range v
        obtain ⟨k, k0, k1, k2⟩ := from_i64_fact r
        dsimp only
        rw [← hc] at hsum
        step as ⟨i, hi⟩
        step as ⟨i1, hi1⟩
        have hz : i1 = 0#i64 ↔ Int.tmod v.val w.val = 0 := by
          constructor
          · intro h; rw [h] at hi1; simp at hi1; omega
          · intro h; exact IScalar.eq_of_val_eq (by rw [hi1, hi]; simp; omega)
        have hl : (if i1 = 0#i64 then ok Ordering.eq else ok beyond : Result Ordering) =
            ok (if Int.tmod v.val w.val = 0 then Ordering.eq else beyond) := by
          by_cases h : i1 = 0#i64
          · simp [h, hz.mp h]
          · have h' : ¬ Int.tmod v.val w.val = 0 := fun h' => h (hz.mpr h')
            simp [h, h']
        rw [hl, bind_ok, show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from r = ok k from k0, bind_ok, WP.spec_ok]
        exact ⟨k, _, rfl, k1, by rw [k2, hc]; rfl, rfl⟩

/-- Dividing by 0 gives nothing. -/
theorem quotient_zero (x : Big) {y : Big} (hy : Fine y) (h0 : val y = 0) :
    integer64.integers.quotient x y = ok none ∧ integer64.integers.quotient_and_remainder x y = ok none := by
  have hzy : rezanova_bigint.repr.BigInt.is_zero y = ok (decide (val y = 0)) := is_zero_fact hy
  unfold integer64.integers.quotient rezanova_bigint.division.BigInt.checked_div_trunc_cmp
  unfold integer64.integers.quotient_and_remainder rezanova_bigint.division.BigInt.checked_div_rem_trunc
  rw [hzy, bind_ok, bind_ok, ite_eq_left (by simp [h0]), ite_eq_left (by simp [h0])]
  exact ⟨rfl, rfl⟩

end BigInt64
