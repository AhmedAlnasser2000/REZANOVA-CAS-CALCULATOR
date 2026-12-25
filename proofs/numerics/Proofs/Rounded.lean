-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Rounded numbers without an error bound (`crates/rezanova-numerics/src/rounded.rs`): every operation charges the
reference's fee first, and gives the exact result rounded once to the nearest number of p bits. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Compare
import Proofs.Dyadic
import Proofs.Product
import Proofs.Read
import Proofs.Reference
import Proofs.Round
import Proofs.RoundedCost
import Proofs.Unrounded
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-- `r` is a number our crate can make, and it is q rounded once to the nearest number of p bits. -/
def Near (p : ℕ) (q : ℚ) (r : rounded.Rounded) : Prop := Good H r.value ∧ value H r.value = rnd .near p q

theorem nearest_spec {p : U64} (hp : Precise p.val) {q : ℚ} {x : round.Exact} (h : Ready H p.val q x) :
    rounded.nearest x p ⦃ r => Near H p.val q r ⦄ := by
  unfold rounded.nearest
  step with (ready_round H hp h .Near) as ⟨d, e, h⟩
  obtain ⟨h1, h2, _⟩ := h
  exact ⟨h1, rnd_eq h2⟩

/-! ### What a fee says about the inputs -/

theorem round_range {x : Num} {p : ℕ} (h : ∀ s, roundFee x p ≠ .refuse s) : Precise p ∧ Central x := by
  unfold roundFee at h
  split at h
  · exact absurd rfl (h _)
  · next h' => simpa only [not_or, not_not] using h'

theorem sum_range {x y : Num} {p : ℕ} (h : ∀ s, roundedSumFee x y p ≠ .refuse s) :
    Precise p ∧ Central x ∧ Central y ∧ SumFits x y p := by
  have hB : (B : ℤ) = 2^28 := rfl
  unfold roundedSumFee at h
  split at h
  · exact absurd rfl (h _)
  · next h' =>
    simp only [not_or, not_not, not_lt] at h'
    obtain ⟨h1, h2, h3, h4⟩ := h'
    refine ⟨h1, h2, h3, fun x0 y0 => ?_⟩
    unfold roundedSpan at h4
    rw [ite_eq_right x0, ite_eq_right y0, hB] at h4
    by_cases hge : y.e + bits y.m ≤ x.e + bits x.m
    · rw [ite_eq_left hge] at h4
      rw [ite_eq_left (show x.e + bits x.m ≥ y.e + bits y.m from hge)]
      intro hf; rw [ite_eq_right hf] at h4; omega
    · rw [ite_eq_right hge] at h4
      rw [ite_eq_right (show ¬ x.e + bits x.m ≥ y.e + bits y.m from hge)]
      intro hf; rw [ite_eq_right hf] at h4; omega

theorem mul_range {x y : Num} {p : ℕ} (h : ∀ s, roundedMulFee x y p ≠ .refuse s) :
    Precise p ∧ bits x.m + bits y.m ≤ 2^28 ∧ (x.m ≠ 0 → y.m ≠ 0 → Inside (x.e + y.e)) := by
  have hB : B = 2^28 := rfl
  unfold roundedMulFee at h
  split at h
  · exact absurd rfl (h _)
  · next h' =>
    simp only [not_or, not_not, not_lt, hB] at h'
    exact ⟨h'.1, h'.2.1, fun x0 y0 => by by_contra hc; exact h'.2.2 ⟨x0, y0, hc⟩⟩

theorem div_range {x y : Num} {p : ℕ} (h : ∀ s, roundedDivFee x y p ≠ .refuse s) :
    Precise p ∧ y.m ≠ 0 ∧ max (bits x.m) (bits y.m + p + 2) ≤ 2^28 ∧ (x.m ≠ 0 → Inside (x.e - y.e)) := by
  have hB : B = 2^28 := rfl
  unfold roundedDivFee at h
  split at h
  · exact absurd rfl (h _)
  · next h1 =>
    split at h
    · exact absurd rfl (h _)
    · next h2 =>
      split at h
      · exact absurd rfl (h _)
      · next h3 =>
        simp only [not_or, not_lt, hB, dividend] at h3
        exact ⟨not_not.mp h1, h2, h3.1, fun x0 => by by_contra hc; exact h3.2 ⟨x0, hc⟩⟩

/-! ### The operations -/

section
variable {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M)

/-- **`Rounded::new`** rounds a number once. -/
theorem rounded_new_spec {x : dyadic.Dyadic} (hx : Good H x) (p : U64) :
    Charged I m (roundFee (num H x) p.val) (Near H p.val (value H x)) (rounded.Rounded.new I x p m) := by
  refine charged I m (round_cost_spec H hx p) fun hf => ?_
  obtain ⟨hp, hc⟩ := round_range hf
  have hready : Ready H p.val (value H x) { mant := x.mant, exp := x.exp } := by
    have := hx.bits_le
    have h2 := hx.exp_lt
    refine ⟨hx.fine, by show bits (H.val x.mant) ≤ _; omega, ⟨(by omega : -2^62 - 3 + 2 < x.exp.val ∧ x.exp.val < 2^62), fun h0 => ?_⟩, Or.inl rfl⟩
    have h1 := hc h0; unfold Inside at h1
    have h1 : -2^62 + 2^30 < x.exp.val + bits (H.val x.mant) ∧ x.exp.val + bits (H.val x.mant) < 2^62 - 2^30 := h1
    show Roomy 2 x.exp.val (bits (H.val x.mant))
    unfold Roomy; omega
  obtain ⟨⟨d, e⟩, hd, h1, h2, _⟩ := of_spec (ready_round H hp hready .Near)
  exact ⟨{ value := d }, ⟨h1, rnd_eq h2⟩, fun m' => by
    simp only [dyadic.Dyadic.mantissa, dyadic.Dyadic.exponent, bind_ok, show round.round x.mant x.exp p round.Way.Near = ok (d, e) from hd]; rfl⟩

/-- **`add`:** a + b, rounded once. -/
theorem rounded_add_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Charged I m (roundedSumFee (num H a.value) (num H b.value) p.val) (Near H p.val (value H a.value + value H b.value))
      (rounded.Rounded.add I a b p m) := by
  refine charged I m (sum_cost_spec H ha hb p) (work := fun m' => do
    let e ← round.sum a.value b.value false p
    let r2 ← rounded.nearest e p
    ok (.Ok r2, m')) fun hf => ?_
  obtain ⟨hp, ca, cb, hs⟩ := sum_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H ha hb ca cb hp hs false)
  obtain ⟨r, hr, hn⟩ := of_spec (nearest_spec H hp hr)
  exact ⟨r, by simpa [sgn] using hn, fun m' => by simp only [hx, hr, bind_ok]⟩

/-- **`sub`:** a − b, rounded once. -/
theorem rounded_sub_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Charged I m (roundedSumFee (num H a.value) (num H b.value) p.val) (Near H p.val (value H a.value - value H b.value))
      (rounded.Rounded.sub I a b p m) := by
  refine charged I m (sum_cost_spec H ha hb p) (work := fun m' => do
    let e ← round.sum a.value b.value true p
    let r2 ← rounded.nearest e p
    ok (.Ok r2, m')) fun hf => ?_
  obtain ⟨hp, ca, cb, hs⟩ := sum_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H ha hb ca cb hp hs true)
  obtain ⟨r, hr, hn⟩ := of_spec (nearest_spec H hp hr)
  refine ⟨r, ?_, fun m' => by simp only [hx, hr, bind_ok]⟩
  rw [sub_eq_add_neg]; simpa [sgn] using hn

/-- **`mul`:** a · b, rounded once. -/
theorem rounded_mul_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Charged I m (roundedMulFee (num H a.value) (num H b.value) p.val) (Near H p.val (value H a.value * value H b.value))
      (rounded.Rounded.mul I a b p m) := by
  refine charged I m (product_cost_spec H ha hb p) (work := fun m' => do
    let e ← round.product a.value b.value
    let r2 ← rounded.nearest e p
    ok (.Ok r2, m')) fun hf => ?_
  obtain ⟨hp, hs, hr⟩ := mul_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (product_ready H ha hb hs hr p.val)
  obtain ⟨r, hr, hn⟩ := of_spec (nearest_spec H hp hr)
  exact ⟨r, hn, fun m' => by simp only [hx, hr, bind_ok]⟩

/-- **`div`:** a / b, rounded once; `ZeroDivisor` when b is 0. -/
theorem rounded_div_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Charged I m (roundedDivFee (num H a.value) (num H b.value) p.val) (Near H p.val (value H a.value / value H b.value))
      (rounded.Rounded.div I a b p m) := by
  refine charged I m (quotient_cost_spec H ha hb p) (work := fun m' => do
    let e ← round.quotient a.value b.value p
    let r2 ← rounded.nearest e p
    ok (.Ok r2, m')) fun hf => ?_
  obtain ⟨hp, b0, hs, hr⟩ := div_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (quotient_ready H ha hb b0 hp hs hr)
  obtain ⟨r, hr, hn⟩ := of_spec (nearest_spec H hp hr)
  exact ⟨r, hn, fun m' => by simp only [hx, hr, bind_ok]⟩

/-! ### Fractions of integers -/

/-- The unrounded fraction, from the two integers in their shortest form. -/
theorem ratio_ready {n d : Big} (hn : H.fine n) (hd : H.fine d) (d0 : H.val d ≠ 0) {p : U64} (hp : Precise p.val)
    (bn : bits (H.val n) ≤ 2^28) (bd : bits (H.val d) ≤ 2^28) (hs : dividend (H.val n) (H.val d) p.val ≤ 2^28) :
    rounded.ratio n d p ⦃ x => Ready H p.val ((H.val n : ℚ) / H.val d) x ⦄ := by
  unfold rounded.ratio
  -- An integer in its shortest form.
  have form : ∀ {x : Big}, H.fine x → bits (H.val x) ≤ 2^28 → dyadic.shortest x 0#i64 ⦃ y => Good H y ∧ value H y = H.val x ∧
      bits (H.val y.mant) ≤ bits (H.val x) ∧ 0 ≤ y.exp.val ∧ y.exp.val ≤ 2^28 ⦄ := by
    intro x hf hb
    have z : (0#i64 : I64).val = 0 := rfl
    apply WP.spec_mono (shortest_spec H hf (by omega) (e := 0#i64) (fun h0 => ⟨by rw [z]; norm_num, fun t ht => by
      have := zeros_lt h0 ht; rw [z]; omega, Or.inl hb⟩))
    rintro y ⟨h1, h2, h3, h4⟩
    refine ⟨h1, by rw [h2]; simp [Num.value], ?_⟩
    by_cases h0 : H.val x = 0
    · have h5 := h3 h0
      rw [h5, h0, Good.exp_zero h1 h5]; exact ⟨le_refl _, le_refl _, by norm_num⟩
    · obtain ⟨t, e1, e2⟩ := h4 h0
      have m0 : H.val y.mant ≠ 0 := by intro h; rw [h, zero_mul] at e2; exact h0 e2
      have : bits (H.val x) = bits (H.val y.mant) + t := by rw [e2, bits_shift m0]
      rw [z] at e1
      exact ⟨by omega, by omega, by omega⟩
  rw [clone_big H hn, bind_ok]
  step with (form hn bn) as ⟨a, a1, a2, a3, a4, a5⟩
  rw [clone_big H hd, bind_ok]
  step with (form hd bd) as ⟨b, b1, b2, b3, b4, b5⟩
  have b0 : H.val b.mant ≠ 0 := by
    intro h
    have := value_zero H h
    rw [b2] at this; exact d0 (by exact_mod_cast this)
  unfold dividend at hs
  apply WP.spec_mono (quotient_ready H a1 b1 b0 hp (by omega) (fun _ => by unfold Inside; omega))
  intro x hx
  rwa [a2, b2] at hx

theorem ratio_cost_spec {n d : Big} (hn : H.fine n) (hd : H.fine d) (p : U64) :
    Fees (roundedRatioFee (H.val n) (H.val d) p.val) (rounded.ratio_cost n d p) := by
  apply fees_of_spec
  unfold rounded.ratio_cost roundedRatioFee
  have hB : B = 2^28 := rfl
  step with (bit_len_spec H hn) as ⟨m, hm, _⟩
  step with (bit_len_spec H hd) as ⟨k, hk, _⟩
  have k0 := word_zero hk
  step with (is_precision_spec p) as ⟨b1, hb1⟩
  split
  · next h =>
    have h1 := hb1.mp h
    have h1' := h1; unfold Precise at h1'
    simp only [max_bits, bind_ok]
    split
    · next h2 =>
      have h2 : 2^28 < m.val := (UScalar.lt_equiv _ _).mp h2
      rw [ite_eq_left (Or.inr (Or.inl (by omega))), WP.spec_ok]; rfl
    · next h2 =>
      have h2 : ¬ 2^28 < m.val := fun h => h2 ((UScalar.lt_equiv _ _).mpr h)
      split
      · next h3 =>
        have h3 : 2^28 < k.val := (UScalar.lt_equiv _ _).mp h3
        rw [ite_eq_left (Or.inr (Or.inr (by omega))), WP.spec_ok]; rfl
      · next h3 =>
        have h3 : ¬ 2^28 < k.val := fun h => h3 ((UScalar.lt_equiv _ _).mpr h)
        rw [ite_eq_right (show ¬ (¬ Precise p.val ∨ B < bits (H.val n) ∨ B < bits (H.val d)) by
          simp only [h1, not_true_eq_false, false_or, not_or]; omega)]
        split
        · next h4 => rw [ite_eq_left (k0.mp h4), WP.spec_ok]; rfl
        · next h4 =>
          rw [ite_eq_right (mt k0.mpr h4)]
          step with (quotient_shift_spec (m := m) (n := k) (p := p) (by omega) h1.2) as ⟨s, hs⟩
          have hms : m.val + s.val < 2^63 := by omega
          step as ⟨l, hl⟩
          have hl : l.val = dividend (H.val n) (H.val d) p.val := by unfold dividend; omega
          split
          · next h5 =>
            have h5 : 2^28 < l.val := (UScalar.lt_equiv _ _).mp h5
            rw [ite_eq_left (by omega), WP.spec_ok]; rfl
          · next h5 =>
            have h5 : ¬ 2^28 < l.val := fun h => h5 ((UScalar.lt_equiv _ _).mpr h)
            rw [ite_eq_right (by omega), ← hl]
            exact quotient_price (by omega) (by omega) h1.2 hk.symm
  · next h =>
    rw [ite_eq_left (Or.inl (mt hb1.mpr h)), WP.spec_ok]; rfl

theorem ratio_range {n d : ℤ} {p : ℕ} (h : ∀ s, roundedRatioFee n d p ≠ .refuse s) :
    Precise p ∧ d ≠ 0 ∧ bits n ≤ 2^28 ∧ bits d ≤ 2^28 ∧ dividend n d p ≤ 2^28 := by
  have hB : B = 2^28 := rfl
  unfold roundedRatioFee at h
  split at h
  · exact absurd rfl (h _)
  · next h1 =>
    split at h
    · exact absurd rfl (h _)
    · next h2 =>
      split at h
      · exact absurd rfl (h _)
      · next h3 =>
        simp only [not_or, not_not, not_lt, hB] at h1 h3
        exact ⟨h1.1, h2, h1.2.1, h1.2.2, h3⟩

/-- **`from_ratio`:** n / d, rounded once; `ZeroDivisor` when d is 0. -/
theorem rounded_from_ratio_spec {n d : Big} (hn : H.fine n) (hd : H.fine d) (p : U64) :
    Charged I m (roundedRatioFee (H.val n) (H.val d) p.val) (Near H p.val ((H.val n : ℚ) / H.val d))
      (rounded.Rounded.from_ratio I n d p m) := by
  refine charged I m (ratio_cost_spec H hn hd p) (work := fun m' => do
    let e ← rounded.ratio n d p
    let r2 ← rounded.nearest e p
    ok (.Ok r2, m')) fun hf => ?_
  obtain ⟨hp, d0, h1, h2, h3⟩ := ratio_range hf
  obtain ⟨x, hx, hr⟩ := of_spec (ratio_ready H hn hd d0 hp h1 h2 h3)
  obtain ⟨r, hr, hn⟩ := of_spec (nearest_spec H hp hr)
  exact ⟨r, hn, fun m' => by simp only [hx, hr, bind_ok]⟩

/-! ### The nearest integer -/

theorem nearest_integer_cost_spec {a : rounded.Rounded} (ha : Good H a.value) :
    Fees (nearestIntegerFee (num H a.value)) (rounded.Rounded.nearest_integer_cost a) := by
  apply fees_of_spec
  unfold rounded.Rounded.nearest_integer_cost dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hB : (B : ℤ) = 2^28 := rfl
  have hl := ha.bits_le; have he := ha.exp_lt
  have hfee : nearestIntegerFee (num H a.value) = if 0 < a.value.exp.val ∧ (B:ℤ) < bits (H.val a.value.mant) + a.value.exp.val then .refuse .range
      else .pay (sumPrice (bits (H.val a.value.mant) + a.value.exp.val.toNat)) := rfl
  rw [hfee]
  step with (bit_len_spec H ha.fine) as ⟨n, hn, _⟩
  split
  · next h =>
    have h : a.value.exp.val ≤ 0 := (IScalar.le_equiv _ _).mp h
    rw [ite_eq_right (by omega), show a.value.exp.val.toNat = 0 by omega, add_zero, ← hn]
    step with (sum_spec n) as ⟨c, hc⟩
    exact ⟨c, rfl, hc⟩
  · next h =>
    have h : ¬ a.value.exp.val ≤ 0 := fun h' => h ((IScalar.le_equiv _ _).mpr h')
    have hc := cast_down (k := a.value.exp) (by omega)
    simp only [lift, bind_ok, max_bits]
    generalize IScalar.hcast .U64 a.value.exp = e at hc ⊢
    split
    · next h2 =>
      have h2 : 2^28 < e.val := (UScalar.lt_equiv _ _).mp h2
      rw [ite_eq_left (by omega), WP.spec_ok]; rfl
    · next h2 =>
      have h2 : ¬ 2^28 < e.val := fun h => h2 ((UScalar.lt_equiv _ _).mpr h)
      step as ⟨s, hs⟩
      split
      · next h3 =>
        have h3 : 2^28 < s.val := (UScalar.lt_equiv _ _).mp h3
        rw [ite_eq_left (by omega), WP.spec_ok]; rfl
      · next h3 =>
        have h3 : ¬ 2^28 < s.val := fun h => h3 ((UScalar.lt_equiv _ _).mpr h)
        rw [ite_eq_right (by omega), show bits (H.val a.value.mant) + a.value.exp.val.toNat = s.val by omega]
        step with (sum_spec s) as ⟨c, hc⟩
        exact ⟨c, rfl, hc⟩

/-- m / 2^k to the nearest integer, of two equally near ones the even one. -/
theorem to_integer_spec {x : Big} (hx : H.fine x) (hb : bits (H.val x) ≤ 2^28) {k : U64} (hk : 1 ≤ k.val)
    (hodd : H.val x % 2 = 1) : round.to_integer x k ⦃ y => H.fine y ∧ Takes .near ((H.val x : ℚ) / 2^k.val) (H.val y) ⦄ := by
  unfold round.to_integer
  step as ⟨j, hj⟩
  step with (shr_big_spec H hx j) as ⟨f, hff, hfv⟩
  have hbf : bits (H.val f) ≤ bits (H.val x) := by
    rw [hfv, bits_le]
    exact lt_of_le_of_lt (Int.natAbs_ediv_le_natAbs _ _) (lt_two_pow_bits _)
  have htie : ((k = 1#u64 : Prop) ↔ (2:ℤ)^j.val ∣ H.val x) := by
    constructor
    · intro h; have : k.val = 1 := by rw [h]; rfl
      rw [show j.val = 0 by omega, pow_zero]; exact one_dvd _
    · intro h
      apply UScalar.eq_of_val_eq
      show k.val = 1
      by_contra hc
      have : (2:ℤ) ∣ H.val x := dvd_trans (dvd_pow_self 2 (by omega)) h
      omega
  step with (to_even_spec H hff (by omega) _) as ⟨t, hft, htv⟩
  apply WP.spec_mono (shr_big_spec H hft 1#u64)
  rintro y ⟨hfy, hyv⟩
  refine ⟨hfy, ?_⟩
  have := near_by_floor (H.val x) j.val
  rw [show j.val + 1 = k.val by omega] at this
  rw [hyv, htv, hfv, decide_eq_decide.mpr htie]
  simpa using this

/-- **`nearest_integer`:** the nearest integer, of two equally near ones the even one. -/
theorem nearest_integer_spec {a : rounded.Rounded} (ha : Good H a.value) :
    Charged I m (nearestIntegerFee (num H a.value)) (fun z => H.fine z ∧ Takes .near (value H a.value) (H.val z))
      (rounded.Rounded.nearest_integer I a m) := by
  obtain ⟨o, ho, hfo, hvo⟩ := zero_big H
  have hl := ha.bits_le; have he := ha.exp_lt
  have va : value H a.value = (H.val a.value.mant : ℚ) * 2^a.value.exp.val := rfl
  refine charged I m (nearest_integer_cost_spec H ha) fun hf => ?_
  have hB : (B : ℤ) = 2^28 := rfl
  have hr : ¬ (0 < a.value.exp.val ∧ (B:ℤ) < bits (H.val a.value.mant) + a.value.exp.val) := by
    intro h; exact hf .range (ite_eq_left h)
  by_cases h : a.value.exp ≥ 0#i64
  · have h' : 0 ≤ a.value.exp.val := (IScalar.le_equiv _ _).mp h
    have hc := cast_down (k := a.value.exp) h'
    obtain ⟨y, hy, hfy, hvy⟩ := of_spec (shl_spec H ha.fine (k := IScalar.hcast .U64 a.value.exp) (by omega))
    refine ⟨y, ⟨hfy, ?_⟩, fun m' => by
      simp only [dyadic.Dyadic.mantissa, dyadic.Dyadic.exponent, bind_ok, ite_eq_left h, lift, hy]; rfl⟩
    have : value H a.value = ((H.val y : ℤ) : ℚ) := by
      rw [va, hvy, ← hc, zpow_natCast]; push_cast; rfl
    rw [this]; exact takes_int .near _
  · have h' : a.value.exp.val < 0 := by
      have : ¬ 0 ≤ a.value.exp.val := fun h' => h ((IScalar.le_equiv _ _).mpr h')
      omega
    have m0 : H.val a.value.mant ≠ 0 := by intro h0; have := Good.exp_zero ha h0; omega
    obtain ⟨t, ht, htv⟩ := of_spec (top_spec H ha)
    by_cases h2 : t < 0#i64
    · have h2' : t.val < 0 := (IScalar.lt_equiv _ _).mp h2
      refine ⟨o, ⟨hfo, ?_⟩, fun m' => by
        simp only [dyadic.Dyadic.mantissa, dyadic.Dyadic.exponent, bind_ok, ite_eq_right h, ht, ite_eq_left h2, ho]; rfl⟩
      rw [hvo]
      left
      have h3 := (value_lt H m0).1
      have h4 : (2:ℚ)^(a.value.exp.val + bits (H.val a.value.mant)) ≤ 2^(-1:ℤ) := zpow_le_zpow_right₀ (by norm_num) (by omega)
      have h5 : (2:ℚ)^(-1:ℤ) = 1/2 := by norm_num
      rw [h5] at h4
      push_cast; rw [sub_zero]; exact lt_of_lt_of_le h3 h4
    · obtain ⟨g, hg, hgv⟩ := of_spec (x := (-. a.value.exp : Result I64)) (p := fun g => g.val = - a.value.exp.val) (by
        step as ⟨g, hg⟩; exact hg)
      have hc := cast_down (k := g) (by omega)
      obtain ⟨y, hy, hfy, hty⟩ := of_spec (to_integer_spec H ha.fine hl (k := IScalar.hcast .U64 g) (by omega) (ha.odd m0))
      refine ⟨y, ⟨hfy, ?_⟩, fun m' => by
        simp only [dyadic.Dyadic.mantissa, dyadic.Dyadic.exponent, bind_ok, ite_eq_right h, ht, ite_eq_right h2, hg, lift, hy]; rfl⟩
      have : value H a.value = (H.val a.value.mant : ℚ) / 2^(IScalar.hcast .U64 g).val := by
        rw [va, show a.value.exp.val = -((IScalar.hcast .U64 g).val : ℤ) by omega, zpow_neg, zpow_natCast]; rfl
      rw [this]; exact hty

/-! ### What `Dyadic` already does -/

/-- **`mul_pow2`** is exact. -/
theorem rounded_mul_pow2_spec {a : rounded.Rounded} (ha : Good H a.value) (k : I64) :
    Paid I m (mulPow2Price (num H a.value) k.val) (fun r => Good H r.value ∧ value H r.value = value H a.value * 2^k.val)
      (rounded.Rounded.mul_pow2 I a k m) := by
  have h := mul_pow2_spec H I m ha k
  unfold rounded.Rounded.mul_pow2
  unfold Paid at h ⊢
  split at h
  · rw [h]; simp only [bind_ok]; rfl
  · obtain ⟨c, r, hc, hr, h⟩ := h
    refine ⟨c, { value := r }, hc, hr, ?_⟩
    rw [h]
    refine (Aeneas.Std.bind_assoc_eq _ _ _).trans ?_
    congr 1; funext ⟨a, m'⟩
    cases a <;> exact Aeneas.Std.bind_tc_ok _ _

/-- **`compare`** compares the rounded numbers themselves. -/
theorem rounded_compare_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) :
    Paid I m (some (comparePrice (num H a.value) (num H b.value))) (fun o => o = compare (value H a.value) (value H b.value))
      (rounded.Rounded.compare I a b m) := compare_spec H I m ha hb

theorem rounded_compare_cost_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) :
    rounded.Rounded.compare_cost a b ⦃ c => Is c (comparePrice (num H a.value) (num H b.value)) ⦄ := compare_cost_spec H ha hb

theorem rounded_floor_log2_abs_spec {a : rounded.Rounded} (ha : Good H a.value) :
    rounded.Rounded.floor_log2_abs a ⦃ r => match r with
      | none => value H a.value = 0
      | some k => value H a.value ≠ 0 ∧ (2:ℚ)^k.val ≤ |value H a.value| ∧ |value H a.value| < (2:ℚ)^(k.val + 1) ⦄ :=
  floor_log2_abs_spec H ha

theorem rounded_zero_spec : rounded.Rounded.ZERO ⦃ r => Good H r.value ∧ value H r.value = 0 ⦄ := by
  unfold rounded.Rounded.ZERO
  step with (zero_spec H) as ⟨d, h1, h2⟩
  exact ⟨h1, by unfold value; rw [h2]; simp [Num.value]⟩

end

/-! ### The cost functions under their public names -/

theorem rounded_new_cost_spec {x : dyadic.Dyadic} (hx : Good H x) (p : U64) :
    Fees (roundFee (num H x) p.val) (rounded.Rounded.new_cost x p) := round_cost_spec H hx p

theorem rounded_from_ratio_cost_spec {n d : Big} (hn : H.fine n) (hd : H.fine d) (p : U64) :
    Fees (roundedRatioFee (H.val n) (H.val d) p.val) (rounded.Rounded.from_ratio_cost n d p) := ratio_cost_spec H hn hd p

theorem rounded_add_cost_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Fees (roundedSumFee (num H a.value) (num H b.value) p.val) (rounded.Rounded.add_cost a b p) := sum_cost_spec H ha hb p

theorem rounded_mul_cost_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Fees (roundedMulFee (num H a.value) (num H b.value) p.val) (rounded.Rounded.mul_cost a b p) := product_cost_spec H ha hb p

theorem rounded_div_cost_spec {a b : rounded.Rounded} (ha : Good H a.value) (hb : Good H b.value) (p : U64) :
    Fees (roundedDivFee (num H a.value) (num H b.value) p.val) (rounded.Rounded.div_cost a b p) := quotient_cost_spec H ha hb p

theorem rounded_mul_pow2_cost_spec {a : rounded.Rounded} (ha : Good H a.value) (k : I64) :
    Priced (mulPow2Price (num H a.value) k.val) (rounded.Rounded.mul_pow2_cost a k) := mul_pow2_cost_spec H ha k

end Dyadics
