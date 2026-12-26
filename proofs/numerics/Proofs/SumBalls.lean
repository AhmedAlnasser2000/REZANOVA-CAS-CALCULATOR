-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Long sums with balls (`Ball::sum_of_products` in `crates/rezanova-numerics/src/sum.rs`): the call refuses, charges and answers
exactly as `SumReference.lean` says, and for all numbers in the balls the exact sum lies in the answer. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumOps
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding

set_option maxRecDepth 8192

namespace Sums

variable (H : Facts ops)

theorem pair_value (r : radius.Radius) : (pair r).value = Radii.val r := by show ((r.mant.val : ℤ) : ℚ) * _ = (r.mant.val : ℚ) * _; push_cast; rfl

theorem disc_pair (b : ball.Ball) : disc1 (num H b.mid) (pair b.rad) = disc H b := by unfold disc1 disc; rw [pair_value]; rfl

/-- The number 1 as a ball, as the program writes it. -/
theorem one_ball : ∃ b, (∃ d, dyadic.Dyadic.ONE = ok d ∧ ball.Ball.exact d = ok b) ∧ Balls.Fine H b ∧ num H b.mid = ⟨1, 0⟩ ∧ pair b.rad = ⟨0, 0⟩ := by
  obtain ⟨d, hd, h1, h2⟩ := of_spec (one_spec H)
  refine ⟨⟨d, radius.Radius.ZERO⟩, ⟨d, hd, by unfold ball.Ball.exact; rfl⟩, ⟨h1, stored_zero⟩, h2, ?_⟩
  unfold radius.Radius.ZERO; rfl

/-- Balls as factors of a long sum. -/
noncomputable def balls : Whole H ball.Ball.Insts.Rezanova_numericsSumFactor where
  Fine := Balls.Fine H
  mid b := b.mid
  rad b := b.rad
  extra := ball.Ball.Insts.Rezanova_numericsSumFactor.EXTRA
  middle _ := rfl
  radius _ := rfl
  good h := h.1
  stored h := h.2
  extra_ok := rfl
  extra_le := by simp [ball.Ball.Insts.Rezanova_numericsSumFactor.EXTRA, cost.CALL]
  aloneFee t p := ballRoundFee t.a t.r p
  singleFee t p := ballMulFee t.a t.r t.b t.s p
  Alone t p r := Is H (around p t.a.value t.r.value) r
  Single t p r := Is H (mulDisc p (disc1 t.a t.r) (disc1 t.b t.s)) r
  one := (one_ball H).choose
  one_fine := (one_ball H).choose_spec.2.1
  one_mid := (one_ball H).choose_spec.2.2.1
  one_rad := (one_ball H).choose_spec.2.2.2
  rounding_cost h p := round_cost_spec H h p
  single_cost hx hy p := mul_cost_spec H hx hy p
  rounding {x} h p hf := by
    show ball.Ball.rounded x p ⦃ r => Is H (around p.val (num H x.mid).value (pair x.rad).value) r ⦄
    rw [pair_value]; exact rounded_ball_spec H h p hf
  single {x y} hx hy p hf := by
    show ball.Ball.product x y p ⦃ r => Is H (mulDisc p.val (disc1 (num H x.mid) (pair x.rad)) (disc1 (num H y.mid) (pair y.rad))) r ⦄
    rw [disc_pair, disc_pair]; exact product_spec H hx hy p hf

theorem balls_extra : (balls H).extra.val = 16 := by
  show ball.Ball.Insts.Rezanova_numericsSumFactor.EXTRA.val = 16
  simp [ball.Ball.Insts.Rezanova_numericsSumFactor.EXTRA, cost.CALL]

/-- The products of a call: start · 1, x₀ · y₀, x₁ · y₁, … -/
noncomputable def ballTerms (start : ball.Ball) (xs ys : sum.Strided ball.Ball) : ℕ → Term := (balls H).products start xs ys

theorem balls_fee (t : ℕ → Term) (pairs p : ℕ) : (balls H).fee t pairs p = ballSumOfFee t pairs p := by
  unfold Whole.fee ballSumOfFee; rw [balls_extra]; rfl

/-- The window's number and the units, made into a ball. -/
theorem finish_spec {tm : sum.Terms ball.Ball} {pl : sum.Plan} {p : U64} (h : (balls H).Ready tm) (hpr : Precise p.val)
    (hp : Places (balls H).toKind tm p.val pl.low pl.unit) {f : sum.Filled} (hf : Filled (balls H).toKind tm p.val pl.low.val pl.unit.val false f) :
    (do
      let radii ← radius.Radius.from_units f.units pl.unit
      let cuts ← radius.Radius.from_units f.cut pl.low
      let r3 ← radius.Radius.add_up radii cuts
      ball.around { mant := f.sum, exp := pl.low } r3 p) ⦃ b => Is H (sumDisc (range tm) ((balls H).at tm) p.val) b ⦄ := by
  have hl := hp.lowIn; have hu := hp.unitIn
  have hg := bits_count (range_card h)
  unfold radius.Radius.from_units
  step with (Radii.from_word_spec f.units (e := pl.unit) ⟨by omega, by omega⟩) as ⟨r1, ha⟩
  obtain ⟨a1, a2, a3⟩ := ha
  step with (Radii.from_word_spec f.cut (e := pl.low) ⟨by omega, by omega⟩) as ⟨r2, hb⟩
  obtain ⟨b1, b2, b3⟩ := hb
  have k1 : Radii.Between (-2^62 + 2^29 - 30) (2^62 - 2^29 + 35) r1 := fun h0 => by rcases a3 with a3 | a3 <;> omega
  have k2 : Radii.Between (-2^62 + 2^29 - 30) (2^62 - 2^29 + 35) r2 := fun h0 => by rcases b3 with b3 | b3 <;> omega
  step with (Radii.add_up_spec a1 b1 (fun h0 => by have := k1 h0; omega) (fun h0 => by have := k2 h0; omega)
    (fun h0 h1 => by have := k1 h0; have := k2 h1; rw [abs_lt]; omega)) as ⟨r3, c1, c2, c3⟩
  have k3 := c3 _ _ k1 k2
  have hready := ready_sum hp (Finset.Subset.refl _) hpr.2 (range_card h) hf.fine hf.sum
  apply WP.spec_mono (around_spec H hpr hready c1 (fun h0 => by have := k3 h0; omega))
  rintro b ⟨d1, d2⟩
  refine ⟨d1, ?_⟩
  have e1 : ((f.units.val : ℕ) : ℚ) = (radii (range tm) ((balls H).at tm) pl.unit.val : ℤ) := by rw [← hf.units]; push_cast; rfl
  rw [d2]
  unfold sumDisc
  rw [← hp.lowEq, ← hp.unitEq]
  congr 1
  rw [rnd_eq c2, rnd_eq a2, rnd_eq b2, e1, hf.cut]; rfl

/-- Four steps and a last one, seen as one step and a last one. -/
theorem last_step {α β γ δ ε : Type} (A : Result α) (B : Result β) (C : α → β → Result γ) (D : γ → Result δ) (E : δ → Result ε) :
    (do let a ← A; let b ← B; let c ← C a b; let d ← D c; E d) = (do let d ← (do let a ← A; let b ← B; let c ← C a b; D c); E d) := by
  refine Eq.symm ((Aeneas.Std.bind_assoc_eq _ _ _).trans ?_)
  congr 1; funext a
  refine (Aeneas.Std.bind_assoc_eq _ _ _).trans ?_
  congr 1; funext b
  exact Aeneas.Std.bind_assoc_eq _ _ _

/-- **`Ball::sum_of_products`** refuses, charges and answers as the reference says. -/
theorem ball_sum_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {start : ball.Ball} {xs ys : sum.Strided ball.Ball} (hs : Balls.Fine H start)
    (hx : ∀ x ∈ xs.items.val, Balls.Fine H x) (hy : ∀ y ∈ ys.items.val, Balls.Fine H y) (pairs : Usize) (p : U64) :
    Charged I m (listsFee xs ys pairs.val (ballSumOfFee (ballTerms H start xs ys) pairs.val p.val))
      (Is H (ballSum (ballTerms H start xs ys) pairs.val p.val)) (sum.Ball.sum_of_products I start xs ys pairs p m) := by
  obtain ⟨d1, hd1, hd2⟩ := (one_ball H).choose_spec.1
  have hcode : sum.Ball.sum_of_products I start xs ys pairs p m =
      callFirst ball.Ball.Insts.Rezanova_numericsSumFactor I m start (balls H).one xs ys pairs p (fun pl _ => ok pl.price) (fun t val budget1 => do
        let i ← sum.Terms.count ball.Ball.Insts.Rezanova_numericsSumFactor t
        match i.val with
        | 0 => let b ← ball.Ball.ZERO
               ok (core.result.Result.Ok b, budget1)
        | 1 =>
          let b ← sum.Terms.short ball.Ball.Insts.Rezanova_numericsSumFactor t p
          ok (core.result.Result.Ok b, budget1)
        | _ =>
          let filled ← sum.filled ball.Ball.Insts.Rezanova_numericsSumFactor t val p false
          let radii ← radius.Radius.from_units filled.units val.unit
          let cuts ← radius.Radius.from_units filled.cut val.low
          let r3 ← radius.Radius.add_up radii cuts
          let b ← ball.around { mant := filled.sum, exp := val.low } r3 p
          ok (core.result.Result.Ok b, budget1)) := by
    unfold sum.Ball.sum_of_products callFirst
    rw [hd1, bind_ok, hd2, bind_ok]
    have hone : (balls H).one = (one_ball H).choose := by unfold balls; rfl
    rw [hone]
    simp only [bind_ok]
    congr 1; funext r
    congr 1; funext cf
    cases cf with
    | Break residual => rfl
    | Continue t => dsimp only; congr 1
  rw [hcode, ← balls_fee, ← priced_id (listsFee _ _ _ _)]
  refine charged_call I m (balls H) ⟨hs, hx, hy⟩ pairs p (fun tm pl q _ _ hq => by rw [WP.spec_ok]; exact hq) fun tm pl ho ha hf => ?_
  obtain ⟨n, hn, hnc⟩ := of_spec (count_spec ho.ready)
  rw [ho.range] at hnc
  change ∃ r, Is H (ballSum ((balls H).products start xs ys) pairs.val p.val) r ∧ _
  unfold ballSum
  by_cases h0 : (counted ((balls H).products start xs ys) pairs.val).card = 0
  · obtain ⟨b, hb, hb1⟩ := of_spec (zero_ball_spec H)
    refine ⟨b, by rw [ite_eq_left h0]; exact hb1, fun m' => ?_⟩
    rw [hn, bind_ok, hnc, h0]
    simp only [hb, bind_ok]
  by_cases h1 : (counted ((balls H).products start xs ys) pairs.val).card = 1
  · obtain ⟨b, hb, hb1⟩ := of_spec (short_spec ho h1 hf)
    refine ⟨b, ?_, fun m' => ?_⟩
    · rw [ite_eq_right h0, ite_eq_left h1]
      split at hb1
      · next h => rw [ite_eq_left h]; exact hb1
      · next h => rw [ite_eq_right h]; exact hb1
    · rw [hn, bind_ok, hnc, h1]
      simp only [hb, bind_ok]
  · obtain ⟨a1, a2⟩ := ha (by omega)
    obtain ⟨f, hf1, hf2⟩ := of_spec (filled_spec ho.ready ho.precise a1 a2 false)
    obtain ⟨b, hb, hb1⟩ := of_spec (finish_spec H ho.ready ho.precise a1 hf2)
    refine ⟨b, ?_, fun m' => ?_⟩
    · rw [ite_eq_right h0, ite_eq_right h1, ← ho.range, ← ho.terms]; exact hb1
    · rw [hn, bind_ok]
      obtain ⟨k, hk⟩ : ∃ k, n.val = k + 2 := ⟨n.val - 2, by omega⟩
      rw [hk]
      simp only [hf1, bind_ok]
      refine (last_step (radius.Radius.from_units f.units pl.unit) (radius.Radius.from_units f.cut pl.low) (fun a b => radius.Radius.add_up a b)
        (fun r3 => ball.around { mant := f.sum, exp := pl.low } r3 p) (fun b => ok (core.result.Result.Ok b, m'))).trans ?_
      rw [hb, bind_ok]

/-- **For every number u in the start, v in the first list and w in the second, u + Σ v·w lies in the answer.** -/
theorem ball_sum_inside {start : ball.Ball} {xs ys : sum.Strided ball.Ball} (pairs p : ℕ) {u : ℝ} {v w : ℕ → ℝ} (hu : (disc H start).Has u)
    (h : ∀ i < pairs, ∃ x y, pick xs i = some x ∧ pick ys i = some y ∧ (disc H x).Has (v i) ∧ (disc H y).Has (w i)) :
    (ballSum (ballTerms H start xs ys) pairs p).Has (u + ∑ i ∈ Finset.range pairs, v i * w i) := by
  set t := ballTerms H start xs ys with ht
  -- The numbers of the products, with the start as u · 1.
  let a : ℕ → ℝ := fun i => match i with | 0 => u | i + 1 => v i
  let b : ℕ → ℝ := fun i => match i with | 0 => 1 | i + 1 => w i
  have h0 : t 0 = ⟨num H start.mid, pair start.rad, ⟨1, 0⟩, ⟨0, 0⟩⟩ := rfl
  have hu0 : (disc1 (t 0).a (t 0).r).Has u := by rw [h0]; show (disc1 (num H start.mid) (pair start.rad)).Has u; rw [disc_pair]; exact hu
  have h1 : (disc1 (t 0).b (t 0).s).Has 1 := by rw [h0]; show |(1:ℝ) - (((⟨1, 0⟩ : Num).value : ℚ) : ℝ)| ≤ (((⟨0, 0⟩ : Num).value : ℚ) : ℝ); simp [Num.value]
  have hsucc : ∀ i < pairs, (disc1 (t (i + 1)).a (t (i + 1)).r).Has (v i) ∧ (disc1 (t (i + 1)).b (t (i + 1)).s).Has (w i) := by
    intro i hi
    obtain ⟨x, y, hx, hy, hv, hw⟩ := h i hi
    have e : t (i + 1) = (balls H).term x y := by rw [ht]; unfold ballTerms; rw [products_succ, hx, hy]
    rw [e]
    exact ⟨by show (disc1 (num H x.mid) (pair x.rad)).Has _; rw [disc_pair]; exact hv, by show (disc1 (num H y.mid) (pair y.rad)).Has _; rw [disc_pair]; exact hw⟩
  have hmem : ∀ i ∈ counted t pairs, (disc1 (t i).a (t i).r).Has (a i) ∧ (disc1 (t i).b (t i).s).Has (b i) := by
    intro i hi
    have hi := (Finset.mem_Ico.mp hi).2
    cases i with
    | zero => exact ⟨hu0, h1⟩
    | succ i => exact hsucc i (by omega)
  have hsum : u + ∑ i ∈ Finset.range pairs, v i * w i = ∑ i ∈ counted t pairs, a i * b i := by
    rw [counted_sum (fun i => a i * b i)]
    · show _ = u * 1 + _; rw [mul_one]
    · intro hf
      obtain ⟨z1, z2⟩ := start_zero hf
      have : |u - (((t 0).a.value : ℚ) : ℝ)| ≤ (((t 0).r.value : ℚ) : ℝ) := hu0
      rw [show (t 0).a.value = 0 by simp [Num.value, z1], show (t 0).r.value = 0 by simp [Num.value, z2]] at this
      have : u = 0 := by simpa using this
      show u * 1 = 0; rw [this]; simp
  unfold ballSum
  have hcard : (counted t pairs).card = pairs + 1 - firstOf t := by unfold counted; rw [Nat.card_Ico]
  have hf1 := firstOf_le t
  split
  · next hc =>
    rw [hsum, Finset.card_eq_zero.mp hc]; simp [Disc.Has]
  split
  · next hc0 hc =>
    split
    · next hf =>
      have hp0 : pairs = 0 := by omega
      subst hp0
      rw [Finset.range_zero, Finset.sum_empty, add_zero]
      exact around_has hu0.rad_nonneg hu0
    · next hf =>
      have hp1 : pairs = 1 := by omega
      subst hp1
      have e : counted t 1 = {1} := by unfold counted; rw [show firstOf t = 1 by omega]; rfl
      rw [hsum, e, Finset.sum_singleton]
      obtain ⟨g1, g2⟩ := hsucc 0 (by omega)
      exact mul_inside p g1 g2
  · rw [hsum]
    exact sum_inside _ _ p (fun i hi => (hmem i hi).1) (fun i hi => (hmem i hi).2)

/-- The cost function gives the fee that the sum charges. -/
theorem ball_sum_cost_spec {start : ball.Ball} {xs ys : sum.Strided ball.Ball} (hs : Balls.Fine H start)
    (hx : ∀ x ∈ xs.items.val, Balls.Fine H x) (hy : ∀ y ∈ ys.items.val, Balls.Fine H y) (pairs : Usize) (p : U64) :
    Fees (listsFee xs ys pairs.val (ballSumOfFee (ballTerms H start xs ys) pairs.val p.val)) (sum.Ball.sum_of_products_cost start xs ys pairs p) := by
  obtain ⟨d1, hd1, hd2⟩ := (one_ball H).choose_spec.1
  have hcode : sum.Ball.sum_of_products_cost start xs ys pairs p =
      callCost ball.Ball.Insts.Rezanova_numericsSumFactor start (balls H).one xs ys pairs p (fun pl _ => ok pl.price) := by
    unfold sum.Ball.sum_of_products_cost callCost
    rw [hd1, bind_ok, hd2, bind_ok]
    have hone : (balls H).one = (one_ball H).choose := by unfold balls; rfl
    rw [hone]
    simp only [bind_ok]
    congr 1; funext r
    congr 1; funext cf
    cases cf with
    | Break residual => rfl
    | Continue t => dsimp only; congr 1
  rw [hcode, ← balls_fee, ← priced_id (listsFee _ _ _ _)]
  exact fees_call (balls H) ⟨hs, hx, hy⟩ pairs p (fun tm pl q _ _ hq => by rw [WP.spec_ok]; exact hq)

end Sums
