-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The exact numbers that gate N2 rounds (`crates/rezanova-numerics/src/round.rs`): a sum, a product or a quotient that is not
rounded yet. Each one rounds like the true result, in every way, although it may leave out what cannot matter. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.Read
import Proofs.Sum
import Proofs.Reference
import Proofs.Round
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-- An unrounded number of n bits with exponent e, with room for its error bound and for m steps down. -/
def Roomy (m e : ℤ) (n : ℕ) : Prop := -2^62 + 2^29 + m < e ∧ e + n + 1 < 2^62 - 2^29

/-- `x` is stored well, in range, and stands for the number q at p bits. The exponent of 0 has room for m steps down too. -/
def ReadyIn (m : ℤ) (p : ℕ) (q : ℚ) (x : round.Exact) : Prop :=
  H.fine x.mant ∧ bits (H.val x.mant) ≤ 2^30 - 1 ∧
    ((-2^62 - 3 + m < x.exp.val ∧ x.exp.val < 2^62) ∧ (H.val x.mant ≠ 0 → Roomy m x.exp.val (bits (H.val x.mant)))) ∧
    StandsFor p ((H.val x.mant : ℚ) * 2^x.exp.val) q

/-- What the program's sums, products and quotients are: ready, with room for two steps down. -/
abbrev Ready (p : ℕ) (q : ℚ) (x : round.Exact) : Prop := ReadyIn H 2 p q x

/-- What stands for q rounds like q. -/
theorem ready_round {p : U64} (hp : 2 ≤ p.val ∧ p.val ≤ 2^27) {m : ℤ} {q : ℚ} {x : round.Exact} (h : ReadyIn H m p.val q x) (w : round.Way)
    (hm : 0 ≤ m := by norm_num) :
    round.round x.mant x.exp p w ⦃ r => IsRound H (way w) p.val q r ⦄ := by
  obtain ⟨hf, hb, hr, hs⟩ := h
  apply WP.spec_mono (round_spec H hf hb hp (fun h0 => by have := hr.2 h0; unfold Roomy at this; omega) w)
  rintro r ⟨h1, h2, h3, h4⟩
  exact ⟨h1, hs.rnd h2, fun h => hs.exact h2 (h3 h), fun h => hs.inexact h2 (h4 h)⟩

theorem margin : round.MARGIN = ok 1073741824#i64 := by unfold round.MARGIN; rfl

theorem in_range_spec (e : I64) : round.in_range e ⦃ b => b = true ↔ Inside e.val ⦄ := by
  unfold round.in_range
  simp only [margin, exp_limit, bind_ok]
  step as ⟨i, hi⟩
  have hi : i.val = -2^62 + 2^30 := by scalar_tac
  split
  · next h =>
    have h : i.val < e.val := (IScalar.lt_equiv _ _).mp h
    step as ⟨j, hj⟩
    have hj : j.val = 2^62 - 2^30 := by scalar_tac
    simp only [decide_eq_true_eq, IScalar.lt_equiv, Inside]
    omega
  · next h =>
    have h : ¬ i.val < e.val := fun h' => h ((IScalar.lt_equiv _ _).mpr h')
    simp only [WP.spec_ok, Inside]
    constructor
    · intro h'; simp at h'
    · intro h'; omega

/-- The number itself, or its negative. -/
theorem exact_spec {a : dyadic.Dyadic} (ha : Good H a) (minus : Bool) (hr : H.val a.mant ≠ 0 → Inside (a.exp.val + bits (H.val a.mant))) (p : ℕ) :
    round.exact a minus ⦃ x => Ready H p (sgn minus * value H a) x ∧ H.val x.mant = sgn minus * H.val a.mant ∧ x.exp = a.exp ⦄ := by
  unfold round.exact dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hb := ha.bits_le
  have key : ∀ y : rezanova_bigint.repr.BigInt, H.fine y → H.val y = sgn minus * H.val a.mant →
      Ready H p (sgn minus * value H a) { mant := y, exp := a.exp } ∧ H.val y = sgn minus * H.val a.mant ∧ a.exp = a.exp := by
    intro y hf hv
    have hby : bits (H.val y) = bits (H.val a.mant) := by rw [hv, bits_sgn]
    have he := ha.exp_lt
    refine ⟨⟨hf, by show bits (H.val y) ≤ _; omega, ⟨(by omega : -2^62 - 3 + 2 < a.exp.val ∧ a.exp.val < 2^62), fun h0 => ?_⟩, Or.inl ?_⟩, hv, rfl⟩
    · have h0 : H.val a.mant ≠ 0 := fun h => h0 (by show H.val y = 0; rw [hv, h, mul_zero])
      have := hr h0; unfold Inside at this
      have := ha.exp_lt
      show Roomy 2 a.exp.val (bits (H.val y))
      rw [hby]; unfold Roomy; omega
    · show (H.val y : ℚ) * 2^a.exp.val = sgn minus * ((H.val a.mant : ℚ) * 2^a.exp.val)
      rw [hv]; push_cast; ring
  cases minus with
  | false =>
    simp only [bind_ok, Bool.false_eq_true, ↓reduceIte]
    rw [clone_big H ha.fine, bind_ok, WP.spec_ok]
    exact key a.mant ha.fine (by simp [sgn])
  | true =>
    simp only [bind_ok, ↓reduceIte]
    step with (neg_spec H ha.fine) as ⟨y, hf, hv⟩
    have h := key y hf (by rw [hv]; simp [sgn])
    exact ⟨h.1, h.2.1⟩

theorem saturating (a b : U64) : (core.num.U64.saturating_sub a b).val = a.val - b.val := by
  have ha := a.hBounds
  have h : a.val - b.val < 2^64 := lt_of_le_of_lt (Nat.sub_le _ _) ha
  simp only [core.num.U64.saturating_sub, UScalar.saturating_sub, UScalar.val]
  rw [Nat.max_eq_right (Nat.zero_le _)]
  exact (BitVec.toNat_ofNat _ _).trans (Nat.mod_eq_of_lt h)

/-- **A number with a tail.** The program's `2·M ± 1` stands for ±x + d, for every d of the tail's sign that lies below all
digits that can decide a rounding. -/
theorem with_tail_spec {x : dyadic.Dyadic} (hx : Good H x) (h0 : H.val x.mant ≠ 0) {p : U64} (hp : 2 ≤ p.val ∧ p.val ≤ 2^27)
    (hr : Inside (x.exp.val + bits (H.val x.mant))) (minus up : Bool) {d : ℚ} (hd : d ≠ 0) (hs : up = true ↔ 0 < d)
    (hsmall : |d| < 2^(min x.exp.val (x.exp.val + bits (H.val x.mant) - p.val - 2))) :
    round.with_tail x minus up p ⦃ y => Ready H p.val (sgn minus * value H x + d) y ⦄ := by
  unfold round.with_tail dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hb := hx.bits_le; have hpos := bits_pos h0; have he := hx.exp_lt
  unfold Inside at hr
  simp only [bind_ok]
  step with (bit_len_spec H hx.fine) as ⟨n, hn, _⟩
  step as ⟨w, hw⟩
  simp only [lift, bind_ok]
  have hsat := saturating w n
  generalize core.num.U64.saturating_sub w n = s at hsat ⊢
  step as ⟨k, hk⟩
  have hk1 : k.val = s.val + 1 := by omega
  step with (shl_spec H hx.fine (k := k) (by omega)) as ⟨l, hfl, hvl⟩
  have hbl : bits (H.val l) = bits (H.val x.mant) + k.val := by rw [hvl, bits_shift h0]
  have hneg : (if minus = true then Shared0BigInt.Insts.CoreOpsArithNegBigInt.neg l else ok l) ⦃ l1 =>
      H.fine l1 ∧ H.val l1 = sgn minus * H.val l ⦄ := by
    cases minus with
    | false => simp only [Bool.false_eq_true, ↓reduceIte, WP.spec_ok]; exact ⟨hfl, by simp [sgn]⟩
    | true =>
      simp only [↓reduceIte]
      apply WP.spec_mono (neg_spec H hfl)
      rintro y ⟨h1, h2⟩; exact ⟨h1, by rw [h2]; simp [sgn]⟩
  step with hneg as ⟨l1, hf1, hv1⟩
  obtain ⟨o, ho, hfo, hvo⟩ := one_big H
  have hb1 : bits (H.val l1) = bits (H.val l) := by rw [hv1, bits_sgn]
  rw [ho, bind_ok]
  step with (signed_sum_spec H hf1 hfo (by omega) (by rw [hvo, bits_one]; norm_num) _) as ⟨m, hfm, hvm⟩
  have hcast := cast_up (k := k) (by omega)
  step as ⟨e, hee⟩
  rw [hcast] at hee
  -- The mantissa is 2·M ± 1.
  set M := sgn minus * (H.val x.mant * 2^s.val) with hM
  have hvm : H.val m = 2 * M + (if 0 < d then 1 else -1) := by
    rw [hvm, hvo, hv1, hvl, hM, hk1, pow_succ]
    have : sgn (decide (¬ up = true)) = if 0 < d then 1 else -1 := by
      by_cases h : 0 < d
      · rw [ite_eq_left h]; simp [sgn, hs.mpr h]
      · rw [ite_eq_right h]; simp [sgn, mt hs.mp h]
    simp only [mul_one]
    rw [this]; ring
  have hMb : bits M = bits (H.val x.mant) + s.val := by rw [hM, bits_sgn, bits_shift h0]
  have hM0 : M ≠ 0 := by intro h; rw [h, bits_zero] at hMb; omega
  have hbm : bits (H.val m) ≤ bits (H.val x.mant) + s.val + 2 := by
    rw [hvm]
    refine bits_add_le (n := bits (H.val x.mant) + s.val + 1) ?_ ?_
    · rw [mul_comm, show (2:ℤ) = 2^1 by norm_num, bits_shift hM0]; omega
    · split <;> simp [bits_one, bits_neg]
  refine ⟨hfm, (by omega : bits (H.val m) ≤ 2^30 - 1), ⟨(by omega : -2^62 - 3 + 2 < e.val ∧ e.val < 2^62), fun _ => (show Roomy 2 e.val (bits (H.val m)) by unfold Roomy; omega)⟩, ?_⟩
  -- What it stands for.
  have hlow : (2:ℤ)^(p.val + 1) ≤ M ∨ M ≤ -2^(p.val + 1) := by
    have h1 := two_pow_le hM0
    have h2 : 2^(p.val + 1) ≤ M.natAbs := le_trans (Nat.pow_le_pow_right (by norm_num) (by omega)) h1
    have h3 := Int.ofNat_le.mpr h2
    push_cast at h3
    rcases abs_cases M with ⟨h, _⟩ | ⟨h, _⟩ <;> omega
  have hexp : e.val = (x.exp.val - s.val) - 1 := by omega
  have hmin : min x.exp.val (x.exp.val + bits (H.val x.mant) - p.val - 2) = x.exp.val - s.val := by omega
  rw [hmin] at hsmall
  have := StandsFor.of_tail hlow (e := x.exp.val - s.val) (d := d) ⟨abs_pos.mpr hd, hsmall⟩
  rw [← hvm, ← hexp] at this
  have hval : (M : ℚ) * 2^(x.exp.val - s.val) = sgn minus * value H x := by
    show _ = (sgn minus : ℚ) * ((H.val x.mant : ℚ) * 2^x.exp.val)
    rw [hM]; push_cast
    rw [mul_assoc, mul_assoc, ← zpow_natCast (2:ℚ) s.val, ← zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]
    congr 3; ring
  rwa [hval] at this

/-! ### Sums -/

/-- The length of the aligned sum of two numbers, and one bit. -/
theorem aligned_spec {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (a0 : H.val a.mant ≠ 0) (b0 : H.val b.mant ≠ 0) (minus : Bool)
    (hs : span (num H a) (num H b) ≤ 2^28 + 2^10) (ra : Inside (a.exp.val + bits (H.val a.mant))) (rb : Inside (b.exp.val + bits (H.val b.mant))) (p : ℕ) :
    round.aligned a b minus ⦃ x => Ready H p (value H a + sgn minus * value H b) x ⦄ := by
  unfold round.aligned dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hla := ha.bits_le; have hlb := hb.bits_le; have hea := ha.exp_lt; have heb := hb.exp_lt
  have pa := bits_pos a0; have pb := bits_pos b0
  have va : value H a = (H.val a.mant : ℚ) * 2^a.exp.val := rfl
  have vb : value H b = (H.val b.mant : ℚ) * 2^b.exp.val := rfl
  have hs : max (a.exp.val + bits (H.val a.mant)) (b.exp.val + bits (H.val b.mant)) - min a.exp.val b.exp.val + 1 ≤ 2^28 + 2^10 := hs
  unfold Inside at ra rb
  -- Whatever the alignment: a sum that fits is ready.
  have done : ∀ {m : Big} {e : I64}, H.fine m → bits (H.val m) ≤ max (a.exp.val + bits (H.val a.mant)) (b.exp.val + bits (H.val b.mant)) - e.val + 1 →
      e.val = min a.exp.val b.exp.val → (H.val m : ℚ) * 2^e.val = value H a + sgn minus * value H b →
      Ready H p (value H a + sgn minus * value H b) { mant := m, exp := e } := by
    intro m e hf hbm he hv
    exact ⟨hf, (by omega : bits (H.val m) ≤ 2^30 - 1), ⟨(by omega : -2^62 - 3 + 2 < e.val ∧ e.val < 2^62), fun _ => (show Roomy 2 e.val (bits (H.val m)) by unfold Roomy; omega)⟩, Or.inl hv⟩
  simp only [bind_ok]
  split
  · next he =>
    have he : a.exp.val = b.exp.val := by rw [he]
    step with (signed_sum_spec H ha.fine hb.fine (by omega) (by omega) minus) as ⟨m, hf, hv⟩
    have hbm : bits (H.val m) ≤ max (bits (H.val a.mant)) (bits (H.val b.mant)) + 1 := by
      rw [hv]; exact bits_add_le (le_max_left _ _) (by rw [bits_sgn]; exact le_max_right _ _)
    exact done hf (by omega) (by omega) (by rw [hv, va, vb, ← he]; push_cast; ring)
  · next he =>
    have he : a.exp.val ≠ b.exp.val := fun h => he (IScalar.eq_of_val_eq h)
    split
    · next hgt =>
      have hgt : b.exp.val < a.exp.val := (IScalar.lt_equiv _ _).mp hgt
      step as ⟨g, hg⟩
      have hc := cast_down (k := g) (by omega)
      simp only [lift, bind_ok]
      step with (shl_spec H ha.fine (k := IScalar.hcast .U64 g) (by omega)) as ⟨l, hfl, hvl⟩
      have hbl : bits (H.val l) = bits (H.val a.mant) + (IScalar.hcast .U64 g).val := by rw [hvl, bits_shift a0]
      step with (signed_sum_spec H hfl hb.fine (by omega) (by omega) minus) as ⟨m, hf, hv⟩
      have hbm : bits (H.val m) ≤ max (bits (H.val l)) (bits (H.val b.mant)) + 1 := by
        rw [hv]; exact bits_add_le (le_max_left _ _) (by rw [bits_sgn]; exact le_max_right _ _)
      refine done hf (by omega) (by omega) ?_
      have e1 := aligned_value (H.val a.mant) (e := a.exp.val) (f := b.exp.val) (k := (IScalar.hcast .U64 g).val) (by omega)
      rw [hv, va, vb, ← e1, hvl]; push_cast; ring
    · next hgt =>
      have hgt : ¬ b.exp.val < a.exp.val := fun h => hgt ((IScalar.lt_equiv _ _).mpr h)
      step as ⟨g, hg⟩
      have hc := cast_down (k := g) (by omega)
      simp only [lift, bind_ok]
      step with (shl_spec H hb.fine (k := IScalar.hcast .U64 g) (by omega)) as ⟨l, hfl, hvl⟩
      have hbl : bits (H.val l) = bits (H.val b.mant) + (IScalar.hcast .U64 g).val := by rw [hvl, bits_shift b0]
      step with (signed_sum_spec H ha.fine hfl (by omega) (by omega) minus) as ⟨m, hf, hv⟩
      have hbm : bits (H.val m) ≤ max (bits (H.val a.mant)) (bits (H.val l)) + 1 := by
        rw [hv]; exact bits_add_le (le_max_left _ _) (by rw [bits_sgn]; exact le_max_right _ _)
      refine done hf (by omega) (by omega) ?_
      have e1 := aligned_value (H.val b.mant) (e := b.exp.val) (f := a.exp.val) (k := (IScalar.hcast .U64 g).val) (by omega)
      rw [hv, va, vb, ← e1, hvl]; push_cast; ring

theorem is_far_spec {t e l : I64} {p : U64} (hp : p.val ≤ 2^27) (ht : Inside t.val) :
    round.is_far t e l p ⦃ b => b = true ↔ Far t.val e.val l.val p.val ⦄ := by
  unfold round.is_far
  unfold Inside at ht
  have hc := cast_up (k := p) (by omega)
  simp only [lift, bind_ok]
  step as ⟨i, hi⟩
  rw [hc] at hi
  step as ⟨d, hd⟩
  have hmin : (if e ≤ d then ok e else ok d : Result I64) ⦃ m => m.val = min e.val (t.val - p.val - 2) ⦄ := by
    split
    · next h => have h := (IScalar.le_equiv _ _).mp h; rw [WP.spec_ok]; omega
    · next h => have h : ¬ e.val ≤ d.val := fun h' => h ((IScalar.le_equiv _ _).mpr h'); rw [WP.spec_ok]; omega
  step with hmin as ⟨m, hm⟩
  simp only [decide_eq_true_eq, IScalar.le_equiv, Far, hm]

/-- A number below 2^(top) in size. -/
theorem value_lt {a : dyadic.Dyadic} (h0 : H.val a.mant ≠ 0) : |value H a| < 2^(a.exp.val + bits (H.val a.mant)) ∧ value H a ≠ 0 := by
  have := (value_between (x := num H a) h0).2
  exact ⟨this, fun h => h0 ((value_zero_iff _).mp h)⟩

/-- The span of the sum, for numbers that are not far apart; far apart the tail needs none. (2^10 more than a charged sum may
have: the sums inside a quotient's radius are a little longer than its divisor.) -/
def SumFits (a b : Num) (p : ℕ) : Prop :=
  a.m ≠ 0 → b.m ≠ 0 →
    (if a.e + bits a.m ≥ b.e + bits b.m then ¬ Far (a.e + bits a.m) a.e (b.e + bits b.m) p
     else ¬ Far (b.e + bits b.m) b.e (a.e + bits a.m) p) → span a b ≤ 2^28 + 2^10

/-- **`sum`:** a number that rounds like a ± b to p bits, in every way. -/
theorem sum_ready {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (ca : Central (num H a)) (cb : Central (num H b)) {p : U64}
    (hp : 2 ≤ p.val ∧ p.val ≤ 2^27) (hs : SumFits (num H a) (num H b) p.val) (minus : Bool) :
    round.sum a b minus p ⦃ x => Ready H p.val (value H a + sgn minus * value H b) x ⦄ := by
  unfold round.sum dyadic.Dyadic.is_zero
  step with (is_zero_spec H hb.fine) as ⟨z, hz⟩
  split
  · next h =>
    have b0 : H.val b.mant = 0 := by rw [hz] at h; simpa using h
    apply WP.spec_mono (exact_spec H ha false ca p.val)
    rintro x ⟨h1, _, _⟩
    rw [value_zero H b0]; simpa [sgn] using h1
  · next h =>
    have b0 : H.val b.mant ≠ 0 := by rw [hz] at h; simpa using h
    step with (is_zero_spec H ha.fine) as ⟨z', hz'⟩
    split
    · next h' =>
      have a0 : H.val a.mant = 0 := by rw [hz'] at h'; simpa using h'
      apply WP.spec_mono (exact_spec H hb minus cb p.val)
      rintro x ⟨h1, _, _⟩
      rw [value_zero H a0, zero_add]; exact h1
    · next h' =>
      have a0 : H.val a.mant ≠ 0 := by rw [hz'] at h'; simpa using h'
      have ia := ca a0; have ib := cb b0
      obtain ⟨la, na⟩ := value_lt H a0; obtain ⟨lb, nb⟩ := value_lt H b0
      step with (top_spec H ha) as ⟨ta, hta⟩
      step with (top_spec H hb) as ⟨tb, htb⟩
      have sgn_pos : ∀ {c : dyadic.Dyadic}, H.val c.mant ≠ 0 → (0 < (H.val c.mant).sign ↔ 0 < value H c) := by
        intro c _
        show _ ↔ 0 < (H.val c.mant : ℚ) * 2^c.exp.val
        rw [Int.sign_pos_iff, mul_pos_iff_of_pos_right (Rounding.two_pos _)]; norm_cast
      have pow_le : ∀ {s t : ℤ}, s ≤ t → (2:ℚ)^s ≤ 2^t := fun h => zpow_le_zpow_right₀ (by norm_num) h
      split
      · next hge =>
        have hge : tb.val ≤ ta.val := (IScalar.le_equiv _ _).mp hge
        rw [show dyadic.Dyadic.exponent a = ok a.exp from rfl, bind_ok]
        step with (is_far_spec (e := a.exp) (l := tb) hp.2 (by rw [hta]; exact ia)) as ⟨f, hf⟩
        split
        · next hfar =>
          have hfar := hf.mp hfar
          step with (signum_spec H hb) as ⟨s, hs⟩
          have := with_tail_spec H ha a0 hp ia false (decide (s > 0#i32) != minus) (d := sgn minus * value H b)
            (mul_ne_zero (by cases minus <;> simp [sgn]) nb) (by
              have h1 : (s > 0#i32) ↔ 0 < value H b := by
                rw [show (s > 0#i32) ↔ 0 < s.val from IScalar.lt_equiv _ _, hs]; exact sgn_pos b0
              cases minus <;> simp only [sgn, Bool.false_eq_true, ↓reduceIte, Int.cast_one, one_mul, Int.cast_neg, neg_mul]
              · simp [h1]
              · simp only [Bool.bne_true, Bool.not_eq_true', decide_eq_false_iff_not, h1, not_lt]
                constructor
                · intro h; have := lt_of_le_of_ne h nb; linarith
                · intro h; linarith)
            (by
              have : |(sgn minus : ℚ) * value H b| = |value H b| := by rw [abs_mul]; cases minus <;> simp [sgn]
              rw [this]; unfold Far at hfar
              exact lt_of_lt_of_le lb (pow_le (by omega)))
          simpa [sgn] using this
        · next hfar =>
          have hfar : ¬ Far ta.val a.exp.val tb.val p.val := fun h => hfar (hf.mpr h)
          refine aligned_spec H ha hb a0 b0 minus (hs a0 b0 ?_) ia ib p.val
          rw [ite_eq_left (show (num H a).e + bits (num H a).m ≥ (num H b).e + bits (num H b).m by
            show b.exp.val + (bits (H.val b.mant) : ℤ) ≤ a.exp.val + bits (H.val a.mant); omega)]
          rw [hta, htb] at hfar; exact hfar
      · next hge =>
        have hge : ¬ tb.val ≤ ta.val := fun h => hge ((IScalar.le_equiv _ _).mpr h)
        rw [show dyadic.Dyadic.exponent b = ok b.exp from rfl, bind_ok]
        step with (is_far_spec (e := b.exp) (l := ta) hp.2 (by rw [htb]; exact ib)) as ⟨f, hf⟩
        split
        · next hfar =>
          have hfar := hf.mp hfar
          step with (signum_spec H ha) as ⟨s, hs⟩
          have := with_tail_spec H hb b0 hp ib minus (decide (s > 0#i32)) (d := value H a) na (by
              rw [decide_eq_true_iff, show (s > 0#i32) ↔ 0 < s.val from IScalar.lt_equiv _ _, hs]; exact sgn_pos a0)
            (by unfold Far at hfar; exact lt_of_lt_of_le la (pow_le (by omega)))
          rw [add_comm (value H a)]; exact this
        · next hfar =>
          have hfar : ¬ Far tb.val b.exp.val ta.val p.val := fun h => hfar (hf.mpr h)
          refine aligned_spec H ha hb a0 b0 minus (hs a0 b0 ?_) ia ib p.val
          rw [ite_eq_right (show ¬ (num H a).e + bits (num H a).m ≥ (num H b).e + bits (num H b).m by
            show ¬ b.exp.val + (bits (H.val b.mant) : ℤ) ≤ a.exp.val + bits (H.val a.mant); omega)]
          rw [hta, htb] at hfar; exact hfar

/-! ### Products and quotients -/

theorem zero_big : ∃ x : rezanova_bigint.repr.BigInt, rezanova_bigint.repr.BigInt.ZERO = ok x ∧ H.fine x ∧ H.val x = 0 := H.zero

/-- The number 0, ready to be rounded. -/
theorem zero_ready : (do
    let z ← rezanova_bigint.repr.BigInt.ZERO
    ok { mant := z, exp := 0#i64 } : Result round.Exact) ⦃ x => ∀ p, Ready H p 0 x ⦄ := by
  obtain ⟨z, hz, hf, hv⟩ := zero_big H
  rw [hz, bind_ok, WP.spec_ok]
  intro p
  exact ⟨hf, by show bits (H.val z) ≤ _; rw [hv, bits_zero]; norm_num, ⟨(by decide : -2^62 - 3 + 2 < (0#i64 : I64).val ∧ (0#i64 : I64).val < 2^62), fun h => absurd hv h⟩, Or.inl (by show (H.val z : ℚ) * _ = 0; rw [hv]; simp)⟩

/-- **`product`:** a · b, exactly. -/
theorem product_ready {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (hs : bits (H.val a.mant) + bits (H.val b.mant) ≤ 2^28)
    (hr : H.val a.mant ≠ 0 → H.val b.mant ≠ 0 → Inside (a.exp.val + b.exp.val)) (p : ℕ) :
    round.product a b ⦃ x => Ready H p (value H a * value H b) x ⦄ := by
  unfold round.product dyadic.Dyadic.is_zero dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hea := ha.exp_lt; have heb := hb.exp_lt
  step with (is_zero_spec H ha.fine) as ⟨z, hz⟩
  split
  · next h =>
    have a0 : H.val a.mant = 0 := by rw [hz] at h; simpa using h
    apply WP.spec_mono (zero_ready H); intro x hx; rw [value_zero H a0, zero_mul]; exact hx p
  · next h =>
    have a0 : H.val a.mant ≠ 0 := by rw [hz] at h; simpa using h
    step with (is_zero_spec H hb.fine) as ⟨z', hz'⟩
    split
    · next h' =>
      have b0 : H.val b.mant = 0 := by rw [hz'] at h'; simpa using h'
      apply WP.spec_mono (zero_ready H); intro x hx; rw [value_zero H b0, mul_zero]; exact hx p
    · next h' =>
      have b0 : H.val b.mant ≠ 0 := by rw [hz'] at h'; simpa using h'
      have hin := hr a0 b0; unfold Inside at hin
      step with (mul_big_spec H ha.fine hb.fine (by omega)) as ⟨m, hf, hv⟩
      step as ⟨e, he⟩
      have hbm : bits (H.val m) ≤ bits (H.val a.mant) + bits (H.val b.mant) := by rw [hv]; exact bits_mul_le _ _
      refine ⟨hf, (by omega : bits (H.val m) ≤ 2^30 - 1), ⟨(by omega : -2^62 - 3 + 2 < e.val ∧ e.val < 2^62), fun _ => (show Roomy 2 e.val (bits (H.val m)) by unfold Roomy; omega)⟩, Or.inl ?_⟩
      show (H.val m : ℚ) * 2^e.val = ((H.val a.mant : ℚ) * 2^a.exp.val) * ((H.val b.mant : ℚ) * 2^b.exp.val)
      rw [hv, he, zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]; push_cast; ring

theorem quotient_shift_spec {m n p : U64} (hn : n.val ≤ 2^28) (hp : p.val ≤ 2^27) :
    round.quotient_shift m n p ⦃ s => s.val = n.val + p.val + 2 - m.val ⦄ := by
  unfold round.quotient_shift
  step as ⟨i, hi⟩
  step as ⟨w, hw⟩
  simp only [saturating]
  omega

theorem div_rem_spec {x y : Big} (hx : H.fine x) (hy : H.fine y) (bx : bits (H.val x) ≤ 2^30) (hb : bits (H.val y) ≤ 2^30) (y0 : H.val y ≠ 0) :
    rezanova_bigint.division.BigInt.checked_div_rem_trunc x y ⦃ r => ∃ q s, r = some (q, s) ∧ H.fine q ∧ H.fine s ∧
      H.val q = Int.tdiv (H.val x) (H.val y) ∧ H.val s = Int.tmod (H.val x) (H.val y) ⦄ := by
  obtain ⟨(q : Big), (s : Big), h, h1, h2, h3, h4⟩ := H.div_rem hx hy bx hb y0
  rw [show rezanova_bigint.division.BigInt.checked_div_rem_trunc x y = ok (some (q, s)) from h, WP.spec_ok]
  exact ⟨q, s, rfl, h1, h2, h3, h4⟩

/-- A quotient cut toward zero, and what is left, for a divisor of n bits and a dividend of at least n + k bits: the quotient
has more than k − 1 bits, and at most one bit more than the difference. -/
theorem quotient_size {N D : ℤ} {k : ℕ} (hD : D ≠ 0) (h : bits D + k ≤ bits N) (hk : 1 ≤ k) :
    2^(k-1) ≤ (Int.tdiv N D).natAbs ∧ bits (Int.tdiv N D) + bits D ≤ bits N + 1 := by
  have hN : N ≠ 0 := by rintro rfl; rw [bits_zero] at h; omega
  have e : (Int.tdiv N D).natAbs = N.natAbs / D.natAbs := Int.natAbs_tdiv N D
  have d0 : 0 < D.natAbs := Int.natAbs_pos.mpr hD
  have d1 := lt_two_pow_bits D; have d2 := two_pow_le hD
  have n1 := lt_two_pow_bits N; have n2 := two_pow_le hN
  have bD := bits_pos hD
  constructor
  · rw [e, Nat.le_div_iff_mul_le d0]
    calc 2^(k-1) * D.natAbs ≤ 2^(k-1) * 2^(bits D) := Nat.mul_le_mul_left _ d1.le
      _ = 2^(k - 1 + bits D) := by rw [pow_add]
      _ ≤ 2^(bits N - 1) := Nat.pow_le_pow_right (by norm_num) (by omega)
      _ ≤ _ := n2
  · have : bits (Int.tdiv N D) ≤ bits N + 1 - bits D := by
      rw [bits_le, e, Nat.div_lt_iff_lt_mul d0]
      calc N.natAbs < 2^(bits N) := n1
        _ = 2^(bits N + 1 - bits D) * 2^(bits D - 1) := by rw [← pow_add]; congr 1; omega
        _ ≤ _ := Nat.mul_le_mul_left _ d2
    omega

/-- What a division leaves is smaller than the divisor. -/
theorem rest_lt (N : ℤ) {b : ℤ} (hb : b ≠ 0) : (Int.tmod N b).natAbs < b.natAbs := by
  rw [Int.natAbs_tmod]; exact Nat.mod_lt _ (Int.natAbs_pos.mpr hb)

/-- What a division leaves, over the divisor, has the sign of the quotient. -/
theorem rest_sign {N b : ℤ} (hb : b ≠ 0) (hq : Int.tdiv N b ≠ 0) (ht : Int.tmod N b ≠ 0) :
    0 < ((Int.tmod N b : ℤ) : ℚ) / b ↔ 0 < Int.tdiv N b := by
  have hdiv : b * Int.tdiv N b + Int.tmod N b = N := Int.mul_tdiv_add_tmod _ _
  have hlt := rest_lt N hb
  have hs1 : 0 ≤ N → 0 ≤ Int.tmod N b := fun h => Int.tmod_nonneg b h
  have hs2 : N ≤ 0 → Int.tmod N b ≤ 0 := fun h => by
    have := Int.tmod_nonneg b (a := -N) (by omega)
    rw [Int.neg_tmod] at this; omega
  generalize Int.tdiv N b = q at *
  generalize Int.tmod N b = t at *
  rw [div_pos_iff]
  have c1 : ((0:ℚ) < t ↔ 0 < t) ∧ ((0:ℚ) < b ↔ 0 < b) ∧ ((t:ℚ) < 0 ↔ t < 0) ∧ ((b:ℚ) < 0 ↔ b < 0) := by
    refine ⟨?_, ?_, ?_, ?_⟩ <;> norm_cast
  rw [c1.1, c1.2.1, c1.2.2.1, c1.2.2.2]
  rcases le_total 0 N with hN | hN <;> rcases lt_or_gt_of_ne hb with hb' | hb'
  · have := hs1 hN
    have : ¬ 0 < q := fun h => by nlinarith [hdiv, show t < -b by omega]
    constructor <;> intro h' <;> omega
  · have := hs1 hN
    have : 0 ≤ q := by by_contra h; nlinarith [hdiv, show t < b by omega, show q ≤ -1 by omega]
    constructor <;> intro h' <;> omega
  · have := hs2 hN
    have : 0 ≤ q := by by_contra h; nlinarith [hdiv, show b < t by omega, show q ≤ -1 by omega]
    constructor <;> intro h' <;> omega
  · have := hs2 hN
    have : ¬ 0 < q := fun h => by nlinarith [hdiv, show -b < t by omega]
    constructor <;> intro h' <;> omega

/-- **`quotient`:** a number that rounds like a / b to p bits, in every way. -/
theorem quotient_ready {a b : dyadic.Dyadic} (ha : Good H a) (hb : Good H b) (b0 : H.val b.mant ≠ 0) {p : U64}
    (hp : 2 ≤ p.val ∧ p.val ≤ 2^27) (hs : max (bits (H.val a.mant)) (bits (H.val b.mant) + p.val + 2) ≤ 2^28)
    (hr : H.val a.mant ≠ 0 → Inside (a.exp.val - b.exp.val)) :
    round.quotient a b p ⦃ x => Ready H p.val (value H a / value H b) x ⦄ := by
  unfold round.quotient dyadic.Dyadic.is_zero dyadic.Dyadic.mantissa dyadic.Dyadic.exponent
  have hea := ha.exp_lt; have heb := hb.exp_lt
  step with (is_zero_spec H ha.fine) as ⟨z, hz⟩
  split
  · next h =>
    have a0 : H.val a.mant = 0 := by rw [hz] at h; simpa using h
    apply WP.spec_mono (zero_ready H); intro x hx; rw [value_zero H a0, zero_div]; exact hx p.val
  · next h =>
    have a0 : H.val a.mant ≠ 0 := by rw [hz] at h; simpa using h
    have hin := hr a0; unfold Inside at hin
    step with (bit_len_spec H ha.fine) as ⟨m, hm, _⟩
    step with (bit_len_spec H hb.fine) as ⟨n, hn, _⟩
    step with (quotient_shift_spec (m := m) (n := n) (p := p) (by omega) hp.2) as ⟨s, hsv⟩
    step with (shl_spec H ha.fine (k := s) (by omega)) as ⟨N, hfN, hvN⟩
    have hbN : bits (H.val N) = bits (H.val a.mant) + s.val := by rw [hvN, bits_shift a0]
    step as ⟨i4, hi4⟩
    have hc := cast_up (k := s) (by omega)
    simp only [lift, bind_ok]
    have h5 : -2^62 < i4.val ∧ i4.val < 2^62 := by omega
    have h6 : 0 ≤ (UScalar.hcast .I64 s).val ∧ (UScalar.hcast .I64 s).val ≤ 2^29 := by omega
    step as ⟨e, he⟩
    have he : e.val = i4.val - s.val := by rw [he, hc]
    step with (div_rem_spec H hfN hb.fine (by omega) (by omega) b0) as ⟨r, q, t, hr', hfq, hft, hvq, hvt⟩
    subst hr'
    simp only
    obtain ⟨size1, size2⟩ := quotient_size (N := H.val N) (D := H.val b.mant) (k := p.val + 2) b0 (by omega) (by omega)
    rw [← hvq] at size1 size2
    have bb := bits_pos b0
    have two : (2:ℚ) ≠ 0 := by norm_num
    have b0q : (H.val b.mant : ℚ) ≠ 0 := by exact_mod_cast b0
    -- N = b · q + t, and the true quotient is N / b · 2^e.
    have hdiv : (H.val b.mant) * H.val q + H.val t = H.val N := by rw [hvq, hvt]; exact Int.mul_tdiv_add_tmod _ _
    have hval : value H a / value H b = (H.val N : ℚ) / H.val b.mant * 2^e.val := by
      show ((H.val a.mant : ℚ) * 2^a.exp.val) / ((H.val b.mant : ℚ) * 2^b.exp.val) = _
      rw [hvN, show e.val = a.exp.val - b.exp.val - s.val by omega, zpow_sub₀ two, zpow_sub₀ two, zpow_natCast]
      push_cast
      have := Rounding.two_pos b.exp.val; have h2 : (2:ℚ)^s.val ≠ 0 := by positivity
      field_simp
    have hq0 : H.val q ≠ 0 := by
      intro h; rw [h] at size1; simp at size1
    step with (is_zero_spec H hft) as ⟨y, hy⟩
    split
    · next h' =>
      have t0 : H.val t = 0 := by rw [hy] at h'; simpa using h'
      rw [WP.spec_ok]
      refine ⟨hfq, (by omega : bits (H.val q) ≤ 2^30 - 1), ⟨(by omega : -2^62 - 3 + 2 < e.val ∧ e.val < 2^62), fun _ => (show Roomy 2 e.val (bits (H.val q)) by unfold Roomy; omega)⟩, Or.inl ?_⟩
      show (H.val q : ℚ) * 2^e.val = _
      rw [hval]; congr 1
      rw [eq_div_iff b0q, ← hdiv, t0]; push_cast; ring
    · next h' =>
      have t0 : H.val t ≠ 0 := by rw [hy] at h'; simpa using h'
      step with (shl_spec H hfq (k := 1#u64) (by show _ + 1 ≤ _; omega)) as ⟨l, hfl, hvl⟩
      have hvl : H.val l = 2 * H.val q := by rw [hvl]; show _ * 2^1 = _; ring
      have hbl : bits (H.val l) = bits (H.val q) + 1 := by
        rw [hvl, mul_comm, show (2:ℤ) = 2^1 by norm_num, bits_shift hq0]
      obtain ⟨o, ho, hfo, hvo⟩ := one_big H
      rw [ho, bind_ok]
      obtain ⟨(g : I32), hg, hgv⟩ := H.signum hfq
      rw [show rezanova_bigint.repr.BigInt.signum q = ok g from hg, bind_ok]
      step with (signed_sum_spec H hfl hfo (by omega) (by rw [hvo, bits_one]; norm_num) _) as ⟨w, hfw, hvw⟩
      step as ⟨e1, he1⟩
      -- What is left of the exact quotient: t / b, of the quotient's sign and less than 1.
      set d : ℚ := (H.val t : ℚ) / H.val b.mant * 2^e.val with hd
      have hgq : (g < 0#i32) ↔ H.val q < 0 := by
        rw [show (g < 0#i32) ↔ g.val < 0 from IScalar.lt_equiv _ _, hgv]; exact Int.sign_neg_iff
      have hsame : 0 < (H.val t : ℚ) / H.val b.mant ↔ 0 < H.val q := by
        rw [hvt, hvq]; exact rest_sign b0 (by rw [← hvq]; exact hq0) (by rw [← hvt]; exact t0)
      have hless : |(H.val t : ℚ) / H.val b.mant| < 1 := by
        rw [abs_div, div_lt_one (abs_pos.mpr b0q)]
        have := rest_lt (H.val N) b0
        rw [← hvt] at this
        rw [← Int.cast_abs, ← Int.cast_abs, Int.abs_eq_natAbs, Int.abs_eq_natAbs]; exact_mod_cast this
      have he0 := Rounding.two_pos e.val
      have hvw : H.val w = 2 * H.val q + (if 0 < d then 1 else -1) := by
        have hdq : 0 < d ↔ 0 < H.val q := by rw [hd, mul_pos_iff_of_pos_right he0]; exact hsame
        rw [hvw, hvl, hvo, mul_one]; congr 1
        by_cases hpos : 0 < H.val q
        · rw [ite_eq_left (hdq.mpr hpos)]
          simp [sgn, hgq, not_lt.mpr hpos.le]
        · rw [ite_eq_right (mt hdq.mp hpos)]
          have : H.val q < 0 := by omega
          simp [sgn, hgq, this]
      have hbw : bits (H.val w) ≤ bits (H.val q) + 2 := by
        rw [hvw]
        refine bits_add_le (n := bits (H.val q) + 1) (by rw [← hvl]; omega) ?_
        have := bits_pos hq0
        split <;> simp [bits_one, bits_neg]
      refine ⟨hfw, (by omega : bits (H.val w) ≤ 2^30 - 1), ⟨(by omega : -2^62 - 3 + 2 < e1.val ∧ e1.val < 2^62), fun _ => (show Roomy 2 e1.val (bits (H.val w)) by unfold Roomy; omega)⟩, ?_⟩
      have hlow : (2:ℤ)^(p.val + 1) ≤ H.val q ∨ H.val q ≤ -2^(p.val + 1) := by
        have h3 := Int.ofNat_le.mpr size1
        rw [show p.val + 2 - 1 = p.val + 1 by omega] at h3
        push_cast at h3
        rcases abs_cases (H.val q) with ⟨h, _⟩ | ⟨h, _⟩ <;> omega
      have t0q : (H.val t : ℚ) ≠ 0 := by exact_mod_cast t0
      have := StandsFor.of_tail hlow (e := e.val) (d := d) ⟨abs_pos.mpr (mul_ne_zero (div_ne_zero t0q b0q) he0.ne'), by
        rw [hd, abs_mul, abs_of_pos he0]; exact mul_lt_of_lt_one_left he0 hless⟩
      rw [← hvw, show e.val - 1 = e1.val by omega] at this
      have heq : (H.val q : ℚ) * 2^e.val + d = value H a / value H b := by
        rw [hval, hd, ← add_mul]; congr 1
        rw [← hdiv]; push_cast; field_simp
      rwa [heq] at this

end Dyadics
