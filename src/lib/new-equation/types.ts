import type { OutputStyle } from '../../types/calculator';
import type { CanonicalResultDocument } from '../../types/calculator/canonical-result-current';
import type { RowInput } from '../input-language/contract';
import type { EquationRow } from './bridge';

/** New Equation (EQUATION-ADOPTION1): the request, response and draft shapes shared by the page and the worker. */
export interface EquationLimits { work: number; allocation: number }
export const DEFAULT_EQUATION_LIMITS: Readonly<EquationLimits> = Object.freeze({ work: 20_000_000_000, allocation: 1_000_000_000_000 });
/** All rows together, UTF-8. */
export const MAX_EQUATION_SOURCE_BYTES = 64 * 1024;
/** The solver rows as JSON (`let` rows written out can make them larger than the source). */
export const MAX_EQUATION_ROWS_JSON = 1024 * 1024;
export type EquationDomain = 'real' | 'complex';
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
}

export interface EquationPresentationRow { role: 'assumption' | 'solution' | 'case' | 'definition' | 'message'; depth: number; latex: string; text: string }
export interface EquationPresentationSnapshot {
  rows: EquationPresentationRow[];
  copyLatex: string;
  plainText: string;
  fallback: boolean;
}
export interface EquationShownCondition { latex: string; text: string }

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

/** Worker messages: at most one preview, then the final response. */
export type EquationWorkerMessage = { phase: 'preview'; preview: EquationPreview } | { phase: 'final'; response: EquationResponse };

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
const KEYWORDS = new Set(['var', 'param', 'constant', 'let', 'function', 'sequence', 'index']);
const SIGNS = new Set(['eq', 'ne', 'order']);
const isRecord = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const optionalText = (v: unknown) => v === undefined || v === null || typeof v === 'string';

/** A page row as the binder takes it: `{math}`, or a declaration's keyword with its fields. */
export function validRowInput(v: unknown): v is RowInput {
  if (!isRecord(v)) return false;
  const keys = Object.keys(v);
  if ('math' in v) return keys.length === 1 && typeof v.math === 'string';
  return typeof v.keyword === 'string' && KEYWORDS.has(v.keyword) && typeof v.main === 'string' && optionalText(v.where) && optionalText(v.meaning)
    && keys.every(k => ['keyword', 'main', 'where', 'meaning'].includes(k));
}

/** A row's text, every field together. */
export const rowText = (row: RowInput): string => ('math' in row ? row.math : [row.main, row.where ?? '', row.meaning ?? ''].join('\u0000'));

export function sourceBytes(rows: readonly RowInput[]): number {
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

export function validEquationRequest(v: unknown): v is EquationRequest {
  if (!isRecord(v)) return false;
  const r = v;
  if (Object.keys(r).length !== 6 || !Array.isArray(r.input) || r.input.length === 0 || !r.input.every(validRowInput)) return false;
  if (sourceBytes(r.input as RowInput[]) > MAX_EQUATION_SOURCE_BYTES) return false;
  return Array.isArray(r.rows) && r.rows.length > 0 && r.rows.every(x => validEquationRow(x, (r.input as unknown[]).length))
    && JSON.stringify(r.rows).length <= MAX_EQUATION_ROWS_JSON
    && Array.isArray(r.targets) && r.targets.every(t => typeof t === 'string' && SYMBOL.test(t)) && new Set(r.targets).size === r.targets.length
    && (r.domain === 'real' || r.domain === 'complex') && validEquationLimits(r.limits)
    && typeof r.digits === 'number' && Number.isSafeInteger(r.digits) && r.digits >= 1 && r.digits <= 50;
}
