-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s basic squaring with 64-bit digits: `square_basecase_into` (`crates/rezanova-bigint/src/nat/mul.rs`;
step B1 of the roadmap). It adds the products of different digits, doubles them, and adds the squares of the digits. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Digits
import Proofs.Mul64
open Aeneas Aeneas.Std Result
open bigint64 Bigint Digits

set_option maxRecDepth 4096

namespace Square64

-- <digit size>
abbrev Digit := U64
local notation "BITS" => 64
local notation "ZERO" => 0#u64
theorem width : UScalarTy.U64.numBits = BITS := rfl
theorem digit_top : U64.size = 2^BITS := by simp [U64.size, U64.numBits]
theorem digit_size : UScalar.size UScalarTy.U64 = 2^BITS := by simp [UScalar.size_def]
theorem digit_max : UScalar.max UScalarTy.U64 = 2^BITS - 1 := by rw [UScalar.max_def]; rfl
abbrev CloneDigit := core.clone.CloneU64
abbrev plus_carry (a b : Digit) : Digit × Bool := core.num.U64.overflowing_add a b
abbrev as_digit (c : Bool) : Digit := core.convert.num.FromU64Bool.from c
/-- A digit plus a digit, and the carry as a digit. -/
theorem add_spec (a b : Digit) : (core.num.U64.overflowing_add a b).1.val +
    2^BITS * (core.convert.num.FromU64Bool.from (core.num.U64.overflowing_add a b).2).val = a.val + b.val := by
  have h := core.num.U64.overflowing_add_eq a b
  simp only [digit_max, digit_size] at h
  have cv : ∀ x : Bool, (core.convert.num.FromU64Bool.from x).val = if x = true then 1 else 0 := by
    intro x; cases x <;> rfl
  rw [cv]
  generalize core.num.U64.overflowing_add a b = p at h ⊢
  obtain ⟨s, c⟩ := p
  dsimp only at h ⊢
  split at h <;> obtain ⟨h, rfl⟩ := h
  · rw [ite_eq_left rfl]; omega
  · rw [ite_eq_right (by simp)]; omega
-- </digit size>

theorem limb_bits : limb.LIMB_BITS.val = BITS := by unfold limb.LIMB_BITS; rfl

/-- The two ways to write a number by its digits agree. -/
theorem val_num (s : Slice Digit) : Words64.val s = num s.val := by
  have h : ∀ n ≤ s.val.length, Words64.sum (Words64.of s) n = num (s.val.take n) := by
    intro n hn
    induction n with
    | zero => simp
    | succ n ih =>
      rw [Words64.sum_succ, ih (by omega), num_take_succ, dite_eq_left (by omega : n < s.val.length), width,
        Words64.of_eq s n (by exact hn)]
      ring
  rw [Words64.val_eq, h _ (le_refl _)]
  congr 1; exact List.take_of_length_le (le_refl _)

/-! ### The products of different digits -/

theorem off_drop (a : List Digit) {i : ℕ} (h : i < a.length) :
    off (a.drop i) = 2^BITS * (a[i].val * num (a.drop (i+1))) + 2^(2 * BITS) * off (a.drop (i+1)) := by
  rw [← List.getElem_cons_drop h]; rfl

/-- A list whose number is 0 holds only zeros. -/
theorem zeros_of_num {l : List Digit} (h : num l = 0) (i : ℕ) (hi : i < l.length) : l[i].val = 0 := by
  have h1 := num_take_succ l i
  rw [dite_eq_left hi, num_take, h, Nat.zero_mod, width] at h1
  by_contra hc
  have : 0 < 2^(BITS * i) * l[i].val := Nat.mul_pos (by positivity) (Nat.pos_of_ne_zero hc)
  omega

/-- One row: a window of m digits is replaced, and the carry goes into the zero above it. -/
theorem write_row {r s1 : List Digit} (carry : Digit) {i m : ℕ} (hs : s1.length = m) (hl : i + m < r.length)
    (h0 : num (r.drop (i + m)) = 0) :
    ((r.setSlice! i s1).set (i + m) carry).length = r.length ∧
    num (((r.setSlice! i s1).set (i + m) carry).drop (i + m + 1)) = 0 ∧
    num ((r.setSlice! i s1).set (i + m) carry) + 2^(BITS * i) * num ((r.drop i).take m) =
      num r + 2^(BITS * i) * (num s1 + carry.val * 2^(BITS * m)) := by
  have hwin := num_window r s1 (i := i) (by omega)
  have hl' : (r.setSlice! i s1).length = r.length := List.length_setSlice! _ _ _
  have hdrop : ∀ k, i + m ≤ k → (r.setSlice! i s1).drop k = r.drop k := by
    intro k hk
    have : r.setSlice! i s1 = (r.take i ++ s1) ++ r.drop (i + m) := by
      simp only [List.setSlice!]
      rw [show min s1.length (r.length - i) = m by omega, List.take_of_length_le (l := s1) (le_of_eq hs)]
    have hp : (r.take i ++ s1).length = i + m := by rw [List.length_append, List.length_take]; omega
    rw [this, List.drop_append, List.drop_eq_nil_of_le (by omega), List.nil_append, List.drop_drop, hp]
    congr 1; omega
  have h1 : num ((r.setSlice! i s1).drop (i + m)) = 0 := by rw [hdrop _ (le_refl _)]; exact h0
  have hz : ((r.setSlice! i s1)[i + m]'(by omega)).val = 0 := by
    have := zeros_of_num h1 0 (by rw [List.length_drop]; omega)
    simpa using this
  have hset := num_set (r.setSlice! i s1) (i := i + m) carry (by omega)
  rw [hz, Nat.mul_zero, Nat.add_zero, width] at hset
  subst hs
  rw [width] at hwin
  refine ⟨by rw [List.length_set, hl'], ?_, ?_⟩
  · rw [List.drop_set_of_lt (by omega), hdrop _ (by omega), ← List.drop_drop, num_drop, h0, Nat.zero_div]
  · have hpow : (2:ℕ)^(BITS * (i + s1.length)) = 2^(BITS * i) * 2^(BITS * s1.length) := by rw [← pow_add]; congr 1; ring
    rw [hset, hpow]
    calc _ = (num (r.setSlice! i s1) + 2^(BITS * i) * num ((r.drop i).take s1.length)) +
          2^(BITS * i) * (carry.val * 2^(BITS * s1.length)) := by ring
      _ = _ := by rw [hwin]; ring

theorem pow_row (i : ℕ) : (2:ℕ)^(BITS * (2 * i + 1)) = 2^(2 * BITS * i) * 2^BITS := by
  rw [← pow_add, show BITS * (2 * i + 1) = 2 * BITS * i + BITS by ring]

theorem row_sum (r P Q D R R' E : ℕ) : r + P * Q * (R * D) + P * R' * E = r + P * (Q * (D * R) + R' * E) := by ring

/-- The program for one row, whatever follows it (`k`). -/
theorem row_step {β : Type} (r rest : Slice Digit) (d : Digit) (i n : Usize) (hsum : 2 * i.val + 1 + rest.length = i.val + n.val)
    (hlen : i.val + n.val < r.length) (h0 : num (r.val.drop (i.val + n.val)) = 0) (hm : i.val + n.val + 1 ≤ Usize.max)
    (k : Slice Digit → Result β) {p : β → Prop}
    (hk : ∀ r2 : Slice Digit, r2.length = r.length → num (r2.val.drop (i.val + n.val + 1)) = 0 →
      num r2.val = num r.val + 2^(BITS * (2 * i.val + 1)) * (num rest.val * d.val) → k r2 ⦃ p ⦄) :
    (do
      let i3 ← 2#usize * i
      let i4 ← i3 + 1#usize
      let i5 ← i3 + 1#usize
      let i6 := Slice.len rest
      let i7 ← i5 + i6
      let (s, index_mut_back) ← core.slice.index.Slice.index_mut (core.slice.index.SliceIndexRangeUsizeSlice Digit) r
        { start := i4, «end» := i7 }
      let (carry, s1) ← nat.mul.mul_limb_add_in_place s rest d
      let i8 ← i + n
      let out1 := index_mut_back s1
      let s2 ← Slice.update out1 i8 carry
      k s2) ⦃ p ⦄ := by
  have hrl : r.val.length = r.length := rfl
  have hrl' : rest.len.val = rest.length := by scalar_tac
  step as ⟨i3, hi3⟩
  step as ⟨i4, hi4⟩
  step as ⟨i5, hi5⟩
  step as ⟨i7, hi7⟩
  have hi4 : i4.val = 2 * i.val + 1 := by omega
  have hi7 : i7.val = i4.val + rest.length := by omega
  have hle : i4 ≤ i7 := (UScalar.le_equiv _ _).mpr (by omega)
  step as ⟨w, back, hw, hwl, hback⟩
  have hwl : w.val.length = rest.length := by show w.length = _; rw [hwl]; show i7.val - i4.val = _; omega
  have hw : w.val = (r.val.drop i4.val).take rest.length := by
    rw [hw]; simp only [List.slice]; congr 1; omega
  have hwle : rest.length ≤ w.length := le_of_eq hwl.symm
  step with (Mul64.mul_limb_add_spec w rest d hwle) as ⟨carry, s1, k1, _, k2⟩
  have hs1l : s1.val.length = rest.length := by show s1.length = _; rw [k1]; exact hwl
  have k2 : num s1.val + carry.val * 2^(BITS * rest.length) = num w.val + num rest.val * d.val := by
    have e1 : Words64.sum (Words64.of s1) rest.length = num s1.val := by rw [← val_num, Words64.val_eq]; congr 1; exact hs1l.symm
    have e2 : Words64.sum (Words64.of w) rest.length = num w.val := by rw [← val_num, Words64.val_eq]; congr 1; exact hwl.symm
    rw [← e1, ← e2, ← val_num]; exact k2
  step as ⟨i8, hi8⟩
  have hi8 : i8.val = i4.val + rest.length := by omega
  have hbl : (back s1).val.length = r.length := by
    rw [hback, Slice.setSlice!_val, List.length_setSlice!]
  step as ⟨r2, hr2⟩
  have hr2 : r2.val = (r.val.setSlice! i4.val s1.val).set (i4.val + rest.length) carry := by
    rw [hr2, Slice.set_val_eq, hback, Slice.setSlice!_val, hi8]
  obtain ⟨f1, f2, f3⟩ := write_row (r := r.val) (s1 := s1.val) carry (i := i4.val) (m := rest.length) hs1l (by omega)
    (by rw [show i4.val + rest.length = i.val + n.val by omega]; exact h0)
  rw [← hr2] at f1 f2 f3
  refine hk r2 f1 (by rw [show i.val + n.val + 1 = i4.val + rest.length + 1 by omega]; exact f2) ?_
  rw [← hw, k2, Nat.mul_add] at f3
  rw [← hi4]; omega

theorem rows_spec (out a : Slice Digit) (n : Usize) (hn : n.val = a.length) (ho : out.length = 2 * a.length)
    (h0 : num out.val = 0) (hm : 2 * a.length + 1 ≤ Usize.max) :
    nat.mul.square_basecase_into_loop0 { start := 0#usize, «end» := n } out a n ⦃ r =>
      r.length = 2 * a.length ∧ num r.val = off a.val ⦄ := by
  have hla : a.val.length = a.length := rfl
  unfold nat.mul.square_basecase_into_loop0
  apply loop.spec_decr_nat (measure := fun x : core.ops.range.Range Usize × Slice Digit => a.length - x.1.start.val)
    (inv := fun x => x.1.end = n ∧ x.1.start.val ≤ a.length ∧ x.2.length = 2 * a.length ∧
      num (x.2.val.drop (x.1.start.val + a.length)) = 0 ∧
      num x.2.val + 2^(2 * BITS * x.1.start.val) * off (a.val.drop x.1.start.val) = off a.val)
  · rintro ⟨it, r⟩ ⟨h1, h2, h3, h4, h5⟩
    simp only at h1 h2 h3 h4 h5
    unfold nat.mul.square_basecase_into_loop0.body
    step as ⟨o, it', g1, g2⟩
    split at g1
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have hle' : it'.start.val ≤ a.length := by rw [g1]; exact hlt
      have hdec : a.length - it'.start.val < a.length - it.start.val := by omega
      have hidx : it'.start.val + a.length = it.start.val + n.val + 1 := by omega
      have hrl : r.val.length = 2 * a.length := h3
      have hod := off_drop a.val (i := it.start.val) (by omega)
      have hpow : (2:ℕ)^(2 * BITS * (it.start.val + 1)) = 2^(2 * BITS * it.start.val) * 2^(2 * BITS) := by
        rw [← pow_add]; congr 1
      have h4' : num (r.val.drop (it.start.val + 1 + a.length)) = 0 := by
        rw [show it.start.val + 1 + a.length = (it.start.val + a.length) + 1 by omega, ← List.drop_drop, num_drop, h4, Nat.zero_div]
      step as ⟨d, hd⟩
      rw [← hd] at hod
      -- A row that adds nothing.
      have skip : d.val * num (a.val.drop (it.start.val + 1)) = 0 →
          num r.val + 2^(2 * BITS * it'.start.val) * off (a.val.drop it'.start.val) = off a.val := fun h0 => by
        rw [g1, hpow, ← h5, hod, h0]; ring
      split
      · next h0 =>
        rw [WP.spec_ok]
        exact ⟨by rw [g2, h1], hle', h3, by show num (r.val.drop (it'.start.val + a.length)) = 0; rw [g1]; exact h4',
          skip (by rw [h0]; simp), hdec⟩
      · step as ⟨i2, hi2⟩
        step as ⟨rest, hrest⟩
        have hrest : rest.val = a.val.drop (it.start.val + 1) := by rw [hrest, hi2]
        have hrestl : rest.length = a.length - (it.start.val + 1) := by
          show rest.val.length = _; rw [hrest, List.length_drop, hla]
        step as ⟨b, hb⟩
        split
        · next hb' =>
          have hb' : rest.length = 0 := by rw [← hb]; exact hb'
          rw [WP.spec_ok]
          refine ⟨by rw [g2, h1], hle', h3, by show num (r.val.drop (it'.start.val + a.length)) = 0; rw [g1]; exact h4',
            skip ?_, hdec⟩
          rw [← hrest, List.length_eq_zero_iff.mp hb']; simp
        · have hsum : 2 * it.start.val + 1 + rest.length = it.start.val + n.val := by omega
          refine row_step r rest d it.start n hsum (by omega) (by rw [hn]; exact h4) (by omega) _ fun r2 f1 f2 f3 => ?_
          rw [WP.spec_ok]
          clear skip h4 h4'
          refine ⟨by rw [g2, h1], hle', ?_, ?_, ?_, hdec⟩
          · show r2.length = _; rw [f1, h3]
          · show num (r2.val.drop (it'.start.val + a.length)) = 0
            rw [hidx]; exact f2
          · show num r2.val + 2^(2 * BITS * it'.start.val) * off (a.val.drop it'.start.val) = off a.val
            rw [f3, g1, hpow, ← h5, hod, ← hrest, pow_row]
            exact row_sum _ _ _ _ _ _ _
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have he : it.start.val = a.length := by omega
      rw [WP.spec_ok]
      rw [he, List.drop_eq_nil_of_le (le_of_eq hla)] at h5
      exact ⟨h3, by rw [← h5]; simp [off]⟩
  · refine ⟨rfl, by simp, ho, ?_, by simp [h0]⟩
    rw [num_drop, h0, Nat.zero_div]

/-! ### Doubling in place -/

theorem double_spec (a : Slice Digit) :
    nat.mul.square_basecase_into_loop1 { slice := a } (fun im => im) ZERO ⦃ r =>
      (r.2.2 r.2.1).slice.length = a.length ∧ r.1.val ≤ 1 ∧
      num (r.2.2 r.2.1).slice.val + 2^(BITS * a.length) * r.1.val = 2 * num a.val ⦄ := by
  have hla : a.val.length = a.length := rfl
  unfold nat.mul.square_basecase_into_loop1
  apply loop.spec_decr_nat
    (measure := fun x : core.slice.iter.IterMut Digit × (core.slice.iter.IterMut Digit → core.slice.iter.IterMut Digit) × Digit =>
      a.length - x.1.i)
    (inv := fun x => x.1.slice = a ∧ x.1.i ≤ a.length ∧ x.2.2.val ≤ 1 ∧
      ∀ im : core.slice.iter.IterMut Digit, im.slice.length = a.length →
        (x.2.1 im).slice.length = a.length ∧ (x.2.1 im).slice.val.drop x.1.i = im.slice.val.drop x.1.i ∧
        num ((x.2.1 im).slice.val.take x.1.i) + 2^(BITS * x.1.i) * x.2.2.val = 2 * num (a.val.take x.1.i))
  · rintro ⟨it, back, top⟩ ⟨h1, h2, h3, h4⟩
    simp only at h1 h2 h3 h4
    unfold nat.mul.square_basecase_into_loop1.body
    step as ⟨o, it', next, g1, g2, g3⟩
    cases o with
    | none =>
      obtain ⟨g3, g4⟩ := g3
      rw [WP.spec_ok]
      have he : it.i = a.length := by rw [h1] at g3; omega
      have hsl : it'.slice.length = a.length := by rw [g1, h1]
      obtain ⟨k1, k2, k3⟩ := h4 it' hsl
      show (back (next it' none)).slice.length = a.length ∧ top.val ≤ 1 ∧
        num (back (next it' none)).slice.val + 2^(BITS * a.length) * top.val = 2 * num a.val
      rw [g2 it']
      rw [he, List.take_of_length_le (le_of_eq k1), List.take_of_length_le (le_of_eq hla)] at k3
      exact ⟨k1, h3, k3⟩
    | some d =>
      obtain ⟨g3, gd, g4, g5⟩ := g3
      have hi : it.i < a.val.length := by rw [h1] at g3; exact g3
      have hdv : d = a.val[it.i] := by rw [gd, h1]; exact getElem!_pos a.val it.i hi
      have hdl : d.val < 2^BITS := d.hBounds
      have hlb := limb_bits
      step as ⟨i, hi'⟩
      step as ⟨nx, hnx, _⟩
      step as ⟨i1, hi1, _⟩
      have hnx : nx.val = d.val / 2^(BITS - 1) := by rw [hnx, hi', hlb, Nat.shiftRight_eq_div_pow]
      have hi1 : i1.val = (d.val * 2) % 2^BITS := by rw [hi1, digit_top, Nat.shiftLeft_eq]
      simp only [lift, bind_ok]
      have hy : (i1 ||| top).val + 2^BITS * nx.val = 2 * d.val + top.val := by
        have hp : (2:ℕ)^BITS = 2^(BITS - 1) * 2 := by rw [← pow_succ]
        have e : i1.val = (d.val % 2^(BITS - 1)) * 2^1 := by rw [hi1, hp, Nat.mul_mod_mul_right]; rfl
        rw [UScalar.val_or, e, or_low (by omega), hnx, hp]
        have := Nat.div_add_mod d.val (2^(BITS - 1))
        omega
      rw [WP.spec_ok]
      refine ⟨by show it'.slice = a; rw [g1, h1], by show it'.i ≤ _; rw [g4]; exact hi, ?_, ?_, by show a.length - it'.i < _; rw [g4]; omega⟩
      · show nx.val ≤ 1
        rw [hnx]
        have : d.val / 2^(BITS - 1) < 2 := by rw [Nat.div_lt_iff_lt_mul (by positivity)]; exact lt_of_lt_of_eq hdl (by norm_num)
        omega
      · intro im him
        have hX : (next im (some (i1 ||| top))) = { im with slice := im.slice.setAtNat it.i (i1 ||| top) } := g5 _ _
        have hXv : (next im (some (i1 ||| top))).slice.val = im.slice.val.set it.i (i1 ||| top) := by rw [hX]; simp [Slice.setAtNat]
        have hil : im.slice.val.length = a.length := him
        obtain ⟨k1, k2, k3⟩ := h4 (next im (some (i1 ||| top))) (by show (next im _).slice.val.length = _; rw [hXv, List.length_set]; exact hil)
        have hLl : (back (next im (some (i1 ||| top)))).slice.val.length = a.length := k1
        have hLi : (back (next im (some (i1 ||| top)))).slice.val[it.i]'(by omega) = i1 ||| top := by
          have h5 := congrArg (fun l => l[0]?) k2
          simp only [List.getElem?_drop, Nat.add_zero] at h5
          rw [hXv, List.getElem?_set_self (by omega), List.getElem?_eq_getElem (by omega)] at h5
          exact Option.some.inj h5
        refine ⟨k1, ?_, ?_⟩
        · show (back (next im (some (i1 ||| top)))).slice.val.drop it'.i = im.slice.val.drop it'.i
          rw [g4, ← List.drop_drop, k2, hXv, List.drop_drop, List.drop_set_of_lt (by omega)]
        · show num ((back (next im (some (i1 ||| top)))).slice.val.take it'.i) + 2^(BITS * it'.i) * nx.val = 2 * num (a.val.take it'.i)
          have hpow : (2:ℕ)^(BITS * (it.i + 1)) = 2^(BITS * it.i) * 2^BITS := by rw [← pow_add]; congr 1
          rw [g4, num_take_succ, num_take_succ, dite_eq_left (by omega), dite_eq_left hi, hLi, ← hdv, width, hpow]
          calc _ = num ((back (next im (some (i1 ||| top)))).slice.val.take it.i) +
                2^(BITS * it.i) * ((i1 ||| top).val + 2^BITS * nx.val) := by ring
            _ = (num ((back (next im (some (i1 ||| top)))).slice.val.take it.i) + 2^(BITS * it.i) * top.val) +
                2^(BITS * it.i) * (2 * d.val) := by rw [hy]; ring
            _ = _ := by rw [k3]; ring
  · exact ⟨rfl, by simp, by simp, fun im him => ⟨him, rfl, by simp⟩⟩

/-! ### The squares of the digits -/

theorem squares_spec (out a : Slice Digit) (n : Usize) (hn : n.val = a.length) (ho : out.length = 2 * a.length)
    (hm : 2 * a.length + 1 ≤ Usize.max) (hlt : num out.val + diag a.val < 2^(BITS * (2 * a.length))) :
    nat.mul.square_basecase_into_loop2 { start := 0#usize, «end» := n } out a ZERO ⦃ r =>
      r.1.length = 2 * a.length ∧ r.2.val = 0 ∧ num r.1.val = num out.val + diag a.val ⦄ := by
  have hla : a.val.length = a.length := rfl
  unfold nat.mul.square_basecase_into_loop2
  apply loop.spec_decr_nat (measure := fun x : core.ops.range.Range Usize × Slice Digit × Digit => a.length - x.1.start.val)
    (inv := fun x => x.1.end = n ∧ x.1.start.val ≤ a.length ∧ x.2.1.length = 2 * a.length ∧
      num x.2.1.val + 2^(2 * BITS * x.1.start.val) * (x.2.2.val + diag (a.val.drop x.1.start.val)) = num out.val + diag a.val)
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4⟩
    simp only at h1 h2 h3 h4
    unfold nat.mul.square_basecase_into_loop2.body
    step as ⟨o, it', g1, g2⟩
    split at g1
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have hrl : r.val.length = 2 * a.length := h3
      have hdiag : diag (a.val.drop it.start.val) = a.val[it.start.val].val * a.val[it.start.val].val +
          2^(2 * BITS) * diag (a.val.drop (it.start.val + 1)) := by rw [← List.getElem_cons_drop (by omega : it.start.val < a.val.length)]; rfl
      step as ⟨d, hd⟩
      rw [← hd] at hdiag
      step as ⟨i2, hi2⟩
      step as ⟨x, hx⟩
      step with (Mul64.mul_add2_spec d d x c) as ⟨lo, hi, hlh⟩
      step as ⟨r1, hr1⟩
      step as ⟨i4, hi4'⟩
      have hr1l : r1.val.length = 2 * a.length := by rw [hr1, Slice.set_val_eq, List.length_set, hrl]
      step as ⟨y, hy⟩
      have hs := add_spec y hi
      simp only [lift, bind_ok]
      change (plus_carry y hi).1.val + 2^BITS * (as_digit (plus_carry y hi).2).val = _ at hs
      change (match plus_carry y hi with
        | (s, c) => (do
          let i6 ← i2 + 1#usize
          let s1 ← Slice.update r1 i6 s
          ok (ControlFlow.cont (it', s1, as_digit c)) : Result _)) ⦃ _ ⦄
      generalize plus_carry y hi = q at hs ⊢
      obtain ⟨s, cc⟩ := q
      dsimp only at hs ⊢
      step as ⟨i6, hi6⟩
      step as ⟨r2, hr2⟩
      have hi4 : i4.val = 2 * it.start.val + 1 := by omega
      have hx : r.val[i2.val]'(by omega) = x := hx.symm
      have hr1 : r1.val = r.val.set i2.val lo := by rw [hr1, Slice.set_val_eq]
      have hr2 : r2.val = r1.val.set i4.val s := by rw [hr2, Slice.set_val_eq, hi6, ← hi4']
      have hy : r1.val[i4.val]'(by omega) = y := hy.symm
      have n1 := num_set r.val (i := i2.val) lo (by omega)
      have n2 := num_set r1.val (i := i4.val) s (by omega)
      rw [hx, ← hr1, width] at n1
      rw [hy, ← hr2, width] at n2
      have p1 : (2:ℕ)^(BITS * i2.val) = 2^(2 * BITS * it.start.val) := by congr 1; rw [hi2]; ring
      have p2 : (2:ℕ)^(BITS * i4.val) = 2^(2 * BITS * it.start.val) * 2^BITS := by rw [← pow_add]; congr 1; rw [hi4]; ring
      have p3 : (2:ℕ)^(2 * BITS * (it.start.val + 1)) = 2^(2 * BITS * it.start.val) * (2^BITS * 2^BITS) := by
        rw [← pow_add, ← pow_add]; congr 1
      have p4 : (2:ℕ)^(2 * BITS) = 2^BITS * 2^BITS := by rw [← pow_add]
      rw [p1] at n1; rw [p2] at n2
      refine ⟨by rw [g2, h1], by show it'.start.val ≤ _; omega, by show r2.val.length = _; rw [hr2, List.length_set, hr1l], ?_,
        by show a.length - it'.start.val < _; omega⟩
      show num r2.val + 2^(2 * BITS * it'.start.val) * ((as_digit cc).val + diag (a.val.drop it'.start.val)) = _
      rw [g1, p3, ← h4, hdiag, p4]
      generalize (2:ℕ)^(2 * BITS * it.start.val) = P at n1 n2 ⊢
      generalize (2:ℕ)^BITS = Q at n2 hlh hs ⊢
      generalize (as_digit cc).val = cv at hs ⊢
      generalize diag (a.val.drop (it.start.val + 1)) = E
      -- Everything written, against everything read.
      have key : num r2.val + P * Q * y.val + P * x.val + P * (Q * hi.val) + P * (Q * (Q * cv)) =
          num r.val + P * (d.val * d.val + c.val) + P * x.val + P * Q * y.val + P * (Q * hi.val) := by
        calc _ = (num r2.val + P * Q * y.val) + P * x.val + P * (Q * hi.val) + P * Q * (Q * cv) := by ring
          _ = (num r1.val + P * x.val) + P * Q * (s.val + Q * cv) + P * (Q * hi.val) := by rw [n2]; ring
          _ = num r.val + P * (lo.val + hi.val * Q) + P * Q * (y.val + hi.val) := by rw [n1, hs]; ring
          _ = _ := by rw [hlh]; ring
      calc _ = num r2.val + P * (Q * (Q * cv)) + P * (Q * Q * E) := by ring
        _ = num r.val + P * (d.val * d.val + c.val) + P * (Q * Q * E) := by omega
        _ = _ := by ring
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have he : it.start.val = a.length := by omega
      rw [WP.spec_ok]
      rw [he, List.drop_eq_nil_of_le (le_of_eq hla)] at h4
      have h4 : num r.val + 2^(2 * BITS * a.length) * c.val = num out.val + diag a.val := by rw [← h4]; simp [diag]
      have hp : (2:ℕ)^(2 * BITS * a.length) = 2^(BITS * (2 * a.length)) := by congr 1; ring
      have hc : c.val = 0 := by
        rcases Nat.eq_zero_or_pos c.val with h | h
        · exact h
        · exfalso
          have : 2^(BITS * (2 * a.length)) ≤ 2^(2 * BITS * a.length) * c.val := by rw [hp]; exact Nat.le_mul_of_pos_right _ h
          omega
      refine ⟨h3, hc, ?_⟩
      show num r.val = _
      rw [← h4, hc]; simp
  · exact ⟨rfl, by simp, ho, by simp⟩

/-- **Basic squaring.** When `out.len() = 2 * a.len()`, `square_basecase_into out a` returns (no overflow, no panic, its
debug assertions hold) and leaves a · a in `out`, whatever `out` held before. -/
theorem square_basecase_into_spec (out a : Slice Digit) (h : out.length = 2 * a.length) (hm : 2 * a.length + 1 ≤ Usize.max) :
    nat.mul.square_basecase_into out a ⦃ r => r.length = out.length ∧ num r.val = num a.val * num a.val ⦄ := by
  unfold nat.mul.square_basecase_into
  have hal : a.len.val = a.length := by scalar_tac
  have hol : out.len.val = out.length := by scalar_tac
  have hsq := square_split a.val
  have hlt := num_lt a.val
  have hsqlt : num a.val * num a.val < 2^(BITS * (2 * a.length)) := by
    have hp : (2:ℕ)^(BITS * (2 * a.length)) = 2^(BITS * a.length) * 2^(BITS * a.length) := by rw [← pow_add]; congr 1; omega
    rw [hp]; rw [width] at hlt
    exact Nat.mul_lt_mul'' hlt hlt
  step as ⟨m, hm'⟩
  step
  step with (core.slice.Slice.fill.spec CloneDigit out ZERO ((WP.spec_ok _).mpr rfl)) as ⟨out1, h1, h2⟩
  have hz : num out1.val = 0 := by rw [h2]; exact num_replicate_zero rfl _
  step with (rows_spec out1 a a.len hal (by omega) hz hm) as ⟨out2, h3, h4⟩
  simp only [core.slice.Slice.iter_mut, bind_ok]
  step with (double_spec out2) as ⟨top, im, back, h5, h6, h7⟩
  -- Twice the products of different digits stay below the square, so nothing is shifted out.
  have htop : top.val = 0 := by
    rcases Nat.eq_zero_or_pos top.val with h' | h'
    · exact h'
    · exfalso
      have : 2^(BITS * out2.length) ≤ 2^(BITS * out2.length) * top.val := Nat.le_mul_of_pos_right _ h'
      rw [h3] at this h7
      omega
  step
  have h7 : num (back im).slice.val = 2 * off a.val := by rw [← h4, ← h7, htop]; simp
  step with (squares_spec (back im).slice a a.len hal (by rw [h5, h3]) hm (by rw [h7, hsq]; exact hsqlt)) as ⟨out3, carry, h8, h9, h10⟩
  step
  refine ⟨by rw [h8, h], ?_⟩
  rw [h10, h7, hsq]

end Square64
