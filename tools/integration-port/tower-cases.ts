// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G3a: runs TypeScript's tower arithmetic on a list of cases, one output line per case, in its own process, so
// that vectors-g3a.ts can stop a case at the owner's 3-minute wall-clock ceiling and resume after it.
//   PORT3_TOWER_CASES=1 node_modules/.bin/vite-node tools/integration-port/tower-cases.ts <cases.json> <first index>
// A case is {op: 'mul' | 'add', h, a, b}, {op: 'gcd', h, a, b} (polynomials in z over the field of height h, as
// `(e_0,e_1,…)`), {op: 'der', h, rules, e} (rules for heights 2…h, `;`-separated `(c_0,…)`, t′ = Σ c_i t^i), or
// {op: 'sys', h, columns, matrix, rhs} (rows `;`-separated, entries `,`-separated), {op: 'fac', h, a}, or
// {op: 'chain', h, kind}: a tower built here (logarithms of the previous generator, exponentials of x^j, or both
// alternating), whose derivatives of t_top and of x + t_middle + t_top are printed as `der` lines. Inputs
// are TypeScript's nested text (`{n_0|…}/{d_0|…}`, rationals at height 0), as captured; every value is printed in
// the flat canonical form vectors-g3a.ts documents.
import { readFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { DifferentialField, type DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { rationalField as Q } from '../../src/lib/symbolic-engine/integration/core/field';
import { rational, integerGcd, type Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { PolynomialRing } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import { polynomialGcd } from '../../src/lib/symbolic-engine/integration/core/polynomial-division';
import { factorCoefficientDomain } from '../../src/lib/symbolic-engine/integration/core/factorization-domain';
import { flattenFactorCoefficient, unflattenFactorCoefficient } from '../../src/lib/symbolic-engine/integration/core/factorization-conversion';
import { MultivariateRing, type MultivariatePolynomial } from '../../src/lib/symbolic-engine/integration/core/multivariate-polynomial';
import { multivariateGcd } from '../../src/lib/symbolic-engine/integration/core/multivariate-gcd';
import { descendCoefficientSystem } from '../../src/lib/symbolic-engine/integration/core/recursive-coefficient-system';
import { solveLinearSystem } from '../../src/lib/symbolic-engine/integration/core/linear-system';
import { factorRecursivePolynomial } from '../../src/lib/symbolic-engine/integration/core/recursive-polynomial-factorization';
import { INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';

export interface TowerCase { op: 'mul' | 'add' | 'gcd' | 'der' | 'chain' | 'sys' | 'fac'; h: number; a?: string; b?: string; rules?: string; e?: string; kind?: 'log' | 'exp' | 'mixed'; flat?: boolean; columns?: number; matrix?: string; rhs?: string }

// The flat normalization below runs TypeScript's multivariate GCD over Q, whose remainders outgrow the kernel tests'
// integer bound on some captured inputs; the exporter's own context allows far larger integers.
const limits = { work: 1e15, integerBits: 1 << 24, degree: 1e6, allocation: 1e15 };
const c0 = new ExecutionContext(limits);
const base = DifferentialField.rationals(c0, INTEGRATION_BOUNDS);
const Kx = DifferentialField.rationalFunctions(c0, base, 'x', INTEGRATION_BOUNDS);

/** The top-level items of `{a|b|…}` (or of `(a,b,…)` with `,`). */
function items(text: string, open: string, close: string, sep: string): string[] {
  const inner = text.slice(text.indexOf(open) + 1, text.lastIndexOf(close));
  const out: string[] = [];
  let depth = 0, start = 0;
  for (let i = 0; i < inner.length; i++) {
    const ch = inner[i];
    if (ch === '{' || ch === '(') depth++;
    else if (ch === '}' || ch === ')') depth--;
    else if (ch === sep && depth === 0) { out.push(inner.slice(start, i)); start = i + 1; }
  }
  if (inner.length) out.push(inner.slice(start));
  return out;
}
/** The two sides of `{…}/{…}` at the top level. */
function sides(text: string): [string, string] {
  let depth = 0;
  for (let i = 0; i < text.length; i++) {
    if (text[i] === '{') depth++;
    else if (text[i] === '}') { depth--; if (depth === 0) return [text.slice(0, i + 1), text.slice(i + 2)]; }
  }
  throw new Error(`not a fraction: ${text}`);
}
function parseRational(text: string): Rational {
  const [n, d] = text.split('/');
  return rational(c0, BigInt(n), BigInt(d ?? '1'));
}
/** An element of F from nested text (a rational stands for a constant). */
export function parseIn(ctx: ExecutionContext, F: DifferentialField, text: string): E {
  if (F.height === 0) return base.scalar(ctx, parseRational(text));
  if (!text.startsWith('{')) return F.make(ctx, [parseIn(ctx, F.parent!, text)], [F.parent!.fromInteger(ctx, 1n)]);
  const [n, d] = sides(text);
  return F.make(ctx, items(n, '{', '}', '|').map(t => parseIn(ctx, F.parent!, t)), items(d, '{', '}', '|').map(t => parseIn(ctx, F.parent!, t)));
}

/** An element of F from the flat canonical text `<terms>//<terms>` (TypeScript's own inverse conversion). */
export function parseFlat(ctx: ExecutionContext, F: DifferentialField, text: string): E {
  const ring = MultivariateRing.create(ctx, Q, F.height), domain = factorCoefficientDomain(ctx, F);
  const side = (s: string) => {
    const inner = s.slice(1, -1);
    return ring.make(ctx, inner ? inner.split('|').map(term => {
      const [powers, c] = term.split(':');
      return { powers: powers ? powers.split('.').map(Number) : [], coefficient: rational(ctx, BigInt(c), 1n) };
    }) : []);
  };
  const [n, d] = text.split('//');
  return F.exactDivide(ctx, unflattenFactorCoefficient(ctx, domain, ring, side(n)), unflattenFactorCoefficient(ctx, domain, ring, side(d)));
}
const parseAny = (ctx: ExecutionContext, F: DifferentialField, text: string, isFlat: boolean | undefined) => (isFlat ? parseFlat(ctx, F, text) : parseIn(ctx, F, text));

/** Formal levels over Q(x) with these rules (a rule's coefficients are elements of the level below). */
export function chain(ctx: ExecutionContext, rules: string[][], isFlat?: boolean): DifferentialField[] {
  const fields = [base, Kx];
  rules.forEach((coefficients, i) => {
    const parent = fields[fields.length - 1];
    fields.push(DifferentialField.formal(ctx, parent, `t${i + 1}`, coefficients.map(t => parseAny(ctx, parent, t, isFlat)), INTEGRATION_BOUNDS));
  });
  return fields;
}
let dummy: DifferentialField[] | null = null;
/** Formal levels with t′ = t, for arithmetic that never differentiates. */
export function dummyChain(ctx: ExecutionContext, height: number): DifferentialField {
  if (!dummy || dummy.length <= height) dummy = chain(ctx, Array.from({ length: Math.max(height, 16) }, () => ['0', '1']));
  return dummy[height];
}

const big = (v: Rational) => v;
/** The flat canonical text of an element of F: reduced, integral, the denominator's leading coefficient positive. */
export function flat(ctx: ExecutionContext, F: DifferentialField, e: E): string {
  const ring = MultivariateRing.create(ctx, Q, F.height);
  const f = flattenFactorCoefficient(ctx, factorCoefficientDomain(ctx, F), ring, e);
  const g = multivariateGcd(ctx, ring, f.numerator, f.denominator);
  const terms = (p: MultivariatePolynomial<Rational>) => p.terms.map(t => ({ powers: [...t.powers], c: big(t.coefficient) }));
  const n = terms(g.left), d = terms(g.right);
  let lcm = 1n;
  for (const t of [...n, ...d]) lcm = lcm / integerGcd(c0, lcm, t.c.denominator) * t.c.denominator;
  const ints = (ts: typeof n) => ts.map(t => ({ powers: t.powers, k: t.c.numerator * (lcm / t.c.denominator) }));
  let ni = ints(n), di = ints(d);
  let common = 0n;
  for (const t of [...ni, ...di]) common = integerGcd(c0, common, t.k);
  const order = (a: number[], b: number[]) => { for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return b[i] - a[i]; return 0; };
  ni = ni.map(t => ({ ...t, k: t.k / common })).sort((a, b) => order(a.powers, b.powers));
  di = di.map(t => ({ ...t, k: t.k / common })).sort((a, b) => order(a.powers, b.powers));
  if (di.length && di[0].k < 0n) { ni = ni.map(t => ({ ...t, k: -t.k })); di = di.map(t => ({ ...t, k: -t.k })); }
  if (!ni.length) di = [{ powers: Array(F.height).fill(0), k: 1n }];
  const side = (ts: typeof ni) => `<${ts.map(t => `${t.powers.join('.')}:${t.k}`).join('|')}>`;
  return `${side(ni)}//${side(di)}`;
}

/** A tower built level by level: t_j = log t_{j−1} (t_1 = log x), or e^{x^j}, or alternating; the derivative of
 * x + t_middle + t_top. */
function chainCase(ctx: ExecutionContext, k: TowerCase, setInputs: (i: string[]) => void): string[] {
  const fields: DifferentialField[] = [base, Kx];
  for (let level = 1; level < k.h; level++) {
    const F = fields[fields.length - 1];
    const log = k.kind === 'log' || (k.kind === 'mixed' && level % 2 === 1);
    let rule: E[];
    if (log) {
      const argument = level === 1 ? F.generator(ctx) : F.generator(ctx);
      rule = [F.exactDivide(ctx, composeDifferentialDerivative(ctx, F, argument).derivative, argument)];
    } else {
      const xs = Array<E>(level + 1).fill(base.fromInteger(ctx, 0n)); xs[level] = base.fromInteger(ctx, 1n);
      const argument = F.embed(ctx, Kx.make(ctx, xs));
      rule = [F.fromInteger(ctx, 0n), composeDifferentialDerivative(ctx, F, argument).derivative];
    }
    fields.push(DifferentialField.formal(ctx, F, `t${level}`, rule, INTEGRATION_BOUNDS));
  }
  const F = fields[k.h], middle = fields[Math.max(2, Math.floor(k.h / 2))];
  const embedTo = (e: E, from: DifferentialField) => { let v = e, o = from; while (o !== F) { const next = fields[fields.indexOf(o) + 1]; v = next.embed(ctx, v); o = next; } return v; };
  const x = embedTo(Kx.generator(ctx), Kx), e = F.add(ctx, x, F.add(ctx, embedTo(middle.generator(ctx), middle), F.generator(ctx)));
  const flatRules = fields.slice(2).map((f, i) => flatPoly(ctx, fields[i + 1], f.rule!.coefficients)).join(';');
  setInputs([`${k.h}`, flatRules, flat(ctx, F, e)]);
  return [flat(ctx, F, composeDifferentialDerivative(ctx, F, e).derivative)];
}
const flatPoly = (ctx: ExecutionContext, F: DifferentialField, cs: readonly E[]) => `(${cs.map(e => flat(ctx, F, e)).join(';')})`;
const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };

/** One case's output line. */
export function runCase(k: TowerCase): string {
  const ctx = new ExecutionContext(limits);
  let inputs: string[] = [], outputs: string[];
  try {
    outputs = ctx.operation(() => {
      if (k.op === 'mul' || k.op === 'add') {
        const F = dummyChain(ctx, k.h), a = parseAny(ctx, F, k.a!, k.flat), b = parseAny(ctx, F, k.b!, k.flat);
        inputs = [`${k.h}`, flat(ctx, F, a), flat(ctx, F, b)];
        return [flat(ctx, F, k.op === 'mul' ? F.multiply(ctx, a, b) : F.add(ctx, a, b))];
      }
      if (k.op === 'gcd') {
        const F = dummyChain(ctx, k.h), ring = new PolynomialRing(F, 'z');
        const poly = (t: string) => ring.make(ctx, items(t, '(', ')', k.flat ? ';' : ',').map(x => parseAny(ctx, F, x, k.flat)));
        const a = poly(k.a!), b = poly(k.b!);
        inputs = [`${k.h}`, flatPoly(ctx, F, a.coefficients), flatPoly(ctx, F, b.coefficients)];
        return [flatPoly(ctx, F, polynomialGcd(ctx, ring, a, b).coefficients)];
      }
      if (k.op === 'chain') return chainCase(ctx, k, (i: string[]) => { inputs = i; });
      if (k.op === 'sys') {
        const F = dummyChain(ctx, k.h), parse = (t: string) => parseAny(ctx, F, t, k.flat);
        const rhs = k.rhs ? k.rhs.split(',').map(parse) : [];
        // Rows without entries print as nothing: with no unknowns, there is one empty row per right-hand side.
        const matrix = k.columns === 0 ? rhs.map(() => []) : k.matrix ? k.matrix.split(';').map(row => (row ? row.split(',').map(parse) : [])) : [];
        inputs = [`${k.h}`, `${k.columns}`, matrix.map(row => row.map(e => flat(ctx, F, e)).join(',')).join(';') || '-', rhs.map(e => flat(ctx, F, e)).join(',') || '-'];
        const system = descendCoefficientSystem(ctx, F, { rows: matrix.length, columns: k.columns!, matrix, rhs }, INTEGRATION_BOUNDS).system;
        const solution = solveLinearSystem(ctx, Q, system);
        const qs = (vs: readonly Rational[]) => vs.map(v => (v.denominator === 1n ? `${v.numerator}` : `${v.numerator}/${v.denominator}`)).join(',');
        if (solution.kind === 'inconsistent') return ['inconsistent'];
        return ['consistent', qs(solution.particular) || '-', solution.nullspace.map(qs).join(';') || '-'];
      }
      if (k.op === 'fac') {
        const F = dummyChain(ctx, k.h), ring = new PolynomialRing(F, 'z');
        const p = ring.make(ctx, items(k.a!, '(', ')', k.flat ? ';' : ',').map(x => parseAny(ctx, F, x, k.flat)));
        inputs = [`${k.h}`, flatPoly(ctx, F, p.coefficients)];
        const r = factorRecursivePolynomial(ctx, ring, p, INTEGRATION_BOUNDS);
        if (r.kind === 'zero') return ['zero'];
        return [flat(ctx, F, r.unit), r.factors.map(f => `${flatPoly(ctx, F, f.polynomial.coefficients)}^${f.multiplicity}`).join('&') || '-'];
      }
      const rules = k.flat ? k.rules!.split(');(').map(r => r.replace(/^\(|\)$/g, '')).map(r => (r ? r.split(';') : []))
        : k.rules!.split(';').map(r => items(r, '(', ')', ','));
      const fields = chain(ctx, rules, k.flat), F = fields[k.h], e = parseAny(ctx, F, k.e!, k.flat);
      const flatRules = rules.map((_, i) => flatPoly(ctx, fields[i + 1], fields[i + 2].rule!.coefficients)).join(';');
      inputs = [`${k.h}`, flatRules, flat(ctx, F, e)];
      return [flat(ctx, F, composeDifferentialDerivative(ctx, F, e).derivative)];
    });
  } catch (e) { outputs = [code(e)]; }
  return [k.op === 'chain' ? 'der' : k.op, ...inputs, '=>', ...outputs].join('\t');
}

// Run as a script when vectors-g3a.ts spawns it (vite-node does not pass the script's path in argv).
if (process.env.PORT3_TOWER_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as TowerCase[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
}
