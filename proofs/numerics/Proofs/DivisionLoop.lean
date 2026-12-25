-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- One digit of the long division (step B2), for any digit size B: the estimate from three digits by two is right or one
too high, and exactly right when the two highest digits are equal. So one add-back is enough. -/
import Mathlib.Tactic

namespace DivDigit

/-- The digits of the divisor D, whose two highest make up d, and of the window A of the dividend, whose two highest make up
U and whose third is a. The rest lies below M. The window is below B·D, as the loop keeps it. -/
structure Window (B M d Dl U a Al : ℕ) : Prop where
  base : 0 < B
  weight : 0 < M
  high : B ≤ d
  low : Dl < M
  third : a < B
  rest : Al < M
  below : (U * B + a) * M + Al < B * (d * M + Dl)

variable {B M d Dl U a Al : ℕ}

/-- The two highest digits of the window are not above those of the divisor. -/
theorem Window.top_le (h : Window B M d Dl U a Al) : U ≤ d := by
  by_contra hc
  have h1 : (d + 1) * (B * M) ≤ U * (B * M) := Nat.mul_le_mul_right _ (by omega)
  have h2 : B * Dl ≤ B * M := Nat.mul_le_mul_left _ h.low.le
  have h3 := h.below
  have e1 : (U * B + a) * M = U * (B * M) + a * M := by ring
  have e2 : B * (d * M + Dl) = d * (B * M) + B * Dl := by ring
  have e3 : (d + 1) * (B * M) = d * (B * M) + B * M := by ring
  omega

/-- **Equal highest digits:** the digit B − 1 is exactly right. -/
theorem Window.equal_top (h : Window B M d Dl U a Al) (hU : U = d) :
    (B - 1) * (d * M + Dl) ≤ (U * B + a) * M + Al ∧ (U * B + a) * M + Al < (B - 1) * (d * M + Dl) + (d * M + Dl) := by
  obtain ⟨b, hb⟩ : ∃ b, B = b + 1 := ⟨B - 1, by have := h.base; omega⟩
  have e0 : B - 1 = b := by omega
  have h3 := h.below
  rw [e0]
  constructor
  · have h1 : b * Dl ≤ b * M := Nat.mul_le_mul_left _ h.low.le
    have h2 : b * M ≤ d * M := Nat.mul_le_mul_right _ (by have := h.high; omega)
    have e1 : (U * B + a) * M = b * (d * M) + d * M + a * M := by rw [hU, hb]; ring
    have e2 : b * (d * M + Dl) = b * (d * M) + b * Dl := by ring
    omega
  · have e1 : B * (d * M + Dl) = b * (d * M + Dl) + (d * M + Dl) := by rw [hb]; ring
    omega

/-- **The estimate** from three digits by two, q with remainder r, is right or one too high, and it is a digit. -/
theorem Window.estimate (h : Window B M d Dl U a Al) {q r : ℕ} (hU : U < d) (hq : q * d + r = U * B + a) (hr : r < d) :
    q < B ∧ q * (d * M + Dl) ≤ (U * B + a) * M + Al + (d * M + Dl) ∧ (U * B + a) * M + Al < q * (d * M + Dl) + (d * M + Dl) := by
  have qB : q < B := by
    by_contra hc
    have h1 : B * d ≤ q * d := Nat.mul_le_mul_right _ (not_lt.mp hc)
    have h2 : (U + 1) * B ≤ d * B := Nat.mul_le_mul_right _ hU
    have e1 : (U + 1) * B = U * B + B := by ring
    have e2 : B * d = d * B := Nat.mul_comm _ _
    have := h.third; omega
  have e1 : (U * B + a) * M = q * (d * M) + r * M := by rw [← hq]; ring
  have e2 : q * (d * M + Dl) = q * (d * M) + q * Dl := by ring
  refine ⟨qB, ?_, ?_⟩
  · have h1 : q * Dl ≤ d * M := Nat.mul_le_mul (by have := h.high; omega) h.low.le
    omega
  · have h1 : (r + 1) * M ≤ d * M := Nat.mul_le_mul_right _ hr
    have e3 : (r + 1) * M = r * M + M := by ring
    have := h.rest; omega

/-- **One add-back is enough.** w and the borrow b come from subtracting q·D from the window A, on digits that hold numbers
below N. Without a borrow, q is the digit and w the remainder. With one, q − 1 is the digit, and adding D once gives the
remainder and carries out of the top exactly once. -/
theorem one_add_back {N A D q w b : ℕ} (hw : w + D * q = A + N * b) (hwN : w < N) (hb : b ≤ 1) (hA : A < N) (hDN : D ≤ N)
    (h1 : q * D ≤ A + D) (h2 : A < q * D + D) :
    (b = 0 → q * D + w = A ∧ w < D) ∧
    (b ≠ 0 → 1 ≤ q ∧ (w + D) / N = 1 ∧ (q - 1) * D + (w + D) % N = A ∧ (w + D) % N < D) := by
  have e : D * q = q * D := Nat.mul_comm _ _
  refine ⟨fun h => ?_, fun h => ?_⟩
  · rw [h] at hw; omega
  · have b1 : b = 1 := by omega
    rw [b1, Nat.mul_one] at hw
    have q1 : 1 ≤ q := by
      by_contra hc
      have : D * q = 0 := by rw [show q = 0 by omega, Nat.mul_zero]
      omega
    obtain ⟨p, rfl⟩ : ∃ p, q = p + 1 := ⟨q - 1, by omega⟩
    have e2 : (p + 1) * D = p * D + D := by ring
    have hm : (w + D) % N = w + D - N := by
      rw [show w + D = w + D - N + N by omega, Nat.add_mod_right, Nat.mod_eq_of_lt (by omega)]; omega
    have hd : (w + D) / N = 1 := by
      rw [Nat.div_eq_iff (by omega)]; omega
    rw [Nat.add_sub_cancel, hm, hd]
    exact ⟨by omega, rfl, by omega, by omega⟩

/-- The next window is again below B·D. -/
theorem next_window {B D R x : ℕ} (hR : R < D) (hx : x < B) : R * B + x < B * D := by
  have h1 : (R + 1) * B ≤ D * B := Nat.mul_le_mul_right _ hR
  have e1 : (R + 1) * B = R * B + B := by ring
  have e2 : D * B = B * D := Nat.mul_comm _ _
  omega

/-- What stands behind the first k elements. -/
theorem drop_front {T : Type} {a b : List T} {k : ℕ} (h : a.length = k) : (a ++ b).drop k = b := by subst h; exact List.drop_left

end DivDigit
