-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s basic squaring with 64-bit digits: `square_basecase_into` (`crates/rezanova-bigint/src/nat/mul.rs`;
step B1 of the roadmap). It adds the products of different digits, doubles them, and adds the squares of the digits. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Digits
import Proofs.Mul64
open Aeneas Aeneas.Std Result
open bigint64 Bigint Digits

set_option maxRecDepth 4096

namespace Square64

-- <digit size>
abbrev Digit := U64
local notation "BITS" => 64
local notation "ZERO" => 0#u64
theorem width : UScalarTy.U64.numBits = BITS := rfl
theorem digit_top : U64.size = 2^BITS := by simp [U64.size, U64.numBits]
theorem digit_size : UScalar.size UScalarTy.U64 = 2^BITS := by simp [UScalar.size_def]
theorem digit_max : UScalar.max UScalarTy.U64 = 2^BITS - 1 := by rw [UScalar.max_def]; rfl
/-- A digit plus a digit, and the carry as a digit. -/
theorem add_spec (a b : Digit) : (core.num.U64.overflowing_add a b).1.val +
    2^BITS * (core.convert.num.FromU64Bool.from (core.num.U64.overflowing_add a b).2).val = a.val + b.val := by
  have h := core.num.U64.overflowing_add_eq a b
  simp only [digit_max, digit_size] at h
  have cv : ∀ x : Bool, (core.convert.num.FromU64Bool.from x).val = if x = true then 1 else 0 := by
    intro x; cases x <;> rfl
  rw [cv]
  generalize core.num.U64.overflowing_add a b = p at h ⊢
  obtain ⟨s, c⟩ := p
  dsimp only at h ⊢
  split at h <;> obtain ⟨h, rfl⟩ := h
  · rw [ite_eq_left rfl]; omega
  · rw [ite_eq_right (by simp)]; omega
-- </digit size>

theorem limb_bits : limb.LIMB_BITS.val = BITS := by unfold limb.LIMB_BITS; rfl

/-- The two ways to write a number by its digits agree. -/
theorem val_num (s : Slice Digit) : Words64.val s = num s.val := by
  have h : ∀ n ≤ s.val.length, Words64.sum (Words64.of s) n = num (s.val.take n) := by
    intro n hn
    induction n with
    | zero => simp
    | succ n ih =>
      rw [Words64.sum_succ, ih (by omega), num_take_succ, dite_eq_left (by omega : n < s.val.length), width,
        Words64.of_eq s n (by exact hn)]
      ring
  rw [Words64.val_eq, h _ (le_refl _)]
  congr 1; exact List.take_of_length_le (le_refl _)

/-! ### The products of different digits -/

theorem off_drop (a : List Digit) {i : ℕ} (h : i < a.length) :
    off (a.drop i) = 2^BITS * (a[i].val * num (a.drop (i+1))) + 2^(2 * BITS) * off (a.drop (i+1)) := by
  rw [← List.getElem_cons_drop h]; rfl

theorem rows_spec (out a : Slice Digit) (n : Usize) (hn : n.val = a.length) (ho : out.length = 2 * a.length)
    (h0 : num out.val = 0) (hm : 2 * a.length + 1 ≤ Usize.max) :
    nat.mul.square_basecase_into_loop0 { start := 0#usize, «end» := n } out a n ⦃ r =>
      r.length = 2 * a.length ∧ num r.val = off a.val ⦄ := by
  sorry

/-! ### Doubling in place -/

theorem double_spec (a : Slice Digit) :
    nat.mul.square_basecase_into_loop1 { slice := a } (fun im => im) ZERO ⦃ r =>
      (r.2.2 r.2.1).slice.length = a.length ∧ r.1.val ≤ 1 ∧
      num (r.2.2 r.2.1).slice.val + 2^(BITS * a.length) * r.1.val = 2 * num a.val ⦄ := by
  sorry

/-! ### The squares of the digits -/

theorem squares_spec (out a : Slice Digit) (n : Usize) (hn : n.val = a.length) (ho : out.length = 2 * a.length)
    (hm : 2 * a.length + 1 ≤ Usize.max) (hlt : num out.val + diag a.val < 2^(BITS * (2 * a.length))) :
    nat.mul.square_basecase_into_loop2 { start := 0#usize, «end» := n } out a ZERO ⦃ r =>
      r.1.length = 2 * a.length ∧ r.2.val = 0 ∧ num r.1.val = num out.val + diag a.val ⦄ := by
  sorry

/-- **Basic squaring.** When `out.len() = 2 * a.len()`, `square_basecase_into out a` returns (no overflow, no panic, its
debug assertions hold) and leaves a · a in `out`, whatever `out` held before. -/
theorem square_basecase_into_spec (out a : Slice Digit) (h : out.length = 2 * a.length) (hm : 2 * a.length + 1 ≤ Usize.max) :
    nat.mul.square_basecase_into out a ⦃ r => r.length = out.length ∧ num r.val = num a.val * num a.val ⦄ := by
  unfold nat.mul.square_basecase_into
  have hal : a.len.val = a.length := by scalar_tac
  have hol : out.len.val = out.length := by scalar_tac
  have hsq := square_split a.val
  have hlt := num_lt a.val
  have hsqlt : num a.val * num a.val < 2^(BITS * (2 * a.length)) := by
    have hp : (2:ℕ)^(BITS * (2 * a.length)) = 2^(BITS * a.length) * 2^(BITS * a.length) := by rw [← pow_add]; congr 1; omega
    rw [hp]; rw [width] at hlt
    exact Nat.mul_lt_mul'' hlt hlt
  step as ⟨m, hm'⟩
  step
  step with (core.slice.Slice.fill.spec _ out ZERO (by simp)) as ⟨out1, h1, h2⟩
  have hz : num out1.val = 0 := by rw [h2]; exact num_replicate_zero rfl _
  step with (rows_spec out1 a a.len hal (by omega) hz hm) as ⟨out2, h3, h4⟩
  simp only [core.slice.Slice.iter_mut, bind_ok]
  step with (double_spec out2) as ⟨top, im, back, h5, h6, h7⟩
  sorry

end Square64
