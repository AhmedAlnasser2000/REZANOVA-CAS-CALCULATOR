-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The helpers of `rezanova-bigint`'s division, with 64-bit digits (`crates/rezanova-bigint/src/nat/shift.rs`, `nat/mod.rs` and
`nat/div.rs`; step B2): a shift by less than a digit, a number without its zero digits on top, and the zero digits at its bottom. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Shift64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Nat64

set_option maxRecDepth 4096

namespace DivParts64

-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
-- </digit size>

/-! ### A shift by less than a digit -/

theorem split_shift {d s : ℕ} (hd : d < 2^BITS) (hs : s < BITS) : d * 2^s = (d * 2^s) % 2^BITS + 2^BITS * (d / 2^(BITS - s)) ∧ d / 2^(BITS - s) < 2^s := by
  have hp : (2:ℕ)^BITS = 2^(BITS - s) * 2^s := by rw [← pow_add]; congr 1; omega
  constructor
  · have : d * 2^s / 2^BITS = d / 2^(BITS - s) := by rw [hp]; exact Nat.mul_div_mul_right _ _ (by positivity)
    rw [← this]; exact (Nat.mod_add_div _ _).symm
  · rw [Nat.div_lt_iff_lt_mul (by positivity), Nat.mul_comm, ← hp]; exact hd

theorem shl_small_loop_spec (a : Slice Digit) (s : U32) (out : alloc.vec.Vec Digit) (hs : 0 < s.val ∧ s.val < BITS)
    (hm : a.length + 1 ≤ Usize.max) (hout : a.length ≤ out.length) :
    rezanova_bigint.nat.shift.shl_small_into_loop ⟨⟨a, 0⟩, 0#usize⟩ s out ZERO ⦃ r =>
      r.1.length = out.length ∧ num (r.1.val.take a.length) + 2^(BITS * a.length) * r.2.val = num a.val * 2^s.val ⦄ := by
  obtain ⟨hs0, hs1⟩ := hs
  have hla : a.val.length = a.length := rfl
  unfold rezanova_bigint.nat.shift.shl_small_into_loop
  apply loop.spec_decr_nat
    (measure := fun x : core.iter.adapters.enumerate.Enumerate (core.slice.iter.Iter Digit) × alloc.vec.Vec Digit × Digit =>
      a.length - x.1.count.val)
    (inv := fun x => x.1.iter.slice = a ∧ x.1.iter.i = x.1.count.val ∧ x.1.count.val ≤ a.length ∧
      x.2.1.length = out.length ∧ x.2.2.val < 2^s.val ∧
      num (x.2.1.val.take x.1.count.val) + 2^(BITS * x.1.count.val) * x.2.2.val = num (a.val.take x.1.count.val) * 2^s.val)
  · rintro ⟨it, o, c⟩ ⟨h1, h2, h3, h4, h5, h6⟩
    simp only at h1 h2 h3 h4 h5 h6
    unfold rezanova_bigint.nat.shift.shl_small_into_loop.body
    step with (enumerate_next it h1 h2 h3 hm) as ⟨x, it', g1, g2, g3, g4⟩
    rcases g4 with ⟨hc, rfl, g4⟩ | ⟨hc, rfl⟩
    · generalize hdg : a.val[it.count.val] = d
      have hdl : d.val < 2^BITS := d.hBounds
      obtain ⟨e1, e2⟩ := split_shift hdl hs1
      have hlb := limb_bits
      have hol : o.val.length = out.length := h4
      step as ⟨i1, hi1, _⟩
      have hi1 : i1.val = (d.val * 2^s.val) % 2^BITS := by rw [hi1, Nat.shiftLeft_eq, digit_top]
      step as ⟨y, back, hy, hback⟩
      step as ⟨v, hv, _⟩
      step as ⟨i4, hi4⟩
      step as ⟨c1, hc1, _⟩
      have hc1 : c1.val = d.val / 2^(BITS - s.val) := by rw [hc1, hi4, hlb, Nat.shiftRight_eq_div_pow]
      have hv : v.val = i1.val + c.val := by
        have hp : (2:ℕ)^BITS = 2^(BITS - s.val) * 2^s.val := by rw [← pow_add]; congr 1; omega
        have : i1.val = (d.val % 2^(BITS - s.val)) * 2^s.val := by rw [hi1, hp, Nat.mul_mod_mul_right]
        rw [hv, UScalar.val_or, this, or_low h5]
      have htake : ((back v).val.take it'.count.val) = o.val.take it.count.val ++ [v] := by
        rw [hback, alloc.vec.Vec.set_val_eq, g4]
        exact take_set _ _ _ (by omega)
      refine ⟨g1, g2, g3, ?_, by rw [hc1]; exact e2, ?_, by omega⟩
      · rw [hback]; simp [h4]
      · have hlen : (o.val.take it.count.val).length = it.count.val := by rw [List.length_take]; omega
        have hlen' : (a.val.take it.count.val).length = it.count.val := by rw [List.length_take]; omega
        have hpow : (2:ℕ)^(BITS * it'.count.val) = 2^(BITS * it.count.val) * 2^BITS := by rw [← pow_add]; congr 1; omega
        rw [htake, num_append, hlen, num_cons, num_nil, hv, hc1, g4, ← List.take_append_getElem hc, num_append, hlen',
          num_cons, num_nil, hdg, ← g4, hpow, width]
        simp only [Nat.mul_zero, Nat.add_zero]
        calc _ = (num (o.val.take it.count.val) + 2^(BITS * it.count.val) * c.val) +
              2^(BITS * it.count.val) * (i1.val + 2^BITS * (d.val / 2^(BITS - s.val))) := by ring
          _ = num (a.val.take it.count.val) * 2^s.val + 2^(BITS * it.count.val) * (d.val * 2^s.val) := by rw [h6, hi1, ← e1]
          _ = _ := by ring
    · rw [WP.spec_ok]
      refine ⟨h4, ?_⟩
      rw [hc, List.take_of_length_le (le_of_eq hla)] at h6
      exact h6
  · exact ⟨rfl, rfl, by simp, rfl, by simp, by simp⟩

/-- **`shl_small_into`:** a·2^s for s below a digit, in as many digits as a has, or in one more. Without the extra digit the
result must fit. -/
theorem shl_small_spec (a : Slice Digit) (s : U32) (extra : Usize) (hs : s.val < BITS) (he : extra.val ≤ 1) (hm : a.length + 1 ≤ Usize.max)
    (hfit : extra.val = 0 → num a.val * 2^s.val < 2^(BITS * a.length)) :
    rezanova_bigint.nat.shift.shl_small_into a s extra ⦃ r => num r.val = num a.val * 2^s.val ∧ r.length = a.length + extra.val ⦄ := by
  have hal : a.len.val = a.length := by scalar_tac
  have hla : a.val.length = a.length := rfl
  unfold rezanova_bigint.nat.shift.shl_small_into
  dsimp only
  step as ⟨i1, hi1⟩
  step as ⟨out, ho, hol⟩
  have hol : out.val.length = a.length + extra.val := by have : out.val.length = i1.val := hol; omega
  split
  · next hs0 =>
    have hs0 : s.val = 0 := by rw [hs0]; rfl
    step as ⟨s1, back, hs1, hs1l, hback⟩
    step as ⟨s2, hs2⟩
    have hbv : (back s2).val = a.val ++ out.val.drop a.length := by
      rw [hback, hs2]
      have hn : min a.val.length (out.val.length - 0) = a.length := by omega
      simp only [List.setSlice!]
      rw [hn, List.take_of_length_le (l := a.val) (le_refl _)]; simp
    have hz : num (out.val.drop a.length) = 0 := by rw [ho, List.drop_replicate]; exact num_replicate_zero rfl _
    refine ⟨by rw [hbv, num_append, hz, hs0]; simp, ?_⟩
    show (back s2).val.length = _
    rw [hbv, List.length_append, List.length_drop]; omega
  · next hs0 =>
    have hs0 : s.val ≠ 0 := fun h => hs0 (UScalar.eq_of_val_eq (by rw [h]; rfl))
    simp only [core.slice.Slice.iter, core.iter.traits.iterator.Iterator.enumerate.trait_default,
      core.iter.traits.iterator.Iterator.enumerate.default, bind_ok]
    step with (shl_small_loop_spec a s out ⟨by omega, hs⟩ hm (by show a.length ≤ out.val.length; omega)) as ⟨out1, carry, h1, h2⟩
    have h1' : out1.val.length = a.length + extra.val := by show out1.length = _; rw [h1]; exact hol
    have hlt : num (out1.val.take a.length) < 2^(BITS * a.length) := by
      have := num_lt (out1.val.take a.length); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
    by_cases hx : extra.val = 0
    · have hc0 : carry.val = 0 := by
        by_contra hne
        have h3 := hfit hx
        have : 2^(BITS * a.length) * 1 ≤ 2^(BITS * a.length) * carry.val := Nat.mul_le_mul_left _ (by omega)
        omega
      have hx0 : ¬ (extra > 0#usize) := fun h => by have := (UScalar.lt_equiv _ _).mp h; simp at this; omega
      have hc : carry = ZERO := digit_zero.mpr hc0
      simp only [hx0, hc, decide_false, decide_true, Bool.or_true, massert, ↓reduceIte, bind_ok, WP.spec_ok]
      rw [hc0, Nat.mul_zero, Nat.add_zero, List.take_of_length_le (by omega)] at h2
      exact ⟨h2, h1'⟩
    · have hx0 : extra > 0#usize := (UScalar.lt_equiv _ _).mpr (by simp; omega)
      simp only [hx0, decide_true, Bool.true_or, massert, ↓reduceIte, bind_ok]
      step as ⟨y, back, hy, hback⟩
      have hx1 : extra.val = 1 := by omega
      have hall : (back carry).val = out1.val.take a.length ++ [carry] := by
        have h := take_set out1.val a.length carry (by omega)
        rwa [List.take_of_length_le (by rw [List.length_set]; omega), ← hal, ← alloc.vec.Vec.set_val_eq, ← hback, hal] at h
      refine ⟨?_, by rw [hback]; simp; omega⟩
      rw [hall, num_append, num_cons, num_nil, Nat.mul_zero, Nat.add_zero, List.length_take, h1', Nat.min_eq_left (by omega), width]
      exact h2

/-- Shifting out the zero bits above a digit that is not 0 sets the highest bit, and nothing is lost. -/
theorem normalized {d : Digit} (hd : d.val ≠ 0) :
    (zeros_above d).val < BITS ∧ 2^(BITS-1) ≤ d.val * 2^(zeros_above d).val ∧ d.val * 2^(zeros_above d).val < 2^BITS := by
  have hz : ((d.val : ℕ) : ℤ) ≠ 0 := by exact_mod_cast hd
  have h1 := two_pow_le hz; have h2 := lt_two_pow_bits (d.val : ℤ); have h3 := bits_pos hz
  have h4 : bits (d.val : ℤ) ≤ BITS := bits_le.mpr (by rw [Int.natAbs_natCast]; exact d.hBounds)
  rw [Int.natAbs_natCast] at h1 h2
  rw [leading_zeros_val]
  generalize bits (d.val : ℤ) = k at h1 h2 h3 h4
  refine ⟨by omega, ?_, ?_⟩
  · calc 2^(BITS-1) = 2^(k-1) * 2^(BITS-k) := by rw [← pow_add]; congr 1; omega
      _ ≤ _ := Nat.mul_le_mul_right _ h1
  · calc _ < 2^k * 2^(BITS-k) := Nat.mul_lt_mul_of_pos_right h2 (by positivity)
      _ = 2^BITS := by rw [← pow_add]; congr 1; omega

/-! ### Without the zero digits on top -/

/-- **`trimmed`:** the same number without zero digits on top. -/
theorem trimmed_spec (a : Slice Digit) : rezanova_bigint.nat.trimmed a ⦃ r => num r.val = num a.val ∧ Clean r.val ∧ r.length ≤ a.length ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hal : a.len.val = a.length := by scalar_tac
  unfold rezanova_bigint.nat.trimmed rezanova_bigint.nat.trimmed_loop
  dsimp only
  have hloop : loop (fun n1 => rezanova_bigint.nat.trimmed_loop.body a n1) a.len ⦃ n =>
      n.val ≤ a.length ∧ num (a.val.take n.val) = num a.val ∧ Clean (a.val.take n.val) ⦄ := by
    apply loop.spec_decr_nat (measure := fun n : Usize => n.val) (inv := fun n => n.val ≤ a.length ∧ num (a.val.take n.val) = num a.val)
    · rintro n ⟨h1, h2⟩
      unfold rezanova_bigint.nat.trimmed_loop.body
      split
      · next hn =>
        have hn : 0 < n.val := (UScalar.lt_equiv _ _).mp hn
        step as ⟨i, hi⟩
        step as ⟨d, hd⟩
        have hni : n.val = i.val + 1 := by omega
        have hil : i.val < a.val.length := by omega
        have e : a.val.take n.val = a.val.take i.val ++ [d] := by rw [hni, hd]; exact (List.take_append_getElem hil).symm
        split
        · next h0 =>
          rw [WP.spec_ok]
          refine ⟨by omega, ?_, by omega⟩
          rw [← h2, e, num_append]; simp [digit_zero.mp h0]
        · next h0 =>
          rw [WP.spec_ok]
          exact ⟨h1, h2, by rw [e, clean_concat]; exact fun h' => h0 (digit_zero.mpr h')⟩
      · next hn =>
        have hn : n.val = 0 := by
          have : ¬ 0 < n.val := fun h => hn ((UScalar.lt_equiv _ _).mpr h)
          omega
        rw [WP.spec_ok]
        exact ⟨h1, h2, by rw [hn, List.take_zero]; exact clean_nil⟩
    · exact ⟨by omega, by rw [hal, List.take_of_length_le (le_of_eq hla)]⟩
  step with hloop as ⟨n, h1, h2, h3⟩
  step as ⟨r, hr⟩
  have hr : r.val = a.val.take n.val := by rw [hr]; simp [List.slice]
  exact ⟨by rw [hr]; exact h2, by rw [hr]; exact h3, by show r.val.length ≤ _; rw [hr, List.length_take]; omega⟩

/-! ### The zero digits at the bottom -/

/-- The digits of a number that is not 0 begin with a run of zeros, and the loop stops behind it. -/
theorem low_zeros_spec (b : Slice Digit) (hb : num b.val ≠ 0) : rezanova_bigint.nat.div.div_rem_loop b 0#usize ⦃ s =>
    s.val < b.length ∧ num (b.val.take s.val) = 0 ∧ num (b.val.drop s.val) ≠ 0 ∧ ∃ h : s.val < b.val.length, b.val[s.val].val ≠ 0 ⦄ := by
  have hlb : b.val.length = b.length := rfl
  unfold rezanova_bigint.nat.div.div_rem_loop
  apply loop.spec_decr_nat (measure := fun n : Usize => b.length - n.val) (inv := fun n => n.val ≤ b.length ∧ num (b.val.take n.val) = 0)
  · rintro n ⟨h1, h2⟩
    have hn : n.val < b.length := by
      by_contra hc
      have : n.val = b.length := by omega
      rw [this, List.take_of_length_le (le_of_eq hlb)] at h2
      exact hb h2
    unfold rezanova_bigint.nat.div.div_rem_loop.body
    step as ⟨d, hd⟩
    split
    · next h0 =>
      step as ⟨m, hm⟩
      refine ⟨by omega, ?_, by omega⟩
      rw [hm, num_take_succ, dite_eq_left (by omega), h2, ← hd, digit_zero.mp h0]; simp
    · next h0 =>
      have h0 : b.val[n.val].val ≠ 0 := by rw [← hd]; exact fun h => h0 (digit_zero.mpr h)
      rw [WP.spec_ok]
      refine ⟨hn, h2, ?_, by omega, h0⟩
      rw [← List.getElem_cons_drop (by omega), num_cons]; omega
  · exact ⟨by simp, by simp⟩

/-- The same loop, written twice in the Rust. -/
theorem low_zeros_same (b : Slice Digit) (s : Usize) : rezanova_bigint.nat.div.div_left_loop b s = rezanova_bigint.nat.div.div_rem_loop b s := rfl

end DivParts64
