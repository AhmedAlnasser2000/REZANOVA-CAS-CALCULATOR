-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s `BigInt` (`repr.rs`, `ops.rs`), with 64-bit digits: the number it stands for, how it must be
stored, and its small functions (step B1 of the roadmap). -/
import Aeneas
import Mathlib.Tactic
import Proofs.Shift64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Nat64

set_option maxRecDepth 4096

namespace BigInt64
-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
local notation "ONE" => 1#u64
-- </digit size>

abbrev Big := rezanova_bigint.repr.BigInt

/-- The integer a `BigInt` stands for. -/
def val : Big → ℤ
  | .Small v => v.val
  | .Large neg mag => if neg then -(num mag.val : ℤ) else num mag.val

/-- How `rezanova-bigint` stores its numbers: a number that fits an `i64` is stored in one; any other has no zero digit on
top. It also fits in a real memory: fewer than 2^50 bits, and a length with room for two digits more. -/
def Fine : Big → Prop
  | .Small _ => True
  | .Large neg mag => Clean mag.val ∧ mag.length + 2 ≤ Usize.max ∧ bits (num mag.val : ℤ) < 2^50 ∧
      (if neg then 2^63 < num mag.val else 2^63 ≤ num mag.val)

theorem i64_range (v : I64) : -2^63 ≤ v.val ∧ v.val < 2^63 := by
  have h1 := v.hmin; have h2 := v.hmax
  simp [IScalarTy.numBits] at h1 h2
  omega

theorem magnitude_spec (v : I64) : rezanova_bigint.repr.magnitude v ⦃ m => m.val = v.val.natAbs ⦄ := by
  unfold rezanova_bigint.repr.magnitude
  have hr := i64_range v
  have hc := hcast_val v
  have hs : UScalar.size UScalarTy.U64 = 2^64 := by simp [UScalar.size_def]
  split
  · next h =>
    have h : v.val < 0 := (IScalar.lt_equiv _ _).mp h
    rw [ite_eq_left h] at hc
    simp only [lift, bind_ok]
    rw [WP.spec_ok, core.num.U64.wrapping_sub_val_eq, hs, hc, show (0#u64).val = 0 from rfl]
    omega
  · next h =>
    have h : ¬ v.val < 0 := fun h' => h ((IScalar.lt_equiv _ _).mpr h')
    rw [ite_eq_right h] at hc
    rw [WP.spec_ok, hc]

/-- A number without a zero on top has at least as many bits as the digits below its top digit. -/
theorem length_of_bits {l : List Digit} (hc : Clean l) (h : bits (num l : ℤ) < 2^50) : l.length < 2^50 := by
  rcases empty_or_top l with rfl | ⟨l', d, rfl⟩
  · simp
  · have hd := clean_concat.mp hc
    have := bits_concat l' hd
    have := bits_pos (z := (d.val : ℤ)) (by exact_mod_cast hd)
    rw [width] at *
    rw [List.length_append, List.length_singleton]
    omega

/-- **`from_parts`** gives ±(the number of the digits), stored as it must be. -/
theorem from_parts_spec (neg : Bool) (mag : alloc.vec.Vec Digit) {n : ℕ} (hn : num mag.val < 2^(BITS * n))
    (hm : n + 2 ≤ Usize.max)
    (hb : bits (num mag.val : ℤ) < 2^50) :
    rezanova_bigint.repr.BigInt.from_parts neg mag ⦃ r =>
      Fine r ∧ val r = if neg then -(num mag.val : ℤ) else num mag.val ⦄ := by
  unfold rezanova_bigint.repr.BigInt.from_parts
  step with (trim_spec mag) as ⟨t, h1, h2, h3⟩
  have hlen := length_of_bits h2 (by rw [h1]; exact hb)
  have hshort : t.length ≤ n := clean_length h2 (by rw [h1, width]; exact hn)
  have hlarge : (if neg then 2^63 < num t.val else 2^63 ≤ num t.val) →
      Fine (rezanova_bigint.repr.Repr.Large neg t) ∧
        val (rezanova_bigint.repr.Repr.Large neg t) = if neg then -(num mag.val : ℤ) else num mag.val := fun h =>
    ⟨⟨h2, by omega, by rw [h1]; exact hb, h⟩, by rw [← h1]; rfl⟩
  have hd := deref_val t
  step with (mag_u64_spec (alloc.vec.Vec.deref t) (by rw [hd]; exact h2) (by show (alloc.vec.Vec.deref t).val.length < _; rw [hd]; exact hlen)) as ⟨o, ho⟩
  rw [hd] at ho
  cases o with
  | none =>
    have ho : 2^64 ≤ num t.val := ho
    dsimp only
    rw [WP.spec_ok]
    exact hlarge (by split <;> omega)
  | some m =>
    have ho : m.val = num t.val := ho
    dsimp only
    have hmax : (IScalar.hcast .U64 core.num.I64.MAX).val = 2^63 - 1 := by
      rw [hcast_val, show core.num.I64.MAX.val = 2^63 - 1 from rfl]; norm_num
    simp only [lift, bind_ok]
    split
    · next h =>
      have h : m.val ≤ 2^63 - 1 := by have := (UScalar.le_equiv _ _).mp h; omega
      have hv : (UScalar.hcast .I64 m).val = m.val := by
        rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp; omega
      cases neg
      · simp only [Bool.false_eq_true, ↓reduceIte]
        rw [WP.spec_ok]
        exact ⟨trivial, by show (UScalar.hcast .I64 m).val = _; rw [hv, ho, h1]⟩
      · simp only [↓reduceIte]
        step as ⟨w, hw⟩
        exact ⟨trivial, by show w.val = _; rw [hw, hv, ho, h1]⟩
    · next h =>
      have h : 2^63 ≤ m.val := by
        by_contra h'; exact h ((UScalar.le_equiv _ _).mpr (by omega))
      cases neg
      · simp only [Bool.false_eq_true, ↓reduceIte]
        rw [WP.spec_ok]
        exact hlarge (by simp only [Bool.false_eq_true, ↓reduceIte]; omega)
      · simp only [↓reduceIte]
        step as ⟨p, hp, _⟩
        have hp : p.val = 2^63 := by rw [hp]; simp [U64.size, U64.numBits]
        split
        · next he =>
          rw [WP.spec_ok]
          refine ⟨trivial, ?_⟩
          show core.num.I64.MIN.val = -(num mag.val : ℤ)
          rw [← h1, ← ho, he, hp]; rfl
        · next he =>
          have he : m.val ≠ 2^63 := fun h' => he (UScalar.eq_of_val_eq (by rw [h', hp]))
          rw [WP.spec_ok]
          exact hlarge (by simp only [↓reduceIte]; omega)

/-- **Sign and digits.** For every number that is stored as it must be, `parts` and `slice` give its sign and the digits of
its absolute value, without a zero on top. -/
theorem parts_spec {x : Big} (h : Fine x) : ∃ m s, rezanova_bigint.repr.BigInt.parts x = ok (decide (val x < 0), m) ∧
    rezanova_bigint.repr.Mag.slice m = ok s ∧ num s.val = (val x).natAbs ∧ Clean s.val ∧ s.length + 2 ≤ Usize.max := by
  cases x with
  | Small v =>
    obtain ⟨m, hm, hmv⟩ := of_spec (magnitude_spec v)
    obtain ⟨⟨a, n⟩, hd, h1, h2, h3⟩ := of_spec (u64_digits_spec m)
    dsimp only at h1 h2 h3
    have ha : a.val.length = 2 := a.property
    obtain ⟨s, hs, hsv, hsl⟩ := of_spec (core.slice.index.SliceIndexRangeToUsizeSlice.index.step_spec { «end» := n } a.to_slice
      (by show n.val ≤ a.to_slice.val.length; simp; omega))
    have hsv : s.val = a.val.take n.val := by rw [hsv]; simp [List.slice]
    refine ⟨{ inline := a, len := n, large := Array.to_slice (Std.Array.empty Digit) }, s, ?_, ?_, ?_, ?_, ?_⟩
    · unfold rezanova_bigint.repr.BigInt.parts
      simp only [hm, hd, lift, bind_ok]
      have : (v < 0#i64) ↔ val (rezanova_bigint.repr.Repr.Small v) < 0 := IScalar.lt_equiv _ _
      simp only [this]; rfl
    · unfold rezanova_bigint.repr.Mag.slice
      obtain ⟨b, hb, hb'⟩ := of_spec (core.slice.Slice.is_empty_spec (Array.to_slice (Std.Array.empty Digit)))
      have hb' : b = true := by rw [hb']; simp
      simp only [hb, bind_ok, hb', ↓reduceIte]
      exact hs
    · rw [hsv, h2, hmv]; rfl
    · rw [hsv]; exact h3
    · have : s.length = n.val := hsl
      have : 2^32 - 1 ≤ Usize.max := by scalar_tac
      omega
  | Large neg mag =>
    obtain ⟨h1, h2, h3, h4⟩ := h
    have hpos : 0 < num mag.val := by split at h4 <;> omega
    have hne : mag.val ≠ [] := fun h => by rw [h] at hpos; simp at hpos
    have hdv := deref_val mag
    refine ⟨{ inline := Array.repeat 2#usize ZERO, len := 0#usize, large := alloc.vec.Vec.deref mag }, alloc.vec.Vec.deref mag, ?_, ?_, ?_, ?_, ?_⟩
    · unfold rezanova_bigint.repr.BigInt.parts
      have : decide (val (rezanova_bigint.repr.Repr.Large neg mag) < 0) = neg := by
        cases neg <;> simp [val] <;> omega
      rw [this]
    · unfold rezanova_bigint.repr.Mag.slice
      obtain ⟨b, hb, hb'⟩ := of_spec (core.slice.Slice.is_empty_spec (alloc.vec.Vec.deref mag))
      have hb' : b = false := by
        rw [← Bool.not_eq_true, hb']
        show ¬ (alloc.vec.Vec.deref mag).val.length = 0
        rw [hdv]; exact fun h => hne (List.length_eq_zero_iff.mp h)
      simp only [hb, bind_ok, hb', Bool.false_eq_true, ↓reduceIte]
    · rw [hdv]; cases neg <;> simp [val]
    · rw [hdv]; exact h1
    · show (alloc.vec.Vec.deref mag).val.length + 2 ≤ _; rw [hdv]; exact h2

/-! ### The facts of step B1 -/

theorem zero_fact : ∃ x, integer64.integers.zero = ok x ∧ Fine x ∧ val x = 0 :=
  ⟨_, rfl, by unfold rezanova_bigint.repr.BigInt.ZERO; trivial, by unfold rezanova_bigint.repr.BigInt.ZERO; rfl⟩
theorem one_fact : ∃ x, integer64.integers.one = ok x ∧ Fine x ∧ val x = 1 :=
  ⟨_, rfl, by unfold rezanova_bigint.repr.BigInt.ONE; trivial, by unfold rezanova_bigint.repr.BigInt.ONE; rfl⟩
theorem from_i64_fact (k : I64) : ∃ x, integer64.integers.from_i64 k = ok x ∧ Fine x ∧ val x = k.val := ⟨_, rfl, trivial, rfl⟩

theorem size_fact {x : Big} (h : Fine x) : bits (val x) < 2^50 := by
  cases x with
  | Small v =>
    have := i64_range v
    have : bits v.val ≤ 64 := by rw [bits_le]; omega
    show bits v.val < 2^50
    omega
  | Large neg mag =>
    obtain ⟨-, -, h3, -⟩ := h
    cases neg
    · exact h3
    · show bits (-(num mag.val : ℤ)) < 2^50
      rw [bits_neg]; exact h3

/-- A large number is not zero. -/
theorem large_pos {neg : Bool} {mag : alloc.vec.Vec Digit} (h : Fine (.Large neg mag)) : 2^63 ≤ num mag.val := by
  obtain ⟨-, -, -, h4⟩ := h
  split at h4 <;> omega

theorem clone_fact (x : Big) : integer64.integers.copy x = ok x := by
  unfold integer64.integers.copy rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone rezanova_bigint.repr.Repr.Insts.CoreCloneClone.clone
  cases x with
  | Small v => simp [lift, core.clone.impls.CloneI64.clone]
  | Large neg mag =>
    simp only [lift, bind_ok]
    rw [show alloc.vec.CloneVec.clone _ mag = _ from clone_vec CloneDigit clone_digit mag]; simp [core.clone.impls.CloneBool.clone]

theorem is_zero_fact {x : Big} (h : Fine x) : integer64.integers.is_zero x = ok (decide (val x = 0)) := by
  unfold integer64.integers.is_zero rezanova_bigint.repr.BigInt.is_zero
  cases x with
  | Small v =>
    dsimp only
    split
    · exact congrArg ok (decide_eq_true rfl).symm
    · next hv =>
      have : v.val ≠ 0 := fun h' => hv (IScalar.eq_of_val_eq (by rw [h']; rfl))
      simp [val, this]
  | Large neg mag =>
    have := large_pos h
    have : ¬ val (rezanova_bigint.repr.Repr.Large neg mag) = 0 := by cases neg <;> simp [val] <;> omega
    simp [this]

theorem is_negative_eq (x : Big) (h : Fine x) : rezanova_bigint.repr.BigInt.is_negative x = ok (decide (val x < 0)) := by
  unfold rezanova_bigint.repr.BigInt.is_negative
  cases x with
  | Small v =>
    have : (v < 0#i64) ↔ val (rezanova_bigint.repr.Repr.Small v) < 0 := IScalar.lt_equiv _ _
    simp only [this]
  | Large neg mag =>
    have := large_pos h
    cases neg <;> simp [val] <;> omega

theorem signum_fact {x : Big} (h : Fine x) : ∃ s, integer64.integers.signum x = ok s ∧ s.val = (val x).sign := by
  have hz : rezanova_bigint.repr.BigInt.is_zero x = ok (decide (val x = 0)) := is_zero_fact h
  unfold integer64.integers.signum rezanova_bigint.repr.BigInt.signum
  simp only [hz, is_negative_eq x h, bind_ok]
  rcases lt_trichotomy (val x) 0 with h' | h' | h'
  · refine ⟨(-1)#i32, ?_, by rw [Int.sign_eq_neg_one_of_neg h']; rfl⟩
    simp [h', h'.ne]
  · refine ⟨0#i32, ?_, by rw [h']; rfl⟩
    simp [h']
  · refine ⟨1#i32, ?_, by rw [Int.sign_eq_one_of_pos h']; rfl⟩
    simp [h'.ne', not_lt.mpr h'.le]

theorem top_bits_fact {x : Big} (h : Fine x) : ∃ r, integer64.integers.top_bits x = ok r ∧ TopBits (val x) r := by
  apply of_spec
  unfold integer64.integers.top_bits rezanova_bigint.arith.BigInt.top_bits
  cases x with
  | Small v =>
    rw [show rezanova_bigint.repr.BigInt.to_i64 (.Small v) = ok (some v) from rfl, bind_ok]
    dsimp only
    step with (magnitude_spec v) as ⟨m, hm⟩
    have hb : bits (m.val : ℤ) = bits v.val := by rw [hm, bits_natAbs]
    have hb64 : bits (m.val : ℤ) ≤ 64 := by rw [bits_le, Int.natAbs_natCast]; exact m.hBounds
    split
    · next h =>
      have h0 : m.val = 0 := by rw [h]; rfl
      rw [WP.spec_ok]
      refine top_short (by show bits v.val ≤ 64; omega) ?_
      show 0 = v.val.natAbs * _
      rw [← hm, h0, Nat.zero_mul]
    · next h =>
      have h0 : m.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
      have hlz := leading_zeros_u64 m
      generalize core.num.U64.leading_zeros m = up at hlz ⊢
      have hpos := bits_pos (z := (m.val : ℤ)) (by exact_mod_cast h0)
      have hlt := lt_two_pow_bits (m.val : ℤ)
      rw [Int.natAbs_natCast] at hlt
      have hfit : m.val * 2^up.val < 2^64 := by
        calc m.val * 2^up.val < 2^(bits (m.val : ℤ)) * 2^up.val := Nat.mul_lt_mul_of_pos_right hlt (by positivity)
          _ = 2^64 := by rw [← pow_add]; congr 1; omega
      simp only [lift, bind_ok]
      step with (shl_u64 (x := m) (k := up) (by omega) hfit) as ⟨r, hr⟩
      refine top_short (by show bits v.val ≤ 64; omega) ?_
      show r.val = v.val.natAbs * 2^(64 - bits v.val)
      rw [hr, hm, hlz, hb]
  | Large neg mag =>
    obtain ⟨m, s, hp, hs, hsv, hsc, hsl⟩ := parts_spec h
    rw [show rezanova_bigint.repr.BigInt.to_i64 (.Large neg mag) = ok none from rfl, bind_ok]
    dsimp only
    rw [hp, bind_ok]
    change ((do let s ← rezanova_bigint.repr.Mag.slice m; rezanova_bigint.arith.slice_top s) : Result (U64 × Bool)) ⦃ r => TopBits _ r ⦄
    rw [hs, bind_ok]
    have hbig : 2^63 ≤ num s.val := by
      rw [hsv]
      obtain ⟨-, -, -, h4⟩ := h
      cases neg
      · have h4 : 2^63 ≤ num mag.val := h4
        show 2^63 ≤ (num mag.val : ℤ).natAbs; omega
      · have h4 : 2^63 < num mag.val := h4
        show 2^63 ≤ (-(num mag.val : ℤ)).natAbs; omega
    have hlen : 64 ≤ BITS * s.val.length := by
      by_contra hc
      have h1 := num_lt s.val
      have h2 : 2^(BITS * s.val.length) ≤ 2^63 := Nat.pow_le_pow_right (by norm_num) (by omega)
      rw [width] at h1; omega
    apply WP.spec_mono (slice_top_spec s hsc hlen hsl)
    intro r hr
    have e : (num s.val : ℤ) = ((val (rezanova_bigint.repr.Repr.Large neg mag)).natAbs : ℤ) := by rw [hsv]
    unfold TopBits at hr ⊢
    rw [e, bits_natAbs, Int.natAbs_natCast] at hr
    exact hr

theorem bit_len_fact {x : Big} (h : Fine x) : ∃ n, integer64.integers.bit_len x = ok n ∧ n.val = bits (val x) := by
  apply of_spec
  unfold integer64.integers.bit_len rezanova_bigint.repr.BigInt.bit_len
  cases x with
  | Small v =>
    dsimp only
    step with (magnitude_spec v) as ⟨m, hm⟩
    have hlz := leading_zeros_u64 m
    have hb : bits (m.val : ℤ) ≤ 64 := by rw [bits_le, Int.natAbs_natCast]; exact m.hBounds
    have he : bits (m.val : ℤ) = bits (val (.Small v)) := by
      show _ = bits v.val
      rw [hm, bits_natAbs]
    simp only [lift, bind_ok]
    step as ⟨i, hi⟩
    have := core.convert.num.FromU64U32.from_val_eq i
    omega
  | Large neg mag =>
    obtain ⟨h1, h2, h3, h4⟩ := h
    have hdv := deref_val mag
    dsimp only
    apply WP.spec_mono (bit_len_spec (alloc.vec.Vec.deref mag) (by rw [hdv]; exact h1)
      (by show (alloc.vec.Vec.deref mag).val.length < _; rw [hdv]; exact length_of_bits h1 h3))
    intro r hr
    rw [hr, hdv]
    cases neg
    · rfl
    · show _ = bits (-(num mag.val : ℤ)); rw [bits_neg]

theorem is_odd_fact {x : Big} (h : Fine x) : integer64.integers.is_odd x = ok (decide (val x % 2 = 1)) := by
  have even : rezanova_bigint.repr.BigInt.is_even x = ok (decide (val x % 2 = 0)) := by
    unfold rezanova_bigint.repr.BigInt.is_even
    cases x with
    | Small v =>
      dsimp only
      simp only [lift, bind_ok]
      congr 1; exact decide_eq_decide.mpr (i64_even v)
    | Large neg mag =>
      have hp := large_pos h
      obtain ⟨d, t, hdt⟩ : ∃ d t, mag.val = d :: t := by
        cases hm : mag.val with
        | nil => rw [hm] at hp; simp at hp
        | cons d t => exact ⟨d, t, rfl⟩
      have hlen : 0 < mag.length := by show 0 < mag.val.length; rw [hdt]; simp
      dsimp only
      obtain ⟨e, he, hev⟩ := of_spec (alloc.vec.Vec.index_usize_spec mag 0#usize (by simpa using hlen))
      have hev : e = d := by rw [hev]; simp [hdt]
      rw [alloc.vec.Vec.index_slice_index, he]
      simp only [lift, bind_ok]
      congr 1; apply decide_eq_decide.mpr
      have hand : (e &&& ONE).val = d.val % 2 := by rw [UScalar.val_and, hev]; exact Nat.and_one_is_mod _
      have hn : num mag.val % 2 = d.val % 2 := by
        rw [hdt, num_cons, width, show (2:ℕ)^BITS = 2 * 2^(BITS-1) by rw [← pow_succ'], Nat.mul_assoc, Nat.add_mul_mod_self_left]
      have hv : val (rezanova_bigint.repr.Repr.Large neg mag) % 2 = 0 ↔ num mag.val % 2 = 0 := by
        cases neg <;> simp [val] <;> omega
      rw [hv, hn, ← hand]; exact digit_zero
  unfold integer64.integers.is_odd rezanova_bigint.repr.BigInt.is_odd
  rw [even]
  refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
  congr 1
  rcases Int.emod_two_eq_zero_or_one (val x) with h | h <;> simp [h]

/-- The lowest set bit of the absolute value, for the facts below. -/
theorem exact_of_natAbs {z : ℤ} {t : ℕ} (h1 : 2^t ∣ z.natAbs) (h2 : ¬ 2^(t+1) ∣ z.natAbs) :
    (2:ℤ)^t ∣ z ∧ ¬ (2:ℤ)^(t+1) ∣ z := by
  have e : ∀ k : ℕ, (2:ℤ)^k ∣ z ↔ 2^k ∣ z.natAbs := fun k => by
    rw [← Int.natAbs_dvd_natAbs, Int.natAbs_pow]; rfl
  exact ⟨(e t).mpr h1, fun h => h2 ((e (t+1)).mp h)⟩

theorem trailing_zeros_fact {x : Big} (h : Fine x) : ∃ r, integer64.integers.trailing_zeros x = ok r ∧
    match r with
    | none => val x = 0
    | some z => val x ≠ 0 ∧ (2:ℤ)^z.val ∣ val x ∧ ¬ (2:ℤ)^(z.val + 1) ∣ val x := by
  apply of_spec
  unfold integer64.integers.trailing_zeros rezanova_bigint.repr.BigInt.trailing_zeros
  cases x with
  | Small v =>
    dsimp only
    split
    · rw [WP.spec_ok]; rfl
    · next hv =>
      have hv : v.val ≠ 0 := fun h' => hv (IScalar.eq_of_val_eq (by rw [h']; rfl))
      step with (magnitude_spec v) as ⟨m, hm⟩
      obtain ⟨t, q, hq⟩ := odd_part (d := m.val) (by rw [hm]; exact Int.natAbs_ne_zero.mpr hv)
      obtain ⟨hz, ht⟩ := lowest_position_u64 hq
      simp only [lift, bind_ok]
      step as ⟨i, hi⟩
      have hi : i.val = t := by rw [hi, hz]; omega
      have hc := core.convert.num.FromU64U32.from_val_eq i
      show v.val ≠ 0 ∧ (2:ℤ)^(core.convert.num.FromU64U32.from i).val ∣ v.val ∧
        ¬ (2:ℤ)^((core.convert.num.FromU64U32.from i).val + 1) ∣ v.val
      rw [hc, hi]
      refine ⟨hv, exact_of_natAbs ?_ ?_⟩
      · rw [← hm, hq]; exact Dvd.intro _ rfl
      · rw [← hm, hq]; exact two_pow_exact
  | Large neg mag =>
    have hp := large_pos h
    obtain ⟨h1, h2, h3, h4⟩ := h
    have hdv := deref_val mag
    have hln : (alloc.vec.Vec.deref mag).length = mag.length := by
      show (alloc.vec.Vec.deref mag).val.length = _; rw [hdv]
    dsimp only
    step with (trailing_zeros_spec (alloc.vec.Vec.deref mag) (by rw [hdv]; omega) (by rw [hln]; exact length_of_bits h1 h3)
      (by omega)) as ⟨r, hr1, hr2⟩
    rw [hdv] at hr1 hr2
    have hn : (val (rezanova_bigint.repr.Repr.Large neg mag)).natAbs = num mag.val := by cases neg <;> simp [val]
    show val (rezanova_bigint.repr.Repr.Large neg mag) ≠ 0 ∧ _
    refine ⟨fun h0 => by rw [h0] at hn; have : 0 = num mag.val := hn; omega, exact_of_natAbs (by rw [hn]; exact hr1) (by rw [hn]; exact hr2)⟩

/-- **Each number has one stored form,** so equal numbers are stored alike. -/
theorem stored_once {x y : Big} (hx : Fine x) (hy : Fine y) (h : val x = val y) : x = y := by
  cases x with
  | Small v =>
    have hv := i64_range v
    cases y with
    | Small w => exact congrArg _ (IScalar.eq_of_val_eq h)
    | Large neg mag =>
      exfalso
      obtain ⟨-, -, -, h4⟩ := hy
      cases neg <;> simp [val] at h h4 <;> omega
  | Large neg mag =>
    cases y with
    | Small w =>
      exfalso
      have hv := i64_range w
      obtain ⟨-, -, -, h4⟩ := hx
      cases neg <;> simp [val] at h h4 <;> omega
    | Large neg' mag' =>
      have p := large_pos hx; have p' := large_pos hy
      obtain ⟨h1, -, -, -⟩ := hx
      obtain ⟨h1', -, -, -⟩ := hy
      have hneg : neg = neg' := by cases neg <;> cases neg' <;> simp [val] at h ⊢ <;> omega
      subst hneg
      have hn : num mag.val = num mag'.val := by cases neg <;> simpa [val] using h
      rw [alloc.vec.Vec.ext _ _ (clean_inj h1 h1' hn)]

theorem eq_fact {x y : Big} (hx : Fine x) (hy : Fine y) : integer64.integers.equal x y = ok (decide (val x = val y)) := by
  have hiff : val x = val y ↔ x = y := ⟨stored_once hx hy, fun h => by rw [h]⟩
  unfold integer64.integers.equal rezanova_bigint.repr.BigInt.Insts.CoreCmpPartialEqBigInt.eq
    rezanova_bigint.repr.Repr.Insts.CoreCmpPartialEqRepr.eq
  cases x with
  | Small v =>
    cases y with
    | Small w =>
      refine (ite_eq_left (show _ = _ from rfl)).trans ?_
      show ok (decide (v = w)) = _
      congr 1; apply decide_eq_decide.mpr
      exact ⟨fun h => by rw [h], fun h => IScalar.eq_of_val_eq h⟩
    | Large neg mag =>
      refine (ite_eq_right (by intro h; simp [rezanova_bigint.repr.Repr.read_discriminant] at h)).trans ?_
      congr 1; symm; rw [decide_eq_false_iff_not, hiff]; intro h; cases h
  | Large neg mag =>
    cases y with
    | Small w =>
      refine (ite_eq_right (by intro h; simp [rezanova_bigint.repr.Repr.read_discriminant] at h)).trans ?_
      congr 1; symm; rw [decide_eq_false_iff_not, hiff]; intro h; cases h
    | Large neg' mag' =>
      refine (ite_eq_left (show _ = _ from rfl)).trans ?_
      dsimp only
      have hv : alloc.vec.partial_eq.PartialEqVec.eq EqDigit mag mag' = ok (decide (mag.val = mag'.val)) := vec_eq _ eq_digit _ _
      by_cases hn : neg = neg'
      · subst hn
        have : core.cmp.impls.PartialEqBool.eq neg neg = ok true := by cases neg <;> rfl
        rw [this]
        refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
        refine (ite_eq_left rfl).trans (hv.trans ?_)
        congr 1; apply decide_eq_decide.mpr
        rw [hiff]
        exact ⟨fun h => by rw [alloc.vec.Vec.ext _ _ h], fun h => by injection h with _ h; rw [h]⟩
      · have : core.cmp.impls.PartialEqBool.eq neg neg' = ok false := by cases neg <;> cases neg' <;> first | rfl | exact absurd rfl hn
        rw [this]
        refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
        refine (ite_eq_right (by simp)).trans ?_
        congr 1; symm; rw [decide_eq_false_iff_not, hiff]
        intro h; injection h with h _; exact hn h

/-- Comparing by sign and absolute value is comparing the numbers. -/
theorem compare_parts (a b : ℤ) : (if a < 0 then (if b < 0 then compare b.natAbs a.natAbs else Ordering.lt)
    else if b < 0 then Ordering.gt else compare a.natAbs b.natAbs) = compare a b := by
  rcases lt_trichotomy a b with h | h | h
  · rw [compare_lt_iff_lt.mpr h]
    split <;> split <;> first | rfl | (exact compare_lt_iff_lt.mpr (by omega)) | omega
  · subst h; split <;> simp
  · rw [compare_gt_iff_gt.mpr h]
    split <;> split <;> first | rfl | (exact compare_gt_iff_gt.mpr (by omega)) | omega

theorem cmp_fact {x y : Big} (hx : Fine x) (hy : Fine y) : integer64.integers.compare x y = ok (compare (val x) (val y)) := by
  obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec hx
  obtain ⟨m', s', q1, q2, q3, q4, q5⟩ := parts_spec hy
  obtain ⟨c, hc, hc'⟩ := of_spec (cmp_spec s s' p4 q4)
  obtain ⟨c', hc1, hc1'⟩ := of_spec (cmp_spec s' s q4 p4)
  have by_parts : (do
      let (an, m) ← rezanova_bigint.repr.BigInt.parts x
      let (bn, m1) ← rezanova_bigint.repr.BigInt.parts y
      if an then
        if bn then do
          let s ← rezanova_bigint.repr.Mag.slice m1
          let s1 ← rezanova_bigint.repr.Mag.slice m
          rezanova_bigint.nat.cmp s s1
        else ok Ordering.lt
      else if bn then ok Ordering.gt
        else do
          let s ← rezanova_bigint.repr.Mag.slice m
          let s1 ← rezanova_bigint.repr.Mag.slice m1
          rezanova_bigint.nat.cmp s s1 : Result Ordering) = ok (compare (val x) (val y)) := by
    simp only [p1, q1, bind_ok]
    rw [← compare_parts]
    by_cases h1 : val x < 0 <;> by_cases h2 : val y < 0 <;>
      simp [h1, h2, p2, q2, hc, hc1, hc', hc1', p3, q3]
  unfold integer64.integers.compare rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp
  cases x with
  | Small v =>
    cases y with
    | Small w => simp [rezanova_bigint.repr.BigInt.small]; rfl
    | Large neg mag => simpa [rezanova_bigint.repr.BigInt.small] using by_parts
  | Large neg mag =>
    cases y with
    | Small w => simpa [rezanova_bigint.repr.BigInt.small] using by_parts
    | Large neg' mag' => simpa [rezanova_bigint.repr.BigInt.small] using by_parts

/-- ±|z| with the sign of z is z. -/
theorem sign_abs (z : ℤ) : (if decide (z < 0) = true then -(z.natAbs : ℤ) else z.natAbs) = z := by
  by_cases h : z < 0
  · rw [ite_eq_left (decide_eq_true h)]; omega
  · rw [ite_eq_right (by simp [h])]; omega

/-- A short number, or one whose digits are in memory. -/
theorem short_or_long (x : Big) : (∃ v, x = .Small v) ∨ rezanova_bigint.repr.BigInt.to_i64 x = ok none := by
  cases x with
  | Small v => exact .inl ⟨v, rfl⟩
  | Large _ _ => exact .inr rfl

/-- `<<` on an `i64` when nothing is lost. -/
theorem i64_shl (v : I64) (k : U64) (hk : k.val < 64) (h1 : -2^63 ≤ v.val * 2^k.val) (h2 : v.val * 2^k.val < 2^63) :
    ∃ w : I64, v <<< k = ok w ∧ w.val = v.val * 2^k.val := by
  refine ⟨⟨v.bv.shiftLeft k.val⟩, ?_, ?_⟩
  · show IScalar.shiftLeft v k.val = _
    unfold IScalar.shiftLeft
    exact ite_eq_left hk
  · show (v.bv <<< k.val).toInt = v.bv.toInt * 2^k.val
    have h1 : -2^63 ≤ v.bv.toInt * 2^k.val := h1
    have h2 : v.bv.toInt * 2^k.val < 2^63 := h2
    have e : ((v.bv.toNat <<< k.val : ℕ) : ℤ) = (v.bv.toNat : ℤ) * 2^k.val := by rw [Nat.shiftLeft_eq]; push_cast; rfl
    rw [BitVec.toInt_eq_toNat_bmod, BitVec.toNat_shiftLeft, Int.natCast_mod, Int.emod_bmod, e, ← Int.bmod_mul_bmod,
      ← BitVec.toInt_eq_toNat_bmod]
    exact Int.bmod_eq_of_le (by simpa using h1) (by simpa using h2)

/-- The shift of a number through its digits. -/
theorem shl_digits {x : Big} {k : U64} (h : Fine x) (hb : bits (val x) + k.val ≤ 2^30) (h0 : val x ≠ 0) :
    (do
      let (neg, m) ← rezanova_bigint.repr.BigInt.parts x
      let s ← rezanova_bigint.repr.Mag.slice m
      let v ← rezanova_bigint.nat.shift.shl s k
      rezanova_bigint.repr.BigInt.from_parts neg v) ⦃ y => Fine y ∧ val y = val x * 2^k.val ⦄ := by
  obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec h
  rw [p1, bind_ok]
  change Bind.bind (rezanova_bigint.repr.Mag.slice m) _ ⦃ _ ⦄
  rw [p2, Aeneas.Std.bind_tc_ok]
  have hbn : bits (num s.val : ℤ) = bits (val x) := by rw [p3, bits_natAbs]
  have hsn : s.val ≠ [] := fun h' => by
    rw [h'] at p3; exact h0 (Int.natAbs_eq_zero.mp p3.symm)
  have hlt := lt_two_pow_bits (num s.val : ℤ)
  rw [hbn, Int.natAbs_natCast] at hlt
  have hsl : s.length ≤ bits (val x) / BITS + 1 := by
    apply clean_length p4
    exact lt_of_lt_of_le hlt (Nat.pow_le_pow_right (by norm_num) (by rw [width]; omega))
  step with (shl_spec s k hsn (by omega)) as ⟨v, hv1, hv2, hv3⟩
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  have hvb : bits (num v.val : ℤ) = bits (val x) + k.val := by
    rw [hv1]; push_cast; rw [bits_shift (by rw [p3]; simpa using h0), ← hbn]
  apply WP.spec_mono (from_parts_spec (decide (val x < 0)) v (n := v.length) (by
    have := num_lt v.val; rwa [width] at this) (by omega) (by rw [hvb]; omega))
  rintro r ⟨r1, r2⟩
  refine ⟨r1, ?_⟩
  rw [r2, hv1, p3]
  conv_rhs => rw [← sign_abs (val x)]
  split <;> push_cast <;> ring

theorem shl_fact {x : Big} {k : U64} (h : Fine x) (hb : bits (val x) + k.val ≤ 2^30) :
    ∃ y, integer64.integers.shl x k = ok y ∧ Fine y ∧ val y = val x * 2^k.val := by
  apply of_spec
  have hz : rezanova_bigint.repr.BigInt.is_zero x = ok (decide (val x = 0)) := is_zero_fact h
  have hcl : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x := clone_fact x
  unfold integer64.integers.shl rezanova_bigint.ops.BigInt.shl
  rw [hz, hcl, bind_ok]
  by_cases h0 : val x = 0
  · rw [ite_eq_left (by simp [h0]), WP.spec_ok]
    exact ⟨h, by rw [h0, zero_mul]⟩
  · rw [ite_eq_right (by simp [h0])]
    split
    · next hk =>
      rw [WP.spec_ok]
      exact ⟨h, by rw [hk]; simp⟩
    · rcases short_or_long x with ⟨v, rfl⟩ | hlong
      · rw [show rezanova_bigint.repr.BigInt.to_i64 (.Small v) = ok (some v) from rfl, bind_ok]
        dsimp only
        obtain ⟨m, hm, hmv⟩ := of_spec (magnitude_spec v)
        rw [hm, bind_ok]
        have hlz := leading_zeros_u64 m
        have hmb : bits (m.val : ℤ) = bits v.val := by rw [hmv, bits_natAbs]
        simp only [lift, bind_ok]
        have hc := core.convert.num.FromU64U32.from_val_eq (core.num.U64.leading_zeros m)
        split
        · next hlt =>
          have hlt := (UScalar.lt_equiv _ _).mp hlt
          have hsum : bits v.val + k.val ≤ 63 := by omega
          have habs := lt_two_pow_bits v.val
          have hfit : v.val.natAbs * 2^k.val < 2^63 := by
            calc _ < 2^(bits v.val) * 2^k.val := Nat.mul_lt_mul_of_pos_right habs (by positivity)
              _ = 2^(bits v.val + k.val) := by rw [pow_add]
              _ ≤ 2^63 := Nat.pow_le_pow_right (by norm_num) hsum
          have hfit' : (v.val * 2^k.val).natAbs < 2^63 := by rw [Int.natAbs_mul, Int.natAbs_pow]; exact hfit
          obtain ⟨w, hw, hwv⟩ := i64_shl v k (by omega) (by omega) (by omega)
          rw [hw, bind_ok]
          show (ok (rezanova_bigint.repr.Repr.Small w) : Result Big) ⦃ _ ⦄
          rw [WP.spec_ok]
          exact ⟨trivial, hwv⟩
        · exact shl_digits h hb h0
      · rw [hlong, bind_ok]
        exact shl_digits h hb h0

/-- Rounding a negative number down, from its absolute value. -/
theorem floor_negative {z : ℤ} (hz : z < 0) (k : ℕ) :
    z / 2^k = if z.natAbs % 2^k ≠ 0 then -((z.natAbs / 2^k + 1 : ℕ) : ℤ) else -((z.natAbs / 2^k : ℕ) : ℤ) := by
  obtain ⟨n, rfl⟩ : ∃ n : ℕ, z = -(n : ℤ) := ⟨z.natAbs, by omega⟩
  have hn : (-(n : ℤ)).natAbs = n := by simp
  rw [hn]
  have hp : (0 : ℤ) < 2^k := by positivity
  have hd : (n : ℤ) = 2^k * ((n / 2^k : ℕ) : ℤ) + ((n % 2^k : ℕ) : ℤ) := by exact_mod_cast (Nat.div_add_mod n (2^k)).symm
  have hr : ((n % 2^k : ℕ) : ℤ) < 2^k := by exact_mod_cast Nat.mod_lt n (by positivity)
  rw [Nat.cast_add, Nat.cast_one]
  split
  · next h =>
    have h : 0 < ((n % 2^k : ℕ) : ℤ) := by exact_mod_cast Nat.pos_of_ne_zero h
    refine ((Int.ediv_emod_unique (r := 2^k - ((n % 2^k : ℕ) : ℤ)) hp).mpr ⟨?_, by omega, by omega⟩).1
    generalize ((n / 2^k : ℕ) : ℤ) = A at hd ⊢
    generalize ((n % 2^k : ℕ) : ℤ) = R at hd ⊢
    rw [hd]; ring
  · next h =>
    have h : n % 2^k = 0 := by by_contra h'; exact h h'
    rw [h] at hd
    refine ((Int.ediv_emod_unique (r := 0) hp).mpr ⟨?_, le_refl _, hp⟩).1
    generalize ((n / 2^k : ℕ) : ℤ) = A at hd ⊢
    rw [hd]; simp

/-- A number of an `i64` shifted right by 63 or more is 0 or −1, like by 63. -/
theorem floor_far {z : ℤ} (h1 : -2^63 ≤ z) (h2 : z < 2^63) {k : ℕ} (hk : 63 ≤ k) : z / 2^63 = z / 2^k := by
  have hle : (2:ℤ)^63 ≤ 2^k := pow_le_pow_right₀ (by norm_num) hk
  have far : ∀ m : ℤ, 2^63 ≤ m → z / m = if z < 0 then -1 else 0 := fun m hm => by
    split
    · exact ((Int.ediv_emod_unique (r := z + m) (by omega)).mpr ⟨by ring, by omega, by omega⟩).1
    · exact Int.ediv_eq_zero_of_lt (by omega) (by omega)
  rw [far _ (le_refl _), far _ hle]

theorem shr_floor_fact {x : Big} (k : U64) (h : Fine x) :
    ∃ y, integer64.integers.shr_floor x k = ok y ∧ Fine y ∧ val y = val x / 2^k.val := by
  apply of_spec
  have hz : rezanova_bigint.repr.BigInt.is_zero x = ok (decide (val x = 0)) := is_zero_fact h
  have hcl : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x := clone_fact x
  unfold integer64.integers.shr_floor rezanova_bigint.ops.BigInt.shr_floor
  rw [hz, hcl]
  split
  · next hk => rw [WP.spec_ok]; exact ⟨h, by rw [hk]; simp⟩
  · next hk =>
    have hk : 0 < k.val := Nat.pos_of_ne_zero fun h' => hk (UScalar.eq_of_val_eq (by rw [h']; rfl))
    rw [bind_ok]
    by_cases h0 : val x = 0
    · rw [ite_eq_left (by simp [h0]), WP.spec_ok]
      exact ⟨h, by rw [h0]; simp⟩
    · rw [ite_eq_right (by simp [h0])]
      rcases short_or_long x with ⟨v, rfl⟩ | hlong
      · rw [show rezanova_bigint.repr.BigInt.to_i64 (.Small v) = ok (some v) from rfl, bind_ok]
        obtain ⟨r1, r2⟩ := i64_range v
        obtain ⟨n, hn, hn1, hn2⟩ : ∃ n : U64, (if k < 63#u64 then ok k else ok 63#u64) = ok n ∧ n.val < 64 ∧
            v.val / 2^n.val = v.val / 2^k.val := by
          by_cases hlt : k.val < 63
          · exact ⟨k, ite_eq_left ((UScalar.lt_equiv _ _).mpr hlt), by omega, rfl⟩
          · exact ⟨63#u64, ite_eq_right fun h' => hlt ((UScalar.lt_equiv _ _).mp h'), by simp, floor_far r1 r2 (by omega)⟩
        dsimp only
        rw [hn, bind_ok]
        step with (I64.ShiftRight_spec v n hn1) as ⟨w, hw, _⟩
        show (ok (rezanova_bigint.repr.Repr.Small w) : Result Big) ⦃ _ ⦄
        rw [WP.spec_ok]
        refine ⟨trivial, ?_⟩
        show w.val = v.val / 2^k.val
        rw [hw, Int.shiftRight_eq_div_pow, ← hn2]; norm_cast
      rw [hlong, bind_ok]
      obtain ⟨m, s, p1, p2, p3, p4, p5⟩ := parts_spec h
      have hbn : bits (num s.val : ℤ) = bits (val x) := by rw [p3, bits_natAbs]
      have hsz := size_fact h
      have hlt := num_lt s.val
      rw [width] at hlt
      have hslen : s.val.length = s.length := rfl
      have hpos : 0 < num s.val := by rw [p3]; exact Int.natAbs_pos.mpr h0
      obtain ⟨q, hq, hq1, hq2, hq3⟩ := of_spec (shr_spec s k (by omega))
      obtain ⟨b, hb, hb'⟩ := of_spec (low_bits_nonzero_spec s k (by omega))
      rw [p1, bind_ok]
      change Bind.bind (rezanova_bigint.repr.Mag.slice m) _ ⦃ _ ⦄
      rw [p2, Aeneas.Std.bind_tc_ok, hq]
      simp only [bind_ok]
      have hhalf : num s.val / 2^k.val ≤ num s.val / 2 :=
        Nat.div_le_div_left (by calc 2 = 2^1 := rfl
                                     _ ≤ 2^k.val := Nat.pow_le_pow_right (by norm_num) hk) (by norm_num)
      have small : ∀ n : ℕ, n ≤ num s.val → n < 2^(BITS * s.length) ∧ bits (n : ℤ) < 2^50 := fun n hn => by
        refine ⟨by rw [hslen] at hlt; omega, ?_⟩
        have : bits (n : ℤ) ≤ bits (num s.val : ℤ) := by
          rw [bits_le, Int.natAbs_natCast]
          have := lt_two_pow_bits (num s.val : ℤ)
          rw [Int.natAbs_natCast] at this; omega
        omega
      by_cases hneg : val x < 0
      · have hd : decide (val x < 0) = true := decide_eq_true hneg
        rw [hd]
        have hfl := floor_negative hneg k.val
        rw [← p3] at hfl
        by_cases hlow : num s.val % 2^k.val ≠ 0
        · have hbt : b = true := by rw [hb']; exact decide_eq_true hlow
          rw [ite_eq_left hlow] at hfl
          have hdq := deref_val q
          have hdl : (alloc.vec.Vec.deref q).length = q.length := by
            show (alloc.vec.Vec.deref q).val.length = _; rw [hdq]
          obtain ⟨v, hv, hv1, hv2⟩ := of_spec (add_one_spec (alloc.vec.Vec.deref q) (by omega))
          rw [hdq, hq1] at hv1
          obtain ⟨n1, n2⟩ := small (num v.val) (by
            rw [hv1]
            omega)
          obtain ⟨r, hr, r1, r2⟩ := of_spec (from_parts_spec true v n1 (by omega) n2)
          simp only [↓reduceIte, hb, bind_ok, hbt, hv, hr]
          change (if true = true then ok r else ok r) ⦃ _ ⦄
          rw [ite_eq_left rfl, WP.spec_ok]
          refine ⟨r1, ?_⟩
          rw [r2, hfl, hv1]; simp
        · have hbf : b = false := by rw [hb']; exact decide_eq_false hlow
          rw [ite_eq_right hlow] at hfl
          obtain ⟨n1, n2⟩ := small (num q.val) (by rw [hq1]; omega)
          obtain ⟨r, hr, r1, r2⟩ := of_spec (from_parts_spec true q n1 (by omega) n2)
          simp only [↓reduceIte, hb, bind_ok, hbf, Bool.false_eq_true, hr]
          change (if false = true then ok r else ok r) ⦃ _ ⦄
          rw [ite_eq_right (by simp), WP.spec_ok]
          refine ⟨r1, ?_⟩
          rw [r2, hfl, hq1]; simp
      · have hd : decide (val x < 0) = false := decide_eq_false hneg
        rw [hd]
        obtain ⟨n1, n2⟩ := small (num q.val) (by rw [hq1]; omega)
        obtain ⟨r, hr, r1, r2⟩ := of_spec (from_parts_spec false q n1 (by omega) n2)
        simp only [Bool.false_eq_true, ↓reduceIte, bind_ok, hr]
        change (if false = true then ok r else ok r) ⦃ _ ⦄
        rw [ite_eq_right (by simp), WP.spec_ok]
        refine ⟨r1, ?_⟩
        have hx : val x = ((val x).natAbs : ℤ) := by omega
        rw [r2, hq1, p3, hx]; simp

/-- bigint's operations, as they are translated with this digit size. Sums, products and division are not part of step B1:
here they only fail. -/
noncomputable def ops : Ops where
  T := Big
  zero := integer64.integers.zero
  one := integer64.integers.one
  from_i64 := integer64.integers.from_i64
  clone := integer64.integers.copy
  is_zero := integer64.integers.is_zero
  is_odd := integer64.integers.is_odd
  signum := integer64.integers.signum
  top_bits := integer64.integers.top_bits
  bit_len := integer64.integers.bit_len
  trailing_zeros := integer64.integers.trailing_zeros
  eq := integer64.integers.equal
  cmp := integer64.integers.compare
  shl := integer64.integers.shl
  shr_floor := integer64.integers.shr_floor
  neg _ := fail .panic
  add _ _ := fail .panic
  sub _ _ := fail .panic
  mul _ _ := fail .panic
  div_rem _ _ := fail .panic

/-- **Step B1: the facts A1 to A4 hold for bigint's own code.** -/
noncomputable def known : Known ops where
  val := val
  fine := Fine
  size := size_fact
  zero := zero_fact
  one := one_fact
  from_i64 := from_i64_fact
  clone := fun {x} _ => clone_fact x
  is_zero := is_zero_fact
  is_odd := is_odd_fact
  signum := signum_fact
  top_bits := top_bits_fact
  bit_len := bit_len_fact
  trailing_zeros := trailing_zeros_fact
  eq := eq_fact
  cmp := cmp_fact
  shl := shl_fact
  shr_floor := fun k => shr_floor_fact k

/-- The same, as a theorem for the list of what is proved. -/
theorem step_b1 : Nonempty (Known ops) := ⟨known⟩

end BigInt64
