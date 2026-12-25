-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Balls as mathematics (`docs/architecture/numerics/n2-spec.md` §4): the reference for each operation, and what it promises.
No Rust here. **The exact value is always inside:** for all real numbers u in the first ball and v in the second, u + v lies in
the ball of the sum, and the same for the other operations. The program is compared with these references in `Ball.lean`. -/
import Mathlib.Tactic
import Mathlib.Basic.Real.Basic
import Proofs.Reference
import Proofs.RoundingFacts
open Bigint Rounding

namespace Exact

/-- A ball: every real number at most `rad` away from `mid`. -/
structure Disc where
  mid : ℚ
  rad : ℚ

/-- The number u lies in the ball. -/
def Disc.Has (x : Disc) (u : ℝ) : Prop := |u - x.mid| ≤ x.rad

/-! ### The references -/

/-- 30 bits, rounded up and down. -/
noncomputable def up30 (q : ℚ) : ℚ := rnd .up 30 q
noncomputable def dn30 (q : ℚ) : ℚ := rnd .down 30 q

/-- What a rounding to p bits may have lost: nothing, or half a unit of the last kept place. -/
noncomputable def lost (p : ℕ) (q : ℚ) : ℚ := if rnd .near p q = q then 0 else 2^(top q - p - 1)

/-- The ball around q, rounded to p bits, when the operands already allow the radius r. -/
noncomputable def around (p : ℕ) (q r : ℚ) : Disc := ⟨rnd .near p q, up30 (r + lost p q)⟩

noncomputable def addDisc (p : ℕ) (x y : Disc) : Disc := around p (x.mid + y.mid) (up30 (x.rad + y.rad))
noncomputable def subDisc (p : ℕ) (x y : Disc) : Disc := around p (x.mid - y.mid) (up30 (x.rad + y.rad))

/-- |a|·s + (|b| + s)·r, every step rounded up. -/
noncomputable def mulRad (x y : Disc) : ℚ :=
  up30 (up30 (up30 |x.mid| * y.rad) + up30 (up30 (up30 |y.mid| + y.rad) * x.rad))
noncomputable def mulDisc (p : ℕ) (x y : Disc) : Disc := around p (x.mid * y.mid) (mulRad x y)

/-- (r + |a / b|·s) / (|b| − s), every step rounded up. -/
noncomputable def divRad (x y : Disc) : ℚ :=
  up30 (up30 (x.rad + up30 (up30 (up30 |x.mid| / dn30 |y.mid|) * y.rad)) / dn30 (|y.mid| - y.rad))
noncomputable def divDisc (p : ℕ) (x y : Disc) : Disc := around p (x.mid / y.mid) (divRad x y)

/-- The ball that reaches from one number to another. -/
noncomputable def endsDisc (p : ℕ) (low high : ℚ) : Disc := around p ((low + high) / 2) (up30 ((high - low) / 2))

/-! ### Rounding a size to 30 bits -/

theorem up30_ge {q : ℚ} (h : 0 ≤ q) : q ≤ up30 q := by
  obtain ⟨h1, _, h3⟩ := (rnd_spec .up 30 q).up_ge
  rw [abs_of_nonneg h] at h1
  rcases h.eq_or_lt with h0 | h0
  · subst h0
    rcases rnd_spec .up 30 0 with ⟨_, h⟩ | ⟨h, _⟩
    · exact h.ge
    · exact absurd rfl h
  · have : 0 ≤ rnd .up 30 q := by by_contra hc; nlinarith [mul_neg_of_pos_of_neg h0 (not_le.mp hc)]
    rwa [abs_of_nonneg this] at h1

theorem up30_nonneg {q : ℚ} (h : 0 ≤ q) : 0 ≤ up30 q := le_trans h (up30_ge h)

theorem dn30_le {q : ℚ} (h : 0 ≤ q) : 0 ≤ dn30 q ∧ dn30 q ≤ q := by
  obtain ⟨h1, _, h3⟩ := (rnd_spec .down 30 q).down_le
  rw [abs_of_nonneg h] at h1
  rcases h.eq_or_lt with h0 | h0
  · subst h0
    rcases rnd_spec .down 30 0 with ⟨_, h⟩ | ⟨h, _⟩
    · exact ⟨h.ge, h.le⟩
    · exact absurd rfl h
  · have : 0 ≤ rnd .down 30 q := by by_contra hc; nlinarith [mul_neg_of_pos_of_neg h0 (not_le.mp hc)]
    rw [abs_of_nonneg this] at h1
    exact ⟨this, h1⟩

theorem dn30_pos {q : ℚ} (h : 0 < q) : 0 < dn30 q :=
  lt_of_le_of_ne (dn30_le h.le).1 (fun h0 => (rnd_spec .down 30 q).ne_zero (by norm_num) h.ne' h0.symm)

theorem lost_ge (p : ℕ) (q : ℚ) : |q - rnd .near p q| ≤ lost p q := by
  unfold lost
  split
  · next h => rw [h, sub_self, abs_zero]
  · next h =>
    have h0 : q ≠ 0 := by
      rintro rfl
      rcases rnd_spec .near p 0 with ⟨_, h'⟩ | ⟨h', _⟩
      · exact h h'
      · exact h' rfl
    exact (rnd_spec .near p q).near_error h0

theorem lost_nonneg (p : ℕ) (q : ℚ) : 0 ≤ lost p q := le_trans (abs_nonneg _) (lost_ge p q)

/-! ### The exact value is always inside -/

/-- A number at most r away from q lies in the ball around q. -/
theorem around_has {p : ℕ} {q r : ℚ} {u : ℝ} (hr : 0 ≤ r) (h : |u - q| ≤ r) : (around p q r).Has u := by
  have h1 : ((|q - rnd .near p q| : ℚ) : ℝ) ≤ lost p q := by exact_mod_cast lost_ge p q
  have h2 : ((r + lost p q : ℚ) : ℝ) ≤ up30 (r + lost p q) := by exact_mod_cast up30_ge (add_nonneg hr (lost_nonneg p q))
  show |u - ((rnd .near p q : ℚ) : ℝ)| ≤ ((up30 (r + lost p q) : ℚ) : ℝ)
  push_cast at h1 h2
  calc |u - ((rnd .near p q : ℚ) : ℝ)| = |(u - q) + ((q:ℝ) - (rnd .near p q : ℚ))| := by congr 1; ring
    _ ≤ |u - q| + |(q:ℝ) - (rnd .near p q : ℚ)| := abs_add_le _ _
    _ ≤ _ := by linarith

theorem Disc.Has.rad_nonneg {x : Disc} {u : ℝ} (h : x.Has u) : 0 ≤ x.rad := by
  have : (0:ℝ) ≤ x.rad := le_trans (abs_nonneg _) h
  exact_mod_cast this

/-- **u + v lies in the ball of the sum.** -/
theorem add_inside (p : ℕ) {x y : Disc} {u v : ℝ} (hu : x.Has u) (hv : y.Has v) : (addDisc p x y).Has (u + v) := by
  have h1 := hu.rad_nonneg; have h2 := hv.rad_nonneg
  have h3 : ((x.rad + y.rad : ℚ) : ℝ) ≤ up30 (x.rad + y.rad) := by exact_mod_cast up30_ge (add_nonneg h1 h2)
  unfold Disc.Has at hu hv
  refine around_has (up30_nonneg (add_nonneg h1 h2)) ?_
  push_cast at h3 ⊢
  calc |u + v - ((x.mid:ℝ) + y.mid)| = |(u - x.mid) + (v - y.mid)| := by congr 1; ring
    _ ≤ |u - x.mid| + |v - y.mid| := abs_add_le _ _
    _ ≤ _ := by linarith

/-- **u − v lies in the ball of the difference.** -/
theorem sub_inside (p : ℕ) {x y : Disc} {u v : ℝ} (hu : x.Has u) (hv : y.Has v) : (subDisc p x y).Has (u - v) := by
  have h1 := hu.rad_nonneg; have h2 := hv.rad_nonneg
  have h3 : ((x.rad + y.rad : ℚ) : ℝ) ≤ up30 (x.rad + y.rad) := by exact_mod_cast up30_ge (add_nonneg h1 h2)
  unfold Disc.Has at hu hv
  refine around_has (up30_nonneg (add_nonneg h1 h2)) ?_
  push_cast at h3 ⊢
  calc |u - v - ((x.mid:ℝ) - y.mid)| = |(u - x.mid) - (v - y.mid)| := by congr 1; ring
    _ ≤ |u - x.mid| + |v - y.mid| := abs_sub _ _
    _ ≤ _ := by linarith

/-- The radius of a product covers |a|·s + (|b| + s)·r. -/
theorem mulRad_ge {x y : Disc} (hx : 0 ≤ x.rad) (hy : 0 ≤ y.rad) :
    |x.mid| * y.rad + (|y.mid| + y.rad) * x.rad ≤ mulRad x y := by
  have a1 := up30_ge (abs_nonneg x.mid); have b1 := up30_ge (abs_nonneg y.mid)
  have a0 := up30_nonneg (abs_nonneg x.mid); have b0 := up30_nonneg (abs_nonneg y.mid)
  have s1 := up30_ge (add_nonneg b0 hy)
  have s0 := up30_nonneg (add_nonneg b0 hy)
  have f1 := up30_ge (mul_nonneg a0 hy); have g1 := up30_ge (mul_nonneg s0 hx)
  have f0 := up30_nonneg (mul_nonneg a0 hy); have g0 := up30_nonneg (mul_nonneg s0 hx)
  refine le_trans ?_ (up30_ge (add_nonneg f0 g0))
  have m1 : |x.mid| * y.rad ≤ up30 |x.mid| * y.rad := mul_le_mul_of_nonneg_right a1 hy
  have m2 : (|y.mid| + y.rad) * x.rad ≤ up30 (up30 |y.mid| + y.rad) * x.rad := mul_le_mul_of_nonneg_right (by linarith) hx
  linarith

/-- **u · v lies in the ball of the product.** -/
theorem mul_inside (p : ℕ) {x y : Disc} {u v : ℝ} (hu : x.Has u) (hv : y.Has v) : (mulDisc p x y).Has (u * v) := by
  have h1 := hu.rad_nonneg; have h2 := hv.rad_nonneg
  have hr := mulRad_ge h1 h2
  have h0 : 0 ≤ mulRad x y := le_trans (by positivity) hr
  have hr : ((|x.mid| * y.rad + (|y.mid| + y.rad) * x.rad : ℚ) : ℝ) ≤ mulRad x y := by exact_mod_cast hr
  unfold Disc.Has at hu hv
  refine around_has h0 (le_trans ?_ hr)
  push_cast
  have hv' : |v| ≤ |(y.mid:ℝ)| + y.rad := by
    calc |v| = |(y.mid:ℝ) + (v - y.mid)| := by congr 1; ring
      _ ≤ _ := le_trans (abs_add_le _ _) (by linarith)
  calc |u * v - (x.mid:ℝ) * y.mid| = |(x.mid:ℝ) * (v - y.mid) + v * (u - x.mid)| := by congr 1; ring
    _ ≤ |(x.mid:ℝ)| * |v - y.mid| + |v| * |u - x.mid| := by
        refine le_trans (abs_add_le _ _) ?_; rw [abs_mul, abs_mul]
    _ ≤ |(x.mid:ℝ)| * y.rad + (|(y.mid:ℝ)| + y.rad) * x.rad :=
        add_le_add (mul_le_mul_of_nonneg_left hv (abs_nonneg _)) (mul_le_mul hv' hu (abs_nonneg _) (le_trans (abs_nonneg _) hv'))

/-- The radius of a quotient covers (r + |a / b|·s) / (|b| − s). -/
theorem divRad_ge {x y : Disc} (hx : 0 ≤ x.rad) (hy : 0 ≤ y.rad) (h0 : y.rad < |y.mid|) :
    (x.rad + |x.mid| / |y.mid| * y.rad) / (|y.mid| - y.rad) ≤ divRad x y := by
  have hb : 0 < |y.mid| := lt_of_le_of_lt hy h0
  have hd : 0 < |y.mid| - y.rad := by linarith
  have a1 := up30_ge (abs_nonneg x.mid); have a0 := up30_nonneg (abs_nonneg x.mid)
  have b1 := (dn30_le hb.le).2; have b0 := dn30_pos hb
  have l1 := (dn30_le hd.le).2; have l0 := dn30_pos hd
  have q0 : 0 ≤ up30 |x.mid| / dn30 |y.mid| := div_nonneg a0 b0.le
  have q1 := up30_ge q0; have q2 := up30_nonneg q0
  have t1 := up30_ge (mul_nonneg q2 hy); have t0 := up30_nonneg (mul_nonneg q2 hy)
  have s1 := up30_ge (add_nonneg hx t0); have s0 := up30_nonneg (add_nonneg hx t0)
  refine le_trans ?_ (up30_ge (div_nonneg s0 l0.le))
  have e1 : |x.mid| / |y.mid| ≤ up30 |x.mid| / dn30 |y.mid| := div_le_div₀ a0 a1 b0 b1
  have e2 : |x.mid| / |y.mid| * y.rad ≤ up30 (up30 |x.mid| / dn30 |y.mid|) * y.rad := mul_le_mul_of_nonneg_right (le_trans e1 q1) hy
  exact div_le_div₀ s0 (by linarith) l0 l1

/-- **u / v lies in the ball of the quotient,** when the divisor's ball does not contain 0. -/
theorem div_inside (p : ℕ) {x y : Disc} {u v : ℝ} (hu : x.Has u) (hv : y.Has v) (h0 : y.rad < |y.mid|) :
    (divDisc p x y).Has (u / v) := by
  have h1 := hu.rad_nonneg; have h2 := hv.rad_nonneg
  have hb : 0 < |y.mid| := lt_of_le_of_lt h2 h0
  have hr := divRad_ge h1 h2 h0
  have hr0 : 0 ≤ divRad x y := le_trans (div_nonneg (by positivity) (by linarith)) hr
  have hr : (((x.rad + |x.mid| / |y.mid| * y.rad) / (|y.mid| - y.rad) : ℚ) : ℝ) ≤ divRad x y := by exact_mod_cast hr
  have h0' : (y.rad : ℝ) < |(y.mid:ℝ)| := by exact_mod_cast h0
  have hb' : (0:ℝ) < |(y.mid:ℝ)| := by exact_mod_cast hb
  have b0 : (y.mid:ℝ) ≠ 0 := abs_pos.mp hb'
  unfold Disc.Has at hu hv
  refine around_has hr0 (le_trans ?_ hr)
  push_cast
  have hv' : |(y.mid:ℝ)| - y.rad ≤ |v| := by
    have : |(y.mid:ℝ)| ≤ |v| + |v - y.mid| := by
      calc |(y.mid:ℝ)| = |v - (v - y.mid)| := by congr 1; ring
        _ ≤ _ := abs_sub _ _
    linarith
  have hd : (0:ℝ) < |(y.mid:ℝ)| - y.rad := by linarith
  have v0 : v ≠ 0 := abs_pos.mp (lt_of_lt_of_le hd hv')
  have num : |(u - x.mid) - (x.mid:ℝ) / y.mid * (v - y.mid)| ≤ x.rad + |(x.mid:ℝ)| / |(y.mid:ℝ)| * y.rad := by
    refine le_trans (abs_sub _ _) (add_le_add hu ?_)
    rw [abs_mul, abs_div]
    exact mul_le_mul_of_nonneg_left hv (by positivity)
  calc |u / v - (x.mid:ℝ) / y.mid| = |((u - x.mid) - (x.mid:ℝ) / y.mid * (v - y.mid)) / v| := by congr 1; field_simp; ring
    _ = |(u - x.mid) - (x.mid:ℝ) / y.mid * (v - y.mid)| / |v| := abs_div _ _
    _ ≤ _ := div_le_div₀ (le_trans (abs_nonneg _) num) num hd hv'

/-- **Every number from `low` to `high` lies in the ball between them.** -/
theorem ends_inside (p : ℕ) {low high : ℚ} {u : ℝ} (h1 : (low:ℝ) ≤ u) (h2 : u ≤ high) : (endsDisc p low high).Has u := by
  have h : low ≤ high := by exact_mod_cast le_trans h1 h2
  have h3 : (((high - low) / 2 : ℚ) : ℝ) ≤ up30 ((high - low) / 2) := by exact_mod_cast up30_ge (by linarith)
  refine around_has (up30_nonneg (by linarith)) (le_trans ?_ h3)
  push_cast
  rw [abs_le]; constructor <;> linarith

/-- Rounding a ball keeps every number in it. -/
theorem round_inside (p : ℕ) {x : Disc} {u : ℝ} (hu : x.Has u) : (around p x.mid x.rad).Has u := around_has hu.rad_nonneg hu

end Exact
