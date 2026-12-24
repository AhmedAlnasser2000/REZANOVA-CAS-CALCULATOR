-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `compare` of `Dyadic` costs what `Exact.comparePrice` says and gives the order of the two values. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.Read
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

theorem compare_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    dyadic.Dyadic.compare_cost a b ⦃ c => Is c (comparePrice (num H a) (num H b)) ⦄ := by
  unfold dyadic.Dyadic.compare_cost
  have hla := ha.bits_le; have hlb := hb.bits_le
  have hma : (num H a).m = H.val a.mant := rfl
  have hmb : (num H b).m = H.val b.mant := rfl
  have hxa : (num H a).e = a.exp.val := rfl
  have hxb : (num H b).e = b.exp.val := rfl
  have fixed : ((num H a).m.sign ≠ (num H b).m.sign ∨ (num H a).m = 0 ∨
      (num H a).e + bits (num H a).m ≠ (num H b).e + bits (num H b).m) →
      cost.fixed ⦃ c => Is c (comparePrice (num H a) (num H b)) ⦄ := by
    intro h; unfold comparePrice; rw [ite_eq_left h]; exact fixed_spec
  step with (signum_spec H ha) as ⟨s, hs⟩
  step with (signum_spec H hb) as ⟨t, ht⟩
  split
  · next h =>
    exact fixed (Or.inl (by rw [hma, hmb, ← hs, ← ht]; intro h'; simp [IScalar.eq_of_val_eq h'] at h))
  · next h =>
    have h : s = t := IScalar.eq_of_val_eq (by simpa using h)
    split
    · next h' =>
      exact fixed (Or.inr (Or.inl (by rw [hma]; apply Int.sign_eq_zero_iff_zero.mp; rw [← hs, h']; rfl)))
    · next h' =>
      have h0 : H.val a.mant ≠ 0 := by
        intro h0; apply h'; exact IScalar.eq_of_val_eq (by rw [hs, h0]; rfl)
      step with (top_spec H ha) as ⟨p, hp⟩
      step with (top_spec H hb) as ⟨q, hq⟩
      split
      · next h1 =>
        exact fixed (Or.inr (Or.inr (by
          rw [hma, hmb, hxa, hxb, ← hp, ← hq]; intro h2; simp [IScalar.eq_of_val_eq h2] at h1)))
      · next h1 =>
        have h1 : p = q := IScalar.eq_of_val_eq (by simpa using h1)
        step with (bit_len_spec H ha.fine) as ⟨n, hn, _⟩
        step with (bit_len_spec H hb.fine) as ⟨k, hk, _⟩
        have hl : (if n ≥ k then ok n else ok k : Result U64) ⦃ l => l.val = max n.val k.val ⦄ := by
          split <;> simp <;> scalar_tac
        step with hl as ⟨l, hl⟩
        apply WP.spec_mono (comparison_spec l _ (by omega))
        intro c hc
        unfold comparePrice
        rw [ite_eq_right (by
          rw [hma, hmb, hxa, hxb, ← hs, ← ht, ← hp, ← hq, h, h1]; simp [h0]), hma, hmb, ← hn, ← hk, ← hl, hxa, hxb]
        by_cases he : a.exp = b.exp
        · rw [ite_eq_left (by rw [he])]; simpa [he] using hc
        · rw [ite_eq_right (fun h => he (IScalar.eq_of_val_eq h))]; simpa [he] using hc

/-- A smaller highest position is a smaller size. -/
theorem abs_lt_of_top {x y : Num} (hy : y.m ≠ 0) (h : x.e + bits x.m < y.e + bits y.m) : |x.value| < |y.value| := by
  by_cases hx : x.m = 0
  · rw [(value_zero_iff x).mpr hx, abs_zero, abs_pos]; exact fun h => hy ((value_zero_iff y).mp h)
  · calc |x.value| < (2:ℚ)^(x.e + bits x.m) := (value_between hx).2
      _ ≤ (2:ℚ)^(y.e + bits y.m - 1) := zpow_le_zpow_right₀ (by norm_num) (by omega)
      _ ≤ |y.value| := (value_between hy).1

/-- Two numbers over the same power of two are ordered as their mantissas. -/
theorem compare_scaled (m n f : ℤ) : compare ((m:ℚ) * 2^f) ((n:ℚ) * 2^f) = compare m n := by
  have hp : (0:ℚ) < 2^f := by positivity
  rcases lt_trichotomy m n with h | h | h
  · rw [compare_lt_iff_lt.mpr h, compare_lt_iff_lt.mpr (mul_lt_mul_of_pos_right (by exact_mod_cast h) hp)]
  · rw [h]; simp
  · rw [compare_gt_iff_gt.mpr h, compare_gt_iff_gt.mpr (mul_lt_mul_of_pos_right (by exact_mod_cast h) hp)]

/-- An operation that never refuses by itself: its cost, the charge, the work. -/
theorem paid_always {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {p : Price} {Right : α → Prop}
    {price : Result rezanova_bigint.cost.Cost} {work : M → Result (core.result.Result α meter.Refusal × M)}
    (hc : price ⦃ c => Is c p ⦄) (hw : ∃ r, Right r ∧ ∀ m', work m' = ok (.Ok r, m')) :
    Paid I m (some p) Right (do
      let c ← price
      let (r, m1) ← I.charge m c
      let cf ← core.result.Result.Insts.CoreOpsTry.branch r
      match cf with
      | core.ops.control_flow.ControlFlow.Continue _ => work m1
      | core.ops.control_flow.ControlFlow.Break residual =>
        let r1 ← core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α
          meter.Refusal.Insts.CoreConvertFromStop residual
        ok (r1, m1)) := by
  obtain ⟨c, hc, hi⟩ := of_spec hc
  obtain ⟨r, hr, hw⟩ := hw
  refine ⟨c, r, hi, hr, ?_⟩
  simp only [hc, bind_ok]
  congr 1; funext ⟨a, m'⟩
  cases a <;> simp [hw, refused, core.result.Result.Insts.CoreOpsTry.branch]

/-- Different signs settle the order. -/
theorem compare_signs {x y : Num} (h : x.m.sign ≠ y.m.sign) : compare x.m.sign y.m.sign = compare x.value y.value := by
  have hx : (0:ℚ) < 2^x.e := by positivity
  have hy : (0:ℚ) < 2^y.e := by positivity
  have neg : ∀ {z : Num}, z.m < 0 → z.value < 0 := fun h => mul_neg_of_neg_of_pos (by exact_mod_cast h) (by positivity)
  have pos : ∀ {z : Num}, 0 < z.m → 0 < z.value := fun h => mul_pos (by exact_mod_cast h) (by positivity)
  have zero : ∀ {z : Num}, z.m = 0 → z.value = 0 := fun h => (value_zero_iff _).mpr h
  rcases lt_trichotomy x.m 0 with h1 | h1 | h1 <;> rcases lt_trichotomy y.m 0 with h2 | h2 | h2
  · simp [Int.sign_eq_neg_one_of_neg h1, Int.sign_eq_neg_one_of_neg h2] at h
  · rw [compare_lt_iff_lt.mpr (show x.value < y.value by rw [zero h2]; exact neg h1),
      Int.sign_eq_neg_one_of_neg h1, h2]; rfl
  · rw [compare_lt_iff_lt.mpr (show x.value < y.value from (neg h1).trans (pos h2)),
      Int.sign_eq_neg_one_of_neg h1, Int.sign_eq_one_of_pos h2]; rfl
  · rw [compare_gt_iff_gt.mpr (show y.value < x.value by rw [zero h1]; exact neg h2),
      Int.sign_eq_neg_one_of_neg h2, h1]; rfl
  · simp [h1, h2] at h
  · rw [compare_lt_iff_lt.mpr (show x.value < y.value by rw [zero h1]; exact pos h2),
      Int.sign_eq_one_of_pos h2, h1]; rfl
  · rw [compare_gt_iff_gt.mpr (show y.value < x.value from (neg h2).trans (pos h1)),
      Int.sign_eq_one_of_pos h1, Int.sign_eq_neg_one_of_neg h2]; rfl
  · rw [compare_gt_iff_gt.mpr (show y.value < x.value by rw [zero h2]; exact pos h1),
      Int.sign_eq_one_of_pos h1, h2]; rfl
  · simp [Int.sign_eq_one_of_pos h1, Int.sign_eq_one_of_pos h2] at h

/-- With the same sign, the highest positions settle the order when they differ. -/
theorem compare_tops {x y : Num} (hs : x.m.sign = y.m.sign) (hx : x.m ≠ 0)
    (ht : x.e + bits x.m ≠ y.e + bits y.m) :
    compare x.value y.value = if 0 < x.m then compare (x.e + bits x.m) (y.e + bits y.m)
      else compare (y.e + bits y.m) (x.e + bits x.m) := by
  have hy : y.m ≠ 0 := fun h => hx (Int.sign_eq_zero_iff_zero.mp (by rw [hs, h]; rfl))
  have hp : ∀ {z : Num}, 0 < z.m → |z.value| = z.value := fun h =>
    abs_of_pos (mul_pos (by exact_mod_cast h) (by positivity))
  have hn : ∀ {z : Num}, z.m < 0 → |z.value| = -z.value := fun h =>
    abs_of_neg (mul_neg_of_neg_of_pos (by exact_mod_cast h) (by positivity))
  split
  · next h =>
    have h' : 0 < y.m := Int.sign_eq_one_iff_pos.mp (by rw [← hs]; exact Int.sign_eq_one_of_pos h)
    rcases lt_or_gt_of_ne ht with h1 | h1
    · have := abs_lt_of_top hy h1
      rw [hp h, hp h'] at this
      rw [compare_lt_iff_lt.mpr h1, compare_lt_iff_lt.mpr this]
    · have := abs_lt_of_top hx h1
      rw [hp h, hp h'] at this
      rw [compare_gt_iff_gt.mpr h1, compare_gt_iff_gt.mpr this]
  · next h =>
    have h : x.m < 0 := by omega
    have h' : y.m < 0 := Int.sign_eq_neg_one_iff_neg.mp (by rw [← hs]; exact Int.sign_eq_neg_one_of_neg h)
    rcases lt_or_gt_of_ne ht with h1 | h1
    · have := abs_lt_of_top hy h1
      rw [hn h, hn h', neg_lt_neg_iff] at this
      rw [compare_gt_iff_gt.mpr h1, compare_gt_iff_gt.mpr this]
    · have := abs_lt_of_top hx h1
      rw [hn h, hn h', neg_lt_neg_iff] at this
      rw [compare_lt_iff_lt.mpr h1, compare_lt_iff_lt.mpr this]

/-- **`compare`** charges the reference's price and gives the order of a and b. -/
theorem compare_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (some (comparePrice (num H a) (num H b))) (fun o => o = compare (value H a) (value H b))
      (dyadic.Dyadic.compare I a b m) := by
  refine paid_always I m (compare_cost_spec H ha hb) ⟨_, rfl, fun m' => ?_⟩
  have hla := ha.bits_le; have hlb := hb.bits_le
  have hea := ha.exp_lt; have heb := hb.exp_lt
  obtain ⟨s, hs, hvs⟩ := of_spec (signum_spec H ha)
  obtain ⟨t, ht, hvt⟩ := of_spec (signum_spec H hb)
  obtain ⟨p, hp, hvp⟩ := of_spec (top_spec H ha)
  obtain ⟨q, hq, hvq⟩ := of_spec (top_spec H hb)
  simp only [hs, ht, hp, hq, bind_ok, lift]
  by_cases hst : s = t
  swap
  · have hne : (num H a).m.sign ≠ (num H b).m.sign := by
      show (H.val a.mant).sign ≠ (H.val b.mant).sign
      rw [← hvs, ← hvt]; exact fun h => hst (IScalar.eq_of_val_eq h)
    have := compare_signs hne
    rw [show (num H a).m.sign = s.val from hvs.symm, show (num H b).m.sign = t.val from hvt.symm] at this
    rw [ite_eq_left (by simpa using fun h => hst (IScalar.eq_of_val_eq h))]
    show ok (core.result.Result.Ok (compare s.val t.val), m') = _
    rw [this]; rfl
  have hsign : (num H a).m.sign = (num H b).m.sign := by
    show (H.val a.mant).sign = (H.val b.mant).sign
    rw [← hvs, ← hvt, hst]
  rw [ite_eq_right (by simp [hst])]
  by_cases h0 : H.val a.mant = 0
  · have h1 : H.val b.mant = 0 := Int.sign_eq_zero_iff_zero.mp (by rw [← hvt, ← hst, hvs, h0]; rfl)
    rw [ite_eq_left (IScalar.eq_of_val_eq (by rw [hvs, h0]; rfl)), value_zero H h0, value_zero H h1]
    simp
  have h1 : H.val b.mant ≠ 0 := fun h => h0 (Int.sign_eq_zero_iff_zero.mp (by rw [← hvs, hst, hvt, h]; rfl))
  have hs0 : ¬ s = 0#i32 := fun h => h0 (Int.sign_eq_zero_iff_zero.mp (by rw [← hvs, h]; rfl))
  rw [ite_eq_right hs0]
  by_cases hpq : p = q
  swap
  · have hne : (num H a).e + bits (num H a).m ≠ (num H b).e + bits (num H b).m := by
      show a.exp.val + bits (H.val a.mant) ≠ b.exp.val + bits (H.val b.mant)
      rw [← hvp, ← hvq]; exact fun h => hpq (IScalar.eq_of_val_eq h)
    have key := compare_tops hsign h0 hne
    rw [show (num H a).e + bits (num H a).m = p.val from hvp.symm,
      show (num H b).e + bits (num H b).m = q.val from hvq.symm] at key
    have hpos : s > 0#i32 ↔ 0 < (num H a).m := by
      show s > 0#i32 ↔ 0 < H.val a.mant
      have h1 : s > 0#i32 ↔ 0 < s.val := by scalar_tac
      rw [h1, hvs]
      constructor
      · intro h; by_contra h'
        rcases lt_or_eq_of_le (not_lt.mp h') with h2 | h2
        · rw [Int.sign_eq_neg_one_of_neg h2] at h; omega
        · exact h0 h2
      · intro h; rw [Int.sign_eq_one_of_pos h]; norm_num
    rw [ite_eq_left (by simpa using fun h => hpq (IScalar.eq_of_val_eq h))]
    show _ = ok (core.result.Result.Ok (compare (num H a).value (num H b).value), m')
    rw [key]
    by_cases h : s > 0#i32
    · rw [ite_eq_left h, ite_eq_left (hpos.mp h)]
    · rw [ite_eq_right h, ite_eq_right (fun h' => h (hpos.mpr h'))]
  rw [ite_eq_right (by simp [hpq])]
  have htop : a.exp.val + bits (H.val a.mant) = b.exp.val + bits (H.val b.mant) := by rw [← hvp, ← hvq, hpq]
  show _ = ok (core.result.Result.Ok (compare ((H.val a.mant : ℚ) * 2^a.exp.val) ((H.val b.mant : ℚ) * 2^b.exp.val)), m')
  by_cases he : a.exp = b.exp
  · rw [ite_eq_left he, show rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp a.mant b.mant = _ from H.cmp ha.fine hb.fine,
      he, compare_scaled, bind_ok]
  rw [ite_eq_right he]
  have he' : a.exp.val ≠ b.exp.val := fun h => he (IScalar.eq_of_val_eq h)
  by_cases hlt : b.exp.val < a.exp.val
  · obtain ⟨i, hi, hvi⟩ := of_spec (x := a.exp - b.exp) (p := fun i => i.val = a.exp.val - b.exp.val) (by
      step as ⟨i, h⟩; exact h)
    have hc := cast_down (k := i) (by omega)
    obtain ⟨x, hx, hf, hv⟩ := of_spec (shl_spec H ha.fine (k := IScalar.hcast .U64 i) (by omega))
    rw [ite_eq_left (by scalar_tac)]
    simp only [hi, bind_ok, hx,
      show rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp x b.mant = _ from H.cmp hf hb.fine]
    rw [← aligned_value (H.val a.mant) (e := a.exp.val) (f := b.exp.val) (k := (IScalar.hcast .U64 i).val) (by omega),
      compare_scaled, ← hv]
  · obtain ⟨i, hi, hvi⟩ := of_spec (x := b.exp - a.exp) (p := fun i => i.val = b.exp.val - a.exp.val) (by
      step as ⟨i, h⟩; exact h)
    have hc := cast_down (k := i) (by omega)
    obtain ⟨x, hx, hf, hv⟩ := of_spec (shl_spec H hb.fine (k := IScalar.hcast .U64 i) (by omega))
    rw [ite_eq_right (by scalar_tac)]
    simp only [hi, bind_ok, hx,
      show rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp a.mant x = _ from H.cmp ha.fine hf]
    rw [← aligned_value (H.val b.mant) (e := b.exp.val) (f := a.exp.val) (k := (IScalar.hcast .U64 i).val) (by omega),
      compare_scaled, ← hv]

end Dyadics
