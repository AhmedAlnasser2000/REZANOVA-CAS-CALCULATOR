// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import type { RowInput } from '../../lib/input-language/contract';
import type { ProblemReading } from '../../lib/new-equation/problem-reader';
import { isEmptyDeclaration, type RowCheck } from '../../lib/new-equation/rows';
import type { EquationRequest, EquationRowNote } from '../../lib/new-equation/types';

export interface RowProblem {
  /** What the row is to the solver: a relation, an assumption, a declaration, or nothing yet. */
  readonly kind: 'empty' | 'relation' | 'assumption' | 'declaration';
  /** The first thing that stops the row from being solved, in plain words. */
  readonly error?: string;
  /** The field that error names, so only that field is marked (PAGE-FIX). */
  readonly errorField?: 'main' | 'where' | 'meaning';
}

/**
 * Each page row's state (W0B-1 WIRING1 part 1a): the binder's errors first, then the bridge's refusals, then the checks
 * before solving, then what the last solve said about it. Warnings and hints wait for part 1b's overlay.
 *
 * While new rows are read, the last reading's notes stay (PAGE-FIX: rows never jump while the binder reads). With the
 * same number of rows they stay by position; after an insertion or a removal a note goes only to a row whose content
 * is the content it was read from, and any other row waits for its reading.
 */
export function rowProblems(
  rows: readonly RowInput[],
  reading: Extract<ProblemReading, { kind: 'ok' }> | undefined,
  readFrom: readonly RowInput[] | undefined,
  check: { readonly rows: readonly RowCheck[] },
  shown: { readonly request: EquationRequest; readonly rowNotes: readonly EquationRowNote[] } | undefined,
): RowProblem[] {
  const read = readingProblems(readFrom?.length ?? rows.length, reading, check, shown);
  const at = rowsOf(rows, readFrom);
  return rows.map((row, i) => {
    const j = at[i];
    const problem = j === undefined ? { kind: 'empty' as const } : read[j];
    return isEmptyDeclaration(row) ? { kind: problem.kind } : problem;
  });
}

/** Which row of the reading each page row takes its note from (by position, or by content after an insertion or a removal). */
function rowsOf(rows: readonly RowInput[], readFrom: readonly RowInput[] | undefined): (number | undefined)[] {
  if (!readFrom || readFrom.length === rows.length) return rows.map((_, i) => i);
  const keys = readFrom.map(r => JSON.stringify(r)), used = new Set<number>();
  return rows.map(row => {
    const key = JSON.stringify(row);
    const j = keys.findIndex((k, n) => k === key && !used.has(n));
    if (j < 0) return undefined;
    used.add(j);
    return j;
  });
}

function readingProblems(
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
    const diagnostic = problem.diagnostics.find(d => d.level === 'error' && d.at.row === i);
    const refusal = diagnostic ? undefined : lowered.refusals.find(f => f.at.row === i);
    const error = diagnostic?.message ?? refusal?.message
      ?? typed.map(({ k }) => check.rows[k]).find((c): c is Extract<RowCheck, { kind: 'error' }> => c?.kind === 'error')?.message
      ?? (solved?.kind === 'error' ? solved.message : undefined);
    const errorField = (diagnostic ?? refusal)?.at.field;
    return error ? { kind, error, ...(errorField ? { errorField } : {}) } : { kind };
  });
}
