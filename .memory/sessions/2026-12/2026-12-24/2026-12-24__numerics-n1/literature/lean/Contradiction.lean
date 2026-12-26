import Mathlib.Tactic
import Mathlib.Data.Nat.Size
/-- Mine, not the reader's: a type of integers whose addition is exact for ALL inputs, and whose bit length is exact
for ALL inputs but always below some K (2^64 for a `u64`), cannot exist. -/
theorem no_such_type (K : ℕ) (B : Type) (val : B → ℤ) (add : B → B → B) (one : B) (bits : B → ℕ)
    (h1 : val one = 1) (hadd : ∀ a b, val (add a b) = val a + val b)
    (hbits : ∀ a, bits a = Nat.size (val a).natAbs) (hK : ∀ a, bits a < K) : False := by
  have grow : ∀ n : ℕ, ∃ x, val x = 2^n := by
    intro n; induction n with
    | zero => exact ⟨one, by simp [h1]⟩
    | succ n ih => obtain ⟨x, hx⟩ := ih; exact ⟨add x x, by rw [hadd, hx]; ring⟩
  obtain ⟨x, hx⟩ := grow K
  have h := hK x
  rw [hbits, hx, Int.natAbs_pow] at h
  exact absurd (Nat.lt_size.mpr (le_refl (2 ^ K))) (by simpa using h.le)
#print axioms no_such_type
