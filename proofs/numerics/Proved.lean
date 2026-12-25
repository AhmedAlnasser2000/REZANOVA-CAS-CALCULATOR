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
import Proofs.Rounded
import Proofs.BallOps
import Proofs.BallDiv
import Proofs.BallBasics
import Proofs.BallWidth
import Proofs.SumWidth
import Proofs.SumRounded
import Proofs.Log
import Proofs.ReferenceExamples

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

-- Error bounds of 30 bits, gate N2.
#proved numerics.radius.Radius.not_below by Radii.not_below_spec
#proved numerics.radius.Radius.mantissa by Balls.radius_parts
#proved numerics.radius.Radius.exponent by Balls.radius_parts
#proved numerics.radius.Radius.is_zero by Balls.radius_is_zero_spec
#proved numerics.radius.Radius.to_dyadic by Radii.to_dyadic_spec
#proved numerics.radius.Radius.compare by Radii.compare_spec
#proved numerics.radius.Radius.Insts.CoreCmpPartialEqRadius.eq by Balls.radius_eq_spec
#proved numerics.radius.Radius.Insts.CoreCloneClone.clone by Balls.radius_clone

-- Rounded numbers, gate N2.
#proved numerics.rounded.Rounded.ZERO by Dyadics.rounded_zero_spec
#proved numerics.rounded.Rounded.impl.value by Balls.rounded_value
#proved numerics.rounded.Rounded.new_cost by Dyadics.rounded_new_cost_spec
#proved numerics.rounded.Rounded.new by Dyadics.rounded_new_spec
#proved numerics.rounded.Rounded.from_ratio_cost by Dyadics.rounded_from_ratio_cost_spec
#proved numerics.rounded.Rounded.from_ratio by Dyadics.rounded_from_ratio_spec
#proved numerics.rounded.Rounded.add_cost by Dyadics.rounded_add_cost_spec
#proved numerics.rounded.Rounded.add by Dyadics.rounded_add_spec
#proved numerics.rounded.Rounded.sub by Dyadics.rounded_sub_spec
#proved numerics.rounded.Rounded.mul_cost by Dyadics.rounded_mul_cost_spec
#proved numerics.rounded.Rounded.mul by Dyadics.rounded_mul_spec
#proved numerics.rounded.Rounded.div_cost by Dyadics.rounded_div_cost_spec
#proved numerics.rounded.Rounded.div by Dyadics.rounded_div_spec
#proved numerics.rounded.Rounded.mul_pow2_cost by Dyadics.rounded_mul_pow2_cost_spec
#proved numerics.rounded.Rounded.mul_pow2 by Dyadics.rounded_mul_pow2_spec
#proved numerics.rounded.Rounded.compare_cost by Dyadics.rounded_compare_cost_spec
#proved numerics.rounded.Rounded.compare by Dyadics.rounded_compare_spec
#proved numerics.rounded.Rounded.nearest_integer_cost by Dyadics.nearest_integer_cost_spec
#proved numerics.rounded.Rounded.nearest_integer by Dyadics.nearest_integer_spec
#proved numerics.rounded.Rounded.floor_log2_abs by Dyadics.rounded_floor_log2_abs_spec
#proved numerics.rounded.Rounded.Insts.CoreCloneClone.clone by Balls.rounded_clone
#proved numerics.rounded.Rounded.Insts.CoreCmpPartialEqRounded.eq by Balls.rounded_eq_spec

-- Balls, gate N2: the program gives the ball of the reference.
#proved numerics.ball.Ball.ZERO by Balls.zero_ball_spec
#proved numerics.ball.Ball.new by Balls.new_spec
#proved numerics.ball.Ball.exact by Balls.exact_ball_spec
#proved numerics.ball.Ball.impl.mid by Balls.ball_parts
#proved numerics.ball.Ball.impl.rad by Balls.ball_parts
#proved numerics.ball.Ball.is_exact by Balls.is_exact_spec
#proved numerics.ball.Ball.from_ratio_cost by Balls.from_ratio_cost_spec
#proved numerics.ball.Ball.from_ratio by Balls.from_ratio_spec
#proved numerics.ball.Ball.from_ends_cost by Balls.ends_cost_spec
#proved numerics.ball.Ball.from_ends by Balls.from_ends_spec
#proved numerics.ball.Ball.round_cost by Balls.round_cost_spec
#proved numerics.ball.Ball.round by Balls.round_ball_spec
#proved numerics.ball.Ball.neg_cost by Balls.neg_cost_spec
#proved numerics.ball.Ball.neg by Balls.neg_spec
#proved numerics.ball.Ball.mul_pow2_cost by Balls.mul_pow2_cost_spec
#proved numerics.ball.Ball.mul_pow2 by Balls.mul_pow2_spec
#proved numerics.ball.Ball.add_cost by Balls.add_cost_spec
#proved numerics.ball.Ball.add by Balls.add_spec
#proved numerics.ball.Ball.sub by Balls.sub_spec
#proved numerics.ball.Ball.mul_cost by Balls.mul_cost_spec
#proved numerics.ball.Ball.mul by Balls.mul_spec
#proved numerics.ball.Ball.div_cost by Balls.div_cost_spec
#proved numerics.ball.Ball.div by Balls.div_spec
#proved numerics.ball.Ball.sign by Balls.sign_spec
#proved numerics.ball.Ball.contains_cost by Balls.contains_cost_spec
#proved numerics.ball.Ball.contains by Balls.contains_spec
#proved numerics.ball.Ball.compare_cost by Balls.compare_cost_spec
#proved numerics.ball.Ball.compare by Balls.compare_ball_spec
#proved numerics.ball.Ball.size_cost by Balls.size_cost_spec
#proved numerics.ball.Ball.size_below by Balls.size_below_spec
#proved numerics.ball.Ball.size_above by Balls.size_above_spec
#proved numerics.ball.Ball.Insts.CoreCloneClone.clone by Balls.ball_clone
#proved numerics.ball.Ball.Insts.CoreCmpPartialEqBall.eq by Balls.ball_eq_spec

-- Long sums and the binary logarithm.
#proved numerics.rounded.Rounded.ONE by Sums.rounded_one_spec
#proved numerics.sum.MAX_PRODUCTS by Sums.max_products
#proved numerics.sum.Strided.Insts.CoreCloneClone.clone by Sums.strided_clone
#proved numerics.sum.Terms.Insts.CoreCloneClone.clone by Sums.terms_clone
#proved numerics.sum.Ball.sum_of_products_cost by Sums.ball_sum_cost_spec
#proved numerics.sum.Ball.sum_of_products by Sums.ball_sum_spec
#proved numerics.sum.Rounded.sum_of_products_cost by Sums.rounded_sum_cost_spec
#proved numerics.sum.Rounded.sum_of_products by Sums.rounded_sum_spec
#proved numerics.sum.Rounded.partial_sums_of_products_cost by Sums.partial_sums_cost_spec
#proved numerics.sum.Rounded.partial_sums_of_products by Sums.partial_sums_spec
#proved numerics.log2.Ball.log2_cost by Logs.log2_cost_spec
#proved numerics.log2.Ball.log2_low by Logs.log2_low_spec
#proved numerics.log2.Ball.log2_high by Logs.log2_high_spec
-- Every window gives the same sum, so the choice between them changes no answer.
#proved numerics.sum.filled by Sums.filled_spec

-- What the references promise, for all real numbers in the balls: the exact value is always inside, the answers are right,
-- the sign is decided whenever it can be, and the radius is at most 1 + 2^−20 times what it must be.
#proved Exact.addDisc by Exact.add_inside
#proved Exact.subDisc by Exact.sub_inside
#proved Exact.mulDisc by Exact.mul_inside
#proved Exact.divDisc by Exact.div_inside
#proved Exact.endsDisc by Exact.ends_inside
#proved Exact.around by Exact.round_inside
#proved Exact.signOf by Exact.sign_right
#proved Exact.signOf by Exact.sign_complete
#proved Exact.compareOf by Exact.compare_right
#proved Exact.sizeAbove by Exact.size_right
#proved Exact.addDisc by Exact.sum_width
#proved Exact.mulDisc by Exact.mul_width
#proved Exact.divDisc by Exact.div_width
#proved Exact.rnd by Exact.near_accurate
#proved Balls.disc by Balls.one_ball
-- The same for long sums and logarithms: every sum of numbers in the balls is inside, every partial sum is near the exact one,
-- and the bounds are on the right side of every logarithm in the ball.
#proved Exact.ballSum by Sums.ball_sum_inside
#proved Exact.roundedPart by Exact.part_near
#proved Exact.sumDisc by Exact.long_width
#proved Exact.counted by Exact.counted_sum
#proved Exact.LogLow by Exact.LogLow.below
#proved Exact.LogHigh by Exact.LogHigh.above

-- About all operations together: the charge comes before the work, whatever the work is; one value is one answer and
-- one charge; and the facts assumed about bigint do not contradict each other.
#proved Dyadics.chargeFirst by Dyadics.refused_before_work
#proved Dyadics.value by Dyadics.one_answer
#proved Costs.Is by Dyadics.one_charge
#proved Bigint.Facts by Bigint.facts_consistent
#names Dyadics.ops
