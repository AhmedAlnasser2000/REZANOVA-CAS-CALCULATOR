-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- `rezanova-bigint`'s whole division of digits, with 64-bit digits (`crates/rezanova-bigint/src/nat/div.rs`; step B2): Algorithm D
with its shifts, the choice of the method, and the zero digits at the bottom of the divisor. The recursive method for long numbers
(Burnikel and Ziegler) is assumed to be exact (`Recursive`). The third method (Newton) is never chosen. -/
import Aeneas
import Mathlib.Tactic
import Proofs.DivSmall64
import Proofs.Knuth64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits Nat64

set_option maxRecDepth 4096

namespace DivWhole64

-- <digit size>
local notation "BITS" => 64
local notation "ZERO" => 0#u64
local notation "leadingZeros" => core.num.U64.leading_zeros
-- </digit size>

/-- What a division of digits gives: the quotient and the remainder, both without zero digits on top. -/
def Divided (a b : ℕ) (r : alloc.vec.Vec Digit × alloc.vec.Vec Digit) : Prop :=
  Clean r.1.val ∧ Clean r.2.val ∧ num r.1.val = a / b ∧ num r.2.val = a % b

/-- The quotient, and whether something is left. -/
def Halved (a b : ℕ) (r : alloc.vec.Vec Digit × Bool) : Prop :=
  Clean r.1.val ∧ num r.1.val = a / b ∧ r.2 = decide (a % b ≠ 0)

theorem divided_of {a b q r : ℕ} (h : q * b + r = a) (hr : r < b) : q = a / b ∧ r = a % b := by
  have hb : 0 < b := by omega
  constructor
  · rw [← h, Nat.add_comm, Nat.add_mul_div_right _ _ hb, Nat.div_eq_of_lt hr, Nat.zero_add]
  · rw [← h, Nat.mul_comm, Nat.mul_add_mod, Nat.mod_eq_of_lt hr]

/-! ### Algorithm D -/

/-- A number without zero digits on top has at least as many digits' worth. -/
theorem clean_ge {l : List Digit} (hc : Clean l) {n : ℕ} (hl : l.length = n + 1) :
    2^(BITS * n) * (l[n]'(by omega)).val ≤ num l ∧ (l[n]'(by omega)).val ≠ 0 := by
  have hne : l ≠ [] := by intro h; rw [h] at hl; simp at hl
  have ht : l.getLast hne = l[n]'(by omega) := by rw [List.getLast_eq_getElem]; congr 1; omega
  refine ⟨?_, by rw [← ht]; exact hc hne⟩
  conv_rhs => rw [show l = l.take (n + 1) by rw [List.take_of_length_le (by omega)]]
  rw [num_take_succ, dite_eq_left (by omega), width]; omega

/-- **`knuth_parts`:** the quotient, and the working number with the remainder shifted by s bits. -/
theorem knuth_parts_spec (a b : Slice Digit) (hb : Clean b.val) (hb2 : 2 ≤ b.length) (hab : b.length ≤ a.length) (hm : a.length + 2 ≤ Usize.max) :
    rezanova_bigint.nat.div.knuth_parts a b ⦃ r => Clean r.1.val ∧ num r.1.val = num a.val / num b.val ∧ r.2.2.val < BITS ∧
      r.2.1.length = a.length + 1 ∧ num (r.2.1.val.take b.length) = num a.val % num b.val * 2^r.2.2.val ⦄ := by
  obtain ⟨n, hn⟩ : ∃ n, b.length = n + 2 := ⟨b.length - 2, by omega⟩
  have hla : a.val.length = a.length := rfl
  have hlb : b.val.length = n + 2 := hn
  have hbl : b.len.val = n + 2 := by scalar_tac
  have hal : a.len.val = a.length := by scalar_tac
  obtain ⟨t1, t2⟩ := clean_ge hb hlb
  unfold rezanova_bigint.nat.div.knuth_parts
  dsimp only
  step as ⟨i, hi⟩
  step as ⟨top, htop⟩
  have htop : top = b.val[n+1] := by rw [htop]; congr 1; omega
  rw [← htop] at t1 t2
  obtain ⟨n1, n2, n3⟩ := DivParts64.normalized t2
  obtain ⟨s, hs⟩ : ∃ s, s = leadingZeros top := ⟨_, rfl⟩
  rw [show zeros_above top = s from hs.symm] at n1 n2 n3
  simp only [lift, bind_ok, ← hs, alloc.vec.Vec.deref_mut]
  have hP : 0 < 2^s.val := by positivity
  -- The shifted divisor fits its digits.
  have hlow : num (b.val.take (n+1)) < 2^(BITS * (n+1)) := by
    have := num_lt (b.val.take (n+1)); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
  have hsplit : num b.val = num (b.val.take (n+1)) + 2^(BITS * (n+1)) * top.val := by
    conv_lhs => rw [show b.val = b.val.take (n + 1 + 1) by rw [List.take_of_length_le (by omega)]]
    rw [num_take_succ, dite_eq_left (by omega), width, htop]
  have hbfit : num b.val * 2^s.val < 2^(BITS * b.length) := by
    -- The top digit has room for s more bits, and so has the whole number.
    obtain ⟨c, hc⟩ : ∃ c, 2^BITS = c * 2^s.val := ⟨2^(BITS - s.val), by rw [← pow_add]; congr 1; omega⟩
    have h1 : top.val + 1 ≤ c := Nat.lt_of_mul_lt_mul_right (a := 2^s.val) (by rw [← hc]; exact n3)
    rw [hn, show BITS * (n + 2) = BITS * (n + 1) + BITS by ring, pow_add, hc, ← Nat.mul_assoc]
    apply Nat.mul_lt_mul_of_pos_right _ hP
    calc num b.val < 2^(BITS * (n+1)) + 2^(BITS * (n+1)) * top.val := by omega
      _ = 2^(BITS * (n+1)) * (top.val + 1) := by ring
      _ ≤ _ := Nat.mul_le_mul_left _ h1
  step with (DivParts64.shl_small_spec b s 0#usize n1 (by simp) (by omega) (fun _ => hbfit)) as ⟨d, d1, d2⟩
  step with (DivParts64.shl_small_spec a s 1#usize n1 (by simp) (by omega) (by simp)) as ⟨u, u1, u2⟩
  step as ⟨i3, hi3⟩
  step as ⟨i4, hi4⟩
  step as ⟨q, hq, hql⟩
  have d2 : (alloc.vec.Vec.deref d).val.length = n + 2 := by rw [deref_val]; show d.length = _; rw [d2, hn]
  have u2 : u.slice.val.length = a.length + 1 := by show u.length = _; rw [u2]
  have hql : q.slice.val.length = a.length - (n + 2) + 1 := by show q.length = _; rw [hql]; omega
  have d1 : num (alloc.vec.Vec.deref d).val = num b.val * 2^s.val := by rw [deref_val]; exact d1
  have u1 : num u.slice.val = num a.val * 2^s.val := u1
  have hdtop : 2^(BITS-1) ≤ ((alloc.vec.Vec.deref d).val[n+1]'(by omega)).val := by
    have h1 := Div64.split_two (alloc.vec.Vec.deref d).val d2
    have h2 : num ((alloc.vec.Vec.deref d).val.take n) < 2^(BITS * n) := by
      have := num_lt ((alloc.vec.Vec.deref d).val.take n); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
    have h3 : ((alloc.vec.Vec.deref d).val[n]'(by omega)).val < 2^BITS := ((alloc.vec.Vec.deref d).val[n]'(by omega)).hBounds
    generalize ((alloc.vec.Vec.deref d).val[n+1]'(by omega)).val = x at h1 ⊢
    generalize ((alloc.vec.Vec.deref d).val[n]'(by omega)).val = y at h1 h3
    generalize num ((alloc.vec.Vec.deref d).val.take n) = z at h1 h2
    have h4 : 2^(BITS * (n+1)) * 2^(BITS-1) ≤ num (alloc.vec.Vec.deref d).val := by
      rw [d1]
      calc _ ≤ 2^(BITS * (n+1)) * (top.val * 2^s.val) := Nat.mul_le_mul_left _ n2
        _ = 2^(BITS * (n+1)) * top.val * 2^s.val := by ring
        _ ≤ _ := Nat.mul_le_mul_right _ t1
    have h5 : num (alloc.vec.Vec.deref d).val < 2^(BITS * (n+1)) * (x + 1) := by
      rw [h1, show BITS * (n+1) = BITS * n + BITS by ring, pow_add]
      have h6 : (y + 1) * 2^(BITS * n) ≤ 2^BITS * 2^(BITS * n) := Nat.mul_le_mul_right _ h3
      calc _ < (x * 2^BITS + y) * 2^(BITS * n) + 2^(BITS * n) := by omega
        _ = x * 2^BITS * 2^(BITS * n) + (y + 1) * 2^(BITS * n) := by ring
        _ ≤ x * 2^BITS * 2^(BITS * n) + 2^BITS * 2^(BITS * n) := Nat.add_le_add_left h6 _
        _ = _ := by ring
    have := Nat.lt_of_mul_lt_mul_left (h4.trans_lt h5); omega
  have hpart : num (u.slice.val.drop q.slice.val.length) < num (alloc.vec.Vec.deref d).val := by
    have h1 : num a.val < 2^(BITS * a.length) := num_lt a.val
    rw [num_drop, width, u1, d1, hql, Nat.div_lt_iff_lt_mul (by positivity)]
    calc num a.val * 2^s.val < 2^(BITS * a.length) * 2^s.val := Nat.mul_lt_mul_of_pos_right h1 hP
      _ = 2^(BITS * (n+1)) * 2^s.val * 2^(BITS * (a.length - (n + 2) + 1)) := by rw [← pow_add, ← pow_add, ← pow_add]; congr 1; omega
      _ ≤ _ := by
        apply Nat.mul_le_mul_right; apply Nat.mul_le_mul_right
        exact (Nat.le_mul_of_pos_right _ (by omega)).trans t1
  step with (Div64.knuth_digits_spec u.slice (alloc.vec.Vec.deref d) q.slice d2 hdtop (by omega) (by omega) hpart) as ⟨u', q', k1, k2, k3, k4⟩
  step with (trim_spec { slice := q' }) as ⟨q2, m1, m2, m3⟩
  have m1 : num q2.val = num q'.val := m1
  -- Without the shift again.
  rw [d1] at k3 k4; rw [u1] at k3
  obtain ⟨c, hc⟩ : 2^s.val ∣ num u'.val := by
    have e1 : 2^s.val ∣ num a.val * 2^s.val := Dvd.intro_left _ rfl
    have e2 : 2^s.val ∣ num q'.val * (num b.val * 2^s.val) := by rw [← Nat.mul_assoc]; exact Dvd.intro_left _ rfl
    rw [← k3] at e1; exact (Nat.dvd_add_right e2).mp e1
  have e1 : num q'.val * num b.val + c = num a.val := by
    apply Nat.eq_of_mul_eq_mul_right hP; rw [← k3, hc]; ring
  have e2 : c < num b.val := by
    apply Nat.lt_of_mul_lt_mul_right (a := 2^s.val); rw [Nat.mul_comm c, ← hc]; exact k4
  obtain ⟨g1, g2⟩ := divided_of e1 e2
  refine ⟨m2, by rw [m1, g1], n1, by show u'.val.length = _; rw [k1, u2], ?_⟩
  show num (u'.val.take b.length) = _
  rw [num_take, width, Nat.mod_eq_of_lt, hc, g2, Nat.mul_comm]
  exact k4.trans hbfit

/-- The lowest digits of a stored number. -/
theorem low_part (u : alloc.vec.Vec Digit) (n : Usize) (h : n.val ≤ u.length) :
    alloc.vec.Vec.index (core.slice.index.SliceIndexRangeToUsizeSlice Digit) u { «end» := n } ⦃ r => r.val = u.val.take n.val ⦄ := by
  step as ⟨r, hr⟩
  rw [hr]; simp [List.slice]

/-- **`knuth`:** quotient and remainder. -/
theorem knuth_spec (a b : Slice Digit) (hb : Clean b.val) (hb2 : 2 ≤ b.length) (hab : b.length ≤ a.length) (hm : a.length + 2 ≤ Usize.max) :
    rezanova_bigint.nat.div.knuth a b ⦃ r => Divided (num a.val) (num b.val) r ⦄ := by
  have hbl : b.len.val = b.length := by scalar_tac
  unfold rezanova_bigint.nat.div.knuth
  step with (knuth_parts_spec a b hb hb2 hab hm) as ⟨q, u, s, h1, h2, h3, h4, h5⟩
  step with (low_part u b.len (by omega)) as ⟨w, hw⟩
  rw [hbl] at hw
  simp only [lift, bind_ok]
  have hwl : w.length ≤ b.length := by show w.val.length ≤ _; rw [hw, List.length_take]; omega
  step with (shr_spec w _ (by omega)) as ⟨r, k1, k2, k3⟩
  step with (trim_spec r) as ⟨r1, m1, m2, m3⟩
  refine ⟨h1, m2, h2, ?_⟩
  show num r1.val = _
  rw [m1, k1, hw, h5, core.convert.num.FromU64U32.from_val_eq, Nat.mul_div_cancel _ (by positivity)]

/-- A number without zero digits on top is empty exactly when it is 0. -/
theorem nothing_left (w : Slice Digit) (hc : Clean w.val) : core.slice.Slice.is_empty w ⦃ e => e = decide (num w.val = 0) ⦄ := by
  apply WP.spec_mono (core.slice.Slice.is_empty_spec w)
  intro e he
  rw [Bool.eq_iff_iff, he, decide_eq_true_iff, clean_num_zero hc]; exact List.length_eq_zero_iff

/-- **`knuth_left`:** the quotient, and whether something is left. -/
theorem knuth_left_spec (a b : Slice Digit) (hb : Clean b.val) (hb2 : 2 ≤ b.length) (hab : b.length ≤ a.length) (hm : a.length + 2 ≤ Usize.max) :
    rezanova_bigint.nat.div.knuth_left a b ⦃ r => Halved (num a.val) (num b.val) r ⦄ := by
  have hbl : b.len.val = b.length := by scalar_tac
  unfold rezanova_bigint.nat.div.knuth_left
  step with (knuth_parts_spec a b hb hb2 hab hm) as ⟨q, u, s, h1, h2, h3, h4, h5⟩
  step with (low_part u b.len (by omega)) as ⟨w, hw⟩
  rw [hbl] at hw
  step with (DivParts64.trimmed_spec w) as ⟨t, k1, k2, k3⟩
  step with (nothing_left t k2) as ⟨e, he⟩
  refine ⟨h1, h2, ?_⟩
  rw [he, k1, hw, h5]
  simp

/-! ### The choice of the method -/

/-- What stays assumed: the recursive method for long numbers divides exactly. -/
def Recursive : Prop := ∀ (a b : Slice Digit) (force : Bool), Clean a.val → Clean b.val → 2 ≤ b.length → num b.val ≤ num a.val →
  a.length + 2 ≤ Usize.max → rezanova_bigint.nat.bz.div_rem a b force ⦃ r => Divided (num a.val) (num b.val) r ⦄

/-- The divisor or the quotient is so short that the recursive method is not chosen. -/
def Short (an bn : ℕ) : Prop := min bn (an - bn + 1) < rezanova_bigint.nat.thresholds.set.DIV_BZ.val

/-- A division that is proved: a short one, or any if the recursive method is exact. -/
def Covered (short : Prop) : Prop := short ∨ Recursive

theorem saturated (a b : Usize) : (core.num.Usize.saturating_sub a b).val = a.val - b.val := by
  have := a.hBounds
  simp only [core.num.Usize.saturating_sub, UScalar.saturating_sub, UScalar.val, BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by unfold UScalar.val at this; omega)

/-- **`choose_div`:** the basic method for a short division, otherwise the recursive one, and never the third. -/
theorem choose_div_spec (an bn : Usize) (h : an.val + 2 ≤ Usize.max) (hle : bn.val ≤ an.val) :
    rezanova_bigint.nat.div.choose_div an bn ⦃ t => t = .Knuth ∨ (t = .BurnikelZiegler ∧ ¬ Short an.val bn.val) ⦄ := by
  unfold rezanova_bigint.nat.div.choose_div Short
  simp only [lift, bind_ok]
  have h1 := saturated an bn
  generalize core.num.Usize.saturating_sub an bn = i at h1 ⊢
  step as ⟨i1, hi1⟩
  have h2 : (core.cmp.impls.OrdUsize.min bn i1).val = min bn.val (an.val - bn.val + 1) := by
    simp [core.cmp.impls.OrdUsize.min]; split <;> omega
  generalize core.cmp.impls.OrdUsize.min bn i1 = size at h2 ⊢
  split
  · rw [WP.spec_ok]; exact Or.inl rfl
  · next h3 =>
    have h3 : ¬ size.val < rezanova_bigint.nat.thresholds.set.DIV_BZ.val := fun h => h3 ((UScalar.lt_equiv _ _).mpr h)
    have never : rezanova_bigint.nat.thresholds.set.DIV_NEWTON.val = Usize.max := by
      unfold rezanova_bigint.nat.thresholds.set.DIV_NEWTON rezanova_bigint.nat.thresholds.NEVER; scalar_tac
    split
    · next h4 => have h4 := (UScalar.le_equiv _ _).mp h4; omega
    · rw [WP.spec_ok]; exact Or.inr ⟨rfl, by rw [← h2]; exact h3⟩

/-- `cmp` as the code uses it: is a below b? -/
theorem less (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) : ∃ o, rezanova_bigint.nat.cmp a b = ok o ∧
    ((num a.val < num b.val ∧ o = .lt) ∨ (num b.val ≤ num a.val ∧ (o = .eq ∨ o = .gt))) := by
  obtain ⟨o, h1, h2⟩ := of_spec (cmp_spec a b ha hb)
  refine ⟨o, h1, ?_⟩
  rcases lt_trichotomy (num a.val) (num b.val) with h | h | h
  · exact Or.inl ⟨h, by rw [h2, Nat.compare_eq_lt.mpr h]⟩
  · exact Or.inr ⟨h.ge, Or.inl (by rw [h2, Nat.compare_eq_eq.mpr h])⟩
  · exact Or.inr ⟨h.le, Or.inr (by rw [h2, Nat.compare_eq_gt.mpr h])⟩

/-- From b ≤ a: the lengths, and b is not empty when it is not 0. -/
theorem length_le {a b : List Digit} (h : num b ≤ num a) (hb : Clean b) : b.length ≤ a.length := by
  by_contra hc
  exact absurd (num_lt_of_length hb (not_le.mp hc)) (not_lt.mpr h)

theorem small_divided {a b : ℕ} {v e : alloc.vec.Vec Digit} (h : a < b) (he : e.val = []) (hv : num v.val = a) (hc : Clean v.val) : Divided a b (e, v) := by
  refine ⟨by show Clean e.val; rw [he]; exact clean_nil, hc, ?_, ?_⟩
  · show num e.val = _; rw [he, Nat.div_eq_of_lt h]; rfl
  · show num v.val = _; rw [hv, Nat.mod_eq_of_lt h]

theorem knuth_or_small_spec (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (h0 : num b.val ≠ 0) (hm : a.length + 2 ≤ Usize.max) :
    rezanova_bigint.nat.div.knuth_or_small a b ⦃ r => Divided (num a.val) (num b.val) r ⦄ := by
  have hbl : b.len.val = b.length := by scalar_tac
  obtain ⟨o, h1, h2⟩ := less a b ha hb
  unfold rezanova_bigint.nat.div.knuth_or_small
  rw [h1, bind_ok]
  rcases h2 with ⟨hlt, rfl⟩ | ⟨hge, rfl | rfl⟩ <;> simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
  · step as ⟨v, hv⟩
    exact small_divided hlt (by simp) (by rw [hv]; rfl) (by rw [hv] at ha; exact ha)
  all_goals
    have hle := length_le hge hb
    have hb1 : b.length ≠ 0 := fun h => h0 (by rw [List.length_eq_zero_iff.mp h]; rfl)
    split
    · next h =>
      have h : b.val.length = 1 := by show b.length = 1; rw [← hbl, h]; rfl
      step as ⟨d, hd⟩
      have hbd : num b.val = d.val := by
        rw [hd]; obtain ⟨x, hx⟩ := List.length_eq_one_iff.mp h; simp [hx]
      step with (DivSmall64.new_spec d (by rw [← hbd]; exact h0)) as ⟨ld, k1, k2⟩
      step with (DivSmall64.div_rem_spec ld a k2) as ⟨q, r, m1, m2, m3⟩
      rw [k1, ← hbd] at m2 m3
      obtain ⟨g1, g2⟩ := divided_of m2 m3
      split
      · next hr =>
        rw [WP.spec_ok]
        exact ⟨m1, by simp [Clean], g1, by rw [← g2, hr]; simp⟩
      · next hr =>
        step as ⟨v, hv, _⟩
        have hv : v.val = [r] := by rw [hv]; rfl
        refine ⟨m1, ?_, g1, by show num v.val = _; rw [hv, ← g2]; simp⟩
        show Clean v.val
        rw [hv, show [r] = [] ++ [r] from rfl, clean_concat]
        exact fun h => hr (digit_zero.mpr h)
    · next h =>
      have h : b.length ≠ 1 := fun h' => h (UScalar.eq_of_val_eq (by rw [hbl, h']; rfl))
      exact knuth_spec a b hb (by omega) hle hm

theorem div_with_spec (t : rezanova_bigint.nat.div.DivTier) (a b : Slice Digit) (force : Bool) (ha : Clean a.val) (hb : Clean b.val)
    (h0 : num b.val ≠ 0) (hm : a.length + 2 ≤ Usize.max) (ht : t = .Knuth ∨ (t = .BurnikelZiegler ∧ Recursive)) :
    rezanova_bigint.nat.div.div_with t a b force ⦃ r => Divided (num a.val) (num b.val) r ⦄ := by
  have hbl : b.len.val = b.length := by scalar_tac
  obtain ⟨o, h1, h2⟩ := less a b ha hb
  unfold rezanova_bigint.nat.div.div_with
  rw [h1, bind_ok]
  rcases h2 with ⟨hlt, rfl⟩ | ⟨hge, rfl | rfl⟩ <;> simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
  · exact knuth_or_small_spec a b ha hb h0 hm
  all_goals
    have hle := length_le hge hb
    have hb1 : b.length ≠ 0 := fun h => h0 (by rw [List.length_eq_zero_iff.mp h]; rfl)
    split
    · exact knuth_or_small_spec a b ha hb h0 hm
    · next h =>
      have h : b.length ≠ 1 := fun h' => h (UScalar.eq_of_val_eq (by rw [hbl, h']; rfl))
      cases t with
      | Knuth => exact knuth_spec a b hb (by omega) hle hm
      | BurnikelZiegler =>
        rcases ht with ht | ht
        · cases ht
        · exact ht.2 a b force ha hb (by omega) hge hm
      | Newton => rcases ht with ht | ht <;> simp at ht

/-! ### Zero digits at the bottom of the divisor, and the whole division -/

/-- P·a' + l divided by P·b', where l lies below P. -/
theorem scaled {P a' b' l : ℕ} (hl : l < P) (hb : 0 < b') :
    (l + P * a') / (P * b') = a' / b' ∧ (l + P * a') % (P * b') = l + P * (a' % b') := by
  have h1 : a' / b' * (P * b') + (l + P * (a' % b')) = l + P * a' := by
    conv_rhs => rw [← Nat.div_add_mod a' b']
    ring
  have h2 : l + P * (a' % b') < P * b' := by
    have : a' % b' + 1 ≤ b' := Nat.mod_lt _ hb
    calc _ < P + P * (a' % b') := by omega
      _ = P * (a' % b' + 1) := by ring
      _ ≤ _ := Nat.mul_le_mul_left _ this
  obtain ⟨g1, g2⟩ := divided_of h1 h2
  exact ⟨g1.symm, g2.symm⟩

/-- The digits from s on, for a number with digits. -/
theorem clean_drop {l : List Digit} (hc : Clean l) (s : ℕ) : Clean (l.drop s) := by
  intro h
  rw [List.getLast_drop h]; exact hc _

theorem split_digits (l : List Digit) {s : ℕ} (hs : s ≤ l.length) : num l = num (l.take s) + 2^(BITS * s) * num (l.drop s) := by
  conv_lhs => rw [← List.take_append_drop s l, num_append, List.length_take, Nat.min_eq_left hs, width]

theorem short_mono {an bn an' bn' : ℕ} (h : Short an bn) (h1 : bn' ≤ bn) (h2 : an' - bn' ≤ an - bn) : Short an' bn' := by
  unfold Short at *; omega

/-- `div_rem` for a divisor whose lowest digit is not 0. -/
theorem div_rem_odd (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (hm : a.length + 2 ≤ Usize.max)
    (hs : Covered (Short a.length b.length)) (h0 : ∃ h : 0 < b.val.length, b.val[0].val ≠ 0) :
    rezanova_bigint.nat.div.div_rem a b ⦃ r => Divided (num a.val) (num b.val) r ⦄ := by
  have hbl : b.len.val = b.length := by scalar_tac
  have hal : a.len.val = a.length := by scalar_tac
  obtain ⟨hb1, hb2⟩ := h0
  have hb0 : num b.val ≠ 0 := by
    obtain ⟨d, t, e⟩ : ∃ d t, b.val = d :: t := List.exists_cons_of_length_pos hb1
    simp only [e, List.getElem_cons_zero] at hb2
    rw [e, num_cons]; omega
  obtain ⟨o, h1, h2⟩ := less a b ha hb
  unfold rezanova_bigint.nat.div.div_rem
  step as ⟨e, he⟩
  have he : e = false := by rw [← Bool.not_eq_true, he]; show ¬ b.val.length = 0; omega
  simp only [he, Bool.false_eq_true, not_false_eq_true, massert, ↓reduceIte, bind_ok]
  rw [h1, bind_ok]
  rcases h2 with ⟨hlt, rfl⟩ | ⟨hge, rfl | rfl⟩ <;> simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
  · step as ⟨v, hv⟩
    exact small_divided hlt (by simp) (by rw [hv]; rfl) (by rw [hv] at ha; exact ha)
  all_goals
    step with (DivParts64.low_zeros_spec b hb0) as ⟨s, s1, s2, s3, s4, s5⟩
    have hs0 : s.val = 0 := by
      by_contra hc
      have : num (b.val.take 1) = 0 := by
        have e := num_take (b.val.take s.val) 1
        rw [List.take_take, Nat.min_eq_left (by omega), s2, Nat.zero_mod] at e; exact e
      rw [num_take_succ, dite_eq_left hb1] at this; simp at this; exact hb2 this
    have hs0 : s = 0#usize := UScalar.eq_of_val_eq hs0
    simp only [hs0, ↓reduceIte]
    split
    · simp only [bind_ok]; exact div_with_spec _ a b false ha hb hb0 hm (Or.inl rfl)
    · have hle : b.length ≤ a.length := length_le hge hb
      step with (choose_div_spec a.len b.len (by omega) (by omega)) as ⟨t, ht⟩
      rw [hal, hbl] at ht
      exact div_with_spec t a b false ha hb hb0 hm (ht.imp_right fun h => ⟨h.1, Or.resolve_left hs h.2⟩)

/-- **`div_rem` on digits is exact.** For a short divisor or quotient without any assumption. -/
theorem div_rem_spec (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (hb0 : num b.val ≠ 0) (hm : a.length + 2 ≤ Usize.max)
    (hs : Covered (Short a.length b.length)) :
    rezanova_bigint.nat.div.div_rem a b ⦃ r => Divided (num a.val) (num b.val) r ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hlb : b.val.length = b.length := rfl
  by_cases h0 : ∃ h : 0 < b.val.length, b.val[0].val ≠ 0
  · exact div_rem_odd a b ha hb hm hs h0
  have hb1 : 0 < b.val.length := by
    by_contra hc
    exact hb0 (by rw [List.length_eq_zero_iff.mp (by omega : b.val.length = 0)]; rfl)
  obtain ⟨o, h1, h2⟩ := less a b ha hb
  unfold rezanova_bigint.nat.div.div_rem
  step as ⟨e, he⟩
  have he : e = false := by rw [← Bool.not_eq_true, he]; show ¬ b.val.length = 0; omega
  simp only [he, Bool.false_eq_true, not_false_eq_true, massert, ↓reduceIte, bind_ok]
  rw [h1, bind_ok]
  rcases h2 with ⟨hlt, rfl⟩ | ⟨hge, rfl | rfl⟩ <;> simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
  · step as ⟨v, hv⟩
    exact small_divided hlt (by simp) (by rw [hv]; rfl) (by rw [hv] at ha; exact ha)
  all_goals
    have hle := length_le hge hb
    step with (DivParts64.low_zeros_spec b hb0) as ⟨s, s1, s2, s3, s4, s5⟩
    have hs0 : s ≠ 0#usize := fun h => by
      subst h
      exact h0 ⟨hb1, s5⟩
    simp only [hs0, ↓reduceIte]
    step as ⟨a1, a2, a3⟩
    step with (DivParts64.trimmed_spec a1) as ⟨high, t1, t2, t3⟩
    step as ⟨b1, b2, b3⟩
    have hodd : ∃ h : 0 < b1.val.length, b1.val[0].val ≠ 0 := by
      refine ⟨by rw [b2, List.length_drop]; omega, ?_⟩
      simpa [b2] using s5
    have hsh : Covered (Short high.length b1.length) := Or.imp_left (fun h => short_mono h (by omega) (by omega)) hs
    step with (div_rem_odd high b1 t2 (by rw [b2]; exact clean_drop hb _) (by omega) hsh hodd) as ⟨q, r, hd⟩
    obtain ⟨d1, d2, d3, d4⟩ := hd
    have d2 : Clean r.val := d2
    step as ⟨lo, lo1, lo2⟩
    have lo1 : lo.val = a.val.take s.val := by rw [lo1]; simp [List.slice]
    step as ⟨rem, hrem⟩
    have hrem : rem.val = lo.val := by rw [hrem]; rfl
    have hbn : 0 < num b1.val := by rw [b2]; omega
    have hr : num r.val < num b1.val := by rw [show num r.val = _ from d4]; exact Nat.mod_lt _ hbn
    have hrl : r.val.length ≤ b1.length := length_le hr.le d2
    step with (extend_spec CloneDigit clone_digit rem (alloc.vec.Vec.deref r) (by
      show rem.val.length + (alloc.vec.Vec.deref r).val.length ≤ _
      rw [deref_val, hrem, lo1, List.length_take]; omega)) as ⟨rem1, h5⟩
    step with (trim_spec rem1) as ⟨rem2, m1, m2, m3⟩
    have hP : num (a.val.take s.val) < 2^(BITS * s.val) := by
      have := num_lt (a.val.take s.val); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
    have ea := split_digits a.val (s := s.val) (by omega)
    have eb := split_digits b.val (s := s.val) (by omega)
    rw [s2, Nat.zero_add, ← b2] at eb
    rw [← a2, ← t1] at ea
    obtain ⟨g1, g2⟩ := scaled (a' := num high.val) hP hbn
    refine ⟨d1, m2, ?_, ?_⟩
    · rw [ea, eb, g1]; exact d3
    · show num rem2.val = _
      rw [ea, eb, g2, m1, h5, deref_val, num_append, hrem, lo1, List.length_take, Nat.min_eq_left (by omega), width]
      rw [show num r.val = _ from d4]

/-! ### The quotient, and whether something is left -/

theorem halved_of {a b : ℕ} {q r : alloc.vec.Vec Digit} (h : Divided a b (q, r)) {e : Bool} (he : e = decide (num r.val = 0)) : Halved a b (q, !e) := by
  obtain ⟨h1, h2, h3, h4⟩ := h
  have h4 : num r.val = a % b := h4
  exact ⟨h1, h3, by show (!e) = _; rw [he, h4]; simp⟩

theorem vec_empty (r : alloc.vec.Vec Digit) (hc : Clean r.val) : alloc.vec.Vec.is_empty r ⦃ e => e = decide (num r.val = 0) ⦄ := by
  step as ⟨e, he⟩
  rw [Bool.eq_iff_iff, he, decide_eq_true_iff, clean_num_zero hc]; exact List.length_eq_zero_iff

/-- `div_left` for a divisor whose lowest digit is not 0. -/
theorem div_left_odd (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (hm : a.length + 2 ≤ Usize.max)
    (hs : Covered (Short a.length b.length)) (h0 : ∃ h : 0 < b.val.length, b.val[0].val ≠ 0) :
    rezanova_bigint.nat.div.div_left a b ⦃ r => Halved (num a.val) (num b.val) r ⦄ := by
  have hbl : b.len.val = b.length := by scalar_tac
  have hal : a.len.val = a.length := by scalar_tac
  obtain ⟨hb1, hb2⟩ := h0
  have hb0 : num b.val ≠ 0 := by
    obtain ⟨d, t, e⟩ : ∃ d t, b.val = d :: t := List.exists_cons_of_length_pos hb1
    simp only [e, List.getElem_cons_zero] at hb2
    rw [e, num_cons]; omega
  obtain ⟨o, h1, h2⟩ := less a b ha hb
  unfold rezanova_bigint.nat.div.div_left
  step as ⟨e, he⟩
  have he : e = false := by rw [← Bool.not_eq_true, he]; show ¬ b.val.length = 0; omega
  simp only [he, Bool.false_eq_true, not_false_eq_true, massert, ↓reduceIte, bind_ok]
  rw [h1, bind_ok]
  rcases h2 with ⟨hlt, rfl⟩ | ⟨hge, rfl | rfl⟩ <;> simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
  · step with (nothing_left a ha) as ⟨e, he⟩
    refine ⟨by simp [Clean], by simp [Nat.div_eq_of_lt hlt], ?_⟩
    rw [Nat.mod_eq_of_lt hlt, he]; simp
  all_goals
    rw [DivParts64.low_zeros_same]
    step with (DivParts64.low_zeros_spec b hb0) as ⟨s, s1, s2, s3, s4, s5⟩
    have hs0 : s.val = 0 := by
      by_contra hc
      have : num (b.val.take 1) = 0 := by
        have e := num_take (b.val.take s.val) 1
        rw [List.take_take, Nat.min_eq_left (by omega), s2, Nat.zero_mod] at e; exact e
      rw [num_take_succ, dite_eq_left hb1] at this; simp at this; exact hb2 this
    have hs0 : ¬ s > 0#usize := fun h => by have := (UScalar.lt_equiv _ _).mp h; simp at this; omega
    simp only [hs0, ↓reduceIte]
    split
    · next h =>
      have h : b.val.length = 1 := by show b.length = 1; rw [← hbl, h]; rfl
      step as ⟨d, hd⟩
      have hbd : num b.val = d.val := by
        rw [hd]; obtain ⟨x, hx⟩ := List.length_eq_one_iff.mp h; simp [hx]
      step with (DivSmall64.new_spec d (by rw [← hbd]; exact hb0)) as ⟨ld, k1, k2⟩
      step with (DivSmall64.div_rem_spec ld a k2) as ⟨q, r, m1, m2, m3⟩
      rw [k1, ← hbd] at m2 m3
      obtain ⟨g1, g2⟩ := divided_of m2 m3
      refine ⟨m1, g1, ?_⟩
      show (r != ZERO) = _
      rw [← g2, Bool.eq_iff_iff, digit_nonzero, decide_eq_true_iff]
    · next h =>
      have h : b.length ≠ 1 := fun h' => h (UScalar.eq_of_val_eq (by rw [hbl, h']; rfl))
      have hb1 : 0 < b.length := hb1
      have hle : b.length ≤ a.length := length_le hge hb
      step with (choose_div_spec a.len b.len (by omega) (by omega)) as ⟨t, ht⟩
      rw [hal, hbl] at ht
      cases t with
      | Knuth => exact knuth_left_spec a b hb (by omega) hle hm
      | BurnikelZiegler =>
        have hr : Recursive := by
          rcases ht with ht | ht
          · cases ht
          · exact Or.resolve_left hs ht.2
        step with (div_with_spec .BurnikelZiegler a b false ha hb hb0 hm (Or.inr ⟨rfl, hr⟩)) as ⟨q, r, hd⟩
        step with (vec_empty r hd.2.1) as ⟨e, he⟩
        simpa using halved_of hd he
      | Newton => rcases ht with ht | ht <;> simp at ht

/-- **`div_left` on digits is exact.** For a short divisor or quotient without any assumption. -/
theorem div_left_spec (a b : Slice Digit) (ha : Clean a.val) (hb : Clean b.val) (hb0 : num b.val ≠ 0) (hm : a.length + 2 ≤ Usize.max)
    (hs : Covered (Short a.length b.length)) :
    rezanova_bigint.nat.div.div_left a b ⦃ r => Halved (num a.val) (num b.val) r ⦄ := by
  have hla : a.val.length = a.length := rfl
  have hlb : b.val.length = b.length := rfl
  by_cases h0 : ∃ h : 0 < b.val.length, b.val[0].val ≠ 0
  · exact div_left_odd a b ha hb hm hs h0
  have hb1 : 0 < b.val.length := by
    by_contra hc
    exact hb0 (by rw [List.length_eq_zero_iff.mp (by omega : b.val.length = 0)]; rfl)
  obtain ⟨o, h1, h2⟩ := less a b ha hb
  unfold rezanova_bigint.nat.div.div_left
  step as ⟨e, he⟩
  have he : e = false := by rw [← Bool.not_eq_true, he]; show ¬ b.val.length = 0; omega
  simp only [he, Bool.false_eq_true, not_false_eq_true, massert, ↓reduceIte, bind_ok]
  rw [h1, bind_ok]
  rcases h2 with ⟨hlt, rfl⟩ | ⟨hge, rfl | rfl⟩ <;> simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
  · step with (nothing_left a ha) as ⟨e, he⟩
    refine ⟨by simp [Clean], by simp [Nat.div_eq_of_lt hlt], ?_⟩
    rw [Nat.mod_eq_of_lt hlt, he]; simp
  all_goals
    have hle := length_le hge hb
    rw [DivParts64.low_zeros_same]
    step with (DivParts64.low_zeros_spec b hb0) as ⟨s, s1, s2, s3, s4, s5⟩
    have hs0 : s > 0#usize := (UScalar.lt_equiv _ _).mpr (by
      by_contra hc
      have hz : s = 0#usize := UScalar.eq_of_val_eq (by simp at hc ⊢; omega)
      subst hz
      exact h0 ⟨hb1, s5⟩)
    simp only [hs0, ↓reduceIte]
    step as ⟨a1, a2, a3⟩
    step with (DivParts64.trimmed_spec a1) as ⟨high, t1, t2, t3⟩
    step as ⟨b1, b2, b3⟩
    have hodd : ∃ h : 0 < b1.val.length, b1.val[0].val ≠ 0 := by
      refine ⟨by rw [b2, List.length_drop]; omega, ?_⟩
      simpa [b2] using s5
    have hsh : Covered (Short high.length b1.length) := Or.imp_left (fun h => short_mono h (by omega) (by omega)) hs
    step with (div_left_odd high b1 t2 (by rw [b2]; exact clean_drop hb _) (by omega) hsh hodd) as ⟨q, left, hd⟩
    obtain ⟨d1, d2, d3⟩ := hd
    have hbn : 0 < num b1.val := by rw [b2]; omega
    have hP : num (a.val.take s.val) < 2^(BITS * s.val) := by
      have := num_lt (a.val.take s.val); rwa [width, List.length_take, Nat.min_eq_left (by omega)] at this
    have ea := split_digits a.val (s := s.val) (by omega)
    have eb := split_digits b.val (s := s.val) (by omega)
    rw [s2, Nat.zero_add, ← b2] at eb
    rw [← a2, ← t1] at ea
    obtain ⟨g1, g2⟩ := scaled (a' := num high.val) hP hbn
    have d3 : left = decide (num high.val % num b1.val ≠ 0) := d3
    have hPP : 0 < 2^(BITS * s.val) := by positivity
    split
    · next hl =>
      rw [hl] at d3
      have hne : num high.val % num b1.val ≠ 0 := by simpa using d3.symm
      rw [WP.spec_ok]
      refine ⟨d1, by rw [ea, eb, g1]; exact d2, ?_⟩
      show true = _
      rw [ea, eb, g2]; simp; exact Or.inr hne
    · next hl =>
      have hl : left = false := by simpa using hl
      rw [hl] at d3
      have hz : num high.val % num b1.val = 0 := by simpa using d3.symm
      step as ⟨lo, lo1, lo2⟩
      have lo1 : lo.val = a.val.take s.val := by rw [lo1]; simp [List.slice]
      step with (DivParts64.trimmed_spec lo) as ⟨w, k1, k2, k3⟩
      step with (nothing_left w k2) as ⟨e, he⟩
      refine ⟨d1, by rw [ea, eb, g1]; exact d2, ?_⟩
      rw [ea, eb, g2, hz, he, k1, lo1]; simp

end DivWhole64
