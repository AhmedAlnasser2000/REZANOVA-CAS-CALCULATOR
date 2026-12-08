// W0C-1 PORT1: the univariate polynomials of the corpus, for the base layers' parity vectors
// (docs/architecture/equation/w0c1-port-spec.md §8). Two sources, for every corpus case over ℝ and over ℂ:
// - the rows: each relation's lhs − rhs read as a rational function of each target (decision/rational-form.ts),
//   its numerator and denominator when they have rational coefficients and positive degree;
// - the answers: the minimal polynomial of every real and complex algebraic root the solved document defines.
// Each is made primitive over ℤ with a positive leading coefficient; the key is its coefficients, ascending.
import type { Rational } from '../../src/lib/symbolic-engine/equation/core/algebra/rational';
import { rationalForm } from '../../src/lib/symbolic-engine/equation/core/decision/rational-form';
import type { ExpressionStore } from '../../src/lib/symbolic-engine/equation/core/representation/expression';
import { readExpression } from '../../src/lib/symbolic-engine/equation/core/representation/mathjson';
import type { RelationProblem } from '../../src/lib/symbolic-engine/equation/core/representation/relation';

function gcd(a: bigint, b: bigint): bigint { a = a < 0n ? -a : a; b = b < 0n ? -b : b; while (b) [a, b] = [b, a % b]; return a; }

/** Primitive integer coefficients with a positive leading coefficient, or undefined for a constant. */
export function primitiveKey(c: readonly Rational[]): string | undefined {
  if (c.length < 2) return undefined;
  let l = 1n;
  for (const v of c) l = (l / gcd(l, v.denominator)) * v.denominator;
  let ints = c.map(v => (v.numerator * l) / v.denominator), g = 0n;
  for (const v of ints) g = gcd(g, v);
  ints = ints.map(v => v / g);
  if (ints[ints.length - 1] < 0n) ints = ints.map(v => -v);
  return ints.join(',');
}

function collect(store: ExpressionStore, id: number, variable: string, into: Set<string>): void {
  const form = rationalForm(store, id, variable);
  if (!form.ok) return;
  for (const part of [form.form.num, form.form.den]) {
    if (part.kind !== 'q') continue;
    const key = primitiveKey(part.c);
    if (key) into.add(key);
  }
}

/** The rows' univariate polynomials, in each target. */
export function rowPolynomials(problem: RelationProblem, into: Set<string>): void {
  const store = problem.store;
  for (const r of problem.relations) for (const x of problem.targets) collect(store, store.sub(r.lhs, r.rhs), x, into);
}

/** The minimal polynomials of the document's real and complex algebraic roots. */
export function answerPolynomials(store: ExpressionStore, document: unknown, into: Set<string>): void {
  const roots = (document as { primary?: { roots?: { kind: string; symbol: string; polynomial?: { mathJson: unknown } }[] } }).primary?.roots ?? [];
  for (const b of roots) {
    if (b.kind !== 'real-algebraic' && b.kind !== 'complex-algebraic') continue;
    if (!b.polynomial) continue;
    const read = readExpression(store, b.polynomial.mathJson);
    if (read.kind === 'ok') collect(store, read.value, b.symbol, into);
  }
}
