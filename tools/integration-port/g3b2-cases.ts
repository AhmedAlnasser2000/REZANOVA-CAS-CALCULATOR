// PORT3 G3b2: runs TypeScript's recursive RDE parts on a list of cases, one output line per case, in its own process,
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
import { flat } from './tower-cases';
import { certified, code, coefficients, flatPoly, levelInputs, limits, list, parse, q, type G3b1Level } from './g3b1-cases';

export interface G3b2Case {
  op: 'norm' | 'den' | 'eq'; flat?: boolean; h: number; levels: G3b1Level[];
  a: string; forcing: string[]; u?: string;
}
/** Polynomials `(…)` joined by `;`: split between `)` and `(`. */
export const polys = (text: string) => (text === '-' ? [] : text.split(');(').map(t => `(${t.replace(/^\(|\)$/g, '')})`));

/** One case's output line. */
export function runCase(k: G3b2Case): string {
  const ctx = new ExecutionContext(limits);
  let inputs: string[] = [], outputs: string[];
  try {
    outputs = ctx.operation(() => {
      const cv = certified(k.levels, k.flat), view = cv[k.h - 1], F = view.owner, below = view.parent!.owner, ring = F.fractions!.ring;
      const a = parse(ctx, F, k.a, k.flat), forcing = k.forcing.map(t => parse(ctx, F, t, k.flat));
      inputs = [`${k.h}`, ...levelInputs(ctx, cv, k.levels, k.flat), flat(ctx, F, a), list(forcing.map(f => flat(ctx, F, f)))];
      const fp = (p: P<E>) => flatPoly(ctx, below, p.coefficients);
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
