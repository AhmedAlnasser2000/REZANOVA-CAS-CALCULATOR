-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What is proved about the crate `rezanova-numerics`. Each line pairs a translated function with the theorem about it
(`Proofs/Listing.lean`). `proved.txt` holds the expected output, and `tools/proofs-check.mjs` compares the two. -/
import Proofs.Listing
import Proofs.Meter
import Proofs.Model
import Proofs.Examples
import Proofs.Same
import Proofs.Sum
import Proofs.Product
import Proofs.Compare
import Proofs.FromRatio

-- The crate `rezanova-numerics`: every public function.
#proved numerics.cost.words_of_bits by Meter.words_of_bits_spec
#proved numerics.cost.words by Meter.words_spec
#proved numerics.cost.plus by Meter.plus_spec
#proved numerics.cost.one_pass by Costs.one_pass_spec
#proved numerics.cost.sum by Costs.sum_spec
#proved numerics.cost.product by Costs.product_figure
#proved numerics.cost.exact_division by Costs.exact_division_figure
#proved numerics.meter.Refusal.Insts.CoreConvertFromStop.from by Dyadics.refusal_from

-- `Dyadic`, gate N1.
#proved numerics.dyadic.Dyadic.ZERO by Dyadics.zero_spec
#proved numerics.dyadic.Dyadic.ONE by Dyadics.one_spec
#proved numerics.dyadic.Dyadic.new_cost by Dyadics.new_cost_spec
#proved numerics.dyadic.Dyadic.new by Dyadics.new_spec
#proved numerics.dyadic.Dyadic.mantissa by Dyadics.parts_spec
#proved numerics.dyadic.Dyadic.exponent by Dyadics.parts_spec
#proved numerics.dyadic.Dyadic.signum by Dyadics.signum_value
#proved numerics.dyadic.Dyadic.is_zero by Dyadics.is_zero_exact
#proved numerics.dyadic.Dyadic.floor_log2_abs by Dyadics.floor_log2_abs_spec
#proved numerics.dyadic.Dyadic.add_cost by Dyadics.add_cost_spec
#proved numerics.dyadic.Dyadic.add by Dyadics.add_spec
#proved numerics.dyadic.Dyadic.sub by Dyadics.sub_spec
#proved numerics.dyadic.Dyadic.midpoint_cost by Dyadics.midpoint_cost_spec
#proved numerics.dyadic.Dyadic.midpoint by Dyadics.midpoint_spec
#proved numerics.dyadic.Dyadic.mul_cost by Dyadics.mul_cost_spec
#proved numerics.dyadic.Dyadic.mul by Dyadics.mul_spec
#proved numerics.dyadic.Dyadic.mul_int_cost by Dyadics.mul_int_cost_spec
#proved numerics.dyadic.Dyadic.mul_int by Dyadics.mul_int_spec
#proved numerics.dyadic.Dyadic.mul_pow2_cost by Dyadics.mul_pow2_cost_spec
#proved numerics.dyadic.Dyadic.mul_pow2 by Dyadics.mul_pow2_spec
#proved numerics.dyadic.Dyadic.compare_cost by Dyadics.compare_cost_spec
#proved numerics.dyadic.Dyadic.compare by Dyadics.compare_spec
#proved numerics.dyadic.Dyadic.from_ratio_cost by Dyadics.from_ratio_cost_spec
#proved numerics.dyadic.Dyadic.from_ratio by Dyadics.from_ratio_spec
#proved numerics.dyadic.Dyadic.to_ratio_cost by Dyadics.to_ratio_cost_spec
#proved numerics.dyadic.Dyadic.to_ratio by Dyadics.to_ratio_spec
-- Written by `#[derive(…)]`: copying a number, and `==`.
#proved numerics.dyadic.Dyadic.Insts.CoreCloneClone.clone by Dyadics.clone_spec
#proved numerics.dyadic.Dyadic.Insts.CoreCmpPartialEqDyadic.eq by Dyadics.eq_spec

-- About all operations together: the charge comes before the work, whatever the work is; one value is one answer and
-- one charge; and the facts assumed about bigint do not contradict each other.
#proved Dyadics.chargeFirst by Dyadics.refused_before_work
#proved Dyadics.value by Dyadics.one_answer
#proved Costs.Is by Dyadics.one_charge
#proved Bigint.Facts by Bigint.facts_consistent
#names Dyadics.ops
