-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Reading sizes as error bounds, and error bounds as numbers (`crates/rezanova-numerics/src/radius.rs`): `size` rounds any
number to 30 bits, `error` is half a unit of the last kept place, and `compare` and `to_dyadic` agree with the values. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Radius
import Proofs.Reference
import Proofs.RoundedCost
import Proofs.RoundingFacts
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Radii

variable (H : Facts ops)

/-! ### Values -/

/-- The top of a radius is 30 places above its exponent. -/
theorem val_top {r : radius.Radius} (h : Fine r) (h0 : r.mant.val ≠ 0) : top (val r) = r.exp.val + 30 := by
  obtain ⟨h1, h2⟩ := h.resolve_left (fun h => h0 h.1)
  have m0 : (r.mant.val : ℤ) ≠ 0 := by exact_mod_cast h0
  have hb : bits (r.mant.val : ℤ) = 30 := by
    have b1 : bits (r.mant.val : ℤ) ≤ 30 := by rw [bits_le, Int.natAbs_natCast]; exact h2
    have b2 : ¬ bits (r.mant.val : ℤ) ≤ 29 := by rw [bits_le, Int.natAbs_natCast]; omega
    omega
  have := top_int m0 r.exp.val
  rw [hb] at this; push_cast at this; exact this

theorem val_short {r : radius.Radius} (h : Fine r) : Short 30 (val r) := by
  refine ⟨r.mant.val, r.exp.val, rfl, ?_⟩
  rw [abs_of_nonneg (by positivity)]
  have : r.mant.val < 2^30 := by rcases h with h | h <;> omega
  exact_mod_cast this.le

theorem val_pos {r : radius.Radius} (h0 : r.mant.val ≠ 0) : 0 < val r :=
  lt_of_le_of_ne (val_nonneg r) (fun h => h0 (val_zero_iff.mp h.symm))

/-- **`compare`** compares the values. -/
theorem compare_spec {a b : radius.Radius} (ha : Fine a) (hb : Fine b) :
    radius.Radius.compare a b ⦃ o => o = compare (val a) (val b) ⦄ := by
  unfold radius.Radius.compare
  have hu : ∀ x y : U32, core.cmp.impls.OrdU32.cmp x y = compare x.val y.val := fun _ _ => rfl
  have hi : ∀ x y : I64, core.cmp.impls.OrdI64.cmp x y = compare x.val y.val := fun _ _ => rfl
  have zero : ∀ {r : radius.Radius}, r.mant = 0#u32 → r.mant.val = 0 := fun h => by rw [h]; rfl
  simp only [hu, hi]
  split
  · next h =>
    have a0 := zero h
    rw [WP.spec_ok, val_zero_iff.mpr a0, a0]
    by_cases b0 : b.mant.val = 0
    · rw [val_zero_iff.mpr b0, b0, compare_eq_iff_eq.mpr rfl, compare_eq_iff_eq.mpr rfl]
    · rw [compare_lt_iff_lt.mpr (Nat.pos_of_ne_zero b0), compare_lt_iff_lt.mpr (val_pos b0)]
  · next h =>
    have a0 : a.mant.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
    split
    · next h' =>
      have b0 := zero h'
      rw [WP.spec_ok, val_zero_iff.mpr b0, b0, compare_gt_iff_gt.mpr (Nat.pos_of_ne_zero a0), compare_gt_iff_gt.mpr (val_pos a0)]
    · next h' =>
      have b0 : b.mant.val ≠ 0 := fun h'' => h' (UScalar.eq_of_val_eq h'')
      split
      · next he =>
        have hp := Rounding.two_pos b.exp.val
        rw [WP.spec_ok]; unfold val; rw [he]
        rcases lt_trichotomy a.mant.val b.mant.val with h | h | h
        · rw [compare_lt_iff_lt.mpr h, compare_lt_iff_lt.mpr (mul_lt_mul_of_pos_right (by exact_mod_cast h) hp)]
        · rw [compare_eq_iff_eq.mpr h, h, compare_eq_iff_eq.mpr rfl]
        · rw [compare_gt_iff_gt.mpr h, compare_gt_iff_gt.mpr (mul_lt_mul_of_pos_right (by exact_mod_cast h) hp)]
      · next he =>
        have he : a.exp.val ≠ b.exp.val := fun h => he (IScalar.eq_of_val_eq h)
        have ta := val_top ha a0; have tb := val_top hb b0
        have less : ∀ {x y : radius.Radius}, Fine x → Fine y → x.mant.val ≠ 0 → y.mant.val ≠ 0 → x.exp.val < y.exp.val → val x < val y := by
          intro x y hx hy x0 y0 hlt
          by_contra hc
          have h1 := val_pos y0
          have := top_mono h1.ne' (r := val x) (by rw [abs_of_pos h1, abs_of_pos (val_pos x0)]; exact not_lt.mp hc)
          rw [val_top hx x0, val_top hy y0] at this; omega
        rw [WP.spec_ok]
        rcases lt_or_gt_of_ne he with h | h
        · rw [compare_lt_iff_lt.mpr h, compare_lt_iff_lt.mpr (less ha hb a0 b0 h)]
        · rw [compare_gt_iff_gt.mpr h, compare_gt_iff_gt.mpr (less hb ha b0 a0 h)]

/-- **`to_dyadic`** is the same number, and one our crate can make. -/
theorem to_dyadic_spec {r : radius.Radius} (h : Stored r) :
    radius.Radius.to_dyadic r ⦃ d => Good H d ∧ value H d = val r ⦄ := by
  unfold radius.Radius.to_dyadic
  have hm : r.mant.val < 2^30 := by rcases h.1 with h | h <;> omega
  have hc : (UScalar.hcast .I64 r.mant).val = r.mant.val := by
    rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp <;> omega
  simp only [lift, bind_ok]
  obtain ⟨(x : Big), hx, hf, hv⟩ := H.from_i64 (UScalar.hcast .I64 r.mant)
  rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from (UScalar.hcast .I64 r.mant) = ok x from hx, bind_ok]
  rw [hc] at hv
  have hb : bits (H.val x) ≤ 30 := by rw [hv, bits_le, Int.natAbs_natCast]; exact hm
  apply WP.spec_mono (shortest_spec H hf (by omega) (e := r.exp) (fun h0 => ?_))
  · rintro d ⟨h1, h2, _⟩
    exact ⟨h1, by rw [h2]; unfold Num.value val; rw [hv]; push_cast; rfl⟩
  · have m0 : r.mant.val ≠ 0 := by intro h'; rw [hv, h'] at h0; exact h0 rfl
    have := h.2 m0
    exact ⟨this.1, fun t ht => by have := zeros_lt h0 ht; omega, Or.inl (by omega)⟩

/-! ### Sizes -/

/-- The 30 bits a size becomes, and whether nothing was lost. -/
def IsSize (w : Way) (q : ℚ) (r : radius.Radius × Bool) : Prop :=
  Fine r.1 ∧ IsRnd w 30 |q| (val r.1) ∧ (r.2 = true ↔ val r.1 = |q|)

/-- **`size`,** for every exponent a number of our crate can have, and a little beyond. -/
theorem size_spec {x : Big} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30 - 1) {e : I64}
    (he : H.val x ≠ 0 → -2^62 - 2^31 < e.val ∧ e.val + bits (H.val x) + 1 < 2^62 + 2^31) (w : round.Way) :
    radius.size x e w ⦃ r => IsSize (way w) ((H.val x : ℚ) * 2^e.val) r ⦄ := by
  unfold radius.size dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have h30 : (core.convert.num.FromU64U32.from radius.BITS).val = 30 := by rw [core.convert.num.FromU64U32.from_val_eq, bits_val]
  simp only [lift, bind_ok]
  generalize core.convert.num.FromU64U32.from radius.BITS = p at h30 ⊢
  have he' : H.val x ≠ 0 → -(2^62 + 2^31) < e.val ∧ e.val + bits (H.val x) + 1 < 2^62 + 2^31 := fun h0 => by have := he h0; omega
  step with (round_in H (L := 2^62 + 2^31) (by norm_num) hf hb (p := p) (by omega) he' w) as ⟨d, ex, h⟩
  obtain ⟨hd, hr, h1, h2⟩ := h
  change Shaped H (2^62 + 2^31) d at hd
  change IsRnd (way w) p.val _ (value H d) at hr
  change ex = true → value H d = _ at h1
  change ex = false → value H d ≠ _ at h2
  rw [h30] at hr
  set q := (H.val x : ℚ) * 2^e.val
  have hshort := hr.short (by norm_num)
  -- The mantissa has at most 30 bits.
  have hbd : bits (H.val d.mant) ≤ 30 := by
    rcases hd.2 with ⟨h0, _⟩ | ⟨ho, _⟩
    · rw [h0, bits_zero]; norm_num
    · exact Short.bits_le (by norm_num) ho hshort
  have habs : (H.val d.mant).natAbs < 2^30 := bits_le.mp hbd
  obtain ⟨(o : Option I64), ho, hk⟩ := H.to_i64 hd.1
  rw [show rezanova_bigint.repr.BigInt.to_i64 d.mant = ok o from ho, bind_ok]
  cases o with
  | none =>
    have hk : ¬ (-2^63 ≤ H.val d.mant ∧ H.val d.mant < 2^63) := hk
    exact absurd ⟨by omega, by omega⟩ hk
  | some k =>
    have hk : k.val = H.val d.mant := hk
    generalize hword : core.option.Option.unwrap_or (some k) 0#i64 = word
    have hword : word = k := hword.symm
    simp only [hword.symm] at hk
    clear hword
    -- What follows, for the size a of the mantissa.
    have rest : ∀ a : I64, a.val = (H.val d.mant).natAbs → (do
        let r ← radius.from_word (IScalar.hcast .U64 a) d.exp
        ok (r, ex) : Result (radius.Radius × Bool)) ⦃ r => IsSize (way w) q r ⦄ := by
      intro a ha
      have hc := cast_down (k := a) (by omega)
      have hexp : -2^62 - 2^32 < d.exp.val ∧ d.exp.val < 2^62 + 2^32 := by
        rcases hd.2 with ⟨_, h0⟩ | ⟨_, _, h0, h0'⟩ <;> omega
      step with (from_word_spec (IScalar.hcast .U64 a) (e := d.exp) hexp) as ⟨r, hup⟩
      obtain ⟨r1, r2, _⟩ := hup
      have hv : ((IScalar.hcast .U64 a).val : ℚ) * 2^d.exp.val = |value H d| := by
        show _ = |(H.val d.mant : ℚ) * 2^d.exp.val|
        rw [abs_mul, abs_of_pos (Rounding.two_pos _), ← Int.cast_abs, Int.abs_eq_natAbs]
        congr 1
        exact_mod_cast (show ((IScalar.hcast .U64 a).val : ℤ) = (H.val d.mant).natAbs by omega)
      rw [hv] at r2
      -- 30 bits that already fit come out as they are.
      have hval : val r = |value H d| := by
        by_cases h0 : value H d = 0
        · rcases r2 with ⟨_, h⟩ | ⟨h, _⟩
          · rw [h, h0, abs_zero]
          · exact absurd (by rw [h0, abs_zero]) h
        · have hp := abs_pos.mpr h0
          obtain ⟨g1, _, g3⟩ := (up_iff (by norm_num) hp).mp r2
          refine le_antisymm (g3 _ ?_ (le_refl _)) g1
          obtain ⟨n, f, hn, hn'⟩ := hshort
          exact ⟨|n|, f, by rw [hn, abs_mul, abs_of_pos (Rounding.two_pos _)]; push_cast; rfl, by rw [abs_abs]; exact hn'⟩
      refine ⟨r1, by rw [hval]; exact hr.abs, ?_⟩
      rw [hval]
      constructor
      · intro h; rw [h1 h]
      · intro h
        by_contra hc
        have h3 := h2 (by simpa using hc)
        have hs := hr.same_sign
        rcases abs_eq_abs.mp h with h | h
        · exact h3 h
        · rw [h] at hs
          have : q = 0 := by nlinarith [mul_self_nonneg q]
          exact h3 (by rw [h, this, neg_zero])
    split
    · next h =>
      have h : word.val < 0 := (IScalar.lt_equiv _ _).mp h
      step as ⟨a, ha⟩
      exact rest a (by omega)
    · next h =>
      have h : ¬ word.val < 0 := fun h' => h ((IScalar.lt_equiv _ _).mpr h')
      rw [bind_ok]; exact rest word (by omega)

/-- **`above`:** the size of a number, rounded up. -/
theorem above_spec {x : dyadic.Dyadic} (hx : Good H x) : radius.above x ⦃ r => Fine r ∧ IsRnd .up 30 |value H x| (val r) ⦄ := by
  unfold radius.above dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have h1 := hx.bits_le; have h2 := hx.exp_lt
  step with (size_spec H hx.fine (by omega) (e := x.exp) (fun _ => by omega) .Up) as ⟨r, ex, h⟩
  exact ⟨h.1, h.2.1⟩

/-- The exponent of a radius is 30 places below the top of what it was rounded from, or one place higher. -/
theorem between_of_top {w : Way} {q : ℚ} {r : radius.Radius} (hf : Fine r) (hr : IsRnd w 30 q (val r)) {L U : ℤ}
    (ht : q ≠ 0 → L + 30 ≤ top q ∧ top q ≤ U + 29) : Between L U r := by
  intro h0
  have q0 : q ≠ 0 := by
    rintro rfl
    rcases hr with ⟨_, h⟩ | ⟨h, _⟩
    · exact h0 (val_zero_iff.mp h)
    · exact h rfl
  have h1 := ht q0
  have h2 := hr.top_le (by norm_num) q0
  rw [val_top hf h0] at h2; omega

/-- A radius rounded from a number whose top is far from the limits is in range. -/
theorem stored_of_top {w : Way} {q : ℚ} {r : radius.Radius} (hf : Fine r) (hr : IsRnd w 30 q (val r))
    (ht : q ≠ 0 → Inside (top q)) : Stored r := by
  refine ⟨hf, fun h0 => ?_⟩
  have q0 : q ≠ 0 := by
    rintro rfl
    rcases hr with ⟨_, h⟩ | ⟨h, _⟩
    · exact h0 (val_zero_iff.mp h)
    · exact h rfl
  have h1 := ht q0; unfold Inside at h1
  have h2 := hr.top_le (by norm_num) q0
  rw [val_top hf h0] at h2; omega

/-- **`not_below`:** the least radius that is not below the size of a number. -/
theorem not_below_spec {x : dyadic.Dyadic} (hx : Good H x) : radius.Radius.not_below x ⦃ a =>
    if Central (num H x) then ∃ r, a = .Ok r ∧ Stored r ∧ val r = rnd .up 30 |value H x| else a = .Err .Range ⦄ := by
  unfold radius.Radius.not_below dyadic.Dyadic.is_zero
  have key : ∀ (hc : Central (num H x)), (do
      let r ← radius.above x
      ok (core.result.Result.Ok r) : Result (core.result.Result radius.Radius meter.Refusal)) ⦃ a =>
        ∃ r, a = .Ok r ∧ Stored r ∧ val r = rnd .up 30 |value H x| ⦄ := by
    intro hc
    step with (above_spec H hx) as ⟨r, h1, h2⟩
    refine ⟨r, rfl, stored_of_top h1 h2 (fun h0 => ?_), rnd_eq h2⟩
    have hv : value H x ≠ 0 := fun h => h0 (by rw [h, abs_zero])
    have m0 : H.val x.mant ≠ 0 := fun h => hv (value_zero H h)
    have : top |value H x| = x.exp.val + bits (H.val x.mant) := by
      unfold top; rw [abs_abs]; exact top_int m0 x.exp.val
    rw [this]; exact hc m0
  step with (is_zero_spec H hx.fine) as ⟨z, hz⟩
  split
  · next h =>
    have h0 : H.val x.mant = 0 := by rw [hz] at h; simpa using h
    have hc : Central (num H x) := fun h => absurd h0 h
    simp only [ite_eq_left hc]; exact key hc
  · next h =>
    have h0 : H.val x.mant ≠ 0 := by rw [hz] at h; simpa using h
    step with (top_spec H hx) as ⟨t, ht⟩
    step with (in_range_spec t) as ⟨b, hb⟩
    split
    · next h' =>
      have hc : Central (num H x) := fun _ => by have := hb.mp h'; rw [ht] at this; exact this
      simp only [ite_eq_left hc]; exact key hc
    · next h' =>
      have hc : ¬ Central (num H x) := fun hc => h' (hb.mpr (by rw [ht]; exact hc h0))
      simp only [ite_eq_right hc, WP.spec_ok]

/-- **`error`:** 0 if nothing was lost, otherwise half a unit of the last kept place. -/
theorem error_spec {t : I64} {p : U64} (hp : Precise p.val) (ex : Bool) (ht : ex = false → -2^62 + 2^29 < t.val ∧ t.val < 2^62 - 2^29) :
    radius.error t p ex ⦃ r => Stored r ∧ val r = (if ex then 0 else 2^(t.val - p.val - 1)) ∧
      (r.mant.val ≠ 0 → -2^62 + 2^28 < r.exp.val ∧ r.exp.val < 2^62 - 2^28) ⦄ := by
  unfold radius.error
  unfold Precise at hp
  split
  · next h => rw [WP.spec_ok]; exact ⟨⟨zero_fine.1, fun h0 => absurd (by unfold radius.Radius.ZERO; rfl) h0⟩, by rw [zero_fine.2],
      fun h0 => absurd (by unfold radius.Radius.ZERO; rfl) h0⟩
  · next h =>
    have ht := ht (by simpa using h)
    have hB2 : radius.BITS = 30#u32 := by unfold radius.BITS; rfl
    rw [hB2]
    have hc := cast_up (k := p) (by omega)
    simp only [lift, bind_ok]
    have h1 : (UScalar.hcast .I64 p).val ≤ 2^27 ∧ 0 ≤ (UScalar.hcast .I64 p).val := by omega
    step as ⟨i1, hi1⟩
    step as ⟨i2, hi2⟩
    step as ⟨i3, hi3⟩
    have hc3 : (UScalar.hcast .I64 i3).val = 29 := by
      rw [UScalar.hcast_val_eq, show (i3.val : ℤ) = 29 by omega]; rfl
    step as ⟨i5, hi5⟩
    step as ⟨i6, hi6, _⟩
    have hi6 : i6.val = 2^29 := by rw [hi6, hi3, size32]; norm_num [Nat.shiftLeft_eq]
    refine ⟨⟨Or.inr ?_, fun _ => ?_⟩, ?_, fun _ => ?_⟩
    · show 2^29 ≤ i6.val ∧ i6.val < 2^30; rw [hi6]; norm_num
    · show -2^62 < i5.val ∧ i5.val + 30 < 2^62; omega
    · show (i6.val : ℚ) * 2^i5.val = _
      rw [hi6, show t.val - p.val - 1 = 29 + i5.val by omega, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]; norm_num
    · show -2^62 + 2^28 < i5.val ∧ i5.val < 2^62 - 2^28; omega

end Radii
