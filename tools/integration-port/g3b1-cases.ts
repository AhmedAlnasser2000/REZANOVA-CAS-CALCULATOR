// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G3b1: runs TypeScript's compact solver, pole resonances, constant extraction, conditions, logarithmic
// relations, membership and hyperexponential resonance on a list of cases, one output line per case, in its own
// process, so that vectors-g3b1.ts can stop a case at the owner's 3-minute wall-clock ceiling and resume after it.
//   PORT3_G3B1_CASES=1 node_modules/.bin/vite-node tools/integration-port/g3b1-cases.ts <cases.json> <first index>
// Elements are TypeScript's nested text (as captured) or the flat canonical form (`flat: true`, from the vectors);
// every value is printed in the flat form vectors-g3b1.ts documents.
import { readFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { DifferentialField, type DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { CertifiedTowerView } from '../../src/lib/symbolic-engine/integration/core/recursive-certified-tower';
import { certifyStructuredDifferentialExtensionWithin } from '../../src/lib/symbolic-engine/integration/core/structured-differential-admission';
import { certifyRecursiveDifferentialExtension } from '../../src/lib/symbolic-engine/integration/core/recursive-differential-admission';
import { solveCompactRationalLinearSystemWithin } from '../../src/lib/symbolic-engine/integration/core/compact-rational-linear';
import { normalPoleResonance } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-poles';
import { extractRecursiveConstant } from '../../src/lib/symbolic-engine/integration/core/recursive-constant-extraction';
import { recursiveConditions, type RecursiveCondition } from '../../src/lib/symbolic-engine/integration/core/recursive-conditions';
import { restrictionEntries } from '../../src/lib/symbolic-engine/integration/core/ordered-restrictions';
import { solveRecursiveLogarithmicRelationsWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-logarithmic-relations';
import { solveRecursiveLogarithmicMembershipWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-logarithmic-membership';
import { solveHyperexponentialResonance } from '../../src/lib/symbolic-engine/integration/core/recursive-hyperexponential-resonance';
import type { RadicalRelation } from '../../src/lib/symbolic-engine/integration/core/rational-logarithmic-relations';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { chain, flat, parseFlat, parseIn } from './tower-cases';

/** A level of a certified tower: its construction (`log`, `exp`, or `prim`/`hyp` given by the integrand) and the
 * argument or integrand; its rule t′ = Σ c_i t^i follows. */
export interface G3b1Level { tag: 'log' | 'exp' | 'prim' | 'hyp'; arg: string }
export interface G3b1Source { path: string; h: number; e: string; nonzero: boolean }
export interface G3b1Case {
  op: 'cls' | 'pole' | 'const' | 'cond' | 'rel' | 'mem' | 'res'; flat?: boolean;
  h?: number; rules?: string; levels?: G3b1Level[];
  n?: number; matrix?: string[][]; rhs?: string[];
  a?: string; prime?: string; e?: string; inputs?: string[]; sources?: G3b1Source[];
}

export const limits = { work: 1e15, integerBits: 1 << 24, degree: 1e6, allocation: 1e15 };
export const MANY = 5000;

export const q = (v: Rational) => (v.denominator === 1n ? `${v.numerator}` : `${v.numerator}/${v.denominator}`);
export const qs = (vs: readonly Rational[]) => vs.map(q).join(',') || '-';
export const list = (xs: readonly string[]) => xs.join(';') || '-';
export const parseQ = (ctx: ExecutionContext, t: string) => { const [n, d] = t.split('/'); return rational(ctx, BigInt(n), BigInt(d ?? '1')); };
export const relation = (b: RadicalRelation) => `${b.coefficients.map(q).join(',')}|${b.valuations.map(q).join(',')}|${b.index}|${b.powers.join(',')}`;
export const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };

export function parse(ctx: ExecutionContext, F: DifferentialField, text: string, isFlat?: boolean): E {
  return isFlat ? parseFlat(ctx, F, text) : parseIn(ctx, F, text);
}
/** The coefficients of `(c_0;c_1;…)`. */
export const coefficients = (text: string) => { const inner = text.slice(1, -1); return inner ? inner.split(';') : []; };
/** Rules `(…);(…)` as coefficient lists. */
export const ruleLists = (text: string) => (text ? text.split(');(').map(r => coefficients(`(${r.replace(/^\(|\)$/g, '')})`)) : []);
export const flatPoly = (ctx: ExecutionContext, F: DifferentialField, cs: readonly E[]) => `(${cs.map(e => flat(ctx, F, e)).join(';')})`;
const flatRules = (ctx: ExecutionContext, fields: readonly DifferentialField[]) =>
  fields.slice(2).map((f, i) => flatPoly(ctx, fields[i + 1], f.rule!.coefficients)).join(';') || '-';

// Certified views are rebuilt once per tower, by structured admission (log, exp) or recursive admission (prim, hyp), as
// the kernel tests' fixtures build them.
const viewContext = new ExecutionContext(limits);
const views = new Map<string, CertifiedTowerView[]>();
export function certified(levels: readonly G3b1Level[], isFlat?: boolean): CertifiedTowerView[] {
  const key = JSON.stringify([levels, !!isFlat]);
  const known = views.get(key);
  if (known) return known;
  const c = viewContext;
  const built = c.operation(() => {
    const base = chain(c, [])[1];
    const out = [CertifiedTowerView.rationalFunctions(c, base, bounds)];
    levels.forEach((level, i) => {
      const parent = out[out.length - 1], P = parent.owner, argument = parse(c, P, level.arg, isFlat);
      // The rule follows from the construction: log a′/a, exp a′·t, or the integrand.
      const derivative = composeDifferentialDerivative(c, P, argument).derivative;
      const rate = level.tag === 'log' ? P.exactDivide(c, derivative, argument) : level.tag === 'exp' ? derivative : argument;
      const rule = level.tag === 'log' || level.tag === 'prim' ? [rate] : [P.fromInteger(c, 0n), rate];
      const owner = DifferentialField.formal(c, P, `t${i + 1}`, rule, bounds);
      const decision = level.tag === 'log' || level.tag === 'exp'
        ? certifyStructuredDifferentialExtensionWithin(c, parent, owner, { kind: level.tag === 'log' ? 'logarithm' : 'exponential', argument }, bounds)
        : certifyRecursiveDifferentialExtension(c, parent, owner, { kind: level.tag === 'prim' ? 'primitive' : 'hyperexponential', integrand: argument }, bounds);
      if (decision.kind !== 'admitted' || !decision.view) throw new Error(`level ${i + 2} not admitted`);
      out.push(decision.view);
    });
    return out;
  });
  views.set(key, built);
  return built;
}
export function levelInputs(ctx: ExecutionContext, chainViews: readonly CertifiedTowerView[], levels: readonly G3b1Level[], isFlat?: boolean): string[] {
  const tags = levels.map(l => l.tag).join(',') || '-';
  const args = levels.map((l, i) => flat(ctx, chainViews[i].owner, parse(ctx, chainViews[i].owner, l.arg, isFlat))).join(';') || '-';
  const rules = chainViews.slice(1).map(v => flatPoly(ctx, v.parent!.owner, v.owner.rule!.coefficients)).join(';') || '-';
  return [tags, args, rules];
}
export function conditionsText(ctx: ExecutionContext, F: DifferentialField, cs: Parameters<typeof restrictionEntries<RecursiveCondition>>[1]): string {
  const out: string[] = [];
  for (const c of restrictionEntries<RecursiveCondition>(ctx, cs)) {
    if (out.length >= MANY) return 'many';
    out.push(`${c.kind === 'denominator' ? 'd' : 'l'},${c.path},${flat(ctx, F, c.value)}`);
  }
  return list(out);
}

/** One case's output line. */
export function runCase(k: G3b1Case): string {
  const ctx = new ExecutionContext(limits);
  let inputs: string[] = [], outputs: string[];
  try {
    outputs = ctx.operation(() => {
      if (k.op === 'cls') {
        const matrix = k.matrix!.map(r => r.map(t => parseQ(ctx, t))), rhs = k.rhs!.map(t => parseQ(ctx, t));
        inputs = [`${k.n}`, matrix.map(r => r.map(q).join(',')).join(';') || '-', qs(rhs)];
        const s = solveCompactRationalLinearSystemWithin(ctx, { rows: matrix.length, columns: k.n!, matrix, rhs });
        const block = (m: readonly (readonly Rational[])[]) => m.map(r => r.map(q).join(',')).join(';') || '-';
        return [s.independentRows.join(',') || '-', s.pivots.join(',') || '-', block(s.inverse), block(s.nullspace),
          s.kind, qs(s.kind === 'consistent' ? s.particular : s.witness)];
      }
      if (k.op === 'rel' || k.op === 'mem' || k.op === 'res') {
        const levels = k.levels!, cv = certified(levels, k.flat), view = cv[k.h! - 1], F = view.owner;
        inputs = [`${k.h}`, ...levelInputs(ctx, cv, levels, k.flat)];
        if (k.op === 'rel') {
          const vs = k.inputs!.map(t => parse(ctx, F, t, k.flat));
          inputs.push(list(vs.map(v => flat(ctx, F, v))));
          const r = solveRecursiveLogarithmicRelationsWithin(ctx, view, vs, bounds);
          return [list(r.factors.map(f => flat(ctx, F, f.value))), list(r.basis.map(relation)), conditionsText(ctx, F, r.conditions)];
        }
        if (k.op === 'mem') {
          const v = parse(ctx, F, k.e!, k.flat); inputs.push(flat(ctx, F, v));
          const m = solveRecursiveLogarithmicMembershipWithin(ctx, view, v, bounds);
          return [m.radical ? '1' : '0', m.actual ? '1' : '0', m.witness ? relation(m.witness) : '-'];
        }
        const P = view.parent!.owner, alpha = parse(ctx, P, k.e!, k.flat); inputs.push(flat(ctx, P, alpha));
        const r = solveHyperexponentialResonance(ctx, view, alpha, bounds);
        return [r.relations === null ? 'ratio' : 'relations', r.exponent ? q(r.exponent) : '-', r.witness ? relation(r.witness) : '-', r.actual ? '1' : '0'];
      }
      const fields = chain(ctx, ruleLists(k.rules!), k.flat), F = fields[k.h!];
      inputs = [`${k.h}`, flatRules(ctx, fields)];
      if (k.op === 'pole') {
        const a = parse(ctx, F, k.a!, k.flat), ring = F.fractions!.ring;
        const prime = ring.make(ctx, coefficients(k.prime!).map(t => parse(ctx, fields[k.h! - 1], t, k.flat)));
        inputs.push(flat(ctx, F, a), flatPoly(ctx, fields[k.h! - 1], prime.coefficients));
        const r = normalPoleResonance(ctx, F, a, prime, bounds);
        return [`${r.valuation.order}`, flatPoly(ctx, fields[k.h! - 1], r.residue.remainder.coefficients),
          flatPoly(ctx, fields[k.h! - 1], r.derivativeRemainder.remainder.coefficients),
          r.roots.kind === 'all-integers' ? 'all' : r.roots.roots.join(',') || '-', r.positive === null ? '-' : `${r.positive}`];
      }
      if (k.op === 'const') {
        const e = parse(ctx, F, k.e!, k.flat); inputs.push(flat(ctx, F, e));
        return [q(extractRecursiveConstant(ctx, F, e).constant)];
      }
      const sources = k.sources!.map(s => ({ path: s.path, value: parse(ctx, fields[s.h], s.e, k.flat), nonzero: s.nonzero, h: s.h }));
      inputs.push(list(sources.map(s => `${s.path},${s.h},${s.nonzero ? 1 : 0},${flat(ctx, fields[s.h], s.value)}`)));
      const cs = recursiveConditions(ctx, F, sources.map(s => (s.nonzero ? { path: s.path, value: s.value, nonzero: true } : { path: s.path, value: s.value })));
      return [conditionsText(ctx, F, cs)];
    });
  } catch (e) { outputs = [code(e)]; }
  return [k.op, ...inputs, '=>', ...outputs].join('\t');
}

// Run as a script when vectors-g3b1.ts spawns it (vite-node does not pass the script's path in argv).
if (process.env.PORT3_G3B1_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as G3b1Case[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
}
