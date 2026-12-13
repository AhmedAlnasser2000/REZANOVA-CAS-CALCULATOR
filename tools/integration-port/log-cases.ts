// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G2b: runs TypeScript's logarithmic admission and decision on a list of cases, one output line per case, in its
// own process, so that vectors-g2b.ts can stop a case at the owner's 3-minute wall-clock ceiling and resume after it.
//   PORT3_LOG_CASES=1 node_modules/.bin/vite-node tools/integration-port/log-cases.ts <cases.json> <first index>
// A case is {kind: 'logadmit', argument} or {kind: 'logdecide', argument, input}: an element of Q(x) as `[num]/[den]`
// and an element of Q(x)(t) as `{num}/{den}` (text.ts). The line formats are documented in vectors-g2b.ts.
import { readFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { DifferentialField, type DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { rational, type Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import type { Polynomial } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import { buildLogarithm, type LogarithmicAdmission } from '../../src/lib/symbolic-engine/integration/core/differential-admission';
import { integrateLogarithmicRational, logarithmicResidueTerms } from '../../src/lib/symbolic-engine/integration/core/logarithmic-rational-decision';
import type { LogarithmicLogTerm } from '../../src/lib/symbolic-engine/integration/core/logarithmic-rational-primitive';
import { INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { pfz, pqe, pqx, px, q, qe, qxe, qxte, sfq } from './text';

export interface LogCase { kind: 'logadmit' | 'logdecide'; argument: string; input?: string }

const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };
const c0 = new ExecutionContext(limits);
const base = DifferentialField.rationals(c0, INTEGRATION_BOUNDS);
export const K = DifferentialField.rationalFunctions(c0, base, 'x', INTEGRATION_BOUNDS);

function parseRational(text: string): Rational {
  const [n, d] = text.split('/');
  return rational(c0, BigInt(n), BigInt(d ?? '1'));
}
const scalars = (text: string) => {
  const inner = text.slice(1, -1).trim();
  return inner ? inner.split(/\s+/u).map(v => base.scalar(c0, parseRational(v))) : [];
};
/** An element of Q(x) from `[num]/[den]`. */
export function parseQx(text: string): E {
  const cut = text.indexOf(']/['), ring = K.fractions!.ring;
  return K.fraction(c0, K.fractions!.make(c0, ring.make(c0, scalars(text.slice(0, cut + 1))), ring.make(c0, scalars(text.slice(cut + 2)))));
}
/** An element of Q(x)(t) from `{num}/{den}`, made canonical by F. */
export function parseQxt(F: DifferentialField, text: string): E {
  const cut = text.indexOf('}/{'), ring = F.fractions!.ring;
  const side = (s: string) => { const inner = s.slice(1, -1); return ring.make(c0, inner ? inner.split('|').map(parseQx) : []); };
  return F.fraction(c0, F.fractions!.make(c0, side(text.slice(0, cut + 1)), side(text.slice(cut + 2))));
}

const sfe = (d: {scalar: E; factors: readonly {factor: Polynomial<E>; multiplicity: number}[]}) =>
  `${qe(d.scalar)}*${d.factors.map(f => `${pqe(f.factor)}^${f.multiplicity}`).join('*')}`;
const logs = (terms: readonly LogarithmicLogTerm[]) =>
  terms.map(t => [px(t.modulus), px(t.weight), pfz(t.argument), qxte(t.norm)].join('#')).join(';') || '-';
const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };

function admit(ctx: ExecutionContext, argument: E): { F: DifferentialField | null; fields: string[] } {
  const built = buildLogarithm(ctx, K, 't', argument, INTEGRATION_BOUNDS);
  if (built.status !== 'supported') return { F: null, fields: [`refused:${built.reason}`] };
  const F = built.field, a = F.admission as LogarithmicAdmission;
  return { F, fields: [`A:${a.residueSide}:${a.residue}`, `D:${qxe(a.derivative.derivative)}`, `U:${sfe(a.numerator)}`,
    `W:${sfe(a.denominator)}`, `C:${a.conditions.map(pqe).join(';')}`, `T:${qxe(F.rule!.coefficients[0])}`] };
}

function decide(ctx: ExecutionContext, F: DifferentialField, input: E): string[] {
  const d = integrateLogarithmicRational(ctx, F, input, INTEGRATION_BOUNDS), { hermite, residue } = d;
  const fields = [`G:${qxte(hermite.fieldPart)}`, `L:${qxte(hermite.laurent)}`, `R:${qxte(hermite.residual)}`];
  if (residue === null) fields.push('residue:none');
  else {
    fields.push(`M:${pqx(residue.monic)}`, `N:${residue.nonconstant ?? '-'}`, `Q:${residue.decomposition ? sfq(residue.decomposition) : '-'}`,
      `T:${logs(logarithmicResidueTerms(ctx, residue))}`);
  }
  fields.push(`K:${d.kind === 'elementary' ? 'elementary' : `non-elementary:${d.obstruction}`}`);
  const r = d.remainder;
  if (r === null) fields.push('remainder:none');
  else {
    const steps = r.reduction.steps.map(s => {
      const limited = s.limited.kind === 'solutions'
        ? `${q(s.limited.family.particular.coefficients[0])}|${qxe(s.limited.family.particular.primitive)}` : 'none';
      return [s.degree, qxe(s.leading), limited, s.correction ? qxte(s.correction) : '-'].join(':');
    });
    fields.push(`D:${qxte(r.derivative.derivative)}`, `V:${qxte(r.polynomial)}`, `S:${steps.join(';') || '-'}`,
      `B:${r.reduction.remainder ? qxe(r.reduction.remainder) : '-'}`);
  }
  if (d.primitive === null) fields.push('primitive:none');
  else fields.push(`F:${qxte(d.primitive.fieldPart)}`, `X:${logs(d.primitive.terms)}`);
  fields.push(`Z:${d.conditions.map(z => `${z.category}@${z.path}=${qxte(z.value)}`).join(';') || '-'}`);
  return fields;
}

/** One case's output line. */
export function runCase(c: LogCase): string {
  const ctx = new ExecutionContext(limits);
  const inputs = c.kind === 'logadmit' ? [c.argument] : [c.argument, c.input!];
  let outputs: string[];
  try {
    outputs = ctx.operation(() => {
      const { F, fields } = admit(ctx, parseQx(c.argument));
      if (c.kind === 'logadmit') return fields;
      if (F === null) throw new Error(`logdecide on a refused argument ${c.argument}`);
      return decide(ctx, F, parseQxt(F, c.input!));
    });
  } catch (e) { outputs = [code(e)]; }
  return [c.kind, ...inputs, '=>', ...outputs].join('\t');
}

// Run as a script when vectors-g2b.ts spawns it (vite-node does not pass the script's path in argv).
if (process.env.PORT3_LOG_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as LogCase[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
}
