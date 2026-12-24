-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- What is proved. Each line pairs a translated function with the theorem about it. `#proved` fails if the theorem has a
gap or does not mention the function, and prints everything the theorem rests on, and the conditions it sets on its
inputs. `proved.txt` holds the expected output, and `tools/proofs-check.mjs` compares the two. -/
import Proofs.Meter
import Proofs.Mul64
import Proofs.Mul32
import Proofs.Model
import Proofs.Examples
import Proofs.Same
import Proofs.Sum
import Proofs.Product
import Proofs.Compare
import Proofs.FromRatio

open Lean Elab Command Meta

/-- The assumptions of a theorem. The functions of `BigInt` that Lean knows by name and type only are one entry,
`Dyadics.ops`, when the theorem is about them all; `Bigint.Facts` is what the theorem assumes about them. -/
def assumptions (thm : Name) (type : Expr) : CoreM (List String) := do
  let mut names := (← collectAxioms thm).toList
  let used := type.getUsedConstants
  if used.contains ``Dyadics.ops then
    let group := (← collectAxioms ``Dyadics.ops).filter (not <| [``propext, ``Classical.choice, ``Quot.sound].contains ·)
    names := ``Dyadics.ops :: names.filter (not <| group.contains ·)
  if used.contains ``Bigint.Facts && thm != ``Bigint.facts_consistent then names := ``Bigint.Facts :: names
  return (names.toArray.map toString).qsort (· < ·) |>.toList

/-- The heads of a theorem's conditions, each once, in order. -/
def conditions (type : Expr) : MetaM (List String) :=
  forallTelescope type fun xs _ => do
    let mut heads := #[]
    for x in xs do
      let t ← inferType x
      if ← isProp t then
        let text := toString (← ppExpr t)
        let head := match t.getAppFn with
          | .const n _ => toString n
          | .proj s i _ => s!"{s}.{i}"
          | _ => text
        unless heads.contains head do heads := heads.push head
    return heads.toList

/-- `#proved f by t`: `t` is a proved theorem, its statement is about `f`; its assumptions and conditions are printed. -/
elab "#proved " f:ident " by " t:ident : command => do
  let env ← getEnv
  let fn ← liftCoreM (realizeGlobalConstNoOverload f)
  let thm ← liftCoreM (realizeGlobalConstNoOverload t)
  match env.find? thm with
  | some (.thmInfo info) =>
    unless info.type.getUsedConstants.contains fn do throwError "{thm} says nothing about {fn}"
    let names ← liftCoreM (assumptions thm info.type)
    if names.contains (toString ``sorryAx) then throwError "{thm} has a gap"
    let given ← liftTermElabM (conditions info.type)
    logInfo m!"{fn} | {thm} | {if names.isEmpty then "nothing" else ", ".intercalate names} | {if given.isEmpty then "always" else ", ".intercalate given}"
  | _ => throwError "{thm} is not a theorem"

/-- `#names f`: prints the names Lean knows by type only, behind the definition `f`. -/
elab "#names " f:ident : command => do
  let fn ← liftCoreM (realizeGlobalConstNoOverload f)
  let names := (← liftCoreM (collectAxioms fn)).map toString |>.qsort (· < ·)
  logInfo m!"{fn} | {fn} | {", ".intercalate names.toList} | names"

-- The crate `rezanova-numerics`: every public function.
#proved numerics.cost.words_of_bits by Meter.words_of_bits_spec
#proved numerics.cost.words by Meter.words_spec
#proved numerics.cost.plus by Meter.plus_spec
#proved numerics.meter.Unmetered.Insts.Rezanova_numericsMeterMeter.charge by Meter.unmetered_charge_spec
#proved numerics.meter.Counting.Insts.Rezanova_numericsMeterMeter.charge by Meter.counting_charge_spec
#proved numerics.meter.Budget.Insts.Rezanova_numericsMeterMeter.charge by Meter.budget_charge_spec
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

-- What the crate relies on in `rezanova-bigint` (roadmap, steps B1 to B5).
#proved bigint64.nat.mul.mul_basecase_into by Mul64.mul_basecase_into_spec
#proved bigint32.nat.mul.mul_basecase_into by Mul32.mul_basecase_into_spec
