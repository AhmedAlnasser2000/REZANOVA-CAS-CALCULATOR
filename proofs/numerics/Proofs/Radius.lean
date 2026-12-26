-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Error bounds of 30 bits (`crates/rezanova-numerics/src/radius.rs`): every operation gives the least such number that is not
below the exact result. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Digits
import Proofs.Dyadic
import Proofs.Read
import Proofs.Round
import Proofs.Unrounded
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding Dyadics

set_option maxRecDepth 8192

namespace Radii

/-- The number a radius stands for. -/
def val (r : radius.Radius) : ℚ := (r.mant.val : ℚ) * 2^r.exp.val

/-- The one form of a radius: 0·2^0, or 30 bits. Inside an operation its exponent may pass ±2^62 for a moment. -/
def Fine (r : radius.Radius) : Prop :=
  (r.mant.val = 0 ∧ r.exp.val = 0) ∨ (2^29 ≤ r.mant.val ∧ r.mant.val < 2^30)

/-- A radius in a ball: its exponent and its top are in range, so it is an exact number of our crate too. -/
def Stored (r : radius.Radius) : Prop := Fine r ∧ (r.mant.val ≠ 0 → -2^62 < r.exp.val ∧ r.exp.val + 30 < 2^62)

theorem size64 : U64.size = 2^64 := by simp [U64.size, U64.numBits]

theorem size32 : U32.size = 2^32 := by simp [U32.size, U32.numBits]

theorem bits_val : radius.BITS.val = 30 := by unfold radius.BITS; rfl

theorem zero_fine : Fine radius.Radius.ZERO ∧ val radius.Radius.ZERO = 0 := by
  unfold radius.Radius.ZERO
  exact ⟨Or.inl ⟨rfl, rfl⟩, by simp [val]⟩

theorem val_nonneg (r : radius.Radius) : 0 ≤ val r := by
  have := Rounding.two_pos r.exp.val
  unfold val; positivity

theorem val_zero_iff {r : radius.Radius} : val r = 0 ↔ r.mant.val = 0 := by
  have := Rounding.two_pos r.exp.val
  unfold val
  constructor
  · intro h
    rcases mul_eq_zero.mp h with h | h
    · exact_mod_cast h
    · exact absurd h this.ne'
  · intro h; rw [h]; simp

/-- What `from_word` promises: the least radius not below q, with an exponent near e. -/
def Up (q : ℚ) (e : ℤ) (r : radius.Radius) : Prop :=
  Fine r ∧ IsRnd .up 30 q (val r) ∧ (r.mant.val = 0 ∨ (e - 30 ≤ r.exp.val ∧ r.exp.val ≤ e + 35))

/-- The mantissa a word leaves when its lowest d bits are cut off, one more if something was lost. -/
theorem drop_up {m d : ℕ} (hb : bits (m : ℤ) = 30 + d) (h0 : m ≠ 0) (e : ℤ) :
    2^29 ≤ m / 2^d ∧ m / 2^d < 2^30 ∧
      IsRnd .up 30 ((m : ℚ) * 2^e) (((if 2^d ∣ m then m / 2^d else m / 2^d + 1 : ℕ) : ℚ) * 2^(e + d)) := by
  have hz : (m : ℤ) ≠ 0 := by exact_mod_cast h0
  have l1 := two_pow_le hz; have l2 := lt_two_pow_bits (m : ℤ)
  rw [Int.natAbs_natCast, hb] at l1 l2
  have hd : 0 < 2^d := by positivity
  have top := top_int hz e
  have units := in_units hz e (p := 30) (k := d) hb
  push_cast at top units
  rw [hb] at top
  refine ⟨?_, ?_, Or.inr ⟨mul_ne_zero (by exact_mod_cast h0) (Rounding.two_pos _).ne', ((if 2^d ∣ m then m / 2^d else m / 2^d + 1 : ℕ) : ℤ), ?_, ?_⟩⟩
  · rw [Nat.le_div_iff_mul_le hd, ← pow_add]; exact le_trans (Nat.pow_le_pow_right (by norm_num) (by omega)) l1
  · rw [Nat.div_lt_iff_lt_mul hd, ← pow_add]; exact l2
  · rw [top]; push_cast; congr 2; ring
  · push_cast at units ⊢
    rw [units]
    by_cases h : 2^d ∣ m
    · have : (m : ℚ) / 2^d = ((m / 2^d : ℕ) : ℤ) := by
        obtain ⟨c, rfl⟩ := h
        rw [Nat.mul_div_cancel_left _ hd]; push_cast
        have : (2:ℚ)^d ≠ 0 := by positivity
        field_simp
      rw [this, ite_eq_left h]; exact takes_int .up _
    · have := up_by_floor (m := (m : ℤ)) (k := d) (by intro hc; exact h (by exact_mod_cast hc))
      rw [ite_eq_left (by omega : (0:ℤ) < m)] at this
      rw [ite_eq_right h]; push_cast at this ⊢; exact this

/-- **`from_word`:** a word times a power of two, rounded up to 30 bits. -/
theorem from_word_spec (m : U64) {e : I64} (he : -2^62 - 2^32 < e.val ∧ e.val < 2^62 + 2^32) :
    radius.from_word m e ⦃ r => Up ((m.val : ℚ) * 2^e.val) e.val r ⦄ := by
  unfold radius.from_word
  have hB := bits_val
  split
  · next h =>
    have h0 : m.val = 0 := by rw [h]; rfl
    rw [WP.spec_ok]
    exact ⟨zero_fine.1, Or.inl ⟨by simp [h0], zero_fine.2⟩, Or.inl (by unfold radius.Radius.ZERO; rfl)⟩
  · next h =>
    have h0 : m.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
    have hz : (m.val : ℤ) ≠ 0 := by exact_mod_cast h0
    have hlz := Digits.leading_zeros_u64 m
    have hb : bits (m.val : ℤ) ≤ 64 := by rw [bits_le, Int.natAbs_natCast]; exact m.hBounds
    have hp := bits_pos hz
    have l1 := two_pow_le hz; have l2 := lt_two_pow_bits (m.val : ℤ)
    rw [Int.natAbs_natCast] at l1 l2
    have two : (2:ℚ) ≠ 0 := by norm_num
    have q0 : (m.val : ℚ) * 2^e.val ≠ 0 := mul_ne_zero (by exact_mod_cast h0) (Rounding.two_pos _).ne'
    have htop : Rounding.top ((m.val : ℚ) * 2^e.val) = e.val + bits (m.val : ℤ) := by
      have := top_int hz e.val; push_cast at this; exact this
    simp only [lift, bind_ok]
    step as ⟨b, hbv⟩
    have hbv : b.val = bits (m.val : ℤ) := by omega
    split
    · next hle =>
      have hle : b.val ≤ 30 := by have := (UScalar.le_equiv _ _).mp hle; omega
      step as ⟨s, hs⟩
      have hc : (UScalar.hcast .I64 s).val = s.val := by
        rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp <;> omega
      have hc2 : (UScalar.hcast .I64 s).val ≤ 30 ∧ 0 ≤ (UScalar.hcast .I64 s).val := by omega
      step as ⟨e2, he2⟩
      -- m·2^s has exactly 30 bits.
      have m1 : m.val * 2^s.val < 2^30 := by
        calc m.val * 2^s.val < 2^(bits (m.val:ℤ)) * 2^s.val := Nat.mul_lt_mul_of_pos_right l2 (by positivity)
          _ = 2^30 := by rw [← pow_add]; congr 1; omega
      have m2 : 2^29 ≤ m.val * 2^s.val := by
        calc 2^29 = 2^(bits (m.val:ℤ) - 1) * 2^s.val := by rw [← pow_add]; congr 1; omega
          _ ≤ _ := Nat.mul_le_mul_right _ l1
      step as ⟨w, hw, _⟩
      have hw : w.val = m.val * 2^s.val := by
        rw [hw, Nat.shiftLeft_eq, Nat.mod_eq_of_lt]
        exact lt_trans m1 (by rw [size64]; norm_num)
      have hcw : (UScalar.cast .U32 w).val = w.val := by
        rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by rw [hw]; exact lt_trans m1 (by norm_num))
      have hv : val { exp := e2, mant := UScalar.cast .U32 w } = (m.val : ℚ) * 2^e.val := by
        show ((UScalar.cast .U32 w).val : ℚ) * 2^e2.val = _
        rw [hcw, hw, show e.val = s.val + e2.val by omega, zpow_add₀ two, zpow_natCast]; push_cast; ring
      refine ⟨Or.inr ?_, ?_, Or.inr ?_⟩
      · show 2^29 ≤ (UScalar.cast .U32 w).val ∧ (UScalar.cast .U32 w).val < 2^30
        rw [hcw, hw]; exact ⟨m2, m1⟩
      · rw [hv]
        refine IsRnd.exact .up (n := ((m.val * 2^s.val : ℕ) : ℤ)) ?_
        rw [htop]
        show (m.val : ℚ) * 2^e.val = _
        rw [show e.val + (bits (m.val:ℤ) : ℤ) - (30:ℕ) = e.val - s.val by push_cast; omega, zpow_sub₀ two, zpow_natCast]
        have : (2:ℚ)^s.val ≠ 0 := by positivity
        push_cast; field_simp
      · show e.val - 30 ≤ e2.val ∧ e2.val ≤ e.val + 35
        omega
    · next hle =>
      have hle : 30 < b.val := by
        by_contra hc; exact hle ((UScalar.le_equiv _ _).mpr (by omega))
      step as ⟨d, hd⟩
      have hdb : bits (m.val : ℤ) = 30 + d.val := by omega
      obtain ⟨k1, k2, hr⟩ := drop_up hdb h0 e.val
      step as ⟨k, hk, _⟩
      have hk : k.val = m.val / 2^d.val := by rw [hk, Nat.shiftRight_eq_div_pow]
      step as ⟨b2, hb2, _⟩
      have hle2 : m.val / 2^d.val * 2^d.val ≤ m.val := Nat.div_mul_le_self _ _
      have hb2 : b2.val = m.val / 2^d.val * 2^d.val := by
        rw [hb2, Nat.shiftLeft_eq, hk, Nat.mod_eq_of_lt]
        rw [size64]; exact lt_of_le_of_lt hle2 m.hBounds
      have hc : (UScalar.hcast .I64 d).val = d.val := by
        rw [UScalar.hcast_val_eq]; apply Int.bmod_eq_of_le <;> simp <;> omega
      have hc2 : (UScalar.hcast .I64 d).val ≤ 34 ∧ 0 ≤ (UScalar.hcast .I64 d).val := by omega
      step as ⟨e2, he2⟩
      have he2 : e2.val = e.val + d.val := by omega
      have hdvd : b2 = m ↔ 2^d.val ∣ m.val := by
        constructor
        · intro h; rw [h] at hb2; exact ⟨m.val / 2^d.val, by rw [mul_comm]; exact hb2⟩
        · intro h; exact UScalar.eq_of_val_eq (by rw [hb2]; exact Nat.div_mul_cancel h)
      have narrow : ∀ {w : U64}, w.val < 2^30 → (UScalar.cast .U32 w).val = w.val := by
        intro w hw; rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (lt_trans hw (by norm_num))
      split
      · next hne =>
        have hne : ¬ 2^d.val ∣ m.val := fun h => (by simpa using hne : ¬ b2 = m) (hdvd.mpr h)
        rw [ite_eq_right hne] at hr
        step as ⟨k3, hk3⟩
        have hB2 : radius.BITS = 30#u32 := by unfold radius.BITS; rfl
        rw [hB2]
        step as ⟨g, hg, _⟩
        have hg : g.val = 2^30 := by rw [hg, size64]; norm_num [Nat.shiftLeft_eq]
        split
        · next heq =>
          have heq : k3.val = 2^30 := by rw [heq, hg]
          step as ⟨e3, he3⟩
          step as ⟨i6, hi6⟩
          step as ⟨t, ht, _⟩
          have ht : t.val = 2^29 := by rw [ht, hi6, size32]; norm_num [Nat.shiftLeft_eq]
          have hv : val { exp := e3, mant := t } = ((m.val / 2^d.val + 1 : ℕ) : ℚ) * 2^(e.val + d.val) := by
            show (t.val : ℚ) * 2^e3.val = _
            rw [ht, show m.val / 2^d.val + 1 = 2^30 by omega, he3, he2, zpow_add_one₀ two]; push_cast; ring
          refine ⟨Or.inr ?_, by rw [hv]; exact hr, Or.inr ?_⟩
          · show 2^29 ≤ t.val ∧ t.val < 2^30
            rw [ht]; exact ⟨by norm_num, by norm_num⟩
          · show e.val - 30 ≤ e3.val ∧ e3.val ≤ e.val + 35
            omega
        · next heq =>
          have heq : k3.val ≠ 2^30 := fun h => heq (UScalar.eq_of_val_eq (by rw [h, hg]))
          have hn := narrow (w := k3) (by omega)
          have hv : val { exp := e2, mant := UScalar.cast .U32 k3 } = ((m.val / 2^d.val + 1 : ℕ) : ℚ) * 2^(e.val + d.val) := by
            show ((UScalar.cast .U32 k3).val : ℚ) * 2^e2.val = _
            rw [hn, he2, show k3.val = m.val / 2^d.val + 1 by omega]
          rw [WP.spec_ok]
          refine ⟨Or.inr ?_, by rw [hv]; exact hr, Or.inr ?_⟩
          · show 2^29 ≤ (UScalar.cast .U32 k3).val ∧ (UScalar.cast .U32 k3).val < 2^30
            rw [hn]; exact ⟨by omega, by omega⟩
          · show e.val - 30 ≤ e2.val ∧ e2.val ≤ e.val + 35
            omega
      · next hne =>
        have hne : 2^d.val ∣ m.val := hdvd.mp (UScalar.eq_of_val_eq (by simpa using hne))
        rw [ite_eq_left hne] at hr
        have hn := narrow (w := k) (by omega)
        have hv : val { exp := e2, mant := UScalar.cast .U32 k } = ((m.val / 2^d.val : ℕ) : ℚ) * 2^(e.val + d.val) := by
          show ((UScalar.cast .U32 k).val : ℚ) * 2^e2.val = _
          rw [hn, he2, hk]
        rw [WP.spec_ok]
        refine ⟨Or.inr ?_, by rw [hv]; exact hr, Or.inr ?_⟩
        · show 2^29 ≤ (UScalar.cast .U32 k).val ∧ (UScalar.cast .U32 k).val < 2^30
          rw [hn]; exact ⟨by omega, by omega⟩
        · show e.val - 30 ≤ e2.val ∧ e2.val ≤ e.val + 35
          omega

/-- The exponent of a radius lies between L and U; that of 0 does not matter. -/
def Between (L U : ℤ) (r : radius.Radius) : Prop := r.mant.val ≠ 0 → L ≤ r.exp.val ∧ r.exp.val ≤ U

/-- An exponent at most a little beyond the limits. -/
abbrev Near (r : radius.Radius) : Prop := Between (-2^62 - 2^30) (2^62 + 2^30) r

theorem Stored.near {r : radius.Radius} (h : Stored r) : Near r := fun h0 => by have := h.2 h0; omega

/-- **`mul_up`:** the product, rounded up. -/
theorem mul_up_spec {a b : radius.Radius} (ha : Fine a) (hb : Fine b)
    (hr : -2^62 - 2^32 < a.exp.val + b.exp.val ∧ a.exp.val + b.exp.val < 2^62 + 2^32) :
    radius.Radius.mul_up a b ⦃ r => Up (val a * val b) (a.exp.val + b.exp.val) r ⦄ := by
  unfold radius.Radius.mul_up
  have h1 : a.mant.val < 2^30 := by rcases ha with h | h <;> omega
  have h2 : b.mant.val < 2^30 := by rcases hb with h | h <;> omega
  have hp : a.mant.val * b.mant.val < 2^30 * 2^30 := Nat.mul_lt_mul'' h1 h2
  simp only [lift, bind_ok]
  have c1 := core.convert.num.FromU64U32.from_val_eq a.mant
  have c2 := core.convert.num.FromU64U32.from_val_eq b.mant
  step as ⟨p, hpv⟩
  step as ⟨e, he⟩
  apply WP.spec_mono (from_word_spec p (e := e) (by rw [he]; exact hr))
  intro r h
  have : (p.val : ℚ) * 2^e.val = val a * val b := by
    unfold val; rw [hpv, c1, c2, he, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]; push_cast; ring
  rwa [this, he] at h

/-- A shifted-off part, rounded up: ⌈(m)/2^g⌉ for m > 0. -/
theorem ceil_shift {m g : ℕ} (hm : 0 < m) : (((m - 1) / 2^g + 1 : ℕ) : ℚ) - 1 < m / 2^g ∧ (m : ℚ) / 2^g ≤ ((m - 1) / 2^g + 1 : ℕ) := by
  have hg : (0:ℚ) < 2^g := by positivity
  have h1 := Nat.div_mul_le_self (m - 1) (2^g)
  have h2 := Nat.lt_div_mul_add (a := m - 1) (b := 2^g) (by positivity)
  generalize (m - 1) / 2^g = q at *
  constructor
  · rw [lt_div_iff₀ hg]; push_cast
    have : q * 2^g < m := by omega
    have : (q:ℚ) * 2^g < m := by exact_mod_cast this
    linarith
  · rw [div_le_iff₀ hg]; push_cast
    have : m ≤ q * 2^g + 2^g := by omega
    have : (m:ℚ) ≤ q * 2^g + 2^g := by exact_mod_cast this
    linarith

/-- The two radii of a sum, the one with the higher exponent first. -/
private theorem add_ordered {hm lm : U32} {he le : I64} (h1 : 2^29 ≤ hm.val ∧ hm.val < 2^30) (h2 : 2^29 ≤ lm.val ∧ lm.val < 2^30)
    (hr : -2^62 - 2^31 < he.val ∧ he.val < 2^62 + 2^31) (hl : he.val - le.val < 2^63) (hle : le.val ≤ he.val) :
    (do
      let gap ← he - le
      let i4 ← lift (UScalar.hcast .I64 radius.BITS)
      let part ←
        if gap > i4
        then ok 1#u64
        else
          do
          let i5 ← lift (core.convert.num.FromU64U32.from lm)
          let i6 ← i5 - 1#u64
          let i7 ← lift (IScalar.hcast .U32 gap)
          let i8 ← i6 >>> i7
          i8 + 1#u64
      let i5 ← lift (core.convert.num.FromU64U32.from hm)
      let i6 ← i5 + part
      radius.from_word i6 he) ⦃ r => Up ((hm.val : ℚ) * 2^he.val + lm.val * 2^le.val) he.val r ⦄ := by
  have two : (2:ℚ) ≠ 0 := by norm_num
  have hB2 : radius.BITS = 30#u32 := by unfold radius.BITS; rfl
  have hc : (UScalar.hcast .I64 radius.BITS).val = 30 := by rw [hB2]; rfl
  have c1 := core.convert.num.FromU64U32.from_val_eq hm
  have c2 := core.convert.num.FromU64U32.from_val_eq lm
  step as ⟨gap, hgap⟩
  simp only [lift, bind_ok]
  obtain ⟨g, hg⟩ : ∃ g : ℕ, gap.val = g := ⟨gap.val.toNat, by omega⟩
  -- The low one in units of the high one.
  have low : (lm.val : ℚ) * 2^le.val = lm.val / 2^g * 2^he.val := by
    rw [show he.val = g + le.val by omega, zpow_add₀ two, zpow_natCast]
    have : (2:ℚ)^g ≠ 0 := by positivity
    field_simp
  have hpart : (if gap > UScalar.hcast .I64 radius.BITS then ok 1#u64
      else do
        let i6 ← core.convert.num.FromU64U32.from lm - 1#u64
        let i8 ← i6 >>> IScalar.hcast .U32 gap
        i8 + 1#u64 : Result U64) ⦃ p => (1 ≤ p.val ∧ p.val ≤ 2^30) ∧ (p.val : ℚ) - 1 < lm.val / 2^g ∧ (lm.val : ℚ) / 2^g ≤ p.val ⦄ := by
    split
    · next h =>
      have h : 30 < g := by have := (IScalar.lt_equiv _ _).mp h; omega
      have hp : (0:ℚ) < 2^g := by positivity
      rw [WP.spec_ok]
      have l0 : (0:ℚ) < lm.val := by exact_mod_cast (show 0 < lm.val by omega)
      have l1 : (lm.val : ℚ) ≤ 2^g := by
        have : lm.val ≤ 2^g := le_trans h2.2.le (Nat.pow_le_pow_right (by norm_num) (by omega))
        exact_mod_cast this
      refine ⟨by decide, ?_, ?_⟩
      · rw [show ((1#u64 : U64).val : ℚ) = 1 by norm_num, sub_self]; positivity
      · rw [show ((1#u64 : U64).val : ℚ) = 1 by norm_num, div_le_one hp]; exact l1
    · next h =>
      have h : g ≤ 30 := by
        by_contra hx; exact h ((IScalar.lt_equiv _ _).mpr (by omega))
      have hcg : (IScalar.hcast .U32 gap).val = g := by
        have : ((IScalar.hcast .U32 gap).val : ℤ) = g := by rw [IScalar.hcast_val_eq]; simp; omega
        exact_mod_cast this
      step as ⟨i6, hi6⟩
      have hs : (IScalar.hcast .U32 gap).val < 64 := by omega
      step as ⟨i8, hi8, _⟩
      have hi8 : i8.val = (lm.val - 1) / 2^g := by rw [hi8, Nat.shiftRight_eq_div_pow, hcg, show i6.val = lm.val - 1 by omega]
      have : (lm.val - 1) / 2^g ≤ lm.val - 1 := Nat.div_le_self _ _
      step as ⟨p, hp⟩
      have hp : p.val = (lm.val - 1) / 2^g + 1 := by omega
      have hcs := ceil_shift (m := lm.val) (g := g) (by omega)
      rw [hp]; exact ⟨by omega, by omega, hcs.1, hcs.2⟩
  step with hpart as ⟨p, hp1, hp2, hp3⟩
  step as ⟨w, hw⟩
  apply WP.spec_mono (from_word_spec w (e := he) (by omega))
  rintro r ⟨r1, r2, r3⟩
  refine ⟨r1, up_twice (by norm_num) (M := (w.val : ℤ)) (e := he.val) (by push_cast; omega) ?_ ?_ (by push_cast; exact r2), r3⟩
  · rw [low, ← add_mul]; push_cast
    apply mul_lt_mul_of_pos_right _ (Rounding.two_pos _)
    have : (w.val : ℚ) = hm.val + p.val := by exact_mod_cast (show w.val = hm.val + p.val by omega)
    linarith
  · rw [low, ← add_mul]; push_cast
    apply mul_le_mul_of_nonneg_right _ (Rounding.two_pos _).le
    have : (w.val : ℚ) = hm.val + p.val := by exact_mod_cast (show w.val = hm.val + p.val by omega)
    linarith

/-- A radius is its own rounding. -/
theorem up_self {a : radius.Radius} (ha : Fine a) : IsRnd .up 30 (val a) (val a) := by
  rcases ha with ⟨h0, _⟩ | ⟨h1, h2⟩
  · have : val a = 0 := val_zero_iff.mpr h0
    exact Or.inl ⟨this, this⟩
  · have m0 : (a.mant.val : ℤ) ≠ 0 := by omega
    have hb : bits (a.mant.val : ℤ) = 30 := by
      have b1 : bits (a.mant.val : ℤ) ≤ 30 := by rw [bits_le, Int.natAbs_natCast]; exact h2
      have b2 : ¬ bits (a.mant.val : ℤ) ≤ 29 := by rw [bits_le, Int.natAbs_natCast]; omega
      omega
    refine IsRnd.exact .up (n := (a.mant.val : ℤ)) ?_
    have := top_int m0 a.exp.val
    rw [hb] at this; push_cast at this
    unfold val; rw [this]; push_cast; congr 2; ring

/-- **`add_up`:** the sum, rounded up. -/
theorem add_up_spec {a b : radius.Radius} (ha : Fine a) (hb : Fine b) (ra : Near a) (rb : Near b)
    (hd : a.mant.val ≠ 0 → b.mant.val ≠ 0 → |a.exp.val - b.exp.val| < 2^63) :
    radius.Radius.add_up a b ⦃ r => Fine r ∧ IsRnd .up 30 (val a + val b) (val r) ∧
      ∀ L U, Between L U a → Between L U b → Between (L - 30) (U + 35) r ⦄ := by
  unfold radius.Radius.add_up
  split
  · next h =>
    have h0 : a.mant.val = 0 := by rw [h]; rfl
    rw [WP.spec_ok, val_zero_iff.mpr h0, zero_add]
    exact ⟨hb, up_self hb, fun L U _ h h0 => by have := h h0; omega⟩
  · next h =>
    have a0 : a.mant.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
    split
    · next h' =>
      have h0 : b.mant.val = 0 := by rw [h']; rfl
      rw [WP.spec_ok, val_zero_iff.mpr h0, add_zero]
      exact ⟨ha, up_self ha, fun L U h _ h0 => by have := h h0; omega⟩
    · next h' =>
      have b0 : b.mant.val ≠ 0 := fun h'' => h' (UScalar.eq_of_val_eq h'')
      have r1 := ra a0; have r2 := rb b0; have r3 := abs_lt.mp (hd a0 b0)
      obtain ⟨a1, a2⟩ := ha.resolve_left (fun h => a0 h.1)
      obtain ⟨b1, b2⟩ := hb.resolve_left (fun h => b0 h.1)
      split
      · next hge =>
        have hge : b.exp.val ≤ a.exp.val := (IScalar.le_equiv _ _).mp hge
        rw [bind_ok]
        apply WP.spec_mono (add_ordered (hm := a.mant) (lm := b.mant) (he := a.exp) (le := b.exp) ⟨a1, a2⟩ ⟨b1, b2⟩ (by omega) (by omega) hge)
        rintro r ⟨h1, h2, h3⟩
        exact ⟨h1, h2, fun L U ka kb h0 => by have := ka a0; have := kb b0; have := h3.resolve_left h0; omega⟩
      · next hge =>
        have hge : ¬ b.exp.val ≤ a.exp.val := fun h => hge ((IScalar.le_equiv _ _).mpr h)
        rw [bind_ok]
        apply WP.spec_mono (add_ordered (hm := b.mant) (lm := a.mant) (he := b.exp) (le := a.exp) ⟨b1, b2⟩ ⟨a1, a2⟩ (by omega) (by omega) (by omega))
        rintro r ⟨h1, h2, h3⟩
        exact ⟨h1, by rw [add_comm]; exact h2, fun L U ka kb h0 => by have := ka a0; have := kb b0; have := h3.resolve_left h0; omega⟩

/-- **`div_up`:** the quotient, rounded up. -/
theorem div_up_spec {a b : radius.Radius} (ha : Fine a) (hb : Fine b) (b0 : b.mant.val ≠ 0)
    (hr : a.mant.val ≠ 0 → -2^62 - 2^31 < a.exp.val - b.exp.val ∧ a.exp.val - b.exp.val < 2^62 + 2^31) :
    radius.Radius.div_up a b ⦃ r => Up (val a / val b) (a.exp.val - b.exp.val - 33) r ⦄ := by
  unfold radius.Radius.div_up
  obtain ⟨b1, b2⟩ := hb.resolve_left (fun h => b0 h.1)
  split
  · next h =>
    have h0 : a.mant.val = 0 := by rw [h]; rfl
    rw [WP.spec_ok, val_zero_iff.mpr h0, zero_div]
    exact ⟨zero_fine.1, Or.inl ⟨rfl, zero_fine.2⟩, Or.inl (by unfold radius.Radius.ZERO; rfl)⟩
  · next h =>
    have a0 : a.mant.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
    obtain ⟨a1, a2⟩ := ha.resolve_left (fun h => a0 h.1)
    have hr := hr a0
    split
    · next h' => exact absurd (by rw [h']; rfl) b0
    · next h' =>
      have c1 := core.convert.num.FromU64U32.from_val_eq a.mant
      have c2 := core.convert.num.FromU64U32.from_val_eq b.mant
      simp only [lift, bind_ok]
      generalize core.convert.num.FromU64U32.from a.mant = m at c1 ⊢
      generalize core.convert.num.FromU64U32.from b.mant = d at c2 ⊢
      step as ⟨num, hn, _⟩
      have hn : num.val = a.mant.val * 2^33 := by
        rw [hn, Nat.shiftLeft_eq, c1, size64]; exact Nat.mod_eq_of_lt (by omega)
      step as ⟨q, hq⟩
      have hq : q.val = num.val / d.val := by simpa using hq
      have d0 : 0 < d.val := by omega
      have h1 : q.val * d.val ≤ num.val := by rw [hq]; exact Nat.div_mul_le_self _ _
      have h2 : num.val < q.val * d.val + d.val := by rw [hq]; exact Nat.lt_div_mul_add d0
      have h3 : 2^32 ≤ q.val := by
        rw [hq, Nat.le_div_iff_mul_le d0]
        calc 2^32 * d.val ≤ 2^32 * 2^30 := Nat.mul_le_mul_left _ (by omega)
          _ ≤ _ := by rw [hn]; omega
      have h4 : q.val ≤ num.val := by rw [hq]; exact Nat.div_le_self _ _
      step as ⟨t, ht⟩
      have hup : (if t = num then ok q else q + 1#u64 : Result U64) ⦃ c => num.val ≤ c.val * d.val ∧ c.val * d.val < num.val + d.val ∧ 2^32 ≤ c.val ⦄ := by
        split
        · next e => have e : t.val = num.val := by rw [e]
                    rw [WP.spec_ok]; rw [ht] at e; exact ⟨e.ge, by omega, h3⟩
        · next e =>
          have e : t.val ≠ num.val := fun h => e (UScalar.eq_of_val_eq h)
          step as ⟨c, hc⟩
          rw [hc, add_mul, one_mul]; rw [ht] at e
          exact ⟨by omega, by omega, by omega⟩
      step with hup as ⟨c, c3, c4, c5⟩
      step as ⟨i2, hi2⟩
      step as ⟨i3, hi3⟩
      apply WP.spec_mono (from_word_spec c (e := i3) (by omega))
      rintro r ⟨r1, r2, r3⟩
      have two : (2:ℚ) ≠ 0 := by norm_num
      have dq : (0:ℚ) < d.val := by exact_mod_cast d0
      have he := Rounding.two_pos i3.val
      have hv : val a / val b = (num.val : ℚ) / d.val * 2^i3.val := by
        unfold val
        rw [hn, ← c2, show i3.val = a.exp.val - b.exp.val - 33 by omega, zpow_sub₀ two, zpow_sub₀ two]
        have := Rounding.two_pos b.exp.val; push_cast; field_simp
      refine ⟨r1, up_twice (by norm_num) (M := (c.val : ℤ)) (e := i3.val) (by push_cast; omega) ?_ ?_ (by push_cast; exact r2), by omega⟩
      · rw [hv]; apply mul_lt_mul_of_pos_right _ he
        rw [lt_div_iff₀ dq]; push_cast
        have : (c.val : ℚ) * d.val < num.val + d.val := by exact_mod_cast c4
        linarith
      · rw [hv]; apply mul_le_mul_of_nonneg_right _ he.le
        rw [div_le_iff₀ dq]; push_cast; exact_mod_cast c3

end Radii
