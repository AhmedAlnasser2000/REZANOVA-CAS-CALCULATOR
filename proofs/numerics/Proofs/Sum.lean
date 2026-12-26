-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `add`, `sub` and `midpoint` of `Dyadic` do what `Exact.addPrice` says and give a ± b in its one form. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.SumPrice
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-! ### The work -/

theorem bits_sgn (minus : Bool) (z : ℤ) : bits (sgn minus * z) = bits z := by
  cases minus <;> simp [sgn, bits_neg]

theorem sgn_odd (minus : Bool) {z : ℤ} (h : z % 2 = 1) : (sgn minus * z) % 2 = 1 := by
  cases minus <;> simp [sgn] <;> omega

/-- Two aligned numbers, one odd and one shifted by at least one bit, make an odd sum within the span. -/
theorem aligned_valid {z m n f : ℤ} {k : ℕ} (hz : z = m * 2^k + n) (hk : 0 < k) (hm : m ≠ 0) (hn : n % 2 = 1)
    (hs : max (bits m + k) (bits n) + 1 ≤ 2^28) (hf : -2^62 < f ∧ f < 2^62) : (⟨z, f⟩ : Num).Valid := by
  refine Or.inr ⟨?_, ?_, hf⟩
  · obtain ⟨j, rfl⟩ := Nat.exists_eq_succ_of_ne_zero hk.ne'
    show z % 2 = 1
    rw [hz, Nat.succ_eq_add_one, pow_succ, ← mul_assoc]; omega
  · show bits z ≤ 2^28
    rw [hz]
    have := bits_add_le (a := m * 2^k) (b := n) (n := max (bits m + k) (bits n))
      (by rw [bits_shift hm]; exact le_max_left _ _) (le_max_right _ _)
    omega

theorem combine_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (minus : Bool)
    (hp : addPrice (num H a) (num H b) ≠ none) :
    dyadic.Dyadic.combine a b minus ⦃ d =>
      Good H d ∧ value H d = value H a + sgn minus * value H b ∧
        (H.val d.mant ≠ 0 → min a.exp.val b.exp.val ≤ d.exp.val) ⦄ := by
  unfold dyadic.Dyadic.combine dyadic.Dyadic.is_zero
  have hla := ha.bits_le; have hlb := hb.bits_le
  have hea := ha.exp_lt; have heb := hb.exp_lt
  have hX := X_eq; have hB := B_eq
  have va : value H a = (H.val a.mant : ℚ) * 2^a.exp.val := rfl
  have vb : value H b = (H.val b.mant : ℚ) * 2^b.exp.val := rfl
  have limits : H.val a.mant ≠ 0 → H.val b.mant ≠ 0 →
      (a.exp.val = b.exp.val → a.exp.val + max (bits (H.val a.mant)) (bits (H.val b.mant)) < 2^62) ∧
      (a.exp.val ≠ b.exp.val → span (num H a) (num H b) ≤ 2^28) := by
    intro h0 h1
    have h0 : (num H a).m ≠ 0 := h0
    have h1 : (num H b).m ≠ 0 := h1
    show ((num H a).e = (num H b).e → (num H a).e + max (bits (num H a).m) (bits (num H b).m) < 2^62) ∧
      ((num H a).e ≠ (num H b).e → _)
    unfold addPrice at hp
    rw [ite_eq_right h0, ite_eq_right h1] at hp
    constructor
    · intro he; rw [ite_eq_left he] at hp
      by_contra h; exact hp (ite_eq_left (by omega))
    · intro he; rw [ite_eq_right he] at hp
      by_contra h; exact hp (ite_eq_left (by omega))
  step with (is_zero_spec H hb.fine) as ⟨z, hz⟩
  split
  · next h =>
    have h1 : H.val b.mant = 0 := by rw [hz] at h; simpa using h
    rw [clone_spec H ha.fine, WP.spec_ok]
    exact ⟨ha, by rw [vb, h1]; simp, fun _ => min_le_left _ _⟩
  · next h =>
    have h1 : H.val b.mant ≠ 0 := by rw [hz] at h; simpa using h
    have hoddb := hb.odd h1
    step with (is_zero_spec H ha.fine) as ⟨z', hz'⟩
    split
    · next h' =>
      have h0 : H.val a.mant = 0 := by rw [hz'] at h'; simpa using h'
      have key : ∀ y : Big, H.fine y → H.val y = sgn minus * H.val b.mant →
          Good H { b with mant := y } ∧ value H { b with mant := y } = value H a + sgn minus * value H b ∧
            (H.val y ≠ 0 → min a.exp.val b.exp.val ≤ b.exp.val) := by
        intro y hf hv
        refine ⟨⟨hf, Or.inr ⟨?_, ?_, heb⟩⟩, ?_, fun _ => min_le_right _ _⟩
        · show H.val y % 2 = 1; rw [hv]; exact sgn_odd minus hoddb
        · show bits (H.val y) ≤ 2^28; rw [hv, bits_sgn]; exact hlb
        · show (H.val y : ℚ) * 2^b.exp.val = _
          rw [hv, va, vb, h0]; push_cast; ring
      cases minus
      · simp only [Bool.false_eq_true, ↓reduceIte]
        rw [clone_big H hb.fine, bind_ok, WP.spec_ok]
        exact key b.mant hb.fine (by simp [sgn])
      · simp only [↓reduceIte]
        step with (neg_spec H hb.fine) as ⟨y, hf, hv⟩
        exact key y hf (by rw [hv]; simp [sgn])
    · next h' =>
      have h0 : H.val a.mant ≠ 0 := by rw [hz'] at h'; simpa using h'
      have hodda := ha.odd h0
      obtain ⟨lim1, lim2⟩ := limits h0 h1
      split
      · next he =>
        have he : a.exp.val = b.exp.val := by rw [he]
        have lim := lim1 he
        step with (signed_sum_spec H ha.fine hb.fine (by omega) (by omega) minus) as ⟨x, hf, hv⟩
        have hbx : bits (H.val x) ≤ max (bits (H.val a.mant)) (bits (H.val b.mant)) + 1 := by
          rw [hv]
          exact bits_add_le (le_max_left _ _) (by rw [bits_sgn]; exact le_max_right _ _)
        have heven : H.val x % 2 = 0 := by
          have := sgn_odd minus hoddb
          rw [hv]; omega
        step with (shortest_spec H hf (by omega) (e := a.exp) (fun hx => ⟨hea.1, fun t ht => by
          have := zeros_lt hx ht
          omega, Or.inr heven⟩)) as ⟨d, hg, hval, hx0, hx1⟩
        refine ⟨hg, ?_, fun hd => ?_⟩
        swap
        · obtain ⟨t, ht, -⟩ := hx1 (fun h => hd (hx0 h))
          omega
        rw [hval, va, vb, ← he]
        show (H.val x : ℚ) * 2^a.exp.val = _
        rw [hv]; push_cast; ring
      · next he =>
        have he : a.exp.val ≠ b.exp.val := fun h => he (IScalar.eq_of_val_eq h)
        have lim := lim2 he
        have hspan : span (num H a) (num H b) = max (a.exp.val + bits (H.val a.mant)) (b.exp.val + bits (H.val b.mant))
          - min a.exp.val b.exp.val + 1 := rfl
        split
        · next hlt =>
          have hlt : b.exp.val < a.exp.val := by scalar_tac
          step as ⟨i, hi⟩
          have hc := cast_down (k := i) (by omega)
          step as ⟨g, hg⟩
          rw [← hg] at hc
          have hpa := bits_pos h0
          step with (shl_spec H ha.fine (k := g) (by omega)) as ⟨y, hfy, hvy⟩
          have hby : bits (H.val y) = bits (H.val a.mant) + g.val := by rw [hvy, bits_shift h0]
          step with (signed_sum_spec H hfy hb.fine (by omega) (by omega) minus) as ⟨x, hf, hv⟩
          refine ⟨⟨hf, aligned_valid (m := H.val a.mant) (n := sgn minus * H.val b.mant) (k := g.val)
            (by rw [hv, hvy]) (by omega) h0 (sgn_odd minus hoddb) (by rw [bits_sgn]; omega) heb⟩, ?_, fun _ => min_le_right _ _⟩
          show (H.val x : ℚ) * 2^b.exp.val = _
          rw [hv, hvy, va, vb, ← aligned_value (H.val a.mant) (e := a.exp.val) (f := b.exp.val) (k := g.val) (by omega)]
          push_cast; ring
        · next hlt =>
          have hlt : a.exp.val < b.exp.val := by
            have : a.exp.val ≤ b.exp.val := by scalar_tac
            omega
          step as ⟨i, hi⟩
          have hc := cast_down (k := i) (by omega)
          step as ⟨g, hg⟩
          rw [← hg] at hc
          have hpb := bits_pos h1
          step with (shl_spec H hb.fine (k := g) (by omega)) as ⟨y, hfy, hvy⟩
          have hby : bits (H.val y) = bits (H.val b.mant) + g.val := by rw [hvy, bits_shift h1]
          step with (signed_sum_spec H ha.fine hfy (by omega) (by omega) minus) as ⟨x, hf, hv⟩
          have h1' : sgn minus * H.val b.mant ≠ 0 := by cases minus <;> simpa [sgn] using h1
          refine ⟨⟨hf, aligned_valid (m := sgn minus * H.val b.mant) (n := H.val a.mant) (k := g.val)
            (by rw [hv, hvy]; ring) (by omega) h1' hodda (by rw [bits_sgn]; omega) hea⟩, ?_, fun _ => min_le_left _ _⟩
          show (H.val x : ℚ) * 2^a.exp.val = _
          rw [hv, hvy, va, vb, ← aligned_value (H.val b.mant) (e := b.exp.val) (f := a.exp.val) (k := g.val) (by omega)]
          push_cast; ring

/-- **`add`** charges the reference's price and gives a + b. -/
theorem add_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (addPrice (num H a) (num H b)) (fun d => Good H d ∧ value H d = value H a + value H b)
      (dyadic.Dyadic.add I a b m) := by
  refine paid I m (add_cost_spec H ha hb) (work := fun m' => do
    let d ← dyadic.Dyadic.combine a b false
    ok (.Ok d, m')) fun hp => ?_
  obtain ⟨d, hd, hg, hv, _⟩ := of_spec (combine_spec H ha hb false hp)
  exact ⟨d, ⟨hg, by rw [hv]; simp [sgn]⟩, fun m' => by simp [hd]⟩

/-- **`sub`** charges the reference's price and gives a − b. -/
theorem sub_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (addPrice (num H a) (num H b)) (fun d => Good H d ∧ value H d = value H a - value H b)
      (dyadic.Dyadic.sub I a b m) := by
  refine paid I m (add_cost_spec H ha hb) (work := fun m' => do
    let d ← dyadic.Dyadic.combine a b true
    ok (.Ok d, m')) fun hp => ?_
  obtain ⟨d, hd, hg, hv, _⟩ := of_spec (combine_spec H ha hb true hp)
  exact ⟨d, ⟨hg, by rw [hv]; simp [sgn]; ring⟩, fun m' => by simp [hd]⟩

/-! ### The midpoint -/

theorem midpoint_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Priced (midpointPrice (num H a) (num H b)) (dyadic.Dyadic.midpoint_cost a b) := by
  have hX := X_eq
  obtain ⟨i, hi, hv⟩ := of_spec (x := 1#i64 - 4611686018427387904#i64) (p := fun i => i.val = 1 - 2^62) (by
    step as ⟨i, h⟩; rw [h]; rfl)
  have same : ∀ d : dyadic.Dyadic, d.exp = i ↔ (num H d).e = 1 - X := fun d => by
    rw [hX, ← hv]; exact ⟨fun h => congrArg IScalar.val h, fun h => IScalar.eq_of_val_eq h⟩
  unfold dyadic.Dyadic.midpoint_cost midpointPrice
  simp only [exp_limit, bind_ok, hi]
  by_cases h1 : a.exp = i
  · rw [ite_eq_left h1, ite_eq_left (Or.inl ((same a).mp h1))]; rfl
  · by_cases h2 : b.exp = i
    · rw [ite_eq_right h1, ite_eq_left h2, ite_eq_left (Or.inr ((same b).mp h2))]; rfl
    · rw [ite_eq_right h1, ite_eq_right h2, ite_eq_right (not_or.mpr ⟨fun h => h1 ((same a).mpr h), fun h => h2 ((same b).mpr h)⟩)]
      exact add_cost_spec H ha hb

/-- **`midpoint`** charges the reference's price and gives (a + b) / 2. -/
theorem midpoint_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (midpointPrice (num H a) (num H b)) (fun d => Good H d ∧ value H d = (value H a + value H b) / 2)
      (dyadic.Dyadic.midpoint I a b m) := by
  refine paid I m (midpoint_cost_spec H ha hb) fun hp => ?_
  have hX := X_eq
  unfold midpointPrice at hp
  split at hp
  · exact absurd rfl hp
  · next hlow =>
    obtain ⟨h1, h2⟩ := not_or.mp hlow
    have h1 : a.exp.val ≠ 1 - X := h1
    have h2 : b.exp.val ≠ 1 - X := h2
    have hea := ha.exp_lt; have heb := hb.exp_lt
    obtain ⟨s, hs, hg, hv, hmin⟩ := of_spec (combine_spec H ha hb false hp)
    have hv : value H s = value H a + value H b := by rw [hv]; simp [sgn]
    obtain ⟨z, hz, hgz, hnz⟩ := of_spec (zero_spec H)
    unfold dyadic.Dyadic.is_zero
    simp only [hs, bind_ok, show rezanova_bigint.repr.BigInt.is_zero s.mant = _ from H.is_zero hg.fine, hz]
    by_cases h0 : H.val s.mant = 0
    · refine ⟨z, ⟨hgz, ?_⟩, fun m' => by simp [h0]⟩
      rw [← hv, value_zero H h0, value_zero H (congrArg Num.m hnz), zero_div]
    · have hmin := hmin h0
      have hes := hg.exp_lt
      obtain ⟨e, he, hve⟩ := of_spec (x := s.exp - 1#i64) (p := fun e => e.val = s.exp.val - 1) (by
        step as ⟨e, h⟩; exact h)
      refine ⟨{ exp := e, mant := s.mant }, ⟨⟨hg.fine, Or.inr ⟨hg.odd h0, hg.bits_le, ?_⟩⟩, ?_⟩, fun m' => by simp [h0, he]⟩
      · show -2^62 < e.val ∧ e.val < 2^62
        omega
      · rw [← hv]
        show (H.val s.mant : ℚ) * 2^e.val = (H.val s.mant : ℚ) * 2^s.exp.val / 2
        rw [hve, zpow_sub_one₀ (by norm_num : (2:ℚ) ≠ 0)]; ring

end Dyadics
