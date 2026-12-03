// Canonical text for PORT1's differential vectors, shared by the exporters and mirrored by the Rust tests:
// a rational is `n` or `n/d`; a polynomial is `[c0 c1 …]` (low to high, `[]` for zero), nested for coefficients
// that are themselves polynomials.
import type { Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import type { Polynomial } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import type { PolynomialDomain } from '../../src/lib/symbolic-engine/integration/core/polynomial-domain';

export const q = (v: Rational) => (v.denominator === 1n ? `${v.numerator}` : `${v.numerator}/${v.denominator}`);
export const px = (p: Polynomial<Rational>) => `[${p.coefficients.map(q).join(' ')}]`;
export const pxt = (p: Polynomial<Polynomial<Rational>, PolynomialDomain<Rational>>) => `[${p.coefficients.map(px).join(' ')}]`;
