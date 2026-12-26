-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The plan of a long sum (`plan` in `crates/rezanova-numerics/src/sum.rs`): it refuses, charges and chooses the last places
exactly as `SumReference.lean` says. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.SumSizes
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls

set_option maxRecDepth 8192

namespace Sums

variable {H : Facts ops} {T : Type} {F : sum.Factor T}

/-! ### Small counts -/

theorem length_spec (n : Usize) : sum.length n ⦃ r => r.val = bits (n.val : ℤ) ⦄ := by
  unfold sum.length
  have hc := Digits.cast_len n
  have hz := Digits.leading_zeros_u64 (UScalar.cast .U64 n)
  rw [hc] at hz
  have hb : bits (n.val : ℤ) ≤ 64 := bits_le.mpr (by rw [Int.natAbs_natCast, ← hc]; exact (UScalar.cast .U64 n).hBounds)
  have hf : (core.convert.num.FromU64U32.from (core.num.U64.leading_zeros (UScalar.cast .U64 n))).val = 64 - bits (n.val : ℤ) := by simp [hz]
  simp only [lift, bind_ok]
  step as ⟨r, hr⟩
  omega

theorem bits_count {n : ℕ} (h : n ≤ 2^26) : bits (n : ℤ) ≤ 27 := bits_le.mpr (by rw [Int.natAbs_natCast]; omega)

theorem window_words_spec {p : U64} (hp : p.val ≤ 2^27) {n : Usize} (hn : n.val ≤ 2^26) :
    sum.window_words p n ⦃ r => r.val = windowWords p.val n.val ∧ r.val ≤ 2^23 ⦄ := by
  unfold sum.window_words windowWords
  have hb := bits_count hn
  step with (length_spec n) as ⟨g, hg⟩
  step as ⟨i, hi⟩
  step as ⟨j, hj⟩
  step as ⟨k, hk⟩
  apply WP.spec_mono (words_spec k)
  intro r hr
  have : k.val = p.val + 2 * bits (n.val : ℤ) + 3 := by omega
  rw [hr, this]
  exact ⟨rfl, W_le (by omega) (by norm_num)⟩

theorem count_spec {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) : sum.Terms.count F tm ⦃ n => n.val = (range tm).card ⦄ := by
  unfold sum.Terms.count range
  have h1 := h.first; have h2 := h.last
  step as ⟨n, hn⟩
  rw [Nat.card_Ico]; omega

/-! ### Places -/

/-- **`place`** refuses a top that is too near the limit, and else gives `below` places under it. -/
theorem place_spec {t : I64} {v : WithBot ℤ} (ht : High t v) {below : U64} (hb : below.val < 2^30) :
    sum.place t below ⦃ r => (TopInside v ∧ ∃ l : I64, r = .Ok l ∧ l.val = Exact.place v below.val) ∨ (¬ TopInside v ∧ r = .Err .Range) ⦄ := by
  unfold sum.place
  have hn := none_val
  cases v with
  | bot =>
    rw [ite_eq_left (show t = _ from ht), WP.spec_ok]
    exact Or.inl ⟨fun e h => absurd h WithBot.bot_ne_coe, 0#i64, rfl, by show (0:ℤ) = (below.val : ℤ) - below.val; ring⟩
  | coe x =>
    obtain ⟨g1, g2⟩ := ht
    rw [ite_eq_right (fun h => by rw [h, hn] at g1; omega)]
    have htop : TopInside (x : WithBot ℤ) ↔ Inside x := ⟨fun h => h x rfl, fun h e he => by rw [← WithBot.coe_inj.mp he]; exact h⟩
    step with (in_range_spec t) as ⟨b, hb1⟩
    have hin : Inside t.val ↔ Inside x := by unfold Inside; rw [g1]; omega
    split
    · next h =>
      have h := hin.mp (hb1.mp h)
      have hc := cast_up (k := below) (by omega)
      have h' := h
      unfold Inside at h'
      simp only [lift, bind_ok]
      step as ⟨l, hl⟩
      refine Or.inl ⟨htop.mpr h, l, rfl, ?_⟩
      show l.val = x - below.val; omega
    · next h =>
      rw [WP.spec_ok]
      exact Or.inr ⟨fun h' => h (hb1.mpr (hin.mpr (htop.mp h'))), rfl⟩

/-! ### The plan -/

/-- What the program plans for two or more products. -/
structure Planned (K : Kind H F) (tm : sum.Terms T) (p : ℕ) (q : Price) (pl : sum.Plan) : Prop where
  price : Is pl.price q
  low : pl.low.val = lowOf (range tm) (K.at tm) p
  unit : pl.unit.val = unitOf (range tm) (K.at tm)
  bits : pl.bits.val = max p ((range tm).sup fun i => long (K.at tm i))

/-- **`plan`** for two or more products. -/
theorem plan_spec {K : Kind H F} {tm : sum.Terms T} (h : K.Ready tm) (h2 : 2 ≤ (range tm).card) {p : U64} (hp : Precise p.val) :
    sum.plan F tm p ⦃ r => match longFee (range tm) (K.at tm) K.extra.val p.val with
      | .refuse s => r = .Err (stop s)
      | .pay q => ∃ pl, r = .Ok pl ∧ Planned K tm p.val q pl ⦄ := by
  unfold sum.plan
  have hcard : (range tm).card ≤ 2^26 := by unfold range; rw [Nat.card_Ico]; exact h.most
  have hg := bits_count hcard
  step with (count_spec h) as ⟨n, hn⟩
  rw [ite_eq_right (fun h' => by have : n.val < 2 := (UScalar.lt_equiv _ _).mp h'; omega)]
  step with (window_words_spec hp.2 (n := n) (by omega)) as ⟨w, hw, hw2⟩
  step with (all_sizes_spec h p w hw2) as ⟨s, hs⟩
  obtain ⟨g1, g2, g3, g4, g5⟩ := hs
  rw [max_bits, bind_ok]
  have hlen : s.length > 268435456#u64 ↔ ∃ i ∈ range tm, B < (K.at tm i).length := by
    rw [show (s.length > 268435456#u64) ↔ 268435456 < s.length.val from UScalar.lt_equiv _ _, g4, Finset.lt_sup_iff]; rfl
  rw [hw, hn] at g5
  unfold longFee
  split
  · next h1 => rw [WP.spec_ok, ite_eq_left (Or.inl (hlen.mp h1))]; rfl
  · next h1 =>
    have h1 := mt hlen.mpr h1
    step with (length_spec n) as ⟨g, hg1⟩
    rw [hn] at hg1
    step as ⟨i3, hi3⟩
    step as ⟨i4, hi4⟩
    have hp2 := hp.2
    step with (place_spec g1 (below := i4) (by omega)) as ⟨r1, hr1⟩
    rcases hr1 with ⟨ha, l, rfl, hl⟩ | ⟨ha, rfl⟩
    · simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_ok]
      step with (place_spec g2 (below := 35#u64) (by simp)) as ⟨r2, hr2⟩
      rcases hr2 with ⟨hb, u, rfl, hu⟩ | ⟨hb, rfl⟩
      · simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_ok]
        rw [WP.spec_ok, ite_eq_right (by simp only [not_or, not_not]; exact ⟨h1, ha, hb⟩)]
        refine ⟨_, rfl, g5, ?_, hu, g3⟩
        show l.val = _
        rw [hl]; unfold lowOf; congr 1; omega
      · simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_ok]
        rw [ite_eq_left (Or.inr (Or.inr hb))]
        simp [core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual, stop]
    · simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_ok]
      rw [ite_eq_left (Or.inr (Or.inl ha))]
      simp [core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual, stop]

end Sums
