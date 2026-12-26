-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The product of two `Fixed` (`crates/rezanova-bigint/src/fixed.rs`), in the build with 64-bit digits: row by row, and one step of
Karatsuba from 6 digits. -/
import Aeneas
import Mathlib.Tactic
import Generated.Integer64
import Proofs.Fixed64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Fixed64

set_option maxRecDepth 4096

namespace FixedMul64

-- <digit size>
/-- A digit of a `BigInt`; the product does not use it. -/
abbrev Limb := U64
-- </digit size>

/-- k digits from position s. -/
def part (l : List U32) (s k : ℕ) : ℕ := num ((l.drop s).take k)

theorem part_zero (l : List U32) (s : ℕ) : part l s 0 = 0 := by simp [part]

theorem part_next {l : List U32} {s k : ℕ} (h : s + k < l.length) : part l s (k+1) = part l s k + 2^(32*k) * l[s+k].val := by
  unfold part; rw [take_next (by rw [List.length_drop]; omega), List.getElem_drop]

theorem part_lt (l : List U32) (s k : ℕ) : part l s k < 2^(32*k) := by
  refine lt_of_lt_of_le (num_lt _) ?_
  rw [w32, List.length_take]
  exact Nat.pow_le_pow_right (by norm_num) (by omega)

theorem part_all {l : List U32} : part l 0 l.length = num l := by simp [part]

/-- Two neighbouring parts. -/
theorem part_add {l : List U32} {s j k : ℕ} (h : s + j ≤ l.length) : part l s (j+k) = part l s j + 2^(32*j) * part l (s+j) k := by
  unfold part
  rw [List.take_add, num_append, w32, List.length_take, List.length_drop, Nat.min_eq_left (by omega), List.drop_drop]

/-! ### Row by row -/

/-- One step of a row: P is the weight of the digit. -/
theorem row_step {P S T C x d o c t : ℕ} (h : S + P * c = T + C) (ht : t = x * d + o + c) (V : ℕ) (hV : V = P * (x * d)) :
    S + P * (t % 2^32) + P * 2^32 * (t / 2^32) = T + P * o + (C + V) := by
  have : t % 2^32 + 2^32 * (t / 2^32) = t := Nat.mod_add_div _ _
  calc S + P * (t % 2^32) + P * 2^32 * (t / 2^32) = S + P * (t % 2^32 + 2^32 * (t / 2^32)) := by ring
    _ = S + P * c + P * o + P * (x * d) := by rw [this, ht]; ring
    _ = _ := by rw [h, hV]; ring

/-- One row: x·b, added to the digits from i on. -/
theorem row_spec {P B : Usize} (out : Array U32 P) (b : Array U32 B) (bt i m : Usize) (x : U64) (hx : x.val < 2^32)
    (hb : bt.val + m.val ≤ B.val) (ho : i.val + m.val ≤ P.val) (hP : P.val ≤ 64) (hB : B.val ≤ 64) :
    rezanova_bigint.fixed.rows_loop0_loop0 { start := 0#usize, «end» := m } out b bt i x 0#u64 ⦃ r =>
      r.2.val < 2^32 ∧ r.1.val.drop (i.val + m.val) = out.val.drop (i.val + m.val) ∧
      num (r.1.val.take (i.val + m.val)) + 2^(32 * (i.val + m.val)) * r.2.val = num (out.val.take (i.val + m.val)) + 2^(32 * i.val) * (x.val * part b.val bt.val m.val) ⦄ := by
  unfold rezanova_bigint.fixed.rows_loop0_loop0
  have hdg := digit; have hlo := len out; have hlb := len b
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  apply loop.spec_decr_nat (measure := fun (it, _, _) => m.val - it.start.val)
    (inv := fun (it, r, c) => it.end = m ∧ it.start.val ≤ m.val ∧ c.val < 2^32 ∧
      r.val.drop (i.val + it.start.val) = out.val.drop (i.val + it.start.val) ∧
      num (r.val.take (i.val + it.start.val)) + 2^(32 * (i.val + it.start.val)) * c.val =
        num (out.val.take (i.val + it.start.val)) + 2^(32 * i.val) * (x.val * part b.val bt.val it.start.val))
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold rezanova_bigint.fixed.rows_loop0_loop0.body
    simp only at h1 h2 h3 h4 h5 ⊢
    have hlr := len r
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs⟩ := ho'
      have hj : it.start.val < m.val := by rw [← h1]; omega
      simp only
      step as ⟨i1, hi1⟩
      step as ⟨d, hd⟩
      have hdl := digit_lt d; rw [w32] at hdl
      have hfd := from32 d
      simp only [lift, bind_ok]
      have hprod : x.val * d.val ≤ (2^32 - 1) * (2^32 - 1) := Nat.mul_le_mul (by omega) (by omega)
      step as ⟨y, hy⟩
      rw [hfd] at hy
      step as ⟨i5, hi5⟩
      step as ⟨o', ho1⟩
      have hol := digit_lt o'; rw [w32] at hol
      have hfo := from32 o'
      step as ⟨z, hz⟩
      step as ⟨t, ht⟩
      step as ⟨r', hr'⟩
      step as ⟨c', hc', _⟩
      rw [hdg, Nat.shiftRight_eq_div_pow] at hc'
      have hrv : r'.val = r.val.set i5.val (UScalar.cast .U32 t) := by rw [hr']; simp
      have hoo : o' = out.val[i.val + it.start.val]'(by omega) := by rw [ho1]; simp only [hi5]; exact drop_get h4 (by omega) (by omega)
      have hdd : d = b.val[bt.val + it.start.val]'(by omega) := by rw [hd]; simp only [hi1]
      have e : i.val + it'.start.val = i.val + it.start.val + 1 := by omega
      refine ⟨by rw [he]; exact h1, by omega, by omega, ?_, ?_, by omega⟩
      · rw [hrv, hi5, e, drop_step]; exact drop_next h4
      · rw [hrv, hi5, e, take_step (by omega), take_next (l := out.val) (by omega), pow_next, to32, hc', ← hoo, hs, part_next (by omega), ← hdd]
        have := row_step h5 (x := x.val) (d := d.val) (o := o'.val) (t := t.val) (by omega) (2^(32 * i.val) * (x.val * (2^(32 * it.start.val) * d.val)))
          (by rw [show 32 * (i.val + it.start.val) = 32 * i.val + 32 * it.start.val by ring, pow_add]; ring)
        rw [this]; ring
    · obtain ⟨rfl, hs⟩ := ho'
      have e : it.start.val = m.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e] at h4 h5
      exact ⟨h3, h4, h5⟩
  · exact ⟨rfl, Nat.zero_le _, by simp, rfl, by rw [show (0#usize : Usize).val = 0 from rfl, part_zero]; simp⟩

/-- **`rows`:** the product of n digits of a and m digits of b, in the lowest n + m digits. -/
theorem rows_spec {P A B : Usize} (out : Array U32 P) (a : Array U32 A) (b : Array U32 B) (s n bt m : Usize)
    (ha : s.val + n.val ≤ A.val) (hb : bt.val + m.val ≤ B.val) (ho : n.val + m.val ≤ P.val) (hP : P.val ≤ 64) (hA : A.val ≤ 64) (hB : B.val ≤ 64)
    (h0 : num (out.val.take m.val) = 0) :
    rezanova_bigint.fixed.rows out a s n b bt m ⦃ r => num (r.val.take (n.val + m.val)) = part a.val s.val n.val * part b.val bt.val m.val ⦄ := by
  unfold rezanova_bigint.fixed.rows rezanova_bigint.fixed.rows_loop0
  have hla := len a
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  apply loop.spec_decr_nat (measure := fun (it, _) => n.val - it.start.val)
    (inv := fun (it, r) => it.end = n ∧ it.start.val ≤ n.val ∧
      num (r.val.take (it.start.val + m.val)) = part a.val s.val it.start.val * part b.val bt.val m.val)
  · rintro ⟨it, r⟩ ⟨h1, h2, h3⟩
    unfold rezanova_bigint.fixed.rows_loop0.body
    simp only at h1 h2 h3 ⊢
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs⟩ := ho'
      have hi : it.start.val < n.val := by rw [← h1]; omega
      simp only
      step as ⟨i1, hi1⟩
      step as ⟨d, hd⟩
      have hdl := digit_lt d; rw [w32] at hdl
      have hfd := from32 d
      simp only [lift, bind_ok]
      step with (row_spec r b bt it.start m _ (by rw [hfd]; exact hdl) hb (by omega) hP hB) as ⟨r1, c, g1, g2, g3⟩
      have hl1 := len r1
      step as ⟨i3, hi3⟩
      step as ⟨r', hr'⟩
      have hrv : r'.val = r1.val.set i3.val (UScalar.cast .U32 c) := by rw [hr']; simp
      have hda : d = a.val[s.val + it.start.val]'(by omega) := by rw [hd]; simp only [hi1]
      refine ⟨by rw [he]; exact h1, by omega, ?_, by omega⟩
      rw [hrv, hi3, show it'.start.val + m.val = it.start.val + m.val + 1 by omega, take_step (by omega), to32, Nat.mod_eq_of_lt g1, g3, h3, hs,
        part_next (by omega), ← hda, hfd]
      ring
    · obtain ⟨rfl, hs⟩ := ho'
      have e : it.start.val = n.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e] at h3; exact h3
  · exact ⟨rfl, Nat.zero_le _, by rw [show (0#usize : Usize).val = 0 from rfl, Nat.zero_add, h0, part_zero, Nat.zero_mul]⟩

/-! ### The difference of two halves -/

/-- A digit of a difference, modulo 2^32, and its borrow. -/
theorem borrow_step (x y b : ℕ) (hx : x < 2^32) (hy : y < 2^32) (hb : b ≤ 1) :
    let t := ((x + (2^64 - y)) % 2^64 + (2^64 - b)) % 2^64
    t % 2^32 + y + b = x + 2^32 * (t / 2^32 % 2) := by
  intro t
  show ((x + (2^64 - y)) % 2^64 + (2^64 - b)) % 2^64 % 2^32 + y + b = x + 2^32 * (((x + (2^64 - y)) % 2^64 + (2^64 - b)) % 2^64 / 2^32 % 2)
  omega

theorem apart_low {A : Usize} (a : Array U32 A) (h : Usize) (out : Array U32 8#usize) (hh : h.val ≤ 8) (hA : 2 * h.val ≤ A.val) (hA' : A.val ≤ 64) :
    rezanova_bigint.fixed.halves_apart_loop0 { start := 0#usize, «end» := h } a h out 0#u64 ⦃ r =>
      r.2.val ≤ 1 ∧ num (r.1.val.take h.val) + part a.val 0 h.val = part a.val h.val h.val + 2^(32 * h.val) * r.2.val ⦄ := by
  unfold rezanova_bigint.fixed.halves_apart_loop0
  have hdg := digit; have hla := len a
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  apply loop.spec_decr_nat (measure := fun (it, _, _) => h.val - it.start.val)
    (inv := fun (it, r, b) => it.end = h ∧ it.start.val ≤ h.val ∧ b.val ≤ 1 ∧
      num (r.val.take it.start.val) + part a.val 0 it.start.val = part a.val h.val it.start.val + 2^(32 * it.start.val) * b.val)
  · rintro ⟨it, r, b⟩ ⟨h1, h2, h3, h4⟩
    unfold rezanova_bigint.fixed.halves_apart_loop0.body
    simp only at h1 h2 h3 h4 ⊢
    have hlr : r.val.length = 8 := r.property
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs⟩ := ho'
      have hi : it.start.val < h.val := by rw [← h1]; omega
      simp only
      step as ⟨i1, hi1⟩
      step as ⟨x, hx⟩
      simp only [lift, bind_ok]
      step as ⟨y, hy⟩
      have hxl := digit_lt x; rw [w32] at hxl
      have hyl := digit_lt y; rw [w32] at hyl
      have ht : (core.num.U64.wrapping_sub (core.num.U64.wrapping_sub (core.convert.num.FromU64U32.from x) (core.convert.num.FromU64U32.from y)) b).val =
          ((x.val + (2^64 - y.val)) % 2^64 + (2^64 - b.val)) % 2^64 := by
        rw [core.num.U64.wrapping_sub_val_eq, core.num.U64.wrapping_sub_val_eq, from32, from32, u64_size']
      have hstep := borrow_step x.val y.val b.val hxl hyl h3
      dsimp only at hstep
      rw [← ht] at hstep
      generalize core.num.U64.wrapping_sub (core.num.U64.wrapping_sub (core.convert.num.FromU64U32.from x) (core.convert.num.FromU64U32.from y)) b = t at hstep ⊢
      step as ⟨r', hr'⟩
      step as ⟨q, hq, _⟩
      rw [hdg, Nat.shiftRight_eq_div_pow] at hq
      have hb1 : (q &&& 1#u64).val = q.val % 2 := by rw [UScalar.val_and]; exact Nat.and_one_is_mod _
      have hrv : r'.val = r.val.set it.start.val (UScalar.cast .U32 t) := by rw [hr']; simp
      have hxa : x = a.val[h.val + it.start.val]'(by omega) := by rw [hx]; simp only [hi1]
      have hya : y = a.val[0 + it.start.val]'(by omega) := by rw [hy]; simp only [Nat.zero_add]
      refine ⟨by rw [he]; exact h1, by omega, by omega, ?_, by omega⟩
      rw [hrv, hs, take_step (by omega), part_next (l := a.val) (s := 0) (by omega), part_next (l := a.val) (s := h.val) (by omega), ← hxa, ← hya, pow_next, to32, hb1, hq]
      zify at h4 hstep ⊢
      linear_combination h4 + (2:ℤ)^(32 * it.start.val) * hstep
    · obtain ⟨rfl, hs⟩ := ho'
      have e : it.start.val = h.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e] at h4; exact ⟨h3, h4⟩
  · exact ⟨rfl, Nat.zero_le _, by simp, by simp [part_zero]⟩

theorem apart_high (out : Array U32 8#usize) (h : Usize) (hh : h.val ≤ 8) :
    rezanova_bigint.fixed.halves_apart_loop1 { start := 0#usize, «end» := h } out 1#u64 ⦃ r => ∃ c,
      num (r.val.take h.val) + 2^(32 * h.val) * c + num (out.val.take h.val) = 2^(32 * h.val) ⦄ := by
  unfold rezanova_bigint.fixed.halves_apart_loop1
  have hdg := digit; have hlo : out.val.length = 8 := out.property
  apply loop.spec_decr_nat (measure := fun (it, _, _) => h.val - it.start.val)
    (inv := fun (it, r, c) => it.end = h ∧ it.start.val ≤ h.val ∧ r.val.drop it.start.val = out.val.drop it.start.val ∧ c.val ≤ 1 ∧
      num (r.val.take it.start.val) + 2^(32 * it.start.val) * c.val + num (out.val.take it.start.val) = 2^(32 * it.start.val))
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold rezanova_bigint.fixed.halves_apart_loop1.body
    simp only at h1 h2 h3 h4 h5 ⊢
    have hlr : r.val.length = 8 := r.property
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < h.val := by rw [← h1]; omega
      simp only
      step as ⟨d, hd⟩
      have hdx : d = out.val[it.start.val]'(by omega) := by rw [hd]; exact drop_get h3 (by omega) (by omega)
      have hn := not32 d
      have hdl := digit_lt d; rw [w32] at hdl
      have hf := from32 (~~~d)
      simp only [lift, bind_ok]
      step as ⟨t, ht⟩
      step as ⟨r', hr'⟩
      step as ⟨c', hc', _⟩
      rw [hdg, Nat.shiftRight_eq_div_pow] at hc'
      have hrv : r'.val = r.val.set it.start.val (UScalar.cast .U32 t) := by rw [hr']; simp
      have ht32 := to32 t
      refine ⟨by rw [he]; exact h1, by omega, ?_, by omega, ?_, by omega⟩
      · rw [hrv, hs, drop_step]; exact drop_next h3
      · rw [hrv, hs, take_step (by omega), take_next (l := out.val) (by omega), pow_next, ← hdx]
        have e : (UScalar.cast .U32 t).val + 2^32 * c'.val + d.val + 1 = 2^32 + c.val := by omega
        zify at h5 e ⊢
        linear_combination h5 + (2:ℤ)^(32 * it.start.val) * e
    · obtain ⟨rfl, hs⟩ := ho
      have e : it.start.val = h.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e] at h5; exact ⟨c.val, h5⟩
  · exact ⟨rfl, Nat.zero_le _, rfl, by simp, by simp⟩

/-- **`halves_apart`:** the difference of the halves a₁ and a₀ of h digits, and whether a₁ < a₀. -/
theorem halves_apart_spec {A : Usize} (a : Array U32 A) (h : Usize) (hh : h.val ≤ 8) (hA : 2 * h.val ≤ A.val) (hA' : A.val ≤ 64) :
    rezanova_bigint.fixed.halves_apart a h ⦃ r =>
      (part r.1.val 0 h.val : ℤ) = (if r.2 = true then -1 else 1) * ((part a.val h.val h.val : ℤ) - part a.val 0 h.val) ⦄ := by
  unfold rezanova_bigint.fixed.halves_apart
  have e0 : ∀ l : List U32, part l 0 h.val = num (l.take h.val) := fun l => by simp [part]
  dsimp only
  step with (apart_low a h _ hh hA hA') as ⟨r, b, h1, h2⟩
  have hp : 0 < 2^(32 * h.val) := by positivity
  have l1 := part_lt a.val 0 h.val; have l2 := part_lt a.val h.val h.val
  split
  · next hb =>
    have hb1 : b.val = 1 := by
      have : b.val ≠ 0 := fun h0 => (bne_iff_ne.mp hb) (UScalar.eq_of_val_eq (by rw [h0]; rfl))
      omega
    rw [hb1, Nat.mul_one] at h2
    step with (apart_high r h hh) as ⟨r', c, h3⟩
    have hc : c = 0 := by
      by_contra hc
      have : 2^(32 * h.val) * 1 ≤ 2^(32 * h.val) * c := Nat.mul_le_mul_left _ (by omega)
      omega
    rw [hc, Nat.mul_zero, Nat.add_zero] at h3
    rw [ite_eq_left hb, e0]
    have h2 : ((num (r.val.take h.val) : ℕ) : ℤ) + part a.val 0 h.val = part a.val h.val h.val + 2^(32 * h.val) := by exact_mod_cast h2
    have h3 : ((num (r'.val.take h.val) : ℕ) : ℤ) + num (r.val.take h.val) = 2^(32 * h.val) := by exact_mod_cast h3
    linear_combination h3 - h2
  · next hb =>
    have hb0 : b.val = 0 := by
      have : b = 0#u64 := by by_contra h0; exact hb (bne_iff_ne.mpr h0)
      rw [this]; rfl
    rw [hb0, Nat.mul_zero, Nat.add_zero] at h2
    rw [WP.spec_ok, ite_eq_right hb, e0]
    have h2 : ((num (r.val.take h.val) : ℕ) : ℤ) + part a.val 0 h.val = part a.val h.val h.val := by exact_mod_cast h2
    linear_combination h2

/-! ### One step of Karatsuba -/

/-- The first loop puts the two outer products side by side. -/
theorem sides_spec (out : Array U32 32#usize) (h n : Usize) (low high : Array U32 16#usize) (hh : h.val ≤ 8) (hn : n.val = 2 * h.val) :
    rezanova_bigint.fixed.karatsuba_loop0 { start := 0#usize, «end» := n } out h low high ⦃ r =>
      part r.val 0 n.val = part low.val 0 n.val ∧ part r.val n.val n.val = part high.val 0 n.val ⦄ := by
  unfold rezanova_bigint.fixed.karatsuba_loop0
  have hll : low.val.length = 16 := low.property
  have hlh : high.val.length = 16 := high.property
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  have digits : ∀ (l l' : List U32) (s s' k : ℕ), s + k ≤ l.length → s' + k ≤ l'.length →
      (∀ j, (g : j < k) → ∀ (g1 : s + j < l.length) (g2 : s' + j < l'.length), l[s+j] = l'[s'+j]) → part l s k = part l' s' k := by
    intro l l' s s' k g1 g2 g
    induction k with
    | zero => rw [part_zero, part_zero]
    | succ k ih =>
      rw [part_next (by omega), part_next (by omega), ih (by omega) (by omega) (fun j hj a b => g j (by omega) a b), g k (by omega) (by omega) (by omega)]
  apply loop.spec_decr_nat (measure := fun (it, _) => n.val - it.start.val)
    (inv := fun (it, r) => it.end = n ∧ it.start.val ≤ n.val ∧
      ∀ j, j < it.start.val → ∀ (g1 : j < r.val.length) (g2 : n.val + j < r.val.length) (g3 : j < low.val.length) (g4 : j < high.val.length),
        r.val[j] = low.val[j] ∧ r.val[n.val + j] = high.val[j])
  · rintro ⟨it, r⟩ ⟨h1, h2, h3⟩
    unfold rezanova_bigint.fixed.karatsuba_loop0.body
    simp only at h1 h2 h3 ⊢
    have hlr : r.val.length = 32 := r.property
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs⟩ := ho'
      have hi : it.start.val < n.val := by rw [← h1]; omega
      simp only
      step as ⟨x, hx⟩
      step as ⟨r1, hr1⟩
      step as ⟨y, hy⟩
      step as ⟨i3, hi3⟩
      step as ⟨i4, hi4⟩
      step as ⟨r2, hr2⟩
      have e1 : r1.val = r.val.set it.start.val x := by rw [hr1]; simp
      have e2 : r2.val = r1.val.set i4.val y := by rw [hr2]; simp
      refine ⟨by rw [he]; exact h1, by omega, ?_, by omega⟩
      intro j hj g1 g2 g3 g4
      simp only [e2, e1]
      by_cases hji : j = it.start.val
      · subst hji
        constructor
        · rw [List.getElem_set_ne (by omega), List.getElem_set_self, hx]
        · rw [List.getElem_set, ite_eq_left (by omega), hy]
      · rw [List.getElem_set_ne (by omega), List.getElem_set_ne (by omega), List.getElem_set_ne (by omega), List.getElem_set_ne (by omega)]
        exact h3 j (by omega) (by omega) (by omega) g3 g4
    · obtain ⟨rfl, hs⟩ := ho'
      have e : it.start.val = n.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      constructor
      · apply digits _ _ _ _ _ (by omega) (by omega)
        intro j hj g1 g2
        simp only [Nat.zero_add]
        exact (h3 j (by omega) (by omega) (by omega) (by omega) (by omega)).1
      · apply digits _ _ _ _ _ (by omega) (by omega)
        intro j hj g1 g2
        simp only [Nat.zero_add]
        exact (h3 j (by omega) (by omega) (by omega) (by omega) (by omega)).2
  · exact ⟨rfl, Nat.zero_le _, fun j hj => absurd hj (by simp)⟩

/-- A digit of the middle, as it is computed, and its signed carry. -/
theorem middle_step (o l h x c : ℤ) (ho : 0 ≤ o ∧ o < 2^32) (hl : 0 ≤ l ∧ l < 2^32) (hh : 0 ≤ h ∧ h < 2^32) (hx : 0 ≤ x ∧ x < 2^32) (hc : -1 ≤ c ∧ c ≤ 3)
    (same : Bool) (t : ℤ) (ht : t = o + (if same = true then l + h - x else l + h + x) + c) :
    -1 ≤ t / 2^32 ∧ t / 2^32 ≤ 3 ∧ t % 2^32 + 2^32 * (t / 2^32) = t := by
  refine ⟨?_, ?_, by omega⟩ <;> (cases same <;> (simp at ht; omega))

theorem i64_of (x : U32) : (UScalar.hcast .I64 x).val = x.val := by
  have h := digit_lt x; rw [w32] at h
  rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp <;> omega

theorem u32_of (t : I64) : ((IScalar.hcast .U32 t).val : ℤ) = t.val % 2^32 := by
  rw [IScalar.hcast_val_eq]; simp; omega

/-- The second loop adds the middle: the two outer products and the product of the differences. -/
theorem middle_spec (out : Array U32 32#usize) (h n : Usize) (low high cross : Array U32 16#usize) (na nb : Bool) (hh : h.val ≤ 8) (hn : n.val = 2 * h.val) :
    rezanova_bigint.fixed.karatsuba_loop1 { start := 0#usize, «end» := n } out h low high cross na nb 0#i64 ⦃ r =>
      (-1 ≤ r.2.val ∧ r.2.val ≤ 3) ∧ r.1.val.drop (h.val + n.val) = out.val.drop (h.val + n.val) ∧
      ((num (r.1.val.take (h.val + n.val)) : ℕ) : ℤ) + 2^(32 * (h.val + n.val)) * r.2.val = num (out.val.take (h.val + n.val)) +
        2^(32 * h.val) * (part low.val 0 n.val + part high.val 0 n.val - (if na = nb then 1 else -1) * part cross.val 0 n.val) ⦄ := by
  unfold rezanova_bigint.fixed.karatsuba_loop1
  have hdg := digit
  have hll : low.val.length = 16 := low.property
  have hlh : high.val.length = 16 := high.property
  have hlx : cross.val.length = 16 := cross.property
  have hlo : out.val.length = 32 := out.property
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  apply loop.spec_decr_nat (measure := fun (it, _, _) => n.val - it.start.val)
    (inv := fun (it, r, c) => it.end = n ∧ it.start.val ≤ n.val ∧ (-1 ≤ c.val ∧ c.val ≤ 3) ∧
      r.val.drop (h.val + it.start.val) = out.val.drop (h.val + it.start.val) ∧
      ((num (r.val.take (h.val + it.start.val)) : ℕ) : ℤ) + 2^(32 * (h.val + it.start.val)) * c.val = num (out.val.take (h.val + it.start.val)) +
        2^(32 * h.val) * (part low.val 0 it.start.val + part high.val 0 it.start.val - (if na = nb then 1 else -1) * part cross.val 0 it.start.val))
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold rezanova_bigint.fixed.karatsuba_loop1.body
    simp only at h1 h2 h3 h4 h5 ⊢
    have hlr : r.val.length = 32 := r.property
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs⟩ := ho'
      have hi : it.start.val < n.val := by rw [← h1]; omega
      simp only
      step as ⟨l, hl⟩
      have bl := digit_lt l; rw [w32] at bl
      have cl := i64_of l
      simp only [lift, bind_ok]
      step as ⟨g, hg⟩
      have bg := digit_lt g; rw [w32] at bg
      have cg := i64_of g
      step as ⟨sides, hsides⟩
      step as ⟨x, hx⟩
      have bx := digit_lt x; rw [w32] at bx
      have cx := i64_of x
      have hmid : (if na = nb then sides - UScalar.hcast .I64 x else sides + UScalar.hcast .I64 x : Result I64) ⦃ m =>
          m.val = if decide (na = nb) = true then (l.val : ℤ) + g.val - x.val else l.val + g.val + x.val ⦄ := by
        by_cases hs : na = nb
        · simp only [hs, ↓reduceIte, decide_true]
          step as ⟨m, hm⟩; omega
        · simp only [hs, ↓reduceIte, decide_false, Bool.false_eq_true]
          step as ⟨m, hm⟩; omega
      step with hmid as ⟨m, hm⟩
      have hmb : -(2^32) < m.val ∧ m.val < 3 * 2^32 := by rw [hm]; split <;> omega
      step as ⟨i6, hi6⟩
      step as ⟨o', ho1⟩
      have bo := digit_lt o'; rw [w32] at bo
      have co := i64_of o'
      step as ⟨i9, hi9⟩
      step as ⟨t, ht⟩
      step as ⟨r', hr'⟩
      step as ⟨c', hc'⟩
      have hc' : c'.val = t.val / 2^32 := by rw [hc', hdg, Int.shiftRight_eq_div_pow]; norm_cast
      have ht : t.val = o'.val + (if decide (na = nb) = true then (l.val : ℤ) + g.val - x.val else l.val + g.val + x.val) + c.val := by
        rw [ht, hi9, co, hm]
      obtain ⟨s1, s2, s3⟩ := middle_step o'.val l.val g.val x.val c.val (by omega) (by omega) (by omega) (by omega) h3 (decide (na = nb)) t.val ht
      have hd := u32_of t
      have hrv : r'.val = r.val.set i6.val (IScalar.hcast .U32 t) := by rw [hr']; simp
      have hoo : o' = out.val[h.val + it.start.val]'(by omega) := by rw [ho1]; simp only [hi6]; exact drop_get h4 (by omega) (by omega)
      have hla : l = low.val[0 + it.start.val]'(by omega) := by rw [hl]; simp only [Nat.zero_add]
      have hga : g = high.val[0 + it.start.val]'(by omega) := by rw [hg]; simp only [Nat.zero_add]
      have hxa : x = cross.val[0 + it.start.val]'(by omega) := by rw [hx]; simp only [Nat.zero_add]
      have e : h.val + it'.start.val = h.val + it.start.val + 1 := by omega
      refine ⟨by rw [he]; exact h1, by omega, by omega, by omega, ?_, ?_, by omega⟩
      · rw [hrv, hi6, e, drop_step]; exact drop_next h4
      · rw [hrv, hi6, e, take_step (by omega), take_next (l := out.val) (by omega), pow_next', ← hoo, hs, part_next (by omega), part_next (by omega),
          part_next (by omega), ← hla, ← hga, ← hxa]
        have e2 : (2:ℤ)^(32 * (h.val + it.start.val)) = 2^(32 * h.val) * 2^(32 * it.start.val) := by rw [← pow_add]; congr 1; ring
        push_cast at h5 ⊢
        rw [e2] at h5 ⊢
        have s3 : ((IScalar.hcast .U32 t).val : ℤ) + 2^32 * c'.val = o'.val + (l.val + g.val - (if na = nb then 1 else -1) * x.val) + c.val := by
          rw [hd, hc', s3, ht]; by_cases hs : na = nb <;> simp [hs]
        linear_combination h5 + (2:ℤ)^(32 * h.val) * 2^(32 * it.start.val) * s3
    · obtain ⟨rfl, hs⟩ := ho'
      have e : it.start.val = n.val := by rw [← h1] at h2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e] at h4 h5; exact ⟨h3.1, h3.2, h4, h5⟩
  · exact ⟨rfl, Nat.zero_le _, by simp, rfl, by simp [part_zero]⟩

/-- The third loop carries on through the last quarter. -/
theorem carry_spec (out : Array U32 32#usize) (s n : Usize) (c0 : I64) (V : ℤ) (hs : s.val ≤ n.val) (hn : n.val ≤ 32) (hc : -1 ≤ c0.val ∧ c0.val ≤ 3)
    (hV : ((num (out.val.take s.val) : ℕ) : ℤ) + 2^(32 * s.val) * c0.val + 2^(32 * s.val) * part out.val s.val (n.val - s.val) = V)
    (h0 : 0 ≤ V) (h1 : V < 2^(32 * n.val)) :
    rezanova_bigint.fixed.karatsuba_loop2 { start := s, «end» := n } out c0 ⦃ r => ((num (r.val.take n.val) : ℕ) : ℤ) = V ⦄ := by
  unfold rezanova_bigint.fixed.karatsuba_loop2
  have hdg := digit; have hlo : out.val.length = 32 := out.property
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  apply loop.spec_decr_nat (measure := fun (it, _, _) => n.val - it.start.val)
    (inv := fun (it, r, c) => it.end = n ∧ it.start.val ≤ n.val ∧ (-1 ≤ c.val ∧ c.val ≤ 3) ∧ s.val ≤ it.start.val ∧
      r.val.drop it.start.val = out.val.drop it.start.val ∧
      ((num (r.val.take it.start.val) : ℕ) : ℤ) + 2^(32 * it.start.val) * c.val + 2^(32 * it.start.val) * part out.val it.start.val (n.val - it.start.val) = V)
  · rintro ⟨it, r, c⟩ ⟨g1, g2, g3, g4, g5, g6⟩
    unfold rezanova_bigint.fixed.karatsuba_loop2.body
    simp only at g1 g2 g3 g4 g5 g6 ⊢
    have hlr : r.val.length = 32 := r.property
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs'⟩ := ho'
      have hi : it.start.val < n.val := by rw [← g1]; omega
      simp only
      step as ⟨d, hd⟩
      have bd := digit_lt d; rw [w32] at bd
      have cd := i64_of d
      simp only [lift, bind_ok]
      step as ⟨t, ht⟩
      step as ⟨r', hr'⟩
      step as ⟨c', hc'⟩
      have hc' : c'.val = t.val / 2^32 := by rw [hc', hdg, Int.shiftRight_eq_div_pow]; norm_cast
      have hdd : d = out.val[it.start.val]'(by omega) := by rw [hd]; exact drop_get g5 (by omega) (by omega)
      have hu := u32_of t
      have hrv : r'.val = r.val.set it.start.val (IScalar.hcast .U32 t) := by rw [hr']; simp
      have hp : part out.val it.start.val (n.val - it.start.val) = d.val + 2^32 * part out.val it'.start.val (n.val - it'.start.val) := by
        rw [show n.val - it.start.val = 1 + (n.val - it'.start.val) by omega, part_add (by omega), hs', part_next (by omega), part_zero]
        simp [← hdd]
      refine ⟨by rw [he]; exact g1, by omega, by omega, by omega, by omega, ?_, ?_, by omega⟩
      · rw [hrv, hs', drop_step]; exact drop_next g5
      · rw [hp] at g6
        rw [hrv, hs', take_step (by omega), pow_next', ← hs']
        have e : ((IScalar.hcast .U32 t).val : ℤ) + 2^32 * c'.val = d.val + c.val := by omega
        push_cast at g6 ⊢
        linear_combination g6 + (2:ℤ)^(32 * it.start.val) * e
    · obtain ⟨rfl, hs'⟩ := ho'
      have e : it.start.val = n.val := by rw [← g1] at g2 ⊢; omega
      simp only [WP.spec_ok]
      rw [e, Nat.sub_self, part_zero] at g6
      -- The number fits, so no carry is left.
      have hl := num_lt (r.val.take n.val)
      rw [w32, List.length_take, Nat.min_eq_left (by omega)] at hl
      have hl : ((num (r.val.take n.val) : ℕ) : ℤ) < 2^(32 * n.val) := by exact_mod_cast hl
      have hc0 : c.val = 0 := by
        have hp : (0:ℤ) < 2^(32 * n.val) := by positivity
        have h2 : (0:ℤ) ≤ num (r.val.take n.val) := by positivity
        rcases lt_trichotomy c.val 0 with h | h | h
        · have : (2:ℤ)^(32 * n.val) * c.val ≤ 2^(32 * n.val) * (-1) := mul_le_mul_of_nonneg_left (by omega) hp.le
          push_cast at g6; linarith
        · exact h
        · have : (2:ℤ)^(32 * n.val) * 1 ≤ 2^(32 * n.val) * c.val := mul_le_mul_of_nonneg_left (by omega) hp.le
          push_cast at g6; linarith
      rw [hc0] at g6; simpa using g6
  · exact ⟨rfl, hs, hc, le_rfl, rfl, hV⟩

/-- **`karatsuba`:** the product of two numbers with the same even number of digits, at most 16. -/
theorem karatsuba_spec {A B : Usize} (out : Array U32 32#usize) (a : Array U32 A) (b : Array U32 B) (hAB : A.val = B.val) (h16 : A.val ≤ 16) (h2 : A.val % 2 = 0) :
    rezanova_bigint.fixed.karatsuba out a b ⦃ r => num (r.val.take (A.val + B.val)) = num a.val * num b.val ⦄ := by
  unfold rezanova_bigint.fixed.karatsuba
  have hla := len a; have hlb := len b
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  have hzero : ∀ n, num ((Array.repeat 16#usize 0#u32).val.take n) = 0 := by
    intro n
    have e : (Array.repeat 16#usize 0#u32).val = List.replicate 16 0#u32 := by simp [Array.repeat]
    rw [e, List.take_replicate]; exact num_replicate_zero rfl _
  step as ⟨h, hh⟩
  step with (rows_spec _ a b 0#usize h 0#usize h (by simp; omega) (by simp; omega) (by simp; omega) (by simp) (by omega) (by omega) (hzero _)) as ⟨low, hlow⟩
  step with (rows_spec _ a b h h h h (by omega) (by omega) (by simp; omega) (by simp) (by omega) (by omega) (hzero _)) as ⟨high, hhigh⟩
  step with (halves_apart_spec a h (by omega) (by omega) (by omega)) as ⟨da, na, hda⟩
  step with (halves_apart_spec b h (by omega) (by omega) (by omega)) as ⟨db, nb, hdb⟩
  step with (rows_spec _ da db 0#usize h 0#usize h (by simp; omega) (by simp; omega) (by simp; omega) (by simp) (by simp) (by simp) (hzero _)) as ⟨cross, hcross⟩
  step as ⟨n, hn⟩
  step with (sides_spec out h n low high (by omega) (by omega)) as ⟨o1, s1, s2⟩
  step as ⟨n', hn'⟩
  step with (middle_spec o1 h n' low high cross na nb (by omega) (by omega)) as ⟨o2, c, c1, c2, m1, m2⟩
  step as ⟨i2, hi2⟩
  step as ⟨i3, hi3⟩
  have hl1 : o1.val.length = 32 := o1.property
  have hl2 : o2.val.length = 32 := o2.property
  have hnn : n'.val = n.val := by omega
  have hn2 : n.val = h.val + h.val := by omega
  have front : ∀ (l : List U32) k, part l 0 k = num (l.take k) := fun l k => by simp [part]
  rw [hnn] at m1 m2
  -- The parts of a and b.
  have ea : num a.val = part a.val 0 h.val + 2^(32 * h.val) * part a.val h.val h.val := by
    have := part_add (l := a.val) (s := 0) (j := h.val) (k := h.val) (by omega)
    rw [Nat.zero_add] at this
    rw [← this, ← part_all]; congr 1; omega
  have eb : num b.val = part b.val 0 h.val + 2^(32 * h.val) * part b.val h.val h.val := by
    have := part_add (l := b.val) (s := 0) (j := h.val) (k := h.val) (by omega)
    rw [Nat.zero_add] at this
    rw [← this, ← part_all]; congr 1; omega
  rw [front low.val, hn2, hlow] at s1
  rw [front high.val, hn2, hhigh] at s2
  -- The first three quarters and the last one of the outer products.
  have eo : part o1.val 0 (h.val + h.val) + 2^(32 * (h.val + h.val)) * part o1.val (h.val + h.val) (h.val + h.val) =
      num (o1.val.take (h.val + n.val)) + 2^(32 * (h.val + n.val)) * part o1.val (h.val + n.val) h.val := by
    have e1 := part_add (l := o1.val) (s := 0) (j := h.val + h.val) (k := h.val + h.val) (by omega)
    have e2 := part_add (l := o1.val) (s := 0) (j := h.val + n.val) (k := h.val) (by omega)
    rw [Nat.zero_add] at e1 e2
    rw [← e1, ← front, ← e2]; congr 1; omega
  have hsame : part o2.val (h.val + n.val) h.val = part o1.val (h.val + n.val) h.val := by unfold part; rw [m1]
  have hi2' : i2.val = h.val + n.val := by omega
  have hi3' : i3.val = A.val + B.val := by omega
  have hV : ((num (o2.val.take i2.val) : ℕ) : ℤ) + 2^(32 * i2.val) * c.val + 2^(32 * i2.val) * part o2.val i2.val (i3.val - i2.val) = ((num a.val * num b.val : ℕ) : ℤ) := by
    rw [hi2', show i3.val - (h.val + n.val) = h.val by omega, hsame, m2, front low.val, front high.val, front cross.val, hn2, hlow, hhigh, hcross]
    rw [s1, s2, hn2] at eo
    have eo : ((part a.val 0 h.val * part b.val 0 h.val : ℕ) : ℤ) + 2^(32 * (h.val + h.val)) * ((part a.val h.val h.val * part b.val h.val h.val : ℕ) : ℤ) =
      num (o1.val.take (h.val + (h.val + h.val))) + 2^(32 * (h.val + (h.val + h.val))) * part o1.val (h.val + (h.val + h.val)) h.val := by exact_mod_cast eo
    have hH : (2:ℤ)^(32 * (h.val + h.val)) = 2^(32 * h.val) * 2^(32 * h.val) := by rw [← pow_add]; congr 1; ring
    have hx : (if na = nb then (1:ℤ) else -1) * ((part da.val 0 h.val * part db.val 0 h.val : ℕ) : ℤ) =
        ((part a.val h.val h.val : ℤ) - part a.val 0 h.val) * ((part b.val h.val h.val : ℤ) - part b.val 0 h.val) := by
      push_cast; rw [hda, hdb]; cases na <;> cases nb <;> simp <;> ring
    rw [hx, ea, eb]
    rw [hH] at eo
    push_cast at eo ⊢
    linear_combination -eo
  have hfit : ((num a.val * num b.val : ℕ) : ℤ) < 2^(32 * i3.val) := by
    have h1 := num_lt a.val; have h2 := num_lt b.val
    rw [w32, hla] at h1; rw [w32, hlb] at h2
    have : num a.val * num b.val < 2^(32 * i3.val) := by
      rw [hi3', Nat.mul_add, pow_add]
      exact Nat.mul_lt_mul_of_lt_of_le h1 h2.le (by positivity)
    exact_mod_cast this
  apply WP.spec_mono (carry_spec o2 i2 i3 c _ (by omega) (by omega) ⟨c1, c2⟩ hV (by positivity) hfit)
  intro r hr
  rw [hi3'] at hr
  exact_mod_cast hr

/-! ### The product -/

theorem longest : rezanova_bigint.fixed.LONGEST.val = 16 := by unfold rezanova_bigint.fixed.LONGEST; rfl

/-- **`product`:** both ways give the product. The operands have at most 8 words, and equal ones a whole number of them. -/
theorem product_spec {A B : Usize} (a : Array U32 A) (b : Array U32 B) (hA : A.val ≤ 16) (hB : B.val ≤ 16) (h2 : A.val % 2 = 0) :
    rezanova_bigint.fixed.product a b ⦃ r => num (r.val.take (A.val + B.val)) = num a.val * num b.val ⦄ := by
  unfold rezanova_bigint.fixed.product
  have hla := len a; have hlb := len b
  have g1 : A ≤ rezanova_bigint.fixed.LONGEST := (UScalar.le_equiv _ _).mpr (by rw [longest]; exact hA)
  have g2 : B ≤ rezanova_bigint.fixed.LONGEST := (UScalar.le_equiv _ _).mpr (by rw [longest]; exact hB)
  simp only [massert, g1, g2, ↓reduceIte, bind_ok]
  have hzero : num ((Array.repeat 32#usize 0#u32).val.take B.val) = 0 := by
    have e : (Array.repeat 32#usize 0#u32).val = List.replicate 32 0#u32 := by simp [Array.repeat]
    rw [e, List.take_replicate]; exact num_replicate_zero rfl _
  have hrows : rezanova_bigint.fixed.rows (Array.repeat 32#usize 0#u32) a 0#usize A b 0#usize B ⦃ r => num (r.val.take (A.val + B.val)) = num a.val * num b.val ⦄ := by
    apply WP.spec_mono (rows_spec _ a b 0#usize A 0#usize B (by simp) (by simp) (by simp; omega) (by simp) (by omega) (by omega) hzero)
    intro r hr
    rw [hr, show (0#usize : Usize).val = 0 from rfl, ← hla, ← hlb, part_all, part_all]
  split
  · next h =>
    split
    · exact karatsuba_spec _ a b (congrArg UScalar.val h) hA h2
    · exact hrows
  · exact hrows

/-- **`set_mul`:** the exact product. -/
theorem set_mul_spec {D A B : Usize} (x : Fix D) (a : Fix A) (b : Fix B) (hD : D.val = A.val + B.val) (hA : A.val ≤ 16) (hB : B.val ≤ 16) (h2 : A.val % 2 = 0) :
    windows.set_mul x a b ⦃ r => nat r = nat a * nat b ⦄ := by
  unfold windows.set_mul rezanova_bigint.fixed.Fixed.set_mul
  have hmax : 2^32 - 1 ≤ Usize.max := by scalar_tac
  step as ⟨i, hi⟩
  have h : D = i := UScalar.eq_of_val_eq (by omega)
  simp only [massert, h, ↓reduceIte, bind_ok]
  subst h
  step with (product_spec a b hA hB h2) as ⟨p, hp⟩
  have hlp : p.val.length = 32 := p.property
  unfold rezanova_bigint.fixed.Fixed.set_mul_loop
  apply loop.spec_decr_nat (measure := fun (it, _) => D.val - it.start.val)
    (inv := fun (it, r) => it.end = D ∧ it.start.val ≤ D.val ∧ num (r.val.take it.start.val) = num (p.val.take it.start.val))
  · rintro ⟨it, r⟩ ⟨h1, h3, h4⟩
    unfold rezanova_bigint.fixed.Fixed.set_mul_loop.body
    simp only at h1 h3 h4 ⊢
    have hlr := len r
    step as ⟨o, it', ho', he⟩
    split at ho'
    · obtain ⟨rfl, hs⟩ := ho'
      have hi : it.start.val < D.val := by rw [← h1]; omega
      simp only
      step as ⟨d, hd⟩
      step as ⟨r', hr'⟩
      have hrv : r'.val = r.val.set it.start.val d := by rw [hr']; simp
      refine ⟨by rw [he]; exact h1, by omega, ?_, by omega⟩
      rw [hrv, hs, take_step (by omega), take_next (by omega), h4, hd]
    · obtain ⟨rfl, hs⟩ := ho'
      have e : it.start.val = D.val := by rw [← h1] at h3 ⊢; omega
      simp only [WP.spec_ok]
      rw [e, List.take_of_length_le (l := r.val) (by omega), hD, hp] at h4
      exact h4
  · exact ⟨rfl, Nat.zero_le _, by simp⟩

end FixedMul64
