-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The number a list of digits stands for, lowest digit first, for any digit size: 64 bits natively, 32 bits in
WebAssembly. The proofs about bigint's digit functions rest on these facts. -/
import Aeneas
import Mathlib.Tactic
import Proofs.Bigint
open Aeneas Aeneas.Std Result
open Bigint

namespace Digits
variable {ty : UScalarTy}

/-- A 64-bit machine word, whatever the digit size. -/
abbrev Word := U64

/-- `num [d₀, d₁, …] = d₀ + 2^w·d₁ + …`, with w the bits of a digit. -/
def num : List (UScalar ty) → ℕ
  | [] => 0
  | d :: l => d.val + 2^ty.numBits * num l

@[simp] theorem num_nil : num ([] : List (UScalar ty)) = 0 := rfl
@[simp] theorem num_cons (d : UScalar ty) (l : List (UScalar ty)) : num (d :: l) = d.val + 2^ty.numBits * num l := rfl

theorem digit_lt (d : UScalar ty) : d.val < 2^ty.numBits := d.hBounds

theorem num_append (a b : List (UScalar ty)) : num (a ++ b) = num a + 2^(ty.numBits * a.length) * num b := by
  induction a with
  | nil => simp
  | cons d a ih =>
    simp only [List.cons_append, num_cons, ih, List.length_cons, Nat.mul_succ, pow_add]
    ring

theorem num_lt (l : List (UScalar ty)) : num l < 2^(ty.numBits * l.length) := by
  induction l with
  | nil => simp
  | cons d l ih =>
    have := digit_lt d
    rw [num_cons, List.length_cons, Nat.mul_succ, add_comm (ty.numBits * _), pow_add]
    calc d.val + 2^ty.numBits * num l < 2^ty.numBits + 2^ty.numBits * num l := by omega
      _ = 2^ty.numBits * (num l + 1) := by ring
      _ ≤ _ := Nat.mul_le_mul_left _ ih

/-- No zero digit on top. -/
def Clean (l : List (UScalar ty)) : Prop := ∀ h : l ≠ [], (l.getLast h).val ≠ 0

theorem clean_nil : Clean ([] : List (UScalar ty)) := fun h => absurd rfl h

theorem clean_concat {l : List (UScalar ty)} {d : UScalar ty} : Clean (l ++ [d]) ↔ d.val ≠ 0 := by
  simp [Clean]

/-- A list is empty, or digits with one on top. -/
theorem empty_or_top (l : List (UScalar ty)) : l = [] ∨ ∃ (l' : List (UScalar ty)) (d : UScalar ty), l = l' ++ [d] := by
  rcases List.eq_nil_or_concat l with h | ⟨l', d, h⟩
  · exact Or.inl h
  · exact Or.inr ⟨l', d, by rw [h, List.concat_eq_append]⟩

/-- The bits of digits below a top digit that is not zero. -/
theorem bits_concat (l : List (UScalar ty)) {d : UScalar ty} (h : d.val ≠ 0) :
    bits (num (l ++ [d]) : ℤ) = ty.numBits * l.length + bits (d.val : ℤ) := by
  have hd := bits_pos (z := (d.val : ℤ)) (by exact_mod_cast h)
  have h1 := two_pow_le (z := (d.val : ℤ)) (by exact_mod_cast h)
  have h2 := lt_two_pow_bits (d.val : ℤ)
  simp only [Int.natAbs_natCast] at h1 h2
  have hl := num_lt l
  rw [num_append, num_cons, num_nil, mul_zero, add_zero]
  obtain ⟨n, hn⟩ := Nat.exists_eq_succ_of_ne_zero hd.ne'
  rw [hn] at h1 h2 ⊢
  simp only [Nat.succ_eq_add_one, Nat.add_sub_cancel] at h1 h2
  rw [Nat.succ_eq_add_one, ← Nat.add_assoc]
  apply bits_unique
  · rw [Int.natAbs_natCast, pow_add]
    exact le_trans (Nat.mul_le_mul_left _ h1) (Nat.le_add_left _ _)
  · rw [Int.natAbs_natCast, Nat.add_assoc, pow_add]
    calc num l + 2^(ty.numBits * l.length) * d.val < 2^(ty.numBits * l.length) * (d.val + 1) := by rw [mul_add]; omega
      _ ≤ _ := Nat.mul_le_mul_left _ h2

theorem clean_num_zero {l : List (UScalar ty)} (h : Clean l) : num l = 0 ↔ l = [] := by
  constructor
  · intro h0
    rcases empty_or_top l with rfl | ⟨l', d, rfl⟩
    · rfl
    · exfalso
      have hd := clean_concat.mp h
      have := bits_concat l' hd
      rw [h0] at this
      have := bits_pos (z := (d.val : ℤ)) (by exact_mod_cast hd)
      simp [bits_zero] at *
      omega
  · rintro rfl; rfl

theorem num_replicate_zero {z : UScalar ty} (hz : z.val = 0) (n : ℕ) : num (List.replicate n z) = 0 := by
  induction n with
  | zero => rfl
  | succ n ih => rw [List.replicate_succ, num_cons, hz, ih]; simp

/-- A shorter clean number is smaller. -/
theorem num_lt_of_length {a b : List (UScalar ty)} (hb : Clean b) (h : a.length < b.length) : num a < num b := by
  rcases empty_or_top b with rfl | ⟨l, d, rfl⟩
  · simp at h
  · have hd := clean_concat.mp hb
    have hl : a.length ≤ l.length := by simpa [Nat.lt_succ_iff] using h
    calc num a < 2^(ty.numBits * a.length) := num_lt a
      _ ≤ 2^(ty.numBits * l.length) := Nat.pow_le_pow_right (by norm_num) (Nat.mul_le_mul_left _ hl)
      _ ≤ 2^(ty.numBits * l.length) * d.val := Nat.le_mul_of_pos_right _ (Nat.pos_of_ne_zero hd)
      _ ≤ num (l ++ [d]) := by rw [num_append]; simp

/-- Numbers of equal length: the highest digit that differs decides. -/
theorem compare_split {a b c : List (UScalar ty)} {d e : UScalar ty} (hl : a.length = b.length) (h : d.val < e.val) :
    num (a ++ d :: c) < num (b ++ e :: c) := by
  have ha := num_lt a
  rw [num_append, num_append, num_cons, num_cons, ← hl]
  have : 2^(ty.numBits * a.length) * (d.val + 1) ≤ 2^(ty.numBits * a.length) * e.val := Nat.mul_le_mul_left _ h
  rw [mul_add] at this
  simp only [mul_add]
  omega

/-- Equal numbers of equal length have equal digits. -/
theorem num_inj {a b : List (UScalar ty)} (hl : a.length = b.length) (h : num a = num b) : a = b := by
  induction a generalizing b with
  | nil => exact (List.length_eq_zero_iff.mp hl.symm).symm
  | cons d a ih =>
    cases b with
    | nil => simp at hl
    | cons e b =>
      have hd := digit_lt d; have he := digit_lt e
      rw [num_cons, num_cons] at h
      have h1 : d.val = e.val := by
        have := congrArg (· % 2^ty.numBits) h
        simpa [Nat.add_mul_mod_self_left, Nat.mod_eq_of_lt hd, Nat.mod_eq_of_lt he] using this
      rw [h1] at h
      have h2 : num a = num b := Nat.eq_of_mul_eq_mul_left (by positivity) (Nat.add_left_cancel h)
      rw [UScalar.eq_of_val_eq h1, ih (by simpa using hl) h2]

/-- Equal numbers without a zero on top have equal digits. -/
theorem clean_inj {a b : List (UScalar ty)} (ha : Clean a) (hb : Clean b) (h : num a = num b) : a = b := by
  apply num_inj _ h
  rcases Nat.lt_trichotomy a.length b.length with hl | hl | hl
  · have := num_lt_of_length hb hl; omega
  · exact hl
  · have := num_lt_of_length ha hl; omega

/-- Dropping the lowest n digits divides by 2^(w·n). -/
theorem num_drop (l : List (UScalar ty)) (n : ℕ) : num (l.drop n) = num l / 2^(ty.numBits * n) := by
  rcases Nat.le_total n l.length with h | h
  · have hs := num_append (l.take n) (l.drop n)
    rw [List.take_append_drop, List.length_take, Nat.min_eq_left h] at hs
    have ht := num_lt (l.take n)
    rw [List.length_take, Nat.min_eq_left h] at ht
    rw [hs, Nat.add_mul_div_left _ _ (by positivity), Nat.div_eq_of_lt ht, zero_add]
  · rw [List.drop_eq_nil_of_le h, num_nil, Nat.div_eq_of_lt]
    exact lt_of_lt_of_le (num_lt l) (Nat.pow_le_pow_right (by norm_num) (Nat.mul_le_mul_left _ h))

/-- The lowest n digits are the remainder by 2^(w·n). -/
theorem num_take (l : List (UScalar ty)) (n : ℕ) : num (l.take n) = num l % 2^(ty.numBits * n) := by
  rcases Nat.le_total n l.length with h | h
  · have hs := num_append (l.take n) (l.drop n)
    rw [List.take_append_drop, List.length_take, Nat.min_eq_left h] at hs
    have ht := num_lt (l.take n)
    rw [List.length_take, Nat.min_eq_left h] at ht
    rw [hs, Nat.add_mul_mod_self_left, Nat.mod_eq_of_lt ht]
  · rw [List.take_of_length_le h, Nat.mod_eq_of_lt]
    exact lt_of_lt_of_le (num_lt l) (Nat.pow_le_pow_right (by norm_num) (Nat.mul_le_mul_left _ h))

/-- A top digit that is not zero, from the size of the number. -/
theorem clean_of_le {l : List (UScalar ty)} (h : l ≠ [] → 2^(ty.numBits * (l.length - 1)) ≤ num l) : Clean l := by
  rcases empty_or_top l with rfl | ⟨l', d, rfl⟩
  · exact clean_nil
  · rw [clean_concat]
    intro hd
    have h := h (by simp)
    have := num_lt l'
    rw [num_append, num_cons, num_nil, hd] at h
    simp at h
    omega

/-- One digit more, or nothing more past the end. -/
theorem num_take_succ (l : List (UScalar ty)) (i : ℕ) : num (l.take (i+1)) =
    num (l.take i) + 2^(ty.numBits * i) * (if h : i < l.length then l[i].val else 0) := by
  split
  · next h =>
    rw [← List.take_append_getElem h, num_append, List.length_take, Nat.min_eq_left (le_of_lt h)]; simp
  · next h =>
    rw [List.take_of_length_le (by omega), List.take_of_length_le (by omega)]; simp

/-- A number without a zero on top is no longer than any bound on it allows. -/
theorem clean_length {l : List (UScalar ty)} (hc : Clean l) {n : ℕ} (h : num l < 2^(ty.numBits * n)) :
    l.length ≤ n := by
  rcases empty_or_top l with rfl | ⟨l', d, rfl⟩
  · simp
  · have hd := clean_concat.mp hc
    rw [num_append, num_cons, num_nil, Nat.mul_zero, Nat.add_zero] at h
    have h1 : 2^(ty.numBits * l'.length) ≤ 2^(ty.numBits * l'.length) * d.val := Nat.le_mul_of_pos_right _ (Nat.pos_of_ne_zero hd)
    have h2 : 2^(ty.numBits * l'.length) < 2^(ty.numBits * n) := by omega
    have h3 := (Nat.pow_lt_pow_iff_right (by norm_num : 1 < 2)).mp h2
    have h4 := Nat.lt_of_mul_lt_mul_left h3
    rw [List.length_append, List.length_singleton]; omega

/-! ### Writing into a list, and squares -/

/-- Writing digit i. -/
theorem num_set (l : List (UScalar ty)) {i : ℕ} (d : UScalar ty) (h : i < l.length) :
    num (l.set i d) + 2^(ty.numBits * i) * l[i].val = num l + 2^(ty.numBits * i) * d.val := by
  have e1 : l.set i d = l.take i ++ d :: l.drop (i+1) := by rw [List.set_eq_take_append_cons_drop, ite_eq_left h]
  have e2 : l = l.take i ++ l[i] :: l.drop (i+1) := by rw [List.getElem_cons_drop, List.take_append_drop]
  have hl : (l.take i).length = i := by rw [List.length_take]; omega
  rw [e1]
  conv_rhs => rw [e2]
  rw [num_append, num_append, num_cons, num_cons, hl]; ring

/-- Writing a window of digits. -/
theorem num_window (l s : List (UScalar ty)) {i : ℕ} (h : i + s.length ≤ l.length) :
    num (l.setSlice! i s) + 2^(ty.numBits * i) * num ((l.drop i).take s.length) = num l + 2^(ty.numBits * i) * num s := by
  have hn : min s.length (l.length - i) = s.length := by omega
  have e1 : l.setSlice! i s = l.take i ++ (s ++ l.drop (i + s.length)) := by
    simp only [List.setSlice!]; rw [hn, List.take_length, List.append_assoc]
  have e2 : l = l.take i ++ ((l.drop i).take s.length ++ l.drop (i + s.length)) := by
    rw [← List.drop_drop, List.take_append_drop, List.take_append_drop]
  have hl : (l.take i).length = i := by rw [List.length_take]; omega
  have hm : ((l.drop i).take s.length).length = s.length := by rw [List.length_take, List.length_drop]; omega
  rw [e1]
  conv_rhs => rw [e2]
  rw [num_append, num_append, num_append, num_append, hl, hm]; ring

/-- The products of two different digits, each pair once. -/
def off : List (UScalar ty) → ℕ
  | [] => 0
  | d :: t => 2^ty.numBits * (d.val * num t) + 2^(2 * ty.numBits) * off t

/-- The squares of the digits. -/
def diag : List (UScalar ty) → ℕ
  | [] => 0
  | d :: t => d.val * d.val + 2^(2 * ty.numBits) * diag t

/-- A square is twice the products of different digits, and the squares of the digits. -/
theorem square_split (l : List (UScalar ty)) : 2 * off l + diag l = num l * num l := by
  induction l with
  | nil => rfl
  | cons d t ih =>
    have hp : (2:ℕ)^(2 * ty.numBits) = 2^ty.numBits * 2^ty.numBits := by rw [← pow_add]; congr 1; omega
    simp only [off, diag, num_cons, hp]
    calc _ = d.val * d.val + 2 * (2^ty.numBits * (d.val * num t)) + 2^ty.numBits * 2^ty.numBits * (2 * off t + diag t) := by ring
      _ = _ := by rw [ih]; ring

/-! ### The lowest set bit -/

private theorem complement (n q : ℕ) : q &&& (2^n - (q + 1)) = 0 := by
  apply Nat.eq_of_testBit_eq
  intro i
  by_cases h : q < 2^n
  · rw [Nat.testBit_and, Nat.testBit_two_pow_sub_succ h]
    cases q.testBit i <;> simp
  · rw [Nat.sub_eq_zero_of_le (by omega)]; simp

/-- `d & (2^w − d)` keeps only the lowest set bit. -/
theorem lowest_bit {w t q : ℕ} (h : 2^t * (2*q+1) < 2^w) :
    (2^t * (2*q+1)) &&& (2^w - 2^t * (2*q+1)) = 2^t := by
  have ht : t < w := by
    by_contra hc
    have := Nat.pow_le_pow_right (n := 2) (by norm_num) (not_lt.mp hc)
    have : 2^t ≤ 2^t * (2*q+1) := Nat.le_mul_of_pos_right _ (by omega)
    omega
  obtain ⟨n, rfl⟩ : ∃ n, w = t + (n + 1) := ⟨w - t - 1, by omega⟩
  have h1 : 2*q+1 < 2^(n+1) := by rw [pow_add] at h; exact Nat.lt_of_mul_lt_mul_left h
  rw [pow_succ] at h1
  have e : 2^(t+(n+1)) - 2^t * (2*q+1) = 2^t * (2 * (2^n - (q+1)) + 1) := by
    rw [pow_add, ← Nat.mul_sub, pow_succ]; congr 1; omega
  rw [e]
  apply Nat.eq_of_testBit_eq
  intro i
  rw [Nat.testBit_and, Nat.testBit_two_pow_mul, Nat.testBit_two_pow_mul, Nat.testBit_two_pow]
  by_cases hi : t ≤ i
  · obtain ⟨k, rfl⟩ := Nat.exists_eq_add_of_le hi
    simp only [Nat.le_add_right, decide_true, Bool.true_and, Nat.add_sub_cancel_left]
    cases k with
    | zero => simp [Nat.testBit_zero]
    | succ k =>
      have c := congrArg (·.testBit k) (complement n q)
      simp only [Nat.testBit_and, Nat.zero_testBit] at c
      have two : ∀ a : ℕ, (2*a+1).testBit (k+1) = a.testBit k := fun a => by
        rw [Nat.testBit_succ]; congr 1; omega
      rw [two, two, c]; simp
  · have : ¬ t = i := by omega
    simp [hi, this]

/-- A positive number is a power of two times an odd number. -/
theorem odd_part {d : ℕ} (h : d ≠ 0) : ∃ t q, d = 2^t * (2*q+1) := by
  obtain ⟨t, m, hm, he⟩ := Nat.exists_eq_two_pow_mul_odd h
  obtain ⟨q, rfl⟩ := hm
  exact ⟨t, q, he⟩

theorem bits_two_pow (t : ℕ) : bits ((2^t : ℕ) : ℤ) = t + 1 :=
  bits_unique (by rw [Int.natAbs_natCast]) (by rw [Int.natAbs_natCast]; exact Nat.pow_lt_pow_right (by norm_num) (by omega))

/-- Exactly t trailing zeros. -/
theorem two_pow_exact {t q : ℕ} : ¬ 2^(t+1) ∣ 2^t * (2*q+1) := by
  rw [pow_succ]
  intro h
  have := Nat.dvd_of_mul_dvd_mul_left (by positivity) h
  omega

/-! ### Reading a list in order -/

/-- One step of `for (i, &d) in a.iter().enumerate()`. -/
theorem enumerate_next {T : Type} {a : Slice T} (it : core.iter.adapters.enumerate.Enumerate (core.slice.iter.Iter T))
    (h1 : it.iter.slice = a) (h2 : it.iter.i = it.count.val) (h3 : it.count.val ≤ a.length)
    (hl : a.length + 1 ≤ Usize.max) :
    core.iter.adapters.enumerate.IteratorEnumerate.next (core.iter.traits.iterator.IteratorSliceIter T) it ⦃ o it' =>
      it'.iter.slice = a ∧ it'.iter.i = it'.count.val ∧ it'.count.val ≤ a.length ∧
      ((∃ h : it.count.val < a.val.length, o = some (it.count, a.val[it.count.val]) ∧ it'.count.val = it.count.val + 1) ∨
        (it.count.val = a.length ∧ o = none)) ⦄ := by
  by_cases h : it.count.val < a.val.length
  · have hin : (core.iter.traits.iterator.IteratorSliceIter T).next it.iter =
        ok (some (a.val[it.count.val]), ⟨a, it.count.val + 1⟩) := by
      show core.slice.iter.IteratorSliceIter.next it.iter = _
      obtain ⟨⟨s, i⟩, c⟩ := it
      simp only at h1 h2 h ⊢
      subst h1; subst h2
      simp [core.slice.iter.IteratorSliceIter.next, h]; rfl
    apply WP.spec_mono (core.iter.adapters.enumerate.IteratorEnumerate.next_some_spec _ it (a.val[it.count.val])
      ⟨a, it.count.val + 1⟩ (by rw [hin]; simp) (by scalar_tac))
    rintro ⟨o, it'⟩ ⟨ho, hi, hc⟩
    simp only [WP.uncurry'_pair] at *
    have : it.count.val < a.length := h
    exact ⟨by rw [hi], by rw [hi, hc], by omega, Or.inl ⟨h, ho, hc⟩⟩
  · have hin : (core.iter.traits.iterator.IteratorSliceIter T).next it.iter = ok (none, it.iter) := by
      show core.slice.iter.IteratorSliceIter.next it.iter = _
      obtain ⟨⟨s, i⟩, c⟩ := it
      simp only at h1 h2 h ⊢
      subst h1; subst h2
      simp [core.slice.iter.IteratorSliceIter.next, h]
    apply WP.spec_mono (core.iter.adapters.enumerate.IteratorEnumerate.next_none_spec _ it it.iter (by rw [hin]; simp))
    rintro ⟨o, it'⟩ ⟨ho, hi, hc⟩
    simp only [WP.uncurry'_pair] at *
    have : ¬ it.count.val < a.length := h
    exact ⟨by rw [hi, h1], by rw [hi, hc, h2], by rw [hc]; exact h3, Or.inr ⟨by omega, ho⟩⟩

/-- One step of `for &d in a.iter().rev()`: the last element, and the elements before it. -/
theorem rev_next {T : Type} (I : core.iter.traits.double_ended.DoubleEndedIterator (core.slice.iter.Iter T) T)
    (hI : I.next_back = core.slice.iter.IteratorSliceIter.next_back)
    (it : core.iter.adapters.rev.Rev (core.slice.iter.Iter T)) (h0 : it.iter.i = 0) :
    core.iter.adapters.rev.Rev.Insts.CoreIterTraitsIteratorIterator.next I it ⦃ o it' =>
      it'.iter.i = 0 ∧ ((it.iter.slice.val = [] ∧ o = none) ∨
        ∃ l d, it.iter.slice.val = l ++ [d] ∧ o = some d ∧ it'.iter.slice.val = l) ⦄ := by
  unfold core.iter.adapters.rev.Rev.Insts.CoreIterTraitsIteratorIterator.next
  rw [hI]
  rcases List.eq_nil_or_concat it.iter.slice.val with h | ⟨l, d, h⟩
  · have : core.slice.iter.IteratorSliceIter.next_back it.iter = ok (none, it.iter) := by
      simp [core.slice.iter.IteratorSliceIter.next_back, h]
    rw [this]; simp [h, h0]
  · rw [List.concat_eq_append] at h
    obtain ⟨⟨o, i⟩, hr, h1, h2, h3⟩ := of_spec (core.slice.iter.IteratorSliceIter.next_back.spec it.iter (by rw [h, h0]; simp))
    simp only at h1 h2 h3
    rw [hr]
    rw [bind_ok]
    apply (WP.spec_ok _).mpr
    exact ⟨by rw [h3, h0], Or.inr ⟨l, d, h, by rw [h1, h]; simp, by rw [h2, h]; simp⟩⟩

/-- A length fits in 64 bits on every platform. -/
theorem cast_len (n : Usize) : (UScalar.cast .U64 n).val = n.val := by
  have h : n.val < 2^UScalarTy.Usize.numBits := n.hBounds
  have h2 : 2^UScalarTy.Usize.numBits ≤ 2^64 := by
    apply Nat.pow_le_pow_right (by norm_num)
    have := System.Platform.numBits_eq
    show System.Platform.numBits ≤ 64
    omega
  rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (lt_of_lt_of_le h h2)

/-- A small number of digits fits a length on every platform. -/
theorem cast_small {x : U64} (h : x.val < 2^32) : (UScalar.cast .Usize x).val = x.val := by
  rw [UScalar.cast_val_eq]
  apply Nat.mod_eq_of_lt (lt_of_lt_of_le h _)
  apply Nat.pow_le_pow_right (by norm_num)
  have := System.Platform.numBits_eq
  show 32 ≤ System.Platform.numBits
  omega

theorem cast_u32 {x : U64} (h : x.val < 2^32) : (UScalar.cast .U32 x).val = x.val := by
  rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt h

theorem u64_size : U64.size = 2^64 := by simp [U64.size, U64.numBits]

/-- A shift to the left that loses nothing. -/
theorem shl_u64 {x : U64} {k : U32} (hk : k.val < 64) (h : x.val * 2^k.val < 2^64) :
    (x <<< k) ⦃ z => z.val = x.val * 2^k.val ⦄ := by
  step as ⟨z, hz, _⟩
  rw [hz, Nat.shiftLeft_eq, u64_size, Nat.mod_eq_of_lt h]

/-- Digits below a multiple of 2^k fill its zeros. -/
theorem or_low {a d k : ℕ} (h : d < 2^k) : a * 2^k ||| d = a * 2^k + d := by
  rw [← Nat.shiftLeft_eq, Nat.shiftLeft_add_eq_or_of_lt h]

theorem deref_val {T : Type} (v : alloc.vec.Vec T) : (alloc.vec.Vec.deref v).val = v.val := by
  simp [alloc.vec.Vec.deref]

theorem extend_spec {T : Type} (I : core.clone.Clone T) (hI : ∀ x, I.clone x = ok x) (v : alloc.vec.Vec T) (s : Slice T)
    (h : v.length + s.length ≤ Usize.max) :
    alloc.vec.Vec.extend_from_slice I v s ⦃ r => r.val = v.val ++ s.val ⦄ := by
  unfold alloc.vec.Vec.extend_from_slice
  rw [dite_eq_left h]
  apply WP.spec_bind (@List.clone_spec _ I.clone s.val (by intros; exact hI _))
  intro l hl
  simp [hl]

theorem take_set {T : Type} (l : List T) (n : ℕ) (d : T) (h : n < l.length) : (l.set n d).take (n+1) = l.take n ++ [d] := by
  induction l generalizing n with
  | nil => simp at h
  | cons x l ih =>
    cases n with
    | zero => simp
    | succ n => simp only [List.set_cons_succ, List.take_succ_cons, List.cons_append]; rw [ih n (by simpa using h)]

theorem bits_natAbs (z : ℤ) : bits (z.natAbs : ℤ) = bits z := by
  rcases Int.natAbs_eq z with h | h
  · rw [← h]
  · conv_rhs => rw [h, bits_neg]

/-- A copy of a vector is the same vector. -/
theorem clone_vec {T : Type} (I : core.clone.Clone T) (hI : ∀ x, I.clone x = ok x) (v : alloc.vec.Vec T) :
    alloc.vec.CloneVec.clone I v = ok v := by
  obtain ⟨s, hs, h⟩ := of_spec (Slice.clone_spec (clone := I.clone) (s := v.slice) (by intros; exact hI _))
  unfold alloc.vec.CloneVec.clone
  rw [hs]
  have : s = v.slice := h.symm
  rw [this]; exact Aeneas.Std.bind_tc_ok _ _

/-- Equality of vectors is equality of their digits. -/
theorem vec_eq {T : Type} [DecidableEq T] (I : core.cmp.PartialEq T T) (hI : ∀ x y, I.eq x y = ok (decide (x = y)))
    (v w : alloc.vec.Vec T) : alloc.vec.partial_eq.PartialEqVec.eq I v w = ok (decide (v.val = w.val)) := by
  have all : ∀ a b : List T, a.length = b.length →
      List.allM (fun (x : T × T) => I.eq x.1 x.2) (List.zip a b) = ok (decide (a = b)) := by
    intro a
    induction a with
    | nil => intro b h; rw [List.length_eq_zero_iff.mp h.symm]; rfl
    | cons x a ih =>
      intro b h
      cases b with
      | nil => simp at h
      | cons y b =>
        have h := ih b (by simpa using h)
        simp only [List.zip_cons_cons, List.allM]
        rw [hI x y]
        refine (Aeneas.Std.bind_tc_ok _ _).trans ?_
        by_cases hxy : x = y
        · rw [decide_eq_true hxy]
          exact h.trans (by simp [hxy])
        · rw [decide_eq_false hxy]
          simp [hxy]; rfl
  unfold alloc.vec.partial_eq.PartialEqVec.eq
  split
  · next h => exact all _ _ h
  · next h => congr 1; symm; rw [decide_eq_false_iff_not]; intro h'; exact h (congrArg List.length h')

/-! ### 64-bit words, whatever the digit size -/

theorem leading_zeros_u64 (d : U64) : (core.num.U64.leading_zeros d).val = 64 - bits (d.val : ℤ) := by
  have hlt : d.val < 2^64 := d.hBounds
  have e : core.num.U64.leading_zeros d = ⟨BitVec.leadingZeros d.bv⟩ := rfl
  unfold bits
  split
  · next h =>
    have h : d.val = 0 := by exact_mod_cast h
    have hb : d.bv = 0 := by apply BitVec.eq_of_toNat_eq; exact h
    rw [e, hb]; rfl
  · next h =>
    have h : d.val ≠ 0 := by exact_mod_cast h
    have hb : d.bv ≠ 0 := by intro hb; apply h; simp [UScalar.val, hb]
    have hl : Nat.log2 d.val < 64 := (Nat.log2_lt h).mpr hlt
    have e' : Nat.log 2 d.bv.toNat = Nat.log2 d.val := by rw [Nat.log2_eq_log_two]; rfl
    have w : (64 - Nat.log2 d.val - 1) % 2^32 = 64 - (Nat.log2 d.val + 1) := by omega
    simp only [e, UScalar.val, BitVec.leadingZeros, hb, ↓reduceIte, e']
    exact (BitVec.toNat_ofNat _ _).trans w

theorem lowest_position_u64 {d : U64} {t q : ℕ} (hd : d.val = 2^t * (2*q+1)) :
    (core.num.U64.leading_zeros (d &&& core.num.U64.wrapping_sub 0#u64 d)).val = 64 - (t + 1) ∧ t < 64 := by
  have hlt : d.val < 2^64 := d.hBounds
  have hpos : 0 < d.val := by rw [hd]; positivity
  have hs : UScalar.size UScalarTy.U64 = 2^64 := by simp [UScalar.size_def]
  have h1 : (core.num.U64.wrapping_sub 0#u64 d).val = 2^64 - d.val := by
    rw [core.num.U64.wrapping_sub_val_eq, hs, show (0#u64).val = 0 from rfl, Nat.zero_add]
    exact Nat.mod_eq_of_lt (by omega)
  have h2 : (d &&& core.num.U64.wrapping_sub 0#u64 d).val = 2^t := by
    rw [UScalar.val_and, h1, hd]; exact lowest_bit (hd ▸ hlt)
  rw [leading_zeros_u64, h2, bits_two_pow]
  refine ⟨rfl, ?_⟩
  by_contra hc
  have := Nat.pow_le_pow_right (n := 2) (by norm_num) (not_lt.mp hc)
  have : 2^t ≤ d.val := by rw [hd]; exact Nat.le_mul_of_pos_right _ (by omega)
  omega

/-- The lowest bit of a machine integer says whether it is even. -/
theorem i64_even (v : I64) : (v &&& 1#i64) = 0#i64 ↔ v.val % 2 = 0 := by
  have h1 : (v &&& 1#i64).bv.toNat = v.bv.toNat % 2 := by
    rw [IScalar.bv_and, BitVec.toNat_and]; exact Nat.and_one_is_mod _
  have h2 : v.val % 2 = ((v.bv.toNat % 2 : ℕ) : ℤ) := by
    show v.bv.toInt % 2 = _
    rw [BitVec.toInt_eq_toNat_cond]
    split <;> push_cast <;> omega
  constructor
  · intro h
    rw [h] at h1
    rw [h2, ← h1]; rfl
  · intro h
    have h3 : v.bv.toNat % 2 = 0 := by rw [h2] at h; exact_mod_cast h
    have h4 : (v &&& 1#i64).bv = (0#i64).bv := BitVec.eq_of_toNat_eq (by rw [h1, h3]; rfl)
    exact (IScalar.eq_equiv_bv_eq _ _).mpr h4

/-- A machine integer read as 64 bits without a sign. -/
theorem hcast_val (v : I64) : (IScalar.hcast .U64 v).val = if v.val < 0 then 2^64 - v.val.natAbs else v.val.natAbs := by
  have h1 := v.hmin; have h2 := v.hmax
  simp [IScalarTy.numBits] at h1 h2
  have e := IScalar.hcast_val_eq .U64 v
  have hn : (UScalarTy.U64).numBits = 64 := rfl
  rw [hn] at e
  have : ((IScalar.hcast .U64 v).val : ℤ) = v.val % 2^64 := by rw [e]; omega
  split <;> omega

/-! ### The highest 64 bits -/

/-- The top of a number of at most 64 bits: nothing is left below it. -/
theorem top_short {z : ℤ} (h : bits z ≤ 64) {r : U64} (hr : r.val = z.natAbs * 2^(64 - bits z)) : TopBits z (r, false) := by
  have e : (2:ℕ)^64 = 2^(bits z) * 2^(64 - bits z) := by rw [← pow_add]; congr 1; omega
  have e' : z.natAbs * 2^64 = 2^(bits z) * (z.natAbs * 2^(64 - bits z)) := by rw [e]; ring
  unfold TopBits
  rw [e', Nat.mul_div_cancel_left _ (by positivity)]
  exact ⟨hr, by simp⟩

/-- The parts of a longer number: the low digits L below K, the digit x just below the top part T, and the shift U with
U·V = the digit size. -/
theorem top_parts {N L K x U V T : ℕ} (hN : N = L + K * (x + U * V * T)) (hL : L < K) (hV : 0 < V) :
    N / (K * V) = T * U + x / V ∧ (K * V ∣ N ↔ x % V = 0 ∧ L = 0) := by
  have e : x + U * V * T = x + V * (T * U) := by ring
  have h1 : N / K = x + V * (T * U) := by
    rw [hN, e, Nat.add_mul_div_left _ _ (by omega), Nat.div_eq_of_lt hL, Nat.zero_add]
  refine ⟨by rw [← Nat.div_div_eq_div_mul, h1, Nat.add_mul_div_left _ _ hV, Nat.add_comm], fun h => ?_, fun ⟨h, h'⟩ => ?_⟩
  · have hK : K ∣ L := (Nat.dvd_add_left (Dvd.intro _ rfl)).mp (hN ▸ (Dvd.intro _ rfl : K ∣ K * V).trans h)
    have h0 := Nat.eq_zero_of_dvd_of_lt hK hL
    rw [hN, h0, Nat.zero_add, e] at h
    have hv := (Nat.dvd_add_left (Dvd.intro _ rfl)).mp (Nat.dvd_of_mul_dvd_mul_left (by omega : 0 < K) h)
    exact ⟨Nat.mod_eq_zero_of_dvd hv, h0⟩
  · rw [hN, h', Nat.zero_add, e]
    exact Nat.mul_dvd_mul_left _ (Dvd.dvd.add (Nat.dvd_of_mod_eq_zero h) (Dvd.intro _ rfl))

/-- The top of a longer number, read from its parts. -/
theorem top_long {N L K x U V T : ℕ} (hN : N = L + K * (x + U * V * T)) (hL : L < K) (hV : 0 < V)
    (hb : 2^(bits (N : ℤ)) = K * V * 2^64) {r : U64} {b : Bool} (hr : r.val = T * U + x / V)
    (hb' : b = true ↔ x % V ≠ 0 ∨ L ≠ 0) : TopBits (N : ℤ) (r, b) := by
  obtain ⟨h1, h2⟩ := top_parts hN hL hV
  unfold TopBits
  rw [Int.natAbs_natCast, hb, Nat.mul_div_mul_right _ _ (by positivity), h1, Nat.mul_dvd_mul_iff_right (by positivity), h2, hb']
  exact ⟨hr, by tauto⟩

end Digits
