-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What `Ball` answers about its numbers: sign, "contains", comparison, sizes from below and above, and the ball between two
numbers. Each answer is the reference's (`BallReference.lean`). -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Ball
import Proofs.BallOps
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Balls

variable (H : Facts ops)

/-! ### Comparing a size with a radius -/

/-- **`exceeds`:** whether the size of a number is larger than a radius, for every exponent a number of our crate can have. -/
theorem exceeds_spec {x : Big} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30 - 1) {e : I64}
    (he : H.val x ≠ 0 → -2^62 - 2^31 < e.val ∧ e.val + bits (H.val x) + 1 < 2^62 + 2^31) {r : radius.Radius} (hr : Radii.Fine r) :
    ball.exceeds x e r ⦃ b => b = true ↔ Radii.val r < |(H.val x : ℚ) * 2^e.val| ⦄ := by
  unfold ball.exceeds
  obtain ⟨⟨d, ex⟩, hd, d1, d2, d3⟩ := of_spec (Radii.size_spec H hf hb he false)
  rw [hd, bind_ok]
  change Radii.Fine d at d1; change IsRnd .down 30 _ (Radii.val d) at d2; change ex = true ↔ Radii.val d = _ at d3
  set q := |(H.val x : ℚ) * 2^e.val|
  have q0 : 0 ≤ q := abs_nonneg _
  obtain ⟨o, ho, hov⟩ := of_spec (Radii.compare_spec d1 hr)
  change (do
    let o ← radius.Radius.compare d r
    match o with
    | Ordering.lt => ok false
    | Ordering.eq => ok (decide ¬ex = true)
    | Ordering.gt => ok true) ⦃ b => b = true ↔ Radii.val r < q ⦄
  rw [ho, bind_ok]
  have hle : Radii.val d ≤ q := by
    have := d2.down_le.1
    rwa [abs_of_nonneg q0, abs_of_nonneg (Radii.val_nonneg d)] at this
  have hs := Radii.val_short hr
  cases o with
  | gt =>
    have h := compare_gt_iff_gt.mp hov.symm
    simp only [WP.spec_ok, true_iff]; exact lt_of_lt_of_le h hle
  | eq =>
    have h := compare_eq_iff_eq.mp hov.symm
    simp only [WP.spec_ok]
    rw [← h]
    cases ex with
    | true => simp only [not_true_eq_false, decide_false, Bool.false_eq_true, false_iff, not_lt]; exact (d3.mp rfl).ge
    | false =>
      have : Radii.val d ≠ q := fun h' => by simpa using d3.mpr h'
      simp only [Bool.false_eq_true, not_false_eq_true, decide_true, true_iff]; exact lt_of_le_of_ne hle this
  | lt =>
    have h := compare_lt_iff_lt.mp hov.symm
    simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_lt]
    by_contra hc
    exact absurd (down_greatest (by norm_num) q0 d2 hs (not_le.mp hc).le) (not_le.mpr h)

theorem short_val : ball.SHORT.val = 30 := by unfold ball.SHORT; rfl
theorem short_precise : Precise ball.SHORT.val := by rw [short_val]; decide

/-- The room of an unrounded number is more than `size` needs. -/
theorem room_wide {m : ℤ} {p : ℕ} {q : ℚ} {x : round.Exact} (h : ReadyIn H m p q x) (hm : 0 ≤ m) :
    H.val x.mant ≠ 0 → -2^62 - 2^31 < x.exp.val ∧ x.exp.val + bits (H.val x.mant) + 1 < 2^62 + 2^31 := fun h0 => by
  have := h.2.2.1.2 h0; unfold Roomy at this; omega

/-- `exceeds` for a number that stands for q at 30 bits. -/
theorem exceeds_ready {m : ℤ} {q : ℚ} {x : round.Exact} (h : ReadyIn H m 30 q x) (hm : 0 ≤ m) {r : radius.Radius} (hr : Radii.Fine r) :
    ball.exceeds x.mant x.exp r ⦃ b => b = true ↔ Radii.val r < |q| ⦄ := by
  apply WP.spec_mono (exceeds_spec H h.1 h.2.1 (room_wide H h hm) hr)
  intro b hb
  rw [hb]; exact h.2.2.2.abs.lt_iff (Radii.val_short hr) (abs_nonneg _)

theorem exceeds_mid {b : ball.Ball} (hb : Fine H b) : ball.exceeds b.mid.mant b.mid.exp b.rad ⦃ e => e = true ↔ (disc H b).rad < |(disc H b).mid| ⦄ := by
  have h1 := hb.1.bits_le; have h2 := hb.1.exp_lt
  exact exceeds_spec H hb.1.fine (by omega) (fun _ => by omega) hb.2.1

/-- `size` for a number that stands for q at 30 bits. -/
theorem size_ready {m : ℤ} {q : ℚ} {x : round.Exact} (h : ReadyIn H m 30 q x) (hm : 0 ≤ m) (up : Bool) :
    radius.size x.mant x.exp up ⦃ r => Radii.Stored r.1 ∧ IsRnd (Radii.side up) 30 |q| (Radii.val r.1) ∧
      Radii.Between (-2^62 + 2^28) (2^62 - 2^28) r.1 ⦄ := by
  apply WP.spec_mono (Radii.size_spec H h.1 h.2.1 (room_wide H h hm) up)
  rintro r ⟨r1, r2, _⟩
  have hb : Radii.Between (-2^62 + 2^28) (2^62 - 2^28) r.1 := Radii.between_of_top r1 r2 (fun h0 => by
    have m0 : H.val x.mant ≠ 0 := by intro h'; rw [h'] at h0; simp at h0
    have ht : top |(H.val x.mant : ℚ) * 2^x.exp.val| = x.exp.val + bits (H.val x.mant) := by
      unfold top; rw [abs_abs]; exact top_int m0 x.exp.val
    have := h.2.2.1.2 m0; unfold Roomy at this
    have := bits_pos m0
    rw [ht]; omega)
  exact ⟨⟨r1, fun h0 => by have := hb h0; omega⟩, h.2.2.2.abs.rnd r2, hb⟩

/-! ### The sign -/

/-- **`sign`** is the reference's: right for every number in the ball (`sign_right`), and decided whenever it can be
(`sign_complete`). -/
theorem sign_spec {b : ball.Ball} (hb : Fine H b) : ball.Ball.sign b ⦃ s => s.map IScalar.val = signOf (disc H b) ⦄ := by
  unfold ball.Ball.sign dyadic.Dyadic.mantissa dyadic.Dyadic.exponent signOf
  simp only [bind_ok]
  step with (exceeds_mid H hb) as ⟨e, he⟩
  split
  · next h =>
    rw [ite_eq_left (he.mp h)]
    step with (signum_value H hb.1) as ⟨s, hs⟩
    simp only [Option.map_some, hs]; rfl
  · next h =>
    rw [ite_eq_right (mt he.mpr h), radius_zero, bind_ok]
    split
    · next h' =>
      have h0 : b.rad.mant.val = 0 := by simpa using h'
      rw [WP.spec_ok, ite_eq_left (show (disc H b).rad = 0 from Radii.val_zero_iff.mpr h0)]; rfl
    · next h' =>
      have h0 : b.rad.mant.val ≠ 0 := by simpa using h'
      rw [WP.spec_ok, ite_eq_right (show ¬ (disc H b).rad = 0 from mt Radii.val_zero_iff.mp h0)]; rfl

section
variable {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M)

/-! ### "Contains" -/

theorem contains_cost_spec {b : ball.Ball} (hb : Fine H b) {x : dyadic.Dyadic} (hx : Good H x) :
    Fees (containsFee (num H b.mid) (num H x)) (ball.Ball.contains_cost b x) := by
  have := sum_cost_spec H hx hb.1 ball.SHORT
  rw [short_val] at this; exact this

/-- **`contains`** says whether the number lies in the ball, always. -/
theorem contains_spec {b : ball.Ball} (hb : Fine H b) {x : dyadic.Dyadic} (hx : Good H x) :
    Charged I m (containsFee (num H b.mid) (num H x)) (fun a => a = true ↔ (disc H b).Has (value H x : ℝ)) (ball.Ball.contains I b x m) := by
  refine charged I m (contains_cost_spec H hb hx) fun hf => ?_
  obtain ⟨hp, ca, cb, hs⟩ := sum_range hf
  obtain ⟨d, hd, hr⟩ := of_spec (sum_ready H hx hb.1 ca cb short_precise (by rw [short_val]; exact hs) true)
  rw [short_val] at hr
  obtain ⟨e, he, hev⟩ := of_spec (exceeds_ready H hr (by norm_num) hb.2.1)
  refine ⟨!e, ?_, fun m' => by simp only [hd, he, bind_ok]; simp⟩
  have hq : value H x + sgn true * value H b.mid = value H x - value H b.mid := by simp [sgn]; ring
  rw [hq] at hev
  have : (disc H b).Has (value H x : ℝ) ↔ |value H x - value H b.mid| ≤ Radii.val b.rad := by
    unfold Disc.Has disc; norm_cast
  rw [this, ← not_lt, ← hev]; simp

/-! ### Comparison -/

theorem compare_cost_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) :
    Fees (ballCompareFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad)) (ball.Ball.compare_cost a b) := by
  apply fees_of_spec
  unfold ball.Ball.compare_cost ballCompareFee
  step with (radius_fits_spec ha.2 (k := 0#i64) (by decide)) as ⟨f1, h1⟩
  split
  · next h =>
    have h1 : Fits (pair a.rad) 0 := h1.mp h
    step with (radius_fits_spec hb.2 (k := 0#i64) (by decide)) as ⟨f2, h2⟩
    split
    · next h' =>
      have h2 : Fits (pair b.rad) 0 := h2.mp h'
      rw [ite_eq_right (by simp [h1, h2])]
      have := sum_cost_spec H ha.1 hb.1 ball.SHORT
      rw [short_val] at this
      exact spec_of_fees this
    · next h' =>
      have h2 : ¬ Fits (pair b.rad) 0 := mt h2.mpr h'
      rw [ite_eq_left (Or.inr h2), WP.spec_ok]; rfl
  · next h =>
    have h1 : ¬ Fits (pair a.rad) 0 := mt h1.mpr h
    rw [ite_eq_left (Or.inl h1), WP.spec_ok]; rfl

/-- **`compare`** is the reference's: right for every two numbers in the balls (`compare_right`). -/
theorem compare_ball_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) :
    Charged I m (ballCompareFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad)) (fun o => o = compareOf (disc H a) (disc H b))
      (ball.Ball.compare I a b m) := by
  refine charged I m (compare_cost_spec H ha hb) fun hf => ?_
  unfold ballCompareFee at hf
  split at hf
  · exact absurd rfl (hf _)
  next h' =>
  simp only [not_or, not_not] at h'
  have k1 := fits_between h'.1; have k2 := fits_between h'.2
  obtain ⟨hp, ca, cb, hs⟩ := sum_range hf
  obtain ⟨d, hd, hr⟩ := of_spec (sum_ready H ha.1 hb.1 ca cb short_precise (by rw [short_val]; exact hs) true)
  rw [short_val] at hr
  have hq : value H a.mid + sgn true * value H b.mid = value H a.mid - value H b.mid := by simp [sgn]; ring
  rw [hq] at hr
  obtain ⟨s, hs, s1, s2, s3⟩ := of_spec (Radii.add_up_spec ha.2.1 hb.2.1 ha.2.near hb.2.near
    (fun a0 b0 => by have := k1 a0; have := k2 b0; rw [abs_lt]; omega))
  have s2 : Radii.val s = up30 (Radii.val a.rad + Radii.val b.rad) := rnd_eq s2
  obtain ⟨e, he, hev⟩ := of_spec (exceeds_ready H hr (by norm_num) s1)
  obtain ⟨g, hg, hgv⟩ := H.signum hr.1
  have hg : rezanova_bigint.repr.BigInt.signum d.mant = ok g := hg
  unfold compareOf
  show ∃ r, r = (if up30 (Radii.val a.rad + Radii.val b.rad) < |value H a.mid - value H b.mid| then some (compare (value H a.mid) (value H b.mid))
    else if Radii.val a.rad + Radii.val b.rad = 0 then some .eq else none) ∧ _
  rw [← s2]
  by_cases h1 : e = true
  · refine ⟨_, rfl, fun m' => ?_⟩
    rw [ite_eq_left (hev.mp h1)]
    simp only [hd, hs, bind_ok, he, h1, ↓reduceIte, hg, lift]
    congr 3
    -- The sign of the difference is the comparison.
    have hc : core.cmp.impls.OrdI32.cmp g 0#i32 = compare g.val 0 := rfl
    rw [hc, hgv]
    obtain ⟨p1, p2⟩ := hr.2.2.2.sign
    have hp := Rounding.two_pos d.exp.val
    rcases lt_trichotomy (H.val d.mant) 0 with h | h | h
    · have : (H.val d.mant : ℚ) * 2^d.exp.val < 0 := mul_neg_of_neg_of_pos (by exact_mod_cast h) hp
      have := p2.mp this
      rw [Int.sign_eq_neg_one_of_neg h, compare_lt_iff_lt.mpr (by norm_num), compare_lt_iff_lt.mpr (by linarith)]
    · exfalso
      have hz : value H a.mid - value H b.mid = 0 := (zero_iff hr.2.2.2).mp (by rw [h]; simp)
      have := hev.mp h1
      rw [hz, abs_zero] at this
      exact absurd (Radii.val_nonneg s) (not_le.mpr this)
    · have : 0 < (H.val d.mant : ℚ) * 2^d.exp.val := mul_pos (by exact_mod_cast h) hp
      have := p1.mp this
      rw [Int.sign_eq_one_of_pos h, compare_gt_iff_gt.mpr (by norm_num), compare_gt_iff_gt.mpr (by linarith)]
  · refine ⟨_, rfl, fun m' => ?_⟩
    rw [ite_eq_right (mt hev.mpr h1)]
    have hzero : Radii.val a.rad + Radii.val b.rad = 0 ↔ s.mant.val = 0 := by
      rw [← Radii.val_zero_iff]
      constructor
      · intro h; rw [s2, h, up30_zero]
      · intro h
        have := up30_ge (add_nonneg (Radii.val_nonneg a.rad) (Radii.val_nonneg b.rad))
        rw [← s2, h] at this
        exact le_antisymm this (add_nonneg (Radii.val_nonneg _) (Radii.val_nonneg _))
    simp only [hd, hs, bind_ok, he, h1, Bool.false_eq_true, ↓reduceIte, radius_zero, hzero]
    by_cases h0 : s.mant.val = 0 <;> simp [h0]

end

end Balls
