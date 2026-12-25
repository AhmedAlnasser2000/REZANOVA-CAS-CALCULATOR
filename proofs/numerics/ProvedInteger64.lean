-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What is proved about `BigInt` in `rezanova-bigint` with 64-bit digits (step B1), and about its negative, sum, difference and basic
division (step B2), as `Proved.lean` lists it for our own crate. -/
import Proofs.Listing
import Proofs.BigInt64
import Proofs.Sub64
import Proofs.Known64

#proved integer64.integers.zero by BigInt64.zero_fact
#proved integer64.integers.one by BigInt64.one_fact
#proved integer64.integers.from_i64 by BigInt64.from_i64_fact
#proved integer64.integers.copy by BigInt64.clone_fact
#proved integer64.integers.is_zero by BigInt64.is_zero_fact
#proved integer64.integers.is_odd by BigInt64.is_odd_fact
#proved integer64.integers.signum by BigInt64.signum_fact
#proved integer64.integers.top_bits by BigInt64.top_bits_fact
#proved integer64.integers.bit_len by BigInt64.bit_len_fact
#proved integer64.integers.trailing_zeros by BigInt64.trailing_zeros_fact
#proved integer64.integers.equal by BigInt64.eq_fact
#proved integer64.integers.compare by BigInt64.cmp_fact
#proved integer64.integers.shl by BigInt64.shl_fact
#proved integer64.integers.shr_floor by BigInt64.shr_floor_fact
#proved integer64.integers.negative by BigInt64.negative_fact
#proved integer64.integers.sum by BigInt64.sum_fact
#proved integer64.integers.difference by BigInt64.difference_fact
#proved integer64.integers.quotient by BigInt64.quotient_fact
#proved integer64.integers.quotient_and_remainder by BigInt64.quotient_and_remainder_fact
#proved integer64.integers.quotient_and_remainder by BigInt64.quotient_zero
#proved BigInt64.ops by BigInt64.step_b1
#proved BigInt64.val by BigInt64.stored_once
#proved integer64.rezanova_bigint.nat.add.add by Nat64.add_spec
#proved integer64.rezanova_bigint.nat.add.sub by Nat64.sub_spec

-- The basic division, from three digits by two up to every length. The recursive method is assumed (`Recursive`).
#proved integer64.rezanova_bigint.limb.reciprocal_word by Div64.reciprocal_word_spec
#proved integer64.rezanova_bigint.limb.div_2by1 by Div64.div_2by1_spec
#proved integer64.rezanova_bigint.limb.reciprocal_3by2 by Div64.reciprocal_3by2_spec
#proved integer64.rezanova_bigint.limb.div_3by2 by Div64.div_3by2_spec
#proved integer64.rezanova_bigint.nat.div.submul by Div64.submul_spec
#proved integer64.rezanova_bigint.nat.div.quotient_digit by Div64.quotient_digit_spec
#proved integer64.rezanova_bigint.nat.div.knuth_digits by Div64.knuth_digits_spec
#proved integer64.rezanova_bigint.nat.div.LimbDivisor.div_rem by DivSmall64.div_rem_spec
#proved integer64.rezanova_bigint.nat.div.choose_div by DivWhole64.choose_div_spec
#proved integer64.rezanova_bigint.nat.div.div_rem by DivWhole64.div_rem_spec
#proved integer64.rezanova_bigint.nat.div.div_left by DivWhole64.div_left_spec

-- `Fixed`, the memory of a long sum (gate N2). Its own digits have 32 bits in every build.
#proved integer64.windows.zero by Fixed64.zero_spec
#proved integer64.windows.from_abs by Load64.from_abs_spec
#proved integer64.windows.set_mul by FixedMul64.set_mul_spec
#proved integer64.windows.shr by Load64.shr_spec
#proved integer64.windows.add_shl by Fixed64.add_shl_spec
#proved integer64.windows.sub_shl by Fixed64.sub_shl_spec
#proved integer64.windows.to_bigint_signed by Load64.to_bigint_signed_spec
