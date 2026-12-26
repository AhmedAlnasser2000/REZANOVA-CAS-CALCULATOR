-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- More about rounding once (`Rounding.lean`), as mathematics: sizes instead of signed numbers, how far the top moves, and how
long the result is. -/
import Mathlib.Tactic
import Proofs.Bigint
import Proofs.Rounding
import Proofs.RoundingInt
open Bigint

namespace Rounding
variable {w : Way} {p : ℕ} {q r : ℚ}

/-- Rounding keeps the sign. -/
theorem IsRnd.same_sign (h : IsRnd w p q r) : 0 ≤ q * r := by
  rcases h with ⟨h1, h2⟩ | ⟨q0, n, hr, hn⟩
  · rw [h1, zero_mul]
  · have hg := two_pos (top q - p)
    set g := (2:ℚ)^(top q - p) with hgd
    have key : 0 ≤ q / g * n := by
      cases w with
      | up => exact hn.2.2
      | down => exact hn.2.2
      | near =>
        have hn : |q / g - n| < 1/2 ∨ (|q / g - n| = 1/2 ∧ n % 2 = 0) := hn
        have h1 : |q / g - n| ≤ 1/2 := by rcases hn with h | h; exacts [h.le, h.1.le]
        obtain ⟨h2, h3⟩ := abs_le.mp h1
        rcases lt_trichotomy n 0 with h | h | h
        · have h : (n:ℚ) ≤ -1 := by exact_mod_cast (show n ≤ -1 by omega)
          exact mul_nonneg_of_nonpos_of_nonpos (by linarith) (by linarith)
        · rw [h]; simp
        · have h : (1:ℚ) ≤ n := by exact_mod_cast (show 1 ≤ n by omega)
          exact mul_nonneg (by linarith) (by linarith)
    rw [hr]
    have : q * (n * g) = q / g * n * (g * g) := by field_simp
    rw [this]; positivity

/-- The size of the rounded number is the rounded size. -/
theorem IsRnd.abs (h : IsRnd w p q r) : IsRnd w p |q| |r| := by
  have hs := h.same_sign
  rcases le_total 0 q with hq | hq
  · rw [abs_of_nonneg hq]
    rcases hq.eq_or_lt with h0 | h0
    · rcases h with ⟨h1, h2⟩ | ⟨h1, _⟩
      · rw [h2, abs_zero]; exact Or.inl ⟨h1, rfl⟩
      · exact absurd h0.symm h1
    · rw [abs_of_nonneg (by by_contra hc; nlinarith [mul_neg_of_pos_of_neg h0 (not_le.mp hc)])]; exact h
  · rw [abs_of_nonpos hq]
    rcases hq.eq_or_lt with h0 | h0
    · rcases h with ⟨h1, h2⟩ | ⟨h1, _⟩
      · rw [h2, abs_zero, h1, neg_zero]; exact Or.inl ⟨rfl, rfl⟩
      · exact absurd h0 h1
    · rw [abs_of_nonpos (by by_contra hc; nlinarith [mul_neg_of_neg_of_pos h0 (not_le.mp hc)])]; exact h.neg

/-- The rounded number is n units, with n from 2^(p−1) to 2^p in size. -/
theorem IsRnd.units (hp : 1 ≤ p) (h : IsRnd w p q r) (q0 : q ≠ 0) :
    ∃ n : ℤ, r = n * 2^(top q - p) ∧ 2^(p-1) ≤ |n| ∧ |n| ≤ 2^p := by
  rcases h with ⟨h1, _⟩ | ⟨_, n, hr, hn⟩
  · exact absurd h1 q0
  refine ⟨n, hr, ?_⟩
  obtain ⟨t1, t2⟩ := top_spec q0
  have hg := two_pos (top q - p)
  have two : (2:ℚ) ≠ 0 := by norm_num
  have x1 : (2:ℚ)^(p-1) ≤ |q / 2^(top q - p)| := by
    rw [abs_div, abs_of_pos hg, le_div_iff₀ hg, ← zpow_natCast, ← zpow_add₀ two]
    rwa [show (((p-1 : ℕ) : ℤ) + (top q - p)) = top q - 1 by omega]
  have x2 : |q / 2^(top q - p)| < 2^p := by
    rw [abs_div, abs_of_pos hg, div_lt_iff₀ hg, ← zpow_natCast, ← zpow_add₀ two]; simpa using t2
  generalize q / 2^(top q - p) = x at *
  have key : |x| - 1 < |(n:ℚ)| ∧ |(n:ℚ)| < |x| + 1 := by
    cases w with
    | up => exact ⟨by linarith [hn.1], hn.2.1⟩
    | down => exact ⟨by linarith [hn.2.1], by linarith [hn.1]⟩
    | near =>
      have hn : |x - n| < 1/2 ∨ (|x - n| = 1/2 ∧ n % 2 = 0) := hn
      have h1 : |x - n| ≤ 1/2 := by rcases hn with h | h; exacts [h.le, h.1.le]
      have h2 := abs_sub_abs_le_abs_sub x (n:ℚ)
      have h3 := abs_sub_abs_le_abs_sub (n:ℚ) x
      rw [abs_sub_comm (n:ℚ) x] at h3
      exact ⟨by linarith, by linarith⟩
  have h1 : (2:ℚ)^(p-1) - 1 < |(n:ℚ)| := by linarith
  have h2 : |(n:ℚ)| < 2^p + 1 := by linarith
  rw [← Int.cast_abs] at h1 h2
  have h1 : (2:ℤ)^(p-1) - 1 < |n| := by exact_mod_cast h1
  have h2 : |n| < 2^p + 1 := by exact_mod_cast h2
  exact ⟨by omega, by omega⟩

theorem IsRnd.ne_zero (hp : 1 ≤ p) (h : IsRnd w p q r) (q0 : q ≠ 0) : r ≠ 0 := by
  obtain ⟨n, hr, h1, _⟩ := h.units hp q0
  have : n ≠ 0 := by rintro rfl; have : (0:ℤ) < 2^(p-1) := by positivity
                     simp at h1; omega
  rw [hr]; exact mul_ne_zero (by exact_mod_cast this) (two_pos _).ne'

/-- Rounding moves the top by one place at most, and only up. -/
theorem IsRnd.top_le (hp : 1 ≤ p) (h : IsRnd w p q r) (q0 : q ≠ 0) : top q ≤ top r ∧ top r ≤ top q + 1 := by
  obtain ⟨n, hr, h1, h2⟩ := h.units hp q0
  have two : (2:ℚ) ≠ 0 := by norm_num
  have hg := two_pos (top q - p)
  have e1 : |r| = |n| * 2^(top q - p) := by rw [hr, abs_mul, abs_of_pos hg]; push_cast; rfl
  have b1 : (2:ℚ)^(top q - 1) ≤ |r| := by
    rw [e1, show top q - 1 = ((p-1 : ℕ) : ℤ) + (top q - p) by omega, zpow_add₀ two, zpow_natCast]
    exact mul_le_mul_of_nonneg_right (by exact_mod_cast h1) hg.le
  have b2 : |r| ≤ (2:ℚ)^(top q) := by
    rw [e1]
    calc (|n| : ℤ) * (2:ℚ)^(top q - p) ≤ 2^p * 2^(top q - p) := mul_le_mul_of_nonneg_right (by exact_mod_cast h2) hg.le
      _ = 2^(top q) := by rw [← zpow_natCast, ← zpow_add₀ two]; congr 1; ring
  have r0 := h.ne_zero hp q0
  obtain ⟨t1, t2⟩ := top_spec r0
  constructor
  · have := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp (lt_of_le_of_lt b1 t2)
    omega
  · have := (zpow_le_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp (le_trans t1 b2)
    omega

theorem IsRnd.short (hp : 1 ≤ p) (h : IsRnd w p q r) : Short p r := by
  by_cases q0 : q = 0
  · rcases h with ⟨_, h⟩ | ⟨h, _⟩
    · exact ⟨0, 0, by rw [h]; simp, by simp⟩
    · exact absurd q0 h
  · obtain ⟨n, hr, _, h2⟩ := h.units hp q0
    exact ⟨n, _, hr, h2⟩

/-- An odd mantissa of a number of p bits has at most p bits. -/
theorem Short.bits_le (hp : 1 ≤ p) {m e : ℤ} (ho : m % 2 = 1) (h : Short p ((m:ℚ) * 2^e)) : bits m ≤ p := by
  obtain ⟨n, f, hq, hn⟩ := h
  have two : (2:ℚ) ≠ 0 := by norm_num
  rw [Bigint.bits_le, ← Int.ofNat_lt, Int.natCast_natAbs]; push_cast
  by_cases hef : e ≤ f
  · have e1 : m = n * 2^(f - e).toNat := by
      have : (m:ℚ) = ((n * 2^(f - e).toNat : ℤ) : ℚ) := by
        push_cast
        rw [← zpow_natCast, Int.toNat_of_nonneg (by omega), zpow_sub₀ two, ← mul_div_assoc, ← hq]
        have := (two_pos e).ne'; field_simp
      exact_mod_cast this
    cases h0 : (f - e).toNat with
    | zero =>
      rw [h0, pow_zero, mul_one] at e1
      subst e1
      rcases hn.lt_or_eq with h | h
      · exact h
      · exfalso
        have : (2:ℤ) ∣ |m| := by rw [h]; exact dvd_pow_self 2 (by omega)
        rw [dvd_abs] at this; omega
    | succ k =>
      rw [h0, pow_succ, ← mul_assoc] at e1; omega
  · have e1 : m * 2^(e - f).toNat = n := by
      have : ((m * 2^(e - f).toNat : ℤ) : ℚ) = n := by
        push_cast
        rw [← zpow_natCast, Int.toNat_of_nonneg (by omega), zpow_sub₀ two, ← mul_div_assoc, hq]
        have := (two_pos f).ne'; field_simp
      exact_mod_cast this
    obtain ⟨k, hk⟩ : ∃ k, (e - f).toNat = k + 1 := ⟨(e - f).toNat - 1, by omega⟩
    rw [hk] at e1
    have m0 : 0 < |m| := abs_pos.mpr (by omega)
    have : |m| * 2^(k+1) ≤ 2^p := by rw [← abs_of_pos (show (0:ℤ) < 2^(k+1) by positivity), ← abs_mul, e1]; exact hn
    have : (1:ℤ) ≤ 2^k := one_le_pow₀ (by norm_num)
    rw [pow_succ] at *
    nlinarith

/-! ### Comparing with a short number -/

theorem Short.abs {x : ℚ} (h : Short p x) : Short p |x| := by
  obtain ⟨n, e, hx, hn⟩ := h
  exact ⟨|n|, e, by rw [hx, _root_.abs_mul, abs_of_pos (two_pos _)]; push_cast; rfl, by rwa [_root_.abs_abs]⟩

/-- A short number is a whole multiple of the last kept place of any number at most as large. -/
theorem Short.on_grid (hp : 1 ≤ p) {s : ℚ} (hs : Short p s) (h : 2^(top q - 1) ≤ s) : ∃ c : ℤ, s = c * 2^(top q - p) := by
  obtain ⟨m, e, hs, hm⟩ := hs
  have two : (2:ℚ) ≠ 0 := by norm_num
  by_cases he : top q - p ≤ e
  · refine ⟨m * 2^(e - (top q - p)).toNat, ?_⟩
    rw [hs]; push_cast
    rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ two, Int.toNat_of_nonneg (by omega)]
    congr 2; ring
  · refine ⟨2^(p-1), ?_⟩
    have g : (2:ℚ)^(top q - 1) = ((2^(p-1) : ℤ) : ℚ) * 2^(top q - p) := by
      push_cast; rw [← zpow_natCast, ← zpow_add₀ two]; congr 1; omega
    rw [← g]
    apply le_antisymm _ h
    have m1 : (m:ℚ) ≤ 2^p := by exact_mod_cast le_trans (le_abs_self m) hm
    calc s = m * 2^e := hs
      _ ≤ 2^p * 2^e := mul_le_mul_of_nonneg_right m1 (two_pos e).le
      _ = 2^(p + e) := by rw [← zpow_natCast, ← zpow_add₀ two]
      _ ≤ 2^(top q - 1) := zpow_le_zpow_right₀ (by norm_num) (by omega)

/-- **Rounding down gives the greatest number of p bits that is not above.** -/
theorem down_greatest (hp : 1 ≤ p) (q0 : 0 ≤ q) (h : IsRnd .down p q r) {s : ℚ} (hs : Short p s) (hq : s ≤ q) : s ≤ r := by
  rcases q0.eq_or_lt with h0 | h0
  · rcases h with ⟨_, h⟩ | ⟨h, _⟩
    · rw [h, h0]; exact hq
    · exact absurd h0.symm h
  · have hsign := h.same_sign
    have r0 : 0 ≤ r := by by_contra hc; nlinarith [mul_neg_of_pos_of_neg h0 (not_le.mp hc)]
    obtain ⟨n, hr, n1, _⟩ := h.units hp h0.ne'
    have hg := two_pos (top q - p)
    have two : (2:ℚ) ≠ 0 := by norm_num
    have npos : 0 ≤ n := by
      by_contra hc
      have : (n:ℚ) < 0 := by exact_mod_cast not_le.mp hc
      rw [hr] at r0; nlinarith [mul_neg_of_neg_of_pos this hg]
    rw [abs_of_nonneg npos] at n1
    have low : (2:ℚ)^(top q - 1) ≤ r := by
      rw [hr, show top q - 1 = ((p-1 : ℕ) : ℤ) + (top q - p) by omega, zpow_add₀ two, zpow_natCast]
      exact mul_le_mul_of_nonneg_right (by exact_mod_cast n1) hg.le
    by_cases hsl : (2:ℚ)^(top q - 1) ≤ s
    · obtain ⟨c, hc⟩ := hs.on_grid hp hsl
      have h2 := h.down_le.2.1 h0.ne'
      rw [abs_of_pos h0, abs_of_nonneg r0, hr] at h2
      have h3 : (c:ℚ) * 2^(top q - p) < (n + 1) * 2^(top q - p) := by rw [← hc]; linarith
      have h4 := lt_of_mul_lt_mul_right h3 hg.le
      have h5 : c < n + 1 := by exact_mod_cast h4
      rw [hc, hr]
      exact mul_le_mul_of_nonneg_right (by exact_mod_cast (show c ≤ n by omega)) hg.le
    · exact le_trans (not_le.mp hsl).le low

namespace StandsFor

theorem abs {x : ℚ} (h : StandsFor p x q) : StandsFor p |x| |q| := by
  obtain ⟨h1, h2⟩ := h.sign
  rcases lt_trichotomy q 0 with h0 | h0 | h0
  · rw [abs_of_neg h0, abs_of_neg (h2.mpr h0)]; exact h.neg
  · rw [h0] at h1 h2 ⊢
    have : x = 0 := le_antisymm (not_lt.mp (mt h1.mp (lt_irrefl _))) (not_lt.mp (mt h2.mp (lt_irrefl _)))
    rw [this]; exact Or.inl rfl
  · rw [abs_of_pos h0, abs_of_pos (h1.mpr h0)]; exact h

/-- No short number lies between x and q. -/
theorem lt_iff {x s : ℚ} (h : StandsFor p x q) (hs : Short p s) (hx : 0 ≤ x) : s < x ↔ s < q := by
  rcases h with rfl | ⟨a, e, ha, hx', hq⟩
  · exact Iff.rfl
  · have he := two_pos e
    have pp : (0:ℤ) < 2^p := by positivity
    rcases ha with ha | ha
    · -- s is at most the lower neighbour, or at least the upper one.
      have : s ≤ (a:ℚ) * 2^e ∨ (a + 1) * 2^e ≤ s := by
        obtain ⟨m, f, hs, hm⟩ := hs
        have two : (2:ℚ) ≠ 0 := by norm_num
        by_cases hf : e ≤ f
        · have e1 : s = ((m * 2^(f - e).toNat : ℤ) : ℚ) * 2^e := by
            rw [hs]; push_cast
            rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ two, Int.toNat_of_nonneg (by omega)]
            congr 2; ring
          rcases le_or_gt (m * 2^(f - e).toNat) a with h | h
          · left; rw [e1]; exact mul_le_mul_of_nonneg_right (by exact_mod_cast h) he.le
          · right; rw [e1]; exact mul_le_mul_of_nonneg_right (by exact_mod_cast h) he.le
        · left
          have m1 : (m:ℚ) ≤ 2^p := by exact_mod_cast le_trans (le_abs_self m) hm
          have a1 : (2:ℚ)^p ≤ a := by exact_mod_cast ha
          calc s = m * 2^f := hs
            _ ≤ 2^p * 2^f := mul_le_mul_of_nonneg_right m1 (two_pos f).le
            _ ≤ a * 2^e := mul_le_mul a1 (zpow_le_zpow_right₀ (by norm_num) (by omega)) (two_pos f).le (by linarith [show (0:ℚ) < 2^p by positivity])
      rcases this with h | h
      · exact ⟨fun _ => by linarith [hq.1], fun _ => by linarith [hx'.1]⟩
      · exact ⟨fun h' => by linarith [hx'.2], fun h' => by linarith [hq.2]⟩
    · exfalso
      have : (a:ℚ) + 1 < 0 := by have : a + 1 < 0 := by omega
                                 exact_mod_cast this
      have := mul_neg_of_neg_of_pos this he
      linarith [hx'.2]

/-- Scaling by a power of two. -/
theorem scale {x : ℚ} (h : StandsFor p x q) (k : ℤ) : StandsFor p (x * 2^k) (q * 2^k) := by
  rcases h with rfl | ⟨a, e, ha, hx, hq⟩
  · exact Or.inl rfl
  · have hk := two_pos k
    have e1 : (2:ℚ)^(e + k) = 2^e * 2^k := zpow_add₀ (by norm_num) _ _
    refine Or.inr ⟨a, e + k, ha, ⟨?_, ?_⟩, ⟨?_, ?_⟩⟩ <;> rw [e1, ← mul_assoc]
    · exact mul_lt_mul_of_pos_right hx.1 hk
    · exact mul_lt_mul_of_pos_right hx.2 hk
    · exact mul_lt_mul_of_pos_right hq.1 hk
    · exact mul_lt_mul_of_pos_right hq.2 hk

end StandsFor

end Rounding
