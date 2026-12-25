-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What is proved about `rezanova-bigint`, as `Proved.lean` lists it for our own crate. -/
import Proofs.Listing
import Proofs.BigintMeters
import Proofs.Mul64
import Proofs.Mul32
import Proofs.Square64
import Proofs.Square32
import Proofs.Div64
import Proofs.Div32

-- The work meters: `rezanova-bigint`'s, which the crate offers as its own.
#proved meters.rezanova_bigint.cost.Unmetered.Insts.Rezanova_bigintCostMeter.charge by Meter.unmetered_charge_spec
#proved meters.rezanova_bigint.cost.Counting.Insts.Rezanova_bigintCostMeter.charge by Meter.counting_charge_spec
#proved meters.rezanova_bigint.cost.Budget.Insts.Rezanova_bigintCostMeter.charge by Meter.budget_charge_spec

-- What the crate relies on in `rezanova-bigint` (roadmap, steps B1 to B5).
#proved bigint64.nat.mul.mul_basecase_into by Mul64.mul_basecase_into_spec
#proved bigint32.nat.mul.mul_basecase_into by Mul32.mul_basecase_into_spec
#proved bigint64.nat.mul.square_basecase_into by Square64.square_basecase_into_spec
#proved bigint32.nat.mul.square_basecase_into by Square32.square_basecase_into_spec
#proved bigint64.limb.reciprocal_word by Div64.reciprocal_word_spec
#proved bigint32.limb.reciprocal_word by Div32.reciprocal_word_spec
#proved bigint64.limb.div_2by1 by Div64.div_2by1_spec
#proved bigint32.limb.div_2by1 by Div32.div_2by1_spec
#proved bigint64.limb.reciprocal_3by2 by Div64.reciprocal_3by2_spec
#proved bigint32.limb.reciprocal_3by2 by Div32.reciprocal_3by2_spec
#proved bigint64.limb.div_3by2 by Div64.div_3by2_spec
#proved bigint32.limb.div_3by2 by Div32.div_3by2_spec
#proved bigint64.nat.div.submul by Div64.submul_spec
#proved bigint32.nat.div.submul by Div32.submul_spec
