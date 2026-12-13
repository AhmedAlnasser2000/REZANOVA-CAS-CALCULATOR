// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Canonical text for PORT1's and PORT2's differential vectors, shared by the exporters and mirrored by the Rust
// harness (crates/rezanova-integration/src/harness.rs):
// - a rational is `n` or `n/d`; a polynomial is `[c0 c1 …]` (low to high, `[]` for zero), nested for coefficients
//   that are themselves polynomials;
// - an element of Q(x) is `[num]/[den]`;
// - a polynomial over Q(x) is `{c0|c1|…}` (`{}` for zero), and an element of Q(x)(t) is `{num}/{den}`;
// - a multivariate polynomial over Q(x) is `<p.q:c|…>` in the ring's term order (`<>` for zero), and a fraction of two
//   is `<num>//<den>`;
// - a polynomial in z over Q(x)(t) is `(e0,e1,…)`, and a square-free decomposition over Q is `s*[f]^m*…`.
import type { Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import type { Polynomial } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import type { PolynomialDomain } from '../../src/lib/symbolic-engine/integration/core/polynomial-domain';
import type { DifferentialElement } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { MultivariatePolynomial } from '../../src/lib/symbolic-engine/integration/core/multivariate-polynomial';

export const q = (v: Rational) => (v.denominator === 1n ? `${v.numerator}` : `${v.numerator}/${v.denominator}`);
export const px = (p: Polynomial<Rational>) => `[${p.coefficients.map(q).join(' ')}]`;
export const pxt = (p: Polynomial<Polynomial<Rational>, PolynomialDomain<Rational>>) => `[${p.coefficients.map(px).join(' ')}]`;

/** An element of Q (a differential scalar). */
export function qe(e: DifferentialElement): string {
  if (e.kind !== 'scalar') throw new Error('expected an element of Q');
  return q(e.value);
}
/** A polynomial over Q, with differential scalars as coefficients. */
export const pqe = (p: Polynomial<DifferentialElement>) => `[${p.coefficients.map(qe).join(' ')}]`;
/** An element of Q(x). */
export function qxe(e: DifferentialElement): string {
  if (e.kind !== 'fraction') throw new Error('expected an element of Q(x)');
  return `${pqe(e.value.numerator)}/${pqe(e.value.denominator)}`;
}
/** A polynomial over Q(x). */
export const pqx = (p: Polynomial<DifferentialElement>) => `{${p.coefficients.map(qxe).join('|')}}`;
/** An element of Q(x)(t). */
export function qxte(e: DifferentialElement): string {
  if (e.kind !== 'fraction') throw new Error('expected an element of Q(x)(t)');
  return `${pqx(e.value.numerator)}/${pqx(e.value.denominator)}`;
}
/** A multivariate polynomial over Q(x), in the ring's term order. */
export const mv = (p: MultivariatePolynomial<DifferentialElement>) =>
  `<${p.terms.map(t => `${t.powers.join('.')}:${qxe(t.coefficient)}`).join('|')}>`;
/** A fraction of multivariate polynomials over Q(x). */
export const mvf = (f: {numerator: MultivariatePolynomial<DifferentialElement>; denominator: MultivariatePolynomial<DifferentialElement>}) =>
  `${mv(f.numerator)}//${mv(f.denominator)}`;
/** A polynomial in z over Q(x)(t). */
export const pfz = (p: Polynomial<DifferentialElement>) => `(${p.coefficients.map(qxte).join(',')})`;
/** A square-free decomposition over Q: the scalar, then each factor with its multiplicity. */
export const sfq = (d: {scalar: Rational; factors: readonly {factor: Polynomial<Rational>; multiplicity: number}[]}) =>
  `${q(d.scalar)}*${d.factors.map(f => `${px(f.factor)}^${f.multiplicity}`).join('*')}`;
