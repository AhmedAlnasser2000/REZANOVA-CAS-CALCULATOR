-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The one pass of a long sum (`Pass` and `fill` in `crates/rezanova-numerics/src/sum.rs`), for every window that keeps the law
of `Window.lean`: it holds the sum of the cut products, how many of them lost something, and the units of the radius. With
`every` it also gives all partial sums, each rounded once. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumPlan
import Proofs.SumRadii
import Proofs.SumBounds
import Proofs.Rounded
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding Windows

set_option maxRecDepth 8192

namespace Sums

variable {H : Facts ops} {T : Type} {F : sum.Factor T}

/-! ### One product -/

/-- **`lose`** adds one cut product to the window and says whether something was lost. -/
theorem lose_spec {W : Type} {I : window.Window W} {longest cap : ℕ} (L : Law H I longest cap) (hcap : cap ≤ 2^30) {pass : sum.Pass W} {s : ℤ}
    (hs : L.Holds pass.window s) (bs : bits s ≤ cap) {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) {t : Term}
    (ta : t.a = num H a) (tb : t.b = num H b) (hl : long t ≤ longest) {low : I64} (h1 : -2^62 ≤ low.val ∧ low.val ≤ 2^62)
    (htop : t.top ≤ ((low.val + cap : ℤ) : WithBot ℤ)) :
    sum.Pass.lose I pass a b low ⦃ r => (r.1 = true ↔ t.Loses low.val) ∧ L.Holds r.2.window (s + t.cut low.val) ∧
      r.2.cut = pass.cut ∧ r.2.units = pass.units ⦄ := by
  have am : t.a.m = H.val a.mant := by rw [ta]; rfl
  have bm : t.b.m = H.val b.mant := by rw [tb]; rfl
  have ae : t.a.e = a.exp.val := by rw [ta]; rfl
  have be : t.b.e = b.exp.val := by rw [tb]; rfl
  unfold sum.Pass.lose dyadic.Dyadic.is_zero
  step with (is_zero_spec H ha.fine) as ⟨z1, hz1⟩
  split
  · next h =>
    have h0 : t.a.m = 0 := by rw [hz1] at h; rw [am]; simpa using h
    rw [WP.spec_ok, Term.cut_zero (Or.inl h0), add_zero]
    exact ⟨by simp [Term.Loses, h0], hs, rfl, rfl⟩
  · next h =>
    have a0 : t.a.m ≠ 0 := by rw [hz1] at h; rw [am]; simpa using h
    step with (is_zero_spec H hb.fine) as ⟨z2, hz2⟩
    split
    · next h' =>
      have h0 : t.b.m = 0 := by rw [hz2] at h'; rw [bm]; simpa using h'
      rw [WP.spec_ok, Term.cut_zero (Or.inr h0), add_zero]
      exact ⟨by simp [Term.Loses, h0], hs, rfl, rfl⟩
    · next h' =>
      have b0 : t.b.m ≠ 0 := by rw [hz2] at h'; rw [bm]; simpa using h'
      rw [Term.top_eq a0 b0, WithBot.coe_le_coe] at htop
      have pa := bits_pos a0; have pb := bits_pos b0
      have ea := ha.exp_lt; have eb := hb.exp_lt
      step with (top_spec H ha) as ⟨i, hi⟩
      step with (top_spec H hb) as ⟨j, hj⟩
      rw [← am, ← ae] at hi; rw [← bm, ← be] at hj
      step as ⟨k, hk⟩
      split
      · next hle =>
        have hle : k.val ≤ low.val := (IScalar.le_equiv _ _).mp hle
        rw [WP.spec_ok, Term.cut_below a0 b0 (by omega), add_zero]
        exact ⟨by simp only [true_iff]; exact ⟨a0, b0, by omega⟩, hs, rfl, rfl⟩
      · next hle =>
        have hle : ¬ k.val ≤ low.val := fun h => hle ((IScalar.le_equiv _ _).mpr h)
        unfold long at hl
        have hf : Fits (num H a) (num H b) low.val longest cap := by
          rw [← ta, ← tb]
          exact ⟨a0, b0, by omega, by omega, by omega, htop⟩
        obtain ⟨⟨lost, w⟩, hr, r1, r2⟩ := of_spec (L.add hs bs ha hb hf)
        rw [hr, bind_ok]
        show ok (lost, { pass with window := w }) ⦃ _ ⦄
        rw [WP.spec_ok]
        rw [← ta, ← tb] at r1 r2
        exact ⟨r1.trans ⟨fun h => ⟨a0, b0, h⟩, fun h => h.2.2⟩, r2, rfl, rfl⟩

/-- What a pass holds after the products of J. -/
structure Passed {W : Type} {I : window.Window W} {longest cap : ℕ} (L : Law H I longest cap) (K : Kind H F) (tm : sum.Terms T) (low unit : ℤ)
    (J : Finset ℕ) (pass : sum.Pass W) : Prop where
  holds : L.Holds pass.window (cutSum J (K.at tm) low)
  cut : pass.cut.val = cuts J (K.at tm) low
  units : (pass.units.val : ℤ) = radii J (K.at tm) unit
  small : pass.units.val ≤ J.card * (3 * 2^35)

/-- What a kind of window needs to hold this sum. -/
structure Room (K : Kind H F) (tm : sum.Terms T) (p longest cap : ℕ) : Prop where
  longLe : ∀ i ∈ range tm, long (K.at tm i) ≤ longest
  capLe : p + 2 * bits ((range tm).card : ℤ) + 2 ≤ cap
  most : cap ≤ 2^30

/-- The two last places of a sum, far enough from the limits. -/
structure Places (K : Kind H F) (tm : sum.Terms T) (p : ℕ) (low unit : I64) : Prop where
  lowEq : low.val = lowOf (range tm) (K.at tm) p
  unitEq : unit.val = unitOf (range tm) (K.at tm)
  lowIn : -2^62 + 2^29 + 2^10 ≤ low.val ∧ low.val + (p + 2 * bits ((range tm).card : ℤ) + 2 : ℕ) ≤ 2^62 - 2^29 - 2^10
  unitIn : -2^62 + 2^29 ≤ unit.val ∧ unit.val ≤ 2^62 - 2^29

theorem range_card {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) : (range tm).card ≤ 2^26 := by
  unfold range; rw [Nat.card_Ico]; exact h.most

/-- **`take`** goes on by one product. -/
theorem take_spec {W : Type} {I : window.Window W} {longest cap : ℕ} (L : Law H I longest cap) {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm)
    {p : ℕ} (hr : Room K tm p longest cap) {plan : sum.Plan} (hp : Places K tm p plan.low plan.unit) {J : Finset ℕ} (hJ : J ⊆ range tm)
    {i : Usize} (hi : i.val ∈ range tm) (hni : i.val ∉ J) {pass : sum.Pass W} (hs : Passed L K tm plan.low.val plan.unit.val J pass) :
    sum.Pass.take I F pass tm i plan ⦃ r => Passed L K tm plan.low.val plan.unit.val (insert i.val J) r ⦄ := by
  have hie : i.val < tm.end.val := (Finset.mem_Ico.mp hi).2
  have hcard := range_card h
  have hJc : J.card < (range tm).card := by
    have h1 := Finset.card_le_card (Finset.insert_subset hi hJ)
    rw [Finset.card_insert_of_notMem hni] at h1; omega
  unfold sum.Pass.take
  obtain ⟨⟨x, y⟩, hxy, hx, hy, hat⟩ := of_spec (factors_spec h i hie)
  dsimp only at hx hy hat
  rw [hxy, bind_ok]
  simp only [K.middle, bind_ok]
  have hbits : bits (cutSum J (K.at tm) plan.low.val) ≤ cap := by rw [hp.lowEq]; exact (cutSum_bits hJ).trans hr.capLe
  have htop : (K.at tm i.val).top ≤ ((plan.low.val + cap : ℤ) : WithBot ℤ) := by
    have h1 := top_room (t := K.at tm) (p := p) hi
    rw [← hp.lowEq] at h1
    refine h1.trans (WithBot.coe_le_coe.mpr ?_)
    have := hr.capLe; push_cast; omega
  have hli := hp.lowIn
  step with (lose_spec L hr.most hs.holds hbits (K.good hx) (K.good hy) (t := K.at tm i.val) (by rw [hat]; rfl) (by rw [hat]; rfl) (hr.longLe _ hi)
    ⟨by omega, by omega⟩ htop) as ⟨lost, pass1, r1, r2, r3, r4⟩
  have hcle : pass.cut.val ≤ 2^26 := by rw [hs.cut]; exact (Finset.card_filter_le _ _).trans (by omega)
  have hcuts : cuts (insert i.val J) (K.at tm) plan.low.val = pass.cut.val + if (K.at tm i.val).Loses plan.low.val then 1 else 0 := by
    unfold cuts
    rw [Finset.filter_insert, hs.cut]
    split
    · rw [Finset.card_insert_of_notMem (by simp [hni])]; rfl
    · rfl
  have hcount : (if lost = true then do
          let i1 ← pass1.cut + 1#u64
          ok { pass1 with cut := i1 }
        else ok pass1 : Result (sum.Pass W)) ⦃ q => q.window = pass1.window ∧ q.units = pass1.units ∧ q.cut.val = cuts (insert i.val J) (K.at tm) plan.low.val ⦄ := by
    split
    · next hlost =>
      step as ⟨c, hc⟩
      rw [hcuts, ite_eq_left (r1.mp hlost), hc, r3]
    · next hlost =>
      rw [WP.spec_ok, hcuts, ite_eq_right (mt r1.mpr hlost), r3]; simp
  step with hcount as ⟨q, q1, q2, q3⟩
  have hspread : (K.term x y).spread ≤ ((plan.unit.val + 35 : ℤ) : WithBot ℤ) := by
    have h1 := spread_le (t := K.at tm) hi
    rw [hat] at h1
    rw [hp.unitEq]; unfold unitOf place
    cases hE : (range tm).sup fun i => (K.at tm i).spread with
    | bot => rw [hE, le_bot_iff] at h1; rw [h1]; exact bot_le
    | coe e => rw [hE] at h1; refine h1.trans (WithBot.coe_le_coe.mpr ?_); rw [WithBot.unbotD_coe]; push_cast; omega
  step with (spread_spec K hx hy ⟨by have := hp.unitIn; omega, by have := hp.unitIn; omega⟩ hspread) as ⟨u, hu, bu⟩
  have hsm := hs.small
  have hJ26 : J.card * (3 * 2^35) ≤ 2^26 * (3 * 2^35) := Nat.mul_le_mul_right _ (by omega)
  step as ⟨v, hv⟩
  refine ⟨?_, q3, ?_, ?_⟩
  · show L.Holds q.window _
    rw [q1]
    have : cutSum (insert i.val J) (K.at tm) plan.low.val = cutSum J (K.at tm) plan.low.val + (K.at tm i.val).cut plan.low.val := by
      unfold cutSum; rw [Finset.sum_insert hni]; ring
    rw [this]; exact r2
  · show (v.val : ℤ) = _
    have : radii (insert i.val J) (K.at tm) plan.unit.val = radii J (K.at tm) plan.unit.val + (K.at tm i.val).units plan.unit.val := by
      unfold radii; rw [Finset.sum_insert hni]; ring
    rw [this, hv, q2, r4]; push_cast; rw [hs.units, hu, hat]
  · show v.val ≤ _
    rw [Finset.card_insert_of_notMem hni, hv, q2, r4, add_mul]; omega

/-! ### Partial sums -/

/-- The numbers of the first products, up to number j. -/
def firsts (tm : sum.Terms T) (j : ℕ) : Finset ℕ := Finset.Ico tm.first.val (j + 1)

/-- A list of partial sums, each cut in the one window and rounded once. Number j holds the products up to number j. -/
def Parts (K : Kind H F) (tm : sum.Terms T) (p : ℕ) (low : ℤ) (l : List rounded.Rounded) (n : ℕ) : Prop :=
  l.length = n ∧ ∀ j < n, ∃ r, l[j]? = some r ∧ Near H p (cutSum (firsts tm j) (K.at tm) low * 2^low) r

theorem Parts.push {K : Kind H F} {tm : sum.Terms T} {p : ℕ} {low : ℤ} {l : List rounded.Rounded} {n : ℕ} (h : Parts K tm p low l n)
    {r : rounded.Rounded} (hr : Near H p (cutSum (firsts tm n) (K.at tm) low * 2^low) r) : Parts K tm p low (l ++ [r]) (n + 1) := by
  refine ⟨by simp [h.1], fun j hj => ?_⟩
  by_cases hjn : j < n
  · obtain ⟨q, h1, h2⟩ := h.2 j hjn
    exact ⟨q, by rw [List.getElem?_append_left (by rw [h.1]; exact hjn)]; exact h1, h2⟩
  · have : j = n := by omega
    subst this
    exact ⟨r, by rw [← h.1]; simp, hr⟩

/-- A number in the window, ready to be rounded. -/
theorem ready_sum {K : Kind H F} {tm : sum.Terms T} {p : ℕ} {low unit : I64} (hp : Places K tm p low unit) {J : Finset ℕ} (hJ : J ⊆ range tm)
    (hp27 : p ≤ 2^27) (hc : (range tm).card ≤ 2^26) {z : rezanova_bigint.repr.BigInt} (hf : H.fine z) (hv : H.val z = cutSum J (K.at tm) low.val) :
    Ready H p (cutSum J (K.at tm) low.val * 2^low.val) ⟨z, low⟩ := by
  have hb : bits (H.val z) ≤ p + 2 * bits ((range tm).card : ℤ) + 2 := by rw [hv, hp.lowEq]; exact cutSum_bits hJ
  have hg := bits_count hc
  have hl := hp.lowIn
  refine ⟨hf, by show bits (H.val z) ≤ _; omega, ⟨⟨by show _ < low.val; omega, by show low.val < _; omega⟩, fun _ => ?_⟩, Or.inl ?_⟩
  · show Roomy 2 low.val (bits (H.val z))
    unfold Roomy; constructor <;> omega
  · show (H.val z : ℚ) * 2^low.val = _; rw [hv]

/-- **`Pass::rounded`** gives the partial sum up to here, rounded once. -/
theorem rounded_spec {W : Type} {I : window.Window W} {longest cap : ℕ} (L : Law H I longest cap) {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm)
    {p : U64} (hpr : Precise p.val) (hr : Room K tm p.val longest cap) {low unit : I64} (hp : Places K tm p.val low unit) {J : Finset ℕ} (hJ : J ⊆ range tm)
    {pass : sum.Pass W} (hs : Passed L K tm low.val unit.val J pass) :
    sum.Pass.rounded I pass low p ⦃ r => Near H p.val (cutSum J (K.at tm) low.val * 2^low.val) r ⦄ := by
  unfold sum.Pass.rounded
  have hbits : bits (cutSum J (K.at tm) low.val) ≤ cap := by rw [hp.lowEq]; exact (cutSum_bits hJ).trans hr.capLe
  step with (L.total hs.holds hbits) as ⟨z, hf, hv⟩
  exact nearest_spec H hpr (ready_sum hp hJ hpr.2 (range_card h) hf hv)

/-! ### The loop -/

/-- What the whole pass gives. -/
structure Filled (K : Kind H F) (tm : sum.Terms T) (p : ℕ) (low unit : ℤ) (every : Bool) (f : sum.Filled) : Prop where
  fine : H.fine f.sum
  sum : H.val f.sum = cutSum (range tm) (K.at tm) low
  cut : f.cut.val = cuts (range tm) (K.at tm) low
  units : (f.units.val : ℤ) = radii (range tm) (K.at tm) unit
  small : f.units.val ≤ (range tm).card * (3 * 2^35)
  parts : every = true → Parts K tm p low f.parts.val tm.end.val

theorem fill_spec {W : Type} {I : window.Window W} {longest cap : ℕ} (L : Law H I longest cap) {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm)
    {p : U64} (hpr : Precise p.val) (hr : Room K tm p.val longest cap) {plan : sum.Plan} (hp : Places K tm p.val plan.low plan.unit) (every : Bool) :
    sum.fill F I tm plan p every ⦃ f => Filled K tm p.val plan.low.val plan.unit.val every f ⦄ := by
  unfold sum.fill
  have hfirst := h.first; have hlast := h.last; have hmost := h.most
  have hrange : ∀ i : ℕ, i < tm.end.val → firsts tm i ⊆ range tm := fun i hi k hk => by
    unfold firsts at hk; unfold range; simp only [Finset.mem_Ico] at hk ⊢; omega
  have hsub : ∀ i : ℕ, i ≤ tm.end.val → Finset.Ico tm.first.val i ⊆ range tm := fun i hi k hk => by
    unfold range; simp only [Finset.mem_Ico] at hk ⊢; omega
  obtain ⟨w, hwe, hw⟩ := of_spec L.empty
  rw [hwe, bind_ok]
  -- Before the loop the list holds the sum of no product, if there is one.
  have hstart : (if every = true then
        if tm.first = 1#usize then do
          let r ← rounded.Rounded.ZERO
          alloc.vec.Vec.push (alloc.vec.Vec.new rounded.Rounded) r
        else ok (alloc.vec.Vec.new rounded.Rounded)
      else ok (alloc.vec.Vec.new rounded.Rounded) : Result (alloc.vec.Vec rounded.Rounded)) ⦃ v =>
        every = true → Parts K tm p.val plan.low.val v.val tm.first.val ⦄ := by
    split
    · split
      · next h1 =>
        have h1 : tm.first.val = 1 := by rw [h1]; rfl
        step with (rounded_zero_spec H) as ⟨z, hz, hz0⟩
        step as ⟨v, hv⟩
        rw [hv, h1]
        refine Parts.push (n := 0) ⟨rfl, fun j hj => absurd hj (by omega)⟩ ⟨hz, ?_⟩
        have : firsts tm 0 = ∅ := by unfold firsts; rw [h1]; simp
        rw [hz0, this]; simp [cutSum]
        exact rnd_eq (Or.inl ⟨rfl, rfl⟩)
      · next h1 =>
        have h1 : tm.first.val = 0 := by
          have : tm.first.val ≠ 1 := fun h' => h1 (UScalar.eq_of_val_eq h')
          omega
        rw [WP.spec_ok, h1]
        exact fun _ => ⟨rfl, fun j hj => absurd hj (by omega)⟩
    · next h1 => rw [WP.spec_ok]; exact fun h' => absurd h' h1
  step with hstart as ⟨v0, hv0⟩
  have hloop : sum.fill_loop F I tm.start tm.one tm.xs.items tm.xs.start tm.xs.step tm.ys.items tm.ys.start tm.ys.step tm.first tm.end plan p every
      { window := w, cut := 0#u64, units := 0#u64 } v0 tm.first ⦃ r => Passed L K tm plan.low.val plan.unit.val (range tm) r.1 ∧
        (every = true → Parts K tm p.val plan.low.val r.2.val tm.end.val) ⦄ := by
    unfold sum.fill_loop
    apply loop.spec_decr_nat (measure := fun (_, _, _, i) => tm.end.val - i.val)
      (inv := fun (plan1, pass, parts, i) => plan1 = plan ∧ tm.first.val ≤ i.val ∧ i.val ≤ tm.end.val ∧
        Passed L K tm plan.low.val plan.unit.val (Finset.Ico tm.first.val i.val) pass ∧ (every = true → Parts K tm p.val plan.low.val parts.val i.val))
    · rintro ⟨plan1, pass, parts, i⟩ ⟨h0, h1, h2, h3, h4⟩
      unfold sum.fill_loop.body
      dsimp only at h0 h1 h2 h3 h4 ⊢
      subst h0
      split
      · next hlt =>
        have hlt : i.val < tm.end.val := (UScalar.lt_equiv _ _).mp hlt
        have himem : i.val ∈ range tm := by unfold range; simp only [Finset.mem_Ico]; omega
        step with (take_spec L h hr hp (hsub i.val h2) himem (by simp) h3) as ⟨pass1, hp1⟩
        rw [← Ico_next h1] at hp1
        have hev : (if every = true then do
              let r ← sum.Pass.rounded I pass1 plan1.low p
              let parts2 ← alloc.vec.Vec.push parts r
              ok (plan1, parts2)
            else ok (plan1, parts) : Result (sum.Plan × alloc.vec.Vec rounded.Rounded)) ⦃ r => r.1 = plan1 ∧
              (every = true → Parts K tm p.val plan1.low.val r.2.val (i.val + 1)) ⦄ := by
          split
          · next he =>
            have h4 := h4 he
            step with (rounded_spec L h hpr hr hp (hrange i.val hlt) hp1) as ⟨r, hrn⟩
            have hl : parts.val.length < Usize.max := by rw [h4.1]; scalar_tac
            step as ⟨parts2, hparts⟩
            exact fun _ => by rw [hparts]; exact h4.push hrn
          · next he => rw [WP.spec_ok]; exact ⟨rfl, fun h' => absurd h' he⟩
        obtain ⟨⟨plan2, parts2⟩, hq, q1, q2⟩ := of_spec hev
        rw [hq, bind_ok]
        dsimp only at q1 q2 ⊢
        step as ⟨j, hj⟩
        rw [hj]
        exact ⟨q1, by omega, by omega, hp1, q2, by omega⟩
      · next hlt =>
        have hlt : ¬ i.val < tm.end.val := fun h' => hlt ((UScalar.lt_equiv _ _).mpr h')
        have hie : i.val = tm.end.val := by omega
        rw [WP.spec_ok]
        rw [hie] at h3 h4
        exact ⟨h3, h4⟩
    · refine ⟨rfl, le_refl _, by omega, ?_, hv0⟩
      rw [Finset.Ico_self]
      exact ⟨by simpa [cutSum] using hw, by simp [cuts], by simp [radii], by simp⟩
  obtain ⟨⟨pass, parts⟩, hl, l1, l2⟩ := of_spec hloop
  rw [hl, bind_ok]
  dsimp only at l1 l2 ⊢
  have hbits : bits (cutSum (range tm) (K.at tm) plan.low.val) ≤ cap := by rw [hp.lowEq]; exact (cutSum_bits (Finset.Subset.refl _)).trans hr.capLe
  step with (L.total l1.holds hbits) as ⟨z, hf, hv⟩
  exact ⟨hf, hv, l1.cut, l1.units, l1.small, l2⟩

/-- **`filled`** chooses the smallest window that is large enough; which one makes no difference. -/
theorem filled_spec {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) {p : U64} (hpr : Precise p.val) {plan : sum.Plan}
    (hp : Places K tm p.val plan.low plan.unit) (hb : plan.bits.val = max p.val ((range tm).sup fun i => long (K.at tm i))) (every : Bool) :
    sum.filled F tm plan p every ⦃ f => Filled K tm p.val plan.low.val plan.unit.val every f ⦄ := by
  have hlong : ∀ i ∈ range tm, long (K.at tm i) ≤ plan.bits.val := fun i hi => by
    rw [hb]; exact (Finset.le_sup (f := fun i => long (K.at tm i)) hi).trans (le_max_right _ _)
  have hpb : p.val ≤ plan.bits.val := by rw [hb]; exact le_max_left _ _
  have hg := bits_count (range_card h)
  have hall : ∀ i ∈ range tm, long (K.at tm i) ≤ 2^28 := fun i _ => max_le (at_bits h i).1 (at_bits h i).2
  have hp27 := hpr.2
  unfold sum.filled
  split
  · next h1 =>
    have h1 : plan.bits.val ≤ 64 := (UScalar.le_equiv _ _).mp h1
    exact fill_spec (narrow H (W := 2#usize) (T := 4#usize) (S := 6#usize) ⟨by simp, by simp, by simp, by simp, by simp⟩) h hpr
      ⟨fun i hi => (hlong i hi).trans (by simpa using h1), by simp; omega, by simp⟩ hp every
  split
  · next h1 =>
    have h1 : plan.bits.val ≤ 128 := (UScalar.le_equiv _ _).mp h1
    exact fill_spec (narrow H (W := 4#usize) (T := 8#usize) (S := 10#usize) ⟨by simp, by simp, by simp, by simp, by simp⟩) h hpr
      ⟨fun i hi => (hlong i hi).trans (by simpa using h1), by simp; omega, by simp⟩ hp every
  split
  · next h1 =>
    have h1 : plan.bits.val ≤ 256 := (UScalar.le_equiv _ _).mp h1
    exact fill_spec (narrow H (W := 8#usize) (T := 16#usize) (S := 18#usize) ⟨by simp, by simp, by simp, by simp, by simp⟩) h hpr
      ⟨fun i hi => (hlong i hi).trans (by simpa using h1), by simp; omega, by simp⟩ hp every
  split
  · next h1 =>
    have h1 : plan.bits.val ≤ 512 := (UScalar.le_equiv _ _).mp h1
    exact fill_spec (narrow H (W := 16#usize) (T := 32#usize) (S := 34#usize) ⟨by simp, by simp, by simp, by simp, by simp⟩) h hpr
      ⟨fun i hi => (hlong i hi).trans (by simpa using h1), by simp; omega, by simp⟩ hp every
  · exact fill_spec (wide H) h hpr ⟨hall, by omega, by omega⟩ hp every

end Sums
