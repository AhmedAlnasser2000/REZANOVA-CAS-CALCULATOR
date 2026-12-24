/- S2: `rad_mul` (samples/src/lib.rs), about the translation in `Gen/Samples.lean`. -/
import Aeneas
import Mathlib.Basic.Real.Basic
import Mathlib.Tactic
import Gen.Samples
open Aeneas Aeneas.Std Result

namespace RadMul

/-- The same bounds in whole numbers, for `p = a·b`. -/
private theorem nat_spec (a b : U32)
    (ha : 2^29 ≤ a.val ∧ a.val < 2^30) (hb : 2^29 ≤ b.val ∧ b.val < 2^30) :
    samples.rad_mul a b ⦃ (r, e) =>
      (2^29 ≤ r.val ∧ r.val < 2^30) ∧ a.val * b.val ≤ r.val * 2^e.val ∧
      r.val * 2^e.val * 2^29 ≤ a.val * b.val * 2^29 + a.val * b.val ⦄ := by
  obtain ⟨ha, ha'⟩ := ha
  obtain ⟨hb, hb'⟩ := hb
  unfold samples.rad_mul
  step* 4
  have hi : i.val = a.val := by simp [i_post]
  have hi1 : i1.val = b.val := by simp [i1_post]
  rw [hi, hi1] at p_post
  have hp0 : 2^58 ≤ p.val := by rw [p_post]; nlinarith
  have hp1 : p.val ≤ 2^60 - 2^31 + 1 := by
    have : a.val * b.val ≤ (2^30 - 1) * (2^30 - 1) := Nat.mul_le_mul (by scalar_tac) (by scalar_tac)
    rw [p_post]; omega
  have hi2 : i2.val = 2^59 := by rw [i2_post]; simp [U64.size, U64.numBits]
  rw [← p_post]
  clear i_post i1_post i2_post i2_post1 hi hi1 p_post
  by_cases h : p ≥ i2
  · have h' : i2.val ≤ p.val := h
    simp only [h, ite_true]
    step*
    simp_all [U64.size, U64.numBits, UScalar.eq_equiv, Nat.shiftRight_eq_div_pow]
    omega
  · have h' : p.val < i2.val := by simpa using h
    simp only [h, ite_false]
    step*
    · simp_all [U64.size, U64.numBits, U32.size, U32.numBits, UScalar.eq_equiv, Nat.shiftRight_eq_div_pow]
      omega
    · simp_all [U64.size, U64.numBits, UScalar.eq_equiv, Nat.shiftRight_eq_div_pow]
      omega

/-- **S2.** For all `2^29 ≤ a, b < 2^30`, `rad_mul a b` returns (no overflow, no panic) some `(r, e)` with
`2^29 ≤ r < 2^30` and `a·b ≤ r·2^e ≤ a·b + a·b / 2^29` over the reals. -/
theorem rad_mul_spec (a b : U32)
    (ha : 2^29 ≤ a.val ∧ a.val < 2^30) (hb : 2^29 ≤ b.val ∧ b.val < 2^30) :
    samples.rad_mul a b ⦃ (r, e) =>
      (2^29 ≤ r.val ∧ r.val < 2^30) ∧
      (a.val : ℝ) * (b.val : ℝ) ≤ (r.val : ℝ) * 2^e.val ∧
      (r.val : ℝ) * 2^e.val ≤ (a.val : ℝ) * (b.val : ℝ) + (a.val : ℝ) * (b.val : ℝ) / 2^29 ⦄ := by
  refine WP.spec_mono (nat_spec a b ha hb) ?_
  rintro ⟨r, e⟩ ⟨hr, h1, h2⟩
  refine ⟨hr, by exact_mod_cast h1, ?_⟩
  have h2' : (r.val : ℝ) * 2^e.val * 2^29 ≤ a.val * b.val * 2^29 + a.val * b.val := by exact_mod_cast h2
  rw [← sub_le_iff_le_add', le_div_iff₀ (by positivity)]
  linarith
end RadMul
