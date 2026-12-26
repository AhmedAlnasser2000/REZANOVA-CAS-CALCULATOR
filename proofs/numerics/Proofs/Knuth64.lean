-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s long division of digits, Knuth's Algorithm D, with 64-bit digits (`crates/rezanova-bigint/src/nat/div.rs`;
step B2). One digit of the quotient is estimated from three digits by two and corrected once at most; the loop goes from the top
digit down. -/
import Aeneas
import Mathlib.Tactic
import Proofs.DivisionLoop
import Proofs.Div64
open Aeneas Aeneas.Std Result
open integer64 rezanova_bigint Digits

set_option maxRecDepth 4096

namespace Div64

-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
local notation "ONE" => 1#u64
local notation "DIGIT" => UScalarTy.U64
local notation "wrapAdd" => core.num.U64.wrapping_add
local notation "wrapSub" => core.num.U64.wrapping_sub
local notation "overAdd" => core.num.U64.overflowing_add
local notation "ofBool" => core.convert.num.FromU64Bool.from
local notation "LARGEST" => core.num.U64.MAX
theorem largest_val : (LARGEST : Digit).val = 2^BITS - 1 := by simp [core.num.U64.MAX, U64.rMax]
-- </digit size>

/-! ### Adding the divisor back -/

/-- The loop of `add_back`: d added to the lowest digits of w. -/
theorem add_back_low (w d : Slice Digit) (n : Usize) (hn : n.val = d.val.length) (hw : d.val.length ≤ w.val.length) :
    nat.div.add_back_loop { start := 0#usize, «end» := n } w d ZERO ⦃ r =>
      r.1.val.length = w.val.length ∧ r.1.val.drop d.val.length = w.val.drop d.val.length ∧ r.2.val ≤ 1 ∧
      num (r.1.val.take d.val.length) + 2^(BITS * d.val.length) * r.2.val = num (w.val.take d.val.length) + num d.val ⦄ := by
  unfold nat.div.add_back_loop
  apply loop.spec_decr_nat (measure := fun (it, _, _) => d.val.length - it.start.val)
    (inv := fun (it, r, c) => it.end.val = d.val.length ∧ it.start.val ≤ d.val.length ∧ r.val.length = w.val.length ∧
      r.val.drop it.start.val = w.val.drop it.start.val ∧ c.val ≤ 1 ∧
      num (r.val.take it.start.val) + 2^(BITS * it.start.val) * c.val = num (w.val.take it.start.val) + num (d.val.take it.start.val))
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4, h5, h6⟩
    unfold nat.div.add_back_loop.body
    simp only at h1 h2 h3 h4 h5 h6 ⊢
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < d.val.length := by omega
      have hiw : it.start.val < w.val.length := by omega
      have hir : it.start.val < r.val.length := by omega
      simp only
      step as ⟨y, hy⟩
      step as ⟨x, hx⟩
      step with (Nat64.add_carry_spec y x c h5) as ⟨sum, c', hsum, hc'⟩
      step as ⟨r', hr'⟩
      have hx : x.val = d.val[it.start.val].val := by rw [hx]
      have hyw : y.val = w.val[it.start.val].val := by
        have e := congrArg List.head? h4
        rw [List.head?_drop, List.head?_drop, List.getElem?_eq_getElem hir, List.getElem?_eq_getElem hiw] at e
        rw [hy]; exact congrArg UScalar.val (Option.some.inj e)
      have hrv : r'.val = r.val.set it.start.val sum := by rw [hr']; simp
      refine ⟨by rw [he]; exact h1, by omega, by rw [hrv, List.length_set]; exact h3, ?_, hc', ?_, by omega⟩
      · rw [hrv, hs, List.drop_set_of_lt (by omega)]
        rw [← List.drop_drop, h4, List.drop_drop]
      · rw [hrv, hs, take_set _ _ _ hir, num_append, num_take_succ, num_take_succ, dite_eq_left hi, dite_eq_left hiw, width, List.length_take,
          Nat.min_eq_left hir.le, show num [sum] = sum.val by simp, show BITS * (it.start.val + 1) = BITS * it.start.val + BITS by ring, pow_add]
        rw [hyw, hx] at hsum
        have e : 2^(BITS * it.start.val) * (sum.val + 2^BITS * c'.val) = 2^(BITS * it.start.val) * (w.val[it.start.val].val + d.val[it.start.val].val + c.val) := by rw [hsum]
        linarith [e]
    · obtain ⟨rfl, hs⟩ := ho
      have e : it.start.val = d.val.length := by omega
      simp only [WP.spec_ok]
      rw [e] at h4 h6
      rw [List.take_length] at h6
      exact ⟨h3, h4, h5, h6⟩
  · refine ⟨hn, Nat.zero_le _, rfl, rfl, by simp, by simp⟩

theorem mod_top {L P x B : ℕ} (hL : L < P) (hB : 0 < B) : (L + P * x) % (P * B) = L + P * (x % B) := by
  have e : L + P * x = L + P * (x % B) + P * B * (x / B) := by
    conv_lhs => rw [← Nat.mod_add_div x B]
    ring
  rw [e, Nat.add_mul_mod_self_left]
  apply Nat.mod_eq_of_lt
  have h1 : x % B + 1 ≤ B := Nat.mod_lt _ hB
  calc L + P * (x % B) < P + P * (x % B) := by omega
    _ = P * (x % B + 1) := by ring
    _ ≤ P * B := Nat.mul_le_mul_left _ h1

/-- **`add_back`:** w + d on one digit more than d has, without the carry out of the top. -/
theorem add_back_spec (w d : Slice Digit) (hw : w.val.length = d.val.length + 1) :
    nat.div.add_back w d ⦃ r => r.val.length = w.val.length ∧ num r.val = (num w.val + num d.val) % 2^(BITS * w.val.length) ⦄ := by
  unfold nat.div.add_back
  have hlen : (Slice.len d).val = d.val.length := by simp
  generalize Slice.len d = n at hlen ⊢
  dsimp only
  step with (add_back_low w d n hlen (by omega)) as ⟨w1, c, h1, h2, h3, h4⟩
  have hn1 : n.val < w1.val.length := by omega
  have hnw : d.val.length < w.val.length := by omega
  step as ⟨y, hy⟩
  simp only [lift, bind_ok]
  have hs := wadd y c
  generalize wrapAdd y c = s at hs ⊢
  step as ⟨w2, hw2⟩
  have hyw : y.val = w.val[d.val.length].val := by
    have e := congrArg List.head? h2
    rw [List.head?_drop, List.head?_drop, List.getElem?_eq_getElem (by omega), List.getElem?_eq_getElem hnw] at e
    rw [hy]; simp only [hlen]; exact congrArg UScalar.val (Option.some.inj e)
  have hw2 : w2.val = w1.val.set d.val.length s := by rw [hw2]; simp [hlen]
  have hlw : w2.val.length = w.val.length := by rw [hw2, List.length_set]; exact h1
  refine ⟨hlw, ?_⟩
  have e1 : num w2.val = num (w1.val.take d.val.length) + 2^(BITS * d.val.length) * s.val := by
    rw [show w2.val = w2.val.take (d.val.length + 1) by rw [List.take_of_length_le (by omega)], hw2,
      take_set _ _ _ (by omega), num_append, width, List.length_take, Nat.min_eq_left (by omega), show num [s] = s.val by simp]
  have e2 : num w.val = num (w.val.take d.val.length) + 2^(BITS * d.val.length) * y.val := by
    conv_lhs => rw [show w.val = w.val.take (d.val.length + 1) by rw [List.take_of_length_le (by omega)]]
    rw [num_take_succ, dite_eq_left hnw, width, hyw]
  have hL : num (w1.val.take d.val.length) < 2^(BITS * d.val.length) := by
    have := num_lt (w1.val.take d.val.length)
    rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
  rw [e1, hs, e2, hw, show BITS * (d.val.length + 1) = BITS * d.val.length + BITS by ring, pow_add, ← mod_top hL (by positivity)]
  congr 1
  rw [Nat.mul_add]; omega

/-! ### One digit of the quotient -/

/-- The two highest digits, and the rest. -/
theorem split_two (l : List Digit) {n : ℕ} (hl : l.length = n + 2) :
    num l = (l[n+1].val * 2^BITS + l[n].val) * 2^(BITS * n) + num (l.take n) := by
  conv_lhs => rw [show l = l.take (n + 1 + 1) by rw [List.take_of_length_le (by omega)]]
  rw [num_take_succ, num_take_succ, dite_eq_left (by omega), dite_eq_left (by omega), width, show BITS * (n + 1) = BITS + BITS * n by ring, pow_add]
  ring

theorem split_three (l : List Digit) {n : ℕ} (hl : l.length = n + 3) :
    num l = ((l[n+2].val * 2^BITS + l[n+1].val) * 2^BITS + l[n].val) * 2^(BITS * n) + num (l.take n) := by
  conv_lhs => rw [show l = l.take (n + 1 + 1 + 1) by rw [List.take_of_length_le (by omega)]]
  rw [num_take_succ, num_take_succ, num_take_succ, dite_eq_left (by omega), dite_eq_left (by omega), dite_eq_left (by omega), width,
    show BITS * (n + 1 + 1) = BITS + BITS + BITS * n by ring, show BITS * (n + 1) = BITS + BITS * n by ring, pow_add, pow_add]
  ring

/-- A divisor whose highest bit is set, with at least two digits, and the reciprocal of its two highest digits. -/
structure Divisor (d : List Digit) (v : Digit) (n : ℕ) : Prop where
  length : d.length = n + 2
  normal : 2^(BITS-1) ≤ (d[n+1]'(by omega)).val
  reciprocal : IsReciprocal3 (d[n+1]'(by omega)) (d[n]'(by omega)) v

/-- **`quotient_digit`:** the digit and the remainder of a window whose highest digits are below the divisor. -/
theorem quotient_digit_spec (w d : Slice Digit) (v : Digit) {n : ℕ} (hd : Divisor d.val v n) (hw : w.val.length = n + 3)
    (hb : num w.val < 2^BITS * num d.val) :
    nat.div.quotient_digit w d v ⦃ r => r.2.val.length = w.val.length ∧ r.1.val * num d.val + num r.2.val = num w.val ∧ num r.2.val < num d.val ⦄ := by
  have hdl := hd.length
  unfold nat.div.quotient_digit
  have hlen : (Slice.len d).val = n + 2 := by simp [hdl]
  generalize Slice.len d = len at hlen ⊢
  dsimp only
  step as ⟨i, hi⟩
  step as ⟨d1, hd1⟩
  step as ⟨i1, hi1⟩
  step as ⟨d0, hd0⟩
  step as ⟨u2, hu2⟩
  step as ⟨u1, hu1⟩
  step as ⟨u0, hu0⟩
  have ei : i.val = n + 1 := by omega
  have ei1 : i1.val = n := by omega
  simp only [ei, ei1, hlen] at hd1 hd0 hu2 hu1 hu0
  -- The window as numbers: three digits, and what lies below.
  have eD := split_two d.val hdl
  have eA := split_three w.val hw
  rw [← hd1, ← hd0] at eD; rw [← hu2, ← hu1, ← hu0] at eA
  have hnorm := hd.normal; have hrec := hd.reciprocal
  rw [← hd1] at hnorm; rw [← hd1, ← hd0] at hrec
  have b1 := digit_lt d1; have b0 := digit_lt d0; have a0 := digit_lt u0; have a1 := digit_lt u1; have a2 := digit_lt u2
  have hDl : num (d.val.take n) < 2^(BITS * n) := by have := num_lt (d.val.take n); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
  have hAl : num (w.val.take n) < 2^(BITS * n) := by have := num_lt (w.val.take n); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
  have hW : DivDigit.Window (2^BITS) (2^(BITS * n)) (d1.val * 2^BITS + d0.val) (num (d.val.take n)) (u2.val * 2^BITS + u1.val) u0.val (num (w.val.take n)) :=
    ⟨by positivity, by positivity, by omega, hDl, a0, hAl, by rw [← eD, ← eA]; exact hb⟩
  have htop := hW.top_le
  -- The estimate is right or one too high.
  have hest : (if u2 = d1 then
        if u1 = d0 then ok LARGEST
        else do
          let (qhat1, _, _) ← limb.div_3by2 u2 u1 u0 d1 d0 v
          ok qhat1
      else do
        let (qhat1, _, _) ← limb.div_3by2 u2 u1 u0 d1 d0 v
        ok qhat1 : Result Digit) ⦃ q => q.val * num d.val ≤ num w.val + num d.val ∧ num w.val < q.val * num d.val + num d.val ⦄ := by
    have hdiv : ¬ (u2 = d1 ∧ u1 = d0) → (do
          let (qhat1, _, _) ← limb.div_3by2 u2 u1 u0 d1 d0 v
          ok qhat1 : Result Digit) ⦃ q => q.val * num d.val ≤ num w.val + num d.val ∧ num w.val < q.val * num d.val + num d.val ⦄ := by
      intro hne
      have hlt : u2.val * 2^BITS + u1.val < d1.val * 2^BITS + d0.val := by
        rcases Nat.lt_or_eq_of_le htop with h | h
        · exact h
        · exact absurd (by
            have e1 : u2.val = d1.val := by omega
            exact ⟨UScalar.eq_of_val_eq e1, UScalar.eq_of_val_eq (by omega)⟩) hne
      obtain ⟨⟨q, r1, r0⟩, hq, q1, q2⟩ := Bigint.of_spec (div_3by2_spec hnorm hlt hrec (u0 := u0))
      dsimp only at q1 q2
      rw [hq, bind_ok]
      show ok q ⦃ _ ⦄
      rw [WP.spec_ok]
      have := hW.estimate hlt q1 q2
      rw [← eD, ← eA] at this
      exact this.2
    split
    · next h1 =>
      split
      · next h2 =>
        rw [WP.spec_ok, largest_val]
        have := hW.equal_top (by rw [h1, h2])
        rw [← eD, ← eA] at this
        exact ⟨by omega, this.2⟩
      · next h2 => exact hdiv (fun h => h2 h.2)
    · next h1 => exact hdiv (fun h => h1 h.1)
  step with hest as ⟨q, q1, q2⟩
  step with (submul_spec w d q (by omega)) as ⟨b, w1, s1, s2, s3⟩
  have hN : num w1.val < 2^(BITS * w.val.length) := by have := num_lt w1.val; rwa [width, s1] at this
  have hA : num w.val < 2^(BITS * w.val.length) := by have := num_lt w.val; rwa [width] at this
  have hD : num d.val ≤ 2^(BITS * w.val.length) := by
    have := num_lt d.val; rw [width] at this
    exact this.le.trans (Nat.pow_le_pow_right (by norm_num) (by omega))
  obtain ⟨k0, k1⟩ := DivDigit.one_add_back s3 hN s2 hA hD q1 q2
  split
  · next h =>
    have h : b.val = 0 := by rw [h]; rfl
    rw [WP.spec_ok]
    exact ⟨s1, (k0 h).1, (k0 h).2⟩
  · next h =>
    have h : b.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
    obtain ⟨g1, _, g2, g3⟩ := k1 h
    step with (add_back_spec w1 d (by omega)) as ⟨w2, t1, t2⟩
    rw [s1] at t2
    have hq := digit_lt q
    have hsub := wsub q ONE
    rw [show (ONE : Digit).val = 1 from rfl, show q.val + (2^BITS - 1) = (q.val - 1) + 2^BITS by omega, Nat.add_mod_right, Nat.mod_eq_of_lt (by omega)] at hsub
    simp only [lift, bind_ok, WP.spec_ok]
    exact ⟨by rw [t1, s1], by rw [hsub, t2]; exact g2, by rw [t2]; exact g3⟩

/-! ### All digits -/

/-- **`knuth_digits`:** quotient and remainder of u, when the digits of u above the quotient's length are below the divisor. -/
theorem knuth_digits_spec (u d q : Slice Digit) {n : ℕ} (hdl : d.val.length = n + 2) (hnorm : 2^(BITS-1) ≤ (d.val[n+1]'(by omega)).val)
    (hu : u.val.length = q.val.length + (n + 2)) (hmax : u.val.length ≤ Usize.max) (hb : num (u.val.drop q.val.length) < num d.val) :
    nat.div.knuth_digits u d q ⦃ r => r.1.val.length = u.val.length ∧ r.2.val.length = q.val.length ∧
      num r.2.val * num d.val + num r.1.val = num u.val ∧ num r.1.val < num d.val ⦄ := by
  unfold nat.div.knuth_digits
  have hlen : (Slice.len d).val = n + 2 := by simp [hdl]
  have hql : (Slice.len q).val = q.val.length := by simp
  generalize Slice.len d = len at hlen ⊢
  generalize Slice.len q = m at hql ⊢
  dsimp only
  step as ⟨i, hi⟩
  step as ⟨d1, hd1⟩
  step as ⟨i2, hi2⟩
  step as ⟨d0, hd0⟩
  have ei : i.val = n + 1 := by omega
  have ei2 : i2.val = n := by omega
  simp only [ei, ei2] at hd1 hd0
  step with (reciprocal_3by2_spec (d1 := d1) (d0 := d0) (by rw [hd1]; exact hnorm)) as ⟨v, hv⟩
  have hD : Divisor d.val v n := ⟨hdl, hnorm, by rw [← hd1, ← hd0]; exact hv⟩
  have hDlt : num d.val < 2^(BITS * (n + 2)) := by have := num_lt d.val; rwa [width, hdl] at this
  unfold nat.div.knuth_digits_loop
  apply loop.spec_decr_nat (measure := fun (_, _, j) => j.val)
    (inv := fun (u1, q1, j) => j.val ≤ q.val.length ∧ u1.val.length = u.val.length ∧ q1.val.length = q.val.length ∧
      num (u1.val.drop j.val) < num d.val ∧ num u.val = num u1.val + 2^(BITS * j.val) * num (q1.val.drop j.val) * num d.val)
  · rintro ⟨u1, q1, j⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold nat.div.knuth_digits_loop.body
    dsimp only at h1 h2 h3 h4 h5 ⊢
    split
    · next hj =>
      have hj : 0 < j.val := (UScalar.lt_equiv _ _).mp hj
      step as ⟨j1, hj1⟩
      step as ⟨e, he⟩
      step as ⟨e1, he1⟩
      have hjj : j.val = j1.val + 1 := by omega
      have he1 : e1.val = j1.val + (n + 3) := by omega
      have hin : j1.val + (n + 3) ≤ u1.val.length := by omega
      obtain ⟨⟨w, back⟩, hw, hwv, _, hwb⟩ := Bigint.of_spec (core.slice.index.SliceIndexRangeUsizeSlice.index_mut.step_spec { start := j1, «end» := e1 } u1
        (by show j1 ≤ e1; exact (UScalar.le_equiv _ _).mpr (by omega)) (by show e1.val ≤ u1.val.length; omega))
      rw [hw, bind_ok]
      have hwv : w.val = (u1.val.drop j1.val).take (n + 3) := by rw [hwv]; simp [List.slice, he1]
      have hwl : w.val.length = n + 3 := by rw [hwv, List.length_take, List.length_drop]; omega
      -- The digits above the window are 0, because the top part is below the divisor.
      have hrest : num (u1.val.drop (j1.val + (n + 3))) = 0 := by
        have e2 := num_drop (u1.val.drop j.val) (n + 2)
        rw [List.drop_drop, width, show j.val + (n + 2) = j1.val + (n + 3) by omega] at e2
        rw [e2, Nat.div_eq_of_lt (by omega)]
      have hdrop : num (u1.val.drop j1.val) = num w.val := by
        have e2 := num_append w.val (u1.val.drop (j1.val + (n + 3)))
        rw [hwv, ← List.drop_drop, List.take_append_drop, List.drop_drop, hrest, Nat.mul_zero, Nat.add_zero, ← hwv] at e2
        exact e2
      have hwb1 : num w.val < 2^BITS * num d.val := by
        have hne : u1.val.drop j1.val = u1.val[j1.val]'(by omega) :: u1.val.drop j.val := by rw [hjj]; exact (List.getElem_cons_drop (by omega)).symm
        rw [← hdrop, hne, num_cons, width]
        have h7 := digit_lt (u1.val[j1.val]'(by omega))
        have h8 : 2^BITS * (num (u1.val.drop j.val) + 1) ≤ 2^BITS * num d.val := Nat.mul_le_mul_left _ h4
        omega
      show (do
        let (i2, s1) ← nat.div.quotient_digit w d v
        let s2 ← Slice.update q1 j1 i2
        ok (ControlFlow.cont (back s1, s2, j1)) : Result _) ⦃ _ ⦄
      step with (quotient_digit_spec w d v hD hwl hwb1) as ⟨x, w', t1, t2, t3⟩
      step as ⟨q2, hq2⟩
      have hqv : q2.val = q1.val.set j1.val x := by rw [hq2]; simp
      have hub : (back w').val = u1.val.setSlice! j1.val w'.val := by rw [hwb, Slice.setSlice!_val]
      have hul : (back w').val.length = u1.val.length := by rw [hub]; simp
      have hwin := num_window u1.val w'.val (i := j1.val) (by omega)
      rw [← hub, width, t1, hwl, ← hwv] at hwin
      have hnew : num ((back w').val.drop j1.val) = num w'.val := by
        have e2 : (back w').val.drop j1.val = w'.val ++ u1.val.drop (j1.val + (n + 3)) := by
          have hwl' : w'.val.length = n + 3 := by rw [t1, hwl]
          rw [hub]; simp only [List.setSlice!]
          rw [show min w'.val.length (u1.val.length - j1.val) = n + 3 by omega, show w'.val.take (n + 3) = w'.val from List.take_of_length_le (by omega)]
          have hlt : (u1.val.take j1.val).length = j1.val := by rw [List.length_take]; omega
          rw [List.append_assoc, DivDigit.drop_front hlt]
        rw [e2, num_append, hrest, Nat.mul_zero, Nat.add_zero]
      have hqd : num (q2.val.drop j1.val) = x.val + 2^BITS * num (q1.val.drop j.val) := by
        rw [hqv]
        have hl : j1.val < q1.val.length := by omega
        have hlt : (q1.val.take j1.val).length = j1.val := by rw [List.length_take]; omega
        rw [List.set_eq_take_append_cons_drop, ite_eq_left hl]
        rw [DivDigit.drop_front hlt, num_cons, width, hjj]
      refine ⟨by omega, by rw [hul]; exact h2, by rw [hqv, List.length_set]; exact h3, by rw [hnew]; exact t3, ?_, by omega⟩
      rw [h5, hqd, hjj, show BITS * (j1.val + 1) = BITS * j1.val + BITS by ring, pow_add]
      have e3 : num u1.val = num (back w').val + 2^(BITS * j1.val) * (x.val * num d.val) := by
        rw [← t2, Nat.mul_add] at hwin; omega
      rw [e3]; ring
    · next hj =>
      have hj : j.val = 0 := by
        have : ¬ 0 < j.val := fun h => hj ((UScalar.lt_equiv _ _).mpr h)
        omega
      rw [WP.spec_ok]
      rw [hj, List.drop_zero] at h4 h5
      rw [Nat.mul_zero, pow_zero, Nat.one_mul] at h5
      exact ⟨h2, h3, by show num q1.val * num d.val + num u1.val = num u.val; omega, h4⟩
  · dsimp only
    rw [hql]
    exact ⟨le_refl _, rfl, rfl, hb, by rw [List.drop_length]; simp⟩

end Div64
