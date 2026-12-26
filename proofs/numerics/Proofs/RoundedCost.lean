-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The costs of gate N2: each cost function gives the fee of the reference (`Reference.lean`), and a paid operation charges it
once, before the work. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.Reference
import Proofs.Unrounded
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-! ### Fees, and operations that charge first -/

/-- The program's name for a refusal. -/
def stop : Stop → meter.Refusal
  | .range => .Range
  | .zeroDivisor => .ZeroDivisor

/-- A cost function that gives the reference's fee. -/
def Fees (f : Fee) (out : Result (core.result.Result rezanova_bigint.cost.Cost meter.Refusal)) : Prop :=
  match f with
  | .refuse s => out = ok (.Err (stop s))
  | .pay p => ∃ c, out = ok (.Ok c) ∧ Is c p

/-- `Fees`, as the postcondition the proofs work with. -/
def Quote (f : Fee) (a : core.result.Result rezanova_bigint.cost.Cost meter.Refusal) : Prop :=
  match f with
  | .refuse s => a = .Err (stop s)
  | .pay p => ∃ c, a = .Ok c ∧ Is c p

theorem fees_of_spec {f : Fee} {out} (h : out ⦃ a => Quote f a ⦄) : Fees f out := by
  obtain ⟨a, ha, h⟩ := of_spec h
  cases f with
  | refuse s => rw [ha, show a = _ from h]; rfl
  | pay p => obtain ⟨c, hc, hi⟩ := h; exact ⟨c, by rw [ha, hc], hi⟩

theorem spec_of_fees {f : Fee} {out} (h : Fees f out) : out ⦃ a => Quote f a ⦄ := by
  cases f with
  | refuse s => rw [show out = _ from h, WP.spec_ok]; rfl
  | pay p => obtain ⟨c, hc, hi⟩ := h; rw [hc, WP.spec_ok]; exact ⟨c, rfl, hi⟩

/-- **An operation that charges first** (`Paid`, with the reason of a refusal):
- the reference refuses: the answer is its reason, and the meter is untouched;
- otherwise the operation **is** this short program: charge that price, once; if the meter refuses, answer its refusal;
  if it accepts, answer `r`, which is right. -/
def Charged {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M) (f : Fee) (Right : α → Prop)
    (out : Result (core.result.Result α meter.Refusal × M)) : Prop :=
  match f with
  | .refuse s => out = ok (.Err (stop s), m)
  | .pay p => ∃ c r, Is c p ∧ Right r ∧ out = do
      let (answer, m') ← I.charge m c
      match answer with
      | .Ok _ => ok (.Ok r, m')
      | .Err s => ok (.Err (refusal s), m')

/-- A right fee and right work, whatever meter comes back from the charge, make a charged operation. -/
theorem charged {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {f : Fee} {Right : α → Prop} {price work}
    (hc : Fees f price) (hw : (∀ s, f ≠ .refuse s) → ∃ r, Right r ∧ ∀ m', work m' = ok (.Ok r, m')) :
    Charged I m f Right (chargeFirst I m price work) := by
  cases f with
  | refuse s =>
    have hc : price = ok (.Err (stop s)) := hc
    simp [Charged, chargeFirst, hc, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  | pay p =>
    obtain ⟨c, hc, hi⟩ := hc
    obtain ⟨r, hr, hw⟩ := hw (by simp)
    refine ⟨c, r, hi, hr, ?_⟩
    simp only [chargeFirst, hc, bind_ok, core.result.Result.Insts.CoreOpsTry.branch]
    congr 1; funext ⟨a, m'⟩
    cases a <;> simp [hw, refused]

/-! ### The parts of a cost -/

theorem rounding_spec (n : U64) : cost.rounding n ⦃ c => Is c ⟨W n.val, W n.val⟩ ⦄ := by
  unfold cost.rounding
  step with words_spec as ⟨w, hw⟩
  exact ⟨hw, hw⟩

/-- Two costs far below the top add up. -/
theorem plus_small {a b : rezanova_bigint.cost.Cost} {p q : Price} (ha : Is a p) (hb : Is b q)
    (h1 : p.work + q.work < 2^63) (h2 : p.words + q.words < 2^63) : cost.plus a b ⦃ c => Is c ⟨p.work + q.work, p.words + q.words⟩ ⦄ := by
  apply WP.spec_mono (Meter.plus_spec a b)
  rintro c ⟨c1, c2⟩
  rw [ha.1, hb.1] at c1; rw [ha.2, hb.2] at c2
  have : Meter.top = 2^64 - 1 := rfl
  exact ⟨by show c.work.val = p.work + q.work; rw [c1]; exact min_eq_left (by omega),
    by show c.words.val = p.words + q.words; rw [c2]; exact min_eq_left (by omega)⟩

/-- The work of a product of numbers up to 2^28 bits stays far below the top. -/
theorem P_le {a b : ℕ} (ha : a ≤ 2^22) (hb : b ≤ 2^22) : P a b ≤ 2^31 := by
  unfold P
  split
  · next h =>
    rcases le_total a b with hab | hab
    · rw [min_eq_left hab] at h
      calc a * b ≤ 56 * 2^22 := Nat.mul_le_mul h hb
        _ ≤ 2^31 := by norm_num
    · rw [min_eq_right hab] at h
      calc a * b ≤ 2^22 * 56 := Nat.mul_le_mul ha h
        _ ≤ 2^31 := by norm_num
  · refine le_trans (min_le_right _ _) ?_
    have hl : Nat.log2 (a + b) + 1 ≤ 24 := by
      by_cases h0 : a + b = 0
      · rw [h0]; decide
      · have := (Nat.log2_lt h0 (k := 24)).mpr (by omega)
        omega
    calc 33 * (a + b) * (Nat.log2 (a + b) + 1) / 4 ≤ 33 * 2^23 * 24 / 4 :=
          Nat.div_le_div_right (Nat.mul_le_mul (Nat.mul_le_mul_left _ (by omega)) hl)
      _ ≤ 2^31 := by norm_num

theorem W_small {n : ℕ} (h : n ≤ 2^28) : W n ≤ 2^22 := W_le (by omega) (by norm_num)

/-! ### The conditions -/

theorem max_precision : round.MAX_PRECISION = ok 134217728#u64 := by
  unfold round.MAX_PRECISION
  obtain ⟨v, hv, h⟩ := of_spec (x := (268435456#u64 / 2#u64 : Result U64)) (p := fun v => v.val = 134217728) (by
    step as ⟨v, h⟩; rw [h])
  rw [max_bits, bind_ok, hv]; congr 1; exact UScalar.eq_of_val_eq (by rw [h]; rfl)

theorem is_precision_spec (p : U64) : round.is_precision p ⦃ b => b = true ↔ Precise p.val ⦄ := by
  unfold round.is_precision Precise
  split
  · next h =>
    have h : 2 ≤ p.val := (UScalar.le_equiv _ _).mp h
    simp only [max_precision, bind_ok, WP.spec_ok, decide_eq_true_eq, UScalar.le_equiv]
    constructor
    · intro h'; exact ⟨h, h'⟩
    · intro h'; exact h'.2
  · next h =>
    have h : ¬ 2 ≤ p.val := fun h' => h ((UScalar.le_equiv _ _).mpr h')
    rw [WP.spec_ok]; simp [h]

theorem is_central_spec {x : dyadic.Dyadic} (hx : Good H x) : round.is_central x ⦃ b => b = true ↔ Central (num H x) ⦄ := by
  unfold round.is_central dyadic.Dyadic.is_zero
  step with (is_zero_spec H hx.fine) as ⟨z, hz⟩
  split
  · next h =>
    have h0 : H.val x.mant = 0 := by rw [hz] at h; simpa using h
    rw [WP.spec_ok]
    exact ⟨fun _ h' => absurd h0 h', fun _ => rfl⟩
  · next h =>
    have h0 : H.val x.mant ≠ 0 := by rw [hz] at h; simpa using h
    step with (top_spec H hx) as ⟨t, ht⟩
    apply WP.spec_mono (in_range_spec t)
    intro b hb
    rw [hb, ht]
    exact ⟨fun h _ => h, fun h => h h0⟩

/-! ### Rounding a number -/

theorem round_cost_spec {x : dyadic.Dyadic} (hx : Good H x) (p : U64) : Fees (roundFee (num H x) p.val) (round.round_cost x p) := by
  apply fees_of_spec
  unfold round.round_cost roundFee dyadic.Dyadic.mantissa
  step with (is_precision_spec p) as ⟨b, hb⟩
  split
  · next h =>
    have h1 := hb.mp h
    step with (is_central_spec H hx) as ⟨c, hc⟩
    split
    · next h' =>
      have h2 := hc.mp h'
      rw [ite_eq_right (by simp [h1, h2])]
      step with fixed_spec as ⟨f, hf⟩
      step with (bit_len_spec H hx.fine) as ⟨n, hn, _⟩
      step with (rounding_spec n) as ⟨r, hr⟩
      have hw := W_small hx.bits_le
      rw [hn] at hr
      step with (plus_small hf hr (by show 16 + W (bits (H.val x.mant)) < 2^63; omega) (by show 0 + W (bits (H.val x.mant)) < 2^63; omega)) as ⟨t, ht⟩
      exact ⟨t, rfl, ht⟩
    · next h' =>
      rw [ite_eq_left (Or.inr (mt hc.mpr h')), WP.spec_ok]; rfl
  · next h =>
    rw [ite_eq_left (Or.inl (mt hb.mpr h)), WP.spec_ok]; rfl

/-! ### Sums -/

/-- The span when `x` is the higher one. -/
theorem span_spec {x y : dyadic.Dyadic} (hx : Good H x) (hy : Good H y) (x0 : H.val x.mant ≠ 0) (y0 : H.val y.mant ≠ 0) {p : U64}
    (hp : p.val ≤ 2^27) (cx : Inside (x.exp.val + bits (H.val x.mant))) (h : y.exp.val + bits (H.val y.mant) ≤ x.exp.val + bits (H.val x.mant)) :
    round.span x y p ⦃ n => (n.val : ℤ) = if Far ((num H x).e + bits (num H x).m) (num H x).e ((num H y).e + bits (num H y).m) p.val
      then ((max (bits (num H x).m) (p.val + 2) : ℕ) : ℤ) + 2 else span (num H x) (num H y) ⦄ := by
  have ex' : (num H x).e = x.exp.val := rfl
  have ey' : (num H y).e = y.exp.val := rfl
  have mx' : (num H x).m = H.val x.mant := rfl
  have my' : (num H y).m = H.val y.mant := rfl
  rw [ex', ey', mx', my']
  unfold round.span dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have bx := hx.bits_le; have by' := hy.bits_le; have ex := hx.exp_lt; have ey := hy.exp_lt
  have px := bits_pos x0; have py := bits_pos y0
  have cx' := cx
  unfold Inside at cx'
  step with (top_spec H hx) as ⟨t, ht⟩
  step with (top_spec H hy) as ⟨l, hl⟩
  step with (is_far_spec (e := x.exp) (l := l) hp (by rw [ht]; exact cx)) as ⟨f, hf⟩
  rw [ht, hl] at hf
  split
  · next h' =>
    rw [ite_eq_left (hf.mp h')]
    step with (bit_len_spec H hx.fine) as ⟨n, hn, _⟩
    step as ⟨q, hq⟩
    split
    · next hge =>
      have hge : q.val ≤ n.val := (UScalar.le_equiv _ _).mp hge
      step as ⟨r, hr⟩; omega
    · next hge =>
      have hge : ¬ q.val ≤ n.val := fun h => hge ((UScalar.le_equiv _ _).mpr h)
      step as ⟨r, hr⟩; omega
  · next h' =>
    rw [ite_eq_right (mt hf.mpr h')]
    have hmin : (if x.exp ≤ y.exp then ok x.exp else ok y.exp : Result I64) ⦃ m => m.val = min x.exp.val y.exp.val ⦄ := by
      split
      · next h => have h := (IScalar.le_equiv _ _).mp h; rw [WP.spec_ok]; omega
      · next h => have h : ¬ x.exp.val ≤ y.exp.val := fun h' => h ((IScalar.le_equiv _ _).mpr h'); rw [WP.spec_ok]; omega
    step with hmin as ⟨m, hm⟩
    step as ⟨d, hd⟩
    have hc := cast_down (k := d) (by omega)
    simp only [lift, bind_ok]
    step as ⟨r, hr⟩
    show (r.val : ℤ) = max (x.exp.val + bits (H.val x.mant)) (y.exp.val + bits (H.val y.mant)) - min x.exp.val y.exp.val + 1
    omega

theorem span_comm (x y : Num) : span x y = span y x := by
  unfold span; rw [max_comm, min_comm]

/-- The length of the unrounded sum of two numbers that are far enough from the limit. -/
theorem length_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (ca : Central (num H a)) (cb : Central (num H b)) {p : U64}
    (hp : p.val ≤ 2^27) :
    (do
      let z1 ← rezanova_bigint.repr.BigInt.is_zero a.mant
      if z1 then rezanova_bigint.repr.BigInt.bit_len b.mant
      else
        do
        let b4 ← rezanova_bigint.repr.BigInt.is_zero b.mant
        if b4 then rezanova_bigint.repr.BigInt.bit_len a.mant
        else
          let i ← dyadic.Dyadic.top a
          let i1 ← dyadic.Dyadic.top b
          if i >= i1 then round.span a b p else round.span b a p) ⦃ n => (n.val : ℤ) = roundedSpan (num H a) (num H b) p.val ⦄ := by
  unfold roundedSpan
  step with (is_zero_spec H ha.fine) as ⟨z1, hz1⟩
  split
  · next h3 =>
    have a0 : H.val a.mant = 0 := by rw [hz1] at h3; simpa using h3
    rw [ite_eq_left (show (num H a).m = 0 from a0)]
    apply WP.spec_mono (bit_len_spec H hb.fine); rintro n ⟨hn, _⟩; rw [hn]; rfl
  · next h3 =>
    have a0 : H.val a.mant ≠ 0 := by rw [hz1] at h3; simpa using h3
    rw [ite_eq_right (show (num H a).m ≠ 0 from a0)]
    step with (is_zero_spec H hb.fine) as ⟨z2, hz2⟩
    split
    · next h4 =>
      have b0 : H.val b.mant = 0 := by rw [hz2] at h4; simpa using h4
      rw [ite_eq_left (show (num H b).m = 0 from b0)]
      apply WP.spec_mono (bit_len_spec H ha.fine); rintro n ⟨hn, _⟩; rw [hn]; rfl
    · next h4 =>
      have b0 : H.val b.mant ≠ 0 := by rw [hz2] at h4; simpa using h4
      rw [ite_eq_right (show (num H b).m ≠ 0 from b0)]
      step with (top_spec H ha) as ⟨ta, hta⟩
      step with (top_spec H hb) as ⟨tb, htb⟩
      split
      · next h5 =>
        have h5 : tb.val ≤ ta.val := (IScalar.le_equiv _ _).mp h5
        have h6 : b.exp.val + (bits (H.val b.mant) : ℤ) ≤ a.exp.val + bits (H.val a.mant) := by omega
        have h7 : (num H b).e + bits (num H b).m ≤ (num H a).e + bits (num H a).m := h6
        have key := span_spec H ha hb a0 b0 hp (ca a0) h6
        simp only [ite_eq_left h7]
        exact key
      · next h5 =>
        have h5 : ¬ tb.val ≤ ta.val := fun h => h5 ((IScalar.le_equiv _ _).mpr h)
        have h6 : ¬ b.exp.val + (bits (H.val b.mant) : ℤ) ≤ a.exp.val + bits (H.val a.mant) := by omega
        have h7 : ¬ (num H b).e + bits (num H b).m ≤ (num H a).e + bits (num H a).m := h6
        have key := span_spec H hb ha b0 a0 hp (cb b0) (by omega)
        rw [span_comm (num H b)] at key
        simp only [ite_eq_right h7]
        exact key

/-- The length, or `Range`. -/
theorem sum_bits_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) {p : U64} (hp : p.val ≤ 2^27) :
    round.sum_bits a b p ⦃ r => if ¬ Central (num H a) ∨ ¬ Central (num H b) ∨ B < roundedSpan (num H a) (num H b) p.val
      then r = .Err .Range else ∃ n, r = .Ok n ∧ (n.val : ℤ) = roundedSpan (num H a) (num H b) p.val ⦄ := by
  have hB : B = 2^28 := rfl
  unfold round.sum_bits dyadic.Dyadic.is_zero dyadic.Dyadic.mantissa
  step with (is_central_spec H ha) as ⟨c1, hc1⟩
  split
  · next h' =>
    have ca := hc1.mp h'
    step with (is_central_spec H hb) as ⟨c2, hc2⟩
    split
    · next h'' =>
      have cb := hc2.mp h''
      obtain ⟨n, hn, hnv⟩ := of_spec (length_spec H ha hb ca cb hp)
      obtain ⟨z1, hz1, _⟩ := of_spec (is_zero_spec H ha.fine)
      simp only [hz1, bind_ok] at hn ⊢
      rw [hn, bind_ok]
      simp only [max_bits, bind_ok]
      split
      · next h3 =>
        have h3 : 2^28 < n.val := (UScalar.lt_equiv _ _).mp h3
        rw [WP.spec_ok, ite_eq_left (Or.inr (Or.inr (by omega)))]
      · next h3 =>
        have h3 : ¬ 2^28 < n.val := fun h => h3 ((UScalar.lt_equiv _ _).mpr h)
        rw [WP.spec_ok, ite_eq_right (by simp only [ca, cb, not_true_eq_false, false_or]; omega)]
        exact ⟨n, rfl, hnv⟩
    · next h'' => rw [WP.spec_ok, ite_eq_left (Or.inr (Or.inl (mt hc2.mpr h'')))]
  · next h' => rw [WP.spec_ok, ite_eq_left (Or.inl (mt hc1.mpr h'))]

theorem sum_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (p : U64) :
    Fees (roundedSumFee (num H a) (num H b) p.val) (round.sum_cost a b p) := by
  apply fees_of_spec
  unfold round.sum_cost roundedSumFee
  have hB : B = 2^28 := rfl
  step with (is_precision_spec p) as ⟨b1, hb1⟩
  split
  · next h =>
    have h1 := hb1.mp h
    step with (sum_bits_spec H ha hb h1.2) as ⟨r, hr⟩
    split at hr
    · next hbad =>
      subst hr
      rw [ite_eq_left (Or.inr hbad)]
      simp [core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual, Quote, stop]
    · next hgood =>
      obtain ⟨n, rfl, hn⟩ := hr
      rw [ite_eq_right (by simp only [h1, not_true_eq_false, false_or]; exact hgood)]
      have hle : n.val ≤ 2^28 := by
        by_contra h; exact hgood (Or.inr (Or.inr (by omega)))
      have ht : (roundedSpan (num H a) (num H b) p.val).toNat = n.val := by omega
      rw [ht]
      simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_ok]
      step with (sum_spec n) as ⟨c, hc⟩
      step with (rounding_spec n) as ⟨d, hd⟩
      have hw := W_small hle
      step with (plus_small hc hd (by show 16 + 2 * W n.val + W n.val < 2^63; omega) (by show 2 * W n.val + W n.val < 2^63; omega)) as ⟨t, ht⟩
      exact ⟨t, rfl, ht⟩
  · next h =>
    rw [ite_eq_left (Or.inl (mt hb1.mpr h)), WP.spec_ok]; rfl

/-! ### Products and quotients -/

theorem product_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (p : U64) :
    Fees (roundedMulFee (num H a) (num H b) p.val) (round.product_cost a b p) := by
  apply fees_of_spec
  unfold round.product_cost roundedMulFee dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hB : B = 2^28 := rfl
  have la := ha.bits_le; have lb := hb.bits_le; have ea := ha.exp_lt; have eb := hb.exp_lt
  step with (is_precision_spec p) as ⟨b1, hb1⟩
  split
  · next h =>
    have h1 := hb1.mp h
    step with (bit_len_spec H ha.fine) as ⟨m, hm, _⟩
    step with (bit_len_spec H hb.fine) as ⟨n, hn, _⟩
    have m0 := word_zero hm; have n0 := word_zero hn
    step as ⟨s, hs⟩
    simp only [max_bits, bind_ok]
    split
    · next h2 =>
      have h2 : 2^28 < s.val := (UScalar.lt_equiv _ _).mp h2
      rw [ite_eq_left (Or.inr (Or.inl (by show B < bits (H.val a.mant) + bits (H.val b.mant); omega))), WP.spec_ok]; rfl
    · next h2 =>
      have h2 : ¬ 2^28 < s.val := fun h => h2 ((UScalar.lt_equiv _ _).mpr h)
      have h2' : ¬ B < bits (num H a).m + bits (num H b).m := by show ¬ B < bits (H.val a.mant) + bits (H.val b.mant); omega
      have hfits : (if m = 0#u64 then ok true else if n = 0#u64 then ok true else do
          let i4 ← a.exp + b.exp
          round.in_range i4 : Result Bool) ⦃ f => f = true ↔ ¬ (H.val a.mant ≠ 0 ∧ H.val b.mant ≠ 0 ∧ ¬ Inside (a.exp.val + b.exp.val)) ⦄ := by
        split
        · next h => rw [WP.spec_ok]; simp [m0.mp h]
        · next h =>
          split
          · next h' => rw [WP.spec_ok]; simp [n0.mp h']
          · next h' =>
            step as ⟨i, hi⟩
            apply WP.spec_mono (in_range_spec i)
            intro f hf; rw [hf, hi]; simp [mt m0.mpr h, mt n0.mpr h']
      step with hfits as ⟨f, hf⟩
      split
      · next h3 =>
        have h3 := hf.mp h3
        rw [ite_eq_right (by simp only [h1, not_true_eq_false, false_or, not_or]; exact ⟨h2', h3⟩)]
        step with (product_spec m n (by omega) (by omega)) as ⟨c, hc⟩
        step with (rounding_spec s) as ⟨d, hd⟩
        have w1 := W_small (n := m.val) (by omega); have w2 := W_small (n := n.val) (by omega); have w3 := W_small (n := s.val) (by omega)
        have hP := P_le w1 w2
        step with (plus_small hc hd (by show 16 + P (W m.val) (W n.val) + W s.val < 2^63; omega) (by show W m.val + W n.val + W s.val < 2^63; omega)) as ⟨t, ht⟩
        rw [hs, hm, hn] at ht
        exact ⟨t, rfl, ht⟩
      · next h3 =>
        have h3 := not_not.mp (mt hf.mpr h3)
        have h4 : (num H a).m ≠ 0 ∧ (num H b).m ≠ 0 ∧ ¬ Inside ((num H a).e + (num H b).e) := h3
        rw [ite_eq_left (Or.inr (Or.inr h4)), WP.spec_ok]; rfl
  · next h =>
    rw [ite_eq_left (Or.inl (mt hb1.mpr h)), WP.spec_ok]; rfl

/-- What a quotient of p bits charges when it is in range. -/
theorem quotient_price {l n p : U64} {c0 : ℕ} (hl : l.val ≤ 2^28) (hn : n.val ≤ 2^28) (hp : p.val ≤ 2^27) (hc0 : c0 = n.val) :
    (do
      let c ← cost.exact_division l n
      let i2 ← p + 3#u64
      let c1 ← cost.rounding i2
      let c2 ← cost.plus c c1
      ok (core.result.Result.Ok c2)) ⦃ a => Quote (.pay ((divisionPrice l.val c0).rounding (p.val + 3))) a ⦄ := by
  subst hc0
  step with (exact_division_spec l n hl hn) as ⟨c, hc⟩
  step as ⟨q, hq⟩
  step with (rounding_spec q) as ⟨d, hd⟩
  have w1 := W_small hl; have w2 := W_small hn; have w3 := W_small (n := q.val) (by omega)
  have hP := P_le w1 w2
  step with (plus_small hc hd (by show 16 + W l.val + W n.val + 2 * P (W l.val) (W n.val) + W q.val < 2^63; omega)
    (by show 2 * (W l.val + W n.val) + W q.val < 2^63; omega)) as ⟨t, ht⟩
  rw [hq] at ht
  exact ⟨t, rfl, ht⟩

theorem quotient_cost_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (p : U64) :
    Fees (roundedDivFee (num H a) (num H b) p.val) (round.quotient_cost a b p) := by
  apply fees_of_spec
  unfold round.quotient_cost roundedDivFee dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hB : B = 2^28 := rfl
  have la := ha.bits_le; have lb := hb.bits_le; have ea := ha.exp_lt; have eb := hb.exp_lt
  step with (is_precision_spec p) as ⟨b1, hb1⟩
  split
  · next h =>
    have h1 := hb1.mp h
    have h1' := h1; unfold Precise at h1'
    rw [ite_eq_right (not_not.mpr h1)]
    step with (bit_len_spec H ha.fine) as ⟨m, hm, _⟩
    step with (bit_len_spec H hb.fine) as ⟨n, hn, _⟩
    have m0 := word_zero hm; have n0 := word_zero hn
    split
    · next h2 =>
      rw [ite_eq_left (show (num H b).m = 0 from n0.mp h2), WP.spec_ok]; rfl
    · next h2 =>
      rw [ite_eq_right (show ¬ (num H b).m = 0 from mt n0.mpr h2)]
      step with (quotient_shift_spec (m := m) (n := n) (p := p) (by omega) h1.2) as ⟨s, hs⟩
      have hms : m.val + s.val < 2^63 := by omega
      step as ⟨l, hl⟩
      have hl : l.val = dividend (H.val a.mant) (H.val b.mant) p.val := by unfold dividend; omega
      simp only [max_bits, bind_ok]
      split
      · next h3 =>
        have h3 : 2^28 < l.val := (UScalar.lt_equiv _ _).mp h3
        rw [ite_eq_left (Or.inl (by show B < dividend (H.val a.mant) (H.val b.mant) p.val; omega)), WP.spec_ok]; rfl
      · next h3 =>
        have h3 : ¬ 2^28 < l.val := fun h => h3 ((UScalar.lt_equiv _ _).mpr h)
        have h3' : ¬ B < dividend (num H a).m (num H b).m p.val := by show ¬ B < dividend (H.val a.mant) (H.val b.mant) p.val; omega
        have hfits : (if m = 0#u64 then ok true else do
            let i4 ← a.exp - b.exp
            round.in_range i4 : Result Bool) ⦃ f => f = true ↔ ¬ (H.val a.mant ≠ 0 ∧ ¬ Inside (a.exp.val - b.exp.val)) ⦄ := by
          split
          · next h => rw [WP.spec_ok]; simp [m0.mp h]
          · next h =>
            step as ⟨i, hi⟩
            apply WP.spec_mono (in_range_spec i)
            intro f hf; rw [hf, hi]; simp [mt m0.mpr h]
        step with hfits as ⟨f, hf⟩
        split
        · next h4 =>
          have h5 : ¬ ((num H a).m ≠ 0 ∧ ¬ Inside ((num H a).e - (num H b).e)) := hf.mp h4
          rw [ite_eq_right (not_or.mpr ⟨h3', h5⟩)]
          show _ ⦃ a_1 => Quote (.pay ((divisionPrice (dividend (H.val a.mant) (H.val b.mant) p.val) (bits (H.val b.mant))).rounding (p.val + 3))) a_1 ⦄
          rw [← hl]
          exact quotient_price (by omega) (by omega) h1.2 hn.symm
        · next h4 =>
          have h5 : (num H a).m ≠ 0 ∧ ¬ Inside ((num H a).e - (num H b).e) := not_not.mp (mt hf.mpr h4)
          rw [ite_eq_left (Or.inr h5), WP.spec_ok]; rfl
  · next h =>
    rw [ite_eq_left (mt hb1.mpr h), WP.spec_ok]; rfl

end Dyadics
