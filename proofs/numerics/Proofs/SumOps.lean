-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The public long sums of `crates/rezanova-numerics/src/sum.rs`. Each call refuses, charges and answers exactly as
`SumReference.lean` says, and for every number in the balls the exact sum lies in the answer (`ball_sum_inside`). -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumCall
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding

set_option maxRecDepth 8192

namespace Sums

/-! ### Every call has the same frame -/

section
variable {H : Facts ops} {T : Type} {F : sum.Factor T}

/-- A call: look at the lists, plan, charge once, then work. -/
noncomputable def callFirst {M α : Type} (F : sum.Factor T) (I : rezanova_bigint.cost.Meter M) (m : M) (start one : T) (xs ys : sum.Strided T) (pairs : Usize) (p : U64)
    (price : sum.Plan → sum.Terms T → Result rezanova_bigint.cost.Cost)
    (work : sum.Terms T → sum.Plan → M → Result (core.result.Result α meter.Refusal × M)) : Result (core.result.Result α meter.Refusal × M) := do
  let r ← sum.Terms.new F (start, one) xs ys pairs p
  let cf ← core.result.Result.Insts.CoreOpsTry.branch r
  match cf with
  | core.ops.control_flow.ControlFlow.Continue t =>
    let r1 ← sum.plan F t p
    let cf1 ← core.result.Result.Insts.CoreOpsTry.branch r1
    match cf1 with
    | core.ops.control_flow.ControlFlow.Continue val =>
      let c ← price val t
      let (r2, budget1) ← I.charge m c
      let cf2 ← core.result.Result.Insts.CoreOpsTry.branch r2
      match cf2 with
      | core.ops.control_flow.ControlFlow.Continue _ => work t val budget1
      | core.ops.control_flow.ControlFlow.Break residual =>
        let r3 ← core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α meter.Refusal.Insts.CoreConvertFromStop residual
        ok (r3, budget1)
    | core.ops.control_flow.ControlFlow.Break residual =>
      let r2 ← core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α (core.convert.FromSame meter.Refusal) residual
      ok (r2, m)
  | core.ops.control_flow.ControlFlow.Break residual =>
    let r1 ← core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α (core.convert.FromSame meter.Refusal) residual
    ok (r1, m)

/-- Its cost function. -/
noncomputable def callCost (F : sum.Factor T) (start one : T) (xs ys : sum.Strided T) (pairs : Usize) (p : U64)
    (price : sum.Plan → sum.Terms T → Result rezanova_bigint.cost.Cost) : Result (core.result.Result rezanova_bigint.cost.Cost meter.Refusal) := do
  let r ← sum.Terms.new F (start, one) xs ys pairs p
  let cf ← core.result.Result.Insts.CoreOpsTry.branch r
  match cf with
  | core.ops.control_flow.ControlFlow.Continue t =>
    let r1 ← sum.plan F t p
    let cf1 ← core.result.Result.Insts.CoreOpsTry.branch r1
    match cf1 with
    | core.ops.control_flow.ControlFlow.Continue val =>
      let c ← price val t
      ok (core.result.Result.Ok c)
    | core.ops.control_flow.ControlFlow.Break residual =>
      core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual rezanova_bigint.cost.Cost (core.convert.FromSame meter.Refusal) residual
  | core.ops.control_flow.ControlFlow.Break residual =>
    core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual rezanova_bigint.cost.Cost (core.convert.FromSame meter.Refusal) residual

/-- The fee of a call whose lists may reach outside their arrays. -/
noncomputable def listsFee (xs ys : sum.Strided T) (pairs : ℕ) (f : Fee) : Fee :=
  open Classical in if Holds xs pairs ∧ Holds ys pairs then f else .refuse .range

/-- A fee with another price. -/
def priced (g : Price → Price) : Fee → Fee
  | .refuse s => .refuse s
  | .pay q => .pay (g q)

/-- The numbers a call gets. -/
structure Whole.Given (K : Whole H F) (start : T) (xs ys : sum.Strided T) : Prop where
  start : K.Fine start
  xs : ∀ x ∈ xs.items.val, K.Fine x
  ys : ∀ y ∈ ys.items.val, K.Fine y

/-- What happens before the charge: a refusal, or the record and the plan. -/
theorem before (K : Whole H F) {start : T} {xs ys : sum.Strided T} (hg : K.Given start xs ys) (pairs : Usize) (p : U64) :
    (∃ s, listsFee xs ys pairs.val (K.fee (K.products start xs ys) pairs.val p.val) = .refuse s ∧
      (sum.Terms.new F (start, K.one) xs ys pairs p = ok (.Err (stop s)) ∨
        ∃ tm, sum.Terms.new F (start, K.one) xs ys pairs p = ok (.Ok tm) ∧ sum.plan F tm p = ok (.Err (stop s)))) ∨
    (∃ q tm pl, listsFee xs ys pairs.val (K.fee (K.products start xs ys) pairs.val p.val) = .pay q ∧ K.fee (K.products start xs ys) pairs.val p.val = .pay q ∧
      sum.Terms.new F (start, K.one) xs ys pairs p = ok (.Ok tm) ∧ sum.plan F tm p = ok (.Ok pl) ∧
      K.Open tm (K.products start xs ys) pairs.val p.val ∧ Is pl.price q ∧ K.Ahead tm (K.products start xs ys) pairs.val p.val pl) := by
  set t := K.products start xs ys with ht
  obtain ⟨r, hr, h⟩ := of_spec (new_spec K hg.start hg.xs hg.ys pairs p)
  rcases h with ⟨hA, rfl⟩ | ⟨hA, first, last, rfl, h1, h2, h3⟩
  · refine Or.inl ⟨.range, ?_, Or.inl hr⟩
    unfold listsFee
    split
    · next hh =>
      unfold Whole.fee callFee
      rw [ite_eq_left]
      by_contra hc
      simp only [not_or, not_not, not_lt] at hc
      exact hA ⟨hh.1, hh.2, hc.1, hc.2⟩
    · rfl
  · have ho := open_of_new K hA h1 h2 h3
    obtain ⟨r1, hr1, h4⟩ := of_spec (call_spec ho)
    have hl : listsFee xs ys pairs.val (K.fee t pairs.val p.val) = K.fee t pairs.val p.val := by
      unfold listsFee; rw [ite_eq_left ⟨hA.1, hA.2.1⟩]
    rw [hl]
    cases hf : K.fee t pairs.val p.val with
    | refuse s => rw [hf] at h4; exact Or.inl ⟨s, rfl, Or.inr ⟨_, hr, by rw [hr1, h4]⟩⟩
    | pay q =>
      rw [hf] at h4
      obtain ⟨pl, h5, h6, h7⟩ := h4
      exact Or.inr ⟨q, _, pl, rfl, rfl, hr, by rw [hr1, h5], ho, h6, h7⟩

/-- **A call refuses, charges and answers as the reference says**, when its price and its work are right. -/
theorem charged_call {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M) (K : Whole H F) {start : T} {xs ys : sum.Strided T} (hg : K.Given start xs ys)
    (pairs : Usize) (p : U64) {g : Price → Price} {price} {work : sum.Terms T → sum.Plan → M → Result (core.result.Result α meter.Refusal × M)} {Right : α → Prop}
    (hprice : ∀ tm pl q, K.Open tm (K.products start xs ys) pairs.val p.val → K.fee (K.products start xs ys) pairs.val p.val = .pay q → Is pl.price q →
      price pl tm ⦃ c => Is c (g q) ⦄)
    (hwork : ∀ tm pl, K.Open tm (K.products start xs ys) pairs.val p.val → K.Ahead tm (K.products start xs ys) pairs.val p.val pl →
      (∀ s, K.fee (K.products start xs ys) pairs.val p.val ≠ .refuse s) → ∃ r, Right r ∧ ∀ m', work tm pl m' = ok (.Ok r, m')) :
    Charged I m (priced g (listsFee xs ys pairs.val (K.fee (K.products start xs ys) pairs.val p.val))) Right
      (callFirst F I m start K.one xs ys pairs p price work) := by
  rcases before K hg pairs p with ⟨s, hs, h | ⟨tm, h1, h2⟩⟩ | ⟨q, tm, pl, hq, hq', h1, h2, h3, h4, h5⟩
  · rw [hs]
    simp [Charged, priced, callFirst, h, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  · rw [hs]
    simp [Charged, priced, callFirst, h1, h2, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  · rw [hq]
    obtain ⟨c, hc, hi⟩ := of_spec (hprice tm pl q h3 hq' h4)
    obtain ⟨r, hr, hw⟩ := hwork tm pl h3 h5 (by rw [hq']; simp)
    refine ⟨c, r, hi, hr, ?_⟩
    simp only [callFirst, h1, h2, hc, bind_ok, core.result.Result.Insts.CoreOpsTry.branch]
    congr 1; funext ⟨a, m'⟩
    cases a <;> simp [hw, refused]

theorem fees_call (K : Whole H F) {start : T} {xs ys : sum.Strided T} (hg : K.Given start xs ys)
    (pairs : Usize) (p : U64) {g : Price → Price} {price}
    (hprice : ∀ tm pl q, K.Open tm (K.products start xs ys) pairs.val p.val → K.fee (K.products start xs ys) pairs.val p.val = .pay q → Is pl.price q →
      price pl tm ⦃ c => Is c (g q) ⦄) :
    Fees (priced g (listsFee xs ys pairs.val (K.fee (K.products start xs ys) pairs.val p.val))) (callCost F start K.one xs ys pairs p price) := by
  rcases before K hg pairs p with ⟨s, hs, h | ⟨tm, h1, h2⟩⟩ | ⟨q, tm, pl, hq, hq', h1, h2, h3, h4, h5⟩
  · rw [hs]
    simp [Fees, priced, callCost, h, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  · rw [hs]
    simp [Fees, priced, callCost, h1, h2, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  · rw [hq]
    obtain ⟨c, hc, hi⟩ := of_spec (hprice tm pl q h3 hq' h4)
    exact ⟨c, by simp only [callCost, h1, h2, hc, bind_ok, core.result.Result.Insts.CoreOpsTry.branch], hi⟩

theorem priced_id (f : Fee) : priced id f = f := by cases f <;> rfl
end

end Sums
