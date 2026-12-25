-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The exact numbers of gate N1 (`crates/rezanova-numerics/src/dyadic.rs`): every operation does what its reference in
`Exact.lean` says, for every valid input and every meter.

The theorems take the facts about bigint (`Bigint.lean`) as a hypothesis `H`. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Bigint
import Proofs.Exact
import Proofs.Cost
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs

set_option maxRecDepth 8192

namespace Dyadics

/-- The operations of `BigInt` as they are named in the translation of our crate. -/
noncomputable def ops : Ops where
  T := rezanova_bigint.repr.BigInt
  zero := rezanova_bigint.repr.BigInt.ZERO
  one := rezanova_bigint.repr.BigInt.ONE
  from_i64 := rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from
  clone := rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone
  is_zero := rezanova_bigint.repr.BigInt.is_zero
  is_odd := rezanova_bigint.repr.BigInt.is_odd
  signum := rezanova_bigint.repr.BigInt.signum
  top_bits := rezanova_bigint.arith.BigInt.top_bits
  bit_len := rezanova_bigint.repr.BigInt.bit_len
  trailing_zeros := rezanova_bigint.repr.BigInt.trailing_zeros
  eq := rezanova_bigint.repr.BigInt.Insts.CoreCmpPartialEqBigInt.eq
  cmp := rezanova_bigint.repr.BigInt.Insts.CoreCmpOrd.cmp
  shl := rezanova_bigint.ops.BigInt.shl
  shr_floor := rezanova_bigint.ops.BigInt.shr_floor
  neg := Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg
  add := Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add
  sub := Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub
  mul := Shared1BigInt.Insts.CoreOpsArithMulShared0BigIntBigInt.mul
  div_cmp := rezanova_bigint.division.BigInt.checked_div_trunc_cmp
  Fix := rezanova_bigint.fixed.Fixed
  fix_zero := rezanova_bigint.fixed.Fixed.ZERO
  fix_from_abs := rezanova_bigint.fixed.Fixed.from_abs
  fix_set_mul := rezanova_bigint.fixed.Fixed.set_mul
  fix_shr := rezanova_bigint.fixed.Fixed.shr
  fix_add_shl := rezanova_bigint.fixed.Fixed.add_shl
  fix_sub_shl := rezanova_bigint.fixed.Fixed.sub_shl
  fix_to_bigint_signed := rezanova_bigint.fixed.Fixed.to_bigint_signed

variable (H : Facts ops)

/-- The pair m·2^e a `Dyadic` stores. -/
noncomputable def num (d : dyadic.Dyadic) : Num := ⟨H.val d.mant, d.exp.val⟩

/-- A number our crate can make: its `BigInt` is well stored, and it has the one form, in range. -/
def Good (d : dyadic.Dyadic) : Prop := H.fine d.mant ∧ (num H d).Valid

/-- The value of a `Dyadic`. -/
noncomputable def value (d : dyadic.Dyadic) : ℚ := (num H d).value

/-- The value of a number whose mantissa is zero. -/
theorem value_zero {d : dyadic.Dyadic} (h : H.val d.mant = 0) : value H d = 0 := (value_zero_iff _).mpr h

/-- What a meter's refusal becomes. -/
def refusal : rezanova_bigint.cost.Stop → meter.Refusal
  | .Work => .Work
  | .Memory => .Memory

/-- **An operation that charges first.** For the price `p` of the reference:
- no price: the answer is `Range`, and the meter is untouched;
- otherwise the operation **is** this short program: charge that price, once; if the meter refuses, answer its refusal;
  if it accepts, answer `r`, which is right.
So `r` does not depend on the meter, and a meter that panics or never ends makes the operation do the same. -/
def Paid {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M) (p : Option Price) (Right : α → Prop)
    (out : Result (core.result.Result α meter.Refusal × M)) : Prop :=
  match p with
  | none => out = ok (.Err .Range, m)
  | some p => ∃ c r, Is c p ∧ Right r ∧ out = do
      let (answer, m') ← I.charge m c
      match answer with
      | .Ok _ => ok (.Ok r, m')
      | .Err s => ok (.Err (refusal s), m')

/-- A cost function that gives the reference's price, or `Range`. -/
def Priced (p : Option Price) (out : Result (core.result.Result rezanova_bigint.cost.Cost meter.Refusal)) : Prop :=
  match p with
  | none => out = ok (.Err .Range)
  | some p => ∃ c, out = ok (.Ok c) ∧ Is c p

/-! ### Constants and small steps -/

theorem max_bits : dyadic.MAX_BITS = ok 268435456#u64 := by
  unfold dyadic.MAX_BITS
  obtain ⟨v, hv, h⟩ := of_spec (x := (1#u64 <<< 28#i32 : Result U64)) (p := fun v => v.val = 268435456) (by
    step as ⟨v, h⟩; rw [h]; simp [U64.size, U64.numBits])
  rw [hv]; congr 1; exact UScalar.eq_of_val_eq (by rw [h]; rfl)

theorem exp_limit : dyadic.EXP_LIMIT = ok 4611686018427387904#i64 := by
  unfold dyadic.EXP_LIMIT; rfl

/-- Conversions between signed and unsigned words that change nothing. -/
theorem cast_up {k : U64} (h : k.val < 2^62) : (UScalar.hcast .I64 k).val = k.val := by
  rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp; omega

theorem cast_down {k : I64} (h : 0 ≤ k.val) : ((IScalar.hcast .U64 k).val : ℤ) = k.val := by
  have := k.hmax
  simp [IScalarTy.numBits] at this
  rw [IScalar.hcast_val_eq]; simp; omega

section
variable {H}

theorem Good.fine {d : dyadic.Dyadic} (h : Good H d) : H.fine d.mant := h.1

theorem Good.bits_le {d : dyadic.Dyadic} (h : Good H d) : bits (H.val d.mant) ≤ 2^28 := by
  rcases h.2 with h | h
  · simp [show H.val d.mant = 0 from h.1, bits_zero]
  · exact h.2.1

theorem Good.exp_lt {d : dyadic.Dyadic} (h : Good H d) : -2^62 < d.exp.val ∧ d.exp.val < 2^62 := by
  rcases h.2 with h | h
  · have : d.exp.val = 0 := h.2
    omega
  · exact h.2.2

theorem Good.odd {d : dyadic.Dyadic} (h : Good H d) (h0 : H.val d.mant ≠ 0) : H.val d.mant % 2 = 1 := h.2.odd h0

theorem Good.exp_zero {d : dyadic.Dyadic} (h : Good H d) (h0 : H.val d.mant = 0) : d.exp.val = 0 := by
  rcases h.2 with h | h
  · exact h.2
  · have : H.val d.mant % 2 = 1 := h.1
    omega
end

/-- The bit length of a stored number. -/
theorem bit_len_spec {x : rezanova_bigint.repr.BigInt} (h : H.fine x) :
    rezanova_bigint.repr.BigInt.bit_len x ⦃ n => n.val = bits (H.val x) ∧ n.val < 2^50 ⦄ := by
  obtain ⟨n, hn, he⟩ := H.bit_len h
  have := H.size h
  rw [show rezanova_bigint.repr.BigInt.bit_len x = ok n from hn]
  simp only [WP.spec_ok]; omega

theorem is_zero_spec {x : rezanova_bigint.repr.BigInt} (h : H.fine x) :
    rezanova_bigint.repr.BigInt.is_zero x ⦃ b => b = decide (H.val x = 0) ⦄ := by
  rw [show rezanova_bigint.repr.BigInt.is_zero x = _ from H.is_zero h]; simp

theorem is_odd_spec {x : rezanova_bigint.repr.BigInt} (h : H.fine x) :
    rezanova_bigint.repr.BigInt.is_odd x ⦃ b => b = decide (H.val x % 2 = 1) ⦄ := by
  rw [show rezanova_bigint.repr.BigInt.is_odd x = _ from H.is_odd h]; simp

theorem zero_spec : dyadic.Dyadic.ZERO ⦃ d => Good H d ∧ num H d = ⟨0, 0⟩ ⦄ := by
  obtain ⟨(x : rezanova_bigint.repr.BigInt), hx, hf, hv⟩ := H.zero
  unfold dyadic.Dyadic.ZERO
  rw [show rezanova_bigint.repr.BigInt.ZERO = ok x from hx]
  simp [Good, num, hf, hv, Num.Valid]

theorem one_spec : dyadic.Dyadic.ONE ⦃ d => Good H d ∧ num H d = ⟨1, 0⟩ ⦄ := by
  obtain ⟨(x : rezanova_bigint.repr.BigInt), hx, hf, hv⟩ := H.one
  unfold dyadic.Dyadic.ONE
  rw [show rezanova_bigint.repr.BigInt.ONE = ok x from hx]
  simp only [bind_ok, WP.spec_ok, Good, num, hf, hv, true_and, Num.Valid]
  refine ⟨Or.inr ⟨by norm_num, by decide, by norm_num [X], by norm_num [X]⟩, by simp⟩

/-- Trailing zeros of a number that is not zero: fewer than its bits, and dividing them out leaves an odd number. -/
theorem zeros_lt {z : ℤ} {t : ℕ} (h0 : z ≠ 0) (hd : (2:ℤ)^t ∣ z) : t < bits z := by
  have h := bits_dvd_le hd h0
  have : bits ((2:ℤ)^t) = t + 1 := by
    have := bits_shift (z := 1) one_ne_zero t
    rw [one_mul] at this
    rw [this, show bits 1 = 1 from by decide]; omega
  omega

theorem odd_part {z : ℤ} {t : ℕ} (hd : (2:ℤ)^t ∣ z) (hn : ¬ (2:ℤ)^(t+1) ∣ z) :
    (z / 2^t) % 2 = 1 ∧ z = z / 2^t * 2^t := by
  have e : z = z / 2^t * 2^t := (Int.ediv_mul_cancel hd).symm
  refine ⟨?_, e⟩
  by_contra h
  have : (2:ℤ) ∣ z / 2^t := by omega
  obtain ⟨c, hc⟩ := this
  exact hn ⟨c, by rw [e, hc, pow_succ]; ring⟩

/-- Aligning changes nothing: m·2^e = (m·2^k)·2^f for e = f + k. -/
theorem aligned_value (m : ℤ) {e f : ℤ} {k : ℕ} (h : e = f + k) : ((m * 2^k : ℤ) : ℚ) * 2^f = m * 2^e := by
  rw [h, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0), zpow_natCast]; push_cast; ring

/-- The one form of a number, with exponents up to another limit L: inside an operation they may pass ±2^62 for a moment. -/
def Shaped (L : ℤ) (d : dyadic.Dyadic) : Prop :=
  H.fine d.mant ∧ ((H.val d.mant = 0 ∧ d.exp.val = 0) ∨ (H.val d.mant % 2 = 1 ∧ bits (H.val d.mant) ≤ 2^28 ∧ -L < d.exp.val ∧ d.exp.val < L))

theorem good_iff {d : dyadic.Dyadic} : Good H d ↔ Shaped H (2^62) d := Iff.rfl

/-- `shortest`: the one form of m·2^e, when the zeros cannot push the exponent out of range. For m ≠ 0 the form comes from
taking t zeros off m. -/
theorem shortest_in {L : ℤ} (hL : 0 < L ∧ L ≤ 2^63 - 2^32) {x : rezanova_bigint.repr.BigInt} {e : I64} (hf : H.fine x)
    (h : H.val x ≠ 0 → -L < e.val ∧ (∀ t : ℕ, (2:ℤ)^t ∣ H.val x → e.val + t < L) ∧
      (∀ t : ℕ, (2:ℤ)^t ∣ H.val x → ¬ (2:ℤ)^(t+1) ∣ H.val x → bits (H.val x) ≤ 2^28 + t)) :
    dyadic.shortest x e ⦃ d => Shaped H L d ∧ value H d = (⟨H.val x, e.val⟩ : Num).value ∧
      (H.val x = 0 → H.val d.mant = 0) ∧
      (H.val x ≠ 0 → ∃ t : ℕ, d.exp.val = e.val + t ∧ H.val x = H.val d.mant * 2^t) ⦄ := by
  unfold dyadic.shortest
  obtain ⟨(r : Option U64), hr, hs⟩ := H.trailing_zeros hf
  rw [show rezanova_bigint.repr.BigInt.trailing_zeros x = ok r from hr]
  simp only [bind_ok]
  cases r with
  | none =>
    have hz : H.val x = 0 := hs
    obtain ⟨d, hd, hg, hn⟩ := of_spec (zero_spec H)
    have hm : H.val d.mant = 0 := congrArg Num.m hn
    have hs : Shaped H L d := ⟨hg.1, Or.inl ⟨hm, congrArg Num.e hn⟩⟩
    rw [hd]
    simp [hs, value, hn, Num.value, hz, hm]
  | some t =>
    obtain ⟨h0, hd, hn⟩ := hs
    obtain ⟨he, ht, hsize⟩ := h h0
    have hlt := zeros_lt h0 hd
    have hsz := H.size hf
    obtain ⟨hodd, heq⟩ := odd_part hd hn
    have ht' := ht t.val hd
    have hsize := hsize t.val hd hn
    simp only
    by_cases h0t : t = 0#u64
    · subst h0t
      have hz : (0#u64).val = 0 := rfl
      rw [hz, pow_zero, Int.ediv_one] at hodd
      split
      case h_2 hne => exact absurd rfl hne
      rw [WP.spec_ok]
      have hs : bits (H.val x) ≤ 2^28 := by rw [hz] at hsize; exact hsize
      have hlim : e.val < L := by simpa [hz] using ht'
      exact ⟨⟨hf, Or.inr ⟨hodd, hs, he, hlim⟩⟩, rfl, fun h => h, fun _ => ⟨0, by simp, by simp⟩⟩
    · split
      · next hz => exact absurd rfl h0t
      have htl : t.val < 2^62 := by omega
      have hcast := cast_up htl
      step as ⟨i, hi⟩
      have hi' : i = UScalar.hcast .I64 t := hi
      rw [← hi'] at hcast
      step as ⟨i1, hi1⟩
      rw [hcast] at hi1
      obtain ⟨(y : rezanova_bigint.repr.BigInt), hy, hfy, hvy⟩ := H.shr_floor t hf
      rw [show rezanova_bigint.ops.BigInt.shr_floor x t = ok y from hy]
      have hpos : 0 < t.val := by
        rcases Nat.eq_zero_or_pos t.val with h | h
        · exact absurd (UScalar.eq_of_val_eq (by rw [h]; rfl)) h0t
        · exact h
      have hy0 : H.val y ≠ 0 := by rw [hvy]; omega
      have hbits : bits (H.val y) + t.val = bits (H.val x) := by
        have := bits_shift hy0 t.val
        rw [hvy, ← heq] at this; rw [hvy]; omega
      simp only [bind_ok, WP.spec_ok]
      refine ⟨⟨hfy, Or.inr ⟨by show H.val y % 2 = 1; rw [hvy]; exact hodd, ?_, ?_, ?_⟩⟩, ?_, fun h => absurd h h0,
        fun _ => ⟨t.val, hi1, by show H.val x = H.val y * 2^t.val; rw [hvy]; exact heq⟩⟩
      · show bits (H.val y) ≤ 2^28; omega
      · show -L < i1.val; omega
      · show i1.val < L; omega
      · show ((H.val y : ℤ) : ℚ) * 2^i1.val = ((H.val x : ℤ) : ℚ) * 2^e.val
        have c : ((H.val x : ℤ) : ℚ) = ((H.val y : ℤ) : ℚ) * 2^t.val := by
          rw [hvy]; exact_mod_cast heq
        rw [hi1, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0), zpow_natCast, c]; ring

theorem shortest_fits {x : rezanova_bigint.repr.BigInt} {e : I64} (hf : H.fine x)
    (h : H.val x ≠ 0 → -2^62 < e.val ∧ (∀ t : ℕ, (2:ℤ)^t ∣ H.val x → e.val + t < 2^62) ∧
      (∀ t : ℕ, (2:ℤ)^t ∣ H.val x → ¬ (2:ℤ)^(t+1) ∣ H.val x → bits (H.val x) ≤ 2^28 + t)) :
    dyadic.shortest x e ⦃ d => Good H d ∧ value H d = (⟨H.val x, e.val⟩ : Num).value ∧
      (H.val x = 0 → H.val d.mant = 0) ∧
      (H.val x ≠ 0 → ∃ t : ℕ, d.exp.val = e.val + t ∧ H.val x = H.val d.mant * 2^t) ⦄ :=
  shortest_in H (L := 2^62) (by norm_num) hf h

/-- The same for a number that is short enough, or one bit longer and even. -/
theorem shortest_spec {x : rezanova_bigint.repr.BigInt} {e : I64} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^28 + 1)
    (h : H.val x ≠ 0 → -2^62 < e.val ∧ (∀ t : ℕ, (2:ℤ)^t ∣ H.val x → e.val + t < 2^62) ∧
      (bits (H.val x) ≤ 2^28 ∨ H.val x % 2 = 0)) :
    dyadic.shortest x e ⦃ d => Good H d ∧ value H d = (⟨H.val x, e.val⟩ : Num).value ∧
      (H.val x = 0 → H.val d.mant = 0) ∧
      (H.val x ≠ 0 → ∃ t : ℕ, d.exp.val = e.val + t ∧ H.val x = H.val d.mant * 2^t) ⦄ :=
  shortest_fits H hf fun h0 => ⟨(h h0).1, (h h0).2.1, fun t hd hn => by
    rcases (h h0).2.2 with h' | h'
    · omega
    · cases t with
      | zero => rw [zero_add, pow_one] at hn; exact absurd (Int.dvd_of_emod_eq_zero h') hn
      | succ t => omega⟩

/-! ### Charging -/

/-- A meter's refusal keeps its reason: work stays work, and memory stays memory. -/
theorem refusal_from (s : rezanova_bigint.cost.Stop) : meter.Refusal.Insts.CoreConvertFromStop.from s = ok (refusal s) := by
  cases s <;> rfl

/-- What the translation makes of `?` on a refusal of the meter. -/
theorem refused (α : Type) (s : rezanova_bigint.cost.Stop) :
    core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α
      meter.Refusal.Insts.CoreConvertFromStop (core.result.Result.Err s) = ok (.Err (refusal s)) := by
  cases s <;> simp [core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual,
    meter.Refusal.Insts.CoreConvertFromStop.from, refusal]

/-- The shape every charged operation has in the translation: its cost function, the charge, the work. -/
def chargeFirst {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M)
    (price : Result (core.result.Result rezanova_bigint.cost.Cost meter.Refusal))
    (work : M → Result (core.result.Result α meter.Refusal × M)) : Result (core.result.Result α meter.Refusal × M) := do
  let r ← price
  let cf ← core.result.Result.Insts.CoreOpsTry.branch r
  match cf with
  | core.ops.control_flow.ControlFlow.Continue val =>
    let (r1, m1) ← I.charge m val
    let cf1 ← core.result.Result.Insts.CoreOpsTry.branch r1
    match cf1 with
    | core.ops.control_flow.ControlFlow.Continue _ => work m1
    | core.ops.control_flow.ControlFlow.Break residual =>
      let r2 ← core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α
        meter.Refusal.Insts.CoreConvertFromStop residual
      ok (r2, m1)
  | core.ops.control_flow.ControlFlow.Break residual =>
    let r1 ← core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual α
      (core.convert.FromSame meter.Refusal) residual
    ok (r1, m)

/-- **Charged before the work, whatever the work is.** `work` is arbitrary here: it may be wrong, panic or never end.
If the meter refuses, none of that matters. An operation that worked first could not satisfy this. -/
theorem refused_before_work {M α : Type} (I : rezanova_bigint.cost.Meter M) (m m' : M) {price c s}
    (hc : price = ok (.Ok c)) (hm : I.charge m c = ok (.Err s, m')) (work : M → Result (core.result.Result α meter.Refusal × M)) :
    chargeFirst I m price work = ok (.Err (refusal s), m') := by
  simp [chargeFirst, hc, hm, core.result.Result.Insts.CoreOpsTry.branch, refused]

/-- A right price and right work, whatever meter comes back from the charge, make a paid operation. -/
theorem paid {M α : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {p : Option Price} {Right : α → Prop} {price work}
    (hc : Priced p price) (hw : p ≠ none → ∃ r, Right r ∧ ∀ m', work m' = ok (.Ok r, m')) :
    Paid I m p Right (chargeFirst I m price work) := by
  cases p with
  | none =>
    have hc : price = ok (.Err .Range) := hc
    simp [Paid, chargeFirst, hc, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual]
  | some p =>
    obtain ⟨c, hc, hi⟩ := hc
    obtain ⟨r, hr, hw⟩ := hw (by simp)
    refine ⟨c, r, hi, hr, ?_⟩
    simp only [chargeFirst, hc, bind_ok, core.result.Result.Insts.CoreOpsTry.branch]
    congr 1; funext ⟨a, m'⟩
    cases a <;> simp [hw, refused]

/-- `Priced`, as the postcondition the proofs work with. -/
def Answer (p : Option Price) (a : core.result.Result rezanova_bigint.cost.Cost meter.Refusal) : Prop :=
  match p with
  | none => a = .Err .Range
  | some p => ∃ c, a = .Ok c ∧ Is c p

theorem priced_of_spec {p : Option Price} {out} (h : out ⦃ a => Answer p a ⦄) : Priced p out := by
  obtain ⟨a, ha, h⟩ := of_spec h
  cases p with
  | none => rw [ha, show a = _ from h]; rfl
  | some p => obtain ⟨c, hc, hi⟩ := h; exact ⟨c, by rw [ha, hc], hi⟩

theorem B_eq : B = 2^28 := rfl
theorem X_eq : X = 2^62 := rfl

/-- Closes a branch of a cost function: the reference takes the same branch. -/
macro "same_branch" d:ident : tactic =>
  `(tactic| (have hB := B_eq; have hX := X_eq; unfold $d:ident; repeat' split) <;>
    first | rfl | (exfalso; omega) | omega)

/-! ### `new` -/

theorem new_cost_spec {x : rezanova_bigint.repr.BigInt} (hf : H.fine x) (e : I64) :
    Priced (newPrice (H.val x) e.val) (dyadic.Dyadic.new_cost x e) := by
  apply priced_of_spec
  unfold dyadic.Dyadic.new_cost
  have hz : bits (H.val x) = 0 ↔ H.val x = 0 := bits_eq_zero
  step with (bit_len_spec H hf) as ⟨n, hv, hl⟩
  split
  · next h =>
    have h0 : H.val x = 0 := by apply hz.mp; rw [← hv, h]; rfl
    step with (one_pass_spec 0#u64) as ⟨c, hc⟩
    rw [h0, show newPrice 0 e.val = some (onePass 0) from by simp [newPrice]]
    exact ⟨c, rfl, hc⟩
  · next h =>
    have hn : n.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq (by rw [h']; rfl))
    have h0 : H.val x ≠ 0 := fun h' => hn (by rw [hv]; exact hz.mpr h')
    simp only [max_bits, exp_limit, bind_ok]
    split
    · next h1 =>
      have h1 : 2^28 < n.val := by scalar_tac
      rw [show newPrice (H.val x) e.val = none from by same_branch newPrice, WP.spec_ok]
      rfl
    · next h1 =>
      have h1 : n.val ≤ 2^28 := by scalar_tac
      step as ⟨i2, hi2⟩
      have hi2 : i2.val = -2^62 := by scalar_tac
      split
      · next h2 =>
        have h2 : e.val ≤ -2^62 := by scalar_tac
        rw [show newPrice (H.val x) e.val = none from by same_branch newPrice, WP.spec_ok]
        rfl
      · next h2 =>
        have h2 : -2^62 < e.val := by scalar_tac
        step with (is_odd_spec H hf) as ⟨b, hb⟩
        have hroom : (if b = true then ok 0#i64 else do
            let i3 ← lift (UScalar.hcast .I64 n)
            i3 - 1#i64) ⦃ r => r.val = if H.val x % 2 = 1 then 0 else (n.val : ℤ) - 1 ⦄ := by
          have hc := cast_up (k := n) (by omega)
          split
          · next h3 => rw [hb] at h3; simp at h3; simp [h3]
          · next h3 =>
            rw [hb] at h3; simp at h3
            step as ⟨i3, hi3⟩
            rw [← hi3] at hc
            step as ⟨r, hr⟩
            rw [hr, hc, ite_eq_right (by omega)]
        step with hroom as ⟨room, hr⟩
        have hr' : 0 ≤ room.val ∧ room.val ≤ 2^28 := by rw [hr]; split <;> omega
        step as ⟨i3, hi3⟩
        have hi3 : i3.val = 2^62 - room.val := by scalar_tac
        split
        · next h3 =>
          have h3 : 2^62 - room.val ≤ e.val := by scalar_tac
          rw [show newPrice (H.val x) e.val = none from by
            rw [hr] at h3; split at h3 <;> same_branch newPrice, WP.spec_ok]
          rfl
        · next h3 =>
          have h3 : e.val < 2^62 - room.val := by scalar_tac
          step with (one_pass_spec n) as ⟨c, hc⟩
          rw [show newPrice (H.val x) e.val = some (onePass n.val) from by
            rw [hr] at h3; rw [hv]; split at h3 <;> same_branch newPrice]
          exact ⟨c, rfl, hc⟩

/-- A trailing power of two is shorter than the number, so it cannot push the exponent past the limit. -/
private theorem pow_lt {z e : ℤ} {t : ℕ} (h0 : z ≠ 0) (hd : (2:ℤ)^t ∣ z) (h : e + bits z - 1 < 2^62) : e + t < 2^62 := by
  have := zeros_lt h0 hd
  omega

/-- **`new(m, e)`** charges the reference's price and gives m·2^e in its one form. -/
theorem new_spec {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M) {x : rezanova_bigint.repr.BigInt} (hf : H.fine x) (e : I64) :
    Paid I m (newPrice (H.val x) e.val) (fun d => Good H d ∧ value H d = (H.val x : ℚ) * 2^e.val)
      (dyadic.Dyadic.new I x e m) := by
  refine paid I m (new_cost_spec H hf e) (work := fun m' => do
    let d ← dyadic.shortest x e
    ok (.Ok d, m')) fun hp => ?_
  have hX := X_eq; have hB := B_eq
  have ht : H.val x ≠ 0 → bits (H.val x) ≤ 2^28 ∧ -2^62 < e.val ∧
      (H.val x % 2 = 1 → e.val < 2^62) ∧ (H.val x % 2 = 0 → e.val + bits (H.val x) - 1 < 2^62) := by
    intro h0
    unfold newPrice at hp
    repeat' split at hp
    all_goals first | exact absurd rfl hp | (exfalso; omega) | (refine ⟨by omega, by omega, fun _ => by omega, fun _ => by omega⟩)
  have hb : bits (H.val x) ≤ 2^28 := by
    by_cases h0 : H.val x = 0
    · simp [h0, bits_zero]
    · exact (ht h0).1
  obtain ⟨d, hd, hg, hv, _⟩ := of_spec (shortest_spec H hf (by omega) (e := e) (fun h0 => by
    obtain ⟨h1, h2, h3, h4⟩ := ht h0
    refine ⟨h2, fun t hd => ?_, Or.inl h1⟩
    rcases Int.emod_two_eq_zero_or_one (H.val x) with h | h
    · exact pow_lt h0 hd (h4 h)
    · cases t with
      | zero => simpa using h3 h
      | succ t =>
        exfalso
        have : (2:ℤ) ∣ H.val x := dvd_trans ⟨2^t, by rw [pow_succ]; ring⟩ hd
        omega))
  exact ⟨d, ⟨hg, hv⟩, fun m' => by simp [hd]⟩

/-- A word is 0 exactly when the bit length it holds is that of zero. -/
theorem word_zero {n : U64} {z : ℤ} (hv : n.val = bits z) : n = 0#u64 ↔ z = 0 := by
  constructor
  · rintro rfl; exact bits_eq_zero.mp hv.symm
  · rintro rfl; exact UScalar.eq_of_val_eq (by rw [hv]; rfl)

/-! ### The operations of `BigInt`, in the form the proofs use -/

abbrev Big := rezanova_bigint.repr.BigInt

theorem shl_spec {x : Big} {k : U64} (h : H.fine x) (hb : bits (H.val x) + k.val ≤ 2^30) :
    rezanova_bigint.ops.BigInt.shl x k ⦃ y => H.fine y ∧ H.val y = H.val x * 2^k.val ⦄ := by
  obtain ⟨(y : Big), hy, hf⟩ := H.shl h hb
  rw [show rezanova_bigint.ops.BigInt.shl x k = ok y from hy, WP.spec_ok]; exact hf

theorem clone_big {x : Big} (h : H.fine x) : rezanova_bigint.repr.BigInt.Insts.CoreCloneClone.clone x = ok x :=
  H.clone h

theorem neg_spec {x : Big} (h : H.fine x) :
    Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg x ⦃ y => H.fine y ∧ H.val y = - H.val x ⦄ := by
  obtain ⟨(y : Big), hy, hf⟩ := H.neg h
  rw [show Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg x = ok y from hy, WP.spec_ok]; exact hf

theorem mul_big_spec {x y : Big} (hx : H.fine x) (hy : H.fine y) (hb : bits (H.val x) + bits (H.val y) ≤ 2^30) :
    Shared1BigInt.Insts.CoreOpsArithMulShared0BigIntBigInt.mul x y ⦃ z => H.fine z ∧ H.val z = H.val x * H.val y ⦄ := by
  obtain ⟨(z : Big), hz, hf⟩ := H.mul hx hy hb
  rw [show Shared1BigInt.Insts.CoreOpsArithMulShared0BigIntBigInt.mul x y = ok z from hz, WP.spec_ok]; exact hf

/-- The sign of the second operand. -/
def sgn (minus : Bool) : ℤ := if minus then -1 else 1

theorem signed_sum_spec {x y : Big} (hx : H.fine x) (hy : H.fine y) (bx : bits (H.val x) ≤ 2^30)
    (by' : bits (H.val y) ≤ 2^30) (minus : Bool) :
    dyadic.signed_sum x y minus ⦃ z => H.fine z ∧ H.val z = H.val x + sgn minus * H.val y ⦄ := by
  unfold dyadic.signed_sum
  cases minus
  · obtain ⟨(z : Big), hz, hf, hv⟩ := H.add hx hy bx by'
    simp only [Bool.false_eq_true, ↓reduceIte]
    rw [show Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add x y = ok z from hz, WP.spec_ok]
    exact ⟨hf, by rw [hv]; simp [sgn]⟩
  · obtain ⟨(z : Big), hz, hf, hv⟩ := H.sub hx hy bx by'
    simp only [↓reduceIte]
    rw [show Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub x y = ok z from hz, WP.spec_ok]
    exact ⟨hf, by rw [hv]; simp [sgn]; ring⟩

/-- A copy is the same number. -/
theorem clone_spec {d : dyadic.Dyadic} (h : H.fine d.mant) : dyadic.Dyadic.Insts.CoreCloneClone.clone d = ok d := by
  unfold dyadic.Dyadic.Insts.CoreCloneClone.clone
  simp [clone_big H h, core.clone.impls.CloneI64.clone, lift]

end Dyadics
