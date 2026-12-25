-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The quotient of two balls: refused exactly when the divisor's ball contains 0 or something is out of range, and otherwise
the ball of the reference. Every step of its radius stays in range, which is what most of this file is about. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.BallSize
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Balls

variable (H : Facts ops)

theorem pair_value (r : radius.Radius) : (pair r).value = Radii.val r := by
  unfold Radii.val Num.value pair; push_cast; rfl

/-! ### The conditions -/

theorem quotient_fits_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) :
    ball.Ball.quotient_radius_fits a b ⦃ f => f = true ↔ QuotientFits (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) ⦄ := by
  unfold ball.Ball.quotient_radius_fits dyadic.Dyadic.exponent radius.Radius.exponent dyadic.Dyadic.is_zero
  have ea := ha.1.exp_lt; have eb := hb.1.exp_lt; have lb := hb.1.bits_le
  rw [radius_zero, bind_ok]
  -- The lowest exponent.
  have hleast : (if decide (b.rad.mant.val = 0) = true then ok b.mid.exp else ball.lower b.mid.exp b.rad.exp : Result I64)
      ⦃ l => l.val = least (num H b.mid) (pair b.rad) ∧ -2^62 < l.val ∧ l.val < 2^62 ⦄ := by
    unfold least
    split
    · next h =>
      have h0 : b.rad.mant.val = 0 := by simpa using h
      rw [WP.spec_ok, ite_eq_left (pair_zero.mpr h0)]; exact ⟨rfl, eb⟩
    · next h =>
      have h0 : b.rad.mant.val ≠ 0 := by simpa using h
      have hr := hb.2.2 h0
      rw [ite_eq_right (mt pair_zero.mp h0)]
      show ball.lower b.mid.exp b.rad.exp ⦃ l => l.val = min b.mid.exp.val b.rad.exp.val ∧ -2^62 < l.val ∧ l.val < 2^62 ⦄
      unfold ball.lower
      split
      · next h => have h := (IScalar.le_equiv _ _).mp h; rw [WP.spec_ok]; omega
      · next h => have h : ¬ b.mid.exp.val ≤ b.rad.exp.val := fun h' => h ((IScalar.le_equiv _ _).mpr h'); rw [WP.spec_ok]; omega
  obtain ⟨l, hl, l1, l2, l3⟩ := of_spec hleast
  obtain ⟨t, ht, htv⟩ := of_spec (top_spec H hb.1)
  have hm : most (num H b.mid) = b.mid.exp.val + bits (H.val b.mid.mant) + 1 := rfl
  have no : ¬ QuotientFits (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) → ok false ⦃ f => f = true ↔
      QuotientFits (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) ⦄ := by
    intro h; rw [WP.spec_ok]; simp [h]
  have yes : QuotientFits (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) → ok true ⦃ f => f = true ↔
      QuotientFits (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) ⦄ := by
    intro h; rw [WP.spec_ok]; simp [h]
  simp only [hl, bind_ok, ht]
  step as ⟨q, hq⟩
  have hq : q.val = most (num H b.mid) := by omega
  step with (in_range_spec l) as ⟨c1, h1⟩
  rw [l1] at h1
  split
  swap
  · next h => exact no (fun hc => h (h1.mpr hc.1))
  next h =>
  have h1 := h1.mp h
  have h1' := h1; unfold Inside at h1'
  step with (in_range_spec q) as ⟨c2, h2⟩
  rw [hq] at h2
  split
  swap
  · next h => exact no (fun hc => h (h2.mpr hc.2.1))
  next h =>
  have h2 := h2.mp h
  have h2' := h2; unfold Inside at h2'
  step as ⟨n1, hn1⟩
  step with (radius_fits_spec ha.2 (k := n1) (by omega)) as ⟨c3, h3⟩
  rw [show n1.val = -least (num H b.mid) (pair b.rad) by omega] at h3
  split
  swap
  · next h => exact no (fun hc => h (h3.mpr hc.2.2.1))
  next h =>
  have h3 := h3.mp h
  step as ⟨n2, hn2⟩
  step with (radius_fits_spec ha.2 (k := n2) (by omega)) as ⟨c4, h4⟩
  rw [show n2.val = -most (num H b.mid) by omega] at h4
  split
  swap
  · next h => exact no (fun hc => h (h4.mpr hc.2.2.2.1))
  next h =>
  have h4 := h4.mp h
  step with (is_zero_spec H ha.1.fine) as ⟨z, hz⟩
  split
  · next h =>
    have a0 : (num H a.mid).m = 0 := by rw [hz] at h; exact of_decide_eq_true h
    exact yes ⟨h1, h2, h3, h4, fun h => absurd a0 h⟩
  next h =>
  have a0 : (num H a.mid).m ≠ 0 := by rw [hz] at h; exact fun h' => h (decide_eq_true h')
  split
  · next h =>
    have s0 : b.rad.mant.val = 0 := by simpa using h
    exact yes ⟨h1, h2, h3, h4, fun _ h => absurd (pair_zero.mpr s0) h⟩
  next h =>
  have s0 : b.rad.mant.val ≠ 0 := by simpa using h
  have s0' : (pair b.rad).m ≠ 0 := mt pair_zero.mp s0
  have hs := hb.2.2 s0
  have e1 : (num H a.mid).e = a.mid.exp.val := rfl
  have e2 : (num H b.mid).e = b.mid.exp.val := rfl
  have e3 : (pair b.rad).e = b.rad.exp.val := rfl
  step as ⟨u, hu⟩
  step with (in_range_spec u) as ⟨c5, h5⟩
  rw [show u.val = (num H a.mid).e - (num H b.mid).e by omega] at h5
  split
  swap
  · next h => exact no (fun hc => h (h5.mpr (hc.2.2.2.2 a0 s0').1))
  next h =>
  have h5 := h5.mp h
  have h5' := h5; unfold Inside at h5'
  step as ⟨v, hv⟩
  step with (in_range_spec v) as ⟨c6, h6⟩
  rw [show v.val = (pair b.rad).e + ((num H a.mid).e - (num H b.mid).e) by omega] at h6
  split
  swap
  · next h => exact no (fun hc => h (h6.mpr (hc.2.2.2.2 a0 s0').2.1))
  next h =>
  have h6 := h6.mp h
  have h6' := h6; unfold Inside at h6'
  step as ⟨w, hw⟩
  step with (in_range_spec w) as ⟨c7, h7⟩
  rw [show w.val = (pair b.rad).e + ((num H a.mid).e - (num H b.mid).e) - least (num H b.mid) (pair b.rad) by omega] at h7
  split
  swap
  · next h => exact no (fun hc => h (h7.mpr (hc.2.2.2.2 a0 s0').2.2.1))
  next h =>
  have h7 := h7.mp h
  step as ⟨x, hx⟩
  apply WP.spec_mono (in_range_spec x)
  intro c8 h8
  rw [h8, show x.val = (pair b.rad).e + ((num H a.mid).e - (num H b.mid).e) - most (num H b.mid) by omega]
  exact ⟨fun h => ⟨h1, h2, h3, h4, fun _ _ => ⟨h5, h6, h7, h⟩⟩, fun hc => (hc.2.2.2.2 a0 s0').2.2.2⟩

theorem div_small {x y : Num} {p : ℕ} : Small (roundedDivFee x y p) := by
  intro q hq
  obtain ⟨h1, h2, h3, h4⟩ := div_range (x := x) (y := y) (p := p) (by rw [hq]; simp)
  unfold roundedDivFee at hq
  split at hq
  · exact absurd hq (by simp)
  · split at hq
    · exact absurd hq (by simp)
    · cases hq; exact quotient_small (by unfold dividend; exact h3) (by have := h1.1; omega) h1.2

theorem div_cost_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Fees (ballDivFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val) (ball.Ball.div_cost a b p) := by
  apply fees_of_spec
  unfold ball.Ball.div_cost ballDivFee dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  step with (is_precision_spec p) as ⟨c1, h1⟩
  split
  swap
  · next h => rw [ite_eq_left (mt h1.mpr h), WP.spec_ok]; rfl
  next h =>
  rw [ite_eq_right (not_not.mpr (h1.mp h))]
  step with (exceeds_mid H hb) as ⟨c2, h2⟩
  have h2 : c2 = true ↔ (pair b.rad).value < |(num H b.mid).value| := by rw [pair_value]; exact h2
  split
  swap
  · next h => rw [ite_eq_left (mt h2.mpr h), WP.spec_ok]; rfl
  next h =>
  rw [ite_eq_right (not_not.mpr (h2.mp h))]
  step with (quotient_fits_spec H ha hb) as ⟨c3, h3⟩
  split
  swap
  · next h => rw [ite_eq_left (mt h3.mpr h), WP.spec_ok]; rfl
  next h =>
  rw [ite_eq_right (not_not.mpr (h3.mp h))]
  exact spec_of_fees (with_fixed (quotient_cost_spec H ha.1 hb.1 p) div_small)

/-! ### The radius -/

/-- A power of two below the difference of two sizes that are multiples of it. -/
theorem gap_ge {m k L e f : ℤ} (he : L ≤ e) (hf : k = 0 ∨ L ≤ f) (h : (k:ℚ) * 2^f < |(m:ℚ) * 2^e|) :
    (2:ℚ)^L ≤ |(m:ℚ) * 2^e| - k * 2^f := by
  have two : (2:ℚ) ≠ 0 := by norm_num
  have hp := Rounding.two_pos L
  have grid : ∀ (n g : ℤ), L ≤ g → (n:ℚ) * 2^g = ((n * 2^(g - L).toNat : ℤ) : ℚ) * 2^L := by
    intro n g hg
    push_cast
    rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ two, Int.toNat_of_nonneg (by omega)]
    congr 2; ring
  have e1 : |(m:ℚ) * 2^e| = ((|m * 2^(e - L).toNat| : ℤ) : ℚ) * 2^L := by
    rw [grid m e he, abs_mul, abs_of_pos hp]; push_cast; rfl
  obtain ⟨c, hc⟩ : ∃ c : ℤ, (k:ℚ) * 2^f = c * 2^L := by
    rcases hf with h0 | hf
    · exact ⟨0, by rw [h0]; simp⟩
    · exact ⟨_, grid k f hf⟩
  rw [e1, hc] at h ⊢
  have h1 := lt_of_mul_lt_mul_right h hp.le
  have h2 : c < |m * 2^(e - L).toNat| := by exact_mod_cast h1
  have h3 : (1:ℚ) ≤ ((|m * 2^(e - L).toNat| : ℤ) : ℚ) - c := by exact_mod_cast (show (1:ℤ) ≤ |m * 2^(e - L).toNat| - c by omega)
  rw [← sub_mul]
  calc (2:ℚ)^L = 1 * 2^L := (one_mul _).symm
    _ ≤ _ := mul_le_mul_of_nonneg_right h3 hp.le

/-- A radius that came out of `Up` is not 0 only if what was rounded is not. -/
theorem up_ne {q : ℚ} {e : ℤ} {r : radius.Radius} (h : Radii.Up q e r) (h0 : r.mant.val ≠ 0) : q ≠ 0 := by
  rintro rfl
  rcases h.2.1 with ⟨_, h'⟩ | ⟨h', _⟩
  · exact h0 (Radii.val_zero_iff.mp h')
  · exact h' rfl

/-- **The radius of a quotient:** the program computes the reference's `divRad`, and every step stays in range. -/
theorem div_radius {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (h0 : (disc H b).rad < |(disc H b).mid|)
    (hq : QuotientFits (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad)) (b0 : H.val b.mid.mant ≠ 0)
    (hbits : bits (H.val b.mid.mant) ≤ 2^28) (hr : H.val a.mid.mant ≠ 0 → Inside (a.mid.exp.val - b.mid.exp.val)) :
    ∃ D ex A Q P S l R, radius.size b.mid.mant b.mid.exp round.Way.Down = ok (D, ex) ∧ radius.above a.mid = ok A ∧
      radius.Radius.div_up A D = ok Q ∧ radius.Radius.mul_up Q b.rad = ok P ∧ radius.Radius.add_up a.rad P = ok S ∧
      ball.Ball.least_size b = ok l ∧ radius.Radius.div_up S l = ok R ∧
      Radii.Fine R ∧ Radii.val R = divRad (disc H a) (disc H b) ∧ Kept R := by
  have ea := ha.1.exp_lt; have eb := hb.1.exp_lt; have la := ha.1.bits_le
  have pb := bits_pos b0
  obtain ⟨q1, q2, q3, q4, q5⟩ := hq
  have hT : most (num H b.mid) = b.mid.exp.val + bits (H.val b.mid.mant) + 1 := rfl
  have hL : least (num H b.mid) (pair b.rad) = if (pair b.rad).m = 0 then b.mid.exp.val else min b.mid.exp.val b.rad.exp.val := rfl
  set T := most (num H b.mid)
  set L := least (num H b.mid) (pair b.rad)
  have hLe : L ≤ b.mid.exp.val := by rw [hL]; split <;> omega
  have hLs : b.rad.mant.val ≠ 0 → L ≤ b.rad.exp.val := fun s0 => by rw [hL, ite_eq_right (mt pair_zero.mp s0)]; omega
  unfold Inside at q1 q2
  have hra : a.rad.mant.val ≠ 0 → Inside (a.rad.exp.val + -L) ∧ Inside (a.rad.exp.val + -T) := fun r0 =>
    ⟨q3 (mt pair_zero.mp r0), q4 (mt pair_zero.mp r0)⟩
  have hpart : H.val a.mid.mant ≠ 0 → b.rad.mant.val ≠ 0 → Inside (b.rad.exp.val + (a.mid.exp.val - b.mid.exp.val)) ∧
      Inside (b.rad.exp.val + (a.mid.exp.val - b.mid.exp.val) - L) ∧ Inside (b.rad.exp.val + (a.mid.exp.val - b.mid.exp.val) - T) :=
    fun a0 s0 => by have := q5 a0 (mt pair_zero.mp s0); exact ⟨this.2.1, this.2.2.1, this.2.2.2⟩
  -- The divisor, rounded down.
  have bv0 : value H b.mid ≠ 0 := (value_lt H b0).2
  have btop : top |value H b.mid| = T - 1 := by rw [(value_top H bv0).2]; omega
  obtain ⟨⟨D, ex⟩, hD, D1, D2, _⟩ := of_spec (Radii.size_spec H hb.1.fine (by omega) (e := b.mid.exp) (fun _ => by omega) .Down)
  change Radii.Fine D at D1; change IsRnd .down 30 |value H b.mid| (Radii.val D) at D2
  have D0 : D.mant.val ≠ 0 := fun h => D2.ne_zero (by norm_num) (abs_ne_zero.mpr bv0) (Radii.val_zero_iff.mpr h)
  have Db : Radii.Between (T - 31) (T - 30) D := Radii.between_of_top D1 D2 (fun _ => by rw [btop]; omega)
  have Db := Db D0
  -- |a|, rounded up.
  obtain ⟨A, hA, A1, A2, A3, A4⟩ := of_spec (above_between H ha.1)
  -- Their quotient.
  have AD : A.mant.val ≠ 0 → a.mid.exp.val - b.mid.exp.val - 2^28 - 10 ≤ A.exp.val - D.exp.val ∧
      A.exp.val - D.exp.val ≤ a.mid.exp.val - b.mid.exp.val + 2^28 + 30 := fun A0 => by have := A4 A0; omega
  obtain ⟨Q, hQ, Q1⟩ := of_spec (Radii.div_up_spec A1 D1 D0 (fun A0 => by
    have := AD A0; have h1 := hr (A3 A0); unfold Inside at h1; omega))
  have Qe : Q.mant.val ≠ 0 → H.val a.mid.mant ≠ 0 ∧ a.mid.exp.val - b.mid.exp.val - 2^28 - 80 ≤ Q.exp.val ∧
      Q.exp.val ≤ a.mid.exp.val - b.mid.exp.val + 2^28 + 40 := by
    intro Q0
    have A0 : A.mant.val ≠ 0 := fun h => up_ne Q1 Q0 (by rw [Radii.val_zero_iff.mpr h, zero_div])
    have := AD A0; have := Q1.2.2.resolve_left Q0
    exact ⟨A3 A0, by omega, by omega⟩
  -- The divisor's radius times that quotient.
  have sz : b.rad.mant.val = 0 → b.rad.exp.val = 0 := fun h => by rcases hb.2.1 with h' | h'; exacts [h'.2, absurd h (by omega)]
  have Qz : Q.mant.val = 0 → Q.exp.val = 0 := fun h => by rcases Q1.1 with h' | h'; exacts [h'.2, absurd h (by omega)]
  have hsum : -2^62 - 2^32 < Q.exp.val + b.rad.exp.val ∧ Q.exp.val + b.rad.exp.val < 2^62 + 2^32 := by
    by_cases Q0 : Q.mant.val = 0
    · have := Qz Q0
      by_cases s0 : b.rad.mant.val = 0
      · have := sz s0; omega
      · have := hb.2.2 s0; omega
    · obtain ⟨a0, h1, h2⟩ := Qe Q0
      by_cases s0 : b.rad.mant.val = 0
      · have := sz s0; have h3 := hr a0; unfold Inside at h3; omega
      · have h3 := (hpart a0 s0).1; unfold Inside at h3; omega
  obtain ⟨P, hP, P1⟩ := of_spec (Radii.mul_up_spec Q1.1 hb.2.1 hsum)
  have Pb : Radii.Between (-2^62 + 2^30 + T - 2^28 - 120) (2^62 - 2^30 + L + 2^28 + 80) P := by
    intro P0
    have hne := up_ne P1 P0
    have Q0 : Q.mant.val ≠ 0 := fun h => hne (by rw [Radii.val_zero_iff.mpr h, zero_mul])
    have s0 : b.rad.mant.val ≠ 0 := fun h => hne (by rw [Radii.val_zero_iff.mpr h, mul_zero])
    obtain ⟨a0, h1, h2⟩ := Qe Q0
    obtain ⟨_, h4, h5⟩ := hpart a0 s0
    unfold Inside at h4 h5
    have := P1.2.2.resolve_left P0; omega
  -- The two parts together.
  have Rb : Radii.Between (-2^62 + 2^30 + T - 2^28 - 120) (2^62 - 2^30 + L + 2^28 + 80) a.rad := by
    intro r0
    obtain ⟨h4, h5⟩ := hra r0
    unfold Inside at h4 h5; omega
  have LT : L + 2 ≤ T := by omega
  have Pn : Radii.Near P := by
    intro P0
    have hne := up_ne P1 P0
    have Q0 : Q.mant.val ≠ 0 := fun h => hne (by rw [Radii.val_zero_iff.mpr h, zero_mul])
    have s0 : b.rad.mant.val ≠ 0 := fun h => hne (by rw [Radii.val_zero_iff.mpr h, mul_zero])
    obtain ⟨a0, h1, h2⟩ := Qe Q0
    have h3 := (hpart a0 s0).1; unfold Inside at h3
    have := P1.2.2.resolve_left P0; omega
  obtain ⟨S, hS, S1, S2, S3⟩ := of_spec (Radii.add_up_spec ha.2.1 P1.1 ha.2.near Pn
    (fun r0 P0 => by have := Rb r0; have := Pb P0; rw [abs_lt]; omega))
  have Sb := S3 _ _ Rb Pb
  -- The least size of a number in the divisor's ball.
  have hs0 : 0 ≤ Radii.val b.rad := Radii.val_nonneg _
  have h0' : Radii.val b.rad < |value H b.mid| := h0
  have stop : b.rad.mant.val ≠ 0 → b.rad.exp.val + 30 ≤ T - 1 := by
    intro s0
    have hp := Radii.val_pos s0
    have := top_mono hp.ne' (r := value H b.mid) (by rw [abs_of_pos hp]; exact h0'.le)
    rw [Radii.val_top hb.2.1 s0] at this
    have e : top (value H b.mid) = top |value H b.mid| := by unfold top; rw [abs_abs]
    rw [e, btop] at this; exact this
  obtain ⟨d, hd, d1, d2, d3⟩ := of_spec (to_short_spec H hb.2)
  have dtop : H.val d.mant ≠ 0 → b.rad.mant.val ≠ 0 ∧ d.exp.val + bits (H.val d.mant) = b.rad.exp.val + 30 := by
    intro d0
    have s0 : b.rad.mant.val ≠ 0 := by
      intro h; have := (value_lt H d0).2; rw [d2, Radii.val_zero_iff.mpr h] at this; exact this rfl
    refine ⟨s0, ?_⟩
    have h1 : top (value H d) = d.exp.val + bits (H.val d.mant) := top_int d0 d.exp.val
    rw [d2, Radii.val_top hb.2.1 s0] at h1; omega
  have dexp : H.val d.mant ≠ 0 → b.rad.exp.val ≤ d.exp.val := by
    intro d0
    have h1 := (dtop d0).2
    have : bits (H.val d.mant) ≤ 30 := by
      apply Short.bits_le (by norm_num) (d1.odd d0) (e := d.exp.val)
      have := Radii.val_short hb.2.1
      rw [← d2] at this; exact this
    omega
  have cb : Central (num H b.mid) := fun _ => by
    show Inside (b.mid.exp.val + bits (H.val b.mid.mant)); unfold Inside; omega
  have cd : Central (pair b.rad).short := by
    rw [← d3]; intro d0
    obtain ⟨s0, h1⟩ := dtop d0
    have := stop s0; have := hLs s0
    show Inside (d.exp.val + bits (H.val d.mant)); unfold Inside; omega
  have hfit : SumFits (num H b.mid) (pair b.rad).short 30 := by
    rw [← d3]; intro _ d0 hf
    obtain ⟨s0, h1⟩ := dtop d0
    have h2 := stop s0; have h3 := dexp d0
    have hge : (num H b.mid).e + bits (num H b.mid).m ≥ (num H d).e + bits (num H d).m := by
      show b.mid.exp.val + (bits (H.val b.mid.mant) : ℤ) ≥ d.exp.val + bits (H.val d.mant); omega
    rw [ite_eq_left hge] at hf
    have hf : ¬ (d.exp.val + bits (H.val d.mant) ≤ min b.mid.exp.val (b.mid.exp.val + bits (H.val b.mid.mant) - 30 - 2)) := hf
    show max (b.mid.exp.val + bits (H.val b.mid.mant)) (d.exp.val + bits (H.val d.mant)) - min b.mid.exp.val d.exp.val + 1 ≤ 2^28 + 2^10
    omega
  obtain ⟨l, hl, l1, l2⟩ := of_spec (least_size_spec H hb h0 cb cd hfit)
  have hgap : 0 < |value H b.mid| - Radii.val b.rad := by linarith
  have l0 : l.mant.val ≠ 0 := fun h => l2.ne_zero (by norm_num) hgap.ne' (Radii.val_zero_iff.mpr h)
  have ltop : L + 1 ≤ top (|value H b.mid| - Radii.val b.rad) ∧ top (|value H b.mid| - Radii.val b.rad) ≤ T - 1 := by
    constructor
    · have h1 : (2:ℚ)^L ≤ |value H b.mid| - Radii.val b.rad :=
        gap_ge (m := H.val b.mid.mant) (k := (b.rad.mant.val : ℤ)) (e := b.mid.exp.val) (f := b.rad.exp.val) hLe
          (by by_cases s0 : b.rad.mant.val = 0
              · left; exact_mod_cast s0
              · right; exact hLs s0) h0'
      have h2 := (top_spec hgap.ne').2
      rw [abs_of_pos hgap] at h2
      have := (zpow_lt_zpow_iff_right₀ (by norm_num : (1:ℚ) < 2)).mp (lt_of_le_of_lt h1 h2)
      omega
    · have := top_mono hgap.ne' (r := |value H b.mid|) (by rw [abs_of_pos hgap, abs_abs]; linarith)
      rw [btop] at this; exact this
  have lb : Radii.Between (L - 29) (T - 30) l := Radii.between_of_top l1.1 l2 (fun _ => by
    have := ltop
    show L - 29 + 30 ≤ top (|value H b.mid| - Radii.val b.rad) ∧ top (|value H b.mid| - Radii.val b.rad) ≤ T - 30 + 29
    omega)
  have lb := lb l0
  -- The last quotient.
  obtain ⟨R, hR, R1⟩ := of_spec (Radii.div_up_spec S1 l1.1 l0 (fun S0 => by have := Sb S0; omega))
  refine ⟨D, ex, A, Q, P, S, l, R, hD, hA, hQ, hP, hS, hl, hR, R1.1, ?_, fun R0 => ?_⟩
  · rw [rnd_eq R1.2.1, rnd_eq S2, rnd_eq l2, rnd_eq P1.2.1, rnd_eq Q1.2.1, A2, rnd_eq D2]; rfl
  · have S0 : S.mant.val ≠ 0 := fun h => up_ne R1 R0 (by rw [Radii.val_zero_iff.mpr h, zero_div])
    have := Sb S0; have := R1.2.2.resolve_left R0; omega

section
variable {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M)

/-- **`Ball::div`** gives the ball of the quotient, so u / v is in it for every u in `a` and v in `b` (`div_inside`).
`ZeroDivisor` exactly when the ball `b` contains 0. -/
theorem div_spec {a b : ball.Ball} (ha : Fine H a) (hb : Fine H b) (p : U64) :
    Charged I m (ballDivFee (num H a.mid) (pair a.rad) (num H b.mid) (pair b.rad) p.val)
      (Is H (divDisc p.val (disc H a) (disc H b))) (ball.Ball.div I a b p m) := by
  refine charged I m (div_cost_spec H ha hb p) fun hf => ?_
  unfold ballDivFee at hf
  split at hf
  · exact absurd rfl (hf _)
  split at hf
  · exact absurd rfl (hf _)
  next hz =>
  split at hf
  · exact absurd rfl (hf _)
  next hq =>
  have h0 : (disc H b).rad < |(disc H b).mid| := by
    have := not_not.mp hz; rw [pair_value] at this; exact this
  have hq := not_not.mp hq
  obtain ⟨hp, b0, hs, hr⟩ := div_range (unfixed hf)
  obtain ⟨x, hx, xr⟩ := of_spec (quotient_ready H ha.1 hb.1 b0 hp hs hr)
  obtain ⟨D, ex, A, Q, P, S, l, R, hD, hA, hQ, hP, hS, hl, hR, R1, R2, R3⟩ := div_radius H ha hb h0 hq b0 hb.1.bits_le hr
  obtain ⟨c, hc, c1, c2⟩ := of_spec (around_spec H hp xr R1 R3)
  have hexact : a.rad.mant.val = 0 → b.rad.mant.val = 0 → ∃ c, ball.around x radius.Radius.ZERO p = ok c ∧
      Is H (divDisc p.val (disc H a) (disc H b)) c := by
    intro r0 s0
    obtain ⟨c, hc, c1, c2⟩ := of_spec (around_spec H hp xr stored_zero.1 (fun h0 => absurd (Radii.val_zero_iff.mp Radii.zero_fine.2) h0))
    refine ⟨c, hc, c1, ?_⟩
    rw [c2, Radii.zero_fine.2]; unfold divDisc
    have : divRad (disc H a) (disc H b) = 0 := by
      unfold divRad disc; dsimp only
      rw [Radii.val_zero_iff.mpr r0, Radii.val_zero_iff.mpr s0]
      simp [up30_zero]
    rw [this]; rfl
  by_cases h : a.rad.mant.val = 0 ∧ b.rad.mant.val = 0
  · obtain ⟨c, hc, h1⟩ := hexact h.1 h.2
    exact ⟨c, h1, fun m' => by simp only [hx, bind_ok, radius_zero, h.1, h.2, decide_true, ↓reduceIte, hc]⟩
  · refine ⟨c, ⟨c1, by rw [c2, R2]; rfl⟩, fun m' => ?_⟩
    -- The general case, for both orders in which the program asks.
    have tail : (do
        let (divisor, _) ← radius.size b.mid.mant b.mid.exp round.Way.Down
        let r2 ← radius.above a.mid
        let ratio ← radius.Radius.div_up r2 divisor
        let r3 ← radius.Radius.mul_up ratio b.rad
        let spread ← radius.Radius.add_up a.rad r3
        let r4 ← ball.Ball.least_size b
        let r5 ← radius.Radius.div_up spread r4
        let b1 ← ball.around x r5 p
        ok (core.result.Result.Ok b1, m') : Result (core.result.Result ball.Ball meter.Refusal × M)) = ok (.Ok c, m') := by
      rw [hD]
      refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
      change (do
        let r2 ← radius.above a.mid
        let ratio ← radius.Radius.div_up r2 D
        let r3 ← radius.Radius.mul_up ratio b.rad
        let spread ← radius.Radius.add_up a.rad r3
        let r4 ← ball.Ball.least_size b
        let r5 ← radius.Radius.div_up spread r4
        let b1 ← ball.around x r5 p
        ok (core.result.Result.Ok b1, m')) = _
      rw [hA]; refine (Aeneas.Std.bind_tc_ok _ _).trans ?_; beta_reduce
      rw [hQ]; refine (Aeneas.Std.bind_tc_ok _ _).trans ?_; beta_reduce
      rw [hP]; refine (Aeneas.Std.bind_tc_ok _ _).trans ?_; beta_reduce
      rw [hS]; refine (Aeneas.Std.bind_tc_ok _ _).trans ?_; beta_reduce
      rw [hl]; refine (Aeneas.Std.bind_tc_ok _ _).trans ?_; beta_reduce
      rw [hR]; refine (Aeneas.Std.bind_tc_ok _ _).trans ?_; beta_reduce
      rw [hc]; exact Aeneas.Std.bind_tc_ok _ _
    simp only [hx, bind_ok, radius_zero, dyadic.Dyadic.mantissa, dyadic.Dyadic.exponent]
    by_cases r0 : a.rad.mant.val = 0
    · have s0 : b.rad.mant.val ≠ 0 := fun h' => h ⟨r0, h'⟩
      simp only [r0, s0, decide_true, decide_false, Bool.false_eq_true, ↓reduceIte]
      exact tail
    · simp only [r0, decide_false, Bool.false_eq_true, ↓reduceIte]
      exact tail

end

end Balls
