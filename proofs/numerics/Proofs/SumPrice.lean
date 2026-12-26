-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- When `add` and `sub` of `Dyadic` refuse, and what they charge: `Exact.addPrice`. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-! ### The price -/

theorem add_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Priced (addPrice (num H a) (num H b)) (dyadic.Dyadic.add_cost a b) := by
  apply priced_of_spec
  unfold dyadic.Dyadic.add_cost
  have hla := ha.bits_le; have hlb := hb.bits_le
  have hea := ha.exp_lt; have heb := hb.exp_lt
  have hma : (num H a).m = H.val a.mant := rfl
  have hmb : (num H b).m = H.val b.mant := rfl
  have hxa : (num H a).e = a.exp.val := rfl
  have hxb : (num H b).e = b.exp.val := rfl
  have hba : bits (num H a).m = bits (H.val a.mant) := rfl
  have hbb : bits (num H b).m = bits (H.val b.mant) := rfl
  step with (bit_len_spec H ha.fine) as ⟨n, hn, _⟩
  step with (bit_len_spec H hb.fine) as ⟨k, hk, _⟩
  split
  · next h =>
    have h0 := (word_zero hn).mp h
    step with (one_pass_spec k) as ⟨c, hc⟩
    rw [show addPrice (num H a) (num H b) = some (onePass k.val) from by rw [hk, ← hmb]; same_branch addPrice]
    exact ⟨c, rfl, hc⟩
  · next h =>
    have h0 : H.val a.mant ≠ 0 := fun h' => h ((word_zero hn).mpr h')
    split
    · next h' =>
      have h1 := (word_zero hk).mp h'
      step with (one_pass_spec n) as ⟨c, hc⟩
      rw [show addPrice (num H a) (num H b) = some (onePass n.val) from by rw [hn, ← hma]; same_branch addPrice]
      exact ⟨c, rfl, hc⟩
    · next h' =>
      have h1 : H.val b.mant ≠ 0 := fun h2 => h' ((word_zero hk).mpr h2)
      have hpa := bits_pos h0; have hpb := bits_pos h1
      split
      · next he =>
        have he : a.exp.val = b.exp.val := by rw [he]
        have hl : (if n ≥ k then ok n else ok k : Result U64) ⦃ l => l.val = max n.val k.val ⦄ := by
          split <;> simp <;> scalar_tac
        step with hl as ⟨l, hl⟩
        have hc := cast_up (k := l) (by omega)
        step as ⟨i, hi⟩
        rw [← hi] at hc
        simp only [exp_limit, bind_ok]
        step as ⟨i2, hi2⟩
        have hi2 : i2.val = 2^62 - l.val := by scalar_tac
        split
        · next h2 =>
          have h2 : 2^62 - (l.val : ℤ) ≤ a.exp.val := by scalar_tac
          rw [show addPrice (num H a) (num H b) = none from by same_branch addPrice, WP.spec_ok]
          rfl
        · next h2 =>
          have h2 : a.exp.val < 2^62 - (l.val : ℤ) := by scalar_tac
          step as ⟨i3, hi3⟩
          step with (sum_spec i3) as ⟨c, hc'⟩
          rw [show addPrice (num H a) (num H b) = some (sumPrice i3.val) from by
            rw [hi3, hl, hn, hk, ← hma, ← hmb]; same_branch addPrice]
          exact ⟨c, rfl, hc'⟩
      · next he =>
        have he : a.exp.val ≠ b.exp.val := fun h => he (IScalar.eq_of_val_eq h)
        have hg : (if a.exp > b.exp then do
              let i ← a.exp - b.exp
              ok (i, n, k)
            else do
              let i ← b.exp - a.exp
              ok (i, k, n) : Result (I64 × U64 × U64))
            ⦃ r => r.1.val = |a.exp.val - b.exp.val| ∧
              r.1.val + r.2.1.val + min a.exp.val b.exp.val = max a.exp.val b.exp.val + r.2.1.val ∧
              (max (r.1.val + r.2.1.val) r.2.2.val : ℤ) =
                max (a.exp.val + n.val) (b.exp.val + k.val) - min a.exp.val b.exp.val ∧ r.2.1.val ≤ 2^28 ∧
              r.2.2.val ≤ 2^28 ⦄ := by
          split
          · next h2 =>
            have h2 : b.exp.val < a.exp.val := by scalar_tac
            step as ⟨i, hi⟩
            rw [abs_of_pos (by omega)]
            omega
          · next h2 =>
            have h2 : a.exp.val < b.exp.val := by
              have : a.exp.val ≤ b.exp.val := by scalar_tac
              omega
            step as ⟨i, hi⟩
            rw [abs_of_neg (by omega)]
            omega
        step with hg as ⟨gap, high, low, h2, h3, h4, h5, h6⟩
        have hgp : 0 < gap.val := by rw [h2]; exact abs_pos.mpr (by omega)
        have hc := cast_down (k := gap) (by omega)
        step as ⟨g, hg'⟩
        rw [← hg'] at hc
        simp only [max_bits, bind_ok]
        split
        · next h7 =>
          have h7 : 2^28 < g.val := by scalar_tac
          have : (B:ℤ) < span (num H a) (num H b) := by
            have := B_eq
            simp only [span, hma, hmb, hxa, hxb, ← hn, ← hk]; omega
          rw [show addPrice (num H a) (num H b) = none from by same_branch addPrice, WP.spec_ok]
          rfl
        · next h7 =>
          have h7 : g.val ≤ 2^28 := by scalar_tac
          step as ⟨i1, hi1⟩
          have hl : (if i1 ≥ low then ok i1 else ok low : Result U64) ⦃ l => l.val = max i1.val low.val ⦄ := by
            split <;> simp <;> scalar_tac
          step with hl as ⟨l, hl⟩
          have hl' : l.val ≤ 2^30 := by omega
          step as ⟨sp, hsp⟩
          have hs : (sp.val : ℤ) = span (num H a) (num H b) := by
            simp only [span, hma, hmb, hxa, hxb, ← hn, ← hk]; omega
          split
          · next h8 =>
            have h8 : 2^28 < sp.val := by scalar_tac
            have : (B:ℤ) < span (num H a) (num H b) := by have := B_eq; omega
            rw [show addPrice (num H a) (num H b) = none from by same_branch addPrice, WP.spec_ok]
            rfl
          · next h8 =>
            have h8 : sp.val ≤ 2^28 := by scalar_tac
            have : ¬ (B:ℤ) < span (num H a) (num H b) := by have := B_eq; omega
            step with (sum_spec sp) as ⟨c, hc'⟩
            rw [show addPrice (num H a) (num H b) = some (sumPrice sp.val) from by
              rw [show sp.val = (span (num H a) (num H b)).toNat by omega]; same_branch addPrice]
            exact ⟨c, rfl, hc'⟩

end Dyadics
