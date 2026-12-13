// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The bound-problem contract, version 2 (W0A-4 INPUT1 spec §14; W0A-8 adds `meaning`), as TypeScript types and a
// strict decoder: every
// object must have exactly its keys, every value its type, every node a known kind. Anything else throws, so a change
// to the Rust writer that the spec does not describe fails loudly instead of being read loosely. First written for the
// seam-1 comparison (part 4c-2); the Equation page reads its rows through it since W0B-1 WIRING1.

export const BOUND_PROBLEM = 'rezanova-input/bound-problem';
export const VERSION = 2;
export const ROWS = 'rezanova-input/rows';
export const MEANINGS = 'rezanova-input/meanings';
export const RULES = 'rezanova-input/rules';

export interface At { readonly row: number; readonly field: 'main' | 'where' | 'meaning'; readonly start: number; readonly end: number }
export interface Edit { readonly at: At; readonly text: string }
export type RowInput =
  | { readonly math: string }
  | { readonly keyword: string; readonly main: string; readonly where?: string | null; readonly meaning?: string | null };
export interface Fix { readonly title: string; readonly edits: readonly Edit[]; readonly addRows: readonly RowInput[]; readonly removeRows: readonly number[]; readonly jump: At | null }
export interface Reading { readonly rule: string; readonly at: At; readonly text: string; readonly switches: readonly Fix[] }
export interface Diagnostic { readonly rule: string; readonly level: 'error' | 'warning' | 'hint'; readonly at: At; readonly message: string; readonly fixes: readonly Fix[] }
export type SymKind =
  | { readonly k: 'var' | 'param' | 'sequence' | 'matrix' | 'local' | 'independent' | 'free' }
  | { readonly k: 'index'; readonly domain: string | null }
  | { readonly k: 'let' | 'function' | 'field'; readonly arity: number }
  | { readonly k: 'builtin' | 'constant'; readonly id: string };
export interface Symbol {
  readonly id: number; readonly key: string; readonly display: string; readonly kind: SymKind; readonly origin: { readonly k: string };
  readonly target: boolean; readonly guards: readonly unknown[]; readonly vars: readonly number[]; readonly uses: number;
}
export type Row =
  | { readonly kind: 'empty' | 'unreadable' }
  | { readonly kind: 'math'; readonly tree: Node }
  | { readonly kind: 'decl'; readonly keyword: string; readonly symbols: readonly number[]; readonly value: Node | null; readonly conditions: readonly Node[] };
export interface BoundProblem {
  readonly contract: typeof BOUND_PROBLEM; readonly version: typeof VERSION; readonly rows: readonly Row[]; readonly symbols: readonly Symbol[];
  readonly free: readonly number[]; readonly targets: readonly number[]; readonly blocked: boolean;
  readonly readings: readonly Reading[]; readonly diagnostics: readonly Diagnostic[];
}

/** A bound-tree node: its kind, its UTF-16 range, and its kind's fields (spec §14's table). */
export type Node = { readonly k: string; readonly at: readonly [number, number] } & Readonly<Record<string, unknown>>;

/** The decoder's refusal: where the document is not contract version 2, and why. */
export class ContractViolation extends Error {}
const fail = (where: string, what: string): never => { throw new ContractViolation(`${where}: ${what}`); };

type Check = (v: unknown, where: string) => void;
const isObject = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
const str: Check = (v, w) => { if (typeof v !== 'string') fail(w, 'not a string'); };
const bool: Check = (v, w) => { if (typeof v !== 'boolean') fail(w, 'not a boolean'); };
const count: Check = (v, w) => { if (!Number.isSafeInteger(v) || (v as number) < 0) fail(w, 'not a count'); };
const nullable = (c: Check): Check => (v, w) => { if (v !== null) c(v, w); };
const oneOf = (...values: string[]): Check => (v, w) => { if (typeof v !== 'string' || !values.includes(v)) fail(w, `not one of ${values.join(', ')}`); };
const list = (c: Check): Check => (v, w) => {
  if (!Array.isArray(v)) fail(w, 'not an array');
  (v as unknown[]).forEach((x, i) => c(x, `${w}[${i}]`));
};
/** An object with exactly these keys, in this order (the writer's fixed order). */
const shape = (fields: Readonly<Record<string, Check>>): Check => (v, w) => {
  if (!isObject(v)) fail(w, 'not an object');
  const keys = Object.keys(v as object), want = Object.keys(fields);
  if (keys.join() !== want.join()) fail(w, `keys ${keys.join(',')} are not ${want.join(',')}`);
  for (const k of want) fields[k]((v as Record<string, unknown>)[k], `${w}.${k}`);
};

const at = shape({ row: count, field: oneOf('main', 'where', 'meaning'), start: count, end: count });
const rowInput: Check = (v, w) => {
  if (isObject(v) && 'math' in v) return shape({ math: str })(v, w);
  if (isObject(v) && 'where' in v) return shape({ keyword: str, main: str, where: nullable(str), meaning: nullable(str) })(v, w);
  return shape({ keyword: str, main: str })(v, w);
};
const fix = shape({ title: str, edits: list(shape({ at, text: str })), addRows: list(rowInput), removeRows: list(count), jump: nullable(at) });
const OPS = [
  'semicolon', 'mid', 'colon', 'comma', 'iff', 'implies', 'or', 'and', 'eq', 'ne', 'lt', 'le', 'gt', 'ge', 'in', 'notin', 'subset',
  'subseteq', 'supset', 'supseteq', 'to', 'mapsto', 'approx', 'equiv', 'sim', 'cup', 'cap', 'setminus', 'add', 'sub', 'pm', 'mp',
  'cdot', 'times', 'slash', 'div', 'star', 'compose', 'unc',
];
/** An operator: `op`, and for an uncertainty its kind (op_fields in write.rs). */
const opFields = (v: Record<string, unknown>, w: string) => {
  const op = v.op;
  if (typeof op !== 'string' || !OPS.includes(op)) fail(`${w}.op`, `unknown operator ${String(op)}`);
  if (op !== 'unc') { if ('unc' in v) fail(w, 'unc without an uncertainty'); return; }
  const u = v.unc;
  if (isObject(u) && u.k === 'expanded') shape({ k: str, coverage: str })(u, `${w}.unc`);
  else shape({ k: oneOf('standard', 'bounds') })(u, `${w}.unc`);
};
const span: Check = (v, w) => {
  if (!Array.isArray(v) || v.length !== 2 || !v.every(x => Number.isSafeInteger(x) && x >= 0) || v[0] > v[1]) fail(w, 'not a range');
};
const SLOTS = oneOf('base', 'branch', 'order', 'degree', 'parameter', 'count');
const DELIMS = oneOf('paren', 'bracket', 'brace', 'bar', 'doubleBar', 'angle', 'null', 'invisible');

/** Each node kind's fields after k and at: a check, or 'node' / 'node?' / 'nodes' for children (checked on the stack). */
type Field = Check | 'node' | 'node?' | 'nodes';
const NODE_FIELDS: Readonly<Record<string, Readonly<Record<string, Field>>>> = {
  num: { value: str },
  dms: { deg: nullable(str), min: nullable(str), sec: nullable(str) },
  sym: { id: count },
  apply: { head: count, args: 'nodes', slots: 'nodes' },
  entry: { head: count, index: 'nodes' },
  product: { factors: 'nodes' },
  power: { base: 'node', exponent: 'node' },
  infix: { first: 'node', rest: 'nodes' },
  prefix: { op: oneOf('neg', 'plus', 'pm', 'mp', 'not'), operand: 'node' },
  postfix: { op: oneOf('factorial', 'degree', 'percent'), operand: 'node' },
  frac: { numerator: 'node', denominator: 'node' },
  binom: { top: 'node', bottom: 'node' },
  root: { index: 'node?', radicand: 'node' },
  group: { open: DELIMS, close: DELIMS, body: 'node' },
  interval: { openLeft: bool, openRight: bool, lo: 'node', hi: 'node' },
  abs: { body: 'node' },
  norm: { body: 'node' },
  accent: { accent: oneOf('overline', 'bar', 'tilde', 'hat', 'vec', 'dot', 'ddot'), body: 'node' },
  oneSided: { side: oneOf('plus', 'minus', 'pm', 'mp', 'star'), body: 'node' },
  restricted: { set: 'node', op: str, bound: 'node' },
  bigOp: { op: oneOf('sum', 'prod', 'int', 'iint', 'iiint', 'oint', 'lim'), locals: list(count), lower: 'node?', upper: 'node?', body: 'node' },
  quant: { op: oneOf('forall', 'exists'), local: count, condition: 'node?', body: 'node' },
  unit: { id: str },
  derivative: { head: count, slots: 'nodes', order: 'node', args: 'nodes' },
  diff: { wrt: list(shape({ var: count, order: count })), body: 'node' },
  differential: { var: count },
  fracDeriv: { convention: nullable(oneOf('caputo', 'riemannLiouville')), var: nullable(count), lower: 'node?', order: 'node', body: 'node' },
  nabla: { power: count, body: 'node?' },
  invalid: {},
};

/** Checks a tree with an explicit stack (trees nest as deep as the binder allows). */
const tree: Check = (root, where) => {
  const stack: [unknown, string][] = [[root, where]];
  while (stack.length > 0) {
    const [v, w] = stack.pop() as [unknown, string];
    if (!isObject(v)) fail(w, 'not a node');
    const node = v as Record<string, unknown>;
    // A slot ({slot, value}) or an infix operand ({op, …, operand}) wraps a node.
    if ('slot' in node) { shape({ slot: SLOTS, value: () => {} })(node, w); stack.push([node.value, `${w}.value`]); continue; }
    if ('operand' in node && !('k' in node)) {
      const keys = Object.keys(node);
      if (!['op,operand', 'op,unc,operand'].includes(keys.join())) fail(w, `keys ${keys.join(',')} are not an operand's`);
      opFields(node, w);
      stack.push([node.operand, `${w}.operand`]);
      continue;
    }
    const kind = node.k;
    if (typeof kind !== 'string' || !(kind in NODE_FIELDS)) fail(w, `unknown node kind ${String(kind)}`);
    const fields = NODE_FIELDS[kind as string];
    const keys = Object.keys(node), want = ['k', 'at', ...Object.keys(fields)];
    const restricted = kind === 'restricted';
    if (!restricted && keys.join() !== want.join()) fail(w, `${String(kind)} keys ${keys.join(',')} are not ${want.join(',')}`);
    span(node.at, `${w}.at`);
    if (restricted) {
      if (!['k,at,set,op,bound', 'k,at,set,op,unc,bound'].includes(keys.join())) fail(w, `restricted keys ${keys.join(',')}`);
      opFields(node, w);
      stack.push([node.set, `${w}.set`], [node.bound, `${w}.bound`]);
      continue;
    }
    for (const [key, f] of Object.entries(fields)) {
      const value = node[key], here = `${w}.${key}`;
      if (f === 'node') stack.push([value, here]);
      else if (f === 'node?') { if (value !== null) stack.push([value, here]); }
      else if (f === 'nodes') {
        if (!Array.isArray(value)) fail(here, 'not an array');
        (value as unknown[]).forEach((x, i) => stack.push([x, `${here}[${i}]`]));
      } else f(value, here);
    }
  }
};

const symKind: Check = (v, w) => {
  if (!isObject(v)) fail(w, 'not an object');
  const k = (v as Record<string, unknown>).k;
  switch (k) {
    case 'var': case 'param': case 'sequence': case 'matrix': case 'local': case 'independent': case 'free': return shape({ k: str })(v, w);
    case 'index': return shape({ k: str, domain: nullable(oneOf('R', 'C', 'Q', 'Z', 'N0', 'N1')) })(v, w);
    case 'let': case 'function': case 'field': return shape({ k: str, arity: count })(v, w);
    case 'builtin': case 'constant': return shape({ k: str, id: str })(v, w);
    default: return fail(w, `unknown symbol kind ${String(k)}`);
  }
};
const origin: Check = (v, w) => {
  if (!isObject(v)) fail(w, 'not an object');
  const k = (v as Record<string, unknown>).k;
  switch (k) {
    case 'declared': case 'inline': case 'meaning': case 'local': return shape({ k: str, row: count })(v, w);
    case 'builtin': case 'undeclared': return shape({ k: str })(v, w);
    case 'default': case 'inferred': return shape({ k: str, rule: str })(v, w);
    default: return fail(w, `unknown origin ${String(k)}`);
  }
};
const guard: Check = (v, w) => {
  if (isObject(v) && v.k === 'in') return shape({ k: str, domain: oneOf('R', 'C', 'Q', 'Z', 'N0', 'N1') })(v, w);
  if (!isObject(v) || v.k !== 'cmp') return fail(w, 'not a guard');
  opFields(v, w);
  tree(v.value, `${w}.value`);
};
const symbol = shape({ id: count, key: str, display: str, kind: symKind, origin, target: bool, guards: list(guard), vars: list(count), uses: count });
const row: Check = (v, w) => {
  if (!isObject(v)) fail(w, 'not an object');
  switch ((v as Record<string, unknown>).kind) {
    case 'empty': case 'unreadable': return shape({ kind: str })(v, w);
    case 'math': return shape({ kind: str, tree })(v, w);
    case 'decl': return shape({ kind: str, keyword: str, symbols: list(count), value: nullable(tree), conditions: list(tree) })(v, w);
    default: return fail(w, 'unknown row kind');
  }
};
const document = shape({
  contract: oneOf(BOUND_PROBLEM), version: (v, w) => { if (v !== VERSION) fail(w, `not ${VERSION}`); },
  rows: list(row), symbols: list(symbol), free: list(count), targets: list(count), blocked: bool,
  readings: list(shape({ rule: str, at, text: str, switches: list(fix) })),
  diagnostics: list(shape({ rule: str, level: oneOf('error', 'warning', 'hint'), at, message: str, fixes: list(fix) })),
});

/** Decodes a bound problem, or throws naming the first place it is not contract version 2. */
/** A bound name's kind as the contract writes it (`{k:'var'}`, `{k:'constant', id}`, ...): for stored problems. */
export function isSymKind(v: unknown): v is SymKind {
  try { symKind(v, '$'); return true; } catch (e) { if (e instanceof ContractViolation) return false; throw e; }
}

/** A bound name's origin as the contract writes it (`{k:'declared', row}`, `{k:'default', rule}`, ...). */
export function isOrigin(v: unknown): v is Symbol['origin'] {
  try { origin(v, '$'); return true; } catch (e) { if (e instanceof ContractViolation) return false; throw e; }
}

const KEYWORDS = new Set(['var', 'param', 'constant', 'let', 'function', 'sequence', 'index']);
const optionalText = (v: unknown) => v === undefined || v === null || typeof v === 'string';

/** A page row as the binder takes it: `{math}`, or a declaration's keyword with its fields. */
export function validRowInput(v: unknown): v is RowInput {
  if (!isObject(v)) return false;
  const keys = Object.keys(v);
  if ('math' in v) return keys.length === 1 && typeof v.math === 'string';
  return typeof v.keyword === 'string' && KEYWORDS.has(v.keyword) && typeof v.main === 'string' && optionalText(v.where) && optionalText(v.meaning)
    && keys.every(k => ['keyword', 'main', 'where', 'meaning'].includes(k));
}

/** A binder module's build identity (`ri_build`, W0B-2 CONTRACT1): the input crate's version and its sources' hash. */
export const BUILD_IDENTITY = /^rezanova-input \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/;

export function decodeBoundProblem(text: string): BoundProblem {
  let doc: unknown;
  try { doc = JSON.parse(text); } catch (e) { return fail('bound problem', `not JSON: ${String(e)}`); }
  document(doc, 'bound problem');
  const p = doc as BoundProblem;
  // Every symbol id a tree or list names exists.
  const ids = p.symbols.length;
  p.symbols.forEach((s, i) => { if (s.id !== i) fail(`symbols[${i}]`, `id ${s.id}`); });
  for (const id of [...p.free, ...p.targets]) if (id >= ids) fail('free/targets', `no symbol ${id}`);
  return p;
}

/** A meaning of the registry (the meanings document, W0A-8): what `constant` rows and the meaning menu offer. */
export interface MeaningEntry {
  readonly id: string;
  readonly kind: 'math-constant' | 'exact-constant' | 'measured-constant' | 'set' | 'name';
  readonly name: string;
  readonly symbol: string;
  /** Conventional symbols in plain form (`q_e`, `k_B`, `\varepsilon_0`). */
  readonly symbols: readonly string[];
  /** Whether a `constant` row takes it. */
  readonly constant: boolean;
}
const meaningsDocument = shape({
  contract: oneOf(MEANINGS), version: (v, w) => { if (v !== VERSION) fail(w, `not ${VERSION}`); },
  meanings: list(shape({
    id: str, kind: oneOf('math-constant', 'exact-constant', 'measured-constant', 'set', 'name'), name: str, symbol: str,
    symbols: list(str), constant: bool,
  })),
});

/** Decodes the meanings document, or throws naming the first place it is not version 2. */
export function decodeMeanings(text: string): readonly MeaningEntry[] {
  let doc: unknown;
  try { doc = JSON.parse(text); } catch (e) { return fail('meanings', `not JSON: ${String(e)}`); }
  meaningsDocument(doc, 'meanings');
  return (doc as { meanings: MeaningEntry[] }).meanings;
}

/** One of the binder's rules (the rules document, W0B-1 WIRING1 part 1b): its id, its diagnostics' level, a title. */
export interface RuleEntry {
  readonly id: string;
  /** `reading` for rules that give visible defaults (Names chips) rather than diagnostics. */
  readonly level: 'error' | 'warning' | 'hint' | 'reading';
  readonly title: string;
}
const rulesDocument = shape({
  contract: oneOf(RULES), version: (v, w) => { if (v !== VERSION) fail(w, `not ${VERSION}`); },
  rules: list(shape({ id: str, level: oneOf('error', 'warning', 'hint', 'reading'), title: str })),
});

/** Decodes the rules document, or throws naming the first place it is not version 2. */
export function decodeRules(text: string): readonly RuleEntry[] {
  let doc: unknown;
  try { doc = JSON.parse(text); } catch (e) { return fail('rules', `not JSON: ${String(e)}`); }
  rulesDocument(doc, 'rules');
  return (doc as { rules: RuleEntry[] }).rules;
}
