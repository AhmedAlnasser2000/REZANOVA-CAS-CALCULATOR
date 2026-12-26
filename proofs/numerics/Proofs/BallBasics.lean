-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Reading and comparing the types of gate N2 as they are stored, and one answer: the theorems about balls and rounded
numbers say which values come out, and that settles every bit of the result, whatever the digit size. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.BallOps
import Proofs.Same
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Balls

/-! ### Radii -/

/-- `mantissa` and `exponent` give the two parts, and k·2^f is the value. -/
theorem radius_parts (r : radius.Radius) : radius.Radius.mantissa r = ok r.mant ∧ radius.Radius.exponent r = ok r.exp ∧
    Radii.val r = (r.mant.val : ℚ) * 2^r.exp.val := ⟨rfl, rfl, rfl⟩

theorem radius_is_zero_spec (r : radius.Radius) : radius.Radius.is_zero r ⦃ b => b = true ↔ Radii.val r = 0 ⦄ := by
  rw [radius_zero, WP.spec_ok, decide_eq_true_iff]; exact Radii.val_zero_iff.symm

/-- **One form:** two radii with the same value are the same. -/
theorem one_radius {a b : radius.Radius} (ha : Radii.Fine a) (hb : Radii.Fine b) (h : Radii.val a = Radii.val b) : a = b := by
  have h0 : a.mant.val = 0 ↔ b.mant.val = 0 := by rw [← Radii.val_zero_iff, h, Radii.val_zero_iff]
  have parts : a.mant.val = b.mant.val ∧ a.exp.val = b.exp.val := by
    by_cases a0 : a.mant.val = 0
    · have b0 := h0.mp a0
      have e1 : a.exp.val = 0 := by rcases ha with h' | h'; exacts [h'.2, absurd a0 (by omega)]
      have e2 : b.exp.val = 0 := by rcases hb with h' | h'; exacts [h'.2, absurd b0 (by omega)]
      omega
    · have b0 : b.mant.val ≠ 0 := mt h0.mpr a0
      have t1 := Radii.val_top ha a0; have t2 := Radii.val_top hb b0
      rw [h] at t1
      have he : a.exp.val = b.exp.val := by omega
      refine ⟨?_, he⟩
      unfold Radii.val at h; rw [he] at h
      exact_mod_cast mul_right_cancel₀ (Rounding.two_pos _).ne' h
  cases a; cases b
  congr 1
  · exact IScalar.eq_of_val_eq parts.2
  · exact UScalar.eq_of_val_eq parts.1

/-- `==` on radii compares the values. -/
theorem radius_eq_spec {a b : radius.Radius} (ha : Radii.Fine a) (hb : Radii.Fine b) :
    radius.Radius.Insts.CoreCmpPartialEqRadius.eq a b ⦃ e => e = true ↔ Radii.val a = Radii.val b ⦄ := by
  unfold radius.Radius.Insts.CoreCmpPartialEqRadius.eq
  have key : (a.exp = b.exp ∧ a.mant = b.mant) ↔ Radii.val a = Radii.val b :=
    ⟨fun h => by unfold Radii.val; rw [h.1, h.2], fun h => by rw [one_radius ha hb h]; exact ⟨rfl, rfl⟩⟩
  rw [← key]
  split
  · next h => rw [WP.spec_ok]; simp [h]
  · next h => rw [WP.spec_ok]; simp [h]

variable (H : Facts ops)

/-! ### Balls and rounded numbers -/

/-- `mid` and `rad` give the two parts. -/
theorem ball_parts (b : ball.Ball) : ball.Ball.impl.mid b = ok b.mid ∧ ball.Ball.impl.rad b = ok b.rad ∧
    disc H b = ⟨value H b.mid, Radii.val b.rad⟩ := ⟨rfl, rfl, rfl⟩

theorem rounded_value (r : rounded.Rounded) : rounded.Rounded.impl.value r = ok r.value := rfl

/-- **One answer:** two balls with the same middle and the same radius have the same parts, also with different digit sizes. -/
theorem one_ball (H' : Facts ops) {a b : ball.Ball} (ha : Fine H a) (hb : Fine H' b) (h : disc H a = disc H' b) :
    H.val a.mid.mant = H'.val b.mid.mant ∧ a.mid.exp = b.mid.exp ∧ a.rad = b.rad := by
  have h1 : value H a.mid = value H' b.mid := congrArg Disc.mid h
  have h2 : Radii.val a.rad = Radii.val b.rad := congrArg Disc.rad h
  obtain ⟨m, e⟩ := one_answer H H' ha.1 hb.1 h1
  exact ⟨m, e, one_radius ha.2.1 hb.2.1 h2⟩

/-! ### Written by `#[derive(…)]`: copying, and `==` -/

theorem radius_clone (r : radius.Radius) : radius.Radius.Insts.CoreCloneClone.clone r = ok r := rfl

theorem ball_clone {b : ball.Ball} (hb : Fine H b) : ball.Ball.Insts.CoreCloneClone.clone b = ok b := by
  unfold ball.Ball.Insts.CoreCloneClone.clone
  rw [Dyadics.clone_spec H hb.1.fine]
  refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
  exact Aeneas.Std.bind_tc_ok _ _

theorem rounded_clone {r : rounded.Rounded} (hr : Good H r.value) : rounded.Rounded.Insts.CoreCloneClone.clone r = ok r := by
  unfold rounded.Rounded.Insts.CoreCloneClone.clone
  rw [Dyadics.clone_spec H hr.fine]
  exact Aeneas.Std.bind_tc_ok _ _

/-- `==` on balls: the same middle and the same radius. -/
theorem ball_eq_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) :
    ball.Ball.Insts.CoreCmpPartialEqBall.eq a b ⦃ e => e = true ↔ disc H a = disc H b ⦄ := by
  unfold ball.Ball.Insts.CoreCmpPartialEqBall.eq
  rw [Dyadics.eq_spec H ha.1 hb.1, bind_ok]
  have key : disc H a = disc H b ↔ value H a.mid = value H b.mid ∧ Radii.val a.rad = Radii.val b.rad :=
    ⟨fun h => ⟨congrArg Disc.mid h, congrArg Disc.rad h⟩, fun h => by unfold disc; rw [h.1, h.2]⟩
  rw [key]
  split
  · next h =>
    have h := of_decide_eq_true h
    apply WP.spec_mono (radius_eq_spec ha.2.1 hb.2.1)
    intro e he; rw [he]; simp [h]
  · next h =>
    have h : ¬ value H a.mid = value H b.mid := fun h' => h (decide_eq_true h')
    rw [WP.spec_ok]; simp [h]

/-- `==` on rounded numbers compares the numbers themselves. -/
theorem rounded_eq_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) :
    rounded.Rounded.Insts.CoreCmpPartialEqRounded.eq a b = ok (decide (value H a.value = value H b.value)) :=
  Dyadics.eq_spec H ha hb

end Balls
