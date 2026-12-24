/- S3: `exp_series` (samples/src/lib.rs), about the translation in `Gen/Samples.lean`. -/
import Aeneas
import Mathlib.Analysis.Complex.Exponential
import Mathlib.Tactic
import Gen.Samples
open Aeneas Aeneas.Std Result

set_option maxRecDepth 4096


namespace ExpSeries

@[local step]
private theorem mul_high_spec (a b : U64) :
    samples.mul_high a b ⦃ r => r.val = a.val * b.val / 2^64 ⦄ := by
  unfold samples.mul_high
  have := a.hBounds
  have := b.hBounds
  have hab : a.val * b.val < 2^64 * 2^64 := by
    apply Nat.mul_lt_mul'' <;> scalar_tac
  step*

/-- The exact `k`-th term of the series of `(e^X − 1)·2^64`. -/
private noncomputable def term (X : ℝ) (k : ℕ) : ℝ := 2^64 * (X^k / k.factorial)

/-- The exact sum of the terms `1, …, k−1`. -/
private noncomputable def partialSum (X : ℝ) (k : ℕ) : ℝ := ∑ i ∈ Finset.Ico 1 k, term X i

private lemma term_succ (X : ℝ) (k : ℕ) : term X (k+1) = term X k * X / (k+1 : ℕ) := by
  have : (k.factorial : ℝ) ≠ 0 := by positivity
  simp only [term, Nat.factorial_succ, pow_succ]
  push_cast
  field_simp

/-- One round: the rounding error of the new term stays below 1.01 units. -/
private lemma round_error (x t k : ℕ) (hx : x < 2^56) (hk : 1 ≤ k) (T : ℝ)
    (h0 : 0 ≤ T - t) (h1 : T - t ≤ 101/100) :
    0 ≤ T * (x / 2^64) / (k+1 : ℕ) - (t * x / 2^64 / (k+1) : ℕ) ∧
    T * (x / 2^64) / (k+1 : ℕ) - (t * x / 2^64 / (k+1) : ℕ) ≤ 101/100 := by
  rw [Nat.div_div_eq_div_mul]
  obtain ⟨D, hD⟩ : ∃ D, D = 2^64 * (k+1) := ⟨_, rfl⟩
  rw [← hD]
  have hDpos : 0 < D := by rw [hD]; positivity
  have hDr : (D : ℝ) = 2^64 * (k+1 : ℕ) := by rw [hD]; push_cast; ring
  have hD0 : (0:ℝ) < D := by exact_mod_cast hDpos
  have e : T * (x / 2^64) / (k+1 : ℕ) = T * x / D := by rw [hDr]; field_simp
  rw [e]
  have lo : ((t * x / D : ℕ) : ℝ) ≤ t * x / D := by
    have := @Nat.cast_div_le ℝ _ _ _ (t*x) D
    simpa using this
  have hi : (t * x / D : ℝ) < (t * x / D : ℕ) + 1 := by
    rw [div_lt_iff₀ hD0]
    have := Nat.lt_div_mul_add (a := t*x) hDpos
    have h : t * x < (t * x / D + 1) * D := by rw [Nat.add_mul, one_mul]; exact this
    exact_mod_cast h
  have hxr : (x:ℝ) ≤ 2^56 := by exact_mod_cast hx.le
  have hx0 : (0:ℝ) ≤ x := by positivity
  have small : (x:ℝ) / D ≤ 1/200 := by
    rw [div_le_iff₀ hD0, hDr]
    have : (1:ℝ) ≤ (k+1 : ℕ) := by exact_mod_cast Nat.le_add_left 1 k
    nlinarith
  have small0 : (0:ℝ) ≤ x / D := by positivity
  have split : T * x / D = t * x / D + (T - t) * (x / D) := by ring
  rw [split]
  constructor
  · nlinarith [mul_nonneg h0 small0]
  · nlinarith [mul_le_mul h1 small small0 (by norm_num : (0:ℝ) ≤ 101/100)]

/-- What holds before each round: `t` is the term `k−1` and `s` the sum of the terms so far, both rounded down. -/
private def Inv (x : U64) (st : U64 × U64 × U64) : Prop :=
  let (t, s, k) := st
  let X : ℝ := x.val / 2^64
  (2 ≤ k.val ∧ k.val ≤ 8) ∧ t.val < 2^56 ∧ s.val < (k.val - 1) * 2^56 ∧
  (0 ≤ term X (k.val - 1) - t.val ∧ term X (k.val - 1) - t.val ≤ 101/100) ∧
  (0 ≤ partialSum X k.val - s.val ∧ partialSum X k.val - s.val ≤ (k.val - 2) * (101/100))

/-- The loop computes the exact partial sum to within 6.06 units, from below, and never overflows. -/
private theorem loop_spec (x : U64) (hx : x.val < 2^56) :
    samples.exp_series x ⦃ r =>
      0 ≤ partialSum (x.val / 2^64) 8 - r.val ∧ partialSum (x.val / 2^64) 8 - r.val ≤ 6 * (101/100) ⦄ := by
  unfold samples.exp_series samples.exp_series_loop
  apply loop.spec_decr_nat (measure := fun (_, _, k) => 8 - k.val) (inv := Inv x)
  · rintro ⟨t, s, k⟩ ⟨⟨hk, hk'⟩, ht, hs, ⟨ht0, ht1⟩, ⟨hs0, hs1⟩⟩
    unfold samples.exp_series_loop.body
    simp only
    have hi : t.val * x.val / 2^64 / k.val < 2^56 := by
      rw [Nat.div_div_eq_div_mul]
      apply Nat.div_lt_of_lt_mul
      nlinarith
    step*
    · rw [i_post] at t1_post
      obtain ⟨j, hj⟩ : ∃ j, k.val = j + 1 := ⟨k.val - 1, by scalar_tac⟩
      have hj1 : 1 ≤ j := by omega
      have err := round_error x.val t.val j hx hj1 _ (by simpa [hj] using ht0) (by simpa [hj] using ht1)
      rw [← term_succ, ← hj, ← t1_post] at err
      have hsum : partialSum (x.val / 2^64) k1.val =
          partialSum (x.val / 2^64) k.val + term (x.val / 2^64) k.val := by
        rw [k1_post]; exact Finset.sum_Ico_succ_top (by omega) _
      refine ⟨⟨by scalar_tac, by rw [t1_post]; exact hi, by rw [s1_post, k1_post]; scalar_tac, ?_, ?_⟩, by scalar_tac⟩
      · simpa [k1_post] using err
      · rw [hsum, s1_post, k1_post]
        push_cast
        constructor <;> linarith [err.1, err.2]
    · have : k.val = 8 := by scalar_tac
      rw [this] at hs0 hs1
      norm_num at hs0 hs1 ⊢
      exact ⟨hs0, hs1⟩
  · have h : term (x.val / 2^64) 1 = x.val := by simp [term]; field_simp
    refine ⟨by simp, hx, by simpa using hx, ?_, ?_⟩ <;> simp [partialSum, h]
    norm_num

/-- **S3.** For all `x < 2^56`, `exp_series x` returns (no overflow, no panic) some `r` with
`0 ≤ (e^X − 1)·2^64 − r < 8`, where `X = x / 2^64` and `e^X` is Mathlib's real exponential. -/
theorem exp_series_spec (x : U64) (hx : x.val < 2^56) :
    samples.exp_series x ⦃ r =>
      0 ≤ (Real.exp ((x.val : ℝ) / 2^64) - 1) * 2^64 - (r.val : ℝ) ∧
      (Real.exp ((x.val : ℝ) / 2^64) - 1) * 2^64 - (r.val : ℝ) < 8 ⦄ := by
  refine WP.spec_mono (loop_spec x hx) ?_
  rintro r ⟨h0, h1⟩
  set X : ℝ := (x.val : ℝ) / 2^64 with hX
  have hX0 : 0 ≤ X := by positivity
  have hX1 : X ≤ 1/2^8 := by
    have : (x.val:ℝ) ≤ 2^56 := by exact_mod_cast hx.le
    rw [hX, div_le_iff₀ (by positivity)]; norm_num; linarith
  have hsum : partialSum X 8 = (∑ i ∈ Finset.range 8, X^i / i.factorial - 1) * 2^64 := by
    rw [Finset.range_eq_Ico, Finset.sum_eq_sum_Ico_succ_bot (by norm_num)]
    simp only [partialSum, term, ← Finset.mul_sum]
    simp; ring
  have lower := Real.sum_le_exp_of_nonneg hX0 8
  have upper := Real.exp_bound' hX0 (by linarith) (n := 8) (by norm_num)
  have tail : X^8 * ((8:ℕ) + 1) / ((8:ℕ).factorial * (8:ℕ)) ≤ 1 / 2^64 := by
    have : X^8 ≤ (1/2^8)^8 := pow_le_pow_left₀ hX0 hX1 8
    norm_num [Nat.factorial] at this ⊢
    linarith
  rw [hsum] at h0 h1
  constructor <;> linarith

end ExpSeries
