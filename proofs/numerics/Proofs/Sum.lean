-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `add` and `sub` of `Dyadic` do what `Exact.addPrice` says and give a ± b in its one form. -/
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
    step with (one_pass_spec k (by omega)) as ⟨c, hc⟩
    rw [show addPrice (num H a) (num H b) = some (onePass k.val) from by rw [hk, ← hmb]; same_branch addPrice]
    exact ⟨c, rfl, hc⟩
  · next h =>
    have h0 : H.val a.mant ≠ 0 := fun h' => h ((word_zero hn).mpr h')
    split
    · next h' =>
      have h1 := (word_zero hk).mp h'
      step with (one_pass_spec n (by omega)) as ⟨c, hc⟩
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
          step with (sum_spec i3 (by omega)) as ⟨c, hc'⟩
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
            step with (sum_spec sp (by omega)) as ⟨c, hc'⟩
            rw [show addPrice (num H a) (num H b) = some (sumPrice sp.val) from by
              rw [show sp.val = (span (num H a) (num H b)).toNat by omega]; same_branch addPrice]
            exact ⟨c, rfl, hc'⟩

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

/-- Aligning changes nothing: m·2^e = (m·2^k)·2^f for e = f + k. -/
theorem aligned_value (m : ℤ) {e f : ℤ} {k : ℕ} (h : e = f + k) : ((m * 2^k : ℤ) : ℚ) * 2^f = m * 2^e := by
  rw [h, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0), zpow_natCast]; push_cast; ring

theorem combine_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (minus : Bool)
    (hp : addPrice (num H a) (num H b) ≠ none) :
    dyadic.Dyadic.combine a b minus ⦃ d =>
      Good H d ∧ value H d = value H a + sgn minus * value H b ⦄ := by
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
    exact ⟨ha, by rw [vb, h1]; simp⟩
  · next h =>
    have h1 : H.val b.mant ≠ 0 := by rw [hz] at h; simpa using h
    have hoddb := hb.odd h1
    step with (is_zero_spec H ha.fine) as ⟨z', hz'⟩
    split
    · next h' =>
      have h0 : H.val a.mant = 0 := by rw [hz'] at h'; simpa using h'
      have key : ∀ y : Big, H.fine y → H.val y = sgn minus * H.val b.mant →
          Good H { b with mant := y } ∧ value H { b with mant := y } = value H a + sgn minus * value H b := by
        intro y hf hv
        refine ⟨⟨hf, Or.inr ⟨?_, ?_, heb⟩⟩, ?_⟩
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
          omega, Or.inr heven⟩)) as ⟨d, hg, hval, _⟩
        refine ⟨hg, ?_⟩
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
            (by rw [hv, hvy]) (by omega) h0 (sgn_odd minus hoddb) (by rw [bits_sgn]; omega) heb⟩, ?_⟩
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
            (by rw [hv, hvy]; ring) (by omega) h1' hodda (by rw [bits_sgn]; omega) hea⟩, ?_⟩
          show (H.val x : ℚ) * 2^a.exp.val = _
          rw [hv, hvy, va, vb, ← aligned_value (H.val b.mant) (e := b.exp.val) (f := a.exp.val) (k := g.val) (by omega)]
          push_cast; ring

/-- **`add`** charges the reference's price and gives a + b. -/
theorem add_spec {M : Type} (I : meter.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (addPrice (num H a) (num H b)) (fun d => Good H d ∧ value H d = value H a + value H b)
      (dyadic.Dyadic.add I a b m) := by
  refine paid I m (add_cost_spec H ha hb) (work := fun m' => do
    let d ← dyadic.Dyadic.combine a b false
    ok (.Ok d, m')) fun hp => ?_
  obtain ⟨d, hd, hg, hv⟩ := of_spec (combine_spec H ha hb false hp)
  exact ⟨d, ⟨hg, by rw [hv]; simp [sgn]⟩, fun m' => by simp [hd]⟩

/-- **`sub`** charges the reference's price and gives a − b. -/
theorem sub_spec {M : Type} (I : meter.Meter M) (m : M) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) :
    Paid I m (addPrice (num H a) (num H b)) (fun d => Good H d ∧ value H d = value H a - value H b)
      (dyadic.Dyadic.sub I a b m) := by
  refine paid I m (add_cost_spec H ha hb) (work := fun m' => do
    let d ← dyadic.Dyadic.combine a b true
    ok (.Ok d, m')) fun hp => ?_
  obtain ⟨d, hd, hg, hv⟩ := of_spec (combine_spec H ha hb true hp)
  exact ⟨d, ⟨hg, by rw [hv]; simp [sgn]; ring⟩, fun m' => by simp [hd]⟩

end Dyadics
