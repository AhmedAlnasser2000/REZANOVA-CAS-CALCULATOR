-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The facts that our crate's proofs rest on, for bigint's own code with 64-bit digits: numbers, comparison and shifts
(step B1), `Fixed`, the memory of long sums, and sums. -/
import Aeneas
import Mathlib.Tactic
import Proofs.BigInt64
import Proofs.Fixed64
import Proofs.Load64
import Proofs.FixedMul64
import Proofs.Signed64
import Proofs.Quotient64
open Aeneas Aeneas.Std Result
open integer64 Bigint Digits

namespace BigInt64

-- <digit size>
-- Nothing here depends on the size itself; the marks ask for the twin with the other size.
-- </digit size>

/-- bigint's operations, as they are translated with this digit size. The product is not proved
yet: here it only fails. -/
noncomputable def ops : Ops where
  T := Big
  zero := integer64.integers.zero
  one := integer64.integers.one
  from_i64 := integer64.integers.from_i64
  clone := integer64.integers.copy
  is_zero := integer64.integers.is_zero
  is_odd := integer64.integers.is_odd
  signum := integer64.integers.signum
  top_bits := integer64.integers.top_bits
  bit_len := integer64.integers.bit_len
  trailing_zeros := integer64.integers.trailing_zeros
  eq := integer64.integers.equal
  cmp := integer64.integers.compare
  shl := integer64.integers.shl
  shr_floor := integer64.integers.shr_floor
  neg := integer64.integers.negative
  add := integer64.integers.sum
  sub := integer64.integers.difference
  mul _ _ := fail .panic
  div_rem := integer64.integers.quotient_and_remainder
  Fix := Fixed64.Fix
  fix_zero := integer64.windows.zero
  fix_from_abs := integer64.windows.from_abs
  fix_set_mul := integer64.windows.set_mul
  fix_shr := integer64.windows.shr
  fix_add_shl := integer64.windows.add_shl
  fix_sub_shl := integer64.windows.sub_shl
  fix_to_bigint_signed := integer64.windows.to_bigint_signed

/-- **The facts A1 to A4 (step B1), A5 (sums), A6 (the basic division) and A7 (`Fixed`) hold for bigint's own code.** -/
noncomputable def known : Known ops where
  val := val
  fine := Fine
  size := size_fact
  zero := zero_fact
  one := one_fact
  from_i64 := from_i64_fact
  clone := fun {x} _ => clone_fact x
  is_zero := is_zero_fact
  is_odd := is_odd_fact
  signum := signum_fact
  top_bits := top_bits_fact
  bit_len := bit_len_fact
  trailing_zeros := trailing_zeros_fact
  eq := eq_fact
  cmp := cmp_fact
  shl := shl_fact
  shr_floor := fun k => shr_floor_fact k
  neg := negative_fact
  add := sum_fact
  sub := difference_fact
  long_division := DivWhole64.Recursive
  div_rem_if := quotient_and_remainder_fact
  nat := Fixed64.nat
  nat_lt := Fixed64.nat_lt
  fix_zero := fun h => (of_spec (Fixed64.zero_spec h)).imp fun _ h => ⟨h.1, h.2.1⟩
  fix_from_abs := fun h hx => by
    obtain ⟨r, hr, hv⟩ := of_spec (Load64.from_abs_spec h hx)
    refine ⟨r, hr, ?_⟩
    cases r <;> exact hv
  fix_set_mul := fun x a b h1 h2 h3 h4 => of_spec (FixedMul64.set_mul_spec x a b h1 h2 h3 h4)
  fix_shr := fun x k h => of_spec (Load64.shr_spec x k h)
  fix_add_shl := fun x a k h1 h2 h3 => of_spec (Fixed64.add_shl_spec x a k h1 h2 h3)
  fix_sub_shl := fun x a k h1 h2 h3 => of_spec (Fixed64.sub_shl_spec x a k h1 h2 h3)
  fix_to_bigint_signed := fun x h => of_spec (Load64.to_bigint_signed_spec x h)

/-- The same, as a theorem for the list of what is proved. -/
theorem step_b1 : Nonempty (Known ops) := ⟨known⟩

end BigInt64
