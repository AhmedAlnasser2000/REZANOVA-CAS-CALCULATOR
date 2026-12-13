// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G1b: one TypeScript factorization, in its own process so that vectors-factor-g1.ts can stop it at a wall-clock
// ceiling (the referee's subset search can run for a very long time on some products). Prints one JSON line:
// {"leaves": [...]} for a square-free input, {"skip": true} otherwise, or {"error": "<code>"} when the kernel stops.
//   node_modules/.bin/vite-node tools/integration-port/factor-one.ts '<arity>' '<p.q:c|…>'
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { rationalField as Q } from '../../src/lib/symbolic-engine/integration/core/field';
import { rational, type Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { MultivariateRing, type MultivariatePolynomial as P } from '../../src/lib/symbolic-engine/integration/core/multivariate-polynomial';
import { sparseFactorSquareFree } from '../../src/lib/symbolic-engine/integration/core/factorization-sparse-square-free';
import { factorMultivariatePolynomial, multivariateFactorLeaves } from '../../src/lib/symbolic-engine/integration/core/factorization-multivariate';
import { q } from './text';

const [arityText, text] = process.argv.slice(2);
const arity = Number(arityText), c = new ExecutionContext({ work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 });
const ring = MultivariateRing.create(c, Q, arity), inner = text.slice(1, -1);
const p = ring.make(c, inner ? inner.split('|').map(term => {
  const [powers, coefficient] = term.split(':'), [n, d] = coefficient.split('/');
  return { powers: powers ? powers.split('.').map(Number) : [], coefficient: rational(c, BigInt(n), BigInt(d ?? '1')) as Rational };
}) : []);
const mq = (v: P<Rational>) => `<${v.terms.map(t => `${t.powers.join('.')}:${q(t.coefficient)}`).join('|')}>`;
try {
  const sf = sparseFactorSquareFree(c, ring, p);
  if (sf.components.length !== 1 || sf.components[0].multiplicity !== 1n) console.log(JSON.stringify({ skip: true }));
  else console.log(JSON.stringify({ leaves: multivariateFactorLeaves(c, factorMultivariatePolynomial(c, ring, p)).map(mq) }));
} catch (e) {
  if (!(e instanceof AlgebraError)) throw e;
  console.log(JSON.stringify({ error: e.code }));
}
