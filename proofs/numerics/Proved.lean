-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What is proved. Each line pairs a translated function with the theorem about it. `#proved` fails if the theorem has a
gap or does not mention the function, and prints everything the theorem rests on. `proved.txt` holds the expected
output, and `tools/proofs-check.mjs` compares the two. -/
import Proofs.Meter
import Proofs.Mul64
import Proofs.Mul32

open Lean Elab Command in
/-- `#proved f by t`: `t` is a proved theorem, its statement is about `f`, and its assumptions are printed. -/
elab "#proved " f:ident " by " t:ident : command => do
  let env ← getEnv
  let fn ← liftCoreM (realizeGlobalConstNoOverload f)
  let thm ← liftCoreM (realizeGlobalConstNoOverload t)
  match env.find? thm with
  | some (.thmInfo info) =>
    unless info.type.getUsedConstants.contains fn do throwError "{thm} says nothing about {fn}"
    let axioms ← liftCoreM (collectAxioms thm)
    if axioms.contains ``sorryAx then throwError "{thm} has a gap"
    let names := (axioms.map toString).qsort (· < ·)
    logInfo m!"{fn} | {thm} | {", ".intercalate names.toList}"
  | _ => throwError "{thm} is not a theorem"

-- The crate `rezanova-numerics`: every public function.
#proved numerics.cost.words_of_bits by Meter.words_of_bits_spec
#proved numerics.cost.words by Meter.words_spec
#proved numerics.cost.plus by Meter.plus_spec
-- The work meters: `rezanova-bigint`'s, which the crate offers as its own.
#proved meters.rezanova_bigint.cost.Unmetered.Insts.Rezanova_bigintCostMeter.charge by Meter.unmetered_charge_spec
#proved meters.rezanova_bigint.cost.Counting.Insts.Rezanova_bigintCostMeter.charge by Meter.counting_charge_spec
#proved meters.rezanova_bigint.cost.Budget.Insts.Rezanova_bigintCostMeter.charge by Meter.budget_charge_spec

-- What the crate relies on in `rezanova-bigint` (roadmap, steps B1 to B5).
#proved bigint64.nat.mul.mul_basecase_into by Mul64.mul_basecase_into_spec
#proved bigint32.nat.mul.mul_basecase_into by Mul32.mul_basecase_into_spec
