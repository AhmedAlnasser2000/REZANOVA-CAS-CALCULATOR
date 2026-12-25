-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `BigInt`'s own sum, negative and difference (`crates/rezanova-bigint/src/ops.rs`), with 64-bit digits: two signs, and the digits
added or subtracted (step B2 of the roadmap). -/
import Aeneas
import Mathlib.Tactic
import Proofs.BigInt64
import Proofs.Sub64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Nat64

set_option maxRecDepth 4096

namespace BigInt64
-- <digit size>
local notation "BITS" => 64
-- </digit size>

/-- ±n. -/
def signedNat (neg : Bool) (n : ℕ) : ℤ := if neg then -(n : ℤ) else n

/-- `from_parts` for a number of at most 2^30 + 1 bits. -/
theorem from_parts_short (neg : Bool) (v : alloc.vec.Vec Digit) {n : ℕ} (hn : num v.val = n) (hb : bits (n : ℤ) ≤ 2^30 + 1) :
    rezanova_bigint.repr.BigInt.from_parts neg v ⦃ r => Fine r ∧ val r = signedNat neg n ⦄ := by
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  have hlt := lt_two_pow_bits (n : ℤ)
  rw [Int.natAbs_natCast] at hlt
  -- Enough digits, by a number that stays a name: the power itself is too large to write down.
  obtain ⟨k, k1, k2⟩ : ∃ k : ℕ, 2^30 + 1 ≤ BITS * k ∧ k ≤ 2^26 := ⟨2^26, by norm_num, le_refl _⟩
  have := from_parts_spec neg v (n := k) (by rw [hn]; exact lt_of_lt_of_le hlt (Nat.pow_le_pow_right (by norm_num) (by omega)))
    (by omega) (by rw [hn]; omega)
  rw [hn] at this; exact this

/-- A smaller number has no more bits. -/
theorem bits_mono {m n k : ℕ} (h : bits (m : ℤ) ≤ k) (hn : n ≤ m) : bits (n : ℤ) ≤ k := by
  rw [bits_le, Int.natAbs_natCast] at h ⊢; omega

/-- **`add_signed`:** ±a ± b, from the signs and the digits. -/
theorem add_signed_spec (an bn : Bool) (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (la : a.length + 1 ≤ Usize.max) (lb : b.length + 1 ≤ Usize.max)
    (ba : bits (num a.val : ℤ) ≤ 2^30) (bb : bits (num b.val : ℤ) ≤ 2^30) :
    rezanova_bigint.ops.add_signed an a bn b ⦃ r => Fine r ∧ val r = signedNat an (num a.val) + signedNat bn (num b.val) ⦄ := by
  have hsum : bits ((num a.val + num b.val : ℕ) : ℤ) ≤ 2^30 + 1 := by push_cast; exact bits_add_le ba bb
  have hle : ∀ m n : ℕ, bits (m : ℤ) ≤ 2^30 → bits ((m - n : ℕ) : ℤ) ≤ 2^30 + 1 := fun m n h =>
    (bits_mono h (Nat.sub_le m n)).trans (Nat.le_succ _)
  unfold rezanova_bigint.ops.add_signed
  split
  · next h =>
    subst h
    step with (add_spec a b la lb) as ⟨v, hv, _⟩
    apply WP.spec_mono (from_parts_short an v hv hsum)
    rintro r ⟨r1, r2⟩
    refine ⟨r1, ?_⟩
    rw [r2]; unfold signedNat; split <;> push_cast <;> ring
  · next h =>
    step with (cmp_spec a b ha hb) as ⟨o, ho⟩
    -- Different signs: the larger digits minus the smaller ones, with the sign of the larger.
    have hsign : ∀ m n : ℕ, signedNat an m + signedNat bn n = if an then (n : ℤ) - m else m - n := by
      intro m n; unfold signedNat; cases an <;> cases bn <;> simp_all <;> ring
    rw [hsign]
    rcases lt_trichotomy (num a.val) (num b.val) with g | g | g
    · rw [compare_lt_iff_lt.mpr g] at ho
      subst ho
      dsimp only
      step with (sub_spec b a hb ha g.le) as ⟨v, hv, _⟩
      apply WP.spec_mono (from_parts_short bn v hv (hle _ _ bb))
      rintro r ⟨r1, r2⟩
      refine ⟨r1, ?_⟩
      rw [r2]; unfold signedNat; cases an <;> cases bn <;> simp_all <;> omega
    · rw [compare_eq_iff_eq.mpr g] at ho
      subst ho
      dsimp only
      rw [WP.spec_ok]
      exact ⟨by unfold rezanova_bigint.repr.BigInt.ZERO; trivial, by unfold rezanova_bigint.repr.BigInt.ZERO; rw [g]; simp; rfl⟩
    · rw [compare_gt_iff_gt.mpr g] at ho
      subst ho
      dsimp only
      step with (sub_spec a b ha hb g.le) as ⟨v, hv, _⟩
      apply WP.spec_mono (from_parts_short an v hv (hle _ _ ba))
      rintro r ⟨r1, r2⟩
      refine ⟨r1, ?_⟩
      rw [r2]; unfold signedNat; cases an <;> cases bn <;> simp_all <;> omega

theorem signedNat_abs (z : ℤ) : signedNat (decide (z < 0)) z.natAbs = z := sign_abs z

/-- **`BigInt`'s sum is exact,** up to 2^30 bits. -/
theorem sum_fact {x y : Big} (hx : Fine x) (hy : Fine y) (bx : bits (val x) ≤ 2^30) (hb : bits (val y) ≤ 2^30) :
    ∃ z, integer64.integers.sum x y = ok z ∧ Fine z ∧ val z = val x + val y := by
  apply of_spec
  obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec hx
  obtain ⟨m', s', q1, q2, q3, q4, q5⟩ := parts_spec hy
  have hzx : rezanova_bigint.repr.BigInt.is_zero x = ok (decide (val x = 0)) := is_zero_fact hx
  have hzy : rezanova_bigint.repr.BigInt.is_zero y = ok (decide (val y = 0)) := is_zero_fact hy
  have hcx : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x := clone_fact x
  have hcy : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone y = ok y := clone_fact y
  have by_parts : (do
      let b ← rezanova_bigint.repr.BigInt.is_zero y
      if b then rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x
      else do
        let b1 ← rezanova_bigint.repr.BigInt.is_zero x
        if b1 then rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone y
        else do
          let (an, m) ← rezanova_bigint.repr.BigInt.parts x
          let (bn, m1) ← rezanova_bigint.repr.BigInt.parts y
          let s ← rezanova_bigint.repr.Mag.slice m
          let s1 ← rezanova_bigint.repr.Mag.slice m1
          rezanova_bigint.ops.add_signed an s bn s1 : Result Big) ⦃ z => Fine z ∧ val z = val x + val y ⦄ := by
    rw [hzy, bind_ok]
    by_cases y0 : val y = 0
    · rw [ite_eq_left (by simp [y0]), hcx, WP.spec_ok]; exact ⟨hx, by rw [y0, add_zero]⟩
    rw [ite_eq_right (by simp [y0]), hzx, bind_ok]
    by_cases x0 : val x = 0
    · rw [ite_eq_left (by simp [x0]), hcy, WP.spec_ok]; exact ⟨hy, by rw [x0, zero_add]⟩
    rw [ite_eq_right (by simp [x0])]
    rw [p1, bind_ok]
    change Bind.bind (rezanova_bigint.repr.BigInt.parts y) _ ⦃ _ ⦄
    rw [q1, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m) _ ⦃ _ ⦄
    rw [p2, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m') _ ⦃ _ ⦄
    rw [q2, Aeneas.Std.bind_tc_ok]
    have h := add_signed_spec (decide (val x < 0)) (decide (val y < 0)) s s' p4 q4 (by omega) (by omega) (by rw [p3, bits_natAbs]; exact bx) (by rw [q3, bits_natAbs]; exact hb)
    rw [p3, q3, signedNat_abs, signedNat_abs] at h
    exact h
  unfold integer64.integers.sum Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add rezanova_bigint.ops.BigInt.add_ref
  cases x with
  | Large neg mag => cases y <;> simpa [rezanova_bigint.repr.BigInt.small] using by_parts
  | Small v =>
    cases y with
    | Large neg mag => simpa [rezanova_bigint.repr.BigInt.small] using by_parts
    | Small w =>
      simp only [rezanova_bigint.repr.BigInt.small, bind_ok, lift]
      have hc := core.num.checked_add_IScalar_bv_spec v w
      rw [show I64.checked_add v w = core.num.checked_add_IScalar v w from rfl]
      generalize core.num.checked_add_IScalar v w = o at hc ⊢
      cases o with
      | none => exact by_parts
      | some r =>
        obtain ⟨z, hz, z1, z2⟩ := from_i64_fact r
        dsimp only
        rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from r = ok z from hz, WP.spec_ok]
        exact ⟨z1, by rw [z2, hc.2.2.1]; rfl⟩

/-! ### The negative and the difference -/

/-- **A `u64` becomes the same number.** -/
theorem from_u64_spec (v : U64) : rezanova_bigint.repr.BigInt.Insts.CoreConvertFromU64.from v ⦃ r => Fine r ∧ val r = v.val ⦄ := by
  have hv : v.val < 2^64 := v.hBounds
  have hmax : (IScalar.hcast .U64 core.num.I64.MAX).val = 2^63 - 1 := by simp [core.num.I64.MAX, I64.rMax]
  unfold rezanova_bigint.repr.BigInt.Insts.CoreConvertFromU64.from
  simp only [lift, bind_ok]
  split
  · next h =>
    have h : v.val ≤ 2^63 - 1 := by have := (UScalar.le_equiv _ _).mp h; rwa [hmax] at this
    rw [WP.spec_ok]
    refine ⟨trivial, ?_⟩
    show (UScalar.hcast .I64 v).val = v.val
    rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp; omega
  · next h =>
    obtain ⟨⟨a, n⟩, hd, h1, h2, h3⟩ := of_spec (u64_digits_spec v)
    dsimp only at h1 h2 h3
    have ha : a.val.length = 2 := a.property
    obtain ⟨s, hs, hsv, hsl⟩ := of_spec (core.slice.index.SliceIndexRangeToUsizeSlice.index.step_spec { «end» := n } a.to_slice
      (by show n.val ≤ a.to_slice.val.length; simp; omega))
    have hsv : s.val = a.val.take n.val := by rw [hsv]; simp [List.slice]
    obtain ⟨w, hw, hwv⟩ := of_spec (alloc.slice.Slice.to_vec_spec CloneDigit s (fun x _ => clone_digit x))
    have hwv : w.val = s.val := by rw [hwv]; rfl
    rw [hd, bind_ok]
    change Bind.bind (core.slice.index.SliceIndexRangeToUsizeSlice.index _ _) _ ⦃ _ ⦄
    rw [show core.slice.index.SliceIndexRangeToUsizeSlice.index { «end» := n } a.to_slice = ok s from hs, Aeneas.Std.bind_tc_ok]
    change Bind.bind (alloc.slice.Slice.to_vec CloneDigit s) _ ⦃ _ ⦄
    rw [hw, Aeneas.Std.bind_tc_ok]
    have hn : num w.val = v.val := by rw [hwv, hsv, h2]
    have := from_parts_short false w hn (by
      have : bits (v.val : ℤ) ≤ 64 := bits_le.mpr (by rw [Int.natAbs_natCast]; exact hv)
      omega)
    simpa [signedNat] using this

/-- **`BigInt`'s negative is exact.** -/
theorem negative_spec {x : Big} (hx : Fine x) : rezanova_bigint.ops.BigInt.neg_ref x ⦃ z => Fine z ∧ val z = -val x ⦄ := by
  unfold rezanova_bigint.ops.BigInt.neg_ref
  cases x with
  | Small v =>
    have hr := i64_range v
    simp only [lift, bind_ok]
    have hc := core.num.checked_sub_IScalar_bv_spec 0#i64 v
    rw [show I64.checked_sub 0#i64 v = core.num.checked_sub_IScalar 0#i64 v from rfl]
    generalize core.num.checked_sub_IScalar 0#i64 v = o at hc ⊢
    have h0 : (0#i64 : I64).val = 0 := rfl
    cases o with
    | none =>
      dsimp only at hc ⊢
      -- Only −2^63 has no negative in 64 bits.
      have hv : v.val = -2^63 := by
        have h1 : IScalar.min .I64 = -2^63 := by simp [I64.min, I64.numBits]
        have h2 : IScalar.max .I64 = 2^63 - 1 := by simp [I64.max, I64.numBits]
        rw [h0, h1, h2] at hc; omega
      step as ⟨i, hi⟩
      have hi : i.val = 2^63 := by rw [hi]; simp [U64.size, U64.numBits]
      apply WP.spec_mono (from_u64_spec i)
      rintro r ⟨r1, r2⟩
      refine ⟨r1, ?_⟩
      rw [r2, hi]; show _ = -v.val; rw [hv]; norm_num
    | some r =>
      dsimp only at hc ⊢
      obtain ⟨z, hz, z1, z2⟩ := from_i64_fact r
      rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from r = ok z from hz, WP.spec_ok]
      refine ⟨z1, ?_⟩
      rw [z2, hc.2.2.1, h0]; show 0 - v.val = -v.val; ring
  | Large neg mag =>
    obtain ⟨h1, h2, h3, h4⟩ := hx
    dsimp only
    rw [show alloc.vec.CloneVec.clone _ mag = _ from clone_vec CloneDigit clone_digit mag, bind_ok]
    apply WP.spec_mono (from_parts_spec (¬ neg) mag (n := mag.length) (by have := num_lt mag.val; rwa [width] at this) h2 h3)
    rintro r ⟨r1, r2⟩
    refine ⟨r1, ?_⟩
    rw [r2]; cases neg <;> simp [val]

theorem negative_fact {x : Big} (hx : Fine x) : ∃ z, integer64.integers.negative x = ok z ∧ Fine z ∧ val z = -val x := by
  apply of_spec
  unfold integer64.integers.negative Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg
  exact negative_spec hx

/-- **`BigInt`'s difference is exact,** up to 2^30 bits. -/
theorem difference_fact {x y : Big} (hx : Fine x) (hy : Fine y) (bx : bits (val x) ≤ 2^30) (hb : bits (val y) ≤ 2^30) :
    ∃ z, integer64.integers.difference x y = ok z ∧ Fine z ∧ val z = val x - val y := by
  apply of_spec
  obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec hx
  obtain ⟨m', s', q1, q2, q3, q4, q5⟩ := parts_spec hy
  have hzx : rezanova_bigint.repr.BigInt.is_zero x = ok (decide (val x = 0)) := is_zero_fact hx
  have hzy : rezanova_bigint.repr.BigInt.is_zero y = ok (decide (val y = 0)) := is_zero_fact hy
  have hcx : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x := clone_fact x
  have by_parts : (do
      let b ← rezanova_bigint.repr.BigInt.is_zero y
      if b then rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x
      else do
        let b1 ← rezanova_bigint.repr.BigInt.is_zero x
        if b1 then rezanova_bigint.ops.BigInt.neg_ref y
        else do
          let (an, m) ← rezanova_bigint.repr.BigInt.parts x
          let (bn, m1) ← rezanova_bigint.repr.BigInt.parts y
          let s ← rezanova_bigint.repr.Mag.slice m
          let s1 ← rezanova_bigint.repr.Mag.slice m1
          rezanova_bigint.ops.add_signed an s (¬ bn) s1 : Result Big) ⦃ z => Fine z ∧ val z = val x - val y ⦄ := by
    rw [hzy, bind_ok]
    by_cases y0 : val y = 0
    · rw [ite_eq_left (by simp [y0]), hcx, WP.spec_ok]; exact ⟨hx, by rw [y0, sub_zero]⟩
    rw [ite_eq_right (by simp [y0]), hzx, bind_ok]
    by_cases x0 : val x = 0
    · rw [ite_eq_left (by simp [x0]), x0, zero_sub]; exact negative_spec hy
    rw [ite_eq_right (by simp [x0])]
    rw [p1, bind_ok]
    change Bind.bind (rezanova_bigint.repr.BigInt.parts y) _ ⦃ _ ⦄
    rw [q1, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m) _ ⦃ _ ⦄
    rw [p2, Aeneas.Std.bind_tc_ok]
    change Bind.bind (rezanova_bigint.repr.Mag.slice m') _ ⦃ _ ⦄
    rw [q2, Aeneas.Std.bind_tc_ok]
    have h := add_signed_spec (decide (val x < 0)) (¬ (decide (val y < 0)) = true) s s' p4 q4 (by omega) (by omega) (by rw [p3, bits_natAbs]; exact bx) (by rw [q3, bits_natAbs]; exact hb)
    have hflip : signedNat (decide (¬ (decide (val y < 0)) = true)) (val y).natAbs = -val y := by
      conv_rhs => rw [← signedNat_abs (val y)]
      unfold signedNat; by_cases hn : val y < 0 <;> simp [hn]
    rw [p3, q3, signedNat_abs, hflip, ← sub_eq_add_neg] at h
    exact h
  unfold integer64.integers.difference Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub rezanova_bigint.ops.BigInt.sub_ref
  cases x with
  | Large neg mag => cases y <;> simpa [rezanova_bigint.repr.BigInt.small] using by_parts
  | Small v =>
    cases y with
    | Large neg mag => simpa [rezanova_bigint.repr.BigInt.small] using by_parts
    | Small w =>
      simp only [rezanova_bigint.repr.BigInt.small, bind_ok, lift]
      have hc := core.num.checked_sub_IScalar_bv_spec v w
      rw [show I64.checked_sub v w = core.num.checked_sub_IScalar v w from rfl]
      generalize core.num.checked_sub_IScalar v w = o at hc ⊢
      cases o with
      | none => exact by_parts
      | some r =>
        obtain ⟨z, hz, z1, z2⟩ := from_i64_fact r
        dsimp only
        rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from r = ok z from hz, WP.spec_ok]
        exact ⟨z1, by rw [z2, hc.2.2.1]; rfl⟩

end BigInt64
