// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The lowered integrand as a vector line's head, shared by PORT2's exporters: name; the integration variable; the
// nodes (`;`-separated, numbered in normalizationNodes' visiting order, children first and left before right); the
// root; the supplied restrictions (`root:provenance`, `;`-separated, or `-`); and `=>`. Also returns the exponential
// arguments in visiting order.
import type { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { ExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization-types';
import { toRationalPrimitiveInput } from '../../src/lib/symbolic-engine/integration/core/exponential-sum-bridge';
import type { lowerExponentialIntegral } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { px } from './text';

/** A field of a vector line: no separators inside. */
export const word = (s: string) => { if (/[\s,;=|]/u.test(s)) throw new Error(`unexpected separator in ${JSON.stringify(s)}`); return s; };

export function loweredHead(ctx: ExecutionContext, name: string, lowered: ReturnType<typeof lowerExponentialIntegral>) {
  const {variable, base, native, input} = lowered;
  const atom = (v: E) => { const f = toRationalPrimitiveInput(ctx, base, native, v); return `${px(f.numerator)}/${px(f.denominator)}`; };
  const nodes: string[] = [], args: E[] = [];
  const binary = {add: 'add', subtract: 'sub', multiply: 'mul', divide: 'div'} as const;
  const visit = (e: ExponentialExpression): number => {
    switch (e.kind) {
      case 'rational': nodes.push(`q:${atom(e.value)}`); break;
      case 'exponential': args.push(e.value); nodes.push(`exp:${atom(e.value)}`); break;
      case 'negate': { const v = visit(e.value); nodes.push(`neg:${v}`); break; }
      case 'power': { const v = visit(e.value); nodes.push(`pow:${v},${e.exponent}`); break; }
      default: { const l = visit(e.left), r = visit(e.right); nodes.push(`${binary[e.kind]}:${l},${r}`); }
    }
    return nodes.length - 1;
  };
  const root = visit(input.expression);
  const supplied = input.restrictions.map(r => `${visit(r.expression)}:${word(r.provenance)}`);
  return {head: [name.replace(/\t/gu, ' '), word(variable), nodes.join(';'), `${root}`, supplied.join(';') || '-', '=>'], args, root};
}
