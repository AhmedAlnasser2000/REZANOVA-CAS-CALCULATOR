-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The radii of a long sum in whole units (`Radius::units` in `crates/rezanova-numerics/src/radius.rs` and `spread` in
`src/sum.rs`): every part |a|·s, r·s and |b|·r is rounded up to a multiple of 2^unit, and has at most 35 bits. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumSizes
import Proofs.BallOps
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding

set_option maxRecDepth 8192

namespace Sums

/-- (m − 1) / 2^k + 1 is m / 2^k rounded up. -/
theorem ceil_shift {m k : ℕ} (hm : 0 < m) : ⌈(m : ℚ) / 2^k⌉ = (((m - 1) / 2^k + 1 : ℕ) : ℤ) := by
  have hp : 0 < 2^k := by positivity
  have hq : (0:ℚ) < 2^k := by positivity
  rw [Int.ceil_eq_iff]
  set q := (m - 1) / 2^k
  have h1 : q * 2^k ≤ m - 1 := Nat.div_mul_le_self _ _
  have h2 : m - 1 < (q + 1) * 2^k := by rw [mul_comm]; exact Nat.lt_mul_div_succ _ hp
  constructor
  · rw [lt_div_iff₀ hq]
    have : q * 2^k < m := by omega
    push_cast; rw [add_sub_cancel_right]; exact_mod_cast this
  · rw [div_le_iff₀ hq]
    have : m ≤ (q + 1) * 2^k := by omega
    exact_mod_cast this

/-- **`units`:** the product of two radii in units of 2^unit, rounded up. -/
theorem units_spec {r s : radius.Radius} (hr : Radii.Fine r) (hs : Radii.Fine s) {unit : I64} (hu : -2^62 ≤ unit.val ∧ unit.val ≤ 2^62)
    (h : Radii.val r * Radii.val s ≤ 2^(unit.val + 35)) :
    radius.Radius.units r s unit ⦃ n => (n.val : ℤ) = Exact.units (Radii.val r) (Radii.val s) unit.val ∧ n.val ≤ 2^35 ⦄ := by
  unfold radius.Radius.units
  have hz : ∀ x y : ℚ, x * y = 0 → Exact.units x y unit.val = 0 := by intro x y h; unfold Exact.units; rw [h, zero_div, Int.ceil_zero]
  by_cases r0 : r.mant.val = 0
  · rw [ite_eq_left (mant_zero.mpr r0), WP.spec_ok, hz _ _ (by rw [Radii.val_zero_iff.mpr r0, zero_mul])]; simp
  rw [ite_eq_right (mt mant_zero.mp r0)]
  by_cases s0 : s.mant.val = 0
  · rw [ite_eq_left (mant_zero.mpr s0), WP.spec_ok, hz _ _ (by rw [Radii.val_zero_iff.mpr s0, mul_zero])]; simp
  rw [ite_eq_right (mt mant_zero.mp s0)]
  obtain ⟨r1, r2⟩ : 2^29 ≤ r.mant.val ∧ r.mant.val < 2^30 := by rcases hr with h | h; exact absurd h.1 r0; exact h
  obtain ⟨s1, s2⟩ : 2^29 ≤ s.mant.val ∧ s.mant.val < 2^30 := by rcases hs with h | h; exact absurd h.1 s0; exact h
  set m := r.mant.val * s.mant.val with hm
  have m1 : 2^58 ≤ m := by calc 2^58 = 2^29 * 2^29 := by norm_num
      _ ≤ m := Nat.mul_le_mul r1 s1
  have m2 : m < 2^60 := by calc m < 2^30 * 2^30 := Nat.mul_lt_mul'' r2 s2
      _ = 2^60 := by norm_num
  set e := r.exp.val + s.exp.val with he
  have hv : Radii.val r * Radii.val s = (m : ℚ) * 2^e := by
    unfold Radii.val; rw [hm, he, zpow_add₀ (by norm_num)]; push_cast; ring
  rw [hv] at h
  have hq : Exact.units (Radii.val r) (Radii.val s) unit.val = ⌈(m : ℚ) * 2^e / 2^unit.val⌉ := by unfold Exact.units; rw [hv]
  rw [hq]
  -- The product ends at least 23 places below the unit's 35th.
  have h58 : e + 58 ≤ unit.val + 35 := by
    have : (2:ℚ)^(e + 58) ≤ 2^(unit.val + 35) := by
      refine le_trans ?_ h
      rw [zpow_add₀ (by norm_num), mul_comm]
      refine mul_le_mul_of_nonneg_right ?_ (two_pos e).le
      exact_mod_cast m1
    exact (zpow_le_zpow_iff_right₀ (by norm_num)).mp this
  have hsat := saturating_val r.exp s.exp
  rw [← he] at hsat
  simp only [lift, bind_ok]
  generalize core.num.I64.saturating_add r.exp s.exp = ex at hsat ⊢
  step as ⟨i, hi⟩
  have hexp : ex.val < i.val ↔ e < unit.val - 63 := by omega
  split
  · next hlt =>
    have hlt := hexp.mp ((IScalar.lt_equiv _ _).mp hlt)
    rw [WP.spec_ok]
    have : ⌈(m : ℚ) * 2^e / 2^unit.val⌉ = 1 := by
      rw [Int.ceil_eq_iff]
      constructor
      · have : (0:ℚ) < (m : ℚ) * 2^e / 2^unit.val := div_pos (mul_pos (by exact_mod_cast (by omega : 0 < m)) (two_pos e)) (two_pos _)
        simpa using this
      · rw [div_le_iff₀ (two_pos _)]
        calc (m : ℚ) * 2^e ≤ 2^(60:ℤ) * 2^e := mul_le_mul_of_nonneg_right (by exact_mod_cast m2.le) (two_pos e).le
          _ = 2^(60 + e) := (zpow_add₀ (by norm_num) _ _).symm
          _ ≤ 2^unit.val := zpow_le_zpow_right₀ (by norm_num) (by omega)
          _ = _ := by simp
    rw [this]; simp
  · next hlt =>
    have hlt : ¬ e < unit.val - 63 := fun h' => hlt ((IScalar.lt_equiv _ _).mpr (hexp.mpr h'))
    have hex : ex.val = e := by omega
    step as ⟨pr, hpr⟩
    step as ⟨i3, hi3⟩
    step as ⟨i4, hi4⟩
    have hcast : (IScalar.hcast .U32 i4).val = (unit.val - e).toNat := by
      have : ((IScalar.hcast .U32 i4).val : ℤ) = i4.val := by rw [IScalar.hcast_val_eq]; simp; omega
      omega
    set k := (unit.val - e).toNat with hk
    have hk1 : k ≤ 63 ∧ 23 ≤ k := by omega
    simp only [core.convert.num.FromU64U32.from_val_eq] at hpr
    have hpm : pr.val = m := by rw [hpr]
    have hi3 : i3.val = m - 1 := by omega
    step as ⟨i6, hi6⟩
    have hi6 : i6.val = (m - 1) / 2^k := by rw [hi6, hcast, hi3, Nat.shiftRight_eq_div_pow]
    have hsmall : (m - 1) / 2^k < 2^37 := by
      rw [Nat.div_lt_iff_lt_mul (by positivity)]
      calc m - 1 < 2^37 * 2^23 := by omega
        _ ≤ 2^37 * 2^k := Nat.mul_le_mul_left _ (Nat.pow_le_pow_right (by norm_num) hk1.2)
    step as ⟨n, hn⟩
    have e1 : (m : ℚ) * 2^e / 2^unit.val = (m : ℚ) / 2^k := by
      rw [show (2:ℚ)^unit.val = 2^k * 2^e by rw [← zpow_natCast, ← zpow_add₀ (by norm_num)]; congr 1; omega]
      rw [mul_div_mul_right _ _ (two_pos e).ne']
    have hceil : ⌈(m : ℚ) * 2^e / 2^unit.val⌉ = (n.val : ℤ) := by rw [e1, ceil_shift (by omega)]; congr 1; omega
    refine ⟨hceil.symm, ?_⟩
    have : ⌈(m : ℚ) * 2^e / 2^unit.val⌉ ≤ ((2^35 : ℕ) : ℤ) := by
      rw [Int.ceil_le, div_le_iff₀ (two_pos _)]
      refine h.trans (le_of_eq ?_)
      rw [zpow_add₀ (by norm_num), mul_comm]; push_cast; rfl
    rw [hceil] at this; exact_mod_cast this

/-! ### The parts of one product -/

/-- A size c that is not above the top of a number. -/
def Under (c : ℚ) (x : Num) : Prop := 0 ≤ c ∧ (x.m = 0 → c = 0) ∧ (x.m ≠ 0 → c ≤ 2^(x.e + bits x.m))

theorem Under.mul {c d : ℚ} {x y : Num} (hc : Under c x) (hd : Under d y) {E : ℤ} (h : topOf x + topOf y ≤ (E : WithBot ℤ)) : c * d ≤ 2^E := by
  by_cases x0 : x.m = 0
  · rw [hc.2.1 x0, zero_mul]; exact (two_pos E).le
  by_cases y0 : y.m = 0
  · rw [hd.2.1 y0, mul_zero]; exact (two_pos E).le
  unfold topOf at h
  rw [ite_eq_right x0, ite_eq_right y0, ← WithBot.coe_add, WithBot.coe_le_coe] at h
  calc c * d ≤ 2^(x.e + bits x.m) * 2^(y.e + bits y.m) := mul_le_mul (hc.2.2 x0) (hd.2.2 y0) hd.1 (two_pos _).le
    _ = 2^(x.e + bits x.m + (y.e + bits y.m)) := (zpow_add₀ (by norm_num) _ _).symm
    _ ≤ 2^E := zpow_le_zpow_right₀ (by norm_num) h

/-- Rounding up to 30 bits does not pass the top. -/
theorem under_up30 (x : Num) : Under (up30 |x.value|) x := by
  refine ⟨up30_nonneg (abs_nonneg _), fun h => by rw [show x.value = 0 by simp [Num.value, h], abs_zero]; exact up30_zero, fun h => ?_⟩
  have q0 : |x.value| ≠ 0 := abs_ne_zero.mpr (mt (value_zero_iff x).mp h)
  obtain ⟨n, hr, _, hn⟩ := (rnd_spec .up 30 |x.value|).units (by norm_num) q0
  have ht : top |x.value| = x.e + bits x.m := by unfold top; rw [abs_abs]; exact top_int h x.e
  have hle : (n : ℚ) ≤ 2^30 := by exact_mod_cast (le_abs_self n).trans hn
  unfold up30
  rw [hr, ht]
  calc (n : ℚ) * 2^(x.e + bits x.m - 30) ≤ 2^30 * 2^(x.e + bits x.m - 30) := mul_le_mul_of_nonneg_right hle (two_pos _).le
    _ = 2^(x.e + bits x.m) := by rw [← zpow_natCast, ← zpow_add₀ (by norm_num)]; congr 1; push_cast; ring

theorem under_radius (r : radius.Radius) : Under (Radii.val r) (pair r) := by
  refine ⟨Radii.val_nonneg r, fun h => Radii.val_zero_iff.mpr (pair_zero.mp h), fun h => ?_⟩
  have h1 := (value_between (x := pair r) h).2
  have h2 : (pair r).value = Radii.val r := by show ((r.mant.val : ℤ) : ℚ) * _ = (r.mant.val : ℚ) * _; push_cast; rfl
  rw [h2, abs_of_nonneg (Radii.val_nonneg r)] at h1
  exact h1.le

variable {H : Facts ops} {T : Type} {F : sum.Factor T}

/-- **`spread`:** the parts of the radius that one product gives. -/
theorem spread_spec (K : Kind H F) {x y : T} (hx : K.Fine x) (hy : K.Fine y) {unit : I64} (hu : -2^62 ≤ unit.val ∧ unit.val ≤ 2^62)
    (h : (K.term x y).spread ≤ ((unit.val + 35 : ℤ) : WithBot ℤ)) :
    sum.spread F x y unit ⦃ n => (n.val : ℤ) = (K.term x y).units unit.val ∧ n.val ≤ 3 * 2^35 ⦄ := by
  have gx := K.good hx; have gy := K.good hy; have rx := K.stored hx; have ry := K.stored hy
  unfold Term.spread at h
  rw [max_le_iff, max_le_iff] at h
  obtain ⟨⟨h1, h2⟩, h3⟩ := h
  have ux := under_up30 (num H (K.mid x)); have uy := under_up30 (num H (K.mid y))
  have ur := under_radius (K.rad x); have us := under_radius (K.rad y)
  have hr : (pair (K.rad x)).value = Radii.val (K.rad x) := by show ((_ : ℤ) : ℚ) * _ = _; push_cast; rfl
  have hs : (pair (K.rad y)).value = Radii.val (K.rad y) := by show ((_ : ℤ) : ℚ) * _ = _; push_cast; rfl
  have e : (K.term x y).units unit.val = Exact.units (up30 |value H (K.mid x)|) (Radii.val (K.rad y)) unit.val +
      Exact.units (Radii.val (K.rad x)) (Radii.val (K.rad y)) unit.val + Exact.units (up30 |value H (K.mid y)|) (Radii.val (K.rad x)) unit.val := by
    rw [← hr, ← hs]; rfl
  have hz : ∀ c : ℚ, Exact.units c 0 unit.val = 0 := by intro c; unfold Exact.units; rw [mul_zero, zero_div, Int.ceil_zero]
  rw [e]
  unfold sum.spread
  simp only [K.radius, K.middle, bind_ok, radius_zero]
  have first : (if (decide ((K.rad y).mant.val = 0)) = true then ok 0#u64 else do
        let r1 ← radius.above (K.mid x)
        let i ← radius.Radius.units r1 (K.rad y) unit
        let i1 ← radius.Radius.units (K.rad x) (K.rad y) unit
        i + i1 : Result U64) ⦃ n => (n.val : ℤ) = Exact.units (up30 |value H (K.mid x)|) (Radii.val (K.rad y)) unit.val +
          Exact.units (Radii.val (K.rad x)) (Radii.val (K.rad y)) unit.val ∧ n.val ≤ 2 * 2^35 ⦄ := by
    split
    · next h0 =>
      have h0 := of_decide_eq_true h0
      rw [WP.spec_ok, Radii.val_zero_iff.mpr h0, hz, hz]; simp
    · next h0 =>
      step with (Radii.above_spec H gx) as ⟨a, a1, a2⟩
      have a2 : Radii.val a = up30 |value H (K.mid x)| := rnd_eq a2
      step with (units_spec a1 ry.1 hu (by rw [a2]; exact ux.mul us h1)) as ⟨n1, hn1, bn1⟩
      step with (units_spec rx.1 ry.1 hu (ur.mul us h3)) as ⟨n2, hn2, bn2⟩
      step as ⟨n, hn⟩
      rw [a2] at hn1
      exact ⟨by rw [hn]; push_cast; rw [hn1, hn2], by omega⟩
  have second : (if (decide ((K.rad x).mant.val = 0)) = true then ok 0#u64 else do
        let r1 ← radius.above (K.mid y)
        radius.Radius.units r1 (K.rad x) unit : Result U64) ⦃ n => (n.val : ℤ) = Exact.units (up30 |value H (K.mid y)|) (Radii.val (K.rad x)) unit.val ∧ n.val ≤ 2^35 ⦄ := by
    split
    · next h0 =>
      have h0 := of_decide_eq_true h0
      rw [WP.spec_ok, Radii.val_zero_iff.mpr h0, hz]; simp
    · next h0 =>
      step with (Radii.above_spec H gy) as ⟨a, a1, a2⟩
      have a2 : Radii.val a = up30 |value H (K.mid y)| := rnd_eq a2
      rw [← a2]
      exact units_spec a1 rx.1 hu (by rw [a2]; exact uy.mul ur h2)
  step with first as ⟨n1, hn1, bn1⟩
  step with second as ⟨n2, hn2, bn2⟩
  step as ⟨n, hn⟩
  exact ⟨by rw [hn]; push_cast; rw [hn1, hn2], by omega⟩

end Sums
