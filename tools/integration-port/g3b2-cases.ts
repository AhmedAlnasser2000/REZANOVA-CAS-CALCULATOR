// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G3b2 and G3c: runs TypeScript's recursive RDE, its parts, limited integration and tower admission on a list of cases, one output line per case, in its own process,
// so that vectors-g3b2.ts can stop a case at the owner's 3-minute wall-clock ceiling and resume after it.
//   PORT3_G3B2_CASES=1 node_modules/.bin/vite-node tools/integration-port/g3b2-cases.ts <cases.json> <first index>
// Certified towers are rebuilt as g3b1-cases.ts does; elements are nested text (as captured) or the flat form.
import { readFileSync } from 'node:fs';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { Polynomial as P } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import { normalizeRecursiveRde } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-normalization';
import { boundRecursiveDenominator } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-denominator';
import { recursivePolynomialEquation } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-equation';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { boundRecursiveDegree } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-degree';
import { solveRecursivePolynomial } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-polynomial';
import { solveRecursiveHomogeneousRdeWithin, solveRecursiveParametricRdeWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-rde';
import { solveRecursiveLimitedIntegrationWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-limited-integration';
import { solveCompactRecursiveParametricRdeWithin } from '../../src/lib/symbolic-engine/integration/core/compact-recursive-rde';
import { solveCompactRecursiveLimitedIntegrationWithin } from '../../src/lib/symbolic-engine/integration/core/compact-recursive-limited';
import type { Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { certifyRecursiveDifferentialExtension } from '../../src/lib/symbolic-engine/integration/core/recursive-differential-admission';
import { certifyStructuredDifferentialExtensionWithin } from '../../src/lib/symbolic-engine/integration/core/structured-differential-admission';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { DifferentialField } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { flat } from './tower-cases';
import { certified, code, coefficients, conditionsText, flatPoly, levelInputs, limits, list, parse, q, type G3b1Level } from './g3b1-cases';

export interface G3b2Case {
  op: 'norm' | 'den' | 'eq' | 'deg' | 'spde' | 'hom' | 'rde' | 'lim' | 'crde' | 'clim' | 'radm' | 'sadm'; flat?: boolean; h: number; levels: G3b1Level[];
  kind?: 'logarithm' | 'exponential' | 'primitive' | 'hyperexponential'; arg?: string;
  a?: string; b?: string; forcing?: string[]; u?: string;
  A?: string; B?: string; C?: string[]; n?: string; f?: string; generators?: string[];
}
/** Polynomials `(…)` joined by `;`: split between `)` and `(`. */
export const polys = (text: string) => (text === '-' ? [] : text.split(');(').map(t => `(${t.replace(/^\(|\)$/g, '')})`));

/** One case's output line. */
export function runCase(k: G3b2Case): string {
  const ctx = new ExecutionContext(limits);
  let inputs: string[] = [], outputs: string[];
  try {
    outputs = ctx.operation(() => {
      const cv = certified(k.levels, k.flat), view = cv[k.h - 1], F = view.owner;
      const el = (t: string) => parse(ctx, F, t, k.flat), fl = (e: E) => flat(ctx, F, e);
      inputs = [`${k.h}`, ...levelInputs(ctx, cv, k.levels, k.flat)];
      const member = (p: {coefficients: readonly Rational[]; value: E}) => `${p.coefficients.map(q).join(',')}|${fl(p.value)}`;
      type Fam = {particular: {coefficients: readonly Rational[]; value: E}; directions: readonly {coefficients: readonly Rational[]; value: E}[]} | null;
      const family = (kind: string, fam: Fam, cs: Parameters<typeof conditionsText>[2]) =>
        [kind, fam ? member(fam.particular) : '-', list((fam?.directions ?? []).map(member)), conditionsText(ctx, F, cs)];
      if (k.op === 'radm' || k.op === 'sadm') {
        // Admission of a new level over the tower of height h (G3c).
        const arg = el(k.arg!), log = k.kind === 'logarithm', hyper = k.kind === 'exponential' || k.kind === 'hyperexponential';
        inputs.push(k.kind!, fl(arg));
        const derivative = k.kind === 'logarithm' || k.kind === 'exponential' ? composeDifferentialDerivative(ctx, F, arg).derivative : null;
        const rate = log ? F.exactDivide(ctx, derivative!, arg) : derivative ?? arg;
        const owner = DifferentialField.formal(ctx, F, `t${k.h}`, hyper ? [F.fromInteger(ctx, 0n), rate] : [rate], bounds);
        const d = k.op === 'radm'
          ? certifyRecursiveDifferentialExtension(ctx, view, owner, k.kind === 'primitive' || k.kind === 'hyperexponential' ? { kind: k.kind, integrand: arg } : { kind: k.kind!, argument: arg }, bounds)
          : certifyStructuredDifferentialExtensionWithin(ctx, view, owner, { kind: k.kind as 'logarithm' | 'exponential', argument: arg }, bounds);
        const inv = d.invariant === null ? '-' : d.invariant.kind === 'additive' ? `a|${fl(d.invariant.representative)}`
          : `m|${d.invariant.index}|${d.invariant.factors.map(fl).join(';')}|${d.invariant.powers.join(',')}`;
        const particular = 'linear' in d.evidence ? (d.evidence.linear.kind === 'consistent' ? d.evidence.linear.particular.map(q).join(',') || '-' : '-') : '-';
        return [d.kind, fl(d.evidence.rate), inv, particular, conditionsText(ctx, owner, d.evidence.conditions)];
      }
      if (k.op === 'deg' || k.op === 'spde') {
        const below = view.parent!.owner, ring = F.fractions!.ring, fp = (p: P<E>) => flatPoly(ctx, below, p.coefficients);
        const poly = (t: string) => ring.make(ctx, coefficients(t).map(x => parse(ctx, below, x, k.flat)));
        const A = poly(k.A!), B = poly(k.B!), C = k.C!.map(poly);
        inputs.push(fp(A), fp(B), list(C.map(fp)));
        if (k.op === 'deg') {
          const d = boundRecursiveDegree(ctx, view, A, B, C, bounds);
          return [`${d.baseline}`, `${d.bound}`, d.membership ? (d.membership.actual ? '1' : '0') : '-',
            d.limited ? (d.limited.family ? q(d.limited.family.particular.coefficients[0]) : 'none') : '-',
            d.hyper ? `${d.hyper.exponent ? q(d.hyper.exponent) : '-'}@${d.hyper.actual ? 1 : 0}` : '-'];
        }
        inputs.push(k.n!);
        return [list(solveRecursivePolynomial(ctx, view, A, B, C, BigInt(k.n!), bounds).basis.map(member))];
      }
      if (k.op === 'lim' || k.op === 'clim') {
        const f = el(k.f!), gens = k.generators!.map(el);
        inputs.push(fl(f), list(gens.map(fl)));
        const l = k.op === 'lim' ? solveRecursiveLimitedIntegrationWithin(ctx, view, f, gens, bounds) : solveCompactRecursiveLimitedIntegrationWithin(ctx, view, f, gens, bounds);
        return family(l.kind, l.family, l.conditions);
      }
      const a = el(k.a!), forcing = k.forcing!.map(el);
      inputs.push(fl(a));
      if (k.op === 'rde' || k.op === 'crde') {
        const b = el(k.b!); inputs.push(fl(b), list(forcing.map(fl)));
        const r = k.op === 'rde' ? solveRecursiveParametricRdeWithin(ctx, view, a, b, forcing, bounds) : solveCompactRecursiveParametricRdeWithin(ctx, view, a, b, forcing, bounds);
        return family(r.kind, r.family, r.conditions);
      }
      inputs.push(list(forcing.map(fl)));
      if (k.op === 'hom') return [list(solveRecursiveHomogeneousRdeWithin(ctx, view, a, forcing, bounds).basis.map(member))];
      const below = view.parent!.owner, ring = F.fractions!.ring, fp = (p: P<E>) => flatPoly(ctx, below, p.coefficients);
      if (k.op === 'norm') {
        const n = normalizeRecursiveRde(ctx, view, a, forcing, bounds);
        return [list(n.poles.map(p => `${fp(p.factor)}|${p.valuation.order ?? '-'}|${p.resonance?.positive ?? '-'}`)),
          flat(ctx, F, n.gauge), flat(ctx, F, n.coefficient), list(n.forcing.map(f => flat(ctx, F, f)))];
      }
      if (k.op === 'den') {
        const d = boundRecursiveDenominator(ctx, view, a, forcing, bounds);
        return [list(d.poles.map(p => [fp(p.factor), p.kind === 'normal' ? 'n' : 's', `${p.coefficient.order ?? '-'}`,
          p.forcing.map(f => `${f.order ?? '-'}`).join(','), `${p.bound}`, `${p.residue?.positive ?? '-'}`,
          p.special ? `${p.special.exponent ? q(p.special.exponent) : '-'}@${p.special.actual ? 1 : 0}` : '-'].join('|'))), fp(d.denominator)];
      }
      const u = ring.make(ctx, coefficients(k.u!).map(t => parse(ctx, below, t, k.flat)));
      inputs.push(fp(u));
      const e = recursivePolynomialEquation(ctx, view, a, forcing, u);
      return [fp(e.common), fp(e.A), fp(e.B), list(e.C.map(fp))];
    });
  } catch (e) { outputs = [code(e)]; }
  return [k.op, ...inputs, '=>', ...outputs].join('\t');
}

// Run as a script when vectors-g3b2.ts spawns it (vite-node does not pass the script's path in argv).
if (process.env.PORT3_G3B2_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as G3b2Case[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
}
