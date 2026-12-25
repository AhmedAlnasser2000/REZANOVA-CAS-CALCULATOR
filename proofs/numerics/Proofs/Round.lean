-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The one rounding function of gate N2 (`crates/rezanova-numerics/src/round.rs`) does what `Rounding.IsRnd` says, for every
number, precision and way. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Dyadic
import Proofs.RoundingInt
open Aeneas Aeneas.Std Result
open numerics Bigint Exact Costs Rounding

set_option maxRecDepth 8192

namespace Dyadics

variable (H : Facts ops)

/-- The program's ways and the mathematical ones. -/
def way : round.Way → Rounding.Way
  | .Near => .near
  | .Up => .up
  | .Down => .down

theorem one_big : ∃ x : rezanova_bigint.repr.BigInt, rezanova_bigint.repr.BigInt.ONE = ok x ∧ H.fine x ∧ H.val x = 1 := H.one

theorem add_big_spec {x y : rezanova_bigint.repr.BigInt} (hx : H.fine x) (hy : H.fine y) (bx : bits (H.val x) ≤ 2^30)
    (hb : bits (H.val y) ≤ 2^30) :
    Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add x y ⦃ z => H.fine z ∧ H.val z = H.val x + H.val y ⦄ := by
  obtain ⟨(z : rezanova_bigint.repr.BigInt), hz, hf, hv⟩ := H.add hx hy bx hb
  rw [show Shared1BigInt.Insts.CoreOpsArithAddShared0BigIntBigInt.add x y = ok z from hz, WP.spec_ok]
  exact ⟨hf, hv⟩

theorem sub_big_spec {x y : rezanova_bigint.repr.BigInt} (hx : H.fine x) (hy : H.fine y) (bx : bits (H.val x) ≤ 2^30)
    (hb : bits (H.val y) ≤ 2^30) :
    Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub x y ⦃ z => H.fine z ∧ H.val z = H.val x - H.val y ⦄ := by
  obtain ⟨(z : rezanova_bigint.repr.BigInt), hz, hf, hv⟩ := H.sub hx hy bx hb
  rw [show Shared1BigInt.Insts.CoreOpsArithSubShared0BigIntBigInt.sub x y = ok z from hz, WP.spec_ok]
  exact ⟨hf, hv⟩

theorem shr_big_spec {x : rezanova_bigint.repr.BigInt} (hx : H.fine x) (k : U64) :
    rezanova_bigint.ops.BigInt.shr_floor x k ⦃ z => H.fine z ∧ H.val z = H.val x / 2^k.val ⦄ := by
  obtain ⟨(z : rezanova_bigint.repr.BigInt), hz, hf, hv⟩ := H.shr_floor k hx
  rw [show rezanova_bigint.ops.BigInt.shr_floor x k = ok z from hz, WP.spec_ok]
  exact ⟨hf, hv⟩

theorem bits_one : bits 1 = 1 := by decide

theorem toEven_odd {h : ℤ} (ho : h % 2 = 1) (tie : Bool) :
    toEven h tie = if tie = false then h + 1 else if (h + 1) % 4 = 0 then h + 1 else h - 1 := by
  unfold toEven; exact ite_eq_right (by omega)

/-- The program's choice between two even neighbours. -/
theorem to_even_spec {x : rezanova_bigint.repr.BigInt} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30 - 1) (tie : Bool) :
    round.to_even x tie ⦃ r => H.fine r ∧ H.val r = toEven (H.val x) tie ⦄ := by
  unfold round.to_even
  step with (is_odd_spec H hf) as ⟨b, hb'⟩
  split
  · next h =>
    have hodd : H.val x % 2 = 1 := by rw [hb'] at h; simpa using h
    obtain ⟨o, ho, hfo, hvo⟩ := one_big H
    have b1 : bits (H.val o) ≤ 2^30 := by rw [hvo, bits_one]; norm_num
    rw [ho, bind_ok]
    step with (add_big_spec H hf hfo (by omega) b1) as ⟨u, hfu, hvu⟩
    rw [hvo] at hvu
    rw [toEven_odd hodd]
    cases tie with
    | false => simp only [Bool.false_eq_true, ↓reduceIte, WP.spec_ok]; exact ⟨hfu, hvu⟩
    | true =>
      rw [ite_eq_left rfl, ite_eq_right (by simp : ¬ true = false)]
      obtain ⟨(r : Option U64), hr, hs⟩ := H.trailing_zeros hfu
      rw [show rezanova_bigint.repr.BigInt.trailing_zeros u = ok r from hr, bind_ok]
      cases r with
      | none =>
        have hz : H.val u = 0 := hs
        simp only [WP.spec_ok]
        exact ⟨hfu, by rw [hvu, ite_eq_left (by omega)]⟩
      | some z =>
        obtain ⟨h0, hd, hn⟩ := hs
        by_cases hz : z = 1#u64
        · subst hz
          have : ¬ (4:ℤ) ∣ H.val u := by simpa using hn
          simp only
          split
          case h_2 hne => exact absurd rfl hne
          step with (sub_big_spec H hf hfo (by omega) b1) as ⟨w, hfw, hvw⟩
          exact ⟨hfw, by rw [hvw, hvo, ite_eq_right (by omega)]⟩
        · have hz' : z.val ≠ 1 := fun h => hz (UScalar.eq_of_val_eq (by rw [h]; rfl))
          have hz0 : z.val ≠ 0 := by
            intro h0; rw [h0] at hn; simp at hn; omega
          have : (4:ℤ) ∣ H.val u := Dvd.dvd.trans ⟨2^(z.val - 2), by rw [show (4:ℤ) = 2^2 by norm_num, ← pow_add]; congr 1; omega⟩ hd
          simp only
          split
          · exact absurd rfl hz
          · rw [WP.spec_ok]; exact ⟨hfu, by rw [hvu, ite_eq_left (by omega)]⟩
  · next h =>
    have heven : H.val x % 2 = 0 := by rw [hb'] at h; simp at h; omega
    rw [WP.spec_ok]
    exact ⟨hf, by unfold toEven; rw [ite_eq_left heven]⟩

theorem away_spec {x : rezanova_bigint.repr.BigInt} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30) (up : Bool) :
    round.away x up ⦃ r => H.fine r ∧ H.val r = if up = true then H.val x + 1 else H.val x ⦄ := by
  unfold round.away
  cases up with
  | false => simp only [Bool.false_eq_true, ↓reduceIte, WP.spec_ok]; exact ⟨hf, trivial⟩
  | true =>
    simp only [↓reduceIte]
    obtain ⟨o, ho, hfo, hvo⟩ := one_big H
    rw [ho, bind_ok]
    apply WP.spec_mono (add_big_spec H hf hfo hb (by rw [hvo, bits_one]; norm_num))
    rintro r ⟨h1, h2⟩; exact ⟨h1, by rw [h2, hvo]⟩

/-! ### The rounding function -/

/-- A number with its rounding, as the program gives it: the shortest form, and whether nothing was lost. -/
def IsRoundIn (L : ℤ) (w : Rounding.Way) (p : ℕ) (q : ℚ) (r : dyadic.Dyadic × Bool) : Prop :=
  Shaped H L r.1 ∧ IsRnd w p q (value H r.1) ∧ (r.2 = true → value H r.1 = q) ∧ (r.2 = false → value H r.1 ≠ q)

/-- A power of two divides a number as often as the trailing zeros say. -/
theorem dvd_iff_zeros {z : ℤ} {t : ℕ} (hd : (2:ℤ)^t ∣ z) (hn : ¬ (2:ℤ)^(t+1) ∣ z) (k : ℕ) : (2:ℤ)^k ∣ z ↔ k ≤ t := by
  constructor
  · intro h; by_contra hc
    exact hn (dvd_trans (pow_dvd_pow 2 (by omega)) h)
  · intro h; exact dvd_trans (pow_dvd_pow 2 h) hd

theorem split_exp {j k : ℕ} (h : j ≤ k) {e : ℤ} : (((k - j : ℕ) : ℤ) + (e + (j : ℤ))) = e + k := by omega

/-- The kept number is short: a floor by j bits, or one more or less, has at most one bit more than what is left. -/
theorem bits_near_floor {m t : ℤ} {j n : ℕ} (hn1 : 1 ≤ n) (hb : bits m ≤ j + n) (h : |t - m / 2^j| ≤ 1) : bits t ≤ n + 1 := by
  have hp : (0:ℤ) < 2^j := by positivity
  have h1 := bits_le.mp hb
  have h2 : |m| < 2^j * 2^n := by
    rw [Int.abs_eq_natAbs]; rw [pow_add] at h1; exact_mod_cast h1
  have hf1 : m / 2^j < 2^n := by rw [Int.ediv_lt_iff_lt_mul hp, mul_comm]; exact lt_of_le_of_lt (le_abs_self m) h2
  have hf2 : -2^n ≤ m / 2^j := by
    rw [Int.le_ediv_iff_mul_le hp, neg_mul, mul_comm]; have := neg_abs_le m; linarith
  have hn : (2:ℤ) ≤ 2^n := by calc (2:ℤ) = 2^1 := by norm_num
                                _ ≤ 2^n := pow_le_pow_right₀ (by norm_num) hn1
  obtain ⟨a, b⟩ := abs_le.mp h
  rw [bits_le]
  have : |t| < 2^(n+1) := by rw [abs_lt, pow_succ]; constructor <;> linarith
  rw [Int.abs_eq_natAbs] at this; exact_mod_cast this

/-- **`round`** rounds m·2^e to p bits, and says whether nothing was lost. -/
theorem round_in {L : ℤ} (hL : 0 < L ∧ L ≤ 2^63 - 2^32) {x : rezanova_bigint.repr.BigInt} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30 - 1) {e : I64} {p : U64}
    (hp : 2 ≤ p.val ∧ p.val ≤ 2^27) (he : H.val x ≠ 0 → -L < e.val ∧ e.val + bits (H.val x) + 1 < L) (w : round.Way) :
    round.round x e p w ⦃ r => IsRoundIn H L (way w) p.val ((H.val x : ℚ) * 2^e.val) r ⦄ := by
  unfold round.round
  step with (bit_len_spec H hf) as ⟨n, hn, _⟩
  obtain ⟨(z : Option U64), hz, hs⟩ := H.trailing_zeros hf
  rw [show rezanova_bigint.repr.BigInt.trailing_zeros x = ok z from hz, bind_ok]
  cases z with
  | none =>
    have h0 : H.val x = 0 := hs
    obtain ⟨d, hd, hg, hv⟩ := of_spec (zero_spec H)
    have hv' : value H d = 0 := by unfold value; rw [hv]; simp [Num.value]
    simp only [hd, bind_ok, WP.spec_ok]
    have hs' : Shaped H L d := ⟨hg.1, Or.inl ⟨congrArg Num.m hv, congrArg Num.e hv⟩⟩
    refine ⟨hs', Or.inl ⟨by simp [h0], hv'⟩, fun _ => by rw [hv', h0]; simp, fun h => absurd h (by simp)⟩
  | some z =>
    obtain ⟨h0, hd, hnd⟩ := hs
    obtain ⟨he1, he2⟩ := he h0
    have hlt := zeros_lt h0 hd
    have q0 : (H.val x : ℚ) * 2^e.val ≠ 0 := mul_ne_zero (by exact_mod_cast h0) (two_pos _).ne'
    simp only
    step as ⟨i, hi⟩
    split
    · next hle =>
      -- Nothing is lost.
      have hle : i.val ≤ p.val := (UScalar.le_equiv _ _).mp hle
      rw [clone_big H hf, bind_ok]
      step with (shortest_in H hL hf (e := e) (fun _ => ⟨he1, fun t ht => by have := zeros_lt h0 ht; omega,
        fun t ht hnt => by
          have a := (dvd_iff_zeros hd hnd t).mp ht
          have b : ¬ (t + 1 ≤ z.val) := fun h => hnt ((dvd_iff_zeros hd hnd _).mpr h)
          omega⟩)) as ⟨d, hg, hv, _, _⟩
      have hv' : value H d = (H.val x : ℚ) * 2^e.val := hv
      refine ⟨hg, ?_, fun _ => hv', fun h => absurd h (by simp)⟩
      rw [hv']
      -- The number is a multiple of the last kept place.
      by_cases hcase : bits (H.val x) ≤ p.val
      · apply IsRnd.exact (way w) (n := H.val x * 2^(p.val - bits (H.val x)))
        rw [Rounding.top_int h0]
        push_cast
        rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]
        congr 2; omega
      · obtain ⟨c, hc⟩ : (2:ℤ)^(bits (H.val x) - p.val) ∣ H.val x := (dvd_iff_zeros hd hnd _).mpr (by omega)
        apply IsRnd.exact (way w) (n := c)
        rw [Rounding.top_int h0]
        have hcq : (H.val x : ℚ) = 2^(bits (H.val x) - p.val) * c := by exact_mod_cast hc
        conv_lhs => rw [hcq]
        rw [mul_comm ((2:ℚ)^(bits (H.val x) - p.val)) (c:ℚ), mul_assoc, ← zpow_natCast, ← zpow_add₀ (by norm_num : (2:ℚ) ≠ 0)]
        congr 2; omega
    · next hle =>
      have hle : ¬ i.val ≤ p.val := fun h => hle ((UScalar.le_equiv _ _).mpr h)
      step as ⟨k, hk⟩
      have hk0 : 0 < k.val := by omega
      have hbk : bits (H.val x) = p.val + k.val := by omega
      have hnk : ¬ (2:ℤ)^k.val ∣ H.val x := fun h => by have := (dvd_iff_zeros hd hnd _).mp h; omega
      obtain ⟨(s : I32), hs, hsv⟩ := H.signum hf
      rw [show rezanova_bigint.repr.BigInt.signum x = ok s from hs, bind_ok]
      have hpos : (s > 0#i32) ↔ 0 < H.val x := by
        rw [show (s > 0#i32) ↔ 0 < s.val from IScalar.lt_equiv _ _, hsv]; exact Int.sign_pos_iff
      -- The kept number t and how far it moved.
      have main : ∀ {t : rezanova_bigint.repr.BigInt} {j : U64} (hft : H.fine t) (hj : j.val ≤ k.val)
          (ht : |H.val t - H.val x / 2^j.val| ≤ 1) {c : ℤ} (hc : H.val t = c * 2^(k.val - j.val))
          (hw : Takes (way w) ((H.val x : ℚ) / 2^k.val) c),
          (do
            let i2 ← lift (UScalar.hcast .I64 j)
            let i3 ← e + i2
            let d ← dyadic.shortest t i3
            ok (d, false) : Result (dyadic.Dyadic × Bool)) ⦃ r => IsRoundIn H L (way w) p.val ((H.val x : ℚ) * 2^e.val) r ⦄ := by
        intro t j hft hj ht c hc hw
        have hjb : j.val < 2^62 := by omega
        have hcast := cast_up hjb
        step as ⟨i2, hi2⟩
        rw [← hi2] at hcast
        step as ⟨i3, hi3⟩
        rw [hcast] at hi3
        have hbt : bits (H.val t) ≤ p.val + (k.val - j.val) + 1 := bits_near_floor (n := p.val + (k.val - j.val)) (by omega) (by omega) ht
        step with (shortest_in H hL hft (e := i3) (fun ht0 => ⟨by omega, fun u hu => by have := zeros_lt ht0 hu; omega,
          fun u hu hnu => by
            have hku : k.val - j.val ≤ u := by
              by_contra hcon
              exact hnu (dvd_trans (pow_dvd_pow (2:ℤ) (show u + 1 ≤ k.val - j.val by omega)) ⟨c, by rw [hc]; ring⟩)
            omega⟩)) as ⟨d, hg, hv, _, _⟩
        have two : (2:ℚ) ≠ 0 := by norm_num
        have hv' : value H d = c * 2^(e.val + k.val) := by
          rw [show value H d = (H.val t : ℚ) * 2^i3.val from hv, hc, hi3]; push_cast
          rw [mul_assoc, ← zpow_natCast, ← zpow_add₀ two,
            split_exp hj]
        have htop : e.val + (bits (H.val x) : ℤ) - p.val = e.val + k.val := by omega
        refine ⟨hg, Or.inr ⟨q0, c, by rw [hv', Rounding.top_int h0, htop], ?_⟩, fun h => absurd h (by simp), fun _ he' => ?_⟩
        · rw [in_units h0 e.val hbk]; exact hw
        · -- Equal would mean that 2^k divides the number.
          rw [hv', zpow_add₀ two, zpow_natCast, mul_comm ((2:ℚ)^e.val), ← mul_assoc] at he'
          have := mul_right_cancel₀ (two_pos _).ne' he'
          exact hnk ⟨c, by have : ((c * 2^k.val : ℤ) : ℚ) = (H.val x : ℚ) := by push_cast; exact this
                           have : c * 2^k.val = H.val x := by exact_mod_cast this
                           rw [← this]; ring⟩
      cases w with
      | Near =>
        simp only
        step as ⟨k1, hk1⟩
        have hk1 : k1.val + 1 = k.val := by omega
        step with (shr_big_spec H hf k1) as ⟨f, hff, hfv⟩
        have hbf : bits (H.val f) ≤ p.val + 2 := bits_near_floor (n := p.val + 1) (m := H.val x) (j := k1.val) (by omega) (by omega) (by rw [hfv]; simp)
        have htie : (z = k1 : Bool) = decide ((2:ℤ)^k1.val ∣ H.val x) := by
          rw [decide_eq_decide, dvd_iff_zeros hd hnd]
          constructor
          · rintro rfl; exact le_refl _
          · intro h; exact UScalar.eq_of_val_eq (by omega)
        step with (to_even_spec H hff (by omega) _) as ⟨t, hft, htv⟩
        have hkj : k.val - k1.val = 1 := by omega
        have heven := toEven_even (H.val f) (decide (z = k1))
        have hc := near_by_floor (H.val x) k1.val
        rw [hk1, ← htie, ← hfv, ← htv] at hc
        apply main hft (by omega) (c := H.val t / 2) _ (by rw [hkj, pow_one]; rw [htv]; omega)
        · exact hc
        · rw [htv, hfv]; unfold toEven
          repeat' split
          all_goals simp
      | Up =>
        simp only
        step with (shr_big_spec H hf k) as ⟨f, hff, hfv⟩
        have hbf : bits (H.val f) ≤ p.val + 1 := bits_near_floor (m := H.val x) (j := k.val) (by omega) (by omega) (by rw [hfv]; simp)
        step with (away_spec H hff (by omega) _) as ⟨t, hft, htv⟩
        have htv : H.val t = if 0 < H.val x then H.val x / 2^k.val + 1 else H.val x / 2^k.val := by
          rw [htv, hfv]; simp only [decide_eq_true_eq, hpos]
        apply main hft (le_refl _) (c := H.val t) _ (by simp)
        · rw [htv]; exact up_by_floor hnk
        · rw [htv]; split <;> simp
      | Down =>
        simp only
        step with (shr_big_spec H hf k) as ⟨f, hff, hfv⟩
        have hbf : bits (H.val f) ≤ p.val + 1 := bits_near_floor (m := H.val x) (j := k.val) (by omega) (by omega) (by rw [hfv]; simp)
        step with (away_spec H hff (by omega) _) as ⟨t, hft, htv⟩
        have htv : H.val t = if 0 < H.val x then H.val x / 2^k.val else H.val x / 2^k.val + 1 := by
          rw [htv, hfv]
          by_cases h : 0 < H.val x
          · rw [ite_eq_left h, ite_eq_right (by simp [hpos.mpr h])]
          · rw [ite_eq_right h, ite_eq_left (by simp [mt hpos.mp h])]
        apply main hft (le_refl _) (c := H.val t) _ (by simp)
        · rw [htv]; exact down_by_floor hnk
        · rw [htv]; split <;> simp

/-- The rounding of q: a number our crate can make, right in the way asked for, and a true answer whether something was lost. -/
def IsRound (w : Rounding.Way) (p : ℕ) (q : ℚ) (r : dyadic.Dyadic × Bool) : Prop :=
  Good H r.1 ∧ IsRnd w p q (value H r.1) ∧ (r.2 = true → value H r.1 = q) ∧ (r.2 = false → value H r.1 ≠ q)

/-- **`round`,** for exponents far enough from ±2^62. -/
theorem round_spec {x : rezanova_bigint.repr.BigInt} (hf : H.fine x) (hb : bits (H.val x) ≤ 2^30 - 1) {e : I64} {p : U64}
    (hp : 2 ≤ p.val ∧ p.val ≤ 2^27) (he : H.val x ≠ 0 → -2^62 < e.val ∧ e.val + bits (H.val x) + 1 < 2^62) (w : round.Way) :
    round.round x e p w ⦃ r => IsRound H (way w) p.val ((H.val x : ℚ) * 2^e.val) r ⦄ :=
  round_in H (L := 2^62) (by norm_num) hf hb hp he w

end Dyadics
