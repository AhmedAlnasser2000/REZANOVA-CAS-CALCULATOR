-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Balls (`crates/rezanova-numerics/src/ball.rs`): every operation charges the reference's fee first and gives the ball of the
reference (`BallReference.lean`), so everything proved there holds for the program. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.BallReference
import Proofs.Product
import Proofs.RadiusSize
import Proofs.Rounded
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Balls

variable (H : Facts ops)

/-- The ball a program's ball stands for. -/
noncomputable def disc (b : ball.Ball) : Disc := ⟨value H b.mid, Radii.val b.rad⟩

/-- A ball our crate can make. -/
def Fine (b : ball.Ball) : Prop := Good H b.mid ∧ Radii.Stored b.rad

/-- A radius as a pair k·2^f. -/
def pair (r : radius.Radius) : Num := ⟨r.mant.val, r.exp.val⟩

theorem pair_zero {r : radius.Radius} : (pair r).m = 0 ↔ r.mant.val = 0 := by
  show (r.mant.val : ℤ) = 0 ↔ _; omega

theorem mant_zero {r : radius.Radius} : r.mant = 0#u32 ↔ r.mant.val = 0 :=
  ⟨fun h => by rw [h]; rfl, fun h => UScalar.eq_of_val_eq h⟩

/-- A radius with room for the error of one rounding. -/
def Kept (r : radius.Radius) : Prop := Radii.Between (-2^62 + 2^20) (2^62 - 2^20) r

theorem top_exact {x : round.Exact} (hf : H.fine x.mant) (hb : bits (H.val x.mant) ≤ 2^30 - 1) (he : H.val x.mant ≠ 0 → -2^62 < x.exp.val ∧ x.exp.val < 2^62) :
    round.top x ⦃ t => t.val = x.exp.val + bits (H.val x.mant) ⦄ := by
  unfold round.top
  step with (bit_len_spec H hf) as ⟨n, hn, _⟩
  have hc := cast_up (k := n) (by omega)
  simp only [lift, bind_ok]
  have h1 : 0 ≤ (UScalar.hcast .I64 n).val ∧ (UScalar.hcast .I64 n).val ≤ 2^30 := by omega
  have h2 := x.exp.hmin; have h3 := x.exp.hmax
  simp only [IScalarTy.numBits] at h2 h3
  have h4 : x.exp.val + (UScalar.hcast .I64 n).val < 2^63 := by
    by_cases h0 : H.val x.mant = 0
    · rw [h0, bits_zero] at hn; omega
    · have := he h0; omega
  step as ⟨t, ht⟩
  omega

/-- What stands for 0 is 0. -/
theorem zero_iff {p : ℕ} {x q : ℚ} (h : StandsFor p x q) : x = 0 ↔ q = 0 := by
  obtain ⟨h1, h2⟩ := h.sign
  constructor <;> intro h0
  · rw [h0] at h1 h2
    exact le_antisymm (not_lt.mp (mt h1.mpr (lt_irrefl _))) (not_lt.mp (mt h2.mpr (lt_irrefl _)))
  · rw [h0] at h1 h2
    exact le_antisymm (not_lt.mp (mt h1.mp (lt_irrefl _))) (not_lt.mp (mt h2.mp (lt_irrefl _)))

/-- **`around`:** the ball of the reference around q. -/
theorem around_spec {p : U64} (hp : Precise p.val) {m : ℤ} {q : ℚ} {x : round.Exact} (h : ReadyIn H m p.val q x) {inh : radius.Radius}
    (hi : Radii.Fine inh) (hk : Kept inh) (hm : 0 ≤ m := by norm_num) :
    ball.around x inh p ⦃ b => Fine H b ∧ disc H b = around p.val q (Radii.val inh) ⦄ := by
  unfold ball.around
  step with (ready_round H hp h .Near hm) as ⟨mid, ex, hr⟩
  obtain ⟨g1, g2, g3, g4⟩ := hr
  change Good H mid at g1; change IsRnd .near p.val q (value H mid) at g2
  change ex = true → value H mid = q at g3; change ex = false → value H mid ≠ q at g4
  obtain ⟨hf, hb, ⟨_, hroom⟩, hs⟩ := h
  have p1 := hp; unfold Precise at p1
  step with (top_exact H hf hb (fun h0 => by have := hroom h0; unfold Roomy at this; omega)) as ⟨t, ht⟩
  -- Something was lost only if the number is not 0; then its top is the exact one's top.
  have hne : ex = false → H.val x.mant ≠ 0 := by
    intro h' h0
    have q0 : q = 0 := (zero_iff hs).mp (by rw [h0]; simp)
    rcases g2 with ⟨_, h2⟩ | ⟨h2, _⟩
    · exact g4 h' (by rw [h2, q0])
    · exact h2 q0
  obtain ⟨e, he, e1, e2, e3⟩ := of_spec (Radii.error_spec (t := t) hp ex (fun h' => by
    have := hroom (hne h'); unfold Roomy at this; omega))
  rw [he, bind_ok]
  have hlost : Radii.val e = lost p.val q := by
    rw [e2]; unfold lost; rw [← rnd_eq g2]
    cases ex with
    | true => rw [ite_eq_left rfl, ite_eq_left (g3 rfl)]
    | false =>
      have m0 := hne rfl
      rw [ite_eq_right (by simp), ite_eq_right (g4 rfl), ← hs.top, top_int m0, ht]
  obtain ⟨r, hr, r1, r2, r3⟩ := of_spec (Radii.add_up_spec hi e1.1 (fun h0 => by have := hk h0; omega) e1.near
    (fun a0 b0 => by have := hk a0; have := e3 b0; rw [abs_lt]; omega))
  rw [hr, bind_ok, WP.spec_ok]
  refine ⟨⟨g1, r1, fun h0 => ?_⟩, ?_⟩
  · -- The exponent of the new radius.
    show -2^62 < r.exp.val ∧ r.exp.val + 30 < 2^62
    have := r3 (-2^62 + 2^20) (2^62 - 2^20) hk (fun b0 => by have := e3 b0; omega) h0
    omega
  · show (⟨value H mid, Radii.val r⟩ : Disc) = around p.val q (Radii.val inh)
    rw [hlost] at r2
    rw [rnd_eq g2, rnd_eq r2]; rfl

/-! ### Fees with one fixed part more -/

/-- The end of the cost functions of balls: the cost of a rounded operation, and one fixed part. -/
def withFixed (out : Result (core.result.Result rezanova_bigint.cost.Cost meter.Refusal)) :
    Result (core.result.Result rezanova_bigint.cost.Cost meter.Refusal) := do
  let r ← out
  let cf ← core.result.Result.Insts.CoreOpsTry.branch r
  match cf with
  | core.ops.control_flow.ControlFlow.Continue val =>
    let c ← cost.fixed
    let c1 ← cost.plus val c
    ok (core.result.Result.Ok c1)
  | core.ops.control_flow.ControlFlow.Break residual =>
    core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual rezanova_bigint.cost.Cost
      (core.convert.FromSame meter.Refusal) residual

/-- A price far below the top of a machine word. -/
def Small (f : Fee) : Prop := ∀ p, f = .pay p → p.work ≤ 2^40 ∧ p.words ≤ 2^40

theorem with_fixed {f : Fee} {out} (h : Fees f out) (hs : Small f) : Fees f.fixed (withFixed out) := by
  cases f with
  | refuse s =>
    have h : out = ok (.Err (stop s)) := h
    show withFixed out = ok (.Err (stop s))
    simp [withFixed, h, core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  | pay p =>
    obtain ⟨c, hc, hi⟩ := h
    obtain ⟨s1, s2⟩ := hs p rfl
    obtain ⟨f, hf, hfi⟩ := of_spec fixed_spec
    obtain ⟨t, ht, hti⟩ := of_spec (plus_small hi hfi (by show p.work + 16 < 2^63; omega) (by show p.words + 0 < 2^63; omega))
    refine ⟨t, ?_, hti⟩
    simp [withFixed, hc, core.result.Result.Insts.CoreOpsTry.branch, hf, ht]

theorem unfixed {f : Fee} (h : ∀ s, f.fixed ≠ .refuse s) : ∀ s, f ≠ .refuse s := by
  rintro s rfl; exact h s rfl

theorem small_of_ite {c : Prop} [Decidable c] {s : Stop} {p : Price} (h : ¬ c → p.work ≤ 2^40 ∧ p.words ≤ 2^40) :
    Small (if c then .refuse s else .pay p) := by
  intro q hq
  split at hq
  · exact absurd hq (by simp)
  · next hc => cases hq; exact h hc

theorem round_small {x : Num} (hx : bits x.m ≤ 2^28) (p : ℕ) : Small (roundFee x p) := by
  have := W_small hx
  exact small_of_ite (fun _ => ⟨by show 16 + W (bits x.m) ≤ 2^40; omega, by show 0 + W (bits x.m) ≤ 2^40; omega⟩)

theorem sum_small (x y : Num) (p : ℕ) : Small (roundedSumFee x y p) := by
  refine small_of_ite (fun h => ?_)
  have hB : (B : ℤ) = 2^28 := rfl
  simp only [not_or, not_lt] at h
  have := W_small (n := (roundedSpan x y p).toNat) (by omega)
  exact ⟨by show 16 + 2 * W _ + W _ ≤ 2^40; omega, by show 2 * W _ + W _ ≤ 2^40; omega⟩

theorem mul_small (x y : Num) (p : ℕ) : Small (roundedMulFee x y p) := by
  refine small_of_ite (fun h => ?_)
  have hB : B = 2^28 := rfl
  simp only [not_or, not_lt] at h
  have h1 := h.2.1
  have a := W_small (n := bits x.m) (by omega); have b := W_small (n := bits y.m) (by omega)
  have c := W_small (n := bits x.m + bits y.m) (by omega); have d := P_le a b
  exact ⟨by show 16 + P (W (bits x.m)) (W (bits y.m)) + W (bits x.m + bits y.m) ≤ 2^40; omega,
    by show W (bits x.m) + W (bits y.m) + W (bits x.m + bits y.m) ≤ 2^40; omega⟩

theorem quotient_small {l n p : ℕ} (hl : l ≤ 2^28) (hn : n ≤ 2^28) (hp : p ≤ 2^27) :
    ((divisionPrice l n).rounding (p + 3)).work ≤ 2^40 ∧ ((divisionPrice l n).rounding (p + 3)).words ≤ 2^40 := by
  have a := W_small hl; have b := W_small hn; have c := W_small (n := p + 3) (by omega); have d := P_le a b
  exact ⟨by show 16 + W l + W n + 2 * P (W l) (W n) + W (p + 3) ≤ 2^40; omega, by show 2 * (W l + W n) + W (p + 3) ≤ 2^40; omega⟩

theorem ratio_small (n d : ℤ) (p : ℕ) : Small (roundedRatioFee n d p) := by
  intro q hq
  obtain ⟨h1, h2, h3, h4, h5⟩ := ratio_range (n := n) (d := d) (p := p) (by rw [hq]; simp)
  unfold roundedRatioFee at hq
  split at hq
  · exact absurd hq (by simp)
  · split at hq
    · exact absurd hq (by simp)
    · cases hq; exact quotient_small h5 h4 h1.2

/-! ### Conditions on radii -/

theorem radius_zero (r : radius.Radius) : radius.Radius.is_zero r = ok (decide (r.mant.val = 0)) := by
  unfold radius.Radius.is_zero
  simp only [mant_zero]

theorem radius_fits_spec {r : radius.Radius} (hr : Radii.Stored r) {k : I64} (hk : -2^62 < k.val ∧ k.val < 2^62) :
    ball.radius_fits r k ⦃ b => b = true ↔ Fits (pair r) k.val ⦄ := by
  unfold ball.radius_fits radius.Radius.exponent
  rw [radius_zero, bind_ok]
  split
  · next h =>
    have h0 : r.mant.val = 0 := by simpa using h
    rw [WP.spec_ok]; exact ⟨fun _ h' => absurd (pair_zero.mpr h0) h', fun _ => rfl⟩
  · next h =>
    have h0 : r.mant.val ≠ 0 := by simpa using h
    have := hr.2 h0
    simp only [bind_ok]
    step as ⟨i, hi⟩
    apply WP.spec_mono (in_range_spec i)
    intro b hb
    rw [hb, hi]
    exact ⟨fun h _ => h, fun h => h (mt pair_zero.mp h0)⟩

theorem part_fits_spec {x : dyadic.Dyadic} (hx : Good H x) {r : radius.Radius} (hr : Radii.Stored r) :
    ball.part_fits x r ⦃ b => b = true ↔ PartFits (num H x) (pair r) ⦄ := by
  unfold ball.part_fits dyadic.Dyadic.is_zero dyadic.Dyadic.exponent
  have he := hx.exp_lt
  step with (is_zero_spec H hx.fine) as ⟨z, hz⟩
  split
  · next h =>
    have h0 : H.val x.mant = 0 := by rw [hz] at h; simpa using h
    rw [WP.spec_ok]; exact ⟨fun _ h' => absurd h0 h', fun _ => rfl⟩
  · next h =>
    have h0 : H.val x.mant ≠ 0 := by rw [hz] at h; simpa using h
    apply WP.spec_mono (radius_fits_spec hr (k := x.exp) (by omega))
    intro b hb
    rw [hb]; exact ⟨fun h _ => h, fun h => h h0⟩

theorem radii_fit_spec {r s : radius.Radius} (hr : Radii.Stored r) (hs : Radii.Stored s) :
    ball.radii_fit r s ⦃ b => b = true ↔ PartFits (pair r) (pair s) ⦄ := by
  unfold ball.radii_fit radius.Radius.exponent
  rw [radius_zero, bind_ok]
  split
  · next h =>
    have h0 : r.mant.val = 0 := by simpa using h
    rw [WP.spec_ok]; exact ⟨fun _ h' => absurd (pair_zero.mpr h0) h', fun _ => rfl⟩
  · next h =>
    have h0 : r.mant.val ≠ 0 := by simpa using h
    have := hr.2 h0
    rw [bind_ok]
    apply WP.spec_mono (radius_fits_spec hs (k := r.exp) (by omega))
    intro b hb
    rw [hb]; exact ⟨fun h _ => h, fun h => h (mt pair_zero.mp h0)⟩

end Balls
