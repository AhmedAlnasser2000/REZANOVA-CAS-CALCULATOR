-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- A long sum of up to 1,000 products has a radius at most 1 + 2^−20 times the bound without radius rounding
(`docs/architecture/numerics/n2-spec.md` §8). Its parts are rounded up to units that are 2^33 times smaller than the largest
part, so even 3,000 of them add little. -/
import Mathlib.Tactic
import Proofs.BallWidth
import Proofs.SumReference
open Bigint Rounding

namespace Exact

/-- What the radii of the factors force on the sum: |a|·s + r·s + |b|·r. -/
def Term.need (t : Term) : ℚ := |t.a.value| * t.s.value + t.r.value * t.s.value + |t.b.value| * t.r.value

theorem Term.need_nonneg {t : Term} (hr : 0 ≤ t.r.value) (hs : 0 ≤ t.s.value) : 0 ≤ t.need := by unfold Term.need; positivity

/-- Rounding up to units adds less than one unit. -/
theorem units_lt (x y : ℚ) (unit : ℤ) : (units x y unit : ℚ) * 2^unit ≤ x * y + 2^unit := by
  have hg := two_pos unit
  have h := (Int.ceil_lt_add_one (x * y / 2^unit)).le
  calc (units x y unit : ℚ) * 2^unit ≤ (x * y / 2^unit + 1) * 2^unit := mul_le_mul_of_nonneg_right h hg.le
    _ = _ := by field_simp

theorem up30_none : up30 0 = 0 := le_antisymm (by simpa using up30_le (le_refl 0)) (up30_nonneg (le_refl 0))

/-- One product's units: the roundings of the middles, and three units. -/
theorem Term.units_le {t : Term} (hr : 0 ≤ t.r.value) (hs : 0 ≤ t.s.value) (unit : ℤ) :
    (t.units unit : ℚ) * 2^unit ≤ t.need * (1 + 1/2^29) + 3 * 2^unit := by
  have a := up30_le (abs_nonneg t.a.value); have b := up30_le (abs_nonneg t.b.value)
  have g1 := units_lt (up30 |t.a.value|) t.s.value unit
  have g2 := units_lt t.r.value t.s.value unit
  have g3 := units_lt (up30 |t.b.value|) t.r.value unit
  have k1 := mul_le_mul_of_nonneg_right a hs; have k3 := mul_le_mul_of_nonneg_right b hr
  have k2 : 0 ≤ t.r.value * t.s.value := mul_nonneg hr hs
  unfold Term.units Term.need
  push_cast
  linarith

theorem size_ge {x : Num} (h : x.m ≠ 0) : (2:ℚ)^(x.e + bits x.m - 1) ≤ |x.value| := by
  have h0 : x.value ≠ 0 := mt (value_zero_iff x).mp h
  have := (top_spec h0).1
  rwa [show top x.value = x.e + bits x.m from top_int h x.e] at this

/-- Two sizes whose tops add up to F have a product of at least 2^(F − 2). -/
theorem part_ge {x y : Num} {F : ℤ} (h : topOf x + topOf y = (F : WithBot ℤ)) : (2:ℚ)^(F - 2) ≤ |x.value| * |y.value| := by
  unfold topOf at h
  by_cases x0 : x.m = 0
  · rw [ite_eq_left x0, WithBot.bot_add] at h; exact absurd h WithBot.bot_ne_coe
  by_cases y0 : y.m = 0
  · rw [ite_eq_left y0, WithBot.add_bot] at h; exact absurd h WithBot.bot_ne_coe
  rw [ite_eq_right x0, ite_eq_right y0, ← WithBot.coe_add, WithBot.coe_inj] at h
  calc (2:ℚ)^(F - 2) = 2^(x.e + bits x.m - 1) * 2^(y.e + bits y.m - 1) := by rw [← zpow_add₀ (by norm_num)]; congr 1; omega
    _ ≤ _ := mul_le_mul (size_ge x0) (size_ge y0) (two_pos _).le (abs_nonneg _)

theorem Term.need_ge {t : Term} (hr : 0 ≤ t.r.value) (hs : 0 ≤ t.s.value) {F : ℤ} (h : t.spread = (F : WithBot ℤ)) : (2:ℚ)^(F - 2) ≤ t.need := by
  have n1 : 0 ≤ |t.a.value| * t.s.value := by positivity
  have n2 : 0 ≤ t.r.value * t.s.value := by positivity
  have n3 : 0 ≤ |t.b.value| * t.r.value := by positivity
  have hcases : topOf t.a + topOf t.s = (F : WithBot ℤ) ∨ topOf t.b + topOf t.r = (F : WithBot ℤ) ∨ topOf t.r + topOf t.s = (F : WithBot ℤ) := by
    unfold Term.spread at h
    rcases max_choice (max (topOf t.a + topOf t.s) (topOf t.b + topOf t.r)) (topOf t.r + topOf t.s) with e | e
    · rw [e] at h
      rcases max_choice (topOf t.a + topOf t.s) (topOf t.b + topOf t.r) with e | e
      · rw [e] at h; exact Or.inl h
      · rw [e] at h; exact Or.inr (Or.inl h)
    · rw [e] at h; exact Or.inr (Or.inr h)
  unfold Term.need
  rcases hcases with h | h | h
  · have := part_ge h; rw [abs_of_nonneg hs] at this; linarith
  · have := part_ge h; rw [abs_of_nonneg hr] at this; linarith
  · have := part_ge h; rw [abs_of_nonneg hr, abs_of_nonneg hs] at this; linarith

/-- The units of all radii together. -/
theorem radii_le {I : Finset ℕ} {t : ℕ → Term} (hn : I.card ≤ 1000) (hr : ∀ i ∈ I, 0 ≤ (t i).r.value ∧ 0 ≤ (t i).s.value) :
    Loose 95 (∑ i ∈ I, (t i).need) (radii I t (unitOf I t) * 2^(unitOf I t)) := by
  set u := unitOf I t with hu
  have hg := two_pos u
  have hneed : ∀ i ∈ I, 0 ≤ (t i).need := fun i hi => Term.need_nonneg (hr i hi).1 (hr i hi).2
  have hN : 0 ≤ ∑ i ∈ I, (t i).need := Finset.sum_nonneg hneed
  have e : (radii I t u : ℚ) * 2^u = ∑ i ∈ I, ((t i).units u : ℚ) * 2^u := by unfold radii; push_cast; rw [Finset.sum_mul]
  have hb : (1:ℚ) + 95 / 2^28 ≤ (1 + 1/2^28)^95 := by norm_num
  have key : (radii I t u : ℚ) * 2^u ≤ (∑ i ∈ I, (t i).need) * (1 + 95 / 2^28) := by
    cases hF : I.sup fun i => (t i).spread with
    | bot =>
      -- No radius at all: nothing is rounded.
      have h0 : ∀ i ∈ I, ((t i).units u : ℚ) * 2^u ≤ 0 := by
        intro i hi
        have h1 := (Finset.sup_eq_bot_iff _ _).mp hF i hi
        have hz : ∀ x y : Num, topOf x + topOf y = ⊥ → x.value = 0 ∨ y.value = 0 := by
          intro x y h
          by_cases x0 : x.m = 0
          · exact Or.inl ((value_zero_iff x).mpr x0)
          by_cases y0 : y.m = 0
          · exact Or.inr ((value_zero_iff y).mpr y0)
          unfold topOf at h
          rw [ite_eq_right x0, ite_eq_right y0, ← WithBot.coe_add] at h
          exact absurd h WithBot.coe_ne_bot
        unfold Term.spread at h1
        rw [max_eq_bot, max_eq_bot] at h1
        obtain ⟨⟨z1, z2⟩, z3⟩ := h1
        have u0 : ∀ x y : ℚ, x = 0 ∨ y = 0 → units x y u = 0 := by
          intro x y h; unfold units
          rcases h with h | h <;> rw [h] <;> simp
        have up0 : ∀ q : ℚ, q = 0 → up30 |q| = 0 := by intro q h; rw [h, abs_zero]; exact up30_none
        have : (t i).units u = 0 := by
          unfold Term.units
          rw [u0 _ _ ((hz _ _ z1).imp (up0 _) id), u0 _ _ (hz _ _ z3), u0 _ _ ((hz _ _ z2).imp (up0 _) id)]; ring
        rw [this]; simp
      rw [e]
      exact (Finset.sum_nonpos h0).trans (by positivity)
    | coe F =>
      -- The largest part is at least 2^33 units.
      have hne : I.Nonempty := by
        rw [Finset.nonempty_iff_ne_empty]; rintro rfl; rw [Finset.sup_empty] at hF; exact WithBot.bot_ne_coe hF
      obtain ⟨k, hk, hkF⟩ := Finset.exists_mem_eq_sup I hne fun i => (t i).spread
      rw [hF] at hkF
      have h1 : (2:ℚ)^(F - 2) ≤ ∑ i ∈ I, (t i).need :=
        (Term.need_ge (hr k hk).1 (hr k hk).2 hkF.symm).trans (Finset.single_le_sum hneed hk)
      have hu2 : (2:ℚ)^u * 2^33 = 2^(F - 2) := by
        have : u = F - 35 := by rw [hu]; unfold unitOf place; rw [hF, WithBot.unbotD_coe]; push_cast; ring
        rw [this, ← zpow_natCast, ← zpow_add₀ (by norm_num)]; congr 1; push_cast; ring
      have hc : (I.card : ℚ) ≤ 1000 := by exact_mod_cast hn
      have h2 : (radii I t u : ℚ) * 2^u ≤ (∑ i ∈ I, (t i).need) * (1 + 1/2^29) + I.card * (3 * 2^u) := by
        rw [e]
        calc _ ≤ ∑ i ∈ I, ((t i).need * (1 + 1/2^29) + 3 * 2^u) := Finset.sum_le_sum fun i hi => Term.units_le (hr i hi).1 (hr i hi).2 u
          _ = _ := by rw [Finset.sum_add_distrib, ← Finset.sum_mul, Finset.sum_const, nsmul_eq_mul]
      have h3 : (I.card : ℚ) * (3 * 2^u) ≤ 1000 * (3 * 2^u) := mul_le_mul_of_nonneg_right hc (by positivity)
      nlinarith
  refine ⟨?_, key.trans (mul_le_mul_of_nonneg_left hb hN)⟩
  rw [e]
  refine Finset.sum_nonneg fun i hi => mul_nonneg ?_ hg.le
  have h1 := (hr i hi).1; have h2 := (hr i hi).2; have p0 := hg.le
  have a0 := up30_nonneg (abs_nonneg (t i).a.value); have b0 := up30_nonneg (abs_nonneg (t i).b.value)
  have : 0 ≤ (t i).units u := add_nonneg (add_nonneg (Int.ceil_nonneg (by positivity)) (Int.ceil_nonneg (by positivity))) (Int.ceil_nonneg (by positivity))
  exact_mod_cast this

/-- **The radius of a long sum** of up to 1,000 products is at most 1 + 2^−20 times what the radii of the factors force on it, the
cuts, and what the rounding of the middle lost. -/
theorem long_width {I : Finset ℕ} {t : ℕ → Term} (p : ℕ) (hn : I.card ≤ 1000) (hr : ∀ i ∈ I, 0 ≤ (t i).r.value ∧ 0 ≤ (t i).s.value) :
    (sumDisc I t p).rad ≤ (∑ i ∈ I, (t i).need + cuts I t (lowOf I t p) * 2^(lowOf I t p) + lost p (cutSum I t (lowOf I t p) * 2^(lowOf I t p))) * (1 + 1/2^20) := by
  have h1 := (radii_le hn hr).up
  have h2 := (Loose.refl (x := (cuts I t (lowOf I t p) : ℚ) * 2^(lowOf I t p)) (mul_nonneg (by positivity) (two_pos _).le)).up
  have h3 := (h1.add (h2.mono (by norm_num))).up.around (p := p) (q := cutSum I t (lowOf I t p) * 2^(lowOf I t p))
  refine h3.2.trans (mul_le_mul_of_nonneg_left ?_ h3.nonneg)
  norm_num

end Exact
