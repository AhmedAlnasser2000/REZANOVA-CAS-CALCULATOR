-- SPDX-License-Identifier: Apache-2.0
-- Copyright (c) 2026 Ahmed Faisal Alnasser

/- The command that lists what is proved. `#proved f by t` fails if the theorem `t` has a gap or does not mention `f`, and
prints everything `t` rests on, and the conditions it sets on its inputs. The files `Proved*.lean` use it, one for each
translation: Lean cannot load two translations of the same Rust type at once. -/
import Lean

open Lean Elab Command Meta

/-- The assumptions of a theorem. The functions of `BigInt` that Lean knows by name and type only are one entry,
`Dyadics.ops`, when the theorem is about them all; `Bigint.Facts` is what the theorem assumes about them. -/
def assumptions (thm : Name) (type : Expr) : CoreM (List String) := do
  let mut names := (← collectAxioms thm).toList
  let used := type.getUsedConstants
  if used.contains `Dyadics.ops then
    let group := (← collectAxioms `Dyadics.ops).filter (not <| [``propext, ``Classical.choice, ``Quot.sound].contains ·)
    names := `Dyadics.ops :: names.filter (not <| group.contains ·)
  if used.contains `Bigint.Facts && thm != `Bigint.facts_consistent then names := `Bigint.Facts :: names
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
