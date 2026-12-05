// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
import type { ProblemReading } from '../../lib/new-equation/problem-reader';
import type { RowCheck } from '../../lib/new-equation/rows';
import type { EquationRequest, EquationRowNote } from '../../lib/new-equation/types';

export interface RowProblem {
  /** What the row is to the solver: a relation, an assumption, a declaration, or nothing yet. */
  readonly kind: 'empty' | 'relation' | 'assumption' | 'declaration';
  /** The first thing that stops the row from being solved, in plain words. */
  readonly error?: string;
}

/**
 * Each page row's state (W0B-1 WIRING1 part 1a): the binder's errors first, then the bridge's refusals, then the checks
 * before solving, then what the last solve said about it. Warnings and hints wait for part 1b's overlay.
 */
export function rowProblems(
  count: number,
  reading: Extract<ProblemReading, { kind: 'ok' }> | undefined,
  check: { readonly rows: readonly RowCheck[] },
  shown: { readonly request: EquationRequest; readonly rowNotes: readonly EquationRowNote[] } | undefined,
): RowProblem[] {
  return Array.from({ length: count }, (_, i): RowProblem => {
    if (!reading) return { kind: 'empty' };
    const { problem, lowered } = reading;
    const typed = lowered.rows.map((r, k) => ({ r, k })).filter(({ r }) => r.source === i);
    const own = typed.find(({ r }) => !r.declared);
    const kind: RowProblem['kind'] = own ? (check.rows[own.k]?.kind === 'assumption' ? 'assumption' : 'relation')
      : problem.rows[i]?.kind === 'decl' ? 'declaration' : 'empty';
    const solved = shown?.request.rows.map((r, k) => ({ r, note: shown.rowNotes[k] })).find(({ r, note }) => r.source === i && note?.kind === 'error')?.note;
    const error = problem.diagnostics.find(d => d.level === 'error' && d.at.row === i)?.message
      ?? lowered.refusals.find(f => f.at.row === i)?.message
      ?? typed.map(({ k }) => check.rows[k]).find((c): c is Extract<RowCheck, { kind: 'error' }> => c?.kind === 'error')?.message
      ?? (solved?.kind === 'error' ? solved.message : undefined);
    return error ? { kind, error } : { kind };
  });
}
