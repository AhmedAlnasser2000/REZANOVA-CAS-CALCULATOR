-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The digit functions of `rezanova-bigint` that comparison, bit length and shifts rest on (`nat/mod.rs`,
`nat/shift.rs`), with 64-bit digits (step B1 of the roadmap). -/
import Aeneas
import Mathlib.Tactic
import Generated.Integer64
import Proofs.Digits
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits

set_option maxRecDepth 4096

namespace Nat64

/-! ### The digit size

`tools/proofs-check.mjs` writes the files for 32-bit digits from the files for 64-bit digits. It changes the names of the
files and the lines between these two marks. `Word` is a 64-bit word at both sizes. -/

-- <digit size>

abbrev Digit := U64
local notation "BITS" => 64
local notation "ZERO" => 0#u64
theorem width : UScalarTy.U64.numBits = BITS := rfl
theorem limb_bits : rezanova_bigint.limb.LIMB_BITS.val = BITS := by unfold rezanova_bigint.limb.LIMB_BITS; rfl
theorem digit_size : UScalar.size UScalarTy.U64 = 2^BITS := by simp [UScalar.size_def]
theorem digit_top : U64.size = 2^BITS := by simp [U64.size, U64.numBits]
abbrev zeros_above (d : Digit) : U32 := core.num.U64.leading_zeros d
abbrev negated (d : Digit) : Digit := core.num.U64.wrapping_sub core.num.U64.MIN d
theorem negated_val (d : Digit) : (negated d).val = (2^BITS - d.val) % 2^BITS := by
  rw [negated, core.num.U64.wrapping_sub_val_eq, digit_size, show (core.num.U64.MIN).val = 0 from rfl, zero_add]
theorem low_digit_spec (x : Word) : rezanova_bigint.limb.width.low_digit x ⦃ d => d.val = x.val % 2^BITS ⦄ := by
  unfold rezanova_bigint.limb.width.low_digit
  rw [WP.spec_ok]
  first | exact (Nat.mod_eq_of_lt x.hBounds).symm | exact UScalar.cast_val_eq _ _
theorem to_u64_spec (d : Digit) : rezanova_bigint.limb.width.to_u64 d ⦃ r => r.val = d.val ⦄ := by
  unfold rezanova_bigint.limb.width.to_u64
  refine (WP.spec_ok _).mpr ?_
  first | rfl | exact core.convert.num.FromU64U32.from_val_eq d
abbrev CloneDigit := core.clone.CloneU64
theorem clone_digit (x : Digit) : CloneDigit.clone x = ok x := rfl
abbrev EqDigit := core.cmp.PartialEqU64
theorem eq_digit (x y : Digit) : EqDigit.eq x y = ok (decide (x = y)) := rfl
theorem leading_zeros_eq (d : Digit) : core.num.U64.leading_zeros d = ⟨BitVec.leadingZeros d.bv⟩ := rfl

theorem digit_max : UScalar.max UScalarTy.U64 = 2^BITS - 1 := by rw [UScalar.max_def]; rfl
/-- Adding two digits and a carry of at most 1. -/
theorem add_carry_spec (a b c : Digit) (hc : c.val ≤ 1) : rezanova_bigint.limb.add_carry a b c ⦃ r =>
    r.1.val + 2^BITS * r.2.val = a.val + b.val + c.val ∧ r.2.val ≤ 1 ⦄ := by
  unfold rezanova_bigint.limb.add_carry
  have h1 := core.num.U64.overflowing_add_eq a b
  have h2 := core.num.U64.overflowing_add_eq (core.num.U64.overflowing_add a b).1 c
  have ha := a.hBounds; have hb := b.hBounds
  simp only [digit_max, digit_size] at h1 h2
  rw [width] at ha hb
  have cv : ∀ x : Bool, (core.convert.num.FromU64Bool.from x).val = if x = true then 1 else 0 := by
    intro x; cases x <;> rfl
  have key : (core.num.U64.overflowing_add (core.num.U64.overflowing_add a b).1 c).1.val +
      2^BITS * (core.convert.num.FromU64Bool.from ((core.num.U64.overflowing_add a b).2 ||
        (core.num.U64.overflowing_add (core.num.U64.overflowing_add a b).1 c).2)).val = a.val + b.val + c.val ∧
      (core.convert.num.FromU64Bool.from ((core.num.U64.overflowing_add a b).2 ||
        (core.num.U64.overflowing_add (core.num.U64.overflowing_add a b).1 c).2)).val ≤ 1 := by
    rw [cv]
    generalize core.num.U64.overflowing_add a b = p at h1 h2 ⊢
    obtain ⟨s1, c1⟩ := p
    dsimp only at h1 h2 ⊢
    generalize core.num.U64.overflowing_add s1 c = p at h2 ⊢
    obtain ⟨s2, c2⟩ := p
    dsimp only at h2 ⊢
    by_cases g1 : a.val + b.val > 2^BITS - 1 <;> by_cases g2 : s1.val + c.val > 2^BITS - 1
    · rw [ite_eq_left g1] at h1; rw [ite_eq_left g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; exfalso; omega
    · rw [ite_eq_left g1] at h1; rw [ite_eq_right g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_false, ↓reduceIte]; omega
    · rw [ite_eq_right g1] at h1; rw [ite_eq_left g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_true, ↓reduceIte]; omega
    · rw [ite_eq_right g1] at h1; rw [ite_eq_right g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_self, Bool.false_eq_true, ↓reduceIte]; omega
  simp only [lift, bind_ok]
  exact (WP.spec_ok ((core.num.U64.overflowing_add (core.num.U64.overflowing_add a b).1 c).1,
    core.convert.num.FromU64Bool.from ((core.num.U64.overflowing_add a b).2 ||
      (core.num.U64.overflowing_add (core.num.U64.overflowing_add a b).1 c).2))).mpr key
-- </digit size>

/-! ### One digit -/

theorem digit_zero {d : Digit} : d = ZERO ↔ d.val = 0 := by
  constructor
  · rintro rfl; rfl
  · intro h; exact UScalar.eq_of_val_eq (by rw [h]; rfl)

theorem digit_nonzero {d : Digit} : (d != ZERO) = true ↔ d.val ≠ 0 := by rw [bne_iff_ne, ne_eq, digit_zero]

theorem leading_zeros_val (d : Digit) : (zeros_above d).val = BITS - bits (d.val : ℤ) := by
  have hlt : d.val < 2^BITS := d.hBounds
  unfold bits
  split
  · next h =>
    have h : d.val = 0 := by exact_mod_cast h
    have hb : d.bv = 0 := by apply BitVec.eq_of_toNat_eq; exact h
    rw [zeros_above, leading_zeros_eq, hb]; rfl
  · next h =>
    have h : d.val ≠ 0 := by exact_mod_cast h
    have hb : d.bv ≠ 0 := by intro hb; apply h; simp [UScalar.val, hb]
    have hl : Nat.log2 d.val < BITS := (Nat.log2_lt h).mpr hlt
    have e : Nat.log 2 d.bv.toNat = Nat.log2 d.val := by rw [Nat.log2_eq_log_two]; rfl
    have w : (BITS - Nat.log2 d.val - 1) % 2^32 = BITS - (Nat.log2 d.val + 1) := by omega
    simp only [zeros_above, leading_zeros_eq, UScalar.val, BitVec.leadingZeros, hb, ↓reduceIte, e]
    exact (BitVec.toNat_ofNat _ _).trans w

/-! ### `trim` -/

theorem trim_spec (v : alloc.vec.Vec Digit) : rezanova_bigint.nat.trim v ⦃ r =>
    num r.val = num v.val ∧ Clean r.val ∧ r.length ≤ v.length ⦄ := by
  unfold rezanova_bigint.nat.trim rezanova_bigint.nat.trim_loop
  apply loop.spec_decr_nat (measure := fun u : alloc.vec.Vec Digit => u.length)
    (inv := fun u => num u.val = num v.val ∧ u.length ≤ v.length)
  · rintro u ⟨h1, h2⟩
    unfold rezanova_bigint.nat.trim_loop.body
    rcases empty_or_top u.val with h | ⟨l, d, h⟩
    · step as ⟨b, hb⟩
      have hb : b = true := by simp [hb, h]
      simp only [hb, ↓reduceIte, WP.spec_ok]
      exact ⟨h1, by rw [h]; exact clean_nil, h2⟩
    · have hlen : u.length = l.length + 1 := by simp [alloc.vec.Vec.length, h]
      step as ⟨b, hb⟩
      have hb : b = false := by rw [← Bool.not_eq_true, hb]; omega
      simp only [hb, Bool.false_eq_true, ↓reduceIte]
      step as ⟨i, hi⟩
      step as ⟨x, hx⟩
      have hil : i.val = l.length := by scalar_tac
      have hx : x = d := by rw [hx]; simp [h, hil]
      split
      · next h0 =>
        step as ⟨j, hj⟩
        step as ⟨r, hr⟩
        have hjl : j.val = l.length := by scalar_tac
        have hr : r.val = l := by rw [hr, h, hjl]; simp [List.resize]
        have hd : d.val = 0 := digit_zero.mp (hx ▸ h0)
        have hrl : r.length = l.length := by simp [alloc.vec.Vec.length, hr]
        refine ⟨?_, by omega, by omega⟩
        rw [hr, ← h1, h, num_append]; simp [hd]
      · next h0 =>
        rw [WP.spec_ok]
        refine ⟨h1, ?_, h2⟩
        rw [h, clean_concat]; exact fun h' => h0 (hx ▸ digit_zero.mpr h')
  · exact ⟨rfl, le_rfl⟩

/-! ### `bit_len` -/

theorem bit_len_spec (a : Slice Digit) (hc : Clean a.val) (hl : a.length < 2^50) :
    rezanova_bigint.nat.bit_len a ⦃ r => r.val = bits (num a.val : ℤ) ⦄ := by
  unfold rezanova_bigint.nat.bit_len
  rcases empty_or_top a.val with h | ⟨l, d, h⟩
  · step as ⟨b, hb⟩
    have hb : b = true := by simp [hb, h]
    simp only [hb, ↓reduceIte, WP.spec_ok]
    rw [h]; rfl
  · have hlen : a.length = l.length + 1 := by simp [Slice.length, h]
    have hd : d.val ≠ 0 := clean_concat.mp (h ▸ hc)
    step as ⟨b, hb⟩
    have hb : b = false := by rw [← Bool.not_eq_true, hb]; omega
    simp only [hb, Bool.false_eq_true, ↓reduceIte]
    step as ⟨top, ht⟩
    have htl : top.val = l.length := by scalar_tac
    step as ⟨i1, hi1⟩
    have hi1 : i1.val = l.length := by rw [hi1]; scalar_tac
    have hw : (core.convert.num.FromU64U32.from rezanova_bigint.limb.LIMB_BITS).val = BITS := by
      rw [core.convert.num.FromU64U32.from_val_eq]; exact limb_bits
    simp only [lift, bind_ok]
    step as ⟨i3, hi3⟩
    step as ⟨x, hx⟩
    have hx : x = d := by rw [hx]; simp [h, htl]
    subst hx
    have hlz := leading_zeros_val x
    have hbd : bits (x.val : ℤ) ≤ BITS := by rw [bits_le]; exact x.hBounds
    have hlb := limb_bits
    step as ⟨i6, hi6⟩
    have hi7 := core.convert.num.FromU64U32.from_val_eq i6
    step as ⟨r, hr⟩
    rw [h, bits_concat l hd, width, hr, hi3, hi1, hw, hi7, hi6, hlb, hlz]
    omega

/-! ### `cmp` -/

/-- bigint's own check, in debug builds, that a number has no zero on top. -/
private def topCheck (s : Slice Digit) : Result Unit := do
  let b1 ← core.slice.Slice.is_empty s
  if b1 then ok ()
  else do
    let i := Slice.len s
    let i1 ← i - 1#usize
    let i2 ← Slice.index_usize s i1
    massert (i2 != ZERO)
    ok ()

private theorem top_check (s : Slice Digit) (hs : Clean s.val) : topCheck s = ok () := by
  refine (of_spec (p := fun _ => True) ?_).elim fun u hu => hu.1
  unfold topCheck
  rcases empty_or_top s.val with h | ⟨l, d, h⟩
  · step as ⟨b, hb⟩
    have hb : b = true := by simp [hb, h]
    simp [hb]
  · have hlen : s.length = l.length + 1 := by simp [Slice.length, h]
    have hd : d.val ≠ 0 := clean_concat.mp (h ▸ hs)
    step as ⟨b, hb⟩
    have hb : b = false := by rw [← Bool.not_eq_true, hb]; omega
    simp only [hb, Bool.false_eq_true, ↓reduceIte]
    step as ⟨top, ht⟩
    have htl : top.val = l.length := by scalar_tac
    step as ⟨x, hx⟩
    have hx : x = d := by rw [hx]; simp [h, htl]
    have : x ≠ ZERO := fun h' => hd (hx ▸ digit_zero.mp h')
    simp [massert, this]

/-- So the check disappears, whatever follows it. -/
private theorem top_checked {β : Type} (s : Slice Digit) (hs : Clean s.val) (k : Unit → Result β) : (do
    let b1 ← core.slice.Slice.is_empty s
    let u ← if b1 then ok ()
      else do
        let i := Slice.len s
        let i1 ← i - 1#usize
        let i2 ← Slice.index_usize s i1
        massert (i2 != ZERO)
        ok ()
    k u) = k () := by
  have h := top_check s hs
  unfold topCheck at h
  obtain ⟨b, hb, -⟩ := of_spec (core.slice.Slice.is_empty_spec s)
  rw [hb, bind_ok] at h ⊢
  exact (congrArg (fun r => r >>= k) h).trans (bind_ok _ _)

/-- A list, split at position i. -/
theorem split_at {l : List Digit} {i : ℕ} (h : i < l.length) : l = l.take i ++ l[i] :: l.drop (i+1) := by
  rw [List.getElem_cons_drop, List.take_append_drop]

theorem cmp_spec (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) :
    rezanova_bigint.nat.cmp a b ⦃ r => r = compare (num a.val) (num b.val) ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hlb : b.val.length = b.length := rfl
  unfold rezanova_bigint.nat.cmp
  rw [top_checked a ha, top_checked b hb]
  by_cases hl : a.length = b.length
  · have hl' : ¬ (Slice.len a != Slice.len b) = true := by
      simp only [bne_iff_ne, ne_eq, not_not]; scalar_tac
    rw [ite_eq_right hl']
    unfold rezanova_bigint.nat.cmp_loop
    apply loop.spec_decr_nat (measure := fun i : Usize => i.val)
      (inv := fun i => i.val ≤ a.length ∧ a.val.drop i.val = b.val.drop i.val)
    · rintro i ⟨h1, h2⟩
      unfold rezanova_bigint.nat.cmp_loop.body
      split
      · next hi =>
        have hi : 0 < i.val := by scalar_tac
        step as ⟨j, hj⟩
        have hj : i.val = j.val + 1 := by scalar_tac
        step as ⟨x, hx⟩
        step as ⟨y, hy⟩
        have sa := split_at (l := a.val) (i := j.val) (by omega)
        have sb := split_at (l := b.val) (i := j.val) (by omega)
        rw [← hj] at sa sb
        rw [← hx] at sa
        rw [← hy, ← h2] at sb
        have hle : (a.val.take j.val).length = (b.val.take j.val).length := by simp; omega
        split
        · next hne =>
          have hne : x.val ≠ y.val := fun h => by simp [UScalar.eq_of_val_eq h] at hne
          simp only [lift, bind_ok, WP.spec_ok]
          show compare x.val y.val = _
          rw [sa, sb]
          rcases lt_or_gt_of_ne hne with h | h
          · rw [compare_lt_iff_lt.mpr h, compare_lt_iff_lt.mpr (compare_split hle h)]
          · rw [compare_gt_iff_gt.mpr h, compare_gt_iff_gt.mpr (compare_split hle.symm h)]
        · next hne =>
          have hxy : x = y := UScalar.eq_of_val_eq (by simpa using hne)
          rw [WP.spec_ok]
          refine ⟨by omega, ?_, by omega⟩
          rw [← List.getElem_cons_drop (by omega : j.val < a.val.length),
            ← List.getElem_cons_drop (by omega : j.val < b.val.length), ← hj, h2, ← hx, ← hy, hxy]
      · next hi =>
        have hi : i.val = 0 := by scalar_tac
        rw [WP.spec_ok]
        rw [hi, List.drop_zero, List.drop_zero] at h2
        show Ordering.eq = _
        rw [h2]; simp
    · refine ⟨by scalar_tac, ?_⟩
      rw [List.drop_eq_nil_of_le (by scalar_tac), List.drop_eq_nil_of_le (by scalar_tac)]
  · have hl' : (Slice.len a != Slice.len b) = true := by
      simp only [bne_iff_ne, ne_eq]; intro h; apply hl; scalar_tac
    rw [ite_eq_left hl', WP.spec_ok]
    show compare (Slice.len a).val (Slice.len b).val = _
    have e1 : (Slice.len a).val = a.length := by scalar_tac
    have e2 : (Slice.len b).val = b.length := by scalar_tac
    rw [e1, e2]
    rcases lt_or_gt_of_ne hl with h | h
    · rw [compare_lt_iff_lt.mpr h, compare_lt_iff_lt.mpr (num_lt_of_length hb h)]
    · rw [compare_gt_iff_gt.mpr h, compare_gt_iff_gt.mpr (num_lt_of_length ha h)]

/-! ### `trailing_zeros` -/

/-- The position of a digit's lowest set bit, as bigint finds it. -/
theorem lowest_position {d : Digit} {t q : ℕ} (hd : d.val = 2^t * (2*q+1)) :
    (zeros_above (d &&& negated d)).val = BITS - (t + 1) ∧ t < BITS := by
  have hlt : d.val < 2^BITS := d.hBounds
  have hpos : 0 < d.val := by rw [hd]; positivity
  have h1 : (negated d).val = 2^BITS - d.val := by rw [negated_val]; exact Nat.mod_eq_of_lt (by omega)
  have h2 : (d &&& negated d).val = 2^t := by
    rw [UScalar.val_and, h1, hd]; exact lowest_bit (hd ▸ hlt)
  rw [leading_zeros_val, h2, bits_two_pow]
  refine ⟨rfl, ?_⟩
  by_contra hc
  have := Nat.pow_le_pow_right (n := 2) (by norm_num) (not_lt.mp hc)
  have : 2^t ≤ d.val := by rw [hd]; exact Nat.le_mul_of_pos_right _ (by omega)
  omega

theorem trailing_zeros_spec (a : Slice Digit) (h0 : num a.val ≠ 0) (hl : a.length < 2^50)
    (hm : a.length + 1 ≤ Usize.max) :
    rezanova_bigint.nat.trailing_zeros a ⦃ r => 2^r.val ∣ num a.val ∧ ¬ 2^(r.val+1) ∣ num a.val ⦄ := by
  have hla : a.val.length = a.length := rfl
  unfold rezanova_bigint.nat.trailing_zeros rezanova_bigint.nat.trailing_zeros_loop
  simp only [core.slice.Slice.iter, core.iter.traits.iterator.Iterator.enumerate.trait_default,
    core.iter.traits.iterator.Iterator.enumerate.default, bind_ok]
  apply loop.spec_decr_nat
    (measure := fun it : core.iter.adapters.enumerate.Enumerate (core.slice.iter.Iter Digit) => a.length - it.count.val)
    (inv := fun it => it.iter.slice = a ∧ it.iter.i = it.count.val ∧ it.count.val ≤ a.length ∧
      num (a.val.take it.count.val) = 0)
  · rintro it ⟨h1, h2, h3, h4⟩
    unfold rezanova_bigint.nat.trailing_zeros_loop.body
    step with (enumerate_next it h1 h2 h3 hm) as ⟨o, it', g1, g2, g3, g4⟩
    rcases g4 with ⟨hc, rfl, g4⟩ | ⟨hc, rfl⟩
    · generalize hd : a.val[it.count.val] = d
      change (if (d != ZERO) = true then _ else _ : Result _) ⦃ _ ⦄
      have hs := split_at (l := a.val) hc
      rw [hd] at hs
      split
      · next hne =>
        have hne : d.val ≠ 0 := digit_nonzero.mp hne
        obtain ⟨t, q, hq⟩ := odd_part hne
        obtain ⟨hz, ht⟩ := lowest_position hq
        have hlb := limb_bits
        have hw : (core.convert.num.FromU64U32.from rezanova_bigint.limb.LIMB_BITS).val = BITS := by
          rw [core.convert.num.FromU64U32.from_val_eq]; exact limb_bits
        have hcast := cast_len it.count
        step as ⟨i1, hi1⟩
        simp only [lift, bind_ok]
        step as ⟨z, hz'⟩
        step as ⟨i7, hi7⟩
        step as ⟨r, hr⟩
        have hzv := core.convert.num.FromU64U32.from_val_eq z
        have hz' : z.val = i1.val - (zeros_above (d &&& negated d)).val := hz'
        rw [hz, hi1, hlb] at hz'
        have hz' : z.val = t := by rw [hz']; have : (1#u32).val = 1 := rfl; omega
        have hr : r.val = BITS * it.count.val + t := by rw [hr, hi7, hw, hcast, hzv, hz', Nat.mul_comm]
        have hn : num a.val = 2^(BITS * it.count.val + t) * (2 * (q + 2^(BITS - t - 1) * num (a.val.drop (it.count.val + 1))) + 1) := by
          have hp : (2:ℕ)^BITS = 2^t * (2 * 2^(BITS - t - 1)) := by
            rw [← pow_succ', ← pow_add]; congr 1; omega
          conv_lhs => rw [hs, num_append, h4, num_cons, hq, width, List.length_take, hla, Nat.min_eq_left h3, hp]
          rw [pow_add]; ring
        rw [hr, hn]
        exact ⟨Dvd.intro _ rfl, two_pow_exact⟩
      · next hne =>
        have hz : d.val = 0 := by
          by_contra h; exact hne (digit_nonzero.mpr h)
        rw [WP.spec_ok]
        refine ⟨g1, g2, g3, ?_, by omega⟩
        rw [g4, ← List.take_append_getElem hc, num_append, h4, hd]; simp [hz]
    · exfalso
      rw [List.take_of_length_le (by omega)] at h4
      exact h0 h4
  · exact ⟨rfl, rfl, by simp, by simp⟩

/-! ### From and to 64-bit words -/

theorem half_width : BITS / 2 + BITS / 2 = BITS := by norm_num

/-- `mag_u64`: the number, if it fits in 64 bits. -/
theorem mag_u64_spec (a : Slice Digit) (hc : Clean a.val) (hl : a.length < 2^50) :
    rezanova_bigint.repr.mag_u64 a ⦃ r => match r with
      | none => 2^64 ≤ num a.val
      | some v => v.val = num a.val ⦄ := by
  unfold rezanova_bigint.repr.mag_u64
  step with (bit_len_spec a hc hl) as ⟨n, hn⟩
  split
  · next h =>
    have h : 64 < n.val := by scalar_tac
    rw [WP.spec_ok]
    show 2^64 ≤ num a.val
    by_contra hlt
    have : bits (num a.val : ℤ) ≤ 64 := by rw [bits_le, Int.natAbs_natCast]; omega
    omega
  · next h =>
    have h : n.val ≤ 64 := by scalar_tac
    have hlt : num a.val < 2^64 := by
      have := bits_le.mp (show bits (num a.val : ℤ) ≤ 64 by omega)
      simpa using this
    simp only [core.slice.Slice.iter, core.iter.traits.iterator.Iterator.rev.trait_default,
      core.iter.traits.iterator.Iterator.rev.default, bind_ok]
    have hloop : rezanova_bigint.repr.mag_u64_loop ⟨⟨a, 0⟩⟩ 0#u64 ⦃ v => v.val = num a.val ⦄ := by
      unfold rezanova_bigint.repr.mag_u64_loop
      apply loop.spec_decr_nat
        (measure := fun x : core.iter.adapters.rev.Rev (core.slice.iter.Iter Digit) × U64 => x.1.iter.slice.val.length)
        (inv := fun x => x.1.iter.i = 0 ∧ ∃ t, a.val = x.1.iter.slice.val ++ t ∧ x.2.val = num t)
      · rintro ⟨it, v⟩ ⟨h0, t, ht, hv⟩
        simp only at h0 ht hv
        unfold rezanova_bigint.repr.mag_u64_loop.body
        step with (rev_next (core.slice.iter.Iter.Insts.CoreIterTraitsDouble_endedDoubleEndedIteratorSharedT Digit) rfl it h0) as ⟨o, it', g0, g⟩
        rcases g with ⟨g1, rfl⟩ | ⟨l, d, g1, rfl, g2⟩
        · simp only [WP.spec_ok]
          rw [hv, ht, g1]; simp
        · have hd : d.val < 2^BITS := d.hBounds
          have hdt : d.val + 2^BITS * num t < 2^64 := by
            have e : num a.val = num l + 2^(BITS * l.length) * (d.val + 2^BITS * num t) := by
              rw [ht, g1, List.append_assoc, num_append, width]; rfl
            have : d.val + 2^BITS * num t ≤ 2^(BITS * l.length) * (d.val + 2^BITS * num t) :=
              Nat.le_mul_of_pos_left _ (by positivity)
            omega
          have hlb := limb_bits
          have hpow : (2:ℕ)^BITS = 2^(BITS/2) * 2^(BITS/2) := by rw [← pow_add, half_width]
          have hle : num t * 2^(BITS/2) ≤ num t * 2^BITS := Nat.mul_le_mul_left _ (Nat.pow_le_pow_right (by norm_num) (by norm_num))
          have hcomm : 2^BITS * num t = num t * 2^BITS := Nat.mul_comm _ _
          step as ⟨i, hi⟩
          have hi : i.val = BITS / 2 := by rw [hi, hlb]
          step with (shl_u64 (x := v) (k := i) (by rw [hi]; norm_num) (by rw [hi, hv]; omega)) as ⟨i1, hi1⟩
          have hi1 : i1.val = num t * 2^(BITS/2) := by rw [hi1, hi, hv]
          have e2 : i1.val * 2^i.val = num t * 2^BITS := by rw [hi1, hi, hpow]; ring
          step with (shl_u64 (x := i1) (k := i) (by rw [hi]; norm_num) (by rw [e2]; omega)) as ⟨i2, hi2⟩
          step with (to_u64_spec d) as ⟨i3, hi3⟩
          simp only [lift, bind_ok, WP.spec_ok]
          refine ⟨g0, ⟨d :: t, by rw [ht, g1, g2]; simp, ?_⟩, by rw [g1, g2]; simp⟩
          rw [UScalar.val_or, hi2, e2, hi3, or_low hd, num_cons, width, hcomm, Nat.add_comm]
      · exact ⟨rfl, [], by simp, by simp⟩
    step with hloop as ⟨v, hv⟩
    exact hv

/-- `u64_digits`: the digits of a machine word, without a zero on top. -/
theorem u64_digits_spec (m : U64) : rezanova_bigint.repr.u64_digits m ⦃ r => r.2.val ≤ 2 ∧
    num (r.1.val.take r.2.val) = m.val ∧ Clean (r.1.val.take r.2.val) ⦄ := by
  unfold rezanova_bigint.repr.u64_digits rezanova_bigint.repr.u64_digits_loop
  have hm : m.val < 2^64 := m.hBounds
  apply loop.spec_decr_nat (measure := fun s : Array Digit 2#usize × U64 × Usize => s.2.1.val)
    (inv := fun s => s.2.2.val ≤ 2 ∧ num (s.1.val.take s.2.2.val) = m.val % 2^(BITS * s.2.2.val) ∧
      s.2.1.val = m.val / 2^(BITS * s.2.2.val) ∧ (0 < s.2.2.val → 2^(BITS * (s.2.2.val - 1)) ≤ m.val))
  · rintro ⟨arr, x, len⟩ ⟨h1, h2, h3, h4⟩
    simp only at h1 h2 h3 h4
    have harr : arr.val.length = 2 := arr.property
    unfold rezanova_bigint.repr.u64_digits_loop.body
    change (if (x != 0#u64) = true then _ else _ : Result _) ⦃ _ ⦄
    split
    · next hx =>
      have hx : x.val ≠ 0 := fun h => (bne_iff_ne.mp hx) (UScalar.eq_of_val_eq (by rw [h]; rfl))
      have hge : 2^(BITS * len.val) ≤ m.val := by
        by_contra hc; rw [Nat.div_eq_of_lt (not_le.mp hc)] at h3; exact hx h3
      have hlen : len.val < 2 := by
        by_contra hc
        have : 2^64 ≤ 2^(BITS * len.val) := Nat.pow_le_pow_right (by norm_num) (by omega)
        omega
      step with (low_digit_spec x) as ⟨d, hd⟩
      step as ⟨arr', ha⟩
      have hlb := limb_bits
      step as ⟨i, hi⟩
      have hi : i.val = BITS / 2 := by rw [hi, hlb]
      step as ⟨i2, hi2, _⟩
      step as ⟨x1, hx1, _⟩
      step as ⟨len1, hl1⟩
      have hx1 : x1.val = x.val / 2^BITS := by
        rw [hx1, hi2, hi, Nat.shiftRight_eq_div_pow, Nat.shiftRight_eq_div_pow, Nat.div_div_eq_div_mul, ← pow_add, half_width]
      have hpow : (2:ℕ)^(BITS * (len.val + 1)) = 2^(BITS * len.val) * 2^BITS := by rw [← pow_add]; congr 1
      have hl1 : len1.val = len.val + 1 := by scalar_tac
      refine ⟨by omega, ?_, ?_, fun _ => by rw [hl1]; exact hge, ?_⟩
      · rw [hl1, ha]
        rw [Array.set_val_eq]
        rw [take_set _ _ _ (by omega), num_append, h2, num_cons, num_nil, Nat.mul_zero, Nat.add_zero, List.length_take,
          Nat.min_eq_left (by omega), hd, h3, width, hpow, Nat.mod_mul]
      · rw [hl1, hx1, h3, hpow, Nat.div_div_eq_div_mul]
      · rw [hx1]; exact Nat.div_lt_self (Nat.pos_of_ne_zero hx) (Nat.one_lt_two_pow (by norm_num))
    · next hx =>
      have hx : x.val = 0 := by
        by_contra h; exact hx (bne_iff_ne.mpr fun h' => h (by rw [h']; rfl))
      rw [hx] at h3
      have hlt : m.val < 2^(BITS * len.val) := by
        by_contra hc
        have := Nat.div_pos (not_lt.mp hc) (by positivity)
        omega
      rw [WP.spec_ok]
      have h2 : num (arr.val.take len.val) = m.val := by rw [h2, Nat.mod_eq_of_lt hlt]
      refine ⟨h1, h2, clean_of_le fun hne => ?_⟩
      have hll : (arr.val.take len.val).length = len.val := by rw [List.length_take]; omega
      have hpos : 0 < len.val := by
        by_contra hc; apply hne; rw [show len.val = 0 by omega]; rfl
      rw [hll, h2, width]; exact h4 hpos
  · exact ⟨by simp, by simp [Nat.mod_one], by simp, fun h => by simp at h⟩

/-! ### The highest 64 bits -/

/-- The digits that hold 64 bits. -/
theorem whole_digits {w : ℕ} (h : BITS * w = 64) : 1 ≤ w ∧ w ≤ 2 := by omega

/-- The first loop reads the highest digits. -/
theorem slice_top_high (d : Slice Digit) {whole n : Usize} (hw : BITS * whole.val = 64) (hn : n.val = d.val.length) (hle : whole.val ≤ n.val) :
    rezanova_bigint.arith.slice_top_loop0 d whole n 0#u64 0#usize ⦃ t => t.val = num (d.val.drop (n.val - whole.val)) ⦄ := by
  unfold rezanova_bigint.arith.slice_top_loop0
  have hlb := limb_bits
  apply loop.spec_decr_nat (measure := fun s : U64 × Usize => whole.val - s.2.val)
    (inv := fun s => s.2.val ≤ whole.val ∧ s.1.val = num (d.val.drop (n.val - s.2.val)))
  · rintro ⟨t, i⟩ ⟨h1, h2⟩
    simp only at h1 h2
    unfold rezanova_bigint.arith.slice_top_loop0.body
    dsimp only
    split
    · next h =>
      have h : i.val < whole.val := (UScalar.lt_equiv _ _).mp h
      have hp : n.val - (i.val + 1) < d.val.length := by omega
      have hdrop : d.val.drop (n.val - (i.val + 1)) = d.val[n.val - (i.val + 1)] :: d.val.drop (n.val - i.val) := by
        rw [List.drop_eq_getElem_cons hp]; congr 2; omega
      have hnum : num (d.val.drop (n.val - (i.val + 1))) = d.val[n.val - (i.val + 1)].val + 2^BITS * t.val := by
        rw [hdrop, num_cons, width, h2]
      have hfit : num (d.val.drop (n.val - (i.val + 1))) < 2^64 := by
        have hlen : BITS * (d.val.drop (n.val - (i.val + 1))).length ≤ 64 := by rw [List.length_drop]; omega
        exact lt_of_lt_of_le (num_lt _) (Nat.pow_le_pow_right (by norm_num) hlen)
      have hd : d.val[n.val - (i.val + 1)].val < 2^BITS := UScalar.hBounds _
      have hpow : (2:ℕ)^BITS = 2^(BITS/2) * 2^(BITS/2) := by rw [← pow_add, half_width]
      have hle2 : t.val * 2^(BITS/2) ≤ t.val * 2^BITS := Nat.mul_le_mul_left _ (Nat.pow_le_pow_right (by norm_num) (by norm_num))
      have hcomm : 2^BITS * t.val = t.val * 2^BITS := Nat.mul_comm _ _
      step as ⟨i1, hi⟩
      have hi : i1.val = BITS / 2 := by rw [hi, hlb]
      step with (shl_u64 (x := t) (k := i1) (by rw [hi]; norm_num) (by rw [hi]; omega)) as ⟨i2, hi2⟩
      have hi2 : i2.val = t.val * 2^(BITS/2) := by rw [hi2, hi]
      have e2 : i2.val * 2^i1.val = t.val * 2^BITS := by rw [hi2, hi, hpow]; ring
      step with (shl_u64 (x := i2) (k := i1) (by rw [hi]; norm_num) (by rw [e2]; omega)) as ⟨i3, hi3⟩
      step as ⟨i4, hi4⟩
      step as ⟨i5, hi5⟩
      have hi5 : i5.val = n.val - (i.val + 1) := by omega
      step as ⟨i6, hi6⟩
      step with (to_u64_spec i6) as ⟨i7, hi7⟩
      simp only [lift, bind_ok]
      step as ⟨i8, hi8⟩
      have h6 : i6.val = d.val[n.val - (i.val + 1)].val := by rw [hi6]; simp [hi5]
      refine ⟨by omega, ?_, by omega⟩
      rw [UScalar.val_or, hi3, e2, hi7, or_low (by rw [h6]; exact hd), hi8, hnum, h6, hcomm, Nat.add_comm]
    · next h =>
      have h : i.val = whole.val := le_antisymm h1 (not_lt.mp (fun h' => h ((UScalar.lt_equiv _ _).mpr h')))
      rw [WP.spec_ok]
      show t.val = num (d.val.drop (n.val - whole.val))
      rw [h2, h]
  · refine ⟨Nat.zero_le _, ?_⟩
    show 0 = num (d.val.drop (n.val - 0))
    rw [Nat.sub_zero, hn, List.drop_length, num_nil]

/-- The second loop looks for a digit that is not 0, below the ones that were read. -/
theorem slice_top_low (d : Slice Digit) {whole n : Usize} (hn : n.val = d.val.length) (hs : n.val + 2 ≤ Usize.max) (hle : whole.val ≤ n.val) (b : Bool) :
    rezanova_bigint.arith.slice_top_loop1 d whole n b 0#usize ⦃ r => r = true ↔ b = true ∨ num (d.val.take (n.val - 1 - whole.val)) ≠ 0 ⦄ := by
  unfold rezanova_bigint.arith.slice_top_loop1
  apply loop.spec_decr_nat (measure := fun s : Bool × Usize => n.val - s.2.val)
    (inv := fun s => s.2.val ≤ n.val - 1 - whole.val ∧ (s.1 = true ↔ b = true ∨ num (d.val.take s.2.val) ≠ 0))
  · rintro ⟨c, j⟩ ⟨h1, h2⟩
    simp only at h1 h2
    unfold rezanova_bigint.arith.slice_top_loop1.body
    dsimp only
    split
    · next h =>
      rw [WP.spec_ok]
      refine ⟨fun h' => (h2.mp h').imp_right (fun h0 h3 => h0 ?_), fun _ => h⟩
      have : num (d.val.take j.val) ≤ num (d.val.take (n.val - 1 - whole.val)) := by
        rw [show d.val.take j.val = (d.val.take (n.val - 1 - whole.val)).take j.val by rw [List.take_take, Nat.min_eq_left h1], num_take]
        exact Nat.mod_le _ _
      omega
    · next h =>
      have hj1 : j.val + 1 + whole.val ≤ Usize.max := by omega
      step as ⟨i, hi⟩
      step as ⟨i1, hi1⟩
      split
      · next h' =>
        have h' : i1.val < n.val := (UScalar.lt_equiv _ _).mp h'
        have hj : j.val < d.val.length := by omega
        step as ⟨x, hx⟩
        have hx : x.val = d.val[j.val].val := by rw [hx]
        have h0 : ¬ (b = true ∨ num (d.val.take j.val) ≠ 0) := fun h3 => h (h2.mpr h3)
        push Not at h0
        refine ⟨by omega, ?_, by omega⟩
        rw [digit_nonzero, hi, num_take_succ, dite_eq_left hj, h0.2, hx, Nat.zero_add]
        have : 0 < 2^(BITS * j.val) := by positivity
        simp [h0.1]
      · next h' =>
        have h' : ¬ i1.val < n.val := fun h3 => h' ((UScalar.lt_equiv _ _).mpr h3)
        rw [WP.spec_ok]
        show c = true ↔ b = true ∨ num (d.val.take (n.val - 1 - whole.val)) ≠ 0
        rw [h2, show j.val = n.val - 1 - whole.val by omega]
  · exact ⟨Nat.zero_le _, by simp⟩

/-- **`slice_top`,** for a number of at least 64 bits' worth of digits. -/
theorem slice_top_spec (d : Slice Digit) (hc : Clean d.val) (hl : 64 ≤ BITS * d.val.length) (hs : d.val.length + 2 ≤ Usize.max) :
    rezanova_bigint.arith.slice_top d ⦃ r => TopBits (num d.val : ℤ) r ⦄ := by
  unfold rezanova_bigint.arith.slice_top
  have hlb := limb_bits
  step as ⟨w0, hw0⟩
  simp only [lift, bind_ok]
  have hwv : (UScalar.cast .Usize w0).val = 64 / BITS := by
    rw [UScalar.cast_val_eq, hw0, hlb]
    exact Nat.mod_eq_of_lt (lt_of_lt_of_le (by norm_num : 64 / BITS < 2^32) (Nat.pow_le_pow_right (by norm_num) (by cases System.Platform.numBits_eq <;> simp_all [UScalarTy.numBits])))
  generalize UScalar.cast .Usize w0 = whole at hwv ⊢
  have hw : BITS * whole.val = 64 := by rw [hwv]
  have hn : (Slice.len d).val = d.val.length := by simp
  generalize Slice.len d = n at hn ⊢
  have hle : whole.val ≤ n.val := by omega
  step with (slice_top_high d hw hn hle) as ⟨t, ht⟩
  -- The lengths of the number and of its top part.
  obtain ⟨l, c, hlc⟩ : ∃ l c, d.val = l ++ [c] := (empty_or_top d.val).resolve_left (fun h => by rw [h] at hl; simp at hl)
  have c0 : c.val ≠ 0 := clean_concat.mp (hlc ▸ hc)
  have hll : l.length + 1 = n.val := by rw [hn, hlc]; simp
  have hbN : bits (num d.val : ℤ) = BITS * l.length + bits (c.val : ℤ) := by rw [hlc, bits_concat l c0, width]
  have hbT : bits (t.val : ℤ) = BITS * (l.length - (n.val - whole.val)) + bits (c.val : ℤ) := by
    rw [ht, hlc, List.drop_append_of_le_length (by omega), bits_concat _ c0, width, List.length_drop]
  have hc1 : 0 < bits (c.val : ℤ) := bits_pos (by exact_mod_cast c0)
  have hc2 : bits (c.val : ℤ) ≤ BITS := by rw [bits_le, Int.natAbs_natCast]; exact c.hBounds
  have hup := leading_zeros_u64 t
  generalize core.num.U64.leading_zeros t = up at hup ⊢
  have hupB : up.val < BITS := by omega
  have hupT : bits (t.val : ℤ) + up.val = 64 := by omega
  -- The digit just below.
  have hnext : (if n > whole then do
        let i1 ← n - 1#usize
        let i2 ← i1 - whole
        Slice.index_usize d i2
      else ok ZERO : Result Digit) ⦃ x => (whole.val < n.val → ∀ h : n.val - 1 - whole.val < d.val.length, x.val = d.val[n.val - 1 - whole.val].val) ∧
        (¬ whole.val < n.val → x.val = 0) ⦄ := by
    split
    · next h =>
      have h : whole.val < n.val := (UScalar.lt_equiv _ _).mp h
      step as ⟨i1, hi1⟩
      step as ⟨i2, hi2⟩
      step as ⟨x, hx⟩
      have e : i2.val = n.val - 1 - whole.val := by omega
      exact ⟨fun _ _ => by rw [hx]; simp only [e], fun h' => absurd h h'⟩
    · next h =>
      have h : ¬ whole.val < n.val := fun h' => h ((UScalar.lt_equiv _ _).mpr h')
      rw [WP.spec_ok]
      exact ⟨fun h' => absurd h' h, fun _ => rfl⟩
  step with hnext as ⟨x, hx1, hx2⟩
  have hx : x.val < 2^BITS := x.hBounds
  have hUV : (2:ℕ)^BITS = 2^up.val * 2^(BITS - up.val) := by rw [← pow_add]; congr 1; omega
  have hxV : x.val / 2^(BITS - up.val) < 2^up.val := Nat.div_lt_of_lt_mul (by rw [Nat.mul_comm, ← hUV]; exact hx)
  have htU : t.val * 2^up.val < 2^64 := by
    have h1 := lt_two_pow_bits (t.val : ℤ)
    rw [Int.natAbs_natCast] at h1
    calc t.val * 2^up.val < 2^(bits (t.val : ℤ)) * 2^up.val := Nat.mul_lt_mul_of_pos_right h1 (by positivity)
      _ = 2^64 := by rw [← pow_add, hupT]
  -- The 64 bits.
  have htop : (if up > 0#u32 then do
        let i1 ← t <<< up
        let i2 ← rezanova_bigint.limb.width.to_u64 x
        let i3 ← rezanova_bigint.limb.LIMB_BITS - up
        let i4 ← i2 >>> i3
        ok (i1 ||| i4)
      else ok t : Result U64) ⦃ r => r.val = t.val * 2^up.val + x.val / 2^(BITS - up.val) ⦄ := by
    split
    · next h =>
      have h : 0 < up.val := (UScalar.lt_equiv _ _).mp h
      step with (shl_u64 (x := t) (k := up) (by omega) htU) as ⟨i1, hi1⟩
      step with (to_u64_spec x) as ⟨i2, hi2⟩
      step as ⟨i3, hi3⟩
      have hi3 : i3.val = BITS - up.val := by omega
      step as ⟨i4, hi4, _⟩
      have hi4 : i4.val = x.val / 2^(BITS - up.val) := by rw [hi4, hi2, hi3, Nat.shiftRight_eq_div_pow]
      rw [UScalar.val_or, hi1, hi4, or_low hxV]
    · next h =>
      have h : up.val = 0 := by by_contra h'; exact h ((UScalar.lt_equiv _ _).mpr (Nat.pos_of_ne_zero h'))
      rw [WP.spec_ok, h, Nat.sub_zero, Nat.div_eq_of_lt hx]; simp
  step with htop as ⟨r, hr⟩
  step with (to_u64_spec x) as ⟨i1, hi1⟩
  step as ⟨i2, hi2, _⟩
  step with (low_digit_spec i2) as ⟨i3, hi3⟩
  have hlow : i3.val = 2^up.val * (x.val % 2^(BITS - up.val)) := by
    rw [hi3, hi2, hi1, Nat.shiftLeft_eq, u64_size, Nat.mod_mod_of_dvd _ (Nat.pow_dvd_pow 2 (by norm_num)), hUV, Nat.mul_comm x.val, Nat.mul_mod_mul_left]
  have hlow0 : (i3 != ZERO) = true ↔ x.val % 2^(BITS - up.val) ≠ 0 := by
    rw [digit_nonzero, hlow]
    have : 0 < 2^up.val := by positivity
    simp
  step with (slice_top_low d hn (by omega) hle (i3 != ZERO)) as ⟨below, hbelow⟩
  rw [hlow0] at hbelow
  by_cases g : whole.val < n.val
  · -- The number is longer than 64 bits' worth of digits.
    have hi : n.val - 1 - whole.val < d.val.length := by omega
    have hxd := hx1 g hi
    have hN : num d.val = num (d.val.take (n.val - 1 - whole.val)) +
        2^(BITS * (n.val - 1 - whole.val)) * (x.val + 2^up.val * 2^(BITS - up.val) * t.val) := by
      conv_lhs => rw [split_at hi]
      rw [num_append, num_cons, width, List.length_take, Nat.min_eq_left (by omega), ← hxd, ← hUV, ht,
        show n.val - 1 - whole.val + 1 = n.val - whole.val by omega]
    have hL : num (d.val.take (n.val - 1 - whole.val)) < 2^(BITS * (n.val - 1 - whole.val)) := by
      have := num_lt (d.val.take (n.val - 1 - whole.val))
      rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
    refine top_long hN hL (by positivity) ?_ hr hbelow
    rw [← pow_add, ← pow_add]; congr 1; omega
  · -- It has exactly 64 bits' worth.
    have hx0 := hx2 g
    have hz : n.val - 1 - whole.val = 0 := by omega
    have hb : below = false := by
      rw [← Bool.not_eq_true, hbelow, hz, hx0]; simp
    have hN : t.val = num d.val := by rw [ht, show n.val - whole.val = 0 by omega, List.drop_zero]
    rw [hb]
    refine top_short (by rw [← hN]; omega) ?_
    rw [hr, hx0, Nat.zero_div, Nat.add_zero, Int.natAbs_natCast, ← hN, show 64 - bits (t.val : ℤ) = up.val by omega]

end Nat64
