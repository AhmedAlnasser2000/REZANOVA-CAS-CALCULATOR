// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G4: runs TypeScript's transcendental decision pieces on a list of cases, one output line per case, in its own
// process, so that vectors-g4.ts can stop a case at the owner's 3-minute wall-clock ceiling and resume after it.
//   PORT3_G4_CASES=1 node_modules/.bin/vite-node tools/integration-port/g4-cases.ts <cases.json> <first index>
// Certified towers are rebuilt level by level by the admission route each level was captured with: first-level
// (`flog`, `fexp` with its batch of arguments), structured (`slog`, `sexp`) or recursive (`rlog`, `rexp`, `prim`, `hyp`),
// because the decision's conditions read the route. Elements are nested text (as captured) or the flat form.
import { readFileSync } from 'node:fs';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { DifferentialField, type DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { CertifiedTowerView } from '../../src/lib/symbolic-engine/integration/core/recursive-certified-tower';
import { buildExponential, buildLogarithm } from '../../src/lib/symbolic-engine/integration/core/differential-admission';
import { certifyStructuredDifferentialExtensionWithin } from '../../src/lib/symbolic-engine/integration/core/structured-differential-admission';
import { certifyRecursiveDifferentialExtension } from '../../src/lib/symbolic-engine/integration/core/recursive-differential-admission';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { TranscendentalDomain } from '../../src/lib/symbolic-engine/integration/core/transcendental-domain';
import { transcendentalResiduesWithin } from '../../src/lib/symbolic-engine/integration/core/transcendental-residue';
import { reduceTranscendentalPolynomialWithin } from '../../src/lib/symbolic-engine/integration/core/transcendental-polynomial';
import { reduceTranscendentalLaurentWithin } from '../../src/lib/symbolic-engine/integration/core/transcendental-laurent';
import { transcendentalConditions } from '../../src/lib/symbolic-engine/integration/core/transcendental-conditions';
import { embedTranscendentalPrimitiveWithin } from '../../src/lib/symbolic-engine/integration/core/transcendental-bridge';
import { transcendentalLogTermWithin, transcendentalPrimitiveWithin, type TranscendentalLogTerm, type TranscendentalPrimitive } from '../../src/lib/symbolic-engine/integration/core/transcendental-primitive';
import { integrateHyperexponential } from '../../src/lib/symbolic-engine/integration/core/hyperexponential-decision';
import { restrictionEntries } from '../../src/lib/symbolic-engine/integration/core/ordered-restrictions';
import { integrateTranscendentalWithin, type TranscendentalDecision } from '../../src/lib/symbolic-engine/integration/core/transcendental-decision';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { chain, flat } from './tower-cases';
import { code, limits, list, parse, parseQ, q } from './g3b1-cases';

/** A level: its admission route and kind, its argument (or integrand), and a first-level exponential's batch. */
export interface G4Level { tag: 'flog' | 'fexp' | 'slog' | 'sexp' | 'rlog' | 'rexp' | 'prim' | 'hyp'; arg: string; args?: string[] }
export interface G4Primitive { field: string; terms: { modulus: string[]; weight: string[]; argument: string[] }[] }
export interface G4Case {
  op: 'tres' | 'tpoly' | 'tlaur' | 'tcond' | 'tembed' | 'hypd' | 'tdec'; flat?: boolean;
  h?: number; levels?: G4Level[]; e?: string; primitive?: G4Primitive; b?: string; r?: string;
}
const MANY = 5000;

const viewContext = new ExecutionContext(limits);
const views = new Map<string, CertifiedTowerView[]>();
/** The certified views of a tower, rebuilt by each level's own admission route. */
export function certifiedByRoute(levels: readonly G4Level[], isFlat?: boolean): CertifiedTowerView[] {
  const key = JSON.stringify([levels, !!isFlat]);
  const known = views.get(key);
  if (known) return known;
  const c = viewContext;
  const built = c.operation(() => {
    const Kx = chain(c, [])[1];
    const out = [CertifiedTowerView.rationalFunctions(c, Kx, bounds)];
    levels.forEach((level, i) => {
      const parent = out[out.length - 1], P = parent.owner;
      if (level.tag === 'flog' || level.tag === 'fexp') {
        const admitted = level.tag === 'flog' ? buildLogarithm(c, P, `t${i + 1}`, parse(c, P, level.arg, isFlat), bounds)
          : buildExponential(c, P, `t${i + 1}`, level.args!.map(t => parse(c, P, t, isFlat)), bounds);
        if (admitted.status !== 'supported') throw new Error(`level ${i + 2} not admitted`);
        out.push(CertifiedTowerView.firstLevel(c, parent, admitted.field, admitted.field.admission!, bounds));
        return;
      }
      const argument = parse(c, P, level.arg, isFlat), kind = level.tag;
      const log = kind === 'slog' || kind === 'rlog', exp = kind === 'sexp' || kind === 'rexp';
      const derivative = log || exp ? composeDifferentialDerivative(c, P, argument).derivative : null;
      const rate = log ? P.exactDivide(c, derivative!, argument) : derivative ?? argument;
      const hyper = exp || kind === 'hyp';
      const owner = DifferentialField.formal(c, P, `t${i + 1}`, hyper ? [P.fromInteger(c, 0n), rate] : [rate], bounds);
      const decision = kind === 'slog' || kind === 'sexp'
        ? certifyStructuredDifferentialExtensionWithin(c, parent, owner, { kind: log ? 'logarithm' : 'exponential', argument }, bounds)
        : certifyRecursiveDifferentialExtension(c, parent, owner, kind === 'prim' || kind === 'hyp'
          ? { kind: kind === 'prim' ? 'primitive' : 'hyperexponential', integrand: argument }
          : { kind: log ? 'logarithm' : 'exponential', argument }, bounds);
      if (decision.kind !== 'admitted' || !decision.view) throw new Error(`level ${i + 2} not admitted`);
      out.push(decision.view);
    });
    return out;
  });
  views.set(key, built);
  return built;
}
/** The levels as input fields: tags, and each argument (a first-level exponential's batch joined by `&`). */
export function routeInputs(ctx: ExecutionContext, cv: readonly CertifiedTowerView[], levels: readonly G4Level[], isFlat?: boolean): string[] {
  const tags = levels.map(l => l.tag).join(',') || '-';
  const args = levels.map((l, i) => {
    const F = cv[i].owner;
    return l.tag === 'fexp' ? l.args!.map(t => flat(ctx, F, parse(ctx, F, t, isFlat))).join('&') : flat(ctx, F, parse(ctx, F, l.arg, isFlat));
  }).join(';') || '-';
  return [tags, args];
}
const qpoly = (p: readonly Rational[]) => p.map(q).join(',');
/** A log term: modulus, weight, argument coefficients, norm, `~`-separated. */
export function termText(ctx: ExecutionContext, F: DifferentialField, t: TranscendentalLogTerm): string {
  return `${qpoly(t.modulus.coefficients)}~${qpoly(t.weight.coefficients)}~${t.argument.coefficients.map(c => flat(ctx, F, c)).join(';')}~${flat(ctx, F, t.norm)}`;
}
/** A primitive rebuilt over a domain from its captured parts. */
export function primitiveIn(ctx: ExecutionContext, d: TranscendentalDomain, p: G4Primitive, isFlat?: boolean): TranscendentalPrimitive {
  const F = d.field, terms = p.terms.map(t => transcendentalLogTermWithin(ctx, d, d.z.make(ctx, t.modulus.map(x => parseQ(ctx, x))),
    d.z.make(ctx, t.weight.map(x => parseQ(ctx, x))), d.fz.make(ctx, t.argument.map(x => parse(ctx, F, x, isFlat)))));
  return transcendentalPrimitiveWithin(ctx, d, parse(ctx, F, p.field, isFlat), terms);
}
/** A primitive as input text: the field part, then its terms (`&`-separated, each `modulus~weight~arguments`). */
export function primitiveText(ctx: ExecutionContext, F: DifferentialField, p: TranscendentalPrimitive): string[] {
  return [flat(ctx, F, p.fieldPart), p.terms.map(t => `${qpoly(t.modulus.coefficients)}~${qpoly(t.weight.coefficients)}~${t.argument.coefficients.map(c => flat(ctx, F, c)).join(';')}`).join('&') || '-'];
}

/** One case's output line. */
export function runCase(k: G4Case): string {
  const ctx = new ExecutionContext(limits);
  let inputs: string[] = [], outputs: string[];
  try {
    outputs = ctx.operation(() => {
      if (k.op === 'hypd') {
        const Kx = chain(ctx, [])[1];
        let b: E, r: E;
        // A captured call over another owner (a test of a mismatched field) is not an element of Q(x): no inputs.
        try { b = parse(ctx, Kx, k.b!, k.flat); r = parse(ctx, Kx, k.r!, k.flat); } catch (err) {
          if (err instanceof SyntaxError) return ['error:not-in-q(x)'];
          throw err;
        }
        inputs = [flat(ctx, Kx, b), flat(ctx, Kx, r)];
        const d = integrateHyperexponential(ctx, Kx, b, r, bounds);
        if (d.kind === 'unsupported') return ['unsupported', '-', '-'];
        return [d.kind, d.primitive ? flat(ctx, Kx, d.primitive.coefficient) : '-', `${d.field.admission!.kind === 'exponential' ? d.field.admission!.exponents[0] : '-'}`];
      }
      const cv = certifiedByRoute(k.levels!, k.flat), view = cv[k.h! - 1], d = new TranscendentalDomain(ctx, view, bounds), F = d.field;
      inputs = [`${k.h}`, ...routeInputs(ctx, cv, k.levels!, k.flat)];
      if (k.op === 'tembed') {
        const parent = new TranscendentalDomain(ctx, cv[k.h! - 2], bounds), source = primitiveIn(ctx, parent, k.primitive!, k.flat);
        inputs.push(...primitiveText(ctx, parent.field, source));
        const p = embedTranscendentalPrimitiveWithin(ctx, d, source, bounds);
        return [flat(ctx, F, p.fieldPart), p.terms.map(t => termText(ctx, F, t)).join('&') || '-'];
      }
      const e = parse(ctx, F, k.e!, k.flat);
      inputs.push(flat(ctx, F, e));
      if (k.op === 'tdec') {
        // The decision (G4b): kind, stage, obstruction, the parent chain, the antiderivative and the conditions.
        const r = integrateTranscendentalWithin(ctx, view, e, bounds), chainText: string[] = [];
        for (let x: TranscendentalDecision | null = r; x; x = x.parent) chainText.push(`${x.kind}:${x.obstruction?.kind ?? '-'}`);
        const o = r.obstruction, out: string[] = [];
        for (const c of restrictionEntries(ctx, r.conditions)) {
          if (out.length >= MANY) { out.length = 0; out.push('many'); break; }
          out.push(`${c.category},${c.path},${flat(ctx, F, c.value)}`);
        }
        return [r.kind, r.stage, o ? `${o.kind}@${o.index ?? '-'}@${o.level}` : '-', chainText.join(','),
          r.primitive ? flat(ctx, F, r.primitive.fieldPart) : '-', r.primitive ? r.primitive.terms.map(t => termText(ctx, F, t)).join('&') || '-' : '-',
          out[0] === 'many' ? 'many' : list(out)];
      }
      if (k.op === 'tres') {
        const r = transcendentalResiduesWithin(ctx, d, e), terms: string[] = [];
        for (const g of r.evidence.groups) for (const c of g.components) terms.push(termText(ctx, F, c.term));
        return [r.evidence.nonconstant === null ? '-' : `${r.evidence.nonconstant}`, r.descent.map(p => q(p.constant)).join(',') || '-', terms.join('&') || '-'];
      }
      if (k.op === 'tpoly') {
        const r = reduceTranscendentalPolynomialWithin(ctx, d, e, bounds);
        return [r.failure === null ? '-' : `${r.failure}`, r.steps.map(s => `${s.degree}`).join(',') || '-', flat(ctx, F, r.fieldPart),
          r.remainder === null ? '-' : flat(ctx, d.base, r.remainder)];
      }
      if (k.op === 'tlaur') {
        const r = reduceTranscendentalLaurentWithin(ctx, d, e, bounds);
        return [r.powers.join(',') || '-', r.failure === null ? '-' : `${r.failure}`, flat(ctx, F, r.fieldPart), flat(ctx, d.base, r.remainder)];
      }
      const primitive = k.primitive ? primitiveIn(ctx, d, k.primitive, k.flat) : undefined;
      inputs.push(...(primitive ? primitiveText(ctx, F, primitive) : ['-', '-']));
      const cs = transcendentalConditions(ctx, d, e, primitive), out: string[] = [];
      for (const c of restrictionEntries(ctx, cs)) {
        if (out.length >= MANY) return ['many'];
        out.push(`${c.category},${c.path},${flat(ctx, F, c.value)}`);
      }
      return [list(out)];
    });
  } catch (err) { outputs = [code(err)]; }
  return [k.op, ...inputs, '=>', ...outputs].join('\t');
}

// Run as a script when vectors-g4.ts spawns it (vite-node does not pass the script's path in argv).
if (process.env.PORT3_G4_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as G4Case[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
}
