-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The binary logarithm by repeated squaring (`docs/architecture/numerics/n2-spec.md` §4). No Rust here. After i steps the digits
D and the rest y, from 1 to 2, give T = D + log₂ y, which is 2^i · log₂ x up to the errors of the roundings: each one moves a
logarithm by at most `slack`, and always to the same side. -/
import Mathlib.Analysis.SpecialFunctions.Log.Base
import Mathlib.Analysis.Complex.ExponentialBounds
import Mathlib.Tactic
import Proofs.BallReference
open Bigint Rounding

namespace Exact

/-- What one rounding to p bits may move a binary logarithm. -/
noncomputable def slack (p : ℕ) : ℝ := 2 * 2^(1 - (p : ℤ))

theorem slack_pos (p : ℕ) : 0 < slack p := by unfold slack; positivity

/-- Rounding down moves it down by less than `slack`, rounding up moves it up. -/
noncomputable def lowest (w : Way) (p : ℕ) : ℝ := if w = .up then 0 else -slack p
noncomputable def highest (w : Way) (p : ℕ) : ℝ := if w = .up then slack p else 0

theorem log_two : 0 < Real.log 2 ∧ 69 / 100 < Real.log 2 := by
  have := Real.log_two_gt_d9
  constructor <;> linarith

theorem log_up {x : ℝ} (h0 : 0 ≤ x) : Real.logb 2 (1 + x) ≤ 2 * x := by
  obtain ⟨l0, l1⟩ := log_two
  rw [Real.logb, div_le_iff₀ l0]
  have := Real.log_le_sub_one_of_pos (show 0 < 1 + x by linarith)
  nlinarith

theorem log_down {x : ℝ} (h0 : 0 ≤ x) (h1 : x ≤ 1 / 8) : -(2 * x) ≤ Real.logb 2 (1 - x) := by
  obtain ⟨l0, l1⟩ := log_two
  rw [Real.logb, le_div_iff₀ l0]
  have hp : 0 < 1 - x := by linarith
  have h := Real.one_sub_inv_le_log_of_pos hp
  have h2 : (1 - x)⁻¹ ≤ 1 + 8 / 7 * x := by
    rw [inv_le_iff_one_le_mul₀ hp]; nlinarith
  nlinarith

/-- **One rounding, seen by the logarithm.** -/
theorem round_log {w : Way} (hw : w ≠ .near) {p : ℕ} (hp : 4 ≤ p) {q r : ℚ} (h : IsRnd w p q r) (q0 : q ≠ 0) :
    lowest w p ≤ Real.logb 2 |(r : ℝ)| - Real.logb 2 |(q : ℝ)| ∧ Real.logb 2 |(r : ℝ)| - Real.logb 2 |(q : ℝ)| ≤ highest w p := by
  have r0 : r ≠ 0 := h.ne_zero (by omega) q0
  have hq : (0:ℝ) < |(q : ℝ)| := abs_pos.mpr (by exact_mod_cast q0)
  have hr : (0:ℝ) < |(r : ℝ)| := abs_pos.mpr (by exact_mod_cast r0)
  set x : ℝ := 2^(1 - (p : ℤ)) with hx
  have x0 : 0 < x := by positivity
  have x1 : x ≤ 1 / 8 := by
    calc x ≤ 2^(-3 : ℤ) := zpow_le_zpow_right₀ (by norm_num) (by omega)
      _ = 1 / 8 := by norm_num
  -- The unit of the last place is at most x times the number.
  have hu : (2:ℚ)^(top q - p) ≤ 2^(1 - (p : ℤ)) * |q| := by
    have h1 := (top_spec q0).1
    calc (2:ℚ)^(top q - p) = 2^(1 - (p : ℤ)) * 2^(top q - 1) := by rw [← zpow_add₀ (by norm_num)]; congr 1; ring
      _ ≤ _ := mul_le_mul_of_nonneg_left h1 (two_pos _).le
  rw [← Real.logb_div hr.ne' hq.ne']
  set c := |(r : ℝ)| / |(q : ℝ)| with hc
  have c0 : 0 < c := div_pos hr hq
  cases w with
  | near => exact absurd rfl hw
  | up =>
    obtain ⟨h1, h2, _⟩ := h.up_ge
    have h2 := h2 q0
    have c1 : 1 ≤ c := by rw [hc, le_div_iff₀ hq, one_mul]; exact_mod_cast h1
    have c2 : c ≤ 1 + x := by
      rw [hc, div_le_iff₀ hq]
      have : |r| ≤ (1 + 2^(1 - (p : ℤ))) * |q| := by linarith
      have : ((|r| : ℚ) : ℝ) ≤ (((1 + 2^(1 - (p : ℤ))) * |q| : ℚ) : ℝ) := by exact_mod_cast this
      push_cast at this; exact this
    simp only [lowest, highest, ↓reduceIte]
    exact ⟨Real.logb_nonneg (by norm_num) c1, (Real.logb_le_logb_of_le (by norm_num) c0 c2).trans (log_up x0.le)⟩
  | down =>
    obtain ⟨h1, h2, _⟩ := h.down_le
    have h2 := h2 q0
    have c1 : c ≤ 1 := by rw [hc, div_le_iff₀ hq, one_mul]; exact_mod_cast h1
    have c2 : 1 - x ≤ c := by
      rw [hc, le_div_iff₀ hq]
      have : (1 - 2^(1 - (p : ℤ))) * |q| ≤ |r| := by linarith
      have : (((1 - 2^(1 - (p : ℤ))) * |q| : ℚ) : ℝ) ≤ ((|r| : ℚ) : ℝ) := by exact_mod_cast this
      push_cast at this; exact this
    simp only [lowest, highest, reduceCtorEq, ↓reduceIte]
    exact ⟨(log_down x0.le x1).trans (Real.logb_le_logb_of_le (by norm_num) (by linarith) c2), Real.logb_nonpos (by norm_num) c0.le c1⟩

/-- A number from 1 to 4 stays there when it is rounded. -/
theorem round_keeps {w : Way} {p : ℕ} (hp : 1 ≤ p) {q r : ℚ} (h : IsRnd w p q r) (h1 : 1 ≤ q) (h4 : q ≤ 4) : 1 ≤ r ∧ r ≤ 4 := by
  have q0 : q ≠ 0 := by linarith
  obtain ⟨t1, t2⟩ := top_spec q0
  rw [abs_of_pos (by linarith)] at t1 t2
  have hr0 : 0 ≤ r := by
    have := h.same_sign; by_contra hc; nlinarith [mul_neg_of_pos_of_neg (show 0 < q by linarith) (not_le.mp hc)]
  obtain ⟨n, hn, n1, n2⟩ := h.units hp q0
  have hg := two_pos (top q - p)
  have hn0 : 0 ≤ n := by
    by_contra hc
    have : (n : ℚ) < 0 := by exact_mod_cast not_le.mp hc
    nlinarith
  rw [abs_of_nonneg hn0] at n1 n2
  have top1 : 1 ≤ top q := by
    by_contra hc
    have : (2:ℚ)^(top q) ≤ 2^(0:ℤ) := zpow_le_zpow_right₀ (by norm_num) (by omega)
    rw [zpow_zero] at this; linarith
  have low : (2:ℚ)^(top q - 1) ≤ r := by
    have : ((2:ℚ)^(p - 1)) ≤ n := by exact_mod_cast n1
    rw [hn]
    calc (2:ℚ)^(top q - 1) = 2^(p - 1) * 2^(top q - p) := by rw [← zpow_natCast, ← zpow_add₀ (by norm_num)]; congr 1; omega
      _ ≤ _ := mul_le_mul_of_nonneg_right this hg.le
  have high : r ≤ 2^(top q) := by
    have : (n : ℚ) ≤ 2^p := by exact_mod_cast n2
    rw [hn]
    calc (n : ℚ) * 2^(top q - p) ≤ 2^p * 2^(top q - p) := mul_le_mul_of_nonneg_right this hg.le
      _ = 2^(top q) := by rw [← zpow_natCast, ← zpow_add₀ (by norm_num)]; congr 1; ring
  refine ⟨le_trans (one_le_zpow₀ (by norm_num) (by omega)) low, ?_⟩
  rcases h4.eq_or_lt with h4 | h4
  · -- 4 itself is exact.
    have ht : top q = 3 := by
      have a1 : (2:ℚ)^(top q - 1) < 2^(3:ℤ) := lt_of_le_of_lt t1 (by rw [h4]; norm_num)
      have a2 : (2:ℚ)^(2:ℤ) < 2^(top q) := lt_of_le_of_lt (by rw [h4]; norm_num) t2
      have a1 := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp a1
      have a2 := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp a2
      omega
    have : IsRnd w p q q := IsRnd.exact w (n := 2^(p - 1)) (by
      rw [ht, h4]; push_cast
      rw [← zpow_natCast, ← zpow_add₀ (by norm_num), show (((p - 1 : ℕ) : ℤ) + (3 - p)) = 2 by omega]; norm_num)
    rw [h.unique this, h4]
  · have : top q ≤ 2 := by
      have a1 : (2:ℚ)^(top q - 1) < 2^(2:ℤ) := lt_of_le_of_lt t1 (by rw [show (2:ℚ)^(2:ℤ) = 4 by norm_num]; exact h4)
      have := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp a1
      omega
    calc r ≤ 2^(top q) := high
      _ ≤ 2^(2:ℤ) := zpow_le_zpow_right₀ (by norm_num) this
      _ = 4 := by norm_num

/-! ### The steps -/

/-- After i steps: T is 2^i · L up to the errors of i + 1 roundings. -/
def Tracks (w : Way) (p i : ℕ) (L T : ℝ) : Prop :=
  2^i * L + (2^(i + 1) - 1) * lowest w p ≤ T ∧ T ≤ 2^i * L + (2^(i + 1) - 1) * highest w p

theorem Tracks.start {w : Way} {p : ℕ} {L T : ℝ} (h : lowest w p ≤ T - L ∧ T - L ≤ highest w p) : Tracks w p 0 L T := by
  unfold Tracks; norm_num; constructor <;> linarith [h.1, h.2]

theorem Tracks.next {w : Way} {p i : ℕ} {L T U : ℝ} (h : Tracks w p i L T) (hu : lowest w p ≤ U - 2 * T ∧ U - 2 * T ≤ highest w p) : Tracks w p (i + 1) L U := by
  obtain ⟨h1, h2⟩ := h; obtain ⟨u1, u2⟩ := hu
  unfold Tracks
  constructor
  · calc _ = 2 * (2^i * L + (2^(i + 1) - 1) * lowest w p) + lowest w p := by ring
      _ ≤ _ := by linarith
  · calc U ≤ 2 * (2^i * L + (2^(i + 1) - 1) * highest w p) + highest w p := by linarith
      _ = _ := by ring

/-- **The end:** after q + 1 steps with q + 6 bits, D / 2^(q+1) is at most 2^−q below, or (D + 1) / 2^(q+1) at most 2^−q above. -/
theorem log_end {q : ℕ} {L T D : ℝ} (h1 : D ≤ T) (h2 : T ≤ D + 1) :
    (Tracks .down (q + 6) (q + 1) L T → D / 2^(q + 1) ≤ L ∧ L - D / 2^(q + 1) ≤ 1 / 2^q) ∧
    (Tracks .up (q + 6) (q + 1) L T → L ≤ (D + 1) / 2^(q + 1) ∧ (D + 1) / 2^(q + 1) - L ≤ 1 / 2^q) := by
  have hN : (0:ℝ) < 2^(q + 1) := by positivity
  have hs : (2^(q + 1 + 1) - 1) * slack (q + 6) ≤ 1 := by
    have e : slack (q + 6) = 1 / 2^(q + 4) := by
      unfold slack
      rw [show (1 - ((q + 6 : ℕ) : ℤ)) = -((q + 5 : ℕ) : ℤ) by push_cast; ring, zpow_neg, zpow_natCast]
      rw [show (2:ℝ)^(q + 5) = 2 * 2^(q + 4) by ring]; field_simp
    rw [e, mul_one_div, div_le_one (by positivity)]
    have : (2:ℝ)^(q + 4) = 4 * 2^(q + 1 + 1) := by ring
    have hp : (0:ℝ) < 2^(q + 1 + 1) := by positivity
    linarith
  have hhalf : (1:ℝ) / 2^q = 2 / 2^(q + 1) := by rw [pow_succ]; field_simp
  constructor
  · rintro ⟨t1, t2⟩
    simp only [lowest, highest, reduceCtorEq, ↓reduceIte, mul_zero, add_zero, mul_neg] at t1 t2
    constructor
    · rw [div_le_iff₀ hN]; linarith
    · rw [hhalf, sub_le_iff_le_add, ← add_div, le_div_iff₀ hN]; linarith
  · rintro ⟨t1, t2⟩
    simp only [lowest, highest, ↓reduceIte, mul_zero, add_zero] at t1 t2
    constructor
    · rw [le_div_iff₀ hN]; linarith
    · rw [hhalf, sub_le_iff_le_add, div_le_iff₀ hN, add_mul, div_mul_cancel₀ _ hN.ne']; linarith

/-! ### The fee (§7) and the answers -/

/-- The sum of |a| and r at q + 6 bits, and q + 1 squarings of q + 6 bits. -/
def logFee (a r : Num) (q : ℕ) : Fee :=
  if q = 0 ∨ 1024 < q then .refuse .range
  else match roundedSumFee a r.short (q + 6) with
    | .refuse s => .refuse s
    | .pay c =>
      let w := W (q + 6)
      let v := W (q + 65)
      .pay ⟨c.work + 16 + (q + 1) * (16 + P w w + 3 * w + v), c.words + 0 + (q + 1) * (4 * w + 2 * v)⟩

/-- A multiple of 2^−(q + 1) that is not above log₂ of the least size in the ball, and at most 2^−q below it. -/
def LogLow (x : Disc) (q : ℕ) (d : ℚ) : Prop :=
  (∃ k : ℤ, d = k / 2^(q + 1)) ∧ (d : ℝ) ≤ Real.logb 2 (|(x.mid : ℝ)| - x.rad) ∧ Real.logb 2 (|(x.mid : ℝ)| - x.rad) - d ≤ 1 / 2^q

/-- The same above log₂ of the greatest size. -/
def LogHigh (x : Disc) (q : ℕ) (d : ℚ) : Prop :=
  (∃ k : ℤ, d = k / 2^(q + 1)) ∧ Real.logb 2 (|(x.mid : ℝ)| + x.rad) ≤ d ∧ d - Real.logb 2 (|(x.mid : ℝ)| + x.rad) ≤ 1 / 2^q

/-- **The lower bound is not above log₂|u| for any u in the ball.** -/
theorem LogLow.below {x : Disc} {q : ℕ} {d : ℚ} (h : LogLow x q d) (h0 : x.rad < |x.mid|) {u : ℝ} (hu : x.Has u) : (d : ℝ) ≤ Real.logb 2 |u| := by
  have h0 : (0:ℝ) < |(x.mid : ℝ)| - x.rad := by have : (x.rad : ℝ) < |(x.mid : ℝ)| := by exact_mod_cast h0
                                                linarith
  refine h.2.1.trans (Real.logb_le_logb_of_le (by norm_num) h0 ?_)
  unfold Disc.Has at hu
  have := abs_sub_abs_le_abs_sub (x.mid : ℝ) u
  rw [abs_sub_comm] at this; linarith

/-- **The upper bound is not below log₂|u| for any u in the ball that is not 0.** -/
theorem LogHigh.above {x : Disc} {q : ℕ} {d : ℚ} (h : LogHigh x q d) {u : ℝ} (u0 : u ≠ 0) (hu : x.Has u) : Real.logb 2 |u| ≤ d := by
  refine le_trans (Real.logb_le_logb_of_le (by norm_num) (abs_pos.mpr u0) ?_) h.2.1
  unfold Disc.Has at hu
  have := abs_sub_abs_le_abs_sub u (x.mid : ℝ)
  linarith

end Exact
