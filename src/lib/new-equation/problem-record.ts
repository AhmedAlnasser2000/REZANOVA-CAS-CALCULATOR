// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The problem an Equation answer answered, stored in its document (W0B-2 CONTRACT1,
// docs/architecture/equation/w0b2-contract1-spec.md §3): built on the page from the settled reading when Solve
// starts, carried in the request, and copied into the document by the solver. Reading its rows again with the same
// binder gives the same record: that is the proof W0B-2 ships, and what the History gate builds on.
import type { CanonicalEquationProblem, CanonicalEquationProblemRow } from '../../types/calculator/canonical-result-equation';
import { BOUND_PROBLEM, VERSION, type BoundProblem, type RowInput } from '../input-language/contract';
import { EQUATION_PROBLEM_CONTRACT, EQUATION_PROBLEM_VERSION } from '../result-contract/current/equation-problem-schema';
import type { EquationLimits } from './types';

/** A row as stored: only the fields it has, in the binder's order (an absent field stays absent, never undefined). */
function storedRow(row: RowInput): CanonicalEquationProblemRow {
  if ('math' in row) return { math: row.math };
  const out: { keyword: string; main: string; where?: string | null; meaning?: string | null } = { keyword: row.keyword, main: row.main };
  if (row.where !== undefined) out.where = row.where;
  if (row.meaning !== undefined) out.meaning = row.meaning;
  return out;
}

/**
 * The record of `rows` as `bound` (the binder's reading of exactly these rows) reads them. `solveFor` is the page's
 * choice (`null`: automatic), and `build` the identity of the binder that read them.
 */
export function problemRecord(
  bound: BoundProblem,
  rows: readonly RowInput[],
  solveFor: readonly string[] | null,
  limits: EquationLimits,
  build: string,
): CanonicalEquationProblem {
  return {
    contract: EQUATION_PROBLEM_CONTRACT,
    version: EQUATION_PROBLEM_VERSION,
    binder: { contract: BOUND_PROBLEM, version: VERSION, build },
    rows: rows.map(storedRow),
    solveFor: solveFor === null ? null : [...solveFor],
    limits: { work: limits.work, allocation: limits.allocation },
    symbols: bound.symbols.map(s => ({ key: s.key, display: s.display, kind: { ...s.kind }, origin: { ...s.origin }, target: s.target })),
    notes: bound.readings.map(r => ({ rule: r.rule, row: r.at.row, text: r.text })),
  };
}

/** The record today's binder makes of a stored problem's rows (its Solve for and limits kept). */
export function rebuildProblemRecord(
  stored: CanonicalEquationProblem,
  bind: (rows: readonly RowInput[]) => BoundProblem,
  build: string,
): CanonicalEquationProblem {
  return problemRecord(bind(stored.rows), stored.rows, stored.solveFor, stored.limits, build);
}

/** JSON with every object's keys sorted, so two records compare by content alone. */
function canonical(v: unknown): string {
  if (Array.isArray(v)) return `[${v.map(canonical).join(',')}]`;
  if (v !== null && typeof v === 'object') {
    const o = v as Record<string, unknown>;
    return `{${Object.keys(o).filter(k => o[k] !== undefined).sort().map(k => `${JSON.stringify(k)}:${canonical(o[k])}`).join(',')}}`;
  }
  return JSON.stringify(v);
}

/** Whether two records hold the same problem, the same reading of it and the same binder. */
export function sameProblem(a: CanonicalEquationProblem, b: CanonicalEquationProblem): boolean {
  return canonical(a) === canonical(b);
}

/** Whether a record stores exactly these rows (the request's own). */
export function storesRows(problem: CanonicalEquationProblem, rows: readonly RowInput[]): boolean {
  return canonical(problem.rows) === canonical(rows.map(storedRow));
}
