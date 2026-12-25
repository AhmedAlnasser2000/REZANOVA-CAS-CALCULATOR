-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `from_ratio` and `to_ratio` of `Dyadic`: a fraction becomes a number exactly when it is one, and back. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

theorem from_ratio_cost_spec {n d : Big} (hn : H.fine n) (hd : H.fine d) :
    Priced (fromRatioPrice (H.val n) (H.val d)) (dyadic.Dyadic.from_ratio_cost n d) := by
  apply priced_of_spec
  unfold dyadic.Dyadic.from_ratio_cost
  step with (bit_len_spec H hn) as ⟨i, hi, _⟩
  step with (bit_len_spec H hd) as ⟨j, hj, _⟩
  simp only [max_bits, bind_ok]
  split
  · next h =>
    have h : 2^28 < i.val := by scalar_tac
    rw [show fromRatioPrice (H.val n) (H.val d) = none from by same_branch fromRatioPrice, WP.spec_ok]; rfl
  · next h =>
    have h : i.val ≤ 2^28 := by scalar_tac
    split
    · next h' =>
      have h' : 2^28 < j.val := by scalar_tac
      rw [show fromRatioPrice (H.val n) (H.val d) = none from by same_branch fromRatioPrice, WP.spec_ok]; rfl
    · next h' =>
      have h' : j.val ≤ 2^28 := by scalar_tac
      step with (exact_division_spec i j h h') as ⟨c, hc⟩
      unfold fromRatioPrice
      rw [ite_eq_right (by rw [← hi, ← hj, B_eq]; omega), ← hi, ← hj]
      exact ⟨c, rfl, hc⟩

theorem to_ratio_cost_spec {a : dyadic.Dyadic} (ha : Good H a) :
    Priced (toRatioPrice (num H a)) (dyadic.Dyadic.to_ratio_cost a) := by
  apply priced_of_spec
  unfold dyadic.Dyadic.to_ratio_cost
  have hl := ha.bits_le; have he := ha.exp_lt
  have hB := B_eq
  have hxa : (num H a).e = a.exp.val := rfl
  step with (bit_len_spec H ha.fine) as ⟨n, hn, _⟩
  have hba : bits (num H a).m = n.val := hn.symm
  simp only [max_bits, bind_ok]
  split
  · next h =>
    have h : 0 ≤ a.exp.val := by scalar_tac
    have hc := cast_down h
    step as ⟨e, hee⟩
    rw [← hee] at hc
    split
    · next h1 =>
      have h1 : 2^28 < e.val := by scalar_tac
      rw [show toRatioPrice (num H a) = none from by same_branch toRatioPrice, WP.spec_ok]; rfl
    · next h1 =>
      have h1 : e.val ≤ 2^28 := by scalar_tac
      step as ⟨i, hi⟩
      split
      · next h2 =>
        have h2 : 2^28 < i.val := by scalar_tac
        rw [show toRatioPrice (num H a) = none from by same_branch toRatioPrice, WP.spec_ok]; rfl
      · next h2 =>
        have h2 : i.val ≤ 2^28 := by scalar_tac
        step with (two_results_spec i 1#u64 (by omega) (by norm_num)) as ⟨c, hc'⟩
        unfold toRatioPrice
        rw [ite_eq_left (by omega), ite_eq_right (by omega),
          show bits (num H a).m + (num H a).e.toNat = i.val by omega]
        exact ⟨c, rfl, hc'⟩
  · next h =>
    have h : a.exp.val < 0 := by scalar_tac
    step as ⟨i, hi⟩
    have hc := cast_down (k := i) (by omega)
    step as ⟨e, hee⟩
    rw [← hee] at hc
    split
    · next h1 =>
      have h1 : 2^28 ≤ e.val := by scalar_tac
      rw [show toRatioPrice (num H a) = none from by same_branch toRatioPrice, WP.spec_ok]; rfl
    · next h1 =>
      have h1 : e.val < 2^28 := by scalar_tac
      step as ⟨j, hj⟩
      step with (two_results_spec n j (by omega) (by omega)) as ⟨c, hc'⟩
      unfold toRatioPrice
      rw [ite_eq_right (by omega), ite_eq_right (by omega), hba,
        show 1 + (-(num H a).e).toNat = j.val by omega]
      exact ⟨c, rfl, hc'⟩

/-- What `to_ratio` promises: numerator / denominator is the number, in lowest terms, with a positive denominator. -/
def Fraction (a : dyadic.Dyadic) (r : Big × Big) : Prop :=
  H.fine r.1 ∧ H.fine r.2 ∧ 0 < H.val r.2 ∧ Int.gcd (H.val r.1) (H.val r.2) = 1 ∧
    value H a = (H.val r.1 : ℚ) / H.val r.2

/-- **`to_ratio`** charges the reference's price and gives the number as a fraction in lowest terms. -/
theorem to_ratio_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {a : dyadic.Dyadic} (ha : Good H a) :
    Paid I m (toRatioPrice (num H a)) (Fraction H a) (dyadic.Dyadic.to_ratio I a m) := by
  refine paid I m (to_ratio_cost_spec H ha) fun hp => ?_
  have hl := ha.bits_le; have he := ha.exp_lt
  have hB := B_eq
  have hxa : (num H a).e = a.exp.val := rfl
  have hba : bits (num H a).m = bits (H.val a.mant) := rfl
  obtain ⟨(o : Big), ho, hfo, hvo⟩ := H.one
  have ho : rezanova_bigint.repr.BigInt.ONE = ok o := ho
  simp only [ho, bind_ok, clone_big H ha.fine]
  by_cases h : 0 ≤ a.exp.val
  · have h' : a.exp ≥ 0#i64 := by scalar_tac
    have hlim : bits (H.val a.mant) + a.exp.val ≤ 2^28 := by
      by_contra hc; apply hp; same_branch toRatioPrice
    have hc := cast_down h
    obtain ⟨x, hx, hf, hv⟩ := of_spec (shl_spec H ha.fine (k := IScalar.hcast .U64 a.exp) (by omega))
    refine ⟨(x, o), ⟨hf, hfo, by rw [hvo]; norm_num, by rw [hvo]; simp, ?_⟩, fun m' => by simp [h', lift, hx]⟩
    show (H.val a.mant : ℚ) * 2^a.exp.val = _
    rw [hv, hvo, ← hc, zpow_natCast]; push_cast; ring
  · have h' : ¬ a.exp ≥ 0#i64 := by scalar_tac
    have hlim : 1 - a.exp.val ≤ 2^28 := by
      by_contra hc; apply hp; same_branch toRatioPrice
    obtain ⟨i, hi, hvi⟩ := of_spec (x := -. a.exp) (p := fun i => i.val = -a.exp.val) (by step as ⟨i, h⟩; exact h)
    have hc := cast_down (k := i) (by omega)
    have h1 : bits (1:ℤ) = 1 := by decide
    obtain ⟨x, hx, hf, hv⟩ := of_spec (shl_spec H hfo (k := IScalar.hcast .U64 i) (by rw [hvo, h1]; omega))
    have h0 : H.val a.mant ≠ 0 := fun h0 => h (by rw [ha.exp_zero h0])
    have hodd := ha.odd h0
    have hv : H.val x = 2^(IScalar.hcast .U64 i).val := by rw [hv, hvo, one_mul]
    refine ⟨(a.mant, x), ⟨ha.fine, hf, by rw [hv]; positivity, ?_, ?_⟩, fun m' => by simp [h', lift, hi, hx]⟩
    · show Int.gcd (H.val a.mant) (H.val x) = 1
      rw [hv, ← Int.isCoprime_iff_gcd_eq_one]
      exact IsCoprime.pow_right ⟨1, -(H.val a.mant / 2), by omega⟩
    · show (H.val a.mant : ℚ) * 2^a.exp.val = _
      rw [hv, show a.exp.val = -((IScalar.hcast .U64 i).val : ℤ) by omega, zpow_neg, zpow_natCast]; push_cast; rfl

end Dyadics
