/- Two routes to "one number, one form". Checked with Lean 4.36.0 and the pinned Mathlib. -/
import Mathlib.Tactic
import Mathlib.Data.Dyadic.Basic

namespace Own
/-- The value of m·2^e as a rational number. -/
def value (m e : ℤ) : ℚ := m * 2^e

/-- "m is odd, or m = 0 and e = 0". -/
def Canon (m e : ℤ) : Prop := m % 2 = 1 ∨ (m = 0 ∧ e = 0)

private lemma le_case {m n e f : ℤ} (hm : m % 2 = 1) (hef : e ≤ f) (h : value m e = value n f) : e = f := by
  obtain ⟨k, rfl⟩ := Int.exists_add_of_le hef
  unfold value at h
  rw [zpow_add₀ two_ne_zero, zpow_natCast] at h
  have h2 : (2:ℚ)^e ≠ 0 := zpow_ne_zero _ two_ne_zero
  have h3 : m = n * 2^k := by
    have : (m:ℚ) = n * 2^k := mul_right_cancel₀ h2 (by rw [h]; ring)
    exact_mod_cast this
  rcases k with _ | k
  · simp
  · have : m = 2 * (n * 2^k) := by rw [h3, pow_succ]; ring
    omega

/-- Roadmap statement 3: equal values have equal fields. -/
theorem one_form {m n e f : ℤ} (ha : Canon m e) (hb : Canon n f) : value m e = value n f ↔ m = n ∧ e = f := by
  refine ⟨fun h => ?_, by rintro ⟨rfl, rfl⟩; rfl⟩
  have z : ∀ x : ℤ, (2:ℚ)^x ≠ 0 := fun x => zpow_ne_zero _ two_ne_zero
  rcases ha with hm | ⟨rfl, rfl⟩ <;> rcases hb with hn | ⟨rfl, rfl⟩
  · have hef : e = f := (le_total e f).elim (le_case hm · h) fun H => (le_case hn H h.symm).symm
    subst hef
    exact ⟨by exact_mod_cast mul_right_cancel₀ (z e) h, rfl⟩
  · have : m = 0 := by simpa [value, z] using h
    omega
  · have : n = 0 := by simpa [value, z] using h.symm
    omega
  · exact ⟨rfl, rfl⟩
#print axioms one_form
end Own

namespace Core
/-- The same through Lean core's type. Its exponent has the opposite sign: `ofOdd n k` is n·2^(-k). -/
theorem one_form_odd {m n e f : ℤ} (hm : m % 2 = 1) (hn : n % 2 = 1) :
    Own.value m e = Own.value n f ↔ m = n ∧ e = f := by
  have key : ∀ (a x : ℤ) (h : a % 2 = 1), (Dyadic.ofOdd a (-x) h).toRat = Own.value a x := by
    intro a x h; rw [Dyadic.toRat_ofOdd_eq_mul_two_pow, neg_neg]; rfl
  rw [← key m e hm, ← key n f hn, Dyadic.toRat_inj, Dyadic.ofOdd.injEq]
  omega
#print axioms one_form_odd
end Core
