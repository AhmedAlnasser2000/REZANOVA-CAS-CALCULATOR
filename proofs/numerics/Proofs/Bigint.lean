-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What our crate uses of `rezanova-bigint`, and the facts its proofs use about it (ASSUMPTIONS.md, A1 to A6).

The facts are one structure, `Facts`, about any set of operations `Ops`. So nothing here is a Lean axiom:
- a theorem about our crate takes the facts as a hypothesis;
- `Model.lean` proves that the facts do not contradict each other;
- `BigInt64.lean` proves the facts A1 to A4 about bigint's translated code, for both digit sizes.

Every fact has a size limit. Without one, "addition is exact" and "the 64-bit length is exact" contradict each other. -/
import Aeneas
import Mathlib.Tactic
import Mathlib.Data.Nat.Size
open Aeneas Aeneas.Std Result

namespace Bigint

/-- The number of bits of the absolute value; 0 for zero. -/
def bits (z : ℤ) : ℕ := if z = 0 then 0 else Nat.log2 z.natAbs + 1

/-- A division that never reaches bigint's recursive method, at either digit size: the divisor has at most 3,008 bits, or the
quotient at most about 2,976. -/
def ShortDivision (x y : ℤ) : Prop := bits y ≤ 3008 ∨ bits x ≤ bits y + 2976

/-- The 64 highest bits of the absolute value, the highest set bit on top, and whether anything is left below them. -/
def TopBits (z : ℤ) (r : U64 × Bool) : Prop :=
  r.1.val = z.natAbs * 2^64 / 2^(bits z) ∧ (r.2 = true ↔ ¬ 2^(bits z) ∣ z.natAbs * 2^64)

/-- Sizes of a `Fixed` that we use, in digits of 32 bits: a whole number of 64-bit words, and not many. -/
def Size (D : Usize) : Prop := 0 < D.val ∧ D.val % 2 = 0 ∧ D.val ≤ 64

/-- The number that 32·D bits stand for in two's complement. -/
def signed (D n : ℕ) : ℤ := if 2 * n < 2^(32 * D) then n else n - 2^(32 * D)

/-- The operations of `BigInt` and `Fixed` that our crate calls. -/
structure Ops where
  T : Type
  zero : Result T
  one : Result T
  from_i64 : I64 → Result T
  clone : T → Result T
  is_zero : T → Result Bool
  is_odd : T → Result Bool
  signum : T → Result I32
  top_bits : T → Result (U64 × Bool)
  bit_len : T → Result U64
  trailing_zeros : T → Result (Option U64)
  eq : T → T → Result Bool
  cmp : T → T → Result Ordering
  shl : T → U64 → Result T
  shr_floor : T → U64 → Result T
  neg : T → Result T
  add : T → T → Result T
  sub : T → T → Result T
  mul : T → T → Result T
  div_cmp : T → T → Result (Option (T × Ordering))
  Fix : Usize → Type
  fix_zero : (D : Usize) → Result (Fix D)
  fix_from_abs : (D : Usize) → T → Result (Option (Fix D))
  fix_set_mul : {D A B : Usize} → Fix D → Fix A → Fix B → Result (Fix D)
  fix_shr : {D : Usize} → Fix D → U32 → Result (Bool × Fix D)
  fix_add_shl : {D A : Usize} → Fix D → Fix A → U32 → Result (Fix D)
  fix_sub_shl : {D A : Usize} → Fix D → Fix A → U32 → Result (Fix D)
  fix_to_bigint_signed : {D : Usize} → Fix D → Result T

/-- The facts of step B1, A1 to A4, sums and the basic division, A5 and A6, and those about `Fixed`, A7. They are proved about bigint's own code, for both digit sizes (`BigInt64.lean`).
`fine x` says that `x` is stored as `rezanova-bigint` stores its numbers and fits in a real memory
(below 2^50 bits); `val x` is the integer it stands for. An operation that makes a new number promises something only
up to 2^30 bits, which is four times our crate's own limit. -/
structure Known (O : Ops) where
  val : O.T → ℤ
  fine : O.T → Prop
  size : ∀ {x}, fine x → bits (val x) < 2^50
  -- A1, constants, small numbers and copies.
  zero : ∃ x, O.zero = ok x ∧ fine x ∧ val x = 0
  one : ∃ x, O.one = ok x ∧ fine x ∧ val x = 1
  from_i64 : ∀ k, ∃ x, O.from_i64 k = ok x ∧ fine x ∧ val x = k.val
  clone : ∀ {x}, fine x → O.clone x = ok x
  -- A2, reading a number.
  is_zero : ∀ {x}, fine x → O.is_zero x = ok (decide (val x = 0))
  is_odd : ∀ {x}, fine x → O.is_odd x = ok (decide (val x % 2 = 1))
  signum : ∀ {x}, fine x → ∃ s, O.signum x = ok s ∧ s.val = (val x).sign
  top_bits : ∀ {x}, fine x → ∃ r, O.top_bits x = ok r ∧ TopBits (val x) r
  bit_len : ∀ {x}, fine x → ∃ n, O.bit_len x = ok n ∧ n.val = bits (val x)
  trailing_zeros : ∀ {x}, fine x → ∃ r, O.trailing_zeros x = ok r ∧
    match r with
    | none => val x = 0
    | some z => val x ≠ 0 ∧ (2:ℤ)^z.val ∣ val x ∧ ¬ (2:ℤ)^(z.val + 1) ∣ val x
  -- A3, comparing two numbers.
  eq : ∀ {x y}, fine x → fine y → O.eq x y = ok (decide (val x = val y))
  cmp : ∀ {x y}, fine x → fine y → O.cmp x y = ok (compare (val x) (val y))
  -- A4, shifts.
  shl : ∀ {x} {k : U64}, fine x → bits (val x) + k.val ≤ 2^30 →
    ∃ y, O.shl x k = ok y ∧ fine y ∧ val y = val x * 2^k.val
  shr_floor : ∀ {x} (k : U64), fine x → ∃ y, O.shr_floor x k = ok y ∧ fine y ∧ val y = val x / 2^k.val
  -- A5, the negative, the sum and the difference.
  neg : ∀ {x}, fine x → ∃ y, O.neg x = ok y ∧ fine y ∧ val y = - val x
  add : ∀ {x y}, fine x → fine y → bits (val x) ≤ 2^30 → bits (val y) ≤ 2^30 →
    ∃ z, O.add x y = ok z ∧ fine z ∧ val z = val x + val y
  sub : ∀ {x y}, fine x → fine y → bits (val x) ≤ 2^30 → bits (val y) ≤ 2^30 →
    ∃ z, O.sub x y = ok z ∧ fine z ∧ val z = val x - val y
  -- A6, the basic division. `long_division` says that the recursive method for long numbers is exact; it is assumed.
  long_division : Prop
  div_cmp_if : ∀ {x y}, fine x → fine y → bits (val x) ≤ 2^30 → val y ≠ 0 → ShortDivision (val x) (val y) ∨ long_division →
    ∃ q o, O.div_cmp x y = ok (some (q, o)) ∧ fine q ∧ val q = Int.tdiv (val x) (val y) ∧ o = compare ((val x : ℚ) / val y) (val q)
  -- A7, `Fixed`: a natural number of 32·D bits in place.
  nat : ∀ {D}, O.Fix D → ℕ
  nat_lt : ∀ {D} (x : O.Fix D), nat x < 2^(32 * D.val)
  fix_zero : ∀ {D}, Size D → ∃ x, O.fix_zero D = ok x ∧ nat x = 0
  fix_from_abs : ∀ {D x}, Size D → fine x → ∃ r, O.fix_from_abs D x = ok r ∧
    match r with
    | none => 32 * D.val < bits (val x)
    | some y => nat y = (val x).natAbs
  fix_set_mul : ∀ {D A B} (x : O.Fix D) (a : O.Fix A) (b : O.Fix B), D.val = A.val + B.val → A.val ≤ 16 → B.val ≤ 16 → A.val % 2 = 0 →
    ∃ r, O.fix_set_mul x a b = ok r ∧ nat r = nat a * nat b
  fix_shr : ∀ {D} (x : O.Fix D) (k : U32), D.val ≤ 64 → ∃ r, O.fix_shr x k = ok r ∧ nat r.2 = nat x / 2^k.val
  fix_add_shl : ∀ {D A} (x : O.Fix D) (a : O.Fix A) (k : U32), A.val ≤ D.val → k.val < 32 * D.val → D.val ≤ 64 →
    ∃ r, O.fix_add_shl x a k = ok r ∧ (nat r : ℤ) ≡ nat x + nat a * 2^k.val [ZMOD 2^(32 * D.val)]
  fix_sub_shl : ∀ {D A} (x : O.Fix D) (a : O.Fix A) (k : U32), A.val ≤ D.val → k.val < 32 * D.val → D.val ≤ 64 →
    ∃ r, O.fix_sub_shl x a k = ok r ∧ (nat r : ℤ) ≡ nat x - nat a * 2^k.val [ZMOD 2^(32 * D.val)]
  fix_to_bigint_signed : ∀ {D} (x : O.Fix D), Size D → ∃ r, O.fix_to_bigint_signed x = ok r ∧ fine r ∧ val r = signed D.val (nat x)

/-- All facts: those that are proved, and what is still assumed about products and long divisions (A6). -/
structure Facts (O : Ops) extends Known O where
  -- A6, products and the recursive method of division.
  mul : ∀ {x y}, fine x → fine y → bits (val x) + bits (val y) ≤ 2^30 →
    ∃ z, O.mul x y = ok z ∧ fine z ∧ val z = val x * val y
  long : long_division

/-- Division is exact, for every length: the quotient rounded toward zero, and how the exact fraction compares with it. -/
theorem Facts.div_cmp {O : Ops} (H : Facts O) {x y : O.T} (hx : H.fine x) (hy : H.fine y) (bx : bits (H.val x) ≤ 2^30) (h0 : H.val y ≠ 0) :
    ∃ q o, O.div_cmp x y = ok (some (q, o)) ∧ H.fine q ∧ H.val q = Int.tdiv (H.val x) (H.val y) ∧
      o = compare ((H.val x : ℚ) / H.val y) (H.val q) :=
  H.div_cmp_if hx hy bx h0 (Or.inr H.long)

/-- The exact fraction is the quotient and what is left, over the divisor. -/
theorem fraction_split (x : ℤ) {y : ℤ} (h0 : y ≠ 0) : (x : ℚ) / y = (Int.tdiv x y : ℤ) + ((Int.tmod x y : ℤ) : ℚ) / y := by
  have hy : (y : ℚ) ≠ 0 := by exact_mod_cast h0
  have h := congrArg (Int.cast : ℤ → ℚ) (Int.tdiv_mul_add_tmod x y)
  push_cast at h
  rw [eq_comm, ← h, add_div, mul_div_cancel_right₀ _ hy]

/-- How the exact fraction compares with the quotient, from what is left. -/
theorem side_of_rest (x : ℤ) {y : ℤ} (h0 : y ≠ 0) : compare ((x : ℚ) / y) ((Int.tdiv x y : ℤ) : ℚ) =
    if Int.tmod x y = 0 then .eq else if 0 < ((Int.tmod x y : ℤ) : ℚ) / y then .gt else .lt := by
  have hy : (y : ℚ) ≠ 0 := by exact_mod_cast h0
  rw [fraction_split x h0]
  split
  · next h => exact compare_eq_iff_eq.mpr (by rw [h]; simp)
  · next h =>
    have h : ((Int.tmod x y : ℤ) : ℚ) / y ≠ 0 := div_ne_zero (by exact_mod_cast h) hy
    split
    · next hp => exact compare_gt_iff_gt.mpr (by linarith)
    · next hp => exact compare_lt_iff_lt.mpr (by have := lt_of_le_of_ne (not_lt.mp hp) h; linarith)

/-- A program that meets a postcondition returns a result that meets it. -/
theorem of_spec {α : Type} {x : Result α} {p : α → Prop} (h : x ⦃ v => p v ⦄) : ∃ v, x = ok v ∧ p v := by
  cases x with
  | ret v => exact ⟨v, rfl, (WP.spec_ok v).mp h⟩
  | vis i k => exact absurd h (by simp)
  | div => exact absurd h (by simp)

/-! ### Bit lengths -/

theorem bits_zero : bits 0 = 0 := rfl

theorem bits_pos {z : ℤ} (h : z ≠ 0) : 0 < bits z := by simp [bits, h]

theorem bits_eq_zero {z : ℤ} : bits z = 0 ↔ z = 0 := by
  constructor
  · intro h; by_contra hz; exact absurd h (bits_pos hz).ne'
  · rintro rfl; rfl

/-- `bits z ≤ n` says |z| < 2^n. -/
theorem bits_le {z : ℤ} {n : ℕ} : bits z ≤ n ↔ z.natAbs < 2^n := by
  unfold bits
  split
  · next h => simp [h]
  · next h =>
    have : z.natAbs ≠ 0 := by simpa using h
    rw [Nat.succ_le_iff, Nat.log2_lt this]

theorem lt_two_pow_bits (z : ℤ) : z.natAbs < 2^(bits z) := bits_le.mp le_rfl

/-- The lower side: 2^(bits z − 1) ≤ |z|. -/
theorem two_pow_le {z : ℤ} (h : z ≠ 0) : 2^(bits z - 1) ≤ z.natAbs := by
  by_contra hlt
  have := bits_le.mpr (not_le.mp hlt)
  have := bits_pos h
  omega

/-- The bit length is the only n with 2^(n−1) ≤ |z| < 2^n. -/
theorem bits_unique {z : ℤ} {n : ℕ} (h1 : 2^n ≤ z.natAbs) (h2 : z.natAbs < 2^(n+1)) : bits z = n + 1 := by
  have a := bits_le.mpr h2
  have : ¬ bits z ≤ n := fun h => absurd (bits_le.mp h) (not_lt.mpr h1)
  omega

theorem bits_neg (z : ℤ) : bits (-z) = bits z := by simp [bits]

theorem bits_mul_le (a b : ℤ) : bits (a * b) ≤ bits a + bits b := by
  rw [bits_le, Int.natAbs_mul, pow_add]
  exact Nat.mul_lt_mul'' (lt_two_pow_bits a) (lt_two_pow_bits b)

/-- A shift to the left by k bits makes a number k bits longer. -/
theorem bits_shift {z : ℤ} (h : z ≠ 0) (k : ℕ) : bits (z * 2^k) = bits z + k := by
  have hp := bits_pos h
  have e : (z * 2^k).natAbs = z.natAbs * 2^k := by simp [Int.natAbs_mul, Int.natAbs_pow]
  have h1 := two_pow_le h
  have h2 := lt_two_pow_bits z
  have : bits (z * 2^k) = (bits z - 1 + k) + 1 := by
    apply bits_unique
    · rw [e, pow_add]; exact Nat.mul_le_mul_right _ h1
    · rw [e, show bits z - 1 + k + 1 = bits z + k by omega, pow_add]
      exact Nat.mul_lt_mul_of_pos_right h2 (by positivity)
  omega

theorem bits_add_le {a b : ℤ} {n : ℕ} (ha : bits a ≤ n) (hb : bits b ≤ n) : bits (a + b) ≤ n + 1 := by
  rw [bits_le] at *
  have := Int.natAbs_add_le a b
  rw [pow_succ]; omega

/-- A divisor is not longer than the number it divides. -/
theorem bits_dvd_le {a b : ℤ} (h : a ∣ b) (hb : b ≠ 0) : bits a ≤ bits b := by
  rw [bits_le]
  have := Nat.le_of_dvd (Int.natAbs_pos.mpr hb) (Int.natAbs_dvd_natAbs.mpr h)
  exact lt_of_le_of_lt this (lt_two_pow_bits b)

end Bigint
