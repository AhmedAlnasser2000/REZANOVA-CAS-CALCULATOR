-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s division by one digit, with 64-bit digits: `LimbDivisor` (`crates/rezanova-bigint/src/nat/div.rs`; step B2).
Dividend and divisor are shifted by the same s bits; the digits of the shifted dividend are made on the way. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Div64
import Proofs.DivParts64
import Proofs.DivisionLoop
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Nat64

set_option maxRecDepth 4096

namespace DivSmall64

-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
-- </digit size>

/-! ### The digits of the shifted dividend -/

/-- What a shift by s bits carries out of the lowest i digits: the highest bits of digit i − 1. -/
theorem carried (l : List Digit) {s i : ℕ} (hs : s < BITS) (hi : i < l.length) :
    num (l.take (i+1)) * 2^s / 2^(BITS * (i+1)) = l[i].val / 2^(BITS - s) := by
  have hp : (2:ℕ)^(BITS * (i+1)) = 2^(BITS * i) * 2^(BITS - s) * 2^s := by rw [← pow_add, ← pow_add]; congr 1; omega
  have hlt : num (l.take i) < 2^(BITS * i) := by
    have := num_lt (l.take i); rwa [width, List.length_take, Nat.min_eq_left hi.le] at this
  rw [hp, Nat.mul_div_mul_right _ _ (by positivity), ← Nat.div_div_eq_div_mul, num_take_succ, dite_eq_left hi, width,
    Nat.add_mul_div_left _ _ (by positivity), Nat.div_eq_of_lt hlt, Nat.zero_add]

/-- Nothing is carried out of no digits, or by a shift of 0 bits. -/
theorem carried_zero (l : List Digit) {s i : ℕ} (hi : i ≤ l.length) (h : s = 0 ∨ i = 0) : num (l.take i) * 2^s / 2^(BITS * i) = 0 := by
  rcases h with rfl | rfl
  · have := num_lt (l.take i)
    rw [width, List.length_take, Nat.min_eq_left hi] at this
    rw [pow_zero, Nat.mul_one]; exact Nat.div_eq_of_lt this
  · simp

/-- Digit i of the shifted number, from digit i and what the lower digits carry. -/
theorem shifted (l : List Digit) {s i : ℕ} (hs : s < BITS) (hi : i < l.length) :
    num l * 2^s / 2^(BITS * i) % 2^BITS = l[i].val * 2^s % 2^BITS + num (l.take i) * 2^s / 2^(BITS * i) ∧
    num (l.take i) * 2^s / 2^(BITS * i) < 2^s := by
  have hlt : num (l.take i) < 2^(BITS * i) := by
    have := num_lt (l.take i); rwa [width, List.length_take, Nat.min_eq_left hi.le] at this
  have hc : num (l.take i) * 2^s / 2^(BITS * i) < 2^s := by
    rw [Nat.div_lt_iff_lt_mul (by positivity), Nat.mul_comm (2^s)]; exact Nat.mul_lt_mul_of_pos_right hlt (by positivity)
  refine ⟨?_, hc⟩
  generalize hC : num (l.take i) * 2^s / 2^(BITS * i) = c at hc ⊢
  have e : num l * 2^s = num (l.take i) * 2^s + 2^(BITS * i) * (l[i].val * 2^s + 2^BITS * (num (l.drop (i+1)) * 2^s)) := by
    conv_lhs => rw [split_at hi, num_append, num_cons, List.length_take, Nat.min_eq_left hi.le, width]
    ring
  rw [e, Nat.add_mul_div_left _ _ (by positivity), hC, show c + (l[i].val * 2^s + 2^BITS * (num (l.drop (i+1)) * 2^s)) =
    l[i].val * 2^s + c + 2^BITS * (num (l.drop (i+1)) * 2^s) by ring, Nat.add_mul_mod_self_left]
  have hp : (2:ℕ)^BITS = 2^(BITS - s) * 2^s := by rw [← pow_add]; congr 1; omega
  have e2 : l[i].val * 2^s % 2^BITS = l[i].val % 2^(BITS - s) * 2^s := by rw [hp, Nat.mul_mod_mul_right]
  have h1 : l[i].val % 2^(BITS - s) + 1 ≤ 2^(BITS - s) := Nat.mod_lt _ (by positivity)
  have h2 : (l[i].val % 2^(BITS - s) + 1) * 2^s ≤ 2^(BITS - s) * 2^s := Nat.mul_le_mul_right _ h1
  rw [Nat.add_mod, Nat.mod_eq_of_lt (a := c) (by rw [hp]; exact hc.trans_le (Nat.le_mul_of_pos_left _ (by positivity))), e2]
  apply Nat.mod_eq_of_lt
  rw [hp]; rw [Nat.add_mul] at h2; omega

theorem shifted_digit_spec (a : Slice Digit) (i : Usize) (s : U32) (hs : s.val < BITS) (hi : i.val < a.length) :
    rezanova_bigint.nat.div.shifted_digit a i s ⦃ r => r.val = num a.val * 2^s.val / 2^(BITS * i.val) % 2^BITS ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hlb := limb_bits
  obtain ⟨h1, h2⟩ := shifted a.val (i := i.val) hs (by omega)
  unfold rezanova_bigint.nat.div.shifted_digit
  have hlow : (if s = 0#u32 then ok ZERO
      else if i = 0#usize then ok ZERO
      else do
        let i1 ← i - 1#usize
        let i2 ← Slice.index_usize a i1
        let i3 ← rezanova_bigint.limb.LIMB_BITS - s
        i2 >>> i3 : Result Digit) ⦃ c => c.val = num (a.val.take i.val) * 2^s.val / 2^(BITS * i.val) ⦄ := by
    split
    · next h => rw [WP.spec_ok, carried_zero _ (by omega) (Or.inl (by rw [h]; rfl))]; rfl
    · next h =>
      split
      · next h' => rw [WP.spec_ok, carried_zero _ (by omega) (Or.inr (by rw [h']; rfl))]; rfl
      · next h' =>
        have hs0 : s.val ≠ 0 := fun h'' => h (UScalar.eq_of_val_eq (by rw [h'']; rfl))
        have hi0 : i.val ≠ 0 := fun h'' => h' (UScalar.eq_of_val_eq (by rw [h'']; rfl))
        step as ⟨i1, hi1⟩
        step as ⟨d, hd⟩
        step as ⟨i3, hi3⟩
        step as ⟨c, hc, _⟩
        rw [hc, hi3, hlb, Nat.shiftRight_eq_div_pow, hd, show i.val = i1.val + 1 by omega, carried _ hs (by omega)]
  step with hlow as ⟨c, hc⟩
  step as ⟨d, hd⟩
  step as ⟨e, he, _⟩
  have he : e.val = d.val * 2^s.val % 2^BITS := by rw [he, Nat.shiftLeft_eq, digit_top]
  have hp : (2:ℕ)^BITS = 2^(BITS - s.val) * 2^s.val := by rw [← pow_add]; congr 1; omega
  have he' : e.val = d.val % 2^(BITS - s.val) * 2^s.val := by rw [he, hp, Nat.mul_mod_mul_right]
  rw [← hc] at h1 h2
  rw [UScalar.val_or, he', or_low h2, ← he', he, h1, hd]

theorem top_extra_spec (a : Slice Digit) (s : U32) (hs : s.val < BITS) :
    rezanova_bigint.nat.div.top_extra a s ⦃ r => r.val = num a.val * 2^s.val / 2^(BITS * a.length) ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hal : a.len.val = a.length := by scalar_tac
  have hlb := limb_bits
  have hall : a.val.take a.length = a.val := List.take_of_length_le (le_of_eq hla)
  unfold rezanova_bigint.nat.div.top_extra
  dsimp only
  split
  · next h => rw [WP.spec_ok, ← hall, carried_zero _ (by omega) (Or.inl (by rw [h]; rfl))]; rfl
  · next h =>
    split
    · next h' => rw [WP.spec_ok, ← hall, carried_zero _ (by omega) (Or.inr (by rw [← hal, h']; rfl))]; rfl
    · next h' =>
      have hs0 : s.val ≠ 0 := fun h'' => h (UScalar.eq_of_val_eq (by rw [h'']; rfl))
      have hi0 : a.length ≠ 0 := fun h'' => h' (UScalar.eq_of_val_eq (by rw [hal, h'']; rfl))
      step as ⟨i1, hi1⟩
      step as ⟨d, hd⟩
      step as ⟨i3, hi3⟩
      step as ⟨c, hc, _⟩
      have e : a.length = i1.val + 1 := by omega
      rw [hc, hi3, hlb, Nat.shiftRight_eq_div_pow, hd, ← carried _ hs (by omega), ← e, hall]

/-! ### The divisor and the loop -/

/-- A divisor of one digit, made ready: shifted so that its highest bit is set, with its reciprocal. -/
def Prepared (ld : rezanova_bigint.nat.div.LimbDivisor) : Prop :=
  ld.shift.val < BITS ∧ ∃ dn : Digit, dn.val = ld.d.val * 2^ld.shift.val ∧ 2^(BITS-1) ≤ dn.val ∧ Div64.IsReciprocal dn ld.v

theorem new_spec (d : Digit) (hd : d.val ≠ 0) : rezanova_bigint.nat.div.LimbDivisor.new d ⦃ r => r.d = d ∧ Prepared r ⦄ := by
  unfold rezanova_bigint.nat.div.LimbDivisor.new
  obtain ⟨h1, h2, h3⟩ := DivParts64.normalized hd
  have h0 : (d != ZERO) = true := digit_nonzero.mpr hd
  simp only [h0, massert, ↓reduceIte, lift, bind_ok]
  change (do
    let dn ← d <<< zeros_above d
    let i ← rezanova_bigint.limb.reciprocal_word dn
    ok ({ d, shift := zeros_above d, v := i } : rezanova_bigint.nat.div.LimbDivisor)) ⦃ _ ⦄
  generalize zeros_above d = s at h1 h2 h3 ⊢
  step as ⟨dn, hdn, _⟩
  have hdn : dn.val = d.val * 2^s.val := by rw [hdn, Nat.shiftLeft_eq, digit_top, Nat.mod_eq_of_lt h3]
  step with (Div64.reciprocal_word_spec (d := dn) (by rw [hdn]; exact h2)) as ⟨v, hv⟩
  exact ⟨h1, dn, hdn, by rw [hdn]; exact h2, hv⟩

/-- One more digit of the quotient, as numbers: D is the shifted divisor, A the shifted dividend. -/
theorem digit_step {A D P B Q r x q r' : ℕ} (h : A / (P * B) = D * Q + r) (hx : x = A / P % B) (hq : q * D + r' = r * B + x) :
    A / P = D * (q + B * Q) + r' := by
  have e : A / P = B * (A / (P * B)) + A / P % B := by rw [← Nat.div_div_eq_div_mul]; exact (Nat.div_add_mod _ _).symm
  rw [e, h, ← hx]; linarith [hq]

theorem div_into_loop_spec (a q : Slice Digit) (s : U32) (dn v r : Digit) (n : Usize) (hs : s.val < BITS) (hn : n.val = a.length)
    (hq : q.length = a.length) (hd : 2^(BITS-1) ≤ dn.val) (hv : Div64.IsReciprocal dn v)
    (hr : r.val = num a.val * 2^s.val / 2^(BITS * a.length)) (hrd : r.val < dn.val) :
    rezanova_bigint.nat.div.LimbDivisor.div_into_loop v a q s dn r n ⦃ w =>
      w.1.length = a.length ∧ num a.val * 2^s.val = dn.val * num w.1.val + w.2.val ∧ w.2.val < dn.val ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hlq : q.val.length = q.length := rfl
  unfold rezanova_bigint.nat.div.LimbDivisor.div_into_loop
  apply loop.spec_decr_nat (measure := fun (_, _, i) => i.val)
    (inv := fun (p, t, i) => i.val ≤ a.length ∧ p.val.length = a.length ∧ t.val < dn.val ∧
      num a.val * 2^s.val / 2^(BITS * i.val) = dn.val * num (p.val.drop i.val) + t.val)
  · rintro ⟨p, t, i⟩ ⟨h1, h2, h3, h4⟩
    unfold rezanova_bigint.nat.div.LimbDivisor.div_into_loop.body
    dsimp only
    split
    · next hi =>
      have hi : 0 < i.val := (UScalar.lt_equiv _ _).mp hi
      step as ⟨j, hj⟩
      step with (shifted_digit_spec a j s hs (by omega)) as ⟨x, hx⟩
      step with (Div64.div_2by1_spec (u1 := t) (u0 := x) hd h3 hv) as ⟨y, t', hy1, hy2⟩
      step as ⟨p', hp'⟩
      have hp' : p'.val = p.val.set j.val y := by rw [hp']; simp
      have hij : i.val = j.val + 1 := by omega
      refine ⟨by omega, by rw [hp', List.length_set]; exact h2, hy2, ?_, by omega⟩
      have hd' : num (p'.val.drop j.val) = y.val + 2^BITS * num (p.val.drop i.val) := by
        rw [hp', List.set_eq_take_append_cons_drop, ite_eq_left (by omega), DivDigit.drop_front (by rw [List.length_take]; omega), num_cons, width, hij]
      rw [hd']
      rw [hij, show BITS * (j.val + 1) = BITS * j.val + BITS by ring, pow_add] at h4
      exact digit_step (by rw [h4, hij]) hx hy1
    · next hi =>
      have hi : i.val = 0 := by
        have : ¬ 0 < i.val := fun h => hi ((UScalar.lt_equiv _ _).mpr h)
        omega
      rw [WP.spec_ok]
      rw [hi, List.drop_zero, Nat.mul_zero, pow_zero, Nat.div_one] at h4
      exact ⟨h2, h4, h3⟩
  · refine ⟨by omega, hq, hrd, ?_⟩
    rw [hn, List.drop_of_length_le (by omega), hr]; simp

/-- **`div_into`:** the digits of ⌊a/d⌋, and a mod d. -/
theorem div_into_spec (ld : rezanova_bigint.nat.div.LimbDivisor) (a q : Slice Digit) (h : Prepared ld) (hq : q.length = a.length) :
    rezanova_bigint.nat.div.LimbDivisor.div_into ld a q ⦃ r =>
      r.2.length = a.length ∧ num r.2.val * ld.d.val + r.1.val = num a.val ∧ r.1.val < ld.d.val ⦄ := by
  obtain ⟨hs, dn, h1, h2, h3⟩ := h
  have hal : a.len.val = a.length := by scalar_tac
  have hbn : dn.val < 2^BITS := dn.hBounds
  unfold rezanova_bigint.nat.div.LimbDivisor.div_into
  step as ⟨dn', hdn, _⟩
  have hdn : dn' = dn := UScalar.eq_of_val_eq (by rw [hdn, Nat.shiftLeft_eq, digit_top, ← h1, Nat.mod_eq_of_lt hbn])
  subst hdn
  step with (top_extra_spec a ld.shift hs) as ⟨r, hr⟩
  have hd0 : 1 ≤ ld.d.val := by
    by_contra hc
    rw [show ld.d.val = 0 by omega, Nat.zero_mul] at h1
    rw [h1] at h2; norm_num at h2
  have hrd : r.val < dn'.val := by
    have h4 : num a.val < 2^(BITS * a.length) := num_lt a.val
    have h5 : r.val < 2^ld.shift.val := by
      rw [hr, Nat.div_lt_iff_lt_mul (by positivity), Nat.mul_comm (2^ld.shift.val)]; exact Nat.mul_lt_mul_of_pos_right h4 (by positivity)
    rw [h1]; exact h5.trans_le (Nat.le_mul_of_pos_left _ hd0)
  step with (div_into_loop_spec a q ld.shift dn' ld.v r a.len hs hal hq h2 h3 hr hrd) as ⟨q', t, g1, g2, g3⟩
  step as ⟨t', ht', _⟩
  rw [Nat.shiftRight_eq_div_pow] at ht'
  -- The shift divides the remainder.
  obtain ⟨c, hc⟩ : 2^ld.shift.val ∣ t.val := by
    have e1 : 2^ld.shift.val ∣ num a.val * 2^ld.shift.val := Dvd.intro_left _ rfl
    have e2 : 2^ld.shift.val ∣ dn'.val * num q'.val := by rw [h1, Nat.mul_assoc]; exact Dvd.dvd.mul_left (Dvd.intro _ rfl) _
    rw [g2] at e1; exact (Nat.dvd_add_right e2).mp e1
  have hP : 0 < 2^ld.shift.val := by positivity
  rw [hc, Nat.mul_div_cancel_left _ hP] at ht'
  refine ⟨g1, ?_, ?_⟩
  · apply Nat.eq_of_mul_eq_mul_right hP
    rw [g2, h1, hc, ht']; ring
  · rw [ht']; apply Nat.lt_of_mul_lt_mul_left (a := 2^ld.shift.val)
    rw [← hc, Nat.mul_comm, ← h1]; exact g3

/-- **`LimbDivisor::div_rem`:** the quotient without zero digits on top, and the remainder. -/
theorem div_rem_spec (ld : rezanova_bigint.nat.div.LimbDivisor) (a : Slice Digit) (h : Prepared ld) :
    rezanova_bigint.nat.div.LimbDivisor.div_rem ld a ⦃ r =>
      Clean r.1.val ∧ num r.1.val * ld.d.val + r.2.val = num a.val ∧ r.2.val < ld.d.val ⦄ := by
  have hal : a.len.val = a.length := by scalar_tac
  unfold rezanova_bigint.nat.div.LimbDivisor.div_rem
  dsimp only
  step as ⟨q, hq, hql⟩
  simp only [lift, bind_ok, alloc.vec.Vec.deref_mut]
  step with (div_into_spec ld a q.slice h (by show q.length = _; rw [hql, hal])) as ⟨r, s1, g1, g2, g3⟩
  apply WP.spec_bind (trim_spec _)
  rintro q2 ⟨k1, k2, k3⟩
  rw [WP.spec_ok]
  exact ⟨k2, by rw [k1]; exact g2, g3⟩

end DivSmall64
