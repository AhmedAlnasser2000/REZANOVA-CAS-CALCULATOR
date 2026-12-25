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

/-- The way `size` rounds. -/
def side (up : Bool) : Way := if up then .up else .down

/-- The first 30 of the highest 64 bits t, and whether the rest is 0; a is the number, 2^n the power above it. -/
theorem first_thirty {a n t : ℕ} (ht : t = a * 2^64 / 2^n) :
    t / 2^34 = a * 2^30 / 2^n ∧ ((2^n ∣ a * 2^64 ∧ t % 2^34 = 0) ↔ 2^n ∣ a * 2^30) := by
  have e : a * 2^64 = a * 2^30 * 2^34 := by rw [Nat.mul_assoc, ← pow_add]
  refine ⟨by rw [ht, e, Nat.div_div_eq_div_mul, Nat.mul_div_mul_right _ _ (by positivity)], fun ⟨h1, h2⟩ => ?_, fun h => ?_⟩
  · have h3 := Nat.div_mul_cancel h1
    rw [← ht] at h3
    have h4 := Nat.div_mul_cancel (Nat.dvd_of_mod_eq_zero h2)
    refine ⟨t / 2^34, Nat.eq_of_mul_eq_mul_right (show 0 < 2^34 by positivity) ?_⟩
    rw [← e, ← h3, ← h4]; ring_nf; rw [Nat.mul_div_cancel _ (by positivity)]
  · have h1 : 2^n ∣ a * 2^64 := by rw [e]; exact h.mul_right _
    refine ⟨h1, ?_⟩
    rw [ht, e, Nat.mul_comm (a * 2^30), Nat.mul_div_assoc _ h, Nat.mul_mod_right]

/-- **`size`,** for every exponent a number of our crate can have, and a little beyond. -/
theorem size_spec {x : Big} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30 - 1) {e : I64}
    (he : H.val x ≠ 0 → -2^62 - 2^31 < e.val ∧ e.val + bits (H.val x) + 1 < 2^62 + 2^31) (up : Bool) :
    radius.size x e up ⦃ r => IsSize (side up) ((H.val x : ℚ) * 2^e.val) r ⦄ := by
  unfold radius.size
  have h30 := bits_val
  obtain ⟨⟨t, below⟩, hT, ht, hbelow⟩ := H.top_bits hf
  rw [show rezanova_bigint.arith.BigInt.top_bits x = ok (t, below) from hT, bind_ok]
  dsimp only at ht hbelow
  change (if t = 0#u64 then _ else _ : Result _) ⦃ _ ⦄
  have habs : |(H.val x : ℚ) * 2^e.val| = ((H.val x).natAbs : ℚ) * 2^e.val := by
    rw [abs_mul, abs_of_pos (Rounding.two_pos _), ← Int.cast_abs, Int.abs_eq_natAbs, Int.cast_natCast]
  by_cases x0 : H.val x = 0
  · -- The number is 0.
    have h0 : t = 0#u64 := UScalar.eq_of_val_eq (by rw [ht, x0]; rfl)
    rw [ite_eq_left h0, WP.spec_ok, x0]
    unfold IsSize
    simp only [Int.cast_zero, zero_mul, abs_zero]
    exact ⟨zero_fine.1, Or.inl ⟨rfl, zero_fine.2⟩, by simp [zero_fine.2]⟩
  have hx := he x0
  have hn := two_pow_le x0; have hn' := lt_two_pow_bits (H.val x); have hnp := bits_pos x0
  set a := (H.val x).natAbs
  set n := bits (H.val x)
  obtain ⟨hk, hd⟩ := first_thirty ht
  -- The kept part has 30 bits.
  have hk1 : 2^29 ≤ a * 2^30 / 2^n := by
    rw [Nat.le_div_iff_mul_le (by positivity)]
    calc 2^29 * 2^n = 2^(n-1) * 2^30 := by rw [← pow_add, ← pow_add]; congr 1; omega
      _ ≤ a * 2^30 := Nat.mul_le_mul_right _ hn
  have hk2 : a * 2^30 / 2^n < 2^30 := Nat.div_lt_of_lt_mul (Nat.mul_lt_mul_of_pos_right hn' (by positivity))
  have h0 : ¬ t = 0#u64 := fun h => by
    have : t.val = 0 := by rw [h]; rfl
    rw [this, Nat.zero_div] at hk; omega
  rw [ite_eq_right h0]
  step as ⟨i, hi⟩
  have hi : i.val = 34 := by omega
  step as ⟨kept, hkept, _⟩
  have hkept : kept.val = a * 2^30 / 2^n := by rw [hkept, hi, Nat.shiftRight_eq_div_pow, hk]
  obtain ⟨(l : U64), hl, hln⟩ := H.bit_len hf
  rw [show rezanova_bigint.repr.BigInt.bit_len x = ok l from hl, bind_ok]
  have hln : l.val = n := hln
  have hcast := cast_up (k := l) (by omega)
  have hc30 : (UScalar.hcast .I64 radius.BITS).val = 30 := by unfold radius.BITS; rfl
  simp only [lift, bind_ok]
  step as ⟨i3, hi3⟩
  step as ⟨e', he'⟩
  have he' : e'.val = e.val + n - 30 := by omega
  -- The number in units of its last kept place.
  have q0 : |(H.val x : ℚ) * 2^e.val| ≠ 0 := abs_ne_zero.mpr (mul_ne_zero (by exact_mod_cast x0) (Rounding.two_pos _).ne')
  have htop : top |(H.val x : ℚ) * 2^e.val| - (30:ℕ) = e'.val := by
    have : top |(H.val x : ℚ) * 2^e.val| = e.val + n := by unfold top; rw [abs_abs]; exact top_int x0 e.val
    rw [this, he']; push_cast; ring
  have hunit : |(H.val x : ℚ) * 2^e.val| = (((a * 2^30 : ℕ) : ℤ) : ℚ) / 2^n * 2^e'.val := by
    rw [habs, he', zpow_sub₀ (by norm_num), zpow_add₀ (by norm_num), zpow_natCast]; push_cast; field_simp
  have hquot : |(H.val x : ℚ) * 2^e.val| / 2^e'.val = (((a * 2^30 : ℕ) : ℤ) : ℚ) / 2^n := by
    rw [hunit, mul_div_assoc, div_self (Rounding.two_pos _).ne', mul_one]
  -- A word of at most 30 bits, or 2^30, comes out as it is.
  have hword : ∀ w : U64, w.val ≤ 2^30 → radius.from_word w e' ⦃ r => Fine r ∧ val r = (w.val : ℚ) * 2^e'.val ⦄ := by
    intro w hw
    apply WP.spec_mono (from_word_spec w (e := e') (by omega))
    rintro r ⟨r1, r2, _⟩
    refine ⟨r1, ?_⟩
    by_cases w0 : w.val = 0
    · rw [w0] at r2 ⊢
      rcases r2 with ⟨_, h⟩ | ⟨h, _⟩
      · rw [h]; simp
      · exact absurd (by simp) h
    · have hp : (0:ℚ) < (w.val : ℚ) * 2^e'.val := mul_pos (by exact_mod_cast Nat.pos_of_ne_zero w0) (Rounding.two_pos _)
      obtain ⟨g1, _, g3⟩ := (up_iff (by norm_num) hp).mp r2
      refine le_antisymm (g3 _ ⟨w.val, e'.val, by push_cast; rfl, ?_⟩ (le_refl _)) g1
      rw [abs_of_nonneg (by positivity)]; exact_mod_cast hw
  have hdz : 2^n ∣ a * 2^30 ↔ (2:ℤ)^n ∣ ((a * 2^30 : ℕ) : ℤ) := by rw [← Int.natCast_dvd_natCast]; push_cast; rfl
  have hfloor : (((a * 2^30 / 2^n : ℕ) : ℤ)) = ((a * 2^30 : ℕ) : ℤ) / 2^n := by push_cast; rfl
  have hapos : (0:ℤ) < ((a * 2^30 : ℕ) : ℤ) := by
    have : 0 < a := by omega
    positivity
  -- Something is lost.
  have hlost : ¬ 2^n ∣ a * 2^30 → (do
        let word ← if up = true then kept + 1#u64 else ok kept
        let r ← radius.from_word word e'
        ok (r, false) : Result (radius.Radius × Bool)) ⦃ r => IsSize (side up) ((H.val x : ℚ) * 2^e.val) r ⦄ := by
    intro h
    have hz : ¬ (2:ℤ)^n ∣ ((a * 2^30 : ℕ) : ℤ) := mt hdz.mpr h
    -- The number is no multiple of the unit.
    have hne : ∀ c : ℤ, (c : ℚ) * 2^e'.val ≠ |(H.val x : ℚ) * 2^e.val| := by
      intro c hc
      rw [hunit] at hc
      have h1 := mul_right_cancel₀ (Rounding.two_pos e'.val).ne' hc
      rw [eq_div_iff (by positivity)] at h1
      exact hz ⟨c, by rw [mul_comm ((2:ℤ)^n)]; exact_mod_cast h1.symm⟩
    cases up with
    | true =>
      simp only [↓reduceIte]
      step as ⟨w, hw⟩
      step with (hword w (by omega)) as ⟨r, r1, r2⟩
      refine ⟨r1, Or.inr ⟨q0, w.val, by rw [htop, r2]; push_cast; rfl, ?_⟩, by simp only [Bool.false_eq_true, false_iff]; rw [r2]; exact_mod_cast hne w.val⟩
      rw [htop, hquot]
      have := up_by_floor hz
      rw [ite_eq_left hapos, ← hfloor] at this
      rw [show ((w.val : ℕ) : ℤ) = ((a * 2^30 / 2^n : ℕ) : ℤ) + 1 by omega]; exact this
    | false =>
      simp only [Bool.false_eq_true, ↓reduceIte, bind_ok]
      step with (hword kept (by omega)) as ⟨r, r1, r2⟩
      refine ⟨r1, Or.inr ⟨q0, kept.val, by rw [htop, r2]; push_cast; rfl, ?_⟩, by simp only [Bool.false_eq_true, false_iff]; rw [r2]; exact_mod_cast hne kept.val⟩
      rw [htop, hquot]
      have := down_by_floor hz
      rw [ite_eq_left hapos, ← hfloor] at this
      rw [hkept]; exact this
  split
  · next h => exact hlost (fun h' => (hbelow.mp h) (hd.mpr h').1)
  · next h =>
    have h1 : 2^n ∣ a * 2^64 := by by_contra hc; exact h (hbelow.mpr hc)
    step as ⟨i5, hi5, _⟩
    have h2 : i5.val = 2^30 * (t.val % 2^34) := by
      rw [hi5, h30, Nat.shiftLeft_eq, size64, Nat.mul_comm, show (2:ℕ)^64 = 2^30 * 2^34 by rw [← pow_add], Nat.mul_mod_mul_left]
    split
    · next h' =>
      refine hlost (fun h3 => (bne_iff_ne.mp h') (UScalar.eq_of_val_eq ?_))
      rw [h2, (hd.mpr h3).2]; rfl
    · next h' =>
      have h3 : i5.val = 0 := by
        have : i5 = 0#u64 := by by_contra hc; exact h' (bne_iff_ne.mpr hc)
        rw [this]; rfl
      have h4 : 2^n ∣ a * 2^30 := hd.mp ⟨h1, by rw [h2] at h3; simpa using h3⟩
      step with (hword kept (by omega)) as ⟨r, r1, r2⟩
      have hv : val r = |(H.val x : ℚ) * 2^e.val| := by
        obtain ⟨c, hc⟩ := h4
        rw [r2, hkept, hunit, hc, Nat.mul_div_cancel_left _ (by positivity)]; push_cast; field_simp
      refine ⟨r1, ?_, by simp [hv]⟩
      rw [hv]
      refine IsRnd.exact _ (n := kept.val) ?_
      rw [htop, ← hv, r2]; push_cast; rfl

/-- **`above`:** the size of a number, rounded up. -/
theorem above_spec {x : dyadic.Dyadic} (hx : Good H x) : radius.above x ⦃ r => Fine r ∧ IsRnd .up 30 |value H x| (val r) ⦄ := by
  unfold radius.above dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have h1 := hx.bits_le; have h2 := hx.exp_lt
  step with (size_spec H hx.fine (by omega) (e := x.exp) (fun _ => by omega) true) as ⟨r, ex, h⟩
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
