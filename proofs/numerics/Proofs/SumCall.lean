-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What every call of a long sum does first (`Terms::new`, `plan` and the sums of at most one product in
`crates/rezanova-numerics/src/sum.rs`): it looks at the lists, refuses or gives a price, and has done no work yet. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumFill
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding

set_option maxRecDepth 8192

namespace Sums

variable {H : Facts ops} {T : Type} {F : sum.Factor T}

/-- A kind of factor with its own operations, for sums of at most one product. -/
structure Whole (H : Facts ops) (F : sum.Factor T) extends Kind H F where
  aloneFee : Term → ℕ → Fee
  singleFee : Term → ℕ → Fee
  Alone : Term → ℕ → T → Prop
  Single : Term → ℕ → T → Prop
  one : T
  one_fine : Fine one
  one_mid : num H (mid one) = ⟨1, 0⟩
  one_rad : pair (rad one) = ⟨0, 0⟩
  rounding_cost : ∀ {x}, Fine x → ∀ p : U64, Fees (aloneFee (toKind.term x one) p.val) (F.rounding_cost x p)
  single_cost : ∀ {x y}, Fine x → Fine y → ∀ p : U64, Fees (singleFee (toKind.term x y) p.val) (F.single_cost x y p)
  rounding : ∀ {x}, Fine x → ∀ p : U64, (∀ s, aloneFee (toKind.term x one) p.val ≠ .refuse s) →
    F.rounding x p ⦃ r => Alone (toKind.term x one) p.val r ⦄
  single : ∀ {x y}, Fine x → Fine y → ∀ p : U64, (∀ s, singleFee (toKind.term x y) p.val ≠ .refuse s) →
    F.single x y p ⦃ r => Single (toKind.term x y) p.val r ⦄

/-- The products of a call as the reference sees them (`SumReference.lean`, "Whole calls"). -/
noncomputable def Kind.products (K : Kind H F) (start : T) (xs ys : sum.Strided T) : ℕ → Term
  | 0 => ⟨num H (K.mid start), pair (K.rad start), ⟨1, 0⟩, ⟨0, 0⟩⟩
  | i + 1 => match pick xs i, pick ys i with
    | some x, some y => K.term x y
    | _, _ => ⟨⟨0, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩⟩

/-- The program's record of a call. -/
def record (start one : T) (xs ys : sum.Strided T) (first last : Usize) : sum.Terms T :=
  { start := start, one := one, xs := xs, ys := ys, first := first, «end» := last }

/-- A copy of the record is the same record. -/
theorem terms_clone (tm : sum.Terms T) : sum.Terms.Insts.CoreCloneClone.clone tm = ok tm := rfl

theorem products_succ (K : Kind H F) (start : T) (xs ys : sum.Strided T) (i : ℕ) : K.products start xs ys (i + 1) =
    match pick xs i, pick ys i with
    | some x, some y => K.term x y
    | _, _ => ⟨⟨0, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩⟩ := rfl

theorem at_products (K : Whole H F) (start : T) (xs ys : sum.Strided T) (first last : Usize) :
    K.at (record start K.one xs ys first last) = K.products start xs ys := by
  funext i
  cases i with
  | zero =>
    show K.term start K.one = _
    unfold Kind.term; rw [K.one_mid, K.one_rad]; rfl
  | succ i =>
    rw [products_succ]
    have e : factorsAt (record start K.one xs ys first last) (i + 1) = (pick xs i).bind fun x => (pick ys i).map fun y => (x, y) := by
      unfold factorsAt; rw [ite_eq_right (by omega)]; rfl
    unfold Kind.at
    rw [e]
    cases pick xs i <;> cases pick ys i <;> rfl

theorem max_products : sum.MAX_PRODUCTS = ok 67108864#usize := by
  unfold sum.MAX_PRODUCTS
  obtain ⟨v, hv, h⟩ := of_spec (x := (1#usize <<< 26#i32 : Result Usize)) (p := fun v => v.val = 67108864) (by
    step as ⟨v, h1, h2⟩
    · rcases System.Platform.numBits_eq with h | h <;> simp [UScalarTy.numBits, h]
    rw [h1]
    rcases System.Platform.numBits_eq with h | h <;> simp [Usize.size, Usize.numBits, UScalarTy.numBits, h, Nat.shiftLeft_eq])
  rw [hv]; congr 1; exact UScalar.eq_of_val_eq (by rw [h]; simp)

/-- What lets a call pass before its products are looked at. -/
def Allowed (t : ℕ → Term) (xs ys : sum.Strided T) (pairs p : ℕ) : Prop :=
  Holds xs pairs ∧ Holds ys pairs ∧ Precise p ∧ (counted t pairs).card ≤ 2^26

/-- **`Terms::new`** refuses with `Range`, or gives the record of the call. -/
theorem new_spec (K : Whole H F) {start : T} (hs : K.Fine start) {xs ys : sum.Strided T} (hx : ∀ x ∈ xs.items.val, K.Fine x)
    (hy : ∀ y ∈ ys.items.val, K.Fine y) (pairs : Usize) (p : U64) :
    sum.Terms.new F (start, K.one) xs ys pairs p ⦃ r =>
      (¬ Allowed (K.products start xs ys) xs ys pairs.val p.val ∧ r = .Err .Range) ∨
      (Allowed (K.products start xs ys) xs ys pairs.val p.val ∧ ∃ first last : Usize, r = .Ok (record start K.one xs ys first last) ∧
        first.val = firstOf (K.products start xs ys) ∧ last.val = pairs.val + 1 ∧ K.Ready (record start K.one xs ys first last)) ⦄ := by
  unfold sum.Terms.new
  set t := K.products start xs ys with ht
  have hf1 := firstOf_le t
  have hcard : (counted t pairs.val).card = pairs.val + 1 - firstOf t := by unfold counted; rw [Nat.card_Ico]
  step with (is_precision_spec p) as ⟨b, hb⟩
  split
  · next h1 =>
    have hp := hb.mp h1
    rw [max_products]
    simp only [bind_ok]
    split
    · next h2 =>
      have h2 : 67108864 < pairs.val := (UScalar.lt_equiv _ _).mp h2
      rw [WP.spec_ok]
      exact Or.inl ⟨fun h => by have := h.2.2.2; omega, rfl⟩
    · next h2 =>
      have h2 : pairs.val ≤ 67108864 := by by_contra hc; exact h2 ((UScalar.lt_equiv _ _).mpr (not_le.mp hc))
      step with (holds_spec xs pairs) as ⟨b1, hb1⟩
      split
      · next h3 =>
        step with (holds_spec ys pairs) as ⟨b2, hb2⟩
        split
        · next h4 =>
          have ta : (t 0).a.m = H.val (K.mid start).mant := rfl
          have tr : (t 0).r.m = 0 ↔ (K.rad start).mant.val = 0 := pair_zero
          simp only [K.middle, K.radius, bind_ok, radius_zero]
          obtain ⟨b3, hb3e, hb3⟩ := of_spec (show dyadic.Dyadic.is_zero (K.mid start) ⦃ b => b = decide (H.val (K.mid start).mant = 0) ⦄ from
            is_zero_spec H (K.good hs).fine)
          rw [hb3e, bind_ok]
          have hfirst : (if b3 = true then
                if decide ((K.rad start).mant.val = 0) = true then ok 1#usize else ok 0#usize
              else ok 0#usize : Result Usize) ⦃ first => first.val = firstOf t ⦄ := by
            unfold firstOf
            split
            · next h5 =>
              have h5 : (t 0).a.m = 0 := by rw [hb3] at h5; rw [ta]; simpa using h5
              split
              · next h6 => rw [WP.spec_ok, ite_eq_left ⟨h5, tr.mpr (of_decide_eq_true h6)⟩]; rfl
              · next h6 => rw [WP.spec_ok, ite_eq_right (fun h => h6 (decide_eq_true (tr.mp h.2)))]; rfl
            · next h5 =>
              have h5 : ¬ (t 0).a.m = 0 := by rw [hb3] at h5; rw [ta]; simpa using h5
              rw [WP.spec_ok, ite_eq_right (fun h => h5 h.1)]; rfl
          step with hfirst as ⟨first, hfi⟩
          step as ⟨last, hla⟩
          step as ⟨n, hn⟩
          have hla : last.val = pairs.val + 1 := by omega
          have hn : n.val = (counted t pairs.val).card := by rw [hcard, ← hfi, ← hla]; omega
          split
          · next h5 =>
            have h5 : 67108864 < n.val := (UScalar.lt_equiv _ _).mp h5
            rw [WP.spec_ok]
            exact Or.inl ⟨fun h => by have := h.2.2.2; omega, rfl⟩
          · next h5 =>
            have h5 : n.val ≤ 67108864 := by by_contra hc; exact h5 ((UScalar.lt_equiv _ _).mpr (not_le.mp hc))
            rw [WP.spec_ok]
            have g1 := hb1.mp h3; have g2 := hb2.mp h4
            refine Or.inr ⟨⟨g1, g2, hp, by omega⟩, first, last, rfl, hfi, hla, ?_⟩
            exact ⟨hs, K.one_fine, hx, hy, by show Holds xs (last.val - 1); rw [hla]; exact g1, by show Holds ys (last.val - 1); rw [hla]; exact g2,
              by show first.val ≤ 1; omega, by show 1 ≤ last.val; omega, by show last.val - first.val ≤ 2^26; omega⟩
        · next h4 => rw [WP.spec_ok]; exact Or.inl ⟨fun h => h4 (hb2.mpr h.2.1), rfl⟩
      · next h3 => rw [WP.spec_ok]; exact Or.inl ⟨fun h => h3 (hb1.mpr h.1), rfl⟩
  · next h1 => rw [WP.spec_ok]; exact Or.inl ⟨fun h => h1 (hb.mpr h.2.2.1), rfl⟩

/-! ### The price -/

/-- `callFee` with the fees of this kind. -/
noncomputable def Whole.fee (K : Whole H F) (t : ℕ → Term) (pairs p : ℕ) : Fee :=
  callFee t pairs p K.extra.val (K.aloneFee (t 0) p) (K.singleFee (t 1) p)

/-- A call after `Terms::new`, with what the rest needs. -/
structure Whole.Open (K : Whole H F) (tm : sum.Terms T) (t : ℕ → Term) (pairs p : ℕ) : Prop where
  ready : K.Ready tm
  terms : K.at tm = t
  range : range tm = counted t pairs
  first : tm.first.val = firstOf t
  last : tm.end.val = pairs + 1
  one : tm.one = K.one
  precise : Precise p

theorem open_of_new (K : Whole H F) {start : T} {xs ys : sum.Strided T} {pairs p : ℕ} (hA : Allowed (K.products start xs ys) xs ys pairs p) {first last : Usize}
    (h1 : first.val = firstOf (K.products start xs ys)) (h2 : last.val = pairs + 1) (h3 : K.Ready (record start K.one xs ys first last)) :
    K.Open (record start K.one xs ys first last) (K.products start xs ys) pairs p :=
  ⟨h3, at_products K start xs ys first last, by unfold range counted; show Finset.Ico first.val last.val = _; rw [h1, h2], h1, h2, rfl, hA.2.2.1⟩

/-- The factors of product 1. -/
theorem factor_one {K : Whole H F} {tm : sum.Terms T} {t : ℕ → Term} {pairs p : ℕ} (h : K.Open tm t pairs p) (h1 : 1 < tm.end.val) :
    ∃ x y, sum.Terms.factors F tm 1#usize = ok (x, y) ∧ K.Fine x ∧ K.Fine y ∧ t 1 = K.term x y := by
  obtain ⟨⟨x, y⟩, hxy, hx, hy, hat⟩ := of_spec (factors_spec h.ready 1#usize (by simpa using h1))
  exact ⟨x, y, hxy, hx, hy, by rw [← h.terms]; exact hat⟩

theorem term_zero {K : Whole H F} {tm : sum.Terms T} {t : ℕ → Term} {pairs p : ℕ} (h : K.Open tm t pairs p) : t 0 = K.term tm.start K.one := by
  rw [← h.terms, ← h.one]; rfl

/-- **`short_price`** for at most one product. -/
theorem short_price_spec {K : Whole H F} {tm : sum.Terms T} {t : ℕ → Term} {pairs : ℕ} {p : U64} (h : K.Open tm t pairs p.val) (hc : (counted t pairs).card < 2) :
    Fees (K.fee t pairs p.val) (sum.Terms.short_price F tm p) := by
  have hcard := h.range ▸ range_card h.ready
  have hcr : (counted t pairs).card = tm.end.val - tm.first.val := by rw [← h.range]; unfold range; rw [Nat.card_Ico]
  unfold Whole.fee callFee sum.Terms.short_price
  rw [ite_eq_right (by simp only [not_or, not_not]; exact ⟨h.precise, by omega⟩)]
  obtain ⟨n, hn, hnc⟩ := of_spec (count_spec h.ready)
  rw [h.range] at hnc
  rw [hn, bind_ok]
  by_cases h0 : (counted t pairs).card = 0
  · rw [ite_eq_left h0, ite_eq_left (UScalar.eq_of_val_eq (by rw [hnc, h0]; rfl))]
    obtain ⟨c, hc1, hc2⟩ := of_spec fixed_spec
    exact ⟨c, by rw [hc1, bind_ok], hc2⟩
  · rw [ite_eq_right h0, ite_eq_left (show (counted t pairs).card = 1 by omega), ite_eq_right (show ¬ n = 0#usize from fun h' => h0 (by rw [← hnc, h']; rfl))]
    by_cases hf : firstOf t = 0
    · rw [ite_eq_left hf, ite_eq_left (UScalar.eq_of_val_eq (by rw [h.first, hf]; rfl)), term_zero h]
      exact K.rounding_cost h.ready.start p
    · rw [ite_eq_right hf, ite_eq_right (fun h' => hf (by rw [← h.first, h']; rfl))]
      have := firstOf_le t; have h1 := h.first
      obtain ⟨x, y, hxy, hx, hy, h2⟩ := factor_one h (by omega)
      rw [hxy, bind_ok, h2]
      exact K.single_cost hx hy p

/-- What the plan of a call promises beside its price. -/
def Whole.Ahead (K : Whole H F) (tm : sum.Terms T) (t : ℕ → Term) (pairs : ℕ) (p : ℕ) (pl : sum.Plan) : Prop :=
  2 ≤ (counted t pairs).card → Places K.toKind tm p pl.low pl.unit ∧ pl.bits.val = max p ((range tm).sup fun i => long (K.at tm i))

theorem place_bounds {v : WithBot ℤ} (h : TopInside v) {k : ℕ} (hk : k ≤ 2^28) : -2^62 + 2^29 + 2^10 ≤ place v k ∧ place v k + k ≤ 2^62 - 2^30 := by
  unfold place
  cases v with
  | bot => rw [WithBot.unbotD_bot]; omega
  | coe e => have := h e rfl; unfold Inside at this; rw [WithBot.unbotD_coe]; omega

/-- **`plan`**: the fee of the whole call, and the places of a window. -/
theorem call_spec {K : Whole H F} {tm : sum.Terms T} {t : ℕ → Term} {pairs : ℕ} {p : U64} (h : K.Open tm t pairs p.val) :
    sum.plan F tm p ⦃ r => match K.fee t pairs p.val with
      | .refuse s => r = .Err (stop s)
      | .pay q => ∃ pl, r = .Ok pl ∧ Is pl.price q ∧ K.Ahead tm t pairs p.val pl ⦄ := by
  have hcard : (counted t pairs).card ≤ 2^26 := h.range ▸ range_card h.ready
  by_cases hc : (counted t pairs).card < 2
  · have hf := short_price_spec h hc
    unfold sum.plan
    step with (count_spec h.ready) as ⟨n, hn⟩
    rw [h.range] at hn
    rw [ite_eq_left ((UScalar.lt_equiv _ _).mpr (by rw [hn]; exact hc))]
    generalize K.fee t pairs p.val = f at hf ⊢
    cases f with
    | refuse s =>
      rw [show sum.Terms.short_price F tm p = _ from hf]
      simp [core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
    | pay q =>
      obtain ⟨c, hc1, hc2⟩ := hf
      rw [hc1]
      simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_ok, WP.spec_ok]
      exact ⟨_, rfl, hc2, fun h' => absurd hc (not_lt.mpr h')⟩
  · have h2 : 2 ≤ (range tm).card := by rw [h.range]; omega
    have e : K.fee t pairs p.val = longFee (range tm) (K.at tm) K.extra.val p.val := by
      unfold Whole.fee callFee
      rw [ite_eq_right (by simp only [not_or, not_not]; exact ⟨h.precise, by omega⟩), ite_eq_right (by omega), ite_eq_right (by omega), h.range, h.terms]
    rw [e]
    apply WP.spec_mono (plan_spec h.ready h2 h.precise)
    intro r hr
    have htop : ∀ q, longFee (range tm) (K.at tm) K.extra.val p.val = .pay q →
        TopInside ((range tm).sup fun i => (K.at tm i).top) ∧ TopInside ((range tm).sup fun i => (K.at tm i).spread) := by
      intro q hq
      unfold longFee at hq
      split at hq
      · exact absurd hq (by simp)
      · next h' => simp only [not_or, not_not] at h'; exact ⟨h'.2.1, h'.2.2⟩
    cases hq : longFee (range tm) (K.at tm) K.extra.val p.val with
    | refuse s => rw [hq] at hr; exact hr
    | pay q =>
      rw [hq] at hr
      obtain ⟨pl, hr1, hr2⟩ := hr
      obtain ⟨t1, t2⟩ := htop q hq
      have hg := bits_count (range_card h.ready)
      have hp := h.precise.2
      refine ⟨pl, hr1, hr2.price, fun _ => ⟨⟨hr2.low, hr2.unit, ?_, ?_⟩, hr2.bits⟩⟩
      · have := place_bounds t1 (k := p.val + bits ((range tm).card : ℤ) + 2) (by omega)
        rw [hr2.low]; unfold lowOf; push_cast at this ⊢; omega
      · have := place_bounds t2 (k := 35) (by omega)
        rw [hr2.unit]; unfold unitOf; omega

/-- **`short`** for exactly one product. -/
theorem short_spec {K : Whole H F} {tm : sum.Terms T} {t : ℕ → Term} {pairs : ℕ} {p : U64} (h : K.Open tm t pairs p.val) (hc : (counted t pairs).card = 1)
    (hf : ∀ s, K.fee t pairs p.val ≠ .refuse s) :
    sum.Terms.short F tm p ⦃ r => if firstOf t = 0 then K.Alone (t 0) p.val r else K.Single (t 1) p.val r ⦄ := by
  have hcr : (counted t pairs).card = tm.end.val - tm.first.val := by rw [← h.range]; unfold range; rw [Nat.card_Ico]
  unfold Whole.fee callFee at hf
  rw [ite_eq_right (by simp only [not_or, not_not]; exact ⟨h.precise, by omega⟩), ite_eq_right (by omega), ite_eq_left hc] at hf
  unfold sum.Terms.short
  by_cases h0 : firstOf t = 0
  · rw [ite_eq_left h0] at hf
    simp only [ite_eq_left h0]
    rw [ite_eq_left (UScalar.eq_of_val_eq (by rw [h.first, h0]; rfl))]
    rw [term_zero h] at hf ⊢
    exact K.rounding h.ready.start p hf
  · rw [ite_eq_right h0] at hf
    simp only [ite_eq_right h0]
    rw [ite_eq_right (fun h' => h0 (by rw [← h.first, h']; rfl))]
    have := firstOf_le t; have h1 := h.first
    obtain ⟨x, y, hxy, hx, hy, h2⟩ := factor_one h (by omega)
    rw [hxy, bind_ok]
    rw [h2] at hf ⊢
    exact K.single hx hy p hf

end Sums
