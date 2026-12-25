// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { OutputStyle } from '../../types/calculator';
import type { CanonicalResultDocument } from '../../types/calculator/canonical-result-current';
import type { CanonicalEquationProblem } from '../../types/calculator/canonical-result-equation';
import { checkEquationProblem } from '../result-contract/current/equation-problem-schema';
import { storesRows } from './problem-record';
import { validRowInput, type RowInput } from '../input-language/contract';
import type { EquationRow } from './bridge';

/** New Equation (EQUATION-ADOPTION1): the request, response and draft shapes shared by the page and the worker. */
export interface EquationLimits { work: number; allocation: number }
export const DEFAULT_EQUATION_LIMITS: Readonly<EquationLimits> = Object.freeze({ work: 20_000_000_000, allocation: 1_000_000_000_000 });
/** All rows together, UTF-8. */
export const MAX_EQUATION_SOURCE_BYTES = 64 * 1024;
/** The solver rows as JSON (`let` rows written out can make them larger than the source). */
const MAX_EQUATION_ROWS_JSON = 1024 * 1024;
type EquationDomain = 'real' | 'complex';
export const PRESENTATION_STYLES: readonly OutputStyle[] = ['exact', 'decimal', 'both'];

export interface EquationRequest {
  /** The solver's rows, from the page's bound problem (W0B-1 WIRING1): each names the page row it came from. */
  rows: EquationRow[];
  /** The page's rows the request was built from (for the outdated check). */
  input: RowInput[];
  /** The unknowns, resolved by the page (automatic pick or the user's chips). */
  targets: string[];
  domain: EquationDomain;
  limits: EquationLimits;
  /** Decimal places for the Decimal and Both presentations. */
  digits: number;
  /** The problem as the page read it, stored in the answer's document (W0B-2 CONTRACT1). The page always sends it. */
  problem?: CanonicalEquationProblem;
}

export interface EquationPresentationRow {
  role: 'assumption' | 'solution' | 'case' | 'definition' | 'message';
  depth: number;
  latex: string;
  text: string;
  /** The named polynomial it mentions (its place in `polynomials`), and where in `latex` the name stands. */
  name?: { polynomial: number; start: number; end: number };
}
/**
 * A polynomial that the rows mention by its name, such as p₁, written once at the end of the answer (EQUATION-TIDY2).
 * `name` (p₁) and `head` (p₁(x)) are LaTeX. A term is its sign, the digits in front, and the rest in LaTeX.
 */
export interface EquationNamedPolynomial {
  name: string;
  nameText: string;
  head: string;
  degree: number;
  /** Very long: the page shows its degree, and its terms on demand. */
  folded: boolean;
  terms: (readonly [sign: '+' | '-', digits: string, rest: string])[];
}
export interface EquationPresentationSnapshot {
  rows: EquationPresentationRow[];
  /** Absent when no row mentions one. */
  polynomials?: EquationNamedPolynomial[];
  copyLatex: string;
  plainText: string;
  fallback: boolean;
}
interface EquationShownCondition { latex: string; text: string }

export interface EquationResponse {
  request: EquationRequest;
  /** The typed Equation outcome, or an ordinary controlled error when the input could not be read or the run failed. */
  document: CanonicalResultDocument;
  /** Per solver row: what it became, or why it is refused (same length as `request.rows`). */
  rowNotes: EquationRowNote[];
  /** Presentations per answer style (current documents only). */
  presentations?: Partial<Record<OutputStyle, EquationPresentationSnapshot>>;
  /** Where the expressions are defined (x > 0 for ln x), as the engine applies it. */
  domainConditions: EquationShownCondition[];
  /** False when some case could not be decided against the assumptions and was kept as it is. */
  assumptionsComplete: boolean;
  elapsedMs: number;
  usage: { work: number; allocation: number };
  /** Why the decided answer was not accepted, when the run failed in its check. */
  check?: EquationCheck;
}

/**
 * The check's own verdict on an answer it did not accept (EQUATION-CHECK1): `failed` when the answer and the rows
 * disagree, with the values where they do when there are any; `not-checked` when no exact check applies.
 */
export interface EquationCheck {
  status: 'failed' | 'not-checked';
  reason: string;
  /** The values of the letters where they disagree, as "x = -2". */
  at?: string;
}

/**
 * The decided answer before verification (NEW-EQUATION-RESPONSIVE1): presentation rows only, shown as "not checked
 * yet". It is never a canonical document; the document is built only once verification passes.
 */
export interface EquationPreview {
  request: EquationRequest;
  presentations: Partial<Record<OutputStyle, EquationPresentationSnapshot>>;
  rowNotes: EquationRowNote[];
  assumptionsComplete: boolean;
}

export type EquationRowNote =
  | { kind: 'empty' }
  | { kind: 'relation' }
  | { kind: 'assumption' }
  | { kind: 'error'; message: string };

export interface EquationDraft {
  /** The page's rows, in the binder's own row shape (math rows and declaration rows). */
  rows: RowInput[];
  /** Null: picked automatically from the rows. */
  targets: string[] | null;
  domain: EquationDomain;
  style: OutputStyle;
  limits: EquationLimits;
}

export function validEquationLimits(v: unknown): v is EquationLimits {
  if (!v || typeof v !== 'object') return false;
  const r = v as Record<string, unknown>;
  return Object.keys(r).length === 2 && ['work', 'allocation'].every(k => typeof r[k] === 'number' && Number.isSafeInteger(r[k]) && (r[k] as number) >= 0);
}

const SYMBOL = /^[A-Za-z][A-Za-z0-9_]{0,63}$/;
const SIGNS = new Set(['eq', 'ne', 'order']);
const isRecord = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);

/** A page row as the binder takes it (the input-language contract's check). */
export { validRowInput };

/** A row's text, every field together. */
const rowText = (row: RowInput): string => ('math' in row ? row.math : [row.main, row.where ?? '', row.meaning ?? ''].join('\u0000'));

function sourceBytes(rows: readonly RowInput[]): number {
  const encoder = new TextEncoder();
  return rows.reduce((n, r) => n + encoder.encode(rowText(r)).length, 0);
}

function validEquationRow(v: unknown, inputRows: number): boolean {
  if (!isRecord(v) || v.kind !== 'relation' || !('json' in v)) return false;
  const names = (x: unknown) => Array.isArray(x) && x.every(t => typeof t === 'string' && SYMBOL.test(t));
  return names(v.symbols) && Array.isArray(v.signs) && v.signs.length > 0 && v.signs.every(t => SIGNS.has(t as string))
    && typeof v.source === 'number' && Number.isSafeInteger(v.source) && v.source >= 0 && v.source < inputRows
    && (v.declared === undefined || v.declared === true) && (v.logic === undefined || v.logic === true) && (v.bound === undefined || names(v.bound))
    && Object.keys(v).every(k => ['kind', 'json', 'symbols', 'signs', 'source', 'declared', 'logic', 'bound'].includes(k));
}

/** A stored problem the result contract accepts (W0B-2 CONTRACT1). */
function validStoredProblem(v: unknown): v is CanonicalEquationProblem {
  try {
    checkEquationProblem(v, () => { throw new Error('invalid'); });
    return true;
  } catch {
    return false;
  }
}

export function validEquationRequest(v: unknown): v is EquationRequest {
  if (!isRecord(v)) return false;
  const r = v;
  const keys = Object.keys(r);
  if (keys.length !== (r.problem === undefined ? 6 : 7) || !Array.isArray(r.input) || r.input.length === 0 || !r.input.every(validRowInput)) return false;
  // A stored problem is well formed and stores exactly the request's rows.
  if (r.problem !== undefined && (!validStoredProblem(r.problem) || !storesRows(r.problem, r.input as RowInput[]))) return false;
  if (sourceBytes(r.input as RowInput[]) > MAX_EQUATION_SOURCE_BYTES) return false;
  return Array.isArray(r.rows) && r.rows.length > 0 && r.rows.every(x => validEquationRow(x, (r.input as unknown[]).length))
    && JSON.stringify(r.rows).length <= MAX_EQUATION_ROWS_JSON
    && Array.isArray(r.targets) && r.targets.every(t => typeof t === 'string' && SYMBOL.test(t)) && new Set(r.targets).size === r.targets.length
    && (r.domain === 'real' || r.domain === 'complex') && validEquationLimits(r.limits)
    && typeof r.digits === 'number' && Number.isSafeInteger(r.digits) && r.digits >= 1 && r.digits <= 50;
}
