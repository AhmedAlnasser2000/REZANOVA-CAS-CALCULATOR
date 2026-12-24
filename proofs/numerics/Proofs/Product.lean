-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `mul`, `mul_int` and `mul_pow2` of `Dyadic` charge what `Exact.lean` says and give the product in its one form. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

theorem W_64 : W 64 = 1 := by decide

theorem mul_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Priced (mulPrice (num H a) (num H b)) (dyadic.Dyadic.mul_cost a b) := by
  apply priced_of_spec
  unfold dyadic.Dyadic.mul_cost
  have hla := ha.bits_le; have hlb := hb.bits_le
  have hea := ha.exp_lt; have heb := hb.exp_lt
  have hma : (num H a).m = H.val a.mant := rfl
  have hmb : (num H b).m = H.val b.mant := rfl
  have hxa : (num H a).e = a.exp.val := rfl
  have hxb : (num H b).e = b.exp.val := rfl
  have hB := B_eq; have hX := X_eq
  step with (bit_len_spec H ha.fine) as ⟨n, hn, _⟩
  step with (bit_len_spec H hb.fine) as ⟨k, hk, _⟩
  have price : productPrice (bits (num H a).m) (bits (num H b).m) = productPrice n.val k.val := by rw [hn, hk]; rfl
  have accept : ¬ ((num H a).m ≠ 0 ∧ (num H b).m ≠ 0 ∧
      (B < bits (num H a).m + bits (num H b).m ∨ X ≤ |(num H a).e + (num H b).e|)) →
      cost.product n k ⦃ c => Answer (mulPrice (num H a) (num H b)) (.Ok c) ⦄ := by
    intro h
    step with (product_spec n k (by omega) (by omega)) as ⟨c, hc⟩
    unfold mulPrice; rw [ite_eq_right h, price]; exact ⟨c, rfl, hc⟩
  have reject : H.val a.mant ≠ 0 → H.val b.mant ≠ 0 →
      (B < bits (num H a).m + bits (num H b).m ∨ X ≤ |(num H a).e + (num H b).e|) →
      Answer (mulPrice (num H a) (num H b)) (.Err .Range) := by
    intro h0 h1 h
    unfold mulPrice; rw [ite_eq_left ⟨h0, h1, h⟩]; rfl
  have hba : bits (num H a).m = n.val := hn.symm
  have hbb : bits (num H b).m = k.val := hk.symm
  split
  · next h =>
    have h0 : H.val a.mant ≠ 0 := fun h' => by simp [(word_zero hn).mpr h'] at h
    split
    · next h' =>
      have h1 : H.val b.mant ≠ 0 := fun h2 => by simp [(word_zero hk).mpr h2] at h'
      step as ⟨e, he⟩
      step as ⟨i, hi⟩
      simp only [max_bits, exp_limit, bind_ok]
      split
      · next h2 =>
        have h2 : 2^28 < i.val := by scalar_tac
        rw [WP.spec_ok]; exact reject h0 h1 (Or.inl (by omega))
      · next h2 =>
        have h2 : i.val ≤ 2^28 := by scalar_tac
        step as ⟨i3, hi3⟩
        split
        · next h3 =>
          have h3 : e.val ≤ -2^62 := by scalar_tac
          rw [WP.spec_ok]; exact reject h0 h1 (Or.inr (by rw [hxa, hxb, abs_of_neg (by omega)]; omega))
        · next h3 =>
          have h3 : -2^62 < e.val := by scalar_tac
          split
          · next h4 =>
            have h4 : 2^62 ≤ e.val := by scalar_tac
            rw [WP.spec_ok]; exact reject h0 h1 (Or.inr (by rw [hxa, hxb, abs_of_pos (by omega)]; omega))
          · next h4 =>
            have h4 : e.val < 2^62 := by scalar_tac
            step with (accept (by
              rintro ⟨-, -, h | h⟩
              · omega
              · rw [hxa, hxb] at h
                have := abs_lt.mpr (⟨by omega, by omega⟩ : -(2^62) < a.exp.val + b.exp.val ∧ a.exp.val + b.exp.val < 2^62)
                omega)) as ⟨c, hc⟩
            exact hc
    · next h' =>
      have h1 : H.val b.mant = 0 := by
        by_contra h2; exact h' (by simp only [bne_iff_ne, ne_eq]; exact fun h3 => h2 ((word_zero hk).mp h3))
      step with (accept (fun h => h.2.1 h1)) as ⟨c, hc⟩
      exact hc
  · next h =>
    have h0 : H.val a.mant = 0 := by
      by_contra h2; exact h (by simp only [bne_iff_ne, ne_eq]; exact fun h3 => h2 ((word_zero hn).mp h3))
    step with (accept (fun h => h.1 h0)) as ⟨c, hc⟩
    exact hc

/-- The value of a number whose mantissa is zero, and the other way round. -/
theorem value_zero {d : dyadic.Dyadic} (h : H.val d.mant = 0) : value H d = 0 := (value_zero_iff _).mpr h

/-- A product of two odd numbers in range. -/
theorem product_valid {m n e : ℤ} (hm : m % 2 = 1) (hn : n % 2 = 1) (hb : bits m + bits n ≤ 2^28)
    (he : -2^62 < e ∧ e < 2^62) : (⟨m * n, e⟩ : Num).Valid := by
  refine Or.inr ⟨?_, le_trans (bits_mul_le m n) hb, he⟩
  show m * n % 2 = 1
  rw [Int.mul_emod, hm, hn]; rfl

/-- **`mul`** charges the reference's price and gives a · b. -/
theorem mul_spec {M : Type} (I : meter.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (mulPrice (num H a) (num H b)) (fun d => Good H d ∧ value H d = value H a * value H b)
      (dyadic.Dyadic.mul I a b m) := by
  refine paid I m (mul_cost_spec H ha hb) fun hp => ?_
  obtain ⟨z, hz, hgz, hnz⟩ := of_spec (zero_spec H)
  have hvz : value H z = 0 := value_zero H (congrArg Num.m hnz)
  unfold dyadic.Dyadic.is_zero
  simp only [show rezanova_bigint.repr.BigInt.is_zero a.mant = _ from H.is_zero ha.fine,
    show rezanova_bigint.repr.BigInt.is_zero b.mant = _ from H.is_zero hb.fine, bind_ok, hz]
  by_cases h0 : H.val a.mant = 0
  · exact ⟨z, ⟨hgz, by rw [hvz, value_zero H h0, zero_mul]⟩, fun m' => by simp [h0]⟩
  by_cases h1 : H.val b.mant = 0
  · exact ⟨z, ⟨hgz, by rw [hvz, value_zero H h1, mul_zero]⟩, fun m' => by simp [h0, h1]⟩
  have hea := ha.exp_lt; have heb := hb.exp_lt
  have hlim : bits (H.val a.mant) + bits (H.val b.mant) ≤ 2^28 ∧ |a.exp.val + b.exp.val| < 2^62 := by
    by_contra h
    apply hp; unfold mulPrice
    refine ite_eq_left ⟨h0, h1, ?_⟩
    rw [not_and_or, not_le, not_lt] at h; exact h
  obtain ⟨hl, he⟩ := hlim
  rw [abs_lt] at he
  obtain ⟨e, hse, hve⟩ := of_spec (x := a.exp + b.exp) (p := fun e => e.val = a.exp.val + b.exp.val) (by
    step as ⟨e, h⟩; exact h)
  obtain ⟨x, hx, hf, hv⟩ := of_spec (mul_big_spec H ha.fine hb.fine (by omega))
  refine ⟨{ exp := e, mant := x }, ⟨⟨hf, ?_⟩, ?_⟩, fun m' => by simp [h0, h1, hse, hx]⟩
  · show (⟨H.val x, e.val⟩ : Num).Valid
    rw [hv]; exact product_valid (ha.odd h0) (hb.odd h1) hl (by omega)
  · show (H.val x : ℚ) * 2^e.val = (H.val a.mant * 2^a.exp.val) * (H.val b.mant * 2^b.exp.val)
    rw [hv, hve, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]; push_cast; ring

end Dyadics
