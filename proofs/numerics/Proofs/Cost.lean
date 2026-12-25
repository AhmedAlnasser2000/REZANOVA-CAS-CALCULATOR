-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The cost figures of gate N1: each function of `crates/rezanova-numerics/src/cost.rs` gives the price of
`Exact.lean`. -/
import Aeneas
import Mathlib.Tactic
import Generated.Numerics
import Proofs.Exact
import Proofs.Meter
open Aeneas Aeneas.Std Result
open numerics Exact

namespace Costs

/-- A cost of the program that stands for a price. -/
def Is (c : rezanova_bigint.cost.Cost) (p : Price) : Prop := c.work.val = p.work ∧ c.words.val = p.words

theorem words_spec (n : U64) : cost.words_of_bits n ⦃ r => r.val = W n.val ⦄ := by
  unfold cost.words_of_bits W
  split
  · next h => simp; scalar_tac
  · next h =>
    step as ⟨i, hi⟩
    step as ⟨q, hq⟩
    step as ⟨r, hr⟩
    simp_all; omega

theorem W_le {n k : ℕ} (h : n ≤ 64 * k) (hk : 1 ≤ k) : W n ≤ k := by unfold W; omega

theorem W_pos (n : ℕ) : 1 ≤ W n := by unfold W; omega

theorem fixed_spec : cost.fixed ⦃ c => Is c ⟨16, 0⟩ ⦄ := by simp [cost.fixed, cost.CALL, Is]

theorem one_pass_spec (n : U64) : cost.one_pass n ⦃ c => Is c (onePass n.val) ⦄ := by
  unfold cost.one_pass
  have hn : n.val < 2^64 := n.hBounds
  have := W_le (n := n.val) (k := 2^58) (by omega) (by norm_num)
  step with words_spec as ⟨w, hw⟩
  step as ⟨i, hi⟩
  · simp [cost.CALL]; scalar_tac
  simp_all [Is, onePass, cost.CALL]

theorem sum_spec (n : U64) : cost.sum n ⦃ c => Is c (sumPrice n.val) ⦄ := by
  unfold cost.sum
  have hn : n.val < 2^64 := n.hBounds
  have := W_le (n := n.val) (k := 2^58) (by omega) (by norm_num)
  step with words_spec as ⟨w, hw⟩
  step as ⟨i, hi⟩
  step as ⟨j, hj⟩
  · simp [cost.CALL]; scalar_tac
  simp_all [Is, sumPrice, cost.CALL]

theorem comparison_spec (n : U64) (shifted : Bool) (h : n.val < 2^60) :
    cost.comparison n shifted ⦃ c =>
      Is c (if shifted then ⟨16 + 2 * W n.val, W n.val⟩ else ⟨16 + W n.val, 0⟩) ⦄ := by
  unfold cost.comparison
  have := W_le (n := n.val) (k := 2^54) (by omega) (by norm_num)
  step with words_spec as ⟨w, hw⟩
  cases shifted
  · simp only [Bool.false_eq_true, ↓reduceIte]
    step as ⟨i, hi⟩
    · simp [cost.CALL]; scalar_tac
    simp_all [Is, cost.CALL]
  · simp only [↓reduceIte]
    step as ⟨i, hi⟩
    step as ⟨j, hj⟩
    · simp [cost.CALL]; scalar_tac
    simp_all [Is, cost.CALL]

theorem two_results_spec (a b : U64) (ha : a.val < 2^60) (hb : b.val < 2^60) :
    cost.two_results a b ⦃ c => Is c ⟨16 + (W a.val + W b.val), W a.val + W b.val⟩ ⦄ := by
  unfold cost.two_results
  have := W_le (n := a.val) (k := 2^54) (by omega) (by norm_num)
  have := W_le (n := b.val) (k := 2^54) (by omega) (by norm_num)
  step with words_spec as ⟨v, hv⟩
  step with words_spec as ⟨w, hw⟩
  step as ⟨i, hi⟩
  step as ⟨j, hj⟩
  · simp [cost.CALL]; scalar_tac
  simp_all [Is, cost.CALL]

/-- One step of the root, for a trial bit 2^k: the root stays the floor up to twice the trial bit. -/
private theorem root_step {x r k : ℕ} (h1 : r * r ≤ x) (h2 : x < (r + 2^(k+1)) * (r + 2^(k+1))) :
    let r' := if (r + 2^k) * (r + 2^k) ≤ x then r + 2^k else r
    r' * r' ≤ x ∧ x < (r' + 2^k) * (r' + 2^k) := by
  have e : r + 2^(k+1) = r + 2^k + 2^k := by rw [pow_succ]; ring
  rw [e] at h2
  simp only
  split
  · next h => exact ⟨h, h2⟩
  · next h => exact ⟨h1, not_le.mp h⟩

theorem square_root_spec (x : U64) (h : x.val < 2^32) : cost.square_root x ⦃ r => r.val = Nat.sqrt x.val ⦄ := by
  unfold cost.square_root
  step as ⟨bit, hbit⟩
  have hb : bit.val = 2^16 / 2 := by rw [hbit]; simp [U64.size, U64.numBits]
  unfold cost.square_root_loop
  apply loop.spec_decr_nat (measure := fun (_, b) => b.val)
    (inv := fun (r, b) => ∃ n ≤ 16, b.val = 2^n / 2 ∧ r.val * r.val ≤ x.val ∧
      x.val < (r.val + 2^n) * (r.val + 2^n) ∧ r.val + 2^n ≤ 2^16)
  · rintro ⟨r, b⟩ ⟨n, hn, h1, h2, h3, h4⟩
    unfold cost.square_root_loop.body
    simp only at h1 h2 h3 h4 ⊢
    split
    · next hpos =>
      have hb0 : 0 < b.val := by scalar_tac
      obtain ⟨k, rfl⟩ : ∃ k, n = k + 1 := by
        cases n with
        | zero => simp at h1; omega
        | succ k => exact ⟨k, rfl⟩
      have hk : b.val = 2^k := by rw [h1, pow_succ]; omega
      have hle : r.val + 2^k ≤ 2^16 := by rw [pow_succ] at h4; omega
      step as ⟨next, hnext⟩
      have hsq : next.val * next.val ≤ 2^16 * 2^16 := Nat.mul_le_mul (by omega) (by omega)
      step as ⟨sq, hq⟩
      have key := root_step (x := x.val) (r := r.val) (k := k) h2 h3
      simp only at key
      have done : ∀ r' b1 : U64,
          r'.val = (if (r.val + 2^k) * (r.val + 2^k) ≤ x.val then r.val + 2^k else r.val) → b1.val = b.val / 2 →
          (∃ n ≤ 16, b1.val = 2^n / 2 ∧ r'.val * r'.val ≤ x.val ∧
            x.val < (r'.val + 2^n) * (r'.val + 2^n) ∧ r'.val + 2^n ≤ 2^16) ∧ b1.val < b.val := by
        intro r' b1 hr hb1
        refine ⟨⟨k, by omega, by rw [hb1, hk], by rw [hr]; exact key.1, by rw [hr]; exact key.2, ?_⟩, by omega⟩
        rw [hr]; rw [pow_succ] at h4; split <;> omega
      split
      · next hc =>
        simp only [bind_ok]
        step as ⟨b1, hb1⟩
        exact done next b1 (by rw [ite_eq_left (by rw [← hk, ← hnext, ← hq]; scalar_tac), hnext, hk]) hb1
      · next hc =>
        simp only [bind_ok]
        step as ⟨b1, hb1⟩
        exact done r b1 (by rw [ite_eq_right (by rw [← hk, ← hnext, ← hq]; scalar_tac)]) hb1
    · next hzero =>
      have hb0 : b.val = 0 := by scalar_tac
      have hn0 : n = 0 := by
        by_contra hne
        obtain ⟨k, rfl⟩ := Nat.exists_eq_succ_of_ne_zero hne
        rw [hb0, Nat.succ_eq_add_one, pow_succ] at h1
        have : 0 < 2^k := by positivity
        omega
      subst hn0
      simp only [WP.spec_ok]
      exact Nat.eq_sqrt.mpr ⟨h2, by simpa using h3⟩
  · exact ⟨16, le_rfl, hb, by simp, by simp; omega, by simp⟩

/-- `64 − leading_zeros` is the bit length. -/
private theorem leading_zeros_spec {n : U64} (h : n.val ≠ 0) :
    (core.num.U64.leading_zeros n).val = 63 - Nat.log2 n.val ∧ Nat.log2 n.val ≤ 63 := by
  have hlt : n.val < 2^64 := by scalar_tac
  have hlog : Nat.log2 n.val < 64 := (Nat.log2_lt h).mpr hlt
  have hb : n.bv ≠ 0 := by
    intro hb; apply h; simp [UScalar.val, hb]
  constructor
  · have e : Nat.log 2 n.bv.toNat = Nat.log2 n.val := by rw [Nat.log2_eq_log_two]; rfl
    have w : (64 - Nat.log2 n.val - 1) % 2^32 = 63 - Nat.log2 n.val := by omega
    simp only [core.num.U64.leading_zeros, UScalar.val, BitVec.leadingZeros, hb, ↓reduceIte, e]
    exact (BitVec.toNat_ofNat _ _).trans w
  · omega

theorem max_words : cost.MAX_WORDS ⦃ m => m.val = 2^22 ⦄ := by
  unfold cost.MAX_WORDS
  step as ⟨m, h⟩; rw [h]; simp [U64.size, U64.numBits]

/-- The three methods' work, for the longer factor `x` and the shorter one `y`. -/
private def ordered (x y : U64) : Result U64 :=
  if y ≤ 56#u64 then x * y
  else do
    let i ← 15#u64 * x
    let i1 ← 256#u64 * y
    let i2 ← cost.square_root i1
    let i3 ← i * i2
    let split ← i3 / 32#u64
    let length ← x + y
    let i4 ← 33#u64 * length
    let i5 ← lift (core.num.U64.leading_zeros length)
    let i6 ← 64#u32 - i5
    let i7 ← lift (core.convert.num.FromU64U32.from i6)
    let i8 ← i4 * i7
    let transform ← i8 / 4#u64
    if split ≤ transform then ok split else ok transform

private theorem ordered_spec {a b : U64} (x y : U64) (ha1 : 1 ≤ a.val) (hx : x.val = max a.val b.val)
    (hy : y.val = min a.val b.val) (hxl : x.val ≤ 2^22) : ordered x y ⦃ r => r.val = P a.val b.val ∧ r.val ≤ 2^44 ⦄ := by
  unfold ordered
  have hyl : y.val ≤ 2^22 := by omega
  have hsum : a.val + b.val = x.val + y.val := by omega
  have hmul : a.val * b.val = x.val * y.val := by rw [hx, hy, mul_comm (max _ _), min_mul_max]
  unfold P
  rw [← hx, ← hy, hsum, hmul]
  split
  · next hs =>
    have hs' : y.val ≤ 56 := by scalar_tac
    have : x.val * y.val ≤ 2^22 * 2^22 := Nat.mul_le_mul hxl hyl
    step as ⟨r, hr⟩
    rw [ite_eq_left hs']
    exact ⟨hr, by omega⟩
  · next hs =>
    have hs' : ¬ y.val ≤ 56 := by scalar_tac
    rw [ite_eq_right hs']
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step with square_root_spec as ⟨i2, hi2⟩
    have hroot : i2.val ≤ 2^15 := by
      rw [hi2, hi1, ← Nat.lt_succ_iff, Nat.sqrt_lt]; omega
    have : i.val * i2.val ≤ (15 * 2^22) * 2^15 := Nat.mul_le_mul (by omega) hroot
    step as ⟨i3, hi3⟩
    step as ⟨sp, hsp⟩
    step as ⟨len, hlen⟩
    step as ⟨i4, hi4⟩
    obtain ⟨hz, hl⟩ := leading_zeros_spec (n := len) (by omega)
    have hl2 : Nat.log2 len.val < 24 := (Nat.log2_lt (by omega)).mpr (by omega)
    simp only [lift, bind_ok]
    step as ⟨i6, hi6⟩
    have hi7 : (core.convert.num.FromU64U32.from i6).val = Nat.log2 len.val + 1 := by
      rw [core.convert.num.FromU64U32.from_val_eq]; omega
    have : i4.val * (core.convert.num.FromU64U32.from i6).val ≤ (33 * 2^23) * 24 :=
      Nat.mul_le_mul (by omega) (by omega)
    step as ⟨i8, hi8⟩
    step as ⟨tr, htr⟩
    have e1 : sp.val = 15 * x.val * Nat.sqrt (256 * y.val) / 32 := by rw [hsp, hi3, hi, hi2, hi1]
    have e2 : tr.val = 33 * (x.val + y.val) * (Nat.log2 (x.val + y.val) + 1) / 4 := by
      rw [htr, hi8, hi4, hi7, hlen]
    rw [← e1, ← e2]
    split
    · next hc => simp only [WP.spec_ok]; constructor <;> [skip; skip] <;> scalar_tac
    · next hc => simp only [WP.spec_ok]; constructor <;> [skip; skip] <;> scalar_tac

/-- The work of a product: the reference's up to 2^22 words, and the most a `u64` holds above that. -/
theorem product_work_spec (a b : U64) (ha1 : 1 ≤ a.val) :
    cost.product_work a b ⦃ r => (max a.val b.val ≤ 2^22 → r.val = P a.val b.val ∧ r.val ≤ 2^44) ∧
      (2^22 < max a.val b.val → r.val = 2^64 - 1) ⦄ := by
  have h : cost.product_work a b = (do
      let (x, y) ← if a ≥ b then ok (a, b) else ok (b, a)
      let m ← cost.MAX_WORDS
      if x > m then ok core.num.U64.MAX else ordered x y) := rfl
  obtain ⟨m, hm, hm2⟩ := Bigint.of_spec max_words
  have both : ∀ x y : U64, x.val = max a.val b.val → y.val = min a.val b.val →
      (if x > m then ok core.num.U64.MAX else ordered x y) ⦃ r =>
        (max a.val b.val ≤ 2^22 → r.val = P a.val b.val ∧ r.val ≤ 2^44) ∧
        (2^22 < max a.val b.val → r.val = 2^64 - 1) ⦄ := by
    intro x y hx hy
    split
    · next h =>
      have h : 2^22 < x.val := by scalar_tac
      rw [WP.spec_ok]
      exact ⟨fun h' => absurd h' (by omega), fun _ => rfl⟩
    · next h =>
      have h : x.val ≤ 2^22 := by scalar_tac
      apply WP.spec_mono (ordered_spec x y ha1 hx hy h)
      intro r hr
      exact ⟨fun _ => hr, fun h' => absurd h' (by omega)⟩
  rw [h, hm]
  split
  · next h => simp only [bind_ok]; exact both a b (by scalar_tac) (by scalar_tac)
  · next h => simp only [bind_ok]; exact both b a (by scalar_tac) (by scalar_tac)

/-- `product`, for every size: the price of `mul` up to 2^28 bits, and more than any budget above. -/
theorem product_figure (a b : U64) : cost.product a b ⦃ c => Is c (productFigure a.val b.val) ⦄ := by
  unfold cost.product
  have ha : a.val < 2^64 := a.hBounds
  have hb : b.val < 2^64 := b.hBounds
  have h1 := W_le (n := a.val) (k := 2^58) (by omega) (by norm_num)
  have h2 := W_le (n := b.val) (k := 2^58) (by omega) (by norm_num)
  have h3 := W_pos a.val
  have hW : max (W a.val) (W b.val) ≤ 2^22 ↔ max a.val b.val ≤ 2^28 := by unfold W; omega
  have hB : B = 2^28 := rfl
  step with words_spec as ⟨v, hv⟩
  step with words_spec as ⟨w, hw⟩
  step with (product_work_spec v w (by omega)) as ⟨p, hp, hf⟩
  simp only [lift, bind_ok]
  step as ⟨j, hj⟩
  have hs := Meter.saturating_add_val cost.CALL p
  have hc : cost.CALL.val = 16 := by simp [cost.CALL]
  rw [hv, hw] at hp hf
  unfold productFigure Is
  split
  · next h =>
    obtain ⟨h4, h5⟩ := hp (hW.mpr (hB ▸ h))
    refine ⟨?_, by simp only [productPrice]; omega⟩
    show (core.num.U64.saturating_add cost.CALL p).val = 16 + P (W a.val) (W b.val)
    rw [hs, hc, Meter.top]; omega
  · next h =>
    have h4 := hf (by by_contra h'; exact h (hB ▸ hW.mp (not_lt.mp h')))
    refine ⟨?_, by show j.val = W a.val + W b.val; omega⟩
    show (core.num.U64.saturating_add cost.CALL p).val = 2^64 - 1
    rw [hs, hc, Meter.top]; omega

/-- The same, for the sizes this crate's numbers have. -/
theorem product_spec (a b : U64) (ha : a.val ≤ 2^28) (hb : b.val ≤ 2^28) :
    cost.product a b ⦃ c => Is c (productPrice a.val b.val) ⦄ := by
  have h := product_figure a b
  have hB : B = 2^28 := rfl
  unfold productFigure at h
  rwa [ite_eq_left (by omega)] at h

/-- `exact_division`, for every size: the price of `from_ratio` up to 2^28 bits, and more than any budget above. -/
theorem exact_division_figure (a b : U64) : cost.exact_division a b ⦃ c => Is c (divisionFigure a.val b.val) ⦄ := by
  unfold cost.exact_division
  have ha : a.val < 2^64 := a.hBounds
  have hb : b.val < 2^64 := b.hBounds
  have h1 := W_le (n := a.val) (k := 2^58) (by omega) (by norm_num)
  have h2 := W_le (n := b.val) (k := 2^58) (by omega) (by norm_num)
  have h3 := W_pos a.val
  have hW : max (W a.val) (W b.val) ≤ 2^22 ↔ max a.val b.val ≤ 2^28 := by unfold W; omega
  have hB : B = 2^28 := rfl
  have hc : cost.CALL.val = 16 := by simp [cost.CALL]
  step with words_spec as ⟨v, hv⟩
  step with words_spec as ⟨w, hw⟩
  step with (product_work_spec v w (by omega)) as ⟨p, hp, hf⟩
  step as ⟨i, hi⟩
  step as ⟨j, hj⟩
  simp only [lift, bind_ok]
  step as ⟨k, hk⟩
  step as ⟨l, hl⟩
  have hs1 := Meter.saturating_add_val j p
  have hs2 := Meter.saturating_add_val (core.num.U64.saturating_add j p) p
  rw [hv, hw] at hp hf
  unfold divisionFigure Is
  split
  · next h =>
    obtain ⟨h4, h5⟩ := hp (hW.mpr (hB ▸ h))
    refine ⟨?_, by simp only [divisionPrice]; omega⟩
    show (core.num.U64.saturating_add (core.num.U64.saturating_add j p) p).val = 16 + W a.val + W b.val + 2 * P (W a.val) (W b.val)
    rw [hs2, hs1, Meter.top]; omega
  · next h =>
    have h4 := hf (by by_contra h'; exact h (hB ▸ hW.mp (not_lt.mp h')))
    refine ⟨?_, by show l.val = 2 * (W a.val + W b.val); omega⟩
    show (core.num.U64.saturating_add (core.num.U64.saturating_add j p) p).val = 2^64 - 1
    rw [hs2, hs1, Meter.top]; omega

theorem exact_division_spec (a b : U64) (ha : a.val ≤ 2^28) (hb : b.val ≤ 2^28) :
    cost.exact_division a b ⦃ c => Is c (divisionPrice a.val b.val) ⦄ := by
  have h := exact_division_figure a b
  have hB : B = 2^28 := rfl
  unfold divisionFigure at h
  rwa [ite_eq_left (by omega)] at h

end Costs
