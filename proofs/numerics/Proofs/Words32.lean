-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

-- The 32-bit twin of `Words64.lean`: the same text with 64 for 128 and 32 for 64. Change both together.
/- The number a slice of 32-bit words stands for, little-endian, and facts about its words. -/
import Aeneas
import Mathlib.Algebra.BigOperators.Group.Finset.Basic
import Mathlib.Tactic
open Aeneas Aeneas.Std

namespace Words32

/-- `val w = Σ w[i]·2^(32·i)`. -/
def val (w : Slice U32) : ℕ := ∑ i ∈ Finset.range w.length, (w.val[i]!).val * 2^(32*i)

/-- The first `n` words of a sequence, as a number. -/
def sum (f : ℕ → ℕ) (n : ℕ) : ℕ := ∑ i ∈ Finset.range n, f i * 2^(32*i)

@[simp] lemma sum_zero (f : ℕ → ℕ) : sum f 0 = 0 := by simp [sum]

lemma sum_succ (f : ℕ → ℕ) (n : ℕ) : sum f (n+1) = sum f n + f n * 2^(32*n) := Finset.sum_range_succ _ _

lemma pow_succ_word (n : ℕ) : 2^(32*(n+1)) = 2^32 * 2^(32*n) := by rw [← pow_add]; congr 1; ring

lemma sum_congr {f g : ℕ → ℕ} {n : ℕ} (h : ∀ i < n, f i = g i) : sum f n = sum g n :=
  Finset.sum_congr rfl fun i hi => by rw [h i (Finset.mem_range.mp hi)]

lemma sum_lt {f : ℕ → ℕ} (hf : ∀ i, f i < 2^32) (n : ℕ) : sum f n < 2^(32*n) := by
  induction n with
  | zero => simp
  | succ n ih =>
    rw [sum_succ, pow_succ_word]
    have := Nat.mul_le_mul_right (2^(32*n)) (Nat.succ_le_of_lt (hf n))
    rw [Nat.succ_mul] at this
    omega

/-- The words below `j` are the remainder by `2^(32·j)`. -/
lemma sum_mod {f : ℕ → ℕ} (hf : ∀ i, f i < 2^32) {j n : ℕ} (h : j ≤ n) : sum f n % 2^(32*j) = sum f j := by
  induction n, h using Nat.le_induction with
  | base => exact Nat.mod_eq_of_lt (sum_lt hf j)
  | succ n hn ih =>
    obtain ⟨d, rfl⟩ := Nat.exists_eq_add_of_le hn
    have : 2^(32*(j+d)) = 2^(32*d) * 2^(32*j) := by rw [← pow_add]; congr 1; ring
    rw [sum_succ, this, ← mul_assoc, Nat.add_mul_mod_self_right, ih]

/-- Word `j` of a number given by its words. -/
lemma sum_word {f : ℕ → ℕ} (hf : ∀ i, f i < 2^32) {j n : ℕ} (h : j < n) :
    sum f n / 2^(32*j) % 2^32 = f j := by
  have h1 := sum_mod hf (Nat.succ_le_of_lt h)
  rw [sum_succ] at h1
  rw [← Nat.mod_mul_right_div_self, mul_comm (2^(32*j)), ← pow_succ_word, h1, mul_comm (f j),
    Nat.add_mul_div_left _ _ (by positivity), Nat.div_eq_of_lt (sum_lt hf j), zero_add]

/-- Splitting a number at word `j`. -/
lemma sum_add (f : ℕ → ℕ) (j n : ℕ) : sum f (j+n) = sum f j + sum (fun i => f (j+i)) n * 2^(32*j) := by
  induction n with
  | zero => simp
  | succ n ih =>
    rw [← Nat.add_assoc, sum_succ, ih, sum_succ, Nat.mul_add, pow_add]; ring

/-- A number is rebuilt from its words. -/
lemma sum_words (F n : ℕ) : sum (fun i => F / 2^(32*i) % 2^32) n = F % 2^(32*n) := by
  induction n with
  | zero => simp [Nat.mod_one]
  | succ n ih => rw [sum_succ, ih, pow_succ_word, mul_comm (2^32), Nat.mod_mul]; ring

/-- The words of a slice. -/
def of (w : Slice U32) (i : ℕ) : ℕ := (w.val[i]!).val

lemma of_lt (w : Slice U32) (i : ℕ) : of w i < 2^32 := by unfold of; scalar_tac

lemma of_eq (w : Slice U32) (i : ℕ) (h : i < w.length) : of w i = (w.val[i]'h).val := by
  have h' : i < w.val.length := h
  simp [of, h']

/-- Writing word `i`. -/
lemma of_set (o : Slice U32) (i : Usize) (x : U32) (hi : i.val < o.length) (j : ℕ) :
    of (o.set i x) j = if j = i.val then x.val else of o j := by
  unfold of
  split_ifs with h
  · subst h; simp [hi]
  · simp [Ne.symm h]

lemma val_eq (w : Slice U32) : val w = sum (of w) w.length := rfl

lemma val_lt (w : Slice U32) : val w < 2^(32*w.length) := sum_lt (of_lt w) _

/-- Reading word `i`, or 0 past the end. -/
lemma val_word (w : Slice U32) (i : ℕ) :
    val w / 2^(32*i) % 2^32 = if i < w.length then of w i else 0 := by
  split_ifs with h
  · exact sum_word (of_lt w) h
  · rw [Nat.div_eq_of_lt, Nat.zero_mod]
    exact lt_of_lt_of_le (val_lt w) (Nat.pow_le_pow_right (by norm_num) (by omega))

end Words32
