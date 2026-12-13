// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The stored problem of an Equation answer (W0B-2 CONTRACT1, docs/architecture/equation/w0b2-contract1-spec.md §3):
// the strict check `checkEquationPrimary` runs on `primary.problem`. Rows, kinds and origins are checked by the input
// language's own contract (one definition), and texts by the rule the binder's texts follow.
import { BUILD_IDENTITY, BOUND_PROBLEM, VERSION, isOrigin, isSymKind, validRowInput } from '../../input-language/contract';
import { binderTextProblem } from '../../input-language/text';

export const EQUATION_PROBLEM_CONTRACT = 'rezanova-equation/problem';
export const EQUATION_PROBLEM_VERSION = 1;
/** The rows' text, every field together, in UTF-8 bytes: the page's own cap (`MAX_EQUATION_SOURCE_BYTES`). */
export const EQUATION_PROBLEM_MAX_SOURCE_BYTES = 64 * 1024;
export const EQUATION_PROBLEM_MAX_ROWS = 1_000;
export const EQUATION_PROBLEM_MAX_SYMBOLS = 2_000;
export const EQUATION_PROBLEM_MAX_NOTES = 2_000;

/** A solver name, as Solve for holds it. */
const SOLVER_NAME = /^[A-Za-z][A-Za-z0-9_]{0,63}$/;
const RULE_ID = /^[a-z0-9]+(-[a-z0-9]+)*$/;

const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const exactly = (v: Record<string, unknown>, required: readonly string[], optional: readonly string[] = []) =>
  required.every(n => Object.hasOwn(v, n)) && Object.keys(v).every(n => required.includes(n) || optional.includes(n));
const count = (v: unknown) => typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
const shortText = (v: unknown, max: number) => typeof v === 'string' && v.length > 0 && v.length <= max;

function sourceBytes(rows: readonly unknown[]): number {
  const encoder = new TextEncoder();
  let n = 0;
  for (const r of rows as Record<string, unknown>[]) {
    for (const field of ['math', 'main', 'where', 'meaning']) if (typeof r[field] === 'string') n += encoder.encode(r[field] as string).length;
  }
  return n;
}

/** Throws `bad(message, path)` unless `v` is a well-formed stored problem. */
export function checkEquationProblem(v: unknown, bad: (message: string, path: string) => never): void {
  const at = '$.primary.problem';
  if (!record(v) || !exactly(v, ['contract', 'version', 'binder', 'rows', 'solveFor', 'limits', 'symbols', 'notes'])
    || v.contract !== EQUATION_PROBLEM_CONTRACT || v.version !== EQUATION_PROBLEM_VERSION) bad('Invalid stored problem.', at);
  const p = v as Record<string, unknown>;
  const b = p.binder;
  if (!record(b) || !exactly(b, ['contract', 'version', 'build']) || b.contract !== BOUND_PROBLEM || b.version !== VERSION
    || typeof b.build !== 'string' || !BUILD_IDENTITY.test(b.build)) bad('Invalid binder identity.', `${at}.binder`);

  const rows = p.rows;
  if (!Array.isArray(rows) || rows.length === 0 || rows.length > EQUATION_PROBLEM_MAX_ROWS) bad('A stored problem has 1 to 1,000 rows.', `${at}.rows`);
  (rows as unknown[]).forEach((r, i) => { if (!validRowInput(r)) bad('Invalid row.', `${at}.rows[${i}]`); });
  if (sourceBytes(rows as unknown[]) > EQUATION_PROBLEM_MAX_SOURCE_BYTES) bad('The rows are longer than 64 KiB.', `${at}.rows`);
  const inRange = (n: unknown) => count(n) && (n as number) < (rows as unknown[]).length;

  const s = p.solveFor;
  if (s !== null && (!Array.isArray(s) || !s.every(n => typeof n === 'string' && SOLVER_NAME.test(n)) || new Set(s).size !== s.length)) {
    bad('Solve for is null (automatic) or distinct solver names.', `${at}.solveFor`);
  }
  const l = p.limits;
  if (!record(l) || !exactly(l, ['work', 'allocation']) || !count(l.work) || !count(l.allocation)) bad('Invalid limits.', `${at}.limits`);

  const symbols = p.symbols;
  if (!Array.isArray(symbols) || symbols.length > EQUATION_PROBLEM_MAX_SYMBOLS) bad('Invalid symbols.', `${at}.symbols`);
  (symbols as unknown[]).forEach((y, i) => {
    const here = `${at}.symbols[${i}]`;
    if (!record(y) || !exactly(y, ['key', 'display', 'kind', 'origin', 'target']) || !shortText(y.key, 256) || !shortText(y.display, 1_024)
      || typeof y.target !== 'boolean' || !isSymKind(y.kind) || !isOrigin(y.origin)) bad('Invalid symbol.', here);
    const o = (y as { origin: Record<string, unknown> }).origin;
    if ('row' in o && !inRange(o.row)) bad("A symbol's origin names a row the problem does not have.", `${here}.origin`);
  });

  const notes = p.notes;
  if (!Array.isArray(notes) || notes.length > EQUATION_PROBLEM_MAX_NOTES) bad('Invalid notes.', `${at}.notes`);
  (notes as unknown[]).forEach((n, i) => {
    const here = `${at}.notes[${i}]`;
    if (!record(n) || !exactly(n, ['rule', 'row', 'text']) || typeof n.rule !== 'string' || !RULE_ID.test(n.rule) || !inRange(n.row)
      || !shortText(n.text, 2_048) || binderTextProblem(n.text as string) !== undefined) bad('Invalid note.', here);
  });
}
