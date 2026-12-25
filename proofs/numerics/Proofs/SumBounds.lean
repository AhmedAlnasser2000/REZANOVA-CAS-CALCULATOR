-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- How large the numbers in a long sum get (`docs/architecture/numerics/n2-spec.md` §5): a sum of n products, cut p + g + 2 places
under the highest top, has at most p + 2g + 2 bits, where g is the bit length of n. No Rust here. -/
import Mathlib.Tactic
import Proofs.SumReference
import Proofs.Window
open Bigint Rounding

namespace Exact

theorem bits_mul (a b : ℤ) : (a * b).natAbs < 2^(bits a + bits b) := by
  rw [Int.natAbs_mul, pow_add]
  exact Nat.mul_lt_mul'' (lt_two_pow_bits a) (lt_two_pow_bits b)

/-- A number m·2^e under the top E has less than E − low bits left when it is cut at low. -/
theorem cutTo_lt {m e low : ℤ} {n k : ℕ} (hm : m.natAbs < 2^n) (h : e + n ≤ low + k) : |cutTo m e low| < 2^k := by
  rw [Windows.cutTo_abs]
  have key : (if low ≤ e then m.natAbs * 2^(e - low).toNat else m.natAbs / 2^(low - e).toNat : ℕ) < 2^k := by
    split
    · next h1 =>
      calc m.natAbs * 2^(e - low).toNat < 2^n * 2^(e - low).toNat := Nat.mul_lt_mul_of_pos_right hm (by positivity)
        _ = 2^(n + (e - low).toNat) := (pow_add _ _ _).symm
        _ ≤ 2^k := Nat.pow_le_pow_right (by norm_num) (by omega)
    · next h1 =>
      rw [Nat.div_lt_iff_lt_mul (by positivity), ← pow_add]
      exact lt_of_lt_of_le hm (Nat.pow_le_pow_right (by norm_num) (by omega))
  exact_mod_cast key

theorem Term.top_eq {t : Term} (ha : t.a.m ≠ 0) (hb : t.b.m ≠ 0) : t.top = ((t.a.e + bits t.a.m + (t.b.e + bits t.b.m) : ℤ) : WithBot ℤ) := by
  unfold Term.top topOf; rw [ite_eq_right ha, ite_eq_right hb]; rfl

theorem Term.cut_zero {t : Term} (h : t.a.m = 0 ∨ t.b.m = 0) (low : ℤ) : t.cut low = 0 := by
  have : t.a.m * t.b.m = 0 := by rcases h with h | h <;> rw [h] <;> ring
  unfold Term.cut cutTo; rw [this]; split <;> simp

theorem Term.cut_lt {t : Term} {E low : ℤ} {k : ℕ} (ht : t.top ≤ E) (h : E ≤ low + k) : |t.cut low| < 2^k := by
  by_cases h0 : t.a.m = 0 ∨ t.b.m = 0
  · rw [Term.cut_zero h0, abs_zero]; positivity
  · push Not at h0
    rw [Term.top_eq h0.1 h0.2, WithBot.coe_le_coe] at ht
    exact cutTo_lt (bits_mul _ _) (by push_cast; omega)

/-- A product that ends below the window gives nothing. -/
theorem Term.cut_below {t : Term} (ha : t.a.m ≠ 0) (hb : t.b.m ≠ 0) {low : ℤ} (h : t.a.e + bits t.a.m + (t.b.e + bits t.b.m) ≤ low) : t.cut low = 0 := by
  have h1 := Term.cut_lt (t := t) (E := low) (low := low) (k := 0) (by rw [Term.top_eq ha hb]; exact WithBot.coe_le_coe.mpr h) (by simp)
  rw [pow_zero] at h1
  exact Int.abs_lt_one_iff.mp h1

section
variable {I : Finset ℕ} {t : ℕ → Term} {p : ℕ}

theorem top_le {i : ℕ} (hi : i ∈ I) : (t i).top ≤ I.sup fun i => (t i).top := Finset.le_sup (f := fun i => (t i).top) hi
theorem spread_le {i : ℕ} (hi : i ∈ I) : (t i).spread ≤ I.sup fun i => (t i).spread := Finset.le_sup (f := fun i => (t i).spread) hi

/-- Every product in the window ends less than p + g + 2 places above its last place. -/
theorem top_room {i : ℕ} (hi : i ∈ I) : (t i).top ≤ ((lowOf I t p + (p + bits (I.card : ℤ) + 2 : ℕ) : ℤ) : WithBot ℤ) := by
  have h := top_le (t := t) hi
  unfold lowOf place
  cases hE : I.sup fun i => (t i).top with
  | bot => rw [hE, le_bot_iff] at h; rw [h]; exact bot_le
  | coe e => rw [hE] at h; refine h.trans (WithBot.coe_le_coe.mpr ?_); rw [WithBot.unbotD_coe]; omega

/-- **A sum of cut products, over any part of them, has at most p + 2g + 2 bits.** -/
theorem cutSum_bits {J : Finset ℕ} (hJ : J ⊆ I) : bits (cutSum J t (lowOf I t p)) ≤ p + 2 * bits (I.card : ℤ) + 2 := by
  set g := bits (I.card : ℤ)
  rw [bits_le]
  have h1 : |cutSum J t (lowOf I t p)| ≤ J.card * 2^(p + g + 2) := by
    unfold cutSum
    refine (Finset.abs_sum_le_sum_abs _ _).trans ?_
    calc _ ≤ J.card • (2:ℤ)^(p + g + 2) := Finset.sum_le_card_nsmul _ _ _ fun i hi => (Term.cut_lt (top_room (hJ hi)) (le_refl _)).le
      _ = _ := by rw [nsmul_eq_mul]
  have h2 : (J.card : ℤ) < 2^g := by
    have h3 := lt_two_pow_bits (I.card : ℤ)
    rw [Int.natAbs_natCast] at h3
    have := lt_of_le_of_lt (Finset.card_le_card hJ) h3
    exact_mod_cast this
  have h3 : |cutSum J t (lowOf I t p)| < 2^(p + 2 * g + 2) := by
    calc _ ≤ _ := h1
      _ < 2^g * 2^(p + g + 2) := mul_lt_mul_of_pos_right h2 (by positivity)
      _ = _ := by rw [← pow_add]; congr 1; ring
  rw [Int.abs_eq_natAbs] at h3
  exact_mod_cast h3
end

end Exact
