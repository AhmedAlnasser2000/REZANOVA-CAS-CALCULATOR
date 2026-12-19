// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// What the Equation page's side panel shows (W0B-1 WIRING1 part 1b; user decisions 2026-12-06): the Names panel's
// groups and the Problems panel's lines, from the last settled reading. Pure, so the panel only draws.
import type { At, BoundProblem, MeaningEntry, Symbol } from '../../lib/input-language/contract';
import { hideableRule } from '../../lib/input-language/rules';
import { nameOf, type LoweredProblem } from '../../lib/new-equation/bridge';
import type { RowCheck } from '../../lib/new-equation/rows';

/** A name on a chip: the solver's name and the LaTeX the problem writes it with. */
export interface NameChip { readonly name: string; readonly display: string }
export interface ConstantChip { readonly display: string; readonly meaning: string }
export interface ReadingChip { readonly text: string; readonly count: number; readonly row: number }

export interface Names {
  /** The unknowns being solved for. */
  readonly solveFor: readonly NameChip[];
  /** Names that may be solved for instead: undeclared free names and `var` names not being solved for. */
  readonly choosable: readonly NameChip[];
  /** Names declared with `param`, which are never solved for. */
  readonly parameters: readonly NameChip[];
  /** Constants declared with `constant` rows or chosen in a token. */
  readonly constants: readonly ConstantChip[];
  /** The binder's visible defaults, one chip per reading text. */
  readonly readings: readonly ReadingChip[];
}

const at0: At = { row: 0, field: 'main', start: 0, end: 0 };

/** The LaTeX a solver name is written with in the problem, else the name itself. */
function displays(problem: BoundProblem): (name: string) => string {
  const byName = new Map<string, string>();
  for (const s of problem.symbols) {
    if (s.kind.k !== 'var' && s.kind.k !== 'free' && s.kind.k !== 'param') continue;
    try { byName.set(nameOf(s, at0), s.display); } catch { /* a name the solver cannot hold: the bridge refuses it */ }
  }
  return name => byName.get(name) ?? name;
}

/**
 * The Names panel. `targets` are the unknowns the page resolved (explicit or automatic) and `choosable` the names
 * it may pick (in pick order); both are solver names.
 */
export function namesOf(
  problem: BoundProblem,
  targets: readonly string[],
  choosable: readonly string[],
  meanings: readonly MeaningEntry[],
): Names {
  const display = displays(problem);
  const chip = (name: string): NameChip => ({ name, display: display(name) });
  const declared = (s: Symbol) => s.origin.k === 'declared';
  const parameters = problem.symbols.filter(s => s.kind.k === 'param' && declared(s)).map(s => ({ name: s.key, display: s.display }));
  const constants = problem.symbols
    .filter(s => s.kind.k === 'constant' && (declared(s) || s.origin.k === 'meaning'))
    .map(s => {
      const id = (s.kind as { id: string }).id;
      return { display: s.display, meaning: meanings.find(m => m.id === id)?.name ?? id };
    });
  const readings = new Map<string, ReadingChip>();
  for (const r of problem.readings) {
    if (r.rule === 'declared-meaning') continue; // the Constants group shows declared meanings
    const seen = readings.get(r.text);
    readings.set(r.text, seen ? { ...seen, count: seen.count + 1 } : { text: r.text, count: 1, row: r.at.row });
  }
  return {
    solveFor: targets.map(chip),
    choosable: choosable.filter(n => !targets.includes(n)).map(chip),
    parameters,
    constants,
    readings: [...readings.values()],
  };
}

export type ProblemLevel = 'error' | 'warning' | 'hint';
export interface ProblemLine {
  readonly key: string;
  readonly level: ProblemLevel;
  /** A binder text: maths marked as `\(…\)`. */
  readonly message: string;
  readonly row: number;
  readonly field: At['field'];
  readonly diagnosticId?: string;
  /** The rule, when a user may hide it (warnings and hints). */
  readonly rule?: { readonly id: string; readonly title: string };
  readonly hidden: boolean;
  /** The titles of the fixes that edit rows (binder texts); listed only, until the native editor (E2). */
  readonly fixes: readonly string[];
}

const ORDER: Readonly<Record<ProblemLevel, number>> = { error: 0, warning: 1, hint: 2 };

/**
 * The Problems panel: the binder's diagnostics at every level, the bridge's refusals and the checks' errors, by row
 * and then level. A fix that only moves the cursor is left out: a click on the line goes to its row.
 */
export function problemsOf(
  problem: BoundProblem,
  lowered: LoweredProblem,
  checks: readonly RowCheck[],
  hiddenRules: readonly string[],
): ProblemLine[] {
  const hidden = new Set(hiddenRules);
  const lines: ProblemLine[] = problem.diagnostics.map((d, k) => {
    const rule = d.level === 'error' ? undefined : hideableRule(d.rule);
    return {
      key: `d${k}`,
      level: d.level,
      message: d.message,
      diagnosticId: d.rule,
      row: d.at.row,
      field: d.at.field,
      ...(rule ? { rule: { id: rule.id, title: rule.title } } : {}),
      hidden: rule !== undefined && hidden.has(rule.id),
      fixes: d.fixes.filter(f => f.jump === null).map(f => f.title),
    };
  });
  lowered.refusals.forEach((r, k) => lines.push({ key: `r${k}`, level: 'error', message: r.message, row: r.at.row, field: r.at.field, hidden: false, fixes: [] }));
  checks.forEach((c, k) => {
    const row = lowered.rows[k]?.source;
    if (c.kind !== 'error' || row === undefined || lines.some(l => l.row === row && l.message === c.message)) return;
    lines.push({ key: `c${k}`, level: 'error', message: c.message, row, field: 'main', hidden: false, fixes: [] });
  });
  return lines.sort((a, b) => a.row - b.row || ORDER[a.level] - ORDER[b.level]);
}

/** The counts the panel heads with, of the lines shown (hidden lines apart). */
export function problemCounts(lines: readonly ProblemLine[]): { readonly error: number; readonly warning: number; readonly hint: number; readonly hidden: number } {
  const shown = lines.filter(l => !l.hidden);
  return {
    error: shown.filter(l => l.level === 'error').length,
    warning: shown.filter(l => l.level === 'warning').length,
    hint: shown.filter(l => l.level === 'hint').length,
    hidden: lines.length - shown.length,
  };
}
