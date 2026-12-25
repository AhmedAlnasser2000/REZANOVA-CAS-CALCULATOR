-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `Ball`'s sum, difference, product, rounding, fractions, negative and powers of two: each charges the reference's fee first
and gives the ball of the reference. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Ball
import Proofs.Compare
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Balls

variable (H : Facts ops)

/-- `r` is a ball our crate can make, and it is the ball `d` of the reference. -/
def Is (d : Disc) (r : ball.Ball) : Prop := Fine H r ∧ disc H r = d

theorem stored_zero : Radii.Stored radius.Radius.ZERO :=
  ⟨Radii.zero_fine.1, fun h => absurd (Radii.val_zero_iff.mp Radii.zero_fine.2) h⟩

/-! ### Balls as they are -/

theorem new_spec {x : dyadic.Dyadic} (hx : Good H x) {r : radius.Radius} (hr : Radii.Stored r) :
    ball.Ball.new x r ⦃ b => Is H ⟨value H x, Radii.val r⟩ b ⦄ := by
  unfold ball.Ball.new; rw [WP.spec_ok]; exact ⟨⟨hx, hr⟩, rfl⟩

theorem exact_ball_spec {x : dyadic.Dyadic} (hx : Good H x) : ball.Ball.exact x ⦃ b => Is H ⟨value H x, 0⟩ b ⦄ := by
  unfold ball.Ball.exact; rw [WP.spec_ok]
  exact ⟨⟨hx, stored_zero⟩, by unfold disc; rw [Radii.zero_fine.2]⟩

theorem zero_ball_spec : ball.Ball.ZERO ⦃ b => Is H ⟨0, 0⟩ b ⦄ := by
  unfold ball.Ball.ZERO
  step with (zero_spec H) as ⟨d, h1, h2⟩
  refine ⟨⟨h1, stored_zero⟩, ?_⟩
  unfold disc; rw [Radii.zero_fine.2]
  congr 1
  unfold value; rw [h2]; simp [Num.value]

theorem is_exact_spec (b : ball.Ball) : ball.Ball.is_exact b ⦃ e => e = true ↔ (disc H b).rad = 0 ⦄ := by
  unfold ball.Ball.is_exact
  rw [radius_zero, WP.spec_ok, decide_eq_true_iff]
  exact Radii.val_zero_iff.symm

/-! ### What a fee says -/

theorem sum_fee {x r y s : Num} {p : ℕ} (h : ∀ t, ballSumFee x r y s p ≠ .refuse t) :
    Fits r 0 ∧ Fits s 0 ∧ ∀ t, roundedSumFee x y p ≠ .refuse t := by
  unfold ballSumFee at h
  split at h
  · exact absurd rfl (h _)
  · next h' => simp only [not_or, not_not] at h'; exact ⟨h'.1, h'.2, unfixed h⟩

theorem mul_fee {x r y s : Num} {p : ℕ} (h : ∀ t, ballMulFee x r y s p ≠ .refuse t) :
    PartFits x s ∧ PartFits y r ∧ PartFits r s ∧ ∀ t, roundedMulFee x y p ≠ .refuse t := by
  unfold ballMulFee at h
  split at h
  · exact absurd rfl (h _)
  · next h' => simp only [not_or, not_not] at h'; exact ⟨h'.1, h'.2.1, h'.2.2, unfixed h⟩

theorem fits_between {r : radius.Radius} (h : Fits (pair r) 0) : Radii.Between (-2^62 + 2^30) (2^62 - 2^30) r := by
  intro h0
  have := h (mt pair_zero.mp h0)
  unfold Inside at this
  have e : (pair r).e = r.exp.val := rfl
  rw [e] at this; omega

/-! ### The operations -/

section
variable {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M)

theorem add_cost_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Fees (ballSumFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val) (ball.Ball.add_cost a b p) := by
  apply fees_of_spec
  unfold ball.Ball.add_cost ballSumFee
  step with (radius_fits_spec ha.2 (k := 0#i64) (by decide)) as ⟨f1, h1⟩
  split
  · next h =>
    have h1 : Fits (pair a.rad) 0 := h1.mp h
    step with (radius_fits_spec hb.2 (k := 0#i64) (by decide)) as ⟨f2, h2⟩
    split
    · next h' =>
      have h2 : Fits (pair b.rad) 0 := h2.mp h'
      rw [ite_eq_right (by simp [h1, h2])]
      exact spec_of_fees (with_fixed (sum_cost_spec H ha.1 hb.1 p) (sum_small _ _ _))
    · next h' =>
      have h2 : ¬ Fits (pair b.rad) 0 := mt h2.mpr h'
      rw [ite_eq_left (Or.inr h2), WP.spec_ok]; rfl
  · next h =>
    have h1 : ¬ Fits (pair a.rad) 0 := mt h1.mpr h
    rw [ite_eq_left (Or.inl h1), WP.spec_ok]; rfl

/-- The work of a sum or a difference. -/
theorem sum_work {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) {p : U64} (minus : Bool)
    (hf : ∀ t, ballSumFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val ≠ .refuse t) :
    ∃ x s r, round.sum a.mid b.mid minus p = ok x ∧ radius.Radius.add_up a.rad b.rad = ok s ∧ ball.around x s p = ok r ∧
      Is H (around p.val (value H a.mid + sgn minus * value H b.mid) (up30 (Radii.val a.rad + Radii.val b.rad))) r := by
  obtain ⟨f1, f2, hf⟩ := sum_fee hf
  have k1 := fits_between f1; have k2 := fits_between f2
  obtain ⟨hp, ca, cb, hs⟩ := sum_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H ha.1 hb.1 ca cb hp hs minus)
  obtain ⟨s, hs, s1, s2, s3⟩ := of_spec (Radii.add_up_spec ha.2.1 hb.2.1 ha.2.near hb.2.near
    (fun a0 b0 => by have := k1 a0; have := k2 b0; rw [abs_lt]; omega))
  obtain ⟨r, hr, r1, r2⟩ := of_spec (around_spec H hp hr s1 (fun h0 => by have := s3 _ _ k1 k2 h0; omega))
  exact ⟨x, s, r, hx, hs, hr, r1, by rw [r2, rnd_eq s2]; rfl⟩

/-- **`Ball::add`** gives the ball of the sum, so u + v is in it for every u in `a` and v in `b` (`add_inside`). -/
theorem add_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Charged I m (ballSumFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val)
      (Is H (addDisc p.val (disc H a) (disc H b))) (ball.Ball.add I a b p m) := by
  refine charged I m (add_cost_spec H ha hb p) fun hf => ?_
  obtain ⟨x, s, r, h1, h2, h3, h4⟩ := sum_work H ha hb false hf
  refine ⟨r, ?_, fun m' => by simp only [h1, h2, h3, bind_ok]⟩
  unfold addDisc; simpa [sgn, disc] using h4

/-- **`Ball::sub`** gives the ball of the difference (`sub_inside`). -/
theorem sub_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Charged I m (ballSumFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val)
      (Is H (subDisc p.val (disc H a) (disc H b))) (ball.Ball.sub I a b p m) := by
  refine charged I m (add_cost_spec H ha hb p) fun hf => ?_
  obtain ⟨x, s, r, h1, h2, h3, h4⟩ := sum_work H ha hb true hf
  refine ⟨r, ?_, fun m' => by simp only [h1, h2, h3, bind_ok]⟩
  unfold subDisc; rw [sub_eq_add_neg]; simpa [sgn, disc] using h4

theorem mul_cost_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Fees (ballMulFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val) (ball.Ball.mul_cost a b p) := by
  apply fees_of_spec
  unfold ball.Ball.mul_cost ballMulFee
  step with (part_fits_spec H ha.1 hb.2) as ⟨f1, h1⟩
  split
  · next h =>
    have h1 := h1.mp h
    step with (part_fits_spec H hb.1 ha.2) as ⟨f2, h2⟩
    split
    · next h' =>
      have h2 := h2.mp h'
      step with (radii_fit_spec ha.2 hb.2) as ⟨f3, h3⟩
      split
      · next h'' =>
        have h3 := h3.mp h''
        rw [ite_eq_right (by simp [h1, h2, h3])]
        exact spec_of_fees (with_fixed (product_cost_spec H ha.1 hb.1 p) (mul_small _ _ _))
      · next h'' => rw [ite_eq_left (Or.inr (Or.inr (mt h3.mpr h''))), WP.spec_ok]; rfl
    · next h' => rw [ite_eq_left (Or.inr (Or.inl (mt h2.mpr h'))), WP.spec_ok]; rfl
  · next h => rw [ite_eq_left (Or.inl (mt h1.mpr h)), WP.spec_ok]; rfl

theorem up30_zero : up30 0 = 0 := le_antisymm (by
  rcases rnd_spec .up 30 0 with ⟨_, h⟩ | ⟨h, _⟩
  · exact h.le
  · exact absurd rfl h) (up30_nonneg (le_refl _))

/-- The top of a number our crate can make. -/
theorem value_top {x : dyadic.Dyadic} (h0 : value H x ≠ 0) :
    H.val x.mant ≠ 0 ∧ top |value H x| = x.exp.val + bits (H.val x.mant) := by
  have m0 : H.val x.mant ≠ 0 := fun h => h0 (value_zero H h)
  refine ⟨m0, ?_⟩
  unfold top; rw [abs_abs]; exact top_int m0 x.exp.val

/-- `above`, with the place of its exponent. -/
theorem above_between {x : dyadic.Dyadic} (hx : Good H x) : radius.above x ⦃ r => Radii.Fine r ∧ Radii.val r = up30 |value H x| ∧
    (r.mant.val ≠ 0 → H.val x.mant ≠ 0) ∧ Radii.Between (x.exp.val - 29) (x.exp.val + 2^28) r ⦄ := by
  apply WP.spec_mono (Radii.above_spec H hx)
  rintro r ⟨h1, h2⟩
  refine ⟨h1, rnd_eq h2, fun h0 h => ?_, Radii.between_of_top h1 h2 (fun h0 => ?_)⟩
  · rcases h2 with ⟨_, h'⟩ | ⟨h', _⟩
    · exact h0 (Radii.val_zero_iff.mp h')
    · exact h' (by rw [value_zero H h, abs_zero])
  · obtain ⟨m0, ht⟩ := value_top H (abs_ne_zero.mp h0)
    have := bits_pos m0; have := hx.bits_le
    rw [ht]; omega

/-- |a|·s, rounded up twice; 0 when s is 0. -/
theorem part_spec {x : dyadic.Dyadic} (hx : Good H x) {s : radius.Radius} (hs : Radii.Stored s) (hf : PartFits (num H x) (pair s)) :
    (do
      let b ← radius.Radius.is_zero s
      if b then ok radius.Radius.ZERO
      else do
        let r2 ← radius.above x
        radius.Radius.mul_up r2 s) ⦃ r => Radii.Fine r ∧ Radii.val r = up30 (up30 |value H x| * Radii.val s) ∧
          Radii.Between (-2^62 + 2^29) (2^62 - 2^29) r ⦄ := by
  rw [radius_zero, bind_ok]
  split
  · next h =>
    have h0 : s.mant.val = 0 := by simpa using h
    rw [WP.spec_ok, Radii.val_zero_iff.mpr h0, mul_zero, up30_zero]
    exact ⟨Radii.zero_fine.1, Radii.zero_fine.2, fun h => absurd (Radii.val_zero_iff.mp Radii.zero_fine.2) h⟩
  · next h =>
    have h0 : s.mant.val ≠ 0 := by simpa using h
    obtain ⟨r2, hr2, r1, r3, r4, r5⟩ := of_spec (above_between H hx)
    rw [hr2, bind_ok]
    have hse := hs.2 h0
    -- The exponent of the product.
    have hsum : -2^62 + 2^30 - 29 ≤ r2.exp.val + s.exp.val ∧ r2.exp.val + s.exp.val ≤ 2^62 - 2^30 + 2^28 ∨ r2.mant.val = 0 := by
      by_cases a0 : r2.mant.val = 0
      · exact Or.inr a0
      · have h1 := hf (r4 a0) (mt pair_zero.mp h0)
        have h1 : Inside (s.exp.val + x.exp.val) := h1
        unfold Inside at h1
        have := r5 a0; left; omega
    have hsum' : -2^62 - 2^32 < r2.exp.val + s.exp.val ∧ r2.exp.val + s.exp.val < 2^62 + 2^32 := by
      rcases hsum with h | h
      · omega
      · have : r2.exp.val = 0 := by rcases r1 with h' | h'; exacts [h'.2, absurd h (by omega)]
        omega
    apply WP.spec_mono (Radii.mul_up_spec r1 hs.1 hsum')
    rintro r ⟨u1, u2, u3⟩
    refine ⟨u1, by rw [rnd_eq u2, r3]; rfl, fun hr0 => ?_⟩
    have h2 := u3.resolve_left hr0
    rcases hsum with h | h
    · omega
    · exfalso
      rw [Radii.val_zero_iff.mpr h, zero_mul] at u2
      rcases u2 with ⟨_, h'⟩ | ⟨h', _⟩
      · exact hr0 (Radii.val_zero_iff.mp h')
      · exact h' rfl

/-- (|b| + s)·r, rounded up three times; 0 when r is 0. -/
theorem other_part_spec {y : dyadic.Dyadic} (hy : Good H y) {s r : radius.Radius} (hs : Radii.Stored s) (hr : Radii.Stored r)
    (h1 : PartFits (num H y) (pair r)) (h2 : PartFits (pair r) (pair s)) :
    (do
      let b ← radius.Radius.is_zero r
      if b then ok radius.Radius.ZERO
      else do
        let r2 ← radius.above y
        let r3 ← radius.Radius.add_up r2 s
        radius.Radius.mul_up r3 r) ⦃ t => Radii.Fine t ∧ Radii.val t = up30 (up30 (up30 |value H y| + Radii.val s) * Radii.val r) ∧
          Radii.Between (-2^62 + 2^29) (2^62 - 2^29) t ⦄ := by
  rw [radius_zero, bind_ok]
  split
  · next h =>
    have h0 : r.mant.val = 0 := by simpa using h
    rw [WP.spec_ok, Radii.val_zero_iff.mpr h0, mul_zero, up30_zero]
    exact ⟨Radii.zero_fine.1, Radii.zero_fine.2, fun h => absurd (Radii.val_zero_iff.mp Radii.zero_fine.2) h⟩
  · next h =>
    have h0 : r.mant.val ≠ 0 := by simpa using h
    have hre := hr.2 h0
    have hye := hy.exp_lt
    obtain ⟨a, ha, a1, a2, a3, a4⟩ := of_spec (above_between H hy)
    -- Both parts of the sum, seen from the exponent of r.
    have ka : Radii.Between (-2^62 + 2^30 - r.exp.val - 29) (2^62 - 2^30 - r.exp.val + 2^28) a := by
      intro a0
      have h3 : Inside (r.exp.val + y.exp.val) := h1 (a3 a0) (mt pair_zero.mp h0)
      unfold Inside at h3
      have := a4 a0; omega
    have ks : Radii.Between (-2^62 + 2^30 - r.exp.val - 29) (2^62 - 2^30 - r.exp.val + 2^28) s := by
      intro s0
      have h3 : Inside (s.exp.val + r.exp.val) := h2 (mt pair_zero.mp h0) (mt pair_zero.mp s0)
      unfold Inside at h3; omega
    obtain ⟨b, hb, b1, b2, b3⟩ := of_spec (Radii.add_up_spec a1 hs.1 (fun a0 => by have := a4 a0; omega) hs.near
      (fun a0 s0 => by have := ka a0; have := ks s0; rw [abs_lt]; omega))
    have kb := b3 _ _ ka ks
    rw [ha, bind_ok, hb, bind_ok]
    have hsum' : -2^62 - 2^32 < b.exp.val + r.exp.val ∧ b.exp.val + r.exp.val < 2^62 + 2^32 := by
      by_cases b0 : b.mant.val = 0
      · have : b.exp.val = 0 := by rcases b1 with h' | h'; exacts [h'.2, absurd b0 (by omega)]
        omega
      · have := kb b0; omega
    apply WP.spec_mono (Radii.mul_up_spec b1 hr.1 hsum')
    rintro t ⟨u1, u2, u3⟩
    refine ⟨u1, by rw [rnd_eq u2, rnd_eq b2, a2]; rfl, fun ht0 => ?_⟩
    have h3 := u3.resolve_left ht0
    by_cases b0 : b.mant.val = 0
    · exfalso
      rw [Radii.val_zero_iff.mpr b0, zero_mul] at u2
      rcases u2 with ⟨_, h'⟩ | ⟨h', _⟩
      · exact ht0 (Radii.val_zero_iff.mp h')
      · exact h' rfl
    · have := kb b0; omega

/-- The work of `mul`, which a long sum of one product shares. -/
theorem product_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64)
    (hf : ∀ t, ballMulFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val ≠ .refuse t) :
    ball.Ball.product a b p ⦃ r => Is H (mulDisc p.val (disc H a) (disc H b)) r ⦄ := by
  obtain ⟨f1, f2, f3, hf⟩ := mul_fee hf
  obtain ⟨hp, hs, hr⟩ := mul_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (product_ready H ha.1 hb.1 hs hr p.val)
  obtain ⟨s, hs, s1, s2, s3⟩ := of_spec (part_spec H ha.1 hb.2 f1)
  obtain ⟨t, ht, t1, t2, t3⟩ := of_spec (other_part_spec H hb.1 hb.2 ha.2 f2 f3)
  obtain ⟨u, hu, u1, u2, u3⟩ := of_spec (Radii.add_up_spec s1 t1 (fun h0 => by have := s3 h0; omega) (fun h0 => by have := t3 h0; omega)
    (fun a0 b0 => by have := s3 a0; have := t3 b0; rw [abs_lt]; omega))
  obtain ⟨r, hr, r1, r2⟩ := of_spec (around_spec H hp hr u1 (fun h0 => by have := u3 _ _ s3 t3 h0; omega))
  unfold ball.Ball.product
  rw [radius_zero, bind_ok] at hs ht
  simp only [hx, bind_ok, radius_zero]
  rw [hs, bind_ok, ht]
  simp only [bind_ok, hu, hr, WP.spec_ok]
  exact ⟨r1, by rw [r2, rnd_eq u2, s2, t2]; rfl⟩

/-- **`Ball::mul`** gives the ball of the product (`mul_inside`). -/
theorem mul_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Charged I m (ballMulFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val)
      (Is H (mulDisc p.val (disc H a) (disc H b))) (ball.Ball.mul I a b p m) := by
  refine charged I m (mul_cost_spec H ha hb p) fun hf => ?_
  obtain ⟨r, hr, h⟩ := of_spec (product_spec H ha hb p hf)
  exact ⟨r, h, fun m' => by rw [hr, bind_ok]⟩

/-! ### Rounding, and fractions of integers -/

theorem round_cost_spec {a : ball.Ball} (ha : Fine H a) (p : U64) :
    Fees (ballRoundFee (num H a.mid) (pair a.rad) p.val) (ball.Ball.round_cost a p) := by
  apply fees_of_spec
  unfold ball.Ball.round_cost ballRoundFee
  step with (radius_fits_spec ha.2 (k := 0#i64) (by decide)) as ⟨f1, h1⟩
  split
  · next h =>
    have h1 : Fits (pair a.rad) 0 := h1.mp h
    rw [ite_eq_right (not_not.mpr h1)]
    exact spec_of_fees (with_fixed (Dyadics.round_cost_spec H ha.1 p) (round_small ha.1.bits_le _))
  · next h =>
    have h1 : ¬ Fits (pair a.rad) 0 := mt h1.mpr h
    rw [ite_eq_left h1, WP.spec_ok]; rfl

/-- The work of `round`, which a long sum of the start alone shares. -/
theorem rounded_ball_spec {a : ball.Ball} (ha : Fine H a) (p : U64) (hf : ∀ t, ballRoundFee (num H a.mid) (pair a.rad) p.val ≠ .refuse t) :
    ball.Ball.rounded a p ⦃ r => Is H (around p.val (value H a.mid) (Radii.val a.rad)) r ⦄ := by
  unfold ballRoundFee at hf
  split at hf
  · exact absurd rfl (hf _)
  · next h' =>
    obtain ⟨hp, hc⟩ := round_range (unfixed hf)
    have k1 := fits_between (not_not.mp h')
    unfold ball.Ball.rounded
    step with (exact_spec H ha.1 false hc p.val) as ⟨x, h1, _, _⟩
    step with (around_spec H hp h1 ha.2.1 (fun h0 => by have := k1 h0; omega)) as ⟨r, r1, r2⟩
    exact ⟨r1, by rw [r2]; simp [sgn]⟩

/-- **`Ball::round`** gives a ball around the old one (`round_inside`). -/
theorem round_ball_spec {a : ball.Ball} (ha : Fine H a) (p : U64) :
    Charged I m (ballRoundFee (num H a.mid) (pair a.rad) p.val) (Is H (around p.val (value H a.mid) (Radii.val a.rad)))
      (ball.Ball.round I a p m) := by
  refine charged I m (round_cost_spec H ha p) fun hf => ?_
  obtain ⟨r, hr, h⟩ := of_spec (rounded_ball_spec H ha p hf)
  exact ⟨r, h, fun m' => by rw [hr, bind_ok]⟩

/-- **`Ball::from_ratio`** gives a ball that contains n / d; `ZeroDivisor` when d is 0. -/
theorem from_ratio_spec {n d : Big} (hn : H.fine n) (hd : H.fine d) (p : U64) :
    Charged I m (ballRatioFee (H.val n) (H.val d) p.val) (Is H (around p.val ((H.val n : ℚ) / H.val d) 0))
      (ball.Ball.from_ratio I n d p m) := by
  refine charged I m (price := ball.Ball.from_ratio_cost n d p) (with_fixed (ratio_cost_spec H hn hd p) (ratio_small _ _ _)) fun hf => ?_
  obtain ⟨hp, d0, h1, h2, h3⟩ := ratio_range (unfixed hf)
  obtain ⟨x, hx, hr⟩ := of_spec (ratio_ready H hn hd d0 hp h1 h2 h3)
  obtain ⟨r, hr, r1, r2⟩ := of_spec (around_spec H hp hr stored_zero.1 (fun h0 => absurd (Radii.val_zero_iff.mp Radii.zero_fine.2) h0))
  exact ⟨r, ⟨r1, by rw [r2, Radii.zero_fine.2]⟩, fun m' => by simp only [hx, hr, bind_ok]⟩

theorem from_ratio_cost_spec {n d : Big} (hn : H.fine n) (hd : H.fine d) (p : U64) :
    Fees (ballRatioFee (H.val n) (H.val d) p.val) (ball.Ball.from_ratio_cost n d p) :=
  with_fixed (ratio_cost_spec H hn hd p) (ratio_small _ _ _)

/-! ### Exact operations -/

theorem neg_cost_spec {a : ball.Ball} (ha : Fine H a) : ball.Ball.neg_cost a ⦃ c => Costs.Is c (onePass (bits (num H a.mid).m)) ⦄ := by
  unfold ball.Ball.neg_cost dyadic.Dyadic.mantissa
  rw [bind_ok]
  step with (bit_len_spec H ha.1.fine) as ⟨n, hn, _⟩
  have := one_pass_spec n
  rw [hn] at this; exact this

/-- **`Ball::neg`** is exact: −u is in it exactly when u is in `a`. -/
theorem neg_spec {a : ball.Ball} (ha : Fine H a) :
    Paid I m (some (onePass (bits (num H a.mid).m))) (Is H ⟨-value H a.mid, Radii.val a.rad⟩) (ball.Ball.neg I a m) := by
  obtain ⟨y, hy, hf, hv⟩ := of_spec (Dyadics.neg_spec H ha.1.fine)
  have he := ha.1.exp_lt
  have hb : bits (H.val y) ≤ 2^28 := by rw [hv, bits_neg]; exact ha.1.bits_le
  obtain ⟨d, hd, d1, d2, _⟩ := of_spec (shortest_spec H hf (by omega) (e := a.mid.exp) (fun h0 => ⟨he.1, fun t ht => by
    have h0' : H.val a.mid.mant ≠ 0 := by rw [hv] at h0; simpa using h0
    have hodd := ha.1.odd h0'
    cases t with
    | zero => simpa using he.2
    | succ t =>
      exfalso
      have : (2:ℤ) ∣ H.val y := dvd_trans ⟨2^t, by rw [pow_succ]; ring⟩ ht
      rw [hv] at this; omega, Or.inl hb⟩))
  refine paid_always I m (neg_cost_spec H ha) ⟨{ mid := d, rad := a.rad }, ⟨⟨d1, ha.2⟩, ?_⟩, fun m' => ?_⟩
  · unfold disc; congr 1
    rw [d2]; show (H.val y : ℚ) * 2^a.mid.exp.val = -((H.val a.mid.mant : ℚ) * 2^a.mid.exp.val)
    rw [hv]; push_cast; ring
  · have hx : round.exact a.mid true = ok { mant := y, exp := a.mid.exp } := by
      unfold round.exact dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
      simp only [bind_ok, ↓reduceIte, hy]
    simp only [hx, bind_ok, hd]

theorem mul_pow2_cost_spec {a : ball.Ball} (ha : Fine H a) (k : I64) :
    Fees (ballMulPow2Fee (num H a.mid) (pair a.rad) k.val) (ball.Ball.mul_pow2_cost a k) := by
  have hX := X_eq
  have mid : ∀ (h : ¬ ((pair a.rad).m ≠ 0 ∧ ¬ (-X < (pair a.rad).e + k.val ∧ (pair a.rad).e + k.val + 30 < X))),
      Fees (ballMulPow2Fee (num H a.mid) (pair a.rad) k.val) (dyadic.Dyadic.mul_pow2_cost a.mid k) := by
    intro h
    have hm := Dyadics.mul_pow2_cost_spec H ha.1 k
    unfold ballMulPow2Fee; unfold mulPow2Price at hm
    by_cases h' : (num H a.mid).m ≠ 0 ∧ X ≤ |(num H a.mid).e + k.val|
    · rw [ite_eq_left h'] at hm; rw [ite_eq_left (Or.inr h')]; exact hm
    · rw [ite_eq_right h'] at hm; rw [ite_eq_right (not_or.mpr ⟨h, h'⟩)]; exact hm
  unfold ball.Ball.mul_pow2_cost radius.Radius.exponent
  rw [radius_zero, bind_ok]
  split
  · next h =>
    have h0 : a.rad.mant.val = 0 := by simpa using h
    exact mid (fun h => h.1 (pair_zero.mpr h0))
  · next h =>
    have h0 : a.rad.mant.val ≠ 0 := by simpa using h
    have hr := ha.2.2 h0
    have bad : ¬ (-X < a.rad.exp.val + k.val ∧ a.rad.exp.val + k.val + 30 < X) →
        Fees (ballMulPow2Fee (num H a.mid) (pair a.rad) k.val) (ok (.Err .Range)) := by
      intro h'; unfold ballMulPow2Fee
      rw [ite_eq_left (Or.inl ⟨mt pair_zero.mp h0, h'⟩)]; rfl
    simp only [bind_ok, lift]
    have hs := I64.checked_add_bv_spec a.rad.exp k
    rw [show core.num.checked_add_IScalar a.rad.exp k = I64.checked_add a.rad.exp k from rfl] at hs
    generalize hr' : I64.checked_add a.rad.exp k = r at hs ⊢
    cases r with
    | none =>
      have hs : ¬ (I64.min ≤ a.rad.exp.val + k.val ∧ a.rad.exp.val + k.val ≤ I64.max) := by simpa using hs
      simp [I64.min, I64.max, I64.numBits] at hs
      exact bad (by rw [hX]; omega)
    | some e =>
      have he : e.val = a.rad.exp.val + k.val := by simpa using hs.2.2.1
      have h30 : (UScalar.hcast .I64 ball.SHORT).val = 30 := by unfold ball.SHORT; rfl
      simp only [exp_limit, bind_ok]
      apply fees_of_spec
      step as ⟨i2, hi2⟩
      split
      · next h1 =>
        have h1 : -2^62 < e.val := by have := (IScalar.lt_equiv _ _).mp h1; omega
        step as ⟨i4, hi4⟩
        have hi4 : i4.val = 2^62 - 30 := by omega
        split
        · next h2 =>
          have h2 : e.val < 2^62 - 30 := by have := (IScalar.lt_equiv _ _).mp h2; omega
          exact spec_of_fees (mid (fun h => h.2 (by
            show -X < a.rad.exp.val + k.val ∧ a.rad.exp.val + k.val + 30 < X; rw [hX]; omega)))
        · next h2 =>
          have h2 : ¬ e.val < 2^62 - 30 := fun h => h2 ((IScalar.lt_equiv _ _).mpr (by omega))
          exact spec_of_fees (bad (by rw [hX]; omega))
      · next h1 =>
        have h1 : ¬ -2^62 < e.val := fun h => h1 ((IScalar.lt_equiv _ _).mpr (by omega))
        exact spec_of_fees (bad (by rw [hX]; omega))

/-- **`Ball::mul_pow2`** is exact: u·2^k is in it exactly when u is in `a`. -/
theorem mul_pow2_spec {a : ball.Ball} (ha : Fine H a) (k : I64) :
    Charged I m (ballMulPow2Fee (num H a.mid) (pair a.rad) k.val)
      (Is H ⟨value H a.mid * 2^k.val, Radii.val a.rad * 2^k.val⟩) (ball.Ball.mul_pow2 I a k m) := by
  refine charged I m (mul_pow2_cost_spec H ha k) fun hf => ?_
  have hX := X_eq
  unfold ballMulPow2Fee at hf
  split at hf
  · exact absurd rfl (hf _)
  next h' =>
  obtain ⟨h1, h2⟩ := not_or.mp h'
  have hr : a.rad.mant.val ≠ 0 → -2^62 < a.rad.exp.val + k.val ∧ a.rad.exp.val + k.val + 30 < 2^62 := by
    intro h0
    by_contra hc
    exact h1 ⟨mt pair_zero.mp h0, by rw [hX]; exact hc⟩
  have hm : H.val a.mid.mant ≠ 0 → |a.mid.exp.val + k.val| < 2^62 := by
    intro h0
    by_contra hc
    exact h2 ⟨h0, by rw [hX]; exact not_lt.mp hc⟩
  have two : (2:ℚ) ≠ 0 := by norm_num
  -- The radius.
  obtain ⟨s, hs, s1, s2⟩ : ∃ s, radius.Radius.mul_pow2 a.rad k = ok s ∧ Radii.Stored s ∧ Radii.val s = Radii.val a.rad * 2^k.val := by
    unfold radius.Radius.mul_pow2
    by_cases h0 : a.rad.mant.val = 0
    · exact ⟨a.rad, ite_eq_left (mant_zero.mpr h0), ha.2, by rw [Radii.val_zero_iff.mpr h0, zero_mul]⟩
    · have hb := hr h0
      obtain ⟨e, he, hev⟩ := of_spec (x := a.rad.exp + k) (p := fun e => e.val = a.rad.exp.val + k.val) (by
        step as ⟨e, h⟩; exact h)
      refine ⟨{ a.rad with exp := e }, ?_, ⟨Or.inr (ha.2.1.resolve_left (fun h => h0 h.1)), fun _ => ?_⟩, ?_⟩
      · rw [ite_eq_right (mt mant_zero.mp h0), he]; exact bind_ok _ _
      · show -2^62 < e.val ∧ e.val + 30 < 2^62; omega
      · show (a.rad.mant.val : ℚ) * 2^e.val = (a.rad.mant.val : ℚ) * 2^a.rad.exp.val * 2^k.val
        rw [hev, zpow_add₀ two]; ring
  -- The middle.
  by_cases h0 : H.val a.mid.mant = 0
  · obtain ⟨z, hz, z1, z2⟩ := of_spec (zero_spec H)
    refine ⟨{ mid := z, rad := s }, ⟨⟨z1, s1⟩, ?_⟩, fun m' => ?_⟩
    · unfold disc; rw [s2, value_zero H (congrArg Num.m z2), value_zero H h0, zero_mul]
    · unfold dyadic.Dyadic.is_zero
      simp only [show rezanova_bigint.repr.BigInt.is_zero a.mid.mant = _ from H.is_zero ha.1.fine, bind_ok, h0, hs, hz]
      simp
  · have hlim := abs_lt.mp (hm h0)
    obtain ⟨e, he, hev⟩ := of_spec (x := a.mid.exp + k) (p := fun e => e.val = a.mid.exp.val + k.val) (by
      step as ⟨e, h⟩; exact h)
    obtain ⟨d, hd, d1, d2, _⟩ := of_spec (shortest_spec H ha.1.fine (by have := ha.1.bits_le; omega) (e := e) (fun _ => ⟨by omega, fun t ht => by
      cases t with
      | zero => push_cast; omega
      | succ t =>
        exfalso
        have : (2:ℤ) ∣ H.val a.mid.mant := dvd_trans ⟨2^t, by rw [pow_succ]; ring⟩ ht
        have := ha.1.odd h0; omega, Or.inl ha.1.bits_le⟩))
    refine ⟨{ mid := d, rad := s }, ⟨⟨d1, s1⟩, ?_⟩, fun m' => ?_⟩
    · unfold disc; rw [s2, d2]; congr 1
      show (H.val a.mid.mant : ℚ) * 2^e.val = (H.val a.mid.mant : ℚ) * 2^a.mid.exp.val * 2^k.val
      rw [hev, zpow_add₀ two]; ring
    · unfold dyadic.Dyadic.is_zero dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
      simp only [show rezanova_bigint.repr.BigInt.is_zero a.mid.mant = _ from H.is_zero ha.1.fine, bind_ok, hs]
      simp [h0, clone_big H ha.1.fine, he, hd]

end

end Balls
