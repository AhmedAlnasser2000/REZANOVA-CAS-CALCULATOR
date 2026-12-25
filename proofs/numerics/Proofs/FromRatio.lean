-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `from_ratio` of `Dyadic`: a fraction n/d becomes a number exactly when it is one. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.Ratio
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-- **When is n/d a number m·2^e?** For odd parts N and D of n and d: exactly when D divides N. -/
theorem fraction_exact {N D : ℤ} (hD : D % 2 = 1) {s t : ℕ} :
    (∃ m e : ℤ, ((N * 2^s : ℤ) : ℚ) / ((D * 2^t : ℤ) : ℚ) = m * 2^e) ↔ D ∣ N := by
  have two : (2:ℚ) ≠ 0 := by norm_num
  have hD0 : (D:ℚ) ≠ 0 := by
    have : D ≠ 0 := by rintro rfl; norm_num at hD
    exact_mod_cast this
  constructor
  · rintro ⟨m, e, h⟩
    -- Clear the powers of two on both sides: N · 2^i = m · D · 2^j.
    have key : ∃ i j : ℕ, N * 2^i = m * D * 2^j := by
      refine ⟨s + (-e).toNat, t + e.toNat, ?_⟩
      have he : e = (e.toNat : ℤ) - ((-e).toNat : ℤ) := by omega
      have h2 : (N:ℚ) * 2^s = m * (2:ℚ)^e * (D * 2^t) := by
        rw [← h]; push_cast; field_simp
      have : (N:ℚ) * 2^(s + (-e).toNat) = m * D * 2^(t + e.toNat) := by
        rw [pow_add, ← mul_assoc, h2, pow_add]
        nth_rewrite 1 [he]
        rw [zpow_sub₀ two, zpow_natCast, zpow_natCast]
        field_simp
      exact_mod_cast this
    obtain ⟨i, j, h⟩ := key
    have cop : IsCoprime D ((2:ℤ)^i) := IsCoprime.pow_right ⟨1, -(D / 2), by omega⟩
    exact cop.dvd_of_dvd_mul_right ⟨m * 2^j, by rw [h]; ring⟩
  · rintro ⟨q, rfl⟩
    refine ⟨q, (s:ℤ) - t, ?_⟩
    rw [zpow_sub₀ two, zpow_natCast, zpow_natCast]; push_cast; field_simp

/-- What `from_ratio` promises. `None`: the denominator is zero, or no number m·2^e equals n/d. `Some`: the number is n/d. -/
def FromRatio (n d : ℤ) (r : Option dyadic.Dyadic) : Prop :=
  match r with
  | none => d = 0 ∨ ¬ ∃ m e : ℤ, (n:ℚ) / d = m * 2^e
  | some x => d ≠ 0 ∧ Good H x ∧ value H x = (n:ℚ) / d

/-- **`from_ratio`** charges the reference's price, and finds the number equal to n/d whenever there is one. -/
theorem from_ratio_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {n d : Big} (hn : H.fine n) (hd : H.fine d) :
    Paid I m (fromRatioPrice (H.val n) (H.val d)) (FromRatio H (H.val n) (H.val d))
      (dyadic.Dyadic.from_ratio I n d m) := by
  refine paid I m (from_ratio_cost_spec H hn hd) fun hp => ?_
  have hB := B_eq
  have hlim : bits (H.val n) ≤ 2^28 ∧ bits (H.val d) ≤ 2^28 := by
    by_contra hc; apply hp; same_branch fromRatioPrice
  obtain ⟨hbn, hbd⟩ := hlim
  obtain ⟨z, hz, hgz, hnz⟩ := of_spec (zero_spec H)
  have small : ∀ {x : Big}, bits (H.val x) ≤ 2^28 → H.val x ≠ 0 → -2^62 < (0#i64).val ∧
      (∀ t : ℕ, (2:ℤ)^t ∣ H.val x → (0#i64).val + t < 2^62) ∧ (bits (H.val x) ≤ 2^28 ∨ H.val x % 2 = 0) := by
    intro x hb h0
    refine ⟨by norm_num, fun t ht => ?_, Or.inl hb⟩
    have := zeros_lt h0 ht
    show (0:ℤ) + t < 2^62
    omega
  obtain ⟨N, hN, hgN, -, -, hN1⟩ := of_spec (shortest_spec H hn (e := 0#i64) (by omega) (small hbn))
  obtain ⟨D, hD, hgD, -, -, hD1⟩ := of_spec (shortest_spec H hd (e := 0#i64) (by omega) (small hbd))
  simp only [show rezanova_bigint.repr.BigInt.is_zero n = _ from H.is_zero hn,
    show rezanova_bigint.repr.BigInt.is_zero d = _ from H.is_zero hd, bind_ok, hz, clone_big H hn, clone_big H hd, hN, hD]
  by_cases hd0 : H.val d = 0
  · exact ⟨none, Or.inl hd0, fun m' => by simp [hd0]⟩
  by_cases hn0 : H.val n = 0
  · exact ⟨some z, ⟨hd0, hgz, by simp [value, Num.value, hnz, hn0]⟩, fun m' => by simp [hd0, hn0]⟩
  obtain ⟨s, hs, hns⟩ := hN1 hn0
  obtain ⟨t, ht, hdt⟩ := hD1 hd0
  have hs : N.exp.val = s := by rw [hs]; simp
  have ht : D.exp.val = t := by rw [ht]; simp
  have hN0 : H.val N.mant ≠ 0 := fun h => hn0 (by rw [hns, h, zero_mul])
  have hD0 : H.val D.mant ≠ 0 := fun h => hd0 (by rw [hdt, h, zero_mul])
  have hoddN := hgN.odd hN0
  have hoddD := hgD.odd hD0
  have hbN := hgN.bits_le; have hbD := hgD.bits_le
  have exact_iff := fraction_exact (N := H.val N.mant) hoddD (s := s) (t := t)
  rw [← hns, ← hdt] at exact_iff
  obtain ⟨i, hi, hvi, _⟩ := of_spec (bit_len_spec H hgD.fine)
  obtain ⟨j, hj, hvj, _⟩ := of_spec (bit_len_spec H hgN.fine)
  simp only [hi, hj, bind_ok]
  by_cases hlen : j.val < i.val
  · refine ⟨none, Or.inr ?_, fun m' => by simp [hd0, hn0, hlen]⟩
    rw [exact_iff]
    intro hdiv
    have := bits_dvd_le hdiv hN0
    omega
  obtain ⟨(q : Big), o, hqo, hfq, hvq, ho⟩ := H.div_cmp hgN.fine hgD.fine (by omega) hD0
  have hqo : rezanova_bigint.division.BigInt.checked_div_trunc_cmp N.mant D.mant = ok (some (q, o)) := hqo
  rw [hvq, side_of_rest _ hD0] at ho
  simp only [hqo, bind_ok]
  by_cases hr : Int.tmod (H.val N.mant) (H.val D.mant) = 0
  · have ho : o = .eq := by rw [ho, ite_eq_left hr]
    have hdiv : H.val D.mant ∣ H.val N.mant := Int.dvd_of_tmod_eq_zero hr
    have hNq : H.val N.mant = H.val q * H.val D.mant := by rw [hvq]; exact (Int.tdiv_mul_cancel hdiv).symm
    have hen := hgN.exp_lt; have hed := hgD.exp_lt
    obtain ⟨e, he, hve⟩ := of_spec (x := N.exp - D.exp) (p := fun e => e.val = N.exp.val - D.exp.val) (by
      step as ⟨e, h⟩; exact h)
    refine ⟨some { exp := e, mant := q }, ⟨hd0, ⟨hfq, Or.inr ⟨?_, ?_, ?_⟩⟩, ?_⟩,
      fun m' => by simp [hd0, hn0, hlen, ho, he]⟩
    · show H.val q % 2 = 1
      rcases Int.emod_two_eq_zero_or_one (H.val q) with h | h
      · rw [hNq, Int.mul_emod, h] at hoddN; simp at hoddN
      · exact h
    · show bits (H.val q) ≤ 2^28
      exact le_trans (bits_dvd_le ⟨H.val D.mant, hNq⟩ hN0) hbN
    · show -2^62 < e.val ∧ e.val < 2^62
      omega
    · show (H.val q : ℚ) * 2^e.val = _
      have two : (2:ℚ) ≠ 0 := by norm_num
      have hD' : (H.val D.mant : ℚ) ≠ 0 := by exact_mod_cast hD0
      rw [hns, hdt, hNq, hve, hs, ht, zpow_sub₀ two, zpow_natCast, zpow_natCast]; push_cast; field_simp
  · have ho : o = .gt ∨ o = .lt := by rw [ho, ite_eq_right hr]; split <;> simp
    refine ⟨none, Or.inr ?_, fun m' => by rcases ho with ho | ho <;> simp [hd0, hn0, hlen, ho]⟩
    rw [exact_iff]
    intro hdiv
    exact hr (Int.tmod_eq_zero_of_dvd hdiv)

end Dyadics
