-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The bounds of a ball's binary logarithm (`crates/rezanova-numerics/src/log2.rs`): they are on the right side of every
logarithm in the ball, and at most 2^−places away from the least or the greatest one. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.LogReference
import Proofs.BallSize
import Proofs.BallDecide
import Proofs.Window
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Dyadics Balls Rounding

set_option maxRecDepth 8192

namespace Logs

variable (H : Facts ops)

/-- The rest of a number z when its digit `shift` is taken off. -/
noncomputable def rest (z : dyadic.Dyadic) (shift : ℤ) : ℝ := |((value H z : ℚ) : ℝ)| / 2^shift

/-- What holds between the squarings. -/
structure Going (w : Way) (p : ℕ) (L : ℝ) (i : ℕ) (z : dyadic.Dyadic) (shift D : ℤ) : Prop where
  good : Good H z
  nonzero : H.val z.mant ≠ 0
  bits : bits (H.val z.mant) ≤ p
  low : 1 ≤ rest H z shift
  high : rest H z shift ≤ 2
  small : D.natAbs + 1 ≤ 2^(63 + i)
  tracks : Tracks w p i L (D + Real.logb 2 (rest H z shift))

/-- The rest is |m| · 2^(e − shift), and that exponent is small. -/
theorem Going.exponent {w : Way} {p : ℕ} {L : ℝ} {i : ℕ} {z : dyadic.Dyadic} {shift D : ℤ} (h : Going H w p L i z shift D) :
    -(p : ℤ) ≤ z.exp.val - shift ∧ z.exp.val - shift ≤ 1 := by
  have hv : rest H z shift = |((H.val z.mant : ℤ) : ℝ)| * 2^(z.exp.val - shift) := by
    unfold rest value Num.value
    push_cast
    show |((H.val z.mant : ℤ) : ℝ) * (2:ℝ)^z.exp.val| / 2^shift = _
    rw [abs_mul, abs_of_pos (by positivity : (0:ℝ) < (2:ℝ)^z.exp.val), zpow_sub₀ (by norm_num)]
    ring
  have m1 : (1:ℝ) ≤ |((H.val z.mant : ℤ) : ℝ)| := by
    have : 1 ≤ |H.val z.mant| := Int.one_le_abs h.nonzero
    exact_mod_cast this
  have m2 : |((H.val z.mant : ℤ) : ℝ)| < 2^(p : ℤ) := by
    have h1 := bits_le.mp h.bits
    have : |H.val z.mant| < 2^p := by rw [Int.abs_eq_natAbs]; exact_mod_cast h1
    rw [zpow_natCast]; exact_mod_cast this
  have hg : (0:ℝ) < 2^(z.exp.val - shift) := by positivity
  have h1 := h.low; have h2 := h.high
  rw [hv] at h1 h2
  constructor
  · by_contra hc
    have : (2:ℝ)^(z.exp.val - shift) ≤ 2^(-(p : ℤ)) := zpow_le_zpow_right₀ (by norm_num) (by omega)
    have : |((H.val z.mant : ℤ) : ℝ)| * 2^(z.exp.val - shift) < 1 := by
      calc _ ≤ |((H.val z.mant : ℤ) : ℝ)| * 2^(-(p : ℤ)) := mul_le_mul_of_nonneg_left this (abs_nonneg _)
        _ < 2^(p : ℤ) * 2^(-(p : ℤ)) := mul_lt_mul_of_pos_right m2 (by positivity)
        _ = 1 := by rw [← zpow_add₀ (by norm_num)]; simp
    linarith
  · by_contra hc
    have : (2:ℝ)^(2:ℤ) ≤ 2^(z.exp.val - shift) := zpow_le_zpow_right₀ (by norm_num) (by omega)
    have e : (2:ℝ)^(2:ℤ) = 4 := by norm_num
    rw [e] at this
    nlinarith

/-- The digit after a rounding: whether the number reached 2. -/
theorem digit_spec {z : dyadic.Dyadic} (h0 : H.val z.mant ≠ 0) (h1 : 1 ≤ value H z) (h4 : value H z ≤ 4) {t : I64}
    (ht : t.val = z.exp.val + bits (H.val z.mant)) :
    (if t ≥ 2#i64 then ok 1#i64 else ok 0#i64 : Result I64) ⦃ s => (s.val = 0 ∨ s.val = 1) ∧ 1 ≤ rest H z s.val ∧ rest H z s.val ≤ 2 ⦄ := by
  obtain ⟨b1, b2⟩ := value_between (x := num H z) h0
  change (2:ℚ)^(z.exp.val + bits (H.val z.mant) - 1) ≤ |value H z| at b1
  change |value H z| < (2:ℚ)^(z.exp.val + bits (H.val z.mant)) at b2
  rw [← ht, abs_of_pos (by linarith)] at b1 b2
  have hv : |((value H z : ℚ) : ℝ)| = ((value H z : ℚ) : ℝ) := abs_of_pos (by exact_mod_cast (by linarith : (0:ℚ) < value H z))
  have r1 : (1:ℝ) ≤ ((value H z : ℚ) : ℝ) := by exact_mod_cast h1
  have r4 : ((value H z : ℚ) : ℝ) ≤ 4 := by exact_mod_cast h4
  unfold rest
  rw [hv]
  split
  · next h =>
    have h : 2 ≤ t.val := (IScalar.le_equiv _ _).mp h
    have : (2:ℚ)^(1:ℤ) ≤ 2^(t.val - 1) := zpow_le_zpow_right₀ (by norm_num) (by omega)
    have h2 : (2:ℚ) ≤ value H z := by rw [zpow_one] at this; linarith
    have r2 : (2:ℝ) ≤ ((value H z : ℚ) : ℝ) := by exact_mod_cast h2
    rw [WP.spec_ok]
    refine ⟨Or.inr rfl, ?_, ?_⟩
    · show 1 ≤ _ / (2:ℝ)^(1:ℤ); rw [zpow_one]; linarith
    · show _ / (2:ℝ)^(1:ℤ) ≤ 2; rw [zpow_one]; linarith
  · next h =>
    have h : ¬ 2 ≤ t.val := fun h' => h ((IScalar.le_equiv _ _).mpr h')
    have : (2:ℚ)^t.val ≤ 2^(1:ℤ) := zpow_le_zpow_right₀ (by norm_num) (by omega)
    have h2 : value H z < 2 := by rw [zpow_one] at this; linarith
    have r2 : ((value H z : ℚ) : ℝ) < 2 := by exact_mod_cast h2
    rw [WP.spec_ok]
    refine ⟨Or.inl rfl, ?_, ?_⟩
    · show 1 ≤ _ / (2:ℝ)^(0:ℤ); rw [zpow_zero, div_one]; exact r1
    · show _ / (2:ℝ)^(0:ℤ) ≤ 2; rw [zpow_zero, div_one]; exact r2.le

theorem log_rest {z : dyadic.Dyadic} (hv : value H z ≠ 0) (shift : ℤ) : Real.logb 2 (rest H z shift) = Real.logb 2 |((value H z : ℚ) : ℝ)| - shift := by
  unfold rest
  have hp : |((value H z : ℚ) : ℝ)| ≠ 0 := abs_ne_zero.mpr (by exact_mod_cast hv)
  have h2 : Real.logb 2 ((2:ℝ)^shift) = shift := by rw [← Real.rpow_intCast]; exact Real.logb_rpow (by norm_num) (by norm_num)
  rw [Real.logb_div hp (by positivity), h2]

theorem value_nonzero {z : dyadic.Dyadic} (h : H.val z.mant ≠ 0) : value H z ≠ 0 := mt (value_zero_iff (num H z)).mp h

/-- The bits of a rounded number. -/
theorem rounded_bits {w : Way} {p : ℕ} (hp : 1 ≤ p) {q : ℚ} {z : dyadic.Dyadic} (hz : Good H z) (h : IsRnd w p q (value H z)) (h0 : H.val z.mant ≠ 0) :
    bits (H.val z.mant) ≤ p :=
  Short.bits_le hp (hz.odd h0) (e := z.exp.val) (h.short hp)

/-- **One squaring** gives the next digit. -/
theorem step_spec {w : round.Way} (hw : way w ≠ .near) {places p : U64} (hp : p.val = places.val + 6) (hpl : places.val ≤ 1024) {L : ℝ} {i : U64} (hi : i.val ≤ places.val)
    {z : dyadic.Dyadic} {shift : I64} {digits : Big} (hd : H.fine digits) (h : Going H (way w) p.val L i.val z shift.val (H.val digits)) :
    log2.log2_loop.body places w p z shift digits i ⦃ r => ∃ (z1 : dyadic.Dyadic) (s1 : I64) (d1 : Big) (i1 : U64), r = .cont (z1, s1, d1, i1) ∧
      i1.val = i.val + 1 ∧ H.fine d1 ∧ Going H (way w) p.val L (i.val + 1) z1 s1.val (H.val d1) ⦄ := by
  unfold log2.log2_loop.body dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  rw [ite_eq_left ((UScalar.le_equiv _ _).mpr hi)]
  simp only [bind_ok]
  obtain ⟨e1, e2⟩ := h.exponent H
  have hbz := h.bits
  have hsmall := h.small
  set m := H.val z.mant with hm
  step with (mul_big_spec H h.good.fine h.good.fine (by rw [← hm]; omega)) as ⟨sq, hsq, hsv⟩
  rw [← hm] at hsv
  step as ⟨i2, hi2⟩
  step as ⟨i3, hi3⟩
  have hi3 : i3.val = 2 * (z.exp.val - shift.val) := by omega
  -- The square, as a number from 1 to 4.
  set q : ℚ := (H.val sq : ℚ) * 2^i3.val with hq
  have hqr : ((q : ℚ) : ℝ) = rest H z shift.val * rest H z shift.val := by
    have hv : rest H z shift.val = |(m : ℝ)| * 2^(z.exp.val - shift.val) := by
      unfold rest value Num.value
      push_cast
      show |((H.val z.mant : ℤ) : ℝ) * (2:ℝ)^z.exp.val| / 2^shift.val = _
      rw [abs_mul, abs_of_pos (by positivity : (0:ℝ) < (2:ℝ)^z.exp.val), zpow_sub₀ (by norm_num)]
      ring
    rw [hv, hq, hsv, hi3, two_mul, zpow_add₀ (by norm_num)]
    push_cast
    have : (m : ℝ) * m = |(m : ℝ)| * |(m : ℝ)| := (abs_mul_abs_self _).symm
    rw [this]; ring
  have r1 := h.low; have r2 := h.high
  have q1 : 1 ≤ q := by
    have : (1:ℝ) ≤ q := by rw [hqr]; nlinarith
    exact_mod_cast this
  have q4 : q ≤ 4 := by
    have : (q:ℝ) ≤ 4 := by rw [hqr]; nlinarith
    exact_mod_cast this
  have q0 : q ≠ 0 := by linarith
  have hbsq : bits (H.val sq) ≤ 2 * p.val := by rw [hsv]; have := bits_mul_le m m; omega
  obtain ⟨⟨z1, ex⟩, hz1, g1, g2, _⟩ := of_spec (round_spec H hsq (by omega) (e := i3) (p := p) ⟨by omega, by omega⟩ (fun _ => by omega) w)
  change Good H z1 at g1; change IsRnd (way w) p.val q (value H z1) at g2
  rw [hz1, bind_ok]
  obtain ⟨v1, v4⟩ := round_keeps (by omega) g2 q1 q4
  have m0 : H.val z1.mant ≠ 0 := fun h' => by have := value_zero H h'; linarith
  step with (Dyadics.top_spec H g1) as ⟨t, ht⟩
  step with (digit_spec H m0 v1 v4 ht) as ⟨s1, hs1, w1, w2⟩
  have hbd : bits (H.val digits) ≤ 63 + i.val := bits_le.mpr (by omega)
  step with (shl_spec H hd (k := 1#u64) (by simp; omega)) as ⟨a, ha, hav⟩
  obtain ⟨(b : Big), hb, hbf, hbv⟩ := H.from_i64 s1
  rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from s1 = ok b from hb, bind_ok]
  have hav : H.val a = 2 * H.val digits := by rw [hav]; simp; ring
  have hsz : (2 * H.val digits).natAbs + 1 + 1 ≤ 2^(63 + (i.val + 1)) := by
    rw [Int.natAbs_mul, show 63 + (i.val + 1) = (63 + i.val) + 1 by ring, pow_succ]; simp; omega
  have hba : bits (H.val a) ≤ 2^30 := by
    have : bits (H.val a) ≤ 63 + (i.val + 1) := bits_le.mpr (by rw [hav]; omega)
    omega
  have hbb : bits (H.val b) ≤ 2^30 := by
    have : bits (H.val b) ≤ 1 := bits_le.mpr (by rw [hbv]; rcases hs1 with h' | h' <;> rw [h'] <;> simp)
    omega
  step with (Windows.add_big_spec H ha hbf hba hbb) as ⟨d1, hd1, hdv⟩
  step as ⟨i1, hi1⟩
  have hdv : H.val d1 = 2 * H.val digits + s1.val := by rw [hdv, hav, hbv]
  refine ⟨z1, s1, d1, i1, rfl, hi1, hd1, g1, m0, rounded_bits H (by omega) g1 g2 m0, w1, w2, ?_, ?_⟩
  · rw [hdv]; have : (2 * H.val digits + s1.val).natAbs ≤ (2 * H.val digits).natAbs + 1 := by rcases hs1 with h' | h' <;> rw [h'] <;> omega
    omega
  · refine h.tracks.next ?_
    have hl := round_log hw (by omega) g2 q0
    have e3 : Real.logb 2 |((q : ℚ) : ℝ)| = 2 * Real.logb 2 (rest H z shift.val) := by
      rw [hqr, abs_of_pos (by positivity), Real.logb_mul (by linarith) (by linarith)]; ring
    rw [e3] at hl
    rw [log_rest H (value_nonzero H m0), hdv]
    push_cast
    have e4 : (2 * (H.val digits : ℝ) + (s1.val : ℝ) + (Real.logb 2 |((value H z1 : ℚ) : ℝ)| - (s1.val : ℝ)) - 2 * ((H.val digits : ℝ) + Real.logb 2 (rest H z shift.val))) =
        Real.logb 2 |((value H z1 : ℚ) : ℝ)| - 2 * Real.logb 2 (rest H z shift.val) := by ring
    rw [e4]; exact hl

/-- Rounded up, the digits get one more unit. -/
def carry : round.Way → ℤ
  | .Up => 1
  | _ => 0

/-- **`log2`** of a number that is not 0: a multiple of 2^−(places + 1) on the right side, and at most 2^−places away. -/
theorem log2_spec {w : round.Way} (hw : w ≠ .Near) {places p : U64} (hp : p.val = places.val + 6) (hpl : places.val ≤ 1024) {q : ℚ} (q0 : q ≠ 0)
    {x : round.Exact} (hx : Ready H p.val q x) :
    log2.log2 x places w ⦃ d => Good H d ∧ (∃ k : ℤ, value H d = k / 2^(places.val + 1)) ∧
      (w = .Down → ((value H d : ℚ) : ℝ) ≤ Real.logb 2 |(q : ℝ)| ∧ Real.logb 2 |(q : ℝ)| - ((value H d : ℚ) : ℝ) ≤ 1 / 2^places.val) ∧
      (w = .Up → Real.logb 2 |(q : ℝ)| ≤ ((value H d : ℚ) : ℝ) ∧ ((value H d : ℚ) : ℝ) - Real.logb 2 |(q : ℝ)| ≤ 1 / 2^places.val) ⦄ := by
  have hw' : way w ≠ .near := by cases w <;> simp_all [way]
  set L := Real.logb 2 |(q : ℝ)| with hL
  unfold log2.log2
  step as ⟨p', hp'⟩
  have hpp : p' = p := UScalar.eq_of_val_eq (by omega)
  subst hpp
  obtain ⟨⟨z, ex⟩, hz, g1, g2, _⟩ := of_spec (ready_round H (p := p') ⟨by omega, by omega⟩ hx w)
  change Good H z at g1; change IsRnd (way w) p'.val q (value H z) at g2
  rw [hz, bind_ok]
  have v0 : value H z ≠ 0 := g2.ne_zero (by omega) q0
  have m0 : H.val z.mant ≠ 0 := fun h' => v0 (value_zero H h')
  have he := g1.exp_lt; have hb := g1.bits_le
  step with (Dyadics.top_spec H g1) as ⟨t, ht⟩
  step as ⟨shift, hs⟩
  obtain ⟨(d0 : Big), hd0, hdf, hdv⟩ := H.from_i64 shift
  rw [show rezanova_bigint.repr.BigInt.Insts.CoreConvertFromI64.from shift = ok d0 from hd0, bind_ok]
  -- Before the first squaring.
  have hstart : Going H (way w) p'.val L 0 z shift.val (H.val d0) := by
    obtain ⟨b1, b2⟩ := value_between (x := num H z) m0
    change (2:ℚ)^(z.exp.val + bits (H.val z.mant) - 1) ≤ |value H z| at b1
    change |value H z| < (2:ℚ)^(z.exp.val + bits (H.val z.mant)) at b2
    have hse : shift.val = z.exp.val + bits (H.val z.mant) - 1 := by omega
    rw [← hse] at b1
    rw [show z.exp.val + bits (H.val z.mant) = shift.val + 1 by omega] at b2
    have b1 : (2:ℝ)^shift.val ≤ |((value H z : ℚ) : ℝ)| := by
      have : (((2:ℚ)^shift.val : ℚ) : ℝ) ≤ ((|value H z| : ℚ) : ℝ) := by exact_mod_cast b1
      push_cast at this; exact this
    have b2 : |((value H z : ℚ) : ℝ)| < (2:ℝ)^(shift.val + 1) := by
      have : ((|value H z| : ℚ) : ℝ) < (((2:ℚ)^(shift.val + 1) : ℚ) : ℝ) := by exact_mod_cast b2
      push_cast at this; exact this
    have hg : (0:ℝ) < 2^shift.val := by positivity
    refine ⟨g1, m0, rounded_bits H (by omega) g1 g2 m0, ?_, ?_, ?_, ?_⟩
    · unfold rest; rw [le_div_iff₀ hg, one_mul]; exact b1
    · unfold rest; rw [div_le_iff₀ hg]; rw [zpow_add₀ (by norm_num), zpow_one, mul_comm] at b2; exact b2.le
    · rw [hdv]; norm_num; omega
    · refine Tracks.start ?_
      rw [log_rest H v0, hdv]
      have := round_log hw' (by omega) g2 q0
      have e : (shift.val : ℝ) + (Real.logb 2 |((value H z : ℚ) : ℝ)| - (shift.val : ℝ)) - L = Real.logb 2 |((value H z : ℚ) : ℝ)| - Real.logb 2 |(q : ℝ)| := by rw [hL]; ring
      rw [e]; exact this
  -- All squarings.
  have hloop : log2.log2_loop places w p' z shift d0 0#u64 ⦃ d => H.fine d ∧ ∃ z' s', Going H (way w) p'.val L (places.val + 1) z' s' (H.val d) ⦄ := by
    unfold log2.log2_loop
    apply loop.spec_decr_nat (measure := fun (_, _, _, i) => places.val + 1 - i.val)
      (inv := fun (z, s, d, i) => i.val ≤ places.val + 1 ∧ H.fine d ∧ Going H (way w) p'.val L i.val z s.val (H.val d))
    · rintro ⟨z, s, d, i⟩ ⟨h1, h2, h3⟩
      dsimp only at h1 h2 h3 ⊢
      by_cases hi : i.val ≤ places.val
      · obtain ⟨r, hr, z1, s1, d1, i1, rfl, k1, k2, k3⟩ := of_spec (step_spec H hw' hp hpl hi h2 h3)
        rw [hr, WP.spec_ok]
        rw [← k1] at k3
        show (i1.val ≤ places.val + 1 ∧ H.fine d1 ∧ Going H (way w) p'.val L i1.val z1 s1.val (H.val d1)) ∧ places.val + 1 - i1.val < places.val + 1 - i.val
        exact ⟨⟨by omega, k2, k3⟩, by omega⟩
      · have : i.val = places.val + 1 := by omega
        unfold log2.log2_loop.body
        rw [ite_eq_right (fun h' => hi ((UScalar.le_equiv _ _).mp h')), WP.spec_ok]
        rw [this] at h3; exact ⟨h2, z, s.val, h3⟩
    · exact ⟨by simp, hdf, hstart⟩
  step with hloop as ⟨d1, hd1, z', s', hgo⟩
  -- The rest lies between 1 and 2, so its logarithm lies between 0 and 1.
  have l0 : 0 ≤ Real.logb 2 (rest H z' s') := Real.logb_nonneg (by norm_num) hgo.low
  have l1 : Real.logb 2 (rest H z' s') ≤ 1 := by
    rw [← Real.logb_self_eq_one (show (1:ℝ) < 2 by norm_num)]
    exact Real.logb_le_logb_of_le (by norm_num) (by linarith [hgo.low]) hgo.high
  obtain ⟨down, up⟩ := log_end (q := places.val) (L := L) (T := (H.val d1 : ℝ) + Real.logb 2 (rest H z' s')) (D := (H.val d1 : ℝ)) (by linarith) (by linarith)
  have hsmall := hgo.small
  have hb1 : bits (H.val d1) ≤ 63 + (places.val + 1) := bits_le.mpr (by omega)
  have hlast : (match (generalizing := false) w with
      | round.Way.Near => ok d1
      | round.Way.Up => do
        let bi ← rezanova_bigint.repr.BigInt.ONE
        Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add d1 bi
      | round.Way.Down => ok d1 : Result Big) ⦃ d => H.fine d ∧ H.val d = H.val d1 + carry w ⦄ := by
    cases w with
    | Near => exact absurd rfl hw
    | Down => simp only [WP.spec_ok]; exact ⟨hd1, (add_zero _).symm⟩
    | Up =>
      obtain ⟨o, ho, o1, o2⟩ := one_big H
      simp only [ho, bind_ok]
      have := add_big_spec H hd1 o1 (by omega) (by rw [o2]; decide)
      rwa [o2] at this
  step with hlast as ⟨d2, hd2, hd2v⟩
  have hd2b : (H.val d2).natAbs ≤ 2^(63 + (places.val + 1)) := by
    rw [hd2v]; have : carry w = 0 ∨ carry w = 1 := by cases w <;> simp [carry]
    omega
  have hcast := cast_up (k := places) (by omega)
  simp only [lift, bind_ok]
  step as ⟨i2, hi2⟩
  step as ⟨i3, hi3⟩
  have hi3 : i3.val = -((places.val : ℤ) + 1) := by omega
  have hb2 : bits (H.val d2) ≤ 63 + (places.val + 1) + 1 := bits_le.mpr (lt_of_le_of_lt hd2b (Nat.pow_lt_pow_right (by norm_num) (by omega)))
  apply WP.spec_mono (shortest_spec H hd2 (e := i3) (by omega) (fun h0 => ⟨by omega, fun t htd => by
    have h1 := Int.natAbs_dvd_natAbs.mpr htd
    rw [Int.natAbs_pow] at h1
    have h2 := (Nat.le_of_dvd (Int.natAbs_pos.mpr h0) h1).trans hd2b
    have h3 := (Nat.pow_le_pow_iff_right (by norm_num)).mp h2
    omega, Or.inl (by omega)⟩))
  rintro d ⟨r1, r2, _⟩
  have hval : value H d = (H.val d2 : ℚ) / 2^(places.val + 1) := by
    rw [r2]; show (H.val d2 : ℚ) * 2^i3.val = _
    rw [hi3, zpow_neg, div_eq_mul_inv, show ((places.val : ℤ) + 1) = ((places.val + 1 : ℕ) : ℤ) by push_cast; rfl, zpow_natCast]
  have hvr : ((value H d : ℚ) : ℝ) = (H.val d2 : ℝ) / 2^(places.val + 1) := by rw [hval]; push_cast; rfl
  have hti := hgo.tracks
  rw [hp] at hti
  refine ⟨r1, ⟨H.val d2, hval⟩, ?_, ?_⟩
  · rintro rfl
    have e : (H.val d2 : ℝ) = H.val d1 := by rw [hd2v]; simp [carry]
    rw [hvr, e]; exact down hti
  · rintro rfl
    have e : (H.val d2 : ℝ) = H.val d1 + 1 := by rw [hd2v]; simp [carry]
    rw [hvr, e]; exact up hti

/-! ### The public functions -/

theorem max_places : log2.MAX_PLACES.val = 1024 := by unfold log2.MAX_PLACES; rfl

/-- **`Ball::log2_cost`.** -/
theorem log2_cost_spec {b : ball.Ball} (hb : Fine H b) (places : U64) :
    Fees (logFee (num H b.mid) (pair b.rad) places.val) (log2.Ball.log2_cost b places) := by
  apply fees_of_spec
  unfold log2.Ball.log2_cost logFee
  by_cases h0 : places.val = 0
  · rw [ite_eq_left (UScalar.eq_of_val_eq h0), ite_eq_left (Or.inl h0), WP.spec_ok]; rfl
  rw [ite_eq_right (fun h => h0 (by rw [h]; rfl))]
  by_cases h1 : 1024 < places.val
  · rw [ite_eq_left ((UScalar.lt_equiv _ _).mpr (by rw [max_places]; exact h1)), ite_eq_left (Or.inr h1), WP.spec_ok]; rfl
  rw [ite_eq_right (fun h => h1 (by have := (UScalar.lt_equiv _ _).mp h; rw [max_places] at this; exact this)), ite_eq_right (by omega)]
  unfold ball.Ball.impl.mid ball.Ball.impl.rad
  obtain ⟨d, hd, d1, _, d3⟩ := of_spec (to_short_spec H hb.2)
  simp only [bind_ok, hd]
  step as ⟨p, hp⟩
  have hf := sum_cost_spec H hb.1 d1 p
  have hs := sum_small (num H b.mid) (num H d) p.val
  rw [d3, hp] at hf hs
  cases hq : roundedSumFee (num H b.mid) (pair b.rad).short (places.val + 6) with
  | refuse s =>
    rw [hq] at hf
    rw [show round.sum_cost b.mid d p = _ from hf]
    simp [core.result.Result.Insts.CoreOpsTry.branch, core.result.Result.Insts.CoreOpsTry_traitFromResidualResult.from_residual, Quote]
  | pay q =>
    rw [hq] at hf hs
    obtain ⟨hs1, hs2⟩ := hs q rfl
    obtain ⟨c, hc, hci⟩ := hf
    rw [hc]
    simp only [bind_ok, core.result.Result.Insts.CoreOpsTry.branch]
    have w1 : W (places.val + 6) ≤ 2^22 := W_le (by omega) (by norm_num)
    have w2 : W (places.val + 65) ≤ 2^22 := W_le (by omega) (by norm_num)
    have hP := P_le w1 w1
    step with (product_spec p p (by omega) (by omega)) as ⟨sq, hsq⟩
    obtain ⟨sq1, sq2⟩ := hsq
    rw [hp] at sq1 sq2
    change sq.work.val = 16 + P (W (places.val + 6)) (W (places.val + 6)) at sq1
    step with (words_spec p) as ⟨sw, hsw⟩
    rw [hp] at hsw
    step as ⟨i1, hi1⟩
    have hi1 : i1.val = places.val + 65 := by omega
    step with (words_spec i1) as ⟨rw1, hrw⟩
    rw [hi1] at hrw
    step as ⟨steps, hst⟩
    have hst : steps.val = places.val + 1 := by omega
    step with fixed_spec as ⟨cf, hcf⟩
    step with (plus_small hci hcf (by dsimp only; omega) (by dsimp only; omega)) as ⟨c1, hc1⟩
    step as ⟨i2, hi2⟩
    step as ⟨i3, hi3⟩
    step as ⟨i4, hi4⟩
    have hi4 : i4.val = 16 + P (W (places.val + 6)) (W (places.val + 6)) + 3 * W (places.val + 6) + W (places.val + 65) := by omega
    have b1 : steps.val * i4.val ≤ 1025 * 2^33 := Nat.mul_le_mul (by omega) (by omega)
    step as ⟨i5, hi5⟩
    step as ⟨i6, hi6⟩
    step as ⟨i7, hi7⟩
    step as ⟨i8, hi8⟩
    have hi8 : i8.val = 4 * W (places.val + 6) + 2 * W (places.val + 65) := by omega
    have b2 : steps.val * i8.val ≤ 1025 * 2^33 := Nat.mul_le_mul (by omega) (by omega)
    step as ⟨i9, hi9⟩
    rw [hst, hi4] at hi5 b1; rw [hst, hi8] at hi9 b2
    step with (plus_small (b := { work := i5, words := i9 }) (q := ⟨(places.val + 1) * (16 + P (W (places.val + 6)) (W (places.val + 6)) + 3 * W (places.val + 6) + W (places.val + 65)),
      (places.val + 1) * (4 * W (places.val + 6) + 2 * W (places.val + 65))⟩) hc1 ⟨hi5, hi9⟩ (by dsimp only; omega) (by dsimp only; omega)) as ⟨c2, hc2⟩
    exact ⟨c2, rfl, hc2⟩

section
variable {M : Type} (I : rezanova_bigint.cost.Meter M) (m : M)

/-- What a logarithm's fee says about its numbers. -/
theorem log_range {a r : Num} {q : ℕ} (h : ∀ s, logFee a r q ≠ .refuse s) :
    1 ≤ q ∧ q ≤ 1024 ∧ Precise (q + 6) ∧ Central a ∧ Central r.short ∧ SumFits a r.short (q + 6) := by
  unfold logFee at h
  split at h
  · exact absurd rfl (h _)
  · next h1 =>
    have hf : ∀ s, roundedSumFee a r.short (q + 6) ≠ .refuse s := by
      intro s hs; rw [hs] at h; exact h s rfl
    obtain ⟨g1, g2, g3, g4⟩ := sum_range hf
    exact ⟨by omega, by omega, g1, g2, g3, g4⟩

/-- |a| − r and |a| + r as the program adds them. -/
theorem least_value {b : ball.Ball} (h0 : (disc H b).rad < |(disc H b).mid|) (c : Bool) (hc : c = true ↔ 0 < value H b.mid) :
    |value H b.mid + sgn c * Radii.val b.rad| = |value H b.mid| - Radii.val b.rad := by
  have h0 : Radii.val b.rad < |value H b.mid| := h0
  have hn := Radii.val_nonneg b.rad
  by_cases hp : 0 < value H b.mid
  · rw [hc.mpr hp]; simp only [sgn, ↓reduceIte, Int.cast_neg, Int.cast_one, neg_mul, one_mul]
    rw [abs_of_pos hp] at h0 ⊢; rw [abs_of_pos (by linarith)]; ring
  · rw [show c = false by simpa using mt hc.mp hp]; simp only [sgn, Bool.false_eq_true, ↓reduceIte, Int.cast_one, one_mul]
    have hp := not_lt.mp hp
    rw [abs_of_nonpos hp] at h0 ⊢; rw [abs_of_neg (by linarith)]; ring

theorem most_value {b : ball.Ball} (c : Bool) (hc : c = true ↔ value H b.mid < 0) :
    |value H b.mid + sgn c * Radii.val b.rad| = |value H b.mid| + Radii.val b.rad := by
  have hn := Radii.val_nonneg b.rad
  by_cases hp : value H b.mid < 0
  · rw [hc.mpr hp]; simp only [sgn, ↓reduceIte, Int.cast_neg, Int.cast_one, neg_mul, one_mul]
    rw [abs_of_neg hp, abs_of_neg (by linarith)]; ring
  · rw [show c = false by simpa using mt hc.mp hp]; simp only [sgn, Bool.false_eq_true, ↓reduceIte, Int.cast_one, one_mul]
    have hp := not_lt.mp hp
    rw [abs_of_nonneg hp, abs_of_nonneg (by linarith)]

/-- **`Ball::log2_low`** gives nothing exactly when the ball contains 0, and else the lower bound (`LogLow.below`). -/
theorem log2_low_spec {b : ball.Ball} (hb : Fine H b) (places : U64) :
    Charged I m (logFee (num H b.mid) (pair b.rad) places.val)
      (fun o => if (disc H b).rad < |(disc H b).mid| then ∃ d, o = some d ∧ Good H d ∧ LogLow (disc H b) places.val (value H d) else o = none)
      (log2.Ball.log2_low I b places m) := by
  refine charged I m (log2_cost_spec H hb places) fun hf => ?_
  obtain ⟨q1, q2, hp, cb, cd, hs⟩ := log_range hf
  obtain ⟨d, hd, d1, d2, d3⟩ := of_spec (to_short_spec H hb.2)
  obtain ⟨o, ho, hov⟩ := of_spec (sign_spec H hb)
  obtain ⟨z, hz, hzv⟩ := of_spec (show dyadic.Dyadic.is_zero b.mid ⦃ z => z = decide (H.val b.mid.mant = 0) ⦄ from is_zero_spec H hb.1.fine)
  obtain ⟨s, hs', s1, _⟩ := of_spec (positive_iff H hb.1)
  have hrz : z = true ↔ (disc H b).mid = 0 := by rw [hzv, decide_eq_true_iff]; exact (value_zero_iff (num H b.mid)).symm
  by_cases h0 : (disc H b).rad < |(disc H b).mid|
  · simp only [h0, ↓reduceIte]
    have hsome : o ≠ none := by rintro rfl; unfold signOf at hov; rw [ite_eq_left h0] at hov; simp at hov
    have hm0 : (disc H b).mid ≠ 0 := by
      intro h'; rw [h', abs_zero] at h0; exact absurd h0 (not_lt.mpr (Radii.val_nonneg b.rad))
    have hzf : z = false := by simpa using mt hrz.mp hm0
    obtain ⟨p, hpe, hpv⟩ := of_spec (x := (places + 6#u64 : Result U64)) (p := fun p => p.val = places.val + 6) (by step as ⟨p, hp⟩; exact hp)
    obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H hb.1 d1 cb (by rw [d3]; exact cd) (p := p) (by rw [hpv]; exact hp) (by rw [d3, hpv]; exact hs) (decide (s > 0#i32)))
    rw [d2] at hr
    have hval := least_value H h0 (decide (s > 0#i32)) (by rw [decide_eq_true_iff]; exact s1)
    have hq0 : value H b.mid + sgn (decide (s > 0#i32)) * Radii.val b.rad ≠ 0 := by
      intro h'; rw [h', abs_zero] at hval
      have h0 : Radii.val b.rad < |value H b.mid| := h0
      linarith
    obtain ⟨r, hr1, r1, r2, r3, _⟩ := of_spec (log2_spec H (w := .Down) (by simp) hpv q2 hq0 hr)
    have hlog : |((value H b.mid + sgn (decide (s > 0#i32)) * Radii.val b.rad : ℚ) : ℝ)| = |(((disc H b).mid : ℚ) : ℝ)| - ((disc H b).rad : ℚ) := by
      have : ((|value H b.mid + sgn (decide (s > 0#i32)) * Radii.val b.rad| : ℚ) : ℝ) = ((|value H b.mid| - Radii.val b.rad : ℚ) : ℝ) := by rw [hval]
      push_cast at this ⊢; exact this
    rw [hlog] at r3
    refine ⟨some r, ⟨r, rfl, r1, r2, r3 rfl⟩, fun m' => ?_⟩
    unfold ball.Ball.impl.mid ball.Ball.impl.rad
    have hn : core.option.Option.is_none o = false := by cases o with | none => exact absurd rfl hsome | some v => rfl
    simp only [ho, bind_ok, hn, Bool.false_eq_true, ↓reduceIte, hz, hzf, hd, hs', hpe]
    rw [hx, bind_ok, hr1, bind_ok]
  · simp only [h0, ↓reduceIte]
    refine ⟨none, rfl, fun m' => ?_⟩
    rw [ho, bind_ok]
    unfold signOf at hov
    rw [ite_eq_right h0] at hov
    by_cases hr0 : (disc H b).rad = 0
    · have hm0 : (disc H b).mid = 0 := by
        rw [hr0] at h0; exact abs_eq_zero.mp (le_antisymm (not_lt.mp h0) (abs_nonneg _))
      unfold ball.Ball.impl.mid
      simp only [bind_ok, hz, hrz.mpr hm0, ↓reduceIte, ite_self]
    · rw [ite_eq_right hr0] at hov
      have : o = none := by cases o with | none => rfl | some v => simp at hov
      rw [this]; rfl

/-- **`Ball::log2_high`** gives nothing only for the exact 0, and else the upper bound (`LogHigh.above`). -/
theorem log2_high_spec {b : ball.Ball} (hb : Fine H b) (places : U64) :
    Charged I m (logFee (num H b.mid) (pair b.rad) places.val)
      (fun o => if (disc H b).mid = 0 ∧ (disc H b).rad = 0 then o = none else ∃ d, o = some d ∧ Good H d ∧ LogHigh (disc H b) places.val (value H d))
      (log2.Ball.log2_high I b places m) := by
  refine charged I m (log2_cost_spec H hb places) fun hf => ?_
  obtain ⟨q1, q2, hp, cb, cd, hs⟩ := log_range hf
  obtain ⟨d, hd, d1, d2, d3⟩ := of_spec (to_short_spec H hb.2)
  obtain ⟨z, hz, hzv⟩ := of_spec (show dyadic.Dyadic.is_zero b.mid ⦃ z => z = decide (H.val b.mid.mant = 0) ⦄ from is_zero_spec H hb.1.fine)
  obtain ⟨e, he, hev⟩ := of_spec (is_exact_spec H b)
  obtain ⟨s, hs', _, s2⟩ := of_spec (positive_iff H hb.1)
  have hrz : z = true ↔ (disc H b).mid = 0 := by rw [hzv, decide_eq_true_iff]; exact (value_zero_iff (num H b.mid)).symm
  by_cases h0 : (disc H b).mid = 0 ∧ (disc H b).rad = 0
  · simp only [h0, and_self, ↓reduceIte]
    refine ⟨none, rfl, fun m' => ?_⟩
    unfold ball.Ball.impl.mid
    simp only [bind_ok, hz, hrz.mpr h0.1, ↓reduceIte, he, hev.mpr h0.2]
  · simp only [h0, ↓reduceIte]
    obtain ⟨p, hpe, hpv⟩ := of_spec (x := (places + 6#u64 : Result U64)) (p := fun p => p.val = places.val + 6) (by step as ⟨p, hp⟩; exact hp)
    obtain ⟨x, hx, hr⟩ := of_spec (sum_ready H hb.1 d1 cb (by rw [d3]; exact cd) (p := p) (by rw [hpv]; exact hp) (by rw [d3, hpv]; exact hs) (decide (s < 0#i32)))
    rw [d2] at hr
    have hval := most_value H (b := b) (decide (s < 0#i32)) (by rw [decide_eq_true_iff]; exact s2)
    have hn := Radii.val_nonneg b.rad
    have hq0 : value H b.mid + sgn (decide (s < 0#i32)) * Radii.val b.rad ≠ 0 := by
      intro h'; rw [h', abs_zero] at hval
      have ha := abs_nonneg (value H b.mid)
      exact h0 ⟨abs_eq_zero.mp (show |value H b.mid| = 0 by linarith), show Radii.val b.rad = 0 by linarith⟩
    obtain ⟨r, hr1, r1, r2, _, r3⟩ := of_spec (log2_spec H (w := .Up) (by simp) hpv q2 hq0 hr)
    have hlog : |((value H b.mid + sgn (decide (s < 0#i32)) * Radii.val b.rad : ℚ) : ℝ)| = |(((disc H b).mid : ℚ) : ℝ)| + ((disc H b).rad : ℚ) := by
      have : ((|value H b.mid + sgn (decide (s < 0#i32)) * Radii.val b.rad| : ℚ) : ℝ) = ((|value H b.mid| + Radii.val b.rad : ℚ) : ℝ) := by rw [hval]
      push_cast at this ⊢; exact this
    rw [hlog] at r3
    refine ⟨some r, ⟨r, rfl, r1, r2, r3 rfl⟩, fun m' => ?_⟩
    unfold ball.Ball.impl.mid ball.Ball.impl.rad
    by_cases hm0 : z = true
    · have hef : e = false := by simpa using mt hev.mp (fun h' => h0 ⟨hrz.mp hm0, h'⟩)
      simp only [bind_ok, hz, hm0, ↓reduceIte, he, hef, Bool.false_eq_true, hd, hs', hpe]
      rw [hx, bind_ok, hr1, bind_ok]
    · simp only [bind_ok, hz, hm0, Bool.false_eq_true, ↓reduceIte, hd, hs', hpe]
      rw [hx, bind_ok, hr1, bind_ok]
end

end Logs
