-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The number a slice of 64-bit words stands for, little-endian, and facts about its words. -/
import Aeneas
import Mathlib.Algebra.BigOperators.Group.Finset.Basic
import Mathlib.Tactic
open Aeneas Aeneas.Std

namespace WordsW
variable {ty : UScalarTy} {w : ℕ}

/-- `val w = Σ w[i]·2^(64·i)`. -/
def val (s : Slice (UScalar ty)) : ℕ := ∑ i ∈ Finset.range s.length, (s.val[i]!).val * 2^(ty.numBits*i)

/-- The first `n` words of a sequence, as a number. -/
def sum (w : ℕ) (f : ℕ → ℕ) (n : ℕ) : ℕ := ∑ i ∈ Finset.range n, f i * 2^(w*i)

@[simp] lemma sum_zero (f : ℕ → ℕ) : sum w f 0 = 0 := by simp [sum]

lemma sum_succ (f : ℕ → ℕ) (n : ℕ) : sum w f (n+1) = sum w f n + f n * 2^(w*n) := Finset.sum_range_succ _ _

lemma pow_succ_word (w n : ℕ) : 2^(w*(n+1)) = 2^w * 2^(w*n) := by rw [← pow_add]; congr 1; ring

lemma sum_congr {f g : ℕ → ℕ} {n : ℕ} (h : ∀ i < n, f i = g i) : sum w f n = sum w g n :=
  Finset.sum_congr rfl fun i hi => by rw [h i (Finset.mem_range.mp hi)]

lemma sum_lt {f : ℕ → ℕ} (hf : ∀ i, f i < 2^w) (n : ℕ) : sum w f n < 2^(w*n) := by
  induction n with
  | zero => simp
  | succ n ih =>
    rw [sum_succ, pow_succ_word]
    have := Nat.mul_le_mul_right (2^(w*n)) (Nat.succ_le_of_lt (hf n))
    rw [Nat.succ_mul] at this
    omega

/-- The words below `j` are the remainder by `2^(64·j)`. -/
lemma sum_mod {f : ℕ → ℕ} (hf : ∀ i, f i < 2^w) {j n : ℕ} (h : j ≤ n) : sum w f n % 2^(w*j) = sum w f j := by
  induction n, h using Nat.le_induction with
  | base => exact Nat.mod_eq_of_lt (sum_lt hf j)
  | succ n hn ih =>
    obtain ⟨d, rfl⟩ := Nat.exists_eq_add_of_le hn
    have : 2^(w*(j+d)) = 2^(w*d) * 2^(w*j) := by rw [← pow_add]; congr 1; ring
    rw [sum_succ, this, ← mul_assoc, Nat.add_mul_mod_self_right, ih]

/-- Word `j` of a number given by its words. -/
lemma sum_word {f : ℕ → ℕ} (hf : ∀ i, f i < 2^w) {j n : ℕ} (h : j < n) :
    sum w f n / 2^(w*j) % 2^w = f j := by
  have h1 := sum_mod hf (Nat.succ_le_of_lt h)
  rw [sum_succ] at h1
  rw [← Nat.mod_mul_right_div_self, mul_comm (2^(w*j)), ← pow_succ_word, h1, mul_comm (f j),
    Nat.add_mul_div_left _ _ (by positivity), Nat.div_eq_of_lt (sum_lt hf j), zero_add]

/-- Splitting a number at word `j`. -/
lemma sum_add (f : ℕ → ℕ) (j n : ℕ) : sum w f (j+n) = sum w f j + sum w (fun i => f (j+i)) n * 2^(w*j) := by
  induction n with
  | zero => simp
  | succ n ih =>
    rw [← Nat.add_assoc, sum_succ, ih, sum_succ, Nat.mul_add, pow_add]; ring

/-- A number is rebuilt from its words. -/
lemma sum_words (F n : ℕ) : sum w (fun i => F / 2^(w*i) % 2^w) n = F % 2^(w*n) := by
  induction n with
  | zero => simp [Nat.mod_one]
  | succ n ih => rw [sum_succ, ih, pow_succ_word, mul_comm (2^w), Nat.mod_mul]; ring

/-- The words of a slice. -/
def of (s : Slice (UScalar ty)) (i : ℕ) : ℕ := (s.val[i]!).val

lemma of_lt (s : Slice (UScalar ty)) (i : ℕ) : of s i < 2^ty.numBits := (s.val[i]!).hBounds

lemma of_eq (s : Slice (UScalar ty)) (i : ℕ) (h : i < s.length) : of s i = (s.val[i]'h).val := by
  have h' : i < s.val.length := h
  simp [of, h']

/-- Writing word `i`. -/
lemma of_set (o : Slice (UScalar ty)) (i : Usize) (x : UScalar ty) (hi : i.val < o.length) (j : ℕ) :
    of (o.set i x) j = if j = i.val then x.val else of o j := by
  unfold of
  split_ifs with h
  · subst h; simp [hi]
  · simp [Ne.symm h]

lemma val_eq (s : Slice (UScalar ty)) : val s = sum ty.numBits (of s) s.length := rfl

lemma val_lt (s : Slice (UScalar ty)) : val s < 2^(ty.numBits*s.length) := sum_lt (of_lt s) _

/-- Reading word `i`, or 0 past the end. -/
lemma val_word (s : Slice (UScalar ty)) (i : ℕ) :
    val s / 2^(ty.numBits*i) % 2^ty.numBits = if i < s.length then of s i else 0 := by
  split_ifs with h
  · exact sum_word (of_lt s) h
  · rw [Nat.div_eq_of_lt, Nat.zero_mod]
    exact lt_of_lt_of_le (val_lt s) (Nat.pow_le_pow_right (by norm_num) (Nat.mul_le_mul_left _ (by omega)))


-- Both digit sizes are instances of the one file.
example (s : Slice U64) : val s < 2^(64 * s.length) := val_lt s
example (s : Slice U32) : val s < 2^(32 * s.length) := val_lt s
#print axioms val_word
end WordsW
