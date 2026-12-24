-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

-- The 32-bit twin of `Mul64.lean`: the same text with 64 for 128 and 32 for 64. Change both together.
/- `rezanova-bigint`'s basic multiplication with 32-bit digits: `mul_basecase_into` (`crates/rezanova-bigint/src/nat/mul.rs`)
and the two functions it calls, `mul_limb_add_in_place` and `mul_add2` (step B1 of the roadmap). -/
import Aeneas
import Mathlib.Tactic
import Generated.Bigint32
import Proofs.Words32
open Aeneas Aeneas.Std Result
open bigint32

set_option maxRecDepth 4096

namespace Mul32
open Words32

private lemma limb_bits : limb.LIMB_BITS.val = 32 := by
  unfold limb.LIMB_BITS; rfl

/-- `a·b + c + d` in two digits. -/
@[local step]
private theorem mul_add2_spec (a b c d : U32) :
    limb.mul_add2 a b c d ⦃ (lo, hi) => lo.val + hi.val * 2^32 = a.val * b.val + c.val + d.val ⦄ := by
  unfold limb.mul_add2
  have hab : a.val * b.val ≤ (2^32 - 1) * (2^32 - 1) := Nat.mul_le_mul (by scalar_tac) (by scalar_tac)
  have hc : c.val < 2^32 := by scalar_tac
  have hd : d.val < 2^32 := by scalar_tac
  simp only [lift]
  step as ⟨i2, h2⟩
  step as ⟨i4, h4⟩
  step as ⟨p, hp⟩
  step as ⟨i7, h7⟩
  · rw [limb_bits]; norm_num
  simp only [core.convert.num.FromU64U32.from_val_eq] at h2 h4 hp
  rw [limb_bits, Nat.shiftRight_eq_div_pow] at h7
  simp only [UScalar.cast_val_eq, UScalarTy.numBits]
  rw [h7, Nat.mod_eq_of_lt (a := p.val / 2^32) (Nat.div_lt_of_lt_mul (by omega))]
  omega

/-- The slice loop: `acc[..a.len()] += a·m`, with the carry digit returned; digits above are untouched. -/
private theorem mul_limb_add_spec (acc a : Slice U32) (m : U32) (h : a.length ≤ acc.length) :
    nat.mul.mul_limb_add_in_place acc a m ⦃ (carry, r) =>
      r.length = acc.length ∧ (∀ j ≥ a.length, of r j = of acc j) ∧
      sum (of r) a.length + carry.val * 2^(32*a.length) = sum (of acc) a.length + val a * m.val ⦄ := by
  unfold nat.mul.mul_limb_add_in_place nat.mul.mul_limb_add_in_place_loop
  simp only
  apply loop.spec_decr_nat (measure := fun (it, _, _) => a.length - it.start.val)
    (inv := fun (it, r, c) => it.end.val = a.length ∧ it.start.val ≤ a.length ∧ r.length = acc.length ∧
      (∀ j ≥ it.start.val, of r j = of acc j) ∧
      sum (of r) it.start.val + c.val * 2^(32*it.start.val) =
        sum (of acc) it.start.val + sum (of a) it.start.val * m.val)
  · rintro ⟨it, r, c⟩ ⟨h1, h2, h3, h4, h5⟩
    unfold nat.mul.mul_limb_add_in_place_loop.body
    simp only at h1 h2 h3 h4 h5 ⊢
    step as ⟨o, it', ho, he⟩
    split at ho
    · obtain ⟨rfl, hs⟩ := ho
      have hi : it.start.val < a.length := by omega
      have hir : it.start.val < r.length := by omega
      simp only
      step as ⟨x, hx⟩
      step as ⟨y, hy⟩
      step as ⟨lo, hi', hlo⟩
      step as ⟨s, hs'⟩
      rw [hx, hy, ← of_eq a _ hi, ← of_eq r _ hir, h4 _ le_rfl] at hlo
      refine ⟨by rw [he]; exact h1, by omega, by simp [hs', h3], ?_, ?_, by omega⟩
      · intro j hj
        rw [hs', of_set _ _ _ hir, ite_eq_right (by omega)]
        exact h4 j (by omega)
      · rw [hs, hs', sum_succ, sum_succ, sum_succ, pow_succ_word, of_set _ _ _ hir, ite_eq_left rfl,
          sum_congr (g := of r) (fun j hj => by rw [of_set _ _ _ hir, ite_eq_right (by omega)])]
        generalize 2^(32*it.start.val) = P at h5 ⊢
        calc _ = sum (of r) it.start.val + (lo.val + hi'.val * 2^32) * P := by ring
          _ = (sum (of r) it.start.val + c.val * P) + (of a it.start.val * m.val + of acc it.start.val) * P := by
            rw [hlo]; ring
          _ = _ := by rw [h5]; ring
    · obtain ⟨rfl, hs⟩ := ho
      have e : it.start.val = a.length := by omega
      simp only [WP.spec_ok]
      rw [e] at h4 h5
      exact ⟨h3, h4, h5⟩
  · simp

private lemma iter_next (it : core.slice.iter.Iter U32) (w : Slice U32) (j : ℕ) (h1 : it.slice = w) (h2 : it.i = j)
    (hj : j < w.length) :
    (core.iter.traits.iterator.IteratorSliceIter U32).next it ⦃ p =>
      p.1 = some (w.val[j]'hj) ∧ p.2 = { it with i := it.i + 1 } ⦄ := by
  subst h1 h2
  have : it.i < it.slice.len.val := by simpa using hj
  simp only [core.slice.iter.IteratorSliceIter.next, this]
  simp; rfl

private lemma iter_end (it : core.slice.iter.Iter U32) (h : it.slice.length ≤ it.i) :
    (core.iter.traits.iterator.IteratorSliceIter U32).next it ⦃ p => p.1 = none ∧ p.2 = it ⦄ := by
  have : ¬ it.i < it.slice.len.val := by simpa using h
  simp only [core.slice.iter.IteratorSliceIter.next, this]
  simp

/-- The invariant of the outer loop, before digit `j` of `short`. -/
private def Inv (long short : Slice U32)
    (st : core.iter.adapters.enumerate.Enumerate (core.slice.iter.Iter U32) × Slice U32) : Prop :=
  st.1.iter.slice = short ∧ st.1.iter.i = st.1.count.val ∧ st.1.count.val ≤ short.length ∧
  st.2.length = long.length + short.length ∧
  (∀ i ≥ long.length + st.1.count.val, of st.2 i = 0) ∧
  sum (of st.2) (long.length + st.1.count.val) = val long * sum (of short) st.1.count.val

private theorem outer_spec (long short out : Slice U32) (hlen : out.length = long.length + short.length)
    (hle : short.length ≤ long.length) (h0 : ∀ i, of out i = 0) :
    nat.mul.mul_basecase_into_loop ⟨⟨short, 0⟩, 0#usize⟩ out long ⦃ r =>
      r.length = out.length ∧ val r = val long * val short ⦄ := by
  unfold nat.mul.mul_basecase_into_loop
  apply loop.spec_decr_nat (measure := fun (it, _) => short.length - it.count.val) (inv := Inv long short)
  · rintro ⟨it, r⟩ ⟨h1, h2, h3, h4, h5, h6⟩
    unfold nat.mul.mul_basecase_into_loop.body
    simp only at h1 h2 h3 h4 h5 h6 ⊢
    by_cases hj : it.count.val < short.length
    · obtain ⟨m, hm⟩ : ∃ m, m = short.val[it.count.val]'hj := ⟨_, rfl⟩
      have hmv : of short it.count.val = m.val := by rw [of_eq _ _ hj, hm]
      have hn := core.iter.adapters.enumerate.IteratorEnumerate.next_some_spec
        (core.iter.traits.iterator.IteratorSliceIter U32) it m
        { it.iter with i := it.iter.i + 1 } (hm ▸ iter_next it.iter short _ h1 h2 hj) (by scalar_tac)
      step with hn as ⟨o, it', ho, hit, hc⟩
      subst ho
      simp only [uncurry_apply_pair]
      split
      · -- a zero digit is skipped
        rename_i hz
        simp only [WP.spec_ok]
        have hz' : of short it.count.val = 0 := by rw [hmv, hz]; rfl
        refine ⟨⟨by rw [hit]; exact h1, by rw [hit, hc, ← h2], by simp only; omega, h4,
          fun i hi => h5 i (by simp only at hi; omega), ?_⟩, by omega⟩
        simp only
        rw [hc, ← Nat.add_assoc, sum_succ, sum_succ, h5 _ le_rfl, hz', h6]; ring
      · step as ⟨i1, hi1⟩
        step as ⟨s, back, hs, hsl, hb⟩
        have hsl' : s.length = long.length := by scalar_tac
        have hl := mul_limb_add_spec s long m hsl'.ge
        step with hl as ⟨carry, s1, hs1, _, hsum⟩
        step as ⟨i3, hi3⟩
        rw [hb]
        step as ⟨s2, hs2⟩
        -- The words of the three slices: `s` is the window of `r` at `j`, and `s2` has `s1` and the carry there.
        have hLen : long.len.val = long.length := by simp
        rw [hLen] at hi1 hi3
        have ws : ∀ i < long.length, of s i = of r (it.count.val + i) := by
          intro i hi
          unfold of; rw [hs, List.getElem!_slice _ _ _ _ ⟨by simp only [Slice.length] at *; omega, by omega⟩]
        have hi3r : i3.val < (r.setSlice! it.count.val s1.val).length := by rw [Slice.setSlice!_length]; omega
        have w0 : ∀ i < it.count.val, of s2 i = of r i := by
          intro i hi
          rw [hs2, of_set _ _ _ hi3r, ite_eq_right (by omega)]
          unfold of; rw [Slice.setSlice!_val, List.getElem!_setSlice!_prefix _ _ _ _ hi]
        have w1 : ∀ i < long.length, of s2 (it.count.val + i) = of s1 i := by
          intro i hi
          rw [hs2, of_set _ _ _ hi3r, ite_eq_right (by omega)]
          unfold of
          rw [Slice.setSlice!_val, List.getElem!_setSlice!_middle _ _ _ _
            ⟨by omega, by simp only [Slice.length] at *; omega, by simp only [Slice.length] at *; omega⟩,
            Nat.add_sub_cancel_left]
        have w2 : of s2 (it.count.val + long.length) = carry.val := by
          rw [hs2, of_set _ _ _ hi3r, ite_eq_left hi3.symm]
        have w3 : ∀ i > it.count.val + long.length, of s2 i = of r i := by
          intro i hi
          rw [hs2, of_set _ _ _ hi3r, ite_eq_right (by omega)]
          unfold of
          rw [Slice.setSlice!_val, List.getElem!_setSlice!_suffix _ _ _ _ (by simp only [Slice.length] at *; omega)]
        refine ⟨⟨by rw [hit]; exact h1, by rw [hit, hc, ← h2], by simp only; omega, ?_, ?_, ?_⟩, by omega⟩
        · simp only [hs2, Slice.set_length, Slice.setSlice!_length, h4]
        · intro i hi
          simp only at hi ⊢
          rw [w3 i (by omega), h5 i (by omega)]
        · simp only
          rw [Nat.add_comm long.length] at h6
          rw [sum_add] at h6
          rw [hc, show long.length + (it.count.val + 1) = (it.count.val + long.length) + 1 by ring, sum_succ, sum_add,
            sum_congr w0, sum_congr w1, w2, sum_succ, hmv, Nat.mul_add, pow_add]
          rw [sum_congr ws] at hsum
          generalize 2^(32*it.count.val) = P at h6 ⊢
          calc _ = sum (of r) it.count.val + (sum (of s1) long.length + carry.val * 2^(32*long.length)) * P := by ring
            _ = (sum (of r) it.count.val + sum (fun i => of r (it.count.val + i)) long.length * P)
                  + val long * m.val * P := by rw [hsum]; ring
            _ = _ := by rw [h6]; ring
    · have hn := core.iter.adapters.enumerate.IteratorEnumerate.next_none_spec
        (core.iter.traits.iterator.IteratorSliceIter U32) it it.iter (iter_end it.iter (by rw [h1]; omega))
      step with hn as ⟨o, it', ho, hit, hc⟩
      subst ho
      simp only [WP.spec_ok]
      have e : it.count.val = short.length := by omega
      rw [e] at h6
      exact ⟨by omega, by rw [val_eq r, h4, h6, ← val_eq]⟩
  · refine ⟨rfl, by simp, by simp, hlen, fun i _ => h0 i, ?_⟩
    simp [sum, h0]

/-- **S4a.** When `out.len() = a.len() + b.len()`, `mul_basecase_into out a b` returns (no overflow, no panic, the
debug assertion holds) and leaves `val a · val b` in `out`, whatever `out` held before. -/
theorem mul_basecase_into_spec (out a b : Slice U32) (h : out.length = a.length + b.length) :
    nat.mul.mul_basecase_into out a b ⦃ r => r.length = out.length ∧ val r = val a * val b ⦄ := by
  unfold nat.mul.mul_basecase_into
  step as ⟨rv, hrv⟩
  step
  step as ⟨out1, ho, ho'⟩
  have h0 : ∀ i, of out1 i = 0 := by
    intro i
    unfold of
    rw [ho']
    by_cases hi : i < out.length
    · rw [List.getElem!_replicate _ hi]; rfl
    · rw [List.getElem!_default _ _ (by simpa using hi)]; rfl
  split
  · simp only [bind_ok, uncurry_apply_pair, core.slice.Slice.iter,
      core.iter.traits.iterator.Iterator.enumerate.trait_default, core.iter.traits.iterator.Iterator.enumerate.default]
    refine WP.spec_mono (outer_spec a b out1 (by omega) (by scalar_tac) h0) ?_
    rintro r ⟨h1, h2⟩
    exact ⟨by omega, h2⟩
  · simp only [bind_ok, uncurry_apply_pair, core.slice.Slice.iter,
      core.iter.traits.iterator.Iterator.enumerate.trait_default, core.iter.traits.iterator.Iterator.enumerate.default]
    refine WP.spec_mono (outer_spec b a out1 (by omega) (by scalar_tac) h0) ?_
    rintro r ⟨h1, h2⟩
    exact ⟨by omega, by rw [h2, mul_comm]⟩
end Mul32
