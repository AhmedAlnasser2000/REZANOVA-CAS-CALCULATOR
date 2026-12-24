-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s difference of digits with 64-bit digits: `nat::add::sub` (`crates/rezanova-bigint/src/nat/add.rs`;
step B2 of the roadmap). -/
import Aeneas
import Mathlib.Tactic
import Generated.Integer64
import Proofs.Digits
import Proofs.Nat64
import Proofs.Shift64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits

set_option maxRecDepth 4096

namespace Nat64

-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
/-- Subtracting a digit and a borrow of at most 1. -/
theorem sub_borrow_spec (a b c : Digit) (hc : c.val ≤ 1) : rezanova_bigint.limb.sub_borrow a b c ⦃ r =>
    r.1.val + b.val + c.val = a.val + 2^BITS * r.2.val ∧ r.2.val ≤ 1 ⦄ := by
  unfold rezanova_bigint.limb.sub_borrow
  have h1 := core.num.U64.overflowing_sub_eq a b
  have h2 := core.num.U64.overflowing_sub_eq (core.num.U64.overflowing_sub a b).1 c
  have ha := a.hBounds; have hb := b.hBounds
  simp only [digit_size] at h1 h2
  rw [width] at ha hb
  have cv : ∀ x : Bool, (core.convert.num.FromU64Bool.from x).val = if x = true then 1 else 0 := by
    intro x; cases x <;> rfl
  have key : (core.num.U64.overflowing_sub (core.num.U64.overflowing_sub a b).1 c).1.val + b.val + c.val = a.val +
      2^BITS * (core.convert.num.FromU64Bool.from ((core.num.U64.overflowing_sub a b).2 ||
        (core.num.U64.overflowing_sub (core.num.U64.overflowing_sub a b).1 c).2)).val ∧
      (core.convert.num.FromU64Bool.from ((core.num.U64.overflowing_sub a b).2 ||
        (core.num.U64.overflowing_sub (core.num.U64.overflowing_sub a b).1 c).2)).val ≤ 1 := by
    rw [cv]
    generalize core.num.U64.overflowing_sub a b = p at h1 h2 ⊢
    obtain ⟨s1, c1⟩ := p
    dsimp only at h1 h2 ⊢
    generalize core.num.U64.overflowing_sub s1 c = p at h2 ⊢
    obtain ⟨s2, c2⟩ := p
    dsimp only at h2 ⊢
    by_cases g1 : a.val < b.val <;> by_cases g2 : s1.val < c.val
    · rw [ite_eq_left g1] at h1; rw [ite_eq_left g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; exfalso; omega
    · rw [ite_eq_left g1] at h1; rw [ite_eq_right g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_false, ↓reduceIte]; omega
    · rw [ite_eq_right g1] at h1; rw [ite_eq_left g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_true, ↓reduceIte]; omega
    · rw [ite_eq_right g1] at h1; rw [ite_eq_right g2] at h2
      obtain ⟨h1, rfl⟩ := h1; obtain ⟨h2, rfl⟩ := h2; simp only [Bool.or_self, Bool.false_eq_true, ↓reduceIte]; omega
  simp only [lift, bind_ok]
  exact (WP.spec_ok ((core.num.U64.overflowing_sub (core.num.U64.overflowing_sub a b).1 c).1,
    core.convert.num.FromU64Bool.from ((core.num.U64.overflowing_sub a b).2 ||
      (core.num.U64.overflowing_sub (core.num.U64.overflowing_sub a b).1 c).2))).mpr key
-- </digit size>

theorem sub_loop_spec (a b : Slice Digit) (out : alloc.vec.Vec Digit) (h0 : out.val = []) (n : Usize) (hn : n.val = a.length) :
    rezanova_bigint.nat.add.sub_loop { start := 0#usize, «end» := n } a b out ZERO ⦃ r =>
      r.1.length = a.length ∧ r.2.val ≤ 1 ∧
      num r.1.val + num (b.val.take a.length) = num a.val + 2^(BITS * a.length) * r.2.val ⦄ := by
  have hla : a.val.length = a.length := rfl
  unfold rezanova_bigint.nat.add.sub_loop
  apply loop.spec_decr_nat
    (measure := fun x : core.ops.range.Range Usize × alloc.vec.Vec Digit × Digit => a.length - x.1.start.val)
    (inv := fun x => x.1.end = n ∧ x.1.start.val ≤ a.length ∧ x.2.1.length = x.1.start.val ∧ x.2.2.val ≤ 1 ∧
      num x.2.1.val + num (b.val.take x.1.start.val) =
        num (a.val.take x.1.start.val) + 2^(BITS * x.1.start.val) * x.2.2.val)
  · rintro ⟨it, o, c⟩ ⟨h1, h2, h3, h4, h5⟩
    simp only at h1 h2 h3 h4 h5
    unfold rezanova_bigint.nat.add.sub_loop.body
    step as ⟨x, it', g1, g2⟩
    split at g1
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have hol : o.val.length = it.start.val := h3
      step as ⟨u, hu⟩
      have hb : (if it.start < Slice.len b then Slice.index_usize b it.start else ok ZERO : Result Digit) ⦃ v =>
          v.val = if h : it.start.val < b.val.length then (b.val[it.start.val]).val else 0 ⦄ := by
        split
        · next hc =>
          have hc : it.start.val < b.val.length := (UScalar.lt_equiv _ _).mp hc
          step as ⟨v, hv⟩
          rw [dite_eq_left hc, hv]
        · next hc =>
          have hc : ¬ it.start.val < b.val.length := fun h' => hc ((UScalar.lt_equiv _ _).mpr h')
          rw [WP.spec_ok, dite_eq_right hc]; rfl
      step with hb as ⟨v, hv⟩
      step with (sub_borrow_spec u v c h4) as ⟨d, c', hd, hc'⟩
      step as ⟨o', ho'⟩
      have l1 := num_take_succ a.val it.start.val
      have l2 := num_take_succ b.val it.start.val
      rw [dite_eq_left (by omega), ← hu, width] at l1
      rw [← hv, width] at l2
      have hpow : (2:ℕ)^(BITS * (it.start.val + 1)) = 2^(BITS * it.start.val) * 2^BITS := by rw [← pow_add]; congr 1
      refine ⟨by rw [g2, h1], by omega, ?_, hc', ?_, by omega⟩
      · show o'.val.length = _
        rw [ho', List.length_append, hol, g1]; rfl
      · rw [ho', g1, num_append, hol, num_cons, num_nil, width, hpow, l1, l2]
        have e : num o.val + 2^(BITS * it.start.val) * (d.val + 2^BITS * 0) + (num (b.val.take it.start.val) + 2^(BITS * it.start.val) * v.val) +
            2^(BITS * it.start.val) * c.val = num (a.val.take it.start.val) + 2^(BITS * it.start.val) * u.val +
            2^(BITS * it.start.val) * 2^BITS * c'.val + 2^(BITS * it.start.val) * c.val := by
          calc _ = (num o.val + num (b.val.take it.start.val)) + 2^(BITS * it.start.val) * (d.val + v.val + c.val) := by ring
            _ = _ := by rw [h5, hd]; ring
        omega
    · next hlt =>
      obtain ⟨rfl, g1⟩ := g1
      rw [h1, hn] at hlt
      have he : it.start.val = a.length := by omega
      rw [WP.spec_ok]
      rw [he, List.take_of_length_le (le_of_eq hla)] at h5
      exact ⟨by rw [h3, he], h4, h5⟩
  · exact ⟨rfl, by simp, by show out.val.length = _; rw [h0]; rfl, by simp, by simp [h0]⟩

/-- **The difference of digits.** For a ≥ b, both without zero digits on top, `sub a b` returns a − b without zero digits
on top. No panic, and its debug assertions hold. -/
theorem sub_spec (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (hab : num b.val ≤ num a.val) :
    rezanova_bigint.nat.add.sub a b ⦃ r => num r.val = num a.val - num b.val ∧ Clean r.val ∧ r.length ≤ a.length ⦄ := by
  have hlb : b.val.length = b.length := rfl
  have hla : a.val.length = a.length := rfl
  unfold rezanova_bigint.nat.add.sub
  step with (cmp_spec a b ha hb) as ⟨o, ho⟩
  have hle : b.length ≤ a.length := by
    by_contra h
    exact absurd (num_lt_of_length hb (by omega : a.val.length < b.val.length)) (by omega)
  have hno : o ≠ .lt := by
    rw [ho]; intro h
    have := Nat.compare_eq_lt.mp h
    omega
  clear ho
  have rest : (do
      massert (¬ (false = true))
      let (out1, borrow) ← rezanova_bigint.nat.add.sub_loop { start := 0#usize, «end» := Slice.len a } a b
        (alloc.vec.Vec.with_capacity Digit (Slice.len a)) ZERO
      massert (borrow = ZERO)
      rezanova_bigint.nat.trim out1 : Result (alloc.vec.Vec Digit)) ⦃ r =>
        num r.val = num a.val - num b.val ∧ Clean r.val ∧ r.length ≤ a.length ⦄ := by
    step
    have hal : (Slice.len a).val = a.length := by scalar_tac
    step with (sub_loop_spec a b (alloc.vec.Vec.with_capacity Digit (Slice.len a)) rfl (Slice.len a) hal) as ⟨out, c, h1, h2, h3⟩
    rw [List.take_of_length_le (by omega)] at h3
    have hlt := num_lt out.val
    rw [width, show out.val.length = a.length from h1] at hlt
    -- A borrow at the end would mean a < b.
    have hc : c.val = 0 := by
      rcases Nat.eq_zero_or_pos c.val with h | h
      · exact h
      · exfalso
        have : 2^(BITS * a.length) ≤ 2^(BITS * a.length) * c.val := Nat.le_mul_of_pos_right _ h
        omega
    step
    apply WP.spec_mono (trim_spec out)
    rintro r ⟨r1, r2, r3⟩
    rw [hc] at h3
    exact ⟨by rw [r1]; omega, r2, by omega⟩
  cases o
  · exact absurd rfl hno
  · dsimp only; rw [bind_ok]; exact rest
  · dsimp only; rw [bind_ok]; exact rest

end Nat64
