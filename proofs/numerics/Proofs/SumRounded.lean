-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Long sums with rounded numbers, and all partial sums of one (`crates/rezanova-numerics/src/sum.rs`): the calls refuse, charge
and answer exactly as `SumReference.lean` says, and each partial sum is as near to the exact one as promised. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumBalls
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding

set_option maxRecDepth 8192

namespace Sums

variable (H : Facts ops)

/-- The number 1 as a rounded number, as the program writes it. -/
theorem one_rounded : ∃ x, rounded.Rounded.ONE = ok x ∧ Good H x.value ∧ num H x.value = ⟨1, 0⟩ := by
  obtain ⟨d, hd, h1, h2⟩ := of_spec (one_spec H)
  exact ⟨⟨d⟩, by unfold rounded.Rounded.ONE; rw [hd, bind_ok], h1, h2⟩

/-- **`Rounded::ONE`.** -/
theorem rounded_one_spec : rounded.Rounded.ONE ⦃ r => Good H r.value ∧ value H r.value = 1 ⦄ := by
  obtain ⟨x, hx, h1, h2⟩ := one_rounded H
  rw [hx, WP.spec_ok]
  exact ⟨h1, by unfold value; rw [h2]; simp [Num.value]⟩

theorem zero_pair : pair radius.Radius.ZERO = ⟨0, 0⟩ := by unfold radius.Radius.ZERO; rfl

theorem factor_rounding_cost (x : rounded.Rounded) (p : U64) :
    rounded.Rounded.Insts.Rezanova_numericsSumFactor.rounding_cost x p = rounded.Rounded.new_cost x.value p := by
  unfold rounded.Rounded.Insts.Rezanova_numericsSumFactor.rounding_cost rounded.Rounded.impl.value; rw [bind_ok]

theorem factor_rounding (x : rounded.Rounded) (p : U64) :
    rounded.Rounded.Insts.Rezanova_numericsSumFactor.rounding x p = (do let e ← round.exact x.value false; rounded.nearest e p) := by
  unfold rounded.Rounded.Insts.Rezanova_numericsSumFactor.rounding rounded.Rounded.impl.value; rw [bind_ok]

theorem factor_single (x y : rounded.Rounded) (p : U64) :
    rounded.Rounded.Insts.Rezanova_numericsSumFactor.single x y p = (do let e ← round.product x.value y.value; rounded.nearest e p) := by
  unfold rounded.Rounded.Insts.Rezanova_numericsSumFactor.single rounded.Rounded.impl.value; simp only [bind_ok]

/-- Rounded numbers as factors of a long sum. -/
noncomputable def roundeds : Whole H rounded.Rounded.Insts.Rezanova_numericsSumFactor where
  Fine x := Good H x.value
  mid x := x.value
  rad _ := radius.Radius.ZERO
  extra := rounded.Rounded.Insts.Rezanova_numericsSumFactor.EXTRA
  middle _ := rfl
  radius _ := rfl
  good h := h
  stored _ := stored_zero
  extra_ok := rfl
  extra_le := by simp [rounded.Rounded.Insts.Rezanova_numericsSumFactor.EXTRA]
  aloneFee t p := roundFee t.a p
  singleFee t p := roundedMulFee t.a t.b p
  Alone t p r := Near H p t.a.value r
  Single t p r := Near H p (t.a.value * t.b.value) r
  one := (one_rounded H).choose
  one_fine := (one_rounded H).choose_spec.2.1
  one_mid := (one_rounded H).choose_spec.2.2
  one_rad := zero_pair
  rounding_cost {x} h p := by
    show Fees (roundFee (num H x.value) p.val) (rounded.Rounded.Insts.Rezanova_numericsSumFactor.rounding_cost x p)
    rw [factor_rounding_cost]; exact rounded_new_cost_spec H h p
  single_cost hx hy p := rounded_mul_cost_spec H hx hy p
  rounding {x} h p hf := by
    show rounded.Rounded.Insts.Rezanova_numericsSumFactor.rounding x p ⦃ r => Near H p.val (value H x.value) r ⦄
    rw [factor_rounding]
    obtain ⟨hp, hc⟩ := round_range hf
    step with (exact_spec H h false hc p.val) as ⟨e, h1, _, _⟩
    have := nearest_spec H hp h1
    simpa [sgn] using this
  single {x y} hx hy p hf := by
    show rounded.Rounded.Insts.Rezanova_numericsSumFactor.single x y p ⦃ r => Near H p.val (value H x.value * value H y.value) r ⦄
    rw [factor_single]
    obtain ⟨hp, hs, hr⟩ := mul_range hf
    step with (product_ready H hx hy hs hr p.val) as ⟨e, h1⟩
    exact nearest_spec H hp h1

theorem roundeds_extra : (roundeds H).extra.val = 0 := by
  show rounded.Rounded.Insts.Rezanova_numericsSumFactor.EXTRA.val = 0
  simp [rounded.Rounded.Insts.Rezanova_numericsSumFactor.EXTRA]

/-- The products of a call: start · 1, x₀ · y₀, x₁ · y₁, … -/
noncomputable def roundedTerms (start : rounded.Rounded) (xs ys : sum.Strided rounded.Rounded) : ℕ → Term := (roundeds H).products start xs ys

theorem roundeds_fee (t : ℕ → Term) (pairs p : ℕ) : (roundeds H).fee t pairs p = roundedSumOfFee t pairs p := by
  unfold Whole.fee roundedSumOfFee; rw [roundeds_extra]; rfl

theorem near_zero {t : ℕ → Term} {pairs p j : ℕ} (hc : counted t j = ∅) {z : rounded.Rounded} (h : Good H z.value ∧ value H z.value = 0) :
    Near H p (partBefore t pairs p j) z := by
  have : partBefore t pairs p j = 0 := by unfold partBefore; rw [hc]; simp [cutSum]
  rw [this]
  exact ⟨h.1, by rw [h.2]; exact rnd_eq (Or.inl ⟨rfl, rfl⟩)⟩

/-- The only product is the partial sum before its rounding. -/
theorem short_near {tm : sum.Terms rounded.Rounded} {start : rounded.Rounded} {xs ys : sum.Strided rounded.Rounded} {pairs : ℕ} {p : U64}
    (ho : (roundeds H).Open tm (roundedTerms H start xs ys) pairs p.val) (h1 : (counted (roundedTerms H start xs ys) pairs).card = 1)
    (hf : ∀ s, (roundeds H).fee (roundedTerms H start xs ys) pairs p.val ≠ .refuse s) :
    sum.Terms.short rounded.Rounded.Insts.Rezanova_numericsSumFactor tm p ⦃ r => Near H p.val (partBefore (roundedTerms H start xs ys) pairs p.val pairs) r ⦄ := by
  apply WP.spec_mono (short_spec ho h1 hf)
  intro r hr
  set t := roundedTerms H start xs ys with ht
  have hcard : (counted t pairs).card = pairs + 1 - firstOf t := by unfold counted; rw [Nat.card_Ico]
  have hf1 := firstOf_le t
  unfold partBefore
  rw [ite_eq_left (by omega)]
  split at hr
  · next h0 =>
    have e : counted t pairs = {0} := by unfold counted; rw [h0, show pairs = 0 by omega]; rfl
    rw [e, Finset.sum_singleton]
    have hb : (t 0).b.value = 1 := by show (⟨1, 0⟩ : Num).value = 1; simp [Num.value]
    rw [hb, mul_one]; exact hr
  · next h0 =>
    have e : counted t pairs = {1} := by unfold counted; rw [show firstOf t = 1 by omega, show pairs = 1 by omega]; rfl
    rw [e, Finset.sum_singleton]; exact hr

/-- **`Rounded::sum_of_products`** refuses, charges and answers as the reference says. -/
theorem rounded_sum_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {start : rounded.Rounded} {xs ys : sum.Strided rounded.Rounded}
    (hs : Good H start.value) (hx : ∀ x ∈ xs.items.val, Good H x.value) (hy : ∀ y ∈ ys.items.val, Good H y.value) (pairs : Usize) (p : U64) :
    Charged I m (listsFee xs ys pairs.val (roundedSumOfFee (roundedTerms H start xs ys) pairs.val p.val))
      (fun r => Good H r.value ∧ value H r.value = roundedSumOf (roundedTerms H start xs ys) pairs.val p.val)
      (sum.Rounded.sum_of_products I start xs ys pairs p m) := by
  have hone1 := (one_rounded H).choose_spec.1
  have hcode : sum.Rounded.sum_of_products I start xs ys pairs p m =
      callFirst rounded.Rounded.Insts.Rezanova_numericsSumFactor I m start (roundeds H).one xs ys pairs p (fun pl _ => ok pl.price) (fun t val budget1 => do
        let i ← sum.Terms.count rounded.Rounded.Insts.Rezanova_numericsSumFactor t
        match i.val with
        | 0 => let r3 ← rounded.Rounded.ZERO
               ok (core.result.Result.Ok r3, budget1)
        | 1 =>
          let r3 ← sum.Terms.short rounded.Rounded.Insts.Rezanova_numericsSumFactor t p
          ok (core.result.Result.Ok r3, budget1)
        | _ =>
          let filled ← sum.filled rounded.Rounded.Insts.Rezanova_numericsSumFactor t val p false
          let r3 ← rounded.nearest { mant := filled.sum, exp := val.low } p
          ok (core.result.Result.Ok r3, budget1)) := by
    unfold sum.Rounded.sum_of_products callFirst
    rw [hone1, bind_ok]
    have hone : (roundeds H).one = (one_rounded H).choose := by unfold roundeds; rfl
    rw [hone]
    simp only [bind_ok]
    congr 1; funext r
    congr 1; funext cf
    cases cf with
    | Break residual => rfl
    | Continue t => dsimp only; congr 1
  rw [hcode, ← roundeds_fee, ← priced_id (listsFee _ _ _ _)]
  refine charged_call I m (roundeds H) ⟨hs, hx, hy⟩ pairs p (fun tm pl q _ _ hq => by rw [WP.spec_ok]; exact hq) fun tm pl ho ha hf => ?_
  obtain ⟨n, hn, hnc⟩ := of_spec (count_spec ho.ready)
  rw [ho.range] at hnc
  change ∃ r, Near H p.val (partBefore (roundedTerms H start xs ys) pairs.val p.val pairs.val) r ∧ _
  by_cases h0 : (counted ((roundeds H).products start xs ys) pairs.val).card = 0
  · obtain ⟨b, hb, hb1⟩ := of_spec (rounded_zero_spec H)
    refine ⟨b, near_zero H (Finset.card_eq_zero.mp h0) hb1, fun m' => ?_⟩
    rw [hn, bind_ok, hnc, h0]
    simp only [hb, bind_ok]
  by_cases h1 : (counted ((roundeds H).products start xs ys) pairs.val).card = 1
  · obtain ⟨b, hb, hb1⟩ := of_spec (short_near H ho h1 hf)
    refine ⟨b, hb1, fun m' => ?_⟩
    rw [hn, bind_ok, hnc, h1]
    simp only [hb, bind_ok]
  · obtain ⟨a1, a2⟩ := ha (by omega)
    obtain ⟨f, hf1, hf2⟩ := of_spec (filled_spec ho.ready ho.precise a1 a2 false)
    have hready := ready_sum a1 (Finset.Subset.refl _) ho.precise.2 (range_card ho.ready) hf2.fine hf2.sum
    obtain ⟨b, hb, hb1⟩ := of_spec (nearest_spec H ho.precise hready)
    refine ⟨b, ?_, fun m' => ?_⟩
    · unfold partBefore
      rw [ite_eq_right (show ¬ (counted (roundedTerms H start xs ys) pairs.val).card < 2 from fun h => by have h : (counted ((roundeds H).products start xs ys) pairs.val).card < 2 := h; omega)]
      rw [a1.lowEq, ho.range, ho.terms] at hb1; exact hb1
    · rw [hn, bind_ok]
      obtain ⟨k, hk⟩ : ∃ k, n.val = k + 2 := ⟨n.val - 2, by omega⟩
      rw [hk]
      simp only [hf1, bind_ok, hb]

theorem rounded_sum_cost_spec {start : rounded.Rounded} {xs ys : sum.Strided rounded.Rounded}
    (hs : Good H start.value) (hx : ∀ x ∈ xs.items.val, Good H x.value) (hy : ∀ y ∈ ys.items.val, Good H y.value) (pairs : Usize) (p : U64) :
    Fees (listsFee xs ys pairs.val (roundedSumOfFee (roundedTerms H start xs ys) pairs.val p.val)) (sum.Rounded.sum_of_products_cost start xs ys pairs p) := by
  have hone1 := (one_rounded H).choose_spec.1
  have hcode : sum.Rounded.sum_of_products_cost start xs ys pairs p =
      callCost rounded.Rounded.Insts.Rezanova_numericsSumFactor start (roundeds H).one xs ys pairs p (fun pl _ => ok pl.price) := by
    unfold sum.Rounded.sum_of_products_cost callCost
    rw [hone1, bind_ok]
    have hone : (roundeds H).one = (one_rounded H).choose := by unfold roundeds; rfl
    rw [hone]
    simp only [bind_ok]
    congr 1; funext r
    congr 1; funext cf
    cases cf with
    | Break residual => rfl
    | Continue t => dsimp only; congr 1
  rw [hcode, ← roundeds_fee, ← priced_id (listsFee _ _ _ _)]
  exact fees_call (roundeds H) ⟨hs, hx, hy⟩ pairs p (fun tm pl q _ _ hq => by rw [WP.spec_ok]; exact hq)

/-! ### All partial sums -/

theorem parts_fee (t : ℕ → Term) (xs ys : sum.Strided rounded.Rounded) (pairs p : ℕ) :
    listsFee xs ys pairs (partsFee t pairs p) = priced (partsPrice t pairs p) (listsFee xs ys pairs ((roundeds H).fee t pairs p)) := by
  rw [roundeds_fee]
  unfold listsFee partsFee
  split
  · cases roundedSumOfFee t pairs p <;> rfl
  · rfl

/-- **`price_of_parts`**. -/
theorem price_of_parts_spec {tm : sum.Terms rounded.Rounded} {t : ℕ → Term} {pairs : ℕ} {p : U64} (ho : (roundeds H).Open tm t pairs p.val)
    {q : Price} (hq : (roundeds H).fee t pairs p.val = .pay q) {pl : sum.Plan} (hpl : Is pl.price q) :
    sum.price_of_parts pl tm p ⦃ c => Is c (partsPrice t pairs p.val q) ⦄ := by
  have hcard := ho.range ▸ range_card ho.ready
  have hlast := ho.last
  have hpairs : pairs ≤ 2^26 := by
    have h1 := ho.ready.most; have h2 := ho.ready.first; have : (counted t pairs).card = pairs + 1 - firstOf t := by unfold counted; rw [Nat.card_Ico]
    have := firstOf_le t; omega
  unfold sum.price_of_parts partsPrice
  step with (count_spec ho.ready) as ⟨n, hn⟩
  rw [ho.range] at hn
  split
  · next h =>
    have h : n.val < 2 := (UScalar.lt_equiv _ _).mp h
    rw [WP.spec_ok, ite_eq_left (by omega)]; exact hpl
  · next h =>
    have h : ¬ n.val < 2 := fun h' => h ((UScalar.lt_equiv _ _).mpr h')
    rw [ite_eq_right (by omega)]
    step with (window_words_spec ho.precise.2 (n := n) (by omega)) as ⟨w, hw, hw2⟩
    rw [hn] at hw
    have hc := Digits.cast_len tm.end
    have hcall : cost.CALL.val = 16 := by simp [cost.CALL]
    simp only [lift, bind_ok]
    generalize UScalar.cast .U64 tm.end = parts at hc ⊢
    step as ⟨i, hi⟩
    have b1 : parts.val * i.val ≤ (2^26 + 1) * (16 + 2^23) := Nat.mul_le_mul (by omega) (by omega)
    have b2 : parts.val * w.val ≤ (2^26 + 1) * 2^23 := Nat.mul_le_mul (by omega) hw2
    step as ⟨i1, hi1⟩
    step as ⟨i2, hi2⟩
    -- The price of the sum is far below the top.
    have hqs : q.work ≤ 2^59 ∧ q.words ≤ 2^59 := by
      unfold Whole.fee callFee at hq
      rw [ite_eq_right (by simp only [not_or, not_not]; exact ⟨ho.precise, by omega⟩), ite_eq_right (by omega), ite_eq_right (by omega)] at hq
      unfold longFee at hq
      split at hq
      · exact absurd hq (by simp)
      · simp only [Fee.pay.injEq] at hq
        obtain ⟨g1, g2⟩ := sum_price_le (K := (roundeds H).toKind) ho.ready (w := windowWords p.val (counted t pairs).card) (by omega) (I := counted t pairs) hcard
        rw [ho.terms] at g1 g2
        rw [← hq]; dsimp only; constructor <;> omega
    have e1 : i1.val = (pairs + 1) * (16 + windowWords p.val (counted t pairs).card) := by rw [hi1, hc, hlast, hi, hcall, hw]
    have e2 : i2.val = (pairs + 1) * windowWords p.val (counted t pairs).card := by rw [hi2, hc, hlast, hw]
    exact plus_small (q := ⟨(pairs + 1) * (16 + windowWords p.val (counted t pairs).card), (pairs + 1) * windowWords p.val (counted t pairs).card⟩) hpl ⟨e1, e2⟩
      (by dsimp only; omega) (by dsimp only; omega)

/-- **`Rounded::partial_sums_of_products`** refuses, charges and answers as the reference says: pairs + 1 numbers, and number j
is the sum up to product j. -/
theorem partial_sums_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {start : rounded.Rounded} {xs ys : sum.Strided rounded.Rounded}
    (hs : Good H start.value) (hx : ∀ x ∈ xs.items.val, Good H x.value) (hy : ∀ y ∈ ys.items.val, Good H y.value) (pairs : Usize) (p : U64) :
    Charged I m (listsFee xs ys pairs.val (partsFee (roundedTerms H start xs ys) pairs.val p.val))
      (fun l => l.val.length = pairs.val + 1 ∧ ∀ j ≤ pairs.val, ∃ r, l.val[j]? = some r ∧ Good H r.value ∧
        value H r.value = roundedPart (roundedTerms H start xs ys) pairs.val p.val j)
      (sum.Rounded.partial_sums_of_products I start xs ys pairs p m) := by
  have hone1 := (one_rounded H).choose_spec.1
  have hcode : sum.Rounded.partial_sums_of_products I start xs ys pairs p m =
      callFirst rounded.Rounded.Insts.Rezanova_numericsSumFactor I m start (roundeds H).one xs ys pairs p (fun pl t => sum.price_of_parts pl t p) (fun t val budget1 => do
        let i ← sum.Terms.count rounded.Rounded.Insts.Rezanova_numericsSumFactor t
        if i > 1#usize
        then
          let f ← sum.filled rounded.Rounded.Insts.Rezanova_numericsSumFactor t val p true
          ok (core.result.Result.Ok f.parts, budget1)
        else
          let parts ←
            if t.first = 1#usize
            then do
              let r3 ← rounded.Rounded.ZERO
              alloc.vec.Vec.push (alloc.vec.Vec.new rounded.Rounded) r3
            else ok (alloc.vec.Vec.new rounded.Rounded)
          if i = 1#usize
          then
            let r3 ← sum.Terms.short rounded.Rounded.Insts.Rezanova_numericsSumFactor t p
            let parts1 ← alloc.vec.Vec.push parts r3
            ok (core.result.Result.Ok parts1, budget1)
          else ok (core.result.Result.Ok parts, budget1)) := by
    unfold sum.Rounded.partial_sums_of_products callFirst
    rw [hone1, bind_ok]
    have hone : (roundeds H).one = (one_rounded H).choose := by unfold roundeds; rfl
    rw [hone]
    simp only
    congr 1; funext r
    congr 1; funext cf
    cases cf with
    | Break residual => rfl
    | Continue t => dsimp only; congr 1
  rw [hcode, parts_fee H]
  refine charged_call I m (roundeds H) ⟨hs, hx, hy⟩ pairs p (fun tm pl q ho hq hpl => price_of_parts_spec H ho hq hpl) fun tm pl ho ha hf => ?_
  set t := roundedTerms H start xs ys with ht
  change (roundeds H).Open tm t pairs.val p.val at ho
  change (roundeds H).Ahead tm t pairs.val p.val pl at ha
  change ∀ s, (roundeds H).fee t pairs.val p.val ≠ .refuse s at hf
  obtain ⟨n, hn, hnc⟩ := of_spec (count_spec ho.ready)
  rw [ho.range] at hnc
  have hcard : (counted t pairs.val).card = pairs.val + 1 - firstOf t := by unfold counted; rw [Nat.card_Ico]
  have hf1 := firstOf_le t
  by_cases h2 : 2 ≤ (counted t pairs.val).card
  · obtain ⟨a1, a2⟩ := ha h2
    obtain ⟨f, hf1, hf2⟩ := of_spec (filled_spec ho.ready ho.precise a1 a2 true)
    obtain ⟨g1, g2⟩ := hf2.parts rfl
    rw [ho.last] at g1 g2
    refine ⟨f.parts, ⟨g1, fun j hj => ?_⟩, fun m' => ?_⟩
    · obtain ⟨r, r1, r2⟩ := g2 j (by omega)
      refine ⟨r, r1, r2.1, ?_⟩
      unfold roundedPart partBefore
      rw [ite_eq_right (by omega), r2.2, a1.lowEq, ho.range, ho.terms]
      have : firsts tm j = counted t j := by unfold firsts counted; rw [ho.first]
      rw [this]
    · rw [hn, bind_ok, ite_eq_left ((UScalar.lt_equiv _ _).mpr (by rw [hnc]; show 1 < _; omega)), hf1, bind_ok]
  · -- At most one product: 0 first if the start does not count, then the product.
    obtain ⟨z, hz, hz1⟩ := of_spec (rounded_zero_spec H)
    have hfirst : ∀ h : firstOf t = 1, tm.first = 1#usize := fun h => UScalar.eq_of_val_eq (by rw [ho.first, h]; rfl)
    have hngt : ¬ n > 1#usize := fun h => by have h : 1 < n.val := (UScalar.lt_equiv _ _).mp h; omega
    obtain ⟨l, hl, hl1, hl2⟩ : ∃ l : alloc.vec.Vec rounded.Rounded, (if tm.first = 1#usize then do
              let r3 ← rounded.Rounded.ZERO
              alloc.vec.Vec.push (alloc.vec.Vec.new rounded.Rounded) r3
            else ok (alloc.vec.Vec.new rounded.Rounded) : Result (alloc.vec.Vec rounded.Rounded)) = ok l ∧ l.val.length = firstOf t ∧
              (firstOf t = 1 → l.val = [z]) := by
      by_cases h : firstOf t = 1
      · rw [ite_eq_left (hfirst h), hz, bind_ok]
        obtain ⟨l, hl, hl1⟩ := of_spec (alloc.vec.Vec.push_spec (alloc.vec.Vec.new rounded.Rounded) z (by simp; scalar_tac))
        exact ⟨l, hl, by rw [hl1, h]; simp, fun _ => by rw [hl1]; simp⟩
      · rw [ite_eq_right (fun h' => h (by rw [← ho.first, h']; rfl))]
        exact ⟨_, rfl, by simp; omega, fun h' => absurd h' h⟩
    have hzero : firstOf t = 1 → Near H p.val (partBefore t pairs.val p.val 0) z := fun h =>
      near_zero H (by unfold counted; rw [h]; rfl) hz1
    by_cases h1 : (counted t pairs.val).card = 1
    · obtain ⟨b, hb, hb1⟩ := of_spec (short_near H ho h1 hf)
      obtain ⟨l2, hl3, hl4⟩ := of_spec (alloc.vec.Vec.push_spec l b (by rw [hl1]; scalar_tac))
      refine ⟨l2, ⟨by rw [hl4]; simp [hl1]; omega, fun j hj => ?_⟩, fun m' => ?_⟩
      · rcases (by omega : firstOf t = 0 ∨ firstOf t = 1) with h0 | h0
        · have hj0 : j = pairs.val := by omega
          have hln : l.val = [] := List.eq_nil_of_length_eq_zero (by rw [hl1, h0])
          exact ⟨b, by rw [hl4, hln, show j = 0 by omega]; rfl, by rw [hj0]; exact hb1⟩
        · by_cases hj0 : j = 0
          · subst hj0; exact ⟨z, by rw [hl4, hl2 h0]; rfl, hzero h0⟩
          · have hj1 : j = pairs.val := by omega
            exact ⟨b, by rw [hl4, hl2 h0, show j = 1 by omega]; rfl, by rw [hj1]; exact hb1⟩
      · rw [hn, bind_ok, ite_eq_right hngt, hl, bind_ok, ite_eq_left (UScalar.eq_of_val_eq (by rw [hnc, h1]; rfl)), hb, bind_ok, hl3, bind_ok]
    · have h0 : (counted t pairs.val).card = 0 := by omega
      have hf0 : firstOf t = 1 := by omega
      refine ⟨l, ⟨by rw [hl1]; omega, fun j hj => ?_⟩, fun m' => ?_⟩
      · exact ⟨z, by rw [hl2 hf0, show j = 0 by omega]; rfl, by rw [show j = 0 by omega]; exact hzero hf0⟩
      · rw [hn, bind_ok, ite_eq_right hngt, hl, bind_ok, ite_eq_right (fun h => h1 (by rw [← hnc, h]; rfl))]

theorem partial_sums_cost_spec {start : rounded.Rounded} {xs ys : sum.Strided rounded.Rounded}
    (hs : Good H start.value) (hx : ∀ x ∈ xs.items.val, Good H x.value) (hy : ∀ y ∈ ys.items.val, Good H y.value) (pairs : Usize) (p : U64) :
    Fees (listsFee xs ys pairs.val (partsFee (roundedTerms H start xs ys) pairs.val p.val)) (sum.Rounded.partial_sums_of_products_cost start xs ys pairs p) := by
  have hone1 := (one_rounded H).choose_spec.1
  have hcode : sum.Rounded.partial_sums_of_products_cost start xs ys pairs p =
      callCost rounded.Rounded.Insts.Rezanova_numericsSumFactor start (roundeds H).one xs ys pairs p (fun pl t => sum.price_of_parts pl t p) := by
    unfold sum.Rounded.partial_sums_of_products_cost callCost
    rw [hone1, bind_ok]
    have hone : (roundeds H).one = (one_rounded H).choose := by unfold roundeds; rfl
    rw [hone]
    simp only
    congr 1; funext r
    congr 1; funext cf
    cases cf with
    | Break residual => rfl
    | Continue t => dsimp only; congr 1
  rw [hcode, parts_fee H]
  exact fees_call (roundeds H) ⟨hs, hx, hy⟩ pairs p (fun tm pl q ho hq hpl => price_of_parts_spec H ho hq hpl)

end Sums
