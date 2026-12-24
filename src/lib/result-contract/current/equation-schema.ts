// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalMathValue } from '../../../types/calculator/canonical-result-common';
import type { SerializableMathJson } from '../../../types/calculator/math-payload-types';
import { EQUATION_MATH_SYMBOL, equationMathLatex, isEquationMath } from '../equation-math-latex';
import { checkEquationProblem } from './equation-problem-schema';

const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const keys = (v: Record<string, unknown>, required: string[], optional: string[] = []) =>
  required.every(n => Object.hasOwn(v, n)) && Object.keys(v).every(n => required.includes(n) || optional.includes(n));
const symbol = (v: unknown): v is string => typeof v === 'string' && EQUATION_MATH_SYMBOL.test(v) && !['Pi', 'ExponentialE', 'ImaginaryUnit'].includes(v);
const names = (v: unknown): v is string[] => Array.isArray(v) && v.every(symbol) && new Set(v).size === v.length;
const text = (v: unknown): v is string => typeof v === 'string' && v.trim().length > 0;
const INTEGER = /^(0|-?[1-9][0-9]*)$/;
const OWNER = /^(EQUATION-[A-Z0-9]+(-[A-Z0-9]+)*|unassigned)$/;
const CONDITIONS = ['nonzero', 'positive', 'nonnegative', 'in-domain', 'equal', 'not-equal'];

export class InvalidEquationPrimary {
  readonly message: string;
  readonly path: string;
  constructor(message: string, path: string) { this.message = message; this.path = path; }
}

/**
 * Why a value is not an answer's list of polynomials, or undefined when it is one: each once, the integer coefficients
 * as decimal text in the one way INTEGER allows, the constant term first, of degree ≥ 1 with a positive last one. That
 * each is minimal is the producer's proof.
 */
function polynomialListProblem(v: unknown): string | undefined {
  if (!Array.isArray(v) || v.length === 0) return 'The list of polynomials is empty or not a list.';
  const seen = new Set<string>();
  for (const p of v) {
    if (!Array.isArray(p) || !p.every(c => typeof c === 'string' && INTEGER.test(c))) return 'A stored polynomial must have plain integer coefficients.';
    if (p.length < 2 || p[p.length - 1] === '0' || p[p.length - 1].startsWith('-')) return 'A stored polynomial must have positive degree and a positive last coefficient.';
    const key = p.join();
    if (seen.has(key)) return 'A polynomial is stored twice.';
    seen.add(key);
  }
  return undefined;
}
/** A rational constant: an integer, Rational(p, q), or their negation. */
function rationalConstant(v: unknown): boolean {
  if (typeof v === 'number' || record(v)) return true;
  return Array.isArray(v) && ((v[0] === 'Rational' && v.length === 3) || (v[0] === 'Negate' && v.length === 2 && rationalConstant(v[1])));
}

/** Whether a MathJSON tree mentions symbol `s`. */
function mentions(v: unknown, s: string): boolean {
  const pending = [v];
  while (pending.length) {
    const t = pending.pop();
    if (t === s) return true;
    if (Array.isArray(t)) pending.push(...t.slice(1));
  }
  return false;
}
/** A rational constant's value as [numerator, positive denominator]. */
function rationalValue(v: unknown): [bigint, bigint] | undefined {
  const int = (x: unknown) => (typeof x === 'number' && Number.isSafeInteger(x) ? BigInt(x) : record(x) && typeof x.num === 'string' && INTEGER.test(x.num) ? BigInt(x.num) : undefined);
  if (Array.isArray(v) && v[0] === 'Negate' && v.length === 2) { const r = rationalValue(v[1]); return r && [-r[0], r[1]]; }
  if (Array.isArray(v) && v[0] === 'Rational' && v.length === 3) {
    const n = int(v[1]), d = int(v[2]);
    return n === undefined || d === undefined || d === 0n ? undefined : d < 0n ? [-n, -d] : [n, d];
  }
  const n = int(v);
  return n === undefined ? undefined : [n, 1n];
}

export function checkEquationPrimary(p: unknown, outcomeKind: unknown, counted: () => void): void {
  const bad = (message: string, path: string): never => { throw new InvalidEquationPrimary(message, path); };
  if (!record(p) || !keys(p, ['kind', 'domain', 'targets', 'parameters', 'roots', 'outcome', 'provenance'], ['polynomials', 'assumptions', 'problem']) || p.kind !== 'equation-outcome'
    || (p.domain !== 'real' && p.domain !== 'complex')) return bad('Invalid Equation primary.', '$.primary');
  if (!names(p.targets) || !names(p.parameters) || p.parameters.some(n => (p.targets as string[]).includes(n))) return bad('Targets and parameters must be distinct symbols.', '$.primary.targets');
  // No targets only for a decided statement (every name quantified): its answer is a truth value, or a non-answer.
  const truthSet = record(p.outcome) && p.outcome.kind === 'solved' && record(p.outcome.set) && p.outcome.set.kind === 'truth';
  if ((p.targets.length === 0) !== truthSet && !(p.targets.length === 0 && record(p.outcome) && p.outcome.kind !== 'solved' && p.outcome.kind !== 'empty')) return bad('A truth answer has no targets; every other answer has targets.', '$.primary.targets');
  const targets = p.targets, parameters = p.parameters, domain = p.domain;
  const taken = new Set([...targets, ...parameters]);
  const math = (v: unknown, scope: ReadonlySet<string>, path: string): void => {
    counted();
    if (!record(v) || !keys(v, ['canonicalLatex', 'mathJson']) || !isEquationMath(v.mathJson, scope)) return bad('A math value is outside the Equation grammar or its scope.', path);
    if (v.canonicalLatex !== equationMathLatex(v.mathJson as SerializableMathJson)) return bad('Canonical LaTeX differs from the canonical projection.', `${path}.canonicalLatex`);
  };
  // The polynomials: strict, and named by the roots in their order, so that an answer has one form only.
  if (p.polynomials !== undefined) {
    const problem = polynomialListProblem(p.polynomials);
    if (problem) return bad(problem, '$.primary.polynomials');
  }
  const stored = (p.polynomials as string[][] | undefined)?.length ?? 0;
  let named = 0;
  // Root binders: fresh symbols, independent of each other.
  if (!Array.isArray(p.roots)) return bad('Roots must be a list.', '$.primary.roots');
  const roots: string[] = [];
  // Root binders in the targets: the deepest target each one uses (index into targets).
  const regional = new Map<string, number>();
  p.roots.forEach((b, i) => {
    const path = `$.primary.roots[${i}]`;
    if (record(b) && b.kind === 'isolated-real-point') {
      // A certified solution of a square system: one fresh symbol per coordinate, the system in them, a rational box.
      if (!keys(b, ['kind', 'symbols', 'equations', 'box'])) return bad('Invalid isolated point keys.', path);
      if (!names(b.symbols) || b.symbols.length < 2 || b.symbols.some(n => taken.has(n))) return bad('An isolated point needs fresh symbols, at least two.', `${path}.symbols`);
      if (domain !== 'real') bad('Isolated points are real; the domain must be real.', path);
      const own = new Set(b.symbols), n = b.symbols.length;
      if (!Array.isArray(b.equations) || b.equations.length !== n) return bad('An isolated point needs as many equations as symbols.', `${path}.equations`);
      b.equations.forEach((e, k) => math(e, own, `${path}.equations[${k}]`));
      if (!b.symbols.every(s => (b.equations as CanonicalMathValue[]).some(e => mentions(e.mathJson, s)))) bad('Every symbol of an isolated point appears in its equations.', `${path}.equations`);
      if (!Array.isArray(b.box) || b.box.length !== n) return bad('An isolated point needs one interval per symbol.', `${path}.box`);
      const none = new Set<string>();
      b.box.forEach((iv, k) => {
        const at = `${path}.box[${k}]`;
        if (!record(iv) || !keys(iv, ['lo', 'hi'])) return bad('Invalid box interval keys.', at);
        for (const side of ['lo', 'hi']) {
          math(iv[side], none, `${at}.${side}`);
          if (!rationalConstant((iv[side] as CanonicalMathValue).mathJson)) bad('Box bounds must be rational constants.', `${at}.${side}`);
        }
        const lo = rationalValue((iv.lo as CanonicalMathValue).mathJson), hi = rationalValue((iv.hi as CanonicalMathValue).mathJson);
        if (!lo || !hi || lo[0] * hi[1] >= hi[0] * lo[1]) bad('A box interval needs lo < hi.', at);
      });
      for (const s of b.symbols) { taken.add(s); roots.push(s); }
      return;
    }
    if (!record(b) || !symbol(b.symbol) || taken.has(b.symbol)) return bad('A root binder needs a fresh symbol.', path);
    taken.add(b.symbol);
    roots.push(b.symbol);
    const own = new Set([b.symbol]), none = new Set<string>(), bound = (v: unknown, k: string) => { math(v, none, `${path}.${k}`); if (!rationalConstant((v as CanonicalMathValue).mathJson)) bad('Isolation bounds must be rational constants.', `${path}.${k}`); };
    if (b.kind === 'real-algebraic' || b.kind === 'complex-algebraic') {
      const fields = b.kind === 'real-algebraic' ? ['lo', 'hi'] : ['re', 'im', 'radius'];
      if (!keys(b, ['kind', 'symbol', 'polynomial', ...fields], ['form'])) return bad('Invalid algebraic binder keys.', path);
      const place = b.polynomial;
      if (typeof place !== 'number' || !Number.isInteger(place) || place < 0 || place > named || place >= stored) return bad('A root names a polynomial that is not the next of the list.', `${path}.polynomial`);
      named = Math.max(named, place + 1);
      for (const f of fields) bound(b[f], f);
      if (b.form !== undefined) math(b.form, none, `${path}.form`);
    } else if (b.kind === 'indexed-real-root') {
      if (!keys(b, ['kind', 'symbol', 'polynomial', 'index'], ['lo', 'hi']) || (b.lo === undefined) !== (b.hi === undefined)) return bad('Invalid indexed root keys.', path);
      if (!Number.isSafeInteger(b.index) || (b.index as number) < 1) bad('A root index is a positive integer.', `${path}.index`);
      // Inside a cylindrical region a root may depend on the outer variables of its cell (checked where it is used).
      math(b.polynomial, new Set([b.symbol, ...parameters, ...targets]), `${path}.polynomial`);
      const uses = targets.filter(t => mentions((b.polynomial as CanonicalMathValue).mathJson, t));
      if (uses.length) regional.set(b.symbol, Math.max(...uses.map(t => targets.indexOf(t))));
      if (b.lo !== undefined) { bound(b.lo, 'lo'); bound(b.hi, 'hi'); }
    } else if (b.kind === 'isolated-real-root') {
      if (!keys(b, ['kind', 'symbol', 'expression', 'lo', 'hi'])) return bad('Invalid isolated root keys.', path);
      if (domain !== 'real') bad('Isolated roots are real; the domain must be real.', path);
      math(b.expression, own, `${path}.expression`);
      if (!mentions((b.expression as CanonicalMathValue).mathJson, b.symbol)) bad('An isolated root expression must use its symbol.', `${path}.expression`);
      bound(b.lo, 'lo'); bound(b.hi, 'hi');
      const lo = rationalValue((b.lo as CanonicalMathValue).mathJson), hi = rationalValue((b.hi as CanonicalMathValue).mathJson);
      if (!lo || !hi || lo[0] * hi[1] >= hi[0] * lo[1]) bad('An isolating interval needs lo < hi.', path);
    } else bad('Unknown root binder kind.', path);
  });
  if (named !== stored) return bad('A stored polynomial belongs to no root.', '$.primary.polynomials');
  const outer = new Set([...parameters, ...roots.filter(r => !regional.has(r))]);
  // Assumptions: relations on the declared parameters only (no root binders), orders over ℝ only.
  if (p.assumptions !== undefined) {
    if (!Array.isArray(p.assumptions) || p.assumptions.length === 0 || parameters.length === 0) return bad('Assumptions are a non-empty list on parameters.', '$.primary.assumptions');
    const scope = new Set(parameters);
    p.assumptions.forEach((r, i) => {
      const path = `$.primary.assumptions[${i}]`;
      if (!record(r) || !keys(r, ['op', 'lhs', 'rhs']) || !['eq', 'ne', 'lt', 'le'].includes(r.op as string)) return bad('Invalid assumption.', path);
      if (domain === 'complex' && (r.op === 'lt' || r.op === 'le')) bad('Orders are real only.', path);
      math(r.lhs, scope, `${path}.lhs`); math(r.rhs, scope, `${path}.rhs`);
    });
  }
  const fresh = (list: unknown, path: string): string[] => {
    if (!names(list) || list.some(n => taken.has(n))) return bad('Bound parameters must be fresh symbols.', path);
    return list;
  };
  const condition = (c: unknown, scope: ReadonlySet<string>, path: string) => {
    if (!record(c) || typeof c.kind !== 'string' || !CONDITIONS.includes(c.kind)) return bad('Unknown condition.', path);
    const two = c.kind === 'equal' || c.kind === 'not-equal';
    if (!keys(c, two ? ['kind', 'expr', 'other'] : ['kind', 'expr'])) return bad('Invalid condition keys.', path);
    math(c.expr, scope, `${path}.expr`);
    if (two) math(c.other, scope, `${path}.other`);
  };
  const endpoint = (e: unknown, scope: ReadonlySet<string>, path: string) => {
    if (record(e) && e.kind === 'infinity' && keys(e, ['kind', 'sign']) && (e.sign === 1 || e.sign === -1)) return;
    if (!record(e) || e.kind !== 'value' || !keys(e, ['kind', 'value'])) return bad('Invalid endpoint.', path);
    math(e.value, scope, `${path}.value`);
  };
  const interval = (v: unknown, scope: ReadonlySet<string>, path: string) => {
    if (!record(v) || !keys(v, ['lo', 'hi', 'loClosed', 'hiClosed']) || typeof v.loClosed !== 'boolean' || typeof v.hiClosed !== 'boolean') return bad('Invalid interval.', path);
    endpoint(v.lo, scope, `${path}.lo`); endpoint(v.hi, scope, `${path}.hi`);
    if ((record(v.lo) && v.lo.kind === 'infinity' && v.loClosed) || (record(v.hi) && v.hi.kind === 'infinity' && v.hiClosed)) bad('Infinite ends are open.', path);
  };
  const variables = (v: unknown, path: string) => {
    if (!Array.isArray(v) || v.length !== targets.length || v.some((x, i) => x !== targets[i])) bad('Set variables must be the targets, in order.', path);
  };
  const realOnly = (path: string) => { if (domain !== 'real') bad('This set kind is real only.', path); };
  const points = (list: unknown, scope: ReadonlySet<string>, path: string) => {
    if (!Array.isArray(list)) return bad('Points must be a list.', path);
    list.forEach((pt, i) => {
      if (!Array.isArray(pt) || pt.length !== targets.length) bad('A point has one value per target.', `${path}[${i}]`);
      (pt as unknown[]).forEach((x, j) => math(x, scope, `${path}[${i}][${j}]`));
    });
  };
  const set = (s: unknown, path: string): void => {
    if (!record(s) || typeof s.kind !== 'string') return bad('Invalid set.', path);
    const scope = outer;
    switch (s.kind) {
      case 'finite': if (!keys(s, ['kind', 'variables', 'points'])) break; variables(s.variables, path); return points(s.points, scope, `${path}.points`);
      case 'cofinite': if (!keys(s, ['kind', 'variables', 'except'])) break; variables(s.variables, path); return points(s.except, scope, `${path}.except`);
      case 'intervals':
        if (!keys(s, ['kind', 'variables', 'intervals']) || !Array.isArray(s.intervals)) break;
        realOnly(path); variables(s.variables, path);
        return s.intervals.forEach((v, i) => interval(v, scope, `${path}.intervals[${i}]`));
      case 'union':
        if (!keys(s, ['kind', 'sets']) || !Array.isArray(s.sets) || s.sets.length < 2) break;
        return s.sets.forEach((x, i) => set(x, `${path}.sets[${i}]`));
      case 'case-tree':
        if (!keys(s, ['kind', 'cases']) || !Array.isArray(s.cases) || s.cases.length === 0 || parameters.length === 0) break;
        return s.cases.forEach((c, i) => {
          if (!record(c) || !keys(c, ['conditions', 'set']) || !Array.isArray(c.conditions)) return bad('Invalid case.', `${path}.cases[${i}]`);
          c.conditions.forEach((k, j) => condition(k, scope, `${path}.cases[${i}].conditions[${j}]`));
          set(c.set, `${path}.cases[${i}].set`);
        });
      case 'periodic-set':
        if (!keys(s, ['kind', 'variables', 'period', 'components', 'range']) || !Array.isArray(s.components) || s.components.length === 0) break;
        realOnly(path); variables(s.variables, path);
        math(s.period, scope, `${path}.period`);
        s.components.forEach((v, i) => interval(v, scope, `${path}.components[${i}]`));
        return interval(s.range, scope, `${path}.range`);
      case 'interval-family': {
        if (!keys(s, ['kind', 'variables', 'parameter', 'lo', 'hi', 'loClosed', 'hiClosed'], ['from', 'to'])
          || typeof s.loClosed !== 'boolean' || typeof s.hiClosed !== 'boolean') break;
        realOnly(path); variables(s.variables, path);
        const [k] = fresh([s.parameter], `${path}.parameter`);
        for (const b of ['from', 'to'] as const) if (s[b] !== undefined && (typeof s[b] !== 'string' || !INTEGER.test(s[b] as string))) bad('Family bounds are decimal integers.', `${path}.${b}`);
        if (s.from !== undefined && s.to !== undefined && BigInt(s.from as string) > BigInt(s.to as string)) bad('Empty family range.', path);
        const inner = new Set([...scope, k]);
        math(s.lo, inner, `${path}.lo`); return math(s.hi, inner, `${path}.hi`);
      }
      case 'root-set':
        if (!keys(s, ['kind', 'variables', 'polynomial']) || targets.length !== 1) break;
        variables(s.variables, path);
        return math(s.polynomial, new Set([...scope, targets[0]]), `${path}.polynomial`);
      case 'periodic': case 'parametric': {
        const field = s.kind === 'periodic' ? 'integerParameters' : 'freeParameters';
        if (!keys(s, ['kind', 'variables', 'values', field, 'constraints']) || !Array.isArray(s.values) || s.values.length !== targets.length || !Array.isArray(s.constraints)) break;
        variables(s.variables, path);
        let bound: string[];
        if (s.kind === 'periodic') {
          bound = fresh(s[field], `${path}.${field}`);
          if (bound.length === 0) bad('A periodic set has integer parameters.', `${path}.${field}`);
        } else {
          // Free targets are their own parameters.
          if (!names(s[field]) || (s[field] as string[]).some(t => !targets.includes(t)) || (s[field] as string[]).length === 0) bad('Free parameters are free targets.', `${path}.${field}`);
          bound = s[field] as string[];
        }
        const inner = new Set([...scope, ...bound]);
        s.values.forEach((v, i) => math(v, inner, `${path}.values[${i}]`));
        return s.constraints.forEach((c, i) => condition(c, inner, `${path}.constraints[${i}]`));
      }
      case 'reduced-form': {
        if (!keys(s, ['kind', 'targets', 'relations', 'conditions']) || !Array.isArray(s.relations) || s.relations.length === 0 || !Array.isArray(s.conditions)) break;
        variables(s.targets, `${path}.targets`);
        const inner = new Set([...scope, ...targets]);
        s.relations.forEach((r, i) => {
          if (!record(r) || !keys(r, ['op', 'lhs', 'rhs']) || !['eq', 'ne', 'lt', 'le'].includes(r.op as string)) return bad('Invalid relation.', `${path}.relations[${i}]`);
          if (domain === 'complex' && (r.op === 'lt' || r.op === 'le')) bad('Orders are real only.', `${path}.relations[${i}]`);
          math(r.lhs, inner, `${path}.relations[${i}].lhs`); math(r.rhs, inner, `${path}.relations[${i}].rhs`);
        });
        return s.conditions.forEach((c, i) => condition(c, inner, `${path}.conditions[${i}]`));
      }
      case 'cylindrical': {
        if (!keys(s, ['kind', 'variables', 'cells']) || targets.length < 2) break;
        realOnly(path); variables(s.variables, path);
        // A level-d cell's ends may use the first d − 1 targets and the root binders that use only those.
        const cells = (list: unknown, depth: number, at: string): void => {
          if (!Array.isArray(list) || list.length === 0) return bad('A cell list is non-empty.', at);
          const inner = new Set([...scope, ...targets.slice(0, depth - 1), ...[...regional].filter(([, d]) => d < depth - 1).map(([r]) => r)]);
          list.forEach((c, i) => {
            const cp = `${at}[${i}]`;
            if (!record(c) || !keys(c, ['lo', 'hi', 'loClosed', 'hiClosed'], ['children'])) return bad('Invalid cell.', cp);
            interval({ lo: c.lo, hi: c.hi, loClosed: c.loClosed, hiClosed: c.hiClosed }, inner, cp);
            if (c.children !== undefined) {
              if (depth >= targets.length) return bad('The last variable has no children.', `${cp}.children`);
              cells(c.children, depth + 1, `${cp}.children`);
            }
          });
        };
        return cells(s.cells, 1, `${path}.cells`);
      }
      case 'truth':
        if (!keys(s, ['kind', 'value']) || typeof s.value !== 'boolean' || targets.length !== 0 || path !== '$.primary.outcome.set') break;
        return;
      default: return bad('Unknown set kind.', path);
    }
    bad(`Invalid ${s.kind} set.`, path);
  };
  const o = p.outcome, answer = record(o) && (o.kind === 'solved' || o.kind === 'empty');
  if (!record(o)) return bad('Invalid outcome.', '$.primary.outcome');
  switch (o.kind) {
    case 'solved': if (!keys(o, ['kind', 'set'])) bad('Invalid solved outcome.', '$.primary.outcome'); set(o.set, '$.primary.outcome.set'); break;
    case 'empty': if (!keys(o, ['kind'])) bad('Invalid empty outcome.', '$.primary.outcome'); break;
    case 'undecided': case 'unsupported': if (!keys(o, ['kind', 'reason']) || !text(o.reason)) bad(`Invalid ${o.kind} outcome.`, '$.primary.outcome'); break;
    case 'incomplete': if (!keys(o, ['kind', 'owner', 'reason']) || typeof o.owner !== 'string' || !OWNER.test(o.owner) || !text(o.reason)) bad('Invalid incomplete outcome.', '$.primary.outcome'); break;
    case 'stopped': if (!keys(o, ['kind', 'stop']) || !['work', 'allocation', 'cancelled', 'result-size'].includes(o.stop as string)) bad('Invalid stopped outcome.', '$.primary.outcome'); break;
    default: bad('Unknown outcome kind.', '$.primary.outcome');
  }
  if ((outcomeKind === 'success') !== answer) bad('outcomeKind is success exactly for solved and empty outcomes.', '$.outcomeKind');
  const v = p.provenance;
  if (!record(v) || !keys(v, ['verification', 'rules']) || !Array.isArray(v.rules) || !v.rules.every(text)
    || !(answer ? ['independent', 'tested'] : ['not-applicable']).includes(v.verification as string) || (!answer && v.rules.length)) bad('Invalid provenance.', '$.primary.provenance');
  // The problem it answered (W0B-2 CONTRACT1).
  if (p.problem !== undefined) checkEquationProblem(p.problem, bad);
}
