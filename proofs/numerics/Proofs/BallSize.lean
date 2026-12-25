-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The sizes of a ball from below and above, and the ball between two numbers. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.BallDecide
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Balls

variable (H : Facts ops)

/-! ### A radius as an exact number -/

/-- `to_dyadic` gives the shortest form of the radius. -/
theorem to_short_spec {r : radius.Radius} (hr : Radii.Stored r) :
    radius.Radius.to_dyadic r ⦃ d => Good H d ∧ value H d = Radii.val r ∧ num H d = (pair r).short ⦄ := by
  apply WP.spec_mono (Radii.to_dyadic_spec H hr)
  rintro d ⟨h1, h2⟩
  have hX := X_eq; have hB := B_eq
  have hm : r.mant.val < 2^30 := by rcases hr.1 with h | h <;> omega
  have hb : bits (pair r).m ≤ 30 := by
    show bits (r.mant.val : ℤ) ≤ 30
    rw [bits_le, Int.natAbs_natCast]; exact hm
  obtain ⟨s1, s2⟩ := short_spec (x := pair r) (by omega) (fun h0 => by
    have := hr.2 (mt pair_zero.mpr h0)
    show -X < r.exp.val ∧ r.exp.val + bits (pair r).m < X + 1
    omega)
  refine ⟨h1, h2, (one_form h1.2 s1).mp ?_⟩
  rw [s2]; show value H d = _
  rw [h2]; unfold Radii.val Num.value pair; push_cast; rfl

/-! ### Sizes -/

/-- |b| ± s, rounded to 30 bits: the middle and the radius, added with the sign that makes the size larger or smaller. -/
theorem sized_sum {b : ball.Ball} (hb : Fine H b) {d : dyadic.Dyadic} (hd : Good H d) (hv : value H d = Radii.val b.rad)
    (cb : Central (num H b.mid)) (cd : Central (num H d)) (hs : SumFits (num H b.mid) (num H d) 30) (minus : Bool) (w : round.Way) :
    (do
      let e ← round.sum b.mid d minus ball.SHORT
      let (r, _) ← radius.size e.mant e.exp w
      ok r) ⦃ r => Radii.Stored r ∧ IsRnd (way w) 30 |value H b.mid + sgn minus * Radii.val b.rad| (Radii.val r) ∧
        Radii.Between (-2^62 + 2^28) (2^62 - 2^28) r ⦄ := by
  obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H hb.1 hd cb cd short_precise (by rw [short_val]; exact hs) minus)
  rw [short_val, hv] at hr
  obtain ⟨⟨r, e⟩, hr', h⟩ := of_spec (size_ready H hr (by norm_num) w)
  rw [hx, bind_ok, hr', bind_ok]
  exact (WP.spec_ok _).mpr h

theorem positive_iff {x : dyadic.Dyadic} (hx : Good H x) : dyadic.Dyadic.signum x ⦃ s => (s > 0#i32 ↔ 0 < value H x) ∧ (s < 0#i32 ↔ value H x < 0) ⦄ := by
  apply WP.spec_mono (signum_value H hx)
  intro s hs
  rw [show (s > 0#i32) ↔ 0 < s.val from IScalar.lt_equiv _ _, show (s < 0#i32) ↔ s.val < 0 from IScalar.lt_equiv _ _, hs]
  rcases lt_trichotomy (value H x) 0 with h | h | h
  · simp [sign_neg h, h, not_lt.mpr h.le]
  · simp [h]
  · simp [sign_pos h, h, not_lt.mpr h.le]

/-- **`least_size`:** |b| − s, rounded down to 30 bits, for a radius s below |b|. -/
theorem least_size_spec {b : ball.Ball} (hb : Fine H b) (h0 : (disc H b).rad < |(disc H b).mid|) (cb : Central (num H b.mid))
    (cd : Central (pair b.rad).short) (hs : SumFits (num H b.mid) (pair b.rad).short 30) :
    ball.Ball.least_size b ⦃ r => Radii.Stored r ∧ IsRnd .down 30 (|(disc H b).mid| - (disc H b).rad) (Radii.val r) ⦄ := by
  unfold ball.Ball.least_size
  obtain ⟨d, hd, d1, d2, d3⟩ := of_spec (to_short_spec H hb.2)
  obtain ⟨s, hs', s1, _⟩ := of_spec (positive_iff H hb.1)
  rw [hd, bind_ok, hs', bind_ok]
  apply WP.spec_mono (sized_sum H hb d1 d2 cb (by rw [d3]; exact cd) (by rw [d3]; exact hs) (decide (s > 0#i32)) .Down)
  rintro r ⟨r1, r2, _⟩
  refine ⟨r1, ?_⟩
  have h0 : Radii.val b.rad < |value H b.mid| := h0
  have hn := Radii.val_nonneg b.rad
  have : |value H b.mid + sgn (decide (s > 0#i32)) * Radii.val b.rad| = |value H b.mid| - Radii.val b.rad := by
    by_cases hp : 0 < value H b.mid
    · rw [decide_eq_true (s1.mpr hp)]; simp only [sgn, ↓reduceIte, Int.cast_neg, Int.cast_one, neg_mul, one_mul]
      rw [abs_of_pos hp] at h0 ⊢; rw [abs_of_pos (by linarith)]; ring
    · rw [decide_eq_false (mt s1.mp hp)]; simp only [sgn, Bool.false_eq_true, ↓reduceIte, Int.cast_one, one_mul]
      have hp := not_lt.mp hp
      rw [abs_of_nonpos hp] at h0 ⊢; rw [abs_of_neg (by linarith)]; ring
  rw [this] at r2; exact r2

theorem size_cost_spec {b : ball.Ball} (hb : Fine H b) : Fees (ballSizeFee (num H b.mid) (pair b.rad)) (ball.Ball.size_cost b) := by
  unfold ball.Ball.size_cost
  obtain ⟨d, hd, d1, _, d3⟩ := of_spec (to_short_spec H hb.2)
  rw [hd, bind_ok]
  have := sum_cost_spec H hb.1 d1 ball.SHORT
  rw [short_val, d3] at this; exact this

section
variable {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M)

/-- **`size_below`:** 30 bits that are not above the size of any number in the ball (`size_right`). -/
theorem size_below_spec {b : ball.Ball} (hb : Fine H b) :
    Charged I m (ballSizeFee (num H b.mid) (pair b.rad)) (fun r => Radii.Stored r ∧ Radii.val r = sizeBelow (disc H b))
      (ball.Ball.size_below I b m) := by
  refine charged I m (size_cost_spec H hb) fun hf => ?_
  obtain ⟨hp, cb, cd, hs⟩ := sum_range hf
  obtain ⟨e, he, hev⟩ := of_spec (exceeds_mid H hb)
  unfold sizeBelow
  by_cases h : e = true
  · have h0 := hev.mp h
    obtain ⟨r, hr, r1, r2⟩ := of_spec (least_size_spec H hb h0 cb cd hs)
    refine ⟨r, ⟨r1, by rw [ite_eq_left h0, rnd_eq r2]; rfl⟩, fun m' => ?_⟩
    unfold dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
    simp only [bind_ok, he, h, ↓reduceIte, hr]
  · refine ⟨radius.Radius.ZERO, ⟨stored_zero, by rw [ite_eq_right (mt hev.mpr h)]; exact Radii.zero_fine.2⟩, fun m' => ?_⟩
    unfold dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
    simp only [bind_ok, he, h, Bool.false_eq_true, ↓reduceIte]

/-- **`size_above`:** 30 bits that are not below the size of any number in the ball (`size_right`). -/
theorem size_above_spec {b : ball.Ball} (hb : Fine H b) :
    Charged I m (ballSizeFee (num H b.mid) (pair b.rad)) (fun r => Radii.Stored r ∧ Radii.val r = sizeAbove (disc H b))
      (ball.Ball.size_above I b m) := by
  refine charged I m (size_cost_spec H hb) fun hf => ?_
  obtain ⟨hp, cb, cd, hs⟩ := sum_range hf
  obtain ⟨d, hd, d1, d2, d3⟩ := of_spec (to_short_spec H hb.2)
  obtain ⟨s, hs', _, s2⟩ := of_spec (positive_iff H hb.1)
  obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H hb.1 d1 cb (by rw [d3]; exact cd) short_precise (by rw [short_val, d3]; exact hs) (decide (s < 0#i32)))
  rw [short_val, d2] at hr
  obtain ⟨⟨r, e⟩, hr', r1, r2, _⟩ := of_spec (size_ready H hr (by norm_num) .Up)
  refine ⟨r, ⟨r1, ?_⟩, fun m' => by simp only [hd, hs', hx, hr', bind_ok]; rfl⟩
  have hn := Radii.val_nonneg b.rad
  have : |value H b.mid + sgn (decide (s < 0#i32)) * Radii.val b.rad| = |value H b.mid| + Radii.val b.rad := by
    by_cases hp : value H b.mid < 0
    · rw [decide_eq_true (s2.mpr hp)]; simp only [sgn, ↓reduceIte, Int.cast_neg, Int.cast_one, neg_mul, one_mul]
      rw [abs_of_neg hp, abs_of_neg (by linarith)]; ring
    · rw [decide_eq_false (mt s2.mp hp)]; simp only [sgn, Bool.false_eq_true, ↓reduceIte, Int.cast_one, one_mul]
      have hp := not_lt.mp hp
      rw [abs_of_nonneg hp, abs_of_nonneg (by linarith)]
  rw [this] at r2; exact rnd_eq r2

/-! ### The ball between two numbers -/

theorem ends_cost_spec {l h : dyadic.Dyadic} (hl : Good H l) (hh : Good H h) (p : U64) :
    Fees (endsFee (num H l) (num H h) p.val) (ball.Ball.from_ends_cost l h p) := by
  have h1 := sum_cost_spec H hl hh p
  have h2 := sum_cost_spec H hl hh ball.SHORT
  rw [short_val] at h2
  have b1 := sum_small (num H l) (num H h) p.val
  have b2 := sum_small (num H l) (num H h) 30
  unfold ball.Ball.from_ends_cost endsFee
  generalize roundedSumFee (num H l) (num H h) p.val = f at h1 b1 ⊢
  generalize roundedSumFee (num H l) (num H h) 30 = g at h2 b2 ⊢
  cases f with
  | refuse s =>
    have h1 : round.sum_cost l h p = ok (.Err (stop s)) := h1
    simp [Fees, h1, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  | pay a =>
    obtain ⟨c, hc, ci⟩ := h1
    cases g with
    | refuse s =>
      have h2 : round.sum_cost l h ball.SHORT = ok (.Err (stop s)) := h2
      simp [Fees, hc, h2, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
    | pay b =>
      obtain ⟨d, hd, di⟩ := h2
      have := b1 a rfl; have := b2 b rfl
      obtain ⟨u, hu, ui⟩ := of_spec (plus_small ci di (by omega) (by omega))
      obtain ⟨f, hf, fi⟩ := of_spec fixed_spec
      obtain ⟨t, ht, ti⟩ := of_spec (plus_small ui fi (by show a.work + b.work + 16 < 2^63; omega) (by show a.words + b.words + 0 < 2^63; omega))
      refine ⟨t, ?_, ti⟩
      simp [hc, hd, hu, hf, ht, core.result.Result.Insts.CoreOpsTry.branch]

/-- The order of the two numbers does not matter for the length of their sum. -/
theorem fits_comm {x y : Num} {p : ℕ} (h : SumFits x y p) : SumFits y x p := by
  intro y0 x0 hf
  have px := bits_pos x0; have py := bits_pos y0
  rw [span_comm]
  apply h x0 y0
  unfold Far at *
  rcases lt_trichotomy (x.e + bits x.m) (y.e + bits y.m) with hlt | heq | hgt
  · rw [ite_eq_left (show y.e + bits y.m ≥ x.e + bits x.m by omega)] at hf
    rw [ite_eq_right (show ¬ x.e + bits x.m ≥ y.e + bits y.m by omega)]; exact hf
  · rw [ite_eq_left (show x.e + bits x.m ≥ y.e + bits y.m by omega)]; omega
  · rw [ite_eq_right (show ¬ y.e + bits y.m ≥ x.e + bits x.m by omega)] at hf
    rw [ite_eq_left (show x.e + bits x.m ≥ y.e + bits y.m by omega)]; exact hf

/-- Half of what stands for q stands for q / 2. -/
theorem half_ready {p : ℕ} {q : ℚ} {x : round.Exact} (h : Ready H p q x) :
    x.exp - 1#i64 ⦃ e => ReadyIn H 1 p (q / 2) { mant := x.mant, exp := e } ⦄ := by
  obtain ⟨h1, h2, ⟨h3, h3'⟩, h4⟩ := h
  step as ⟨e, he⟩
  refine ⟨h1, h2, ⟨(by omega : -2^62 - 3 + 1 < e.val ∧ e.val < 2^62), fun h0 => ?_⟩, ?_⟩
  · have := h3' h0; unfold Roomy at this
    show Roomy 1 e.val (bits (H.val x.mant)); unfold Roomy; omega
  · have := h4.scale (-1)
    have e1 : (H.val x.mant : ℚ) * 2^x.exp.val * 2^(-1:ℤ) = (H.val x.mant : ℚ) * 2^e.val := by
      rw [mul_assoc, ← zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]; congr 2; omega
    have e2 : q * 2^(-1:ℤ) = q / 2 := by norm_num; ring
    rw [e1, e2] at this; exact this

/-- **`from_ends`:** the ball of the reference between two numbers, so every number from `low` to `high` is in it
(`ends_inside`); nothing when `low` is above `high`. -/
theorem from_ends_spec {l h : dyadic.Dyadic} (hl : Good H l) (hh : Good H h) (p : U64) :
    Charged I m (endsFee (num H l) (num H h) p.val)
      (fun r => match r with
        | none => value H h < value H l
        | some b => value H l ≤ value H h ∧ Is H (endsDisc p.val (value H l) (value H h)) b)
      (ball.Ball.from_ends I l h p m) := by
  refine charged I m (ends_cost_spec H hl hh p) fun hf => ?_
  -- Both sums are in range.
  obtain ⟨f1, f2⟩ : (∀ s, roundedSumFee (num H l) (num H h) p.val ≠ .refuse s) ∧ (∀ s, roundedSumFee (num H l) (num H h) 30 ≠ .refuse s) := by
    unfold endsFee at hf
    constructor <;> intro s hs
    · rw [hs] at hf; exact hf s rfl
    · rw [hs] at hf
      cases hg : roundedSumFee (num H l) (num H h) p.val with
      | refuse t => rw [hg] at hf; exact hf t rfl
      | pay t => rw [hg] at hf; exact hf s rfl
  obtain ⟨hp, cl, ch, hs1⟩ := sum_range f1
  obtain ⟨_, _, _, hs2⟩ := sum_range f2
  obtain ⟨w, hw, wr⟩ := of_spec (sum_ready H hh hl ch cl short_precise (by rw [short_val]; exact fits_comm hs2) true)
  obtain ⟨b, hb, br⟩ := of_spec (sum_ready H hl hh cl ch hp hs1 false)
  rw [short_val, show value H h + sgn true * value H l = value H h - value H l by simp [sgn]; ring] at wr
  rw [show value H l + sgn false * value H h = value H l + value H h by simp [sgn]] at br
  obtain ⟨g, hg, hgv⟩ := H.signum wr.1
  have hg : rezanova_bigint.repr.BigInt.signum w.mant = ok g := hg
  obtain ⟨sp, sn⟩ := wr.2.2.2.sign
  have hpw := Rounding.two_pos w.exp.val
  have hneg : g < 0#i32 ↔ value H h < value H l := by
    rw [show (g < 0#i32) ↔ g.val < 0 from IScalar.lt_equiv _ _, hgv, Int.sign_neg_iff]
    constructor
    · intro h'
      have := sn.mp (mul_neg_of_neg_of_pos (by exact_mod_cast h') hpw)
      linarith
    · intro h'
      have := sn.mpr (by linarith)
      by_contra hc
      have : (0:ℚ) ≤ H.val w.mant := by exact_mod_cast not_lt.mp hc
      nlinarith [mul_nonneg this hpw.le]
  by_cases h1 : g < 0#i32
  · exact ⟨none, hneg.mp h1, fun m' => by simp only [hw, hg, bind_ok, ite_eq_left h1]⟩
  · have hle := not_lt.mp (mt hneg.mpr h1)
    obtain ⟨e1, he1, w1⟩ := of_spec (half_ready H wr)
    obtain ⟨e2, he2, b1⟩ := of_spec (half_ready H br)
    obtain ⟨⟨r, ex⟩, hr, r1, r2, r3⟩ := of_spec (size_ready H w1 (by norm_num) .Up)
    obtain ⟨c, hc, c1, c2⟩ := of_spec (around_spec H hp b1 r1.1 (fun h0 => by have := r3 h0; omega))
    refine ⟨some c, ⟨hle, c1, ?_⟩, fun m' => ?_⟩
    · rw [c2]; unfold endsDisc
      rw [abs_of_nonneg (by linarith)] at r2
      rw [rnd_eq r2]; rfl
    · simp only [hw, hg, bind_ok, ite_eq_right h1, he1]
      change (do
        let (half, _) ← radius.size w.mant e1 round.Way.Up
        let both ← round.sum l h false p
        let i2 ← both.exp - 1#i64
        let b ← ball.around { both with exp := i2 } half p
        ok (core.result.Result.Ok (some b), m')) = _
      change radius.size w.mant e1 round.Way.Up = ok (r, ex) at hr
      change ball.around { mant := b.mant, exp := e2 } r p = ok c at hc
      rw [hr]
      refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
      change (do
        let both ← round.sum l h false p
        let i2 ← both.exp - 1#i64
        let b ← ball.around { both with exp := i2 } r p
        ok (core.result.Result.Ok (some b), m')) = _
      rw [hb]
      refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
      change (do
        let i2 ← b.exp - 1#i64
        let b ← ball.around { mant := b.mant, exp := i2 } r p
        ok (core.result.Result.Ok (some b), m')) = _
      rw [he2]
      refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
      rw [hc]
      exact Aeneas.Std.bind_tc_ok _ _

end

end Balls
