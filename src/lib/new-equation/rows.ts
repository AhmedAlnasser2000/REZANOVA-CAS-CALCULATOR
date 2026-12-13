// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * New Equation's solver rows and the checks before solving (W0B-1 WIRING1 moved them here from the Compute Engine
 * reader, unchanged). A relation row holds the MathJSON the Equation core reads (`readRelations`, `readFormula`), its
 * free names and the sign of each relation. The page's rows reach this shape through the input binder and the bridge
 * (`./bridge`); the solver's tests reach it through `./testing/latex-rows`.
 */
import type { RowInput } from '../input-language/contract';

export type RelationSign = 'eq' | 'ne' | 'order';
export type ParsedRow =
  | { readonly kind: 'empty' }
  | { readonly kind: 'error'; readonly message: string }
  | {
      readonly kind: 'relation'; readonly json: unknown; readonly symbols: readonly string[]; readonly signs: readonly RelationSign[];
      /** The row combines relations with ∨, ¬, ∀ or ∃ (EQUATION-SEMIALGEBRAIC1); `symbols` are then its free names. */
      readonly logic?: true;
      /** Names bound by ∀ or ∃ in the row. */
      readonly bound?: readonly string[];
      /** The row comes from a declaration (a guard, a `where` clause or a constant's sign), not from a Math row. */
      readonly declared?: true;
    };

export class RowError extends Error {}
const BLANK = /^(?:\s|\\[,;:!]|\\quad|\\qquad|\\placeholder\{\})*$/;
/** Whether a row's LaTeX holds nothing (spacing and placeholders only). */
export const isBlankLatex = (latex: string) => BLANK.test(latex);
/**
 * A declaration row with nothing typed yet. The page shows no note under it while it is empty: the note would push the
 * rows below it down just after the row was added (PAGE-FIX); the line beside Solve names it instead.
 */
export const isEmptyDeclaration = (row: RowInput): boolean => !('math' in row) && isBlankLatex(row.main);
export const SYMBOL = /^[A-Za-z][A-Za-z0-9_]{0,63}$/;

const LOGIC = new Set(['And', 'Or', 'Not', 'ForAll', 'Exists', 'Delimiter']);
const NOT_HERE = new Set(['Or', 'Not', 'ForAll', 'Exists']);

/**
 * The relations of a row read as a formula: relations (and chains) under And, Or, Not, ForAll, Exists and
 * parentheses. Returns the relation leaves and the bound names, or a row error when a logical symbol stands
 * inside an expression (¬x < 1 reads as (¬x) < 1: ¬ needs a parenthesized relation).
 */
export function logicLeaves(json: unknown): { leaves: unknown[]; bound: string[]; logic: boolean } {
  const leaves: unknown[] = [], bound: string[] = [], pending: unknown[] = [json];
  let logic = false;
  while (pending.length) {
    const v = pending.pop();
    if (!Array.isArray(v) || typeof v[0] !== 'string') { leaves.push(v); continue; }
    if (!LOGIC.has(v[0])) {
      const inner: unknown[] = v.slice(1);
      while (inner.length) {
        const w = inner.pop();
        if (Array.isArray(w)) {
          if (typeof w[0] === 'string' && NOT_HERE.has(w[0])) throw new RowError('Put ¬ before a parenthesized relation, such as ¬(x < 1).');
          inner.push(...w.slice(1));
        }
      }
      leaves.push(v);
      continue;
    }
    if (v[0] !== 'And' && v[0] !== 'Delimiter') logic = true;
    if (v[0] === 'ForAll' || v[0] === 'Exists') {
      const name = Array.isArray(v[1]) && v[1][0] === 'Element' ? v[1][1] : v[1];
      if (typeof name !== 'string' || !SYMBOL.test(name)) throw new RowError('Write a quantifier as ∀x: … or ∃x: … with a variable name.');
      bound.push(name);
      pending.push(v[2]);
      continue;
    }
    pending.push(...v.slice(1));
  }
  return { leaves, bound: [...new Set(bound)].sort(), logic };
}

export const RELATIONS: Readonly<Record<string, RelationSign>> = {
  Equal: 'eq', NotEqual: 'ne', Less: 'order', LessEqual: 'order', Greater: 'order', GreaterEqual: 'order',
};

const PREFERRED = ['x', 'y', 'z', 't'];
const rank = (s: string) => { const i = PREFERRED.indexOf(s); return i < 0 ? PREFERRED.length : i; };
/** Names in pick order: x, y, z, t, then the rest alphabetically. */
export function pickOrder(symbols: Iterable<string>): string[] {
  return [...new Set(symbols)].sort((a, b) => rank(a) - rank(b) || (a < b ? -1 : a > b ? 1 : 0));
}

/**
 * The automatic unknowns, in pick order: as many as there are rows with an equation; with no equation at all
 * (inequalities, ∨ ∧ ¬, quantified rows), every free name, so x² + y² < 1, y > x is a region in x and y
 * (EQUATION-SEMIALGEBRAIC1, user decision 2026-10-07).
 */
export function autoTargets(rows: readonly ParsedRow[]): string[] {
  const relations = rows.filter((r): r is Extract<ParsedRow, { kind: 'relation' }> => r.kind === 'relation');
  const order = pickOrder(relations.flatMap(r => r.symbols));
  const equations = relations.filter(r => r.signs.includes('eq')).length;
  return equations === 0 ? order : order.slice(0, equations);
}

/** A relation row whose names are all parameters (none of the unknowns) is an assumption. */
export function isAssumption(row: ParsedRow, targets: readonly string[]): boolean {
  // With no unknowns chosen, only declared rows are assumptions: a Math row is never one for lack of unknowns (PAGE-FIX).
  if (targets.length === 0 && !(row.kind === 'relation' && row.declared)) return false;
  return row.kind === 'relation' && !row.logic && row.symbols.length > 0 && row.symbols.every(s => !targets.includes(s));
}

export type RowCheck = { readonly kind: 'empty' | 'relation' | 'assumption' } | { readonly kind: 'error'; readonly message: string };

/**
 * Checks before solving, per row: unreadable rows, order relations over ℂ, and assumptions on names that appear
 * in no other row; and unknowns that appear in no row. `ready` is true when nothing blocks solving; `needsTarget`
 * when only a chosen unknown is missing (an empty Solve-for list on rows that are not a closed statement).
 */
export function checkRows(rows: readonly ParsedRow[], targets: readonly string[], domain: 'real' | 'complex'): { rows: RowCheck[]; ready: boolean; orderOverComplex: boolean; missingTargets: string[]; needsTarget: boolean } {
  const used = new Set(rows.flatMap(r => (r.kind === 'relation' && !isAssumption(r, targets) ? r.symbols : [])));
  let orderOverComplex = false;
  // A name quantified in one row is bound there: it cannot be an unknown, nor be used freely in another row.
  const boundIn = new Map<string, number>();
  rows.forEach((r, i) => { if (r.kind === 'relation') for (const b of r.bound ?? []) if (!boundIn.has(b)) boundIn.set(b, i); });
  const out: RowCheck[] = rows.map((r, i) => {
    if (r.kind !== 'relation') return r;
    if (domain === 'complex' && r.signs.includes('order')) { orderOverComplex = true; return { kind: 'error', message: 'Inequalities need real numbers.' }; }
    if (domain === 'complex' && r.bound?.length) return { kind: 'error', message: '∀ and ∃ need real numbers.' };
    const asTarget = (r.bound ?? []).find(b => targets.includes(b));
    if (asTarget) return { kind: 'error', message: `${asTarget} is quantified here, so it cannot be an unknown.` };
    const clash = r.symbols.find(s => boundIn.has(s) && boundIn.get(s) !== i);
    if (clash) return { kind: 'error', message: `${clash} is quantified in row ${(boundIn.get(clash) as number) + 1}; use another name here.` };
    if (!isAssumption(r, targets)) return { kind: 'relation' };
    const missing = r.symbols.filter(s => !used.has(s));
    return missing.length ? { kind: 'error', message: `${missing.join(', ')} ${missing.length > 1 ? 'do' : 'does'} not appear in the other rows.` } : { kind: 'assumption' };
  });
  const missingTargets = targets.filter(t => !used.has(t));
  // No unknowns only for a decided statement: every row's names are quantified (∀x: x² + 1 > 0).
  const closed = targets.length === 0 && rows.some(r => r.kind === 'relation' && (r.bound?.length ?? 0) > 0) && rows.every(r => r.kind !== 'relation' || r.symbols.length === 0);
  const ready = out.some(r => r.kind === 'relation') && out.every(r => r.kind !== 'error') && (targets.length > 0 || closed) && missingTargets.length === 0;
  const needsTarget = targets.length === 0 && !closed && out.some(r => r.kind === 'relation');
  return { rows: out, ready, orderOverComplex, missingTargets, needsTarget };
}
