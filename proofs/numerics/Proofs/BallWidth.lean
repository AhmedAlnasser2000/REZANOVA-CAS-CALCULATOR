-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Balls are not wider than they must be (`docs/architecture/numerics/n2-spec.md` §8): rounding the radius to 30 bits makes it
at most 1 + 2^−20 times as large as the bound without that rounding. And a single rounding is right to half a unit. -/
import Mathlib.Tactic
import Proofs.BallReference
open Bigint Rounding

namespace Exact

/-- One rounding up of a size makes it at most 1 + 2^−29 times as large. -/
theorem up30_le {q : ℚ} (h : 0 ≤ q) : up30 q ≤ q * (1 + 1/2^29) := by
  rcases h.eq_or_lt with h0 | h0
  · subst h0
    rcases rnd_spec .up 30 0 with ⟨_, h⟩ | ⟨h, _⟩
    · rw [show up30 0 = 0 from h]; simp
    · exact absurd rfl h
  · obtain ⟨_, h2, _⟩ := (rnd_spec .up 30 q).up_ge
    have h2 := h2 h0.ne'
    have h3 := up30_nonneg h
    rw [show |rnd .up 30 q| = up30 q from abs_of_nonneg h3, abs_of_pos h0] at h2
    have h4 := (top_spec h0.ne').1
    rw [abs_of_pos h0] at h4
    have h5 : (2:ℚ)^(top q - (30:ℕ)) = 2^(top q - 1) * (1/2^29) := by
      rw [show top q - ((30:ℕ):ℤ) = (top q - 1) + (-29) by push_cast; ring, zpow_add₀ (by norm_num)]; norm_num
    rw [h5] at h2
    nlinarith

/-- One rounding down of a size leaves at least 1 − 2^−29 of it. -/
theorem dn30_ge {q : ℚ} (h : 0 ≤ q) : q * (1 - 1/2^29) ≤ dn30 q := by
  rcases h.eq_or_lt with h0 | h0
  · subst h0; rw [zero_mul]; exact (dn30_le (le_refl _)).1
  · obtain ⟨_, h2, _⟩ := (rnd_spec .down 30 q).down_le
    have h2 := h2 h0.ne'
    have h3 := (dn30_le h).1
    rw [show |rnd .down 30 q| = dn30 q from abs_of_nonneg h3, abs_of_pos h0] at h2
    have h4 := (top_spec h0.ne').1
    rw [abs_of_pos h0] at h4
    have h5 : (2:ℚ)^(top q - (30:ℕ)) = 2^(top q - 1) * (1/2^29) := by
      rw [show top q - ((30:ℕ):ℤ) = (top q - 1) + (-29) by push_cast; ring, zpow_add₀ (by norm_num)]; norm_num
    rw [h5] at h2
    nlinarith

/-- `y` is at most `n` such roundings above `x`. -/
def Loose (n : ℕ) (x y : ℚ) : Prop := 0 ≤ y ∧ y ≤ x * (1 + 1/2^28)^n

theorem Loose.refl {x : ℚ} (h : 0 ≤ x) : Loose 0 x x := ⟨h, by simp⟩

theorem Loose.nonneg {n : ℕ} {x y : ℚ} (h : Loose n x y) : 0 ≤ x := by
  by_contra hc
  have : x * (1 + 1/2^28)^n < 0 := mul_neg_of_neg_of_pos (not_le.mp hc) (by positivity)
  linarith [h.1, h.2]

theorem Loose.mono {n k : ℕ} {x y : ℚ} (h : Loose n x y) (hk : n ≤ k) : Loose k x y :=
  ⟨h.1, le_trans h.2 (mul_le_mul_of_nonneg_left (pow_le_pow_right₀ (by norm_num) hk) h.nonneg)⟩

theorem Loose.up {n : ℕ} {x y : ℚ} (h : Loose n x y) : Loose (n+1) x (up30 y) := by
  refine ⟨up30_nonneg h.1, ?_⟩
  calc up30 y ≤ y * (1 + 1/2^29) := up30_le h.1
    _ ≤ x * (1 + 1/2^28)^n * (1 + 1/2^28) := mul_le_mul h.2 (by norm_num) (by norm_num) (mul_nonneg h.nonneg (by positivity))
    _ = _ := by rw [pow_succ]; ring

theorem Loose.add {n : ℕ} {x y x' y' : ℚ} (h : Loose n x y) (h' : Loose n x' y') : Loose n (x + x') (y + y') :=
  ⟨add_nonneg h.1 h'.1, by rw [add_mul]; exact add_le_add h.2 h'.2⟩

theorem Loose.mul {n k : ℕ} {x y x' y' : ℚ} (h : Loose n x y) (h' : Loose k x' y') : Loose (n+k) (x * x') (y * y') := by
  refine ⟨mul_nonneg h.1 h'.1, ?_⟩
  calc y * y' ≤ (x * (1 + 1/2^28)^n) * (x' * (1 + 1/2^28)^k) := mul_le_mul h.2 h'.2 h'.1 (mul_nonneg h.nonneg (by positivity))
    _ = _ := by rw [pow_add]; ring

/-- Dividing by something rounded down counts as one rounding more. -/
theorem Loose.div {n : ℕ} {x y z : ℚ} (h : Loose n x y) (hz : 0 < z) : Loose (n+1) (x / z) (y / dn30 z) := by
  have d0 := dn30_pos hz; have d1 := dn30_ge hz.le
  refine ⟨div_nonneg h.1 d0.le, ?_⟩
  rw [div_le_iff₀ d0]
  have hx := h.nonneg
  have key : z ≤ (1 + 1/2^28) * dn30 z := by nlinarith
  calc y ≤ x * (1 + 1/2^28)^n := h.2
    _ = x / z * (1 + 1/2^28)^n * z := by field_simp
    _ ≤ x / z * (1 + 1/2^28)^n * ((1 + 1/2^28) * dn30 z) := mul_le_mul_of_nonneg_left key (by positivity)
    _ = _ := by rw [pow_succ]; ring

/-- At most ten such roundings stay below 1 + 2^−20. -/
theorem Loose.close {n : ℕ} {x y : ℚ} (h : Loose n x y) (hn : n ≤ 10) : y ≤ x * (1 + 1/2^20) :=
  le_trans (h.mono hn).2 (mul_le_mul_of_nonneg_left (by norm_num) h.nonneg)

theorem Loose.around {n : ℕ} {p : ℕ} {q x r : ℚ} (h : Loose n x r) : Loose (n+1) (x + lost p q) (around p q r).rad :=
  (h.add ((Loose.refl (lost_nonneg p q)).mono (Nat.zero_le n))).up

/-- **The radius of a sum or a difference** is at most 1 + 2^−20 times r + s and what the rounding of the middle lost. -/
theorem sum_width (p : ℕ) {x y : Disc} (hx : 0 ≤ x.rad) (hy : 0 ≤ y.rad) :
    (addDisc p x y).rad ≤ (x.rad + y.rad + lost p (x.mid + y.mid)) * (1 + 1/2^20) ∧
    (subDisc p x y).rad ≤ (x.rad + y.rad + lost p (x.mid - y.mid)) * (1 + 1/2^20) :=
  ⟨(((Loose.refl hx).add (Loose.refl hy)).up.around).close (by norm_num), (((Loose.refl hx).add (Loose.refl hy)).up.around).close (by norm_num)⟩

/-- **The radius of a product:** the same for |a|·s + (|b| + s)·r. -/
theorem mul_width (p : ℕ) {x y : Disc} (hx : 0 ≤ x.rad) (hy : 0 ≤ y.rad) :
    (mulDisc p x y).rad ≤ (|x.mid| * y.rad + (|y.mid| + y.rad) * x.rad + lost p (x.mid * y.mid)) * (1 + 1/2^20) := by
  have a := (Loose.refl (abs_nonneg x.mid)).up; have b := (Loose.refl (abs_nonneg y.mid)).up
  have f := (a.mul (Loose.refl hy)).up
  have g := ((b.add ((Loose.refl hy).mono (Nat.zero_le 1))).up.mul (Loose.refl hx)).up
  exact ((((f.mono (by norm_num)).add g).up.around).close (by norm_num))

/-- **The radius of a quotient:** the same for (r + |a / b|·s) / (|b| − s). -/
theorem div_width (p : ℕ) {x y : Disc} (hx : 0 ≤ x.rad) (hy : 0 ≤ y.rad) (h0 : y.rad < |y.mid|) :
    (divDisc p x y).rad ≤ ((x.rad + |x.mid| / |y.mid| * y.rad) / (|y.mid| - y.rad) + lost p (x.mid / y.mid)) * (1 + 1/2^20) := by
  have q := ((Loose.refl (abs_nonneg x.mid)).up.div (lt_of_le_of_lt hy h0)).up
  have t := (q.mul (Loose.refl hy)).up
  have s := (((Loose.refl hx).mono (Nat.zero_le _)).add t).up
  exact ((s.div (by linarith)).up.around).close (by norm_num)

/-- **One rounding to p bits** is at most half a unit of its last place, so at most 2^−p of the number. -/
theorem near_accurate (p : ℕ) (q : ℚ) : |q - rnd .near p q| ≤ |q| * (1/2)^p := by
  by_cases h : q = 0
  · subst h
    rcases rnd_spec .near p 0 with ⟨_, h'⟩ | ⟨h', _⟩
    · rw [h']; simp
    · exact absurd rfl h'
  · refine le_trans ((rnd_spec .near p q).near_error h) ?_
    have h1 := (top_spec h).1
    have e : (2:ℚ)^(top q - p - 1) = 2^(top q - 1) * (1/2)^p := by
      rw [show top q - (p:ℤ) - 1 = (top q - 1) + (-(p:ℤ)) by ring, zpow_add₀ (by norm_num), zpow_neg, zpow_natCast, one_div, inv_pow]
    rw [e]; exact mul_le_mul_of_nonneg_right h1 (by positivity)

end Exact
