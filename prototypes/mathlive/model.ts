// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The prototype's rows and what a switch or fix does to them (W0A-5 part 5b). A fix is the binder's own (contract
// version 1): edits at UTF-16 ranges of a row's field, rows to remove, rows to add. Text a fix does not touch stays
// exactly as written.
import type { At, Fix, RowInput } from '../../src/lib/input-language/contract';

export const KEYWORDS = ['param', 'var', 'function', 'sequence', 'let', 'index', 'constant'] as const;
export type RowKind = 'math' | (typeof KEYWORDS)[number];
/** A row: its kind, its main field, a `var`/`param` row's `where` field, a `constant` row's meaning id (W0A-8). */
export interface Row { readonly kind: RowKind; readonly main: string; readonly where?: string; readonly meaning?: string }

/** The rows as the rows contract (version 1) carries them. */
export function rowInputs(rows: readonly Row[]): RowInput[] {
  return rows.map(r => {
    if (r.kind === 'math') return { math: r.main };
    if (r.kind === 'constant') return { keyword: r.kind, main: r.main, meaning: r.meaning ?? '' };
    return r.where ? { keyword: r.kind, main: r.main, where: r.where } : { keyword: r.kind, main: r.main };
  });
}

/** A row from the rows contract (a fix's added row). */
export function fromInput(input: RowInput): Row {
  if ('math' in input) return { kind: 'math', main: input.math };
  const kind = (KEYWORDS as readonly string[]).includes(input.keyword) ? (input.keyword as RowKind) : 'param';
  if (input.meaning) return { kind, main: input.main, meaning: input.meaning };
  return input.where ? { kind, main: input.main, where: input.where } : { kind, main: input.main };
}

/**
 * The rows after a fix: its edits (each field's from the end, so earlier positions stay valid), then its removed rows,
 * then its added rows, placed first (declarations read in any order; first is where people look for them).
 */
export function applyFix(rows: readonly Row[], fix: Fix): Row[] {
  const next = rows.map(r => ({ ...r }));
  const edits = [...fix.edits].sort((a, b) => b.at.start - a.at.start);
  for (const e of edits) {
    const row = next[e.at.row];
    if (!row) continue;
    const key = e.at.field;
    const text = row[key] ?? '';
    next[e.at.row] = { ...row, [key]: text.slice(0, e.at.start) + e.text + text.slice(e.at.end) };
  }
  const removed = new Set(fix.removeRows);
  return [...fix.addRows.map(fromInput), ...next.filter((_, k) => !removed.has(k))];
}

/** What a switch or fix reaches, in words: "adds `var xy`; changes row 1". */
export function reach(fix: Fix): string {
  const parts: string[] = [];
  for (const r of fix.addRows) parts.push('math' in r ? `adds the row ${r.math}` : `adds \`${r.keyword} ${r.main}${r.meaning ? `: ${r.meaning}` : ''}\``);
  const changed = [...new Set(fix.edits.map(e => e.at.row + 1))].sort((a, b) => a - b);
  if (changed.length) parts.push(`changes ${changed.length > 1 ? 'rows' : 'row'} ${changed.join(', ')}`);
  if (fix.removeRows.length) parts.push(`removes ${fix.removeRows.length > 1 ? 'rows' : 'row'} ${fix.removeRows.map(n => n + 1).join(', ')}`);
  return parts.join('; ');
}

/** Whether a location covers (or touches) a range of a row's main field. */
export function covers(at: At, row: number, start: number, end: number): boolean {
  return at.row === row && at.field === 'main' && at.start <= end && start <= at.end;
}
