-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- Reading lists in place (`Strided` in `crates/rezanova-numerics/src/sum.rs`): an array, a start index and a step that may be
negative. `holds` says exactly whether all indexes lie in the array, and then `at` reads the right number. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Digits
open Aeneas Aeneas.Std Result
open numerics

set_option maxRecDepth 8192

namespace Sums

variable {T : Type}

/-- The index of number i. -/
def index (s : sum.Strided T) (i : ℕ) : ℤ := s.start.val + i * s.step.val

/-- The first n numbers lie in the array. -/
def Holds (s : sum.Strided T) (n : ℕ) : Prop := ∀ i < n, 0 ≤ index s i ∧ index s i < s.items.val.length

/-- Number i, for i below the checked count. -/
def pick (s : sum.Strided T) (i : ℕ) : Option T := s.items.val[(index s i).toNat]?

theorem Holds.pick {s : sum.Strided T} {n i : ℕ} (h : Holds s n) (hi : i < n) : ∃ x, pick s i = some x := by
  have h1 := h i hi
  exact ⟨_, List.getElem?_eq_getElem (by omega)⟩

theorem width_spec (s : sum.Strided T) : sum.Strided.width s ⦃ w => w.val = s.step.val.natAbs ⦄ := by
  unfold sum.Strided.width
  have hc := Digits.hcast_val s.step
  have h1 := s.step.hmin; have h2 := s.step.hmax
  simp [IScalarTy.numBits] at h1 h2
  split
  · next h =>
    have h : s.step.val < 0 := (IScalar.lt_equiv _ _).mp h
    rw [ite_eq_left h] at hc
    simp only [lift, bind_ok]
    rw [WP.spec_ok, core.num.U64.wrapping_sub_val_eq, show UScalar.size .U64 = 2^64 by simp [UScalar.size_def], hc, show (0#u64 : U64).val = 0 from rfl]
    omega
  · next h =>
    have h : ¬ s.step.val < 0 := fun h' => h ((IScalar.lt_equiv _ _).mpr h')
    rw [ite_eq_right h] at hc
    rw [WP.spec_ok, hc]

/-- **`holds`** is right in both directions. -/
theorem holds_spec (s : sum.Strided T) (n : Usize) : sum.Strided.holds s n ⦃ b => b = true ↔ Holds s n.val ⦄ := by
  unfold sum.Strided.holds
  have hlen : (Slice.len s.items).val = s.items.val.length := by simp
  generalize Slice.len s.items = len at hlen ⊢
  dsimp only
  split
  · next h => rw [WP.spec_ok, h]; exact ⟨fun _ i hi => absurd hi (by simp), fun _ => rfl⟩
  · next h =>
    have h0 : n.val ≠ 0 := fun h' => h (UScalar.eq_of_val_eq h')
    split
    · next h1 =>
      have h1 : len.val ≤ s.start.val := (UScalar.le_equiv _ _).mp h1
      rw [WP.spec_ok]
      simp only [Bool.false_eq_true, false_iff]
      intro h2
      have := h2 0 (by omega)
      unfold index at this; omega
    · next h1 =>
      have h1 : s.start.val < len.val := by by_contra hc; exact h1 ((UScalar.le_equiv _ _).mpr (not_lt.mp hc))
      split
      · next h2 =>
        rw [WP.spec_ok, h2]
        simp only [true_iff]
        intro i hi
        have : i = 0 := by simpa using hi
        subst this; unfold index; omega
      · next h2 =>
        have h2 : n.val ≠ 1 := fun h' => h2 (UScalar.eq_of_val_eq h')
        have hroom : (if s.step < 0#i64 then ok s.start else do
              let i2 ← len - 1#usize
              i2 - s.start : Result Usize) ⦃ r => r.val = if s.step.val < 0 then s.start.val else len.val - 1 - s.start.val ⦄ := by
          by_cases hs : s.step.val < 0
          · rw [ite_eq_left ((IScalar.lt_equiv _ _).mpr hs), ite_eq_left hs, WP.spec_ok]
          · rw [ite_eq_right (fun h' => hs ((IScalar.lt_equiv _ _).mp h')), ite_eq_right hs]
            step as ⟨a, ha⟩
            step as ⟨b, hb⟩
            omega
        step with hroom as ⟨room, hr⟩
        step with (width_spec s) as ⟨w, hw⟩
        step as ⟨m, hm⟩
        step as ⟨q, hq⟩
        have hc := Digits.cast_len q
        simp only [lift, bind_ok, WP.spec_ok, decide_eq_true_eq]
        rw [show (w ≤ UScalar.cast .U64 q) ↔ w.val ≤ (UScalar.cast .U64 q).val from UScalar.le_equiv _ _, hc, hq, hw, Nat.le_div_iff_mul_le (by omega), hr]
        have hm1 : m.val = n.val - 1 := by omega
        rw [hm1]
        -- The last number decides.
        obtain ⟨k, hk⟩ : ∃ k, n.val = k + 1 := ⟨n.val - 1, by omega⟩
        rw [hk, Nat.add_sub_cancel]
        constructor
        · intro hle i hi
          unfold index
          have hik : i ≤ k := by omega
          have h3 : s.step.val.natAbs * i ≤ s.step.val.natAbs * k := Nat.mul_le_mul_left _ hik
          by_cases hs : s.step.val < 0
          · rw [ite_eq_left hs] at hle
            have e : (i : ℤ) * s.step.val = -((s.step.val.natAbs * i : ℕ) : ℤ) := by push_cast; rw [abs_of_neg hs]; ring
            rw [e]; omega
          · rw [ite_eq_right hs] at hle
            have e : (i : ℤ) * s.step.val = ((s.step.val.natAbs * i : ℕ) : ℤ) := by push_cast; rw [abs_of_nonneg (not_lt.mp hs)]; ring
            rw [e]; omega
        · intro hall
          have h3 := hall k (by omega)
          unfold index at h3
          by_cases hs : s.step.val < 0
          · rw [ite_eq_left hs]
            have e : (k : ℤ) * s.step.val = -((s.step.val.natAbs * k : ℕ) : ℤ) := by push_cast; rw [abs_of_neg hs]; ring
            rw [e] at h3; omega
          · rw [ite_eq_right hs]
            have e : (k : ℤ) * s.step.val = ((s.step.val.natAbs * k : ℕ) : ℤ) := by push_cast; rw [abs_of_nonneg (not_lt.mp hs)]; ring
            rw [e] at h3; omega

/-- **`at`** reads number i. -/
theorem at_spec {s : sum.Strided T} {n : ℕ} (h : Holds s n) (i : Usize) (hi : i.val < n) : sum.Strided.at s i ⦃ x => pick s i.val = some x ⦄ := by
  unfold sum.Strided.at
  have h1 := h i.val hi
  have hl : s.items.val.length ≤ Usize.max := s.items.property
  have hm : Usize.max < 2^64 := by
    rw [← UScalar.max_USize_eq, UScalar.max_def]
    rcases System.Platform.numBits_eq with h | h <;> simp [UScalarTy.numBits, h]
  have h0 := h 0 (by omega)
  have hc := Digits.cast_len i
  simp only [lift, bind_ok]
  step with (width_spec s) as ⟨w, hw⟩
  have hbound : i.val * w.val ≤ Usize.max := by
    rw [hw]
    unfold index at h1 h0
    by_cases hs : s.step.val < 0
    · have e : (i.val : ℤ) * s.step.val = -((i.val * s.step.val.natAbs : ℕ) : ℤ) := by push_cast; rw [abs_of_neg hs]; ring
      rw [e] at h1; omega
    · have e : (i.val : ℤ) * s.step.val = ((i.val * s.step.val.natAbs : ℕ) : ℤ) := by push_cast; rw [abs_of_nonneg (not_lt.mp hs)]
      rw [e] at h1; omega
  step as ⟨f0, hf0⟩
  have hf0 : f0.val = i.val * s.step.val.natAbs := by rw [hf0, hc, hw]
  have hfar : (UScalar.cast .Usize f0).val = f0.val := by
    have hb : 2^UScalarTy.numBits .Usize = Usize.max + 1 := by
      have := UScalar.max_USize_eq; rw [UScalar.max_def] at this
      have h2 : 0 < 2^UScalarTy.numBits .Usize := by positivity
      omega
    rw [UScalar.cast_val_eq, hb]; exact Nat.mod_eq_of_lt (by rw [hf0]; rw [hw] at hbound; omega)
  generalize UScalar.cast .Usize f0 = far at hfar ⊢
  have hidx : (if s.step < 0#i64 then s.start - far else s.start + far : Result Usize) ⦃ k => (k.val : ℤ) = index s i.val ⦄ := by
    unfold index at h1 ⊢
    by_cases hs : s.step.val < 0
    · have e : (i.val : ℤ) * s.step.val = -((i.val * s.step.val.natAbs : ℕ) : ℤ) := by push_cast; rw [abs_of_neg hs]; ring
      rw [e] at h1 ⊢
      rw [ite_eq_left ((IScalar.lt_equiv _ _).mpr hs)]
      step as ⟨k, hk⟩; omega
    · have e : (i.val : ℤ) * s.step.val = ((i.val * s.step.val.natAbs : ℕ) : ℤ) := by push_cast; rw [abs_of_nonneg (not_lt.mp hs)]
      rw [e] at h1 ⊢
      rw [ite_eq_right (fun h' => hs ((IScalar.lt_equiv _ _).mp h'))]
      step as ⟨k, hk⟩; omega
  step with hidx as ⟨k, hk⟩
  have hkl : k.val < s.items.val.length := by omega
  step as ⟨x, hx⟩
  unfold pick
  rw [← hk, Int.toNat_natCast, List.getElem?_eq_getElem hkl, hx]

/-- A copy of a list read in place is the same list. -/
theorem strided_clone (s : sum.Strided T) : sum.Strided.Insts.CoreCloneClone.clone s = ok s := rfl

end Sums
