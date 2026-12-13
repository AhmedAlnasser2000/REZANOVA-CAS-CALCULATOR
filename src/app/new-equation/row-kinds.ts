// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The kinds of an Equation row and the edits that switch between them (W0B-1 WIRING1 part 1a; language spec §10):
// a math row, or a declaration row with its keyword, its main field, a `where` field (`var`, `param`) and a meaning
// slot (`constant`). Rows are the binder's own `RowInput`s, so what the page stores is exactly what it binds.
import type { RowInput } from '../../lib/input-language/contract';

export const KEYWORDS = ['var', 'param', 'constant', 'let', 'function', 'sequence', 'index'] as const;
export type Keyword = (typeof KEYWORDS)[number];
export type RowKind = 'math' | Keyword;

export const KIND_LABELS: Readonly<Record<RowKind, string>> = {
  math: 'Math', var: 'var', param: 'param', constant: 'constant', let: 'let', function: 'function', sequence: 'sequence', index: 'index',
};
/** What a declaration's main field holds, as its placeholder words. */
export const MAIN_PLACEHOLDERS: Readonly<Record<Keyword, string>> = {
  var: 'Unknowns, such as x, y > 0',
  param: 'Parameters, such as a, b > 0',
  constant: 'A name, such as q',
  let: 'A name and its value, such as k = 3',
  function: 'A function and its variable, such as f(t)',
  sequence: 'A sequence and its index, such as u(n)',
  index: 'Index names, such as n',
};

export const kindOf = (row: RowInput): RowKind => ('math' in row ? 'math' : (KEYWORDS as readonly string[]).includes(row.keyword) ? (row.keyword as Keyword) : 'param');
export const mainOf = (row: RowInput): string => ('math' in row ? row.math : row.main);
export const hasWhere = (kind: RowKind) => kind === 'var' || kind === 'param';

/** The row as another kind, keeping its main text (and its `where` field where the new kind has one). */
export function withKind(row: RowInput, kind: RowKind): RowInput {
  const main = mainOf(row);
  if (kind === 'math') return { math: main };
  const where = 'math' in row ? null : row.where ?? null;
  if (kind === 'constant') return { keyword: kind, main, meaning: 'math' in row ? '' : row.meaning ?? '' };
  return hasWhere(kind) && where !== null ? { keyword: kind, main, where } : { keyword: kind, main };
}

/** MathLive's LaTeX for spaces typed after a word (plain Space inserts \quad in the page's editor). */
const SPACES = String.raw`(?:\\quad|\\qquad|\\[ ,;:]|\s)+`;
const KEYWORD_THEN_SPACE = new RegExp(`^(${KEYWORDS.join('|')})${SPACES}$`);
const WHERE_THEN_SPACE = new RegExp(`^(.*?)(?:${SPACES})?where${SPACES}$`);

/** A keyword typed alone at the start of an empty math row and followed by a space switches the row's kind. */
export function keywordTyped(latex: string): Keyword | undefined {
  return KEYWORD_THEN_SPACE.exec(latex)?.[1] as Keyword | undefined;
}

/** `where ` typed at the end of a `var` or `param` row's main field: the main text before it, to open the `where` field. */
export function whereTyped(latex: string): string | undefined {
  const m = WHERE_THEN_SPACE.exec(latex);
  return m ? m[1] : undefined;
}

/** A slash command's keyword (`/param`), or the one keyword a prefix names (`/pa`). */
export function slashKeyword(typed: string): Keyword | undefined {
  const exact = KEYWORDS.find(k => k === typed);
  if (exact) return exact;
  const matches = KEYWORDS.filter(k => typed.length > 0 && k.startsWith(typed));
  return matches.length === 1 ? matches[0] : undefined;
}

/** Relation signs a guard starts with (`> 0`, `\in \mathbb{R}`), in MathLive's LaTeX. */
const GUARD = /(?:\\(?:geq?|leq?|neq?|in|notin)(?![A-Za-z])|[<>=])/;
/** The reserved unit annotation (units spec §3), empty for the caret. */
export const UNIT_ANNOTATION = String.raw`\left[\placeholder{}\right]`;

/**
 * A `var` or `param` row's main text with an empty unit annotation after its names: before the first guard
 * (`m [kg] > 0`), else at the end. Already annotated text is returned as it is.
 */
export function withUnitSlot(main: string): string {
  if (/\\left\[|\\left\\lbrack|\[/.test(main)) return main;
  const guard = GUARD.exec(main);
  if (!guard) return `${main.trimEnd()}${UNIT_ANNOTATION}`;
  return `${main.slice(0, guard.index).trimEnd()}${UNIT_ANNOTATION}${main.slice(guard.index)}`;
}
