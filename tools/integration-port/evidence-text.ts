// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G5a: TypeScript's evidence in the canonical text the Rust harness prints (`harness/g5a.rs`): positional
// `[…]` lists of atoms, elements in the flat canonical form (each through its own field), `-` for null. Only evidence in
// the tower's own terms is printed; Rust's own certificates (factorizations, systems over Q and their eliminations or
// rank blocks, the Q(x) RDE's, integer roots') differ by owner decisions. Since G5c Rust prints its proof trees, whose
// own certificates sit in one trailing node per evidence type: TypeScript prints `*` there (`OWN`).
import type { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { Polynomial as P } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import type { Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { flat } from './tower-cases';
import { q, relation } from './g3b1-cases';
import { restrictionRoot } from '../../src/lib/symbolic-engine/integration/core/ordered-restrictions';

/* eslint-disable @typescript-eslint/no-explicit-any -- evidence objects are read structurally, field by field */
type X = any;
const L = (xs: readonly string[]) => `[${xs.join(' ')}]`;
const opt = <T>(x: T | null | undefined, f: (y: T) => string) => (x === null || x === undefined ? '-' : f(x));
const int = (n: bigint | number) => `${n}`;
const qs = (vs: readonly Rational[]) => vs.map(q).join(',') || '-';
/** Where Rust's proof tree holds its own certificates (G5c). */
const OWN = '*';

/** The canonical text of one evidence object. */
export function evidence(ctx: ExecutionContext) {
  const el = (e: E) => flat(ctx, e.owner, e);
  const poly = (p: P<E>) => L(p.coefficients.map(el));
  const div = (d: X) => L([poly(d.quotient), poly(d.remainder)]);
  const bez = (b: X) => L([poly(b.gcd), poly(b.s), poly(b.t)]);
  const der = (d: X) => L([el(d.input), el(d.derivative)]);
  const val = (v: X) => L([opt(v.order, int), poly(v.unit), L(v.divisions.map(div))]);
  const fval = (f: X) => L([opt(f.order, int), val(f.numerator), val(f.denominator)]);
  const roots = (r: X) => (r.kind === 'all-integers' ? 'all' : L(r.roots.map(int)));
  const pole = (r: X) => L([fval(r.valuation), der(r.derivative), bez(r.normal), bez(r.inverse), div(r.residue),
    div(r.derivativeRemainder), L(r.indicial.coefficients.map(el)), roots(r.roots), opt(r.positive, int), OWN]);
  const constant = (c: X) => {
    const divs: string[] = [];
    for (let e = c; e.division !== null; e = e.parent) divs.push(div(e.division));
    return L([L(divs), q(c.constant)]);
  };
  // Conditions as their ordered restriction structure, shared nodes repeated: `-` for none, `[cat parts…]`, `[pre prefix
  // child]`, an entry `[d|l path value]` (G5c: Rust's verifier compares the structure, so the proof keeps it).
  const restriction = (owner: X, n: X): string => n.kind === 'empty' ? '-'
    : n.kind === 'entry' ? L([n.entry.kind === 'denominator' ? 'd' : 'l', n.entry.path, flat(ctx, owner, n.entry.value)])
      : n.kind === 'concat' ? L(['cat', ...n.parts.map((p: X) => restriction(owner, p))])
        : L(['pre', n.prefix, restriction(owner, n.child)]);
  const conditions = (owner: X, cs: X) => restriction(owner, restrictionRoot(ctx, cs));
  const descent = (d: X) => L([L(d.factors.map((f: X) => L([poly(f.polynomial), der(f.derivative), bez(f.normal), el(f.logarithmicDerivative)]))),
    poly(d.denominator), L(d.quotients.map(poly)), L(d.divisions.map(div)), L(d.lower.map(el)), OWN]);
  const relations = (r: X) => {
    const levels: string[] = [];
    for (let e = r; e; e = e.route === 'recursive' ? e.parent : null)
      levels.push(L([L(e.inputs.map(el)), L(e.factors.map((f: X) => der(f.derivative))), L(e.basis.map(relation)),
        conditions(e.view.owner, e.conditions), e.route === 'rational' ? L(['rational', OWN]) : descent(e.descent), OWN]));
    return L(levels);
  };
  const membership = (m: X) => L([relations(m.relations), opt(m.witness, relation), m.radical ? '1' : '0', m.actual ? '1' : '0']);
  const resonance = (r: X) => L([r.relations ? relations(r.relations) : 'ratio', opt(r.exponent, q), opt(r.witness, relation), r.actual ? '1' : '0']);
  const normalization = (n: X) => L([L(n.poles.map((p: X) => L([poly(p.factor), fval(p.valuation), opt(p.resonance, pole)]))),
    el(n.gauge), der(n.derivative), el(n.coefficient), L(n.forcing.map(el)), OWN]);
  const denominator = (d: X) => L([L(d.poles.map((p: X) => L([poly(p.factor), p.kind === 'normal' ? 'n' : 's', fval(p.coefficient),
    L(p.forcing.map(fval)), p.derivative ? L([der(p.derivative), bez(p.normal)]) : '-', opt(p.residue, pole), opt(p.special, resonance),
    int(p.bound)]))), poly(d.denominator), OWN]);
  const equation = (e: X) => L([poly(e.common), L(e.quotients.map(div)), der(e.derivative), poly(e.A), poly(e.B), L(e.C.map(poly))]);
  const pair = (p: X) => L([qs(p.coefficients), el(p.value), el(p.derivative.derivative)]);
  const family = (f: X) => opt(f, (g: X) => L([pair(g.particular), L(g.directions.map(pair))]));
  const spde = (s: X) => L([bez(s.gcd), div(s.A), div(s.B), L(s.forcing.map(div)), opt(s.inverse, bez), L(s.residues.map(div)),
    L(s.quotients.map(div)), L(s.derivatives.map(der)), opt(s.derivativeA, der), OWN]);
  const memo = new Map<object, string>();
  const once = (o: object, f: () => string) => { const known = memo.get(o); if (known) return known; const t = f(); memo.set(o, t); return t; };
  const step = (s: X): string => s.kind === 'truncate' ? L(['truncate', int(s.degree), OWN])
    : s.kind === 'dominant' ? L(['dominant', int(s.degree), L(s.corrections.map(el)), L(s.derivatives.map(der))])
      : L(['parent', int(s.degree), homogeneous(s.parent), L(s.derivatives.map(der))]);
  const solution = (p: X) => L([L(p.spde.map(spde)), L(p.coefficients.map(step)), L(p.basis.map((m: X) => L([qs(m.coefficients), el(m.value)]))), OWN]);
  const degree = (d: X): string => L([int(d.baseline), int(d.bound), opt(d.membership, membership), opt(d.limited, limited), opt(d.hyper, resonance)]);
  const homogeneous = (h: X): string => once(h, () => L([
    h.route === 'rational' ? L(['rational', OWN]) : L([normalization(h.normalization), denominator(h.denominator), equation(h.equation), solution(h.polynomial)]),
    h.route === 'rational' ? '-' : degree(h.degree), L(h.basis.map(pair)), OWN]));
  const parametric = (p: X): string => once(p, () => L([homogeneous(p.homogeneous), family(p.family), conditions(p.view.owner, p.conditions), OWN]));
  const limited = (l: X): string => once(l, () => L([parametric(l.rde), L(l.normalized.map((n: X) => L([constant(n.extraction), pair(n.pair)]))),
    family(l.family), conditions(l.view.owner, l.conditions), OWN]));
  const recursiveAdmission = (e: X) => L([opt(e.derivative, der), el(e.rate), opt(e.primitive, limited), opt(e.hyperexponential, membership),
    e.outcome === 'admitted' ? '1' : '0', conditions(e.owner, e.conditions)]);
  const structuredAdmission = (e: X) => L([der(e.derivative), el(e.rate), e.linear.kind === 'consistent' ? qs(e.linear.particular) : '-',
    opt(e.additive, der), opt(e.membership, membership), e.outcome === 'admitted' ? '1' : '0', conditions(e.owner, e.conditions), OWN]);
  // PORT3 G5b: the transcendental decision, level by level from the top (TypeScript's parent chain). Hermite's internal
  // steps and the residues' selection record are how they were computed, which the checks do not need (owner, as
  // PORT2): Hermite prints its parts and the field part's derivative, a residue its coefficients, descent and terms,
  // and a nonconstant one its chain up to the witness.
  const term = (t: X) => L([qs(t.modulus.coefficients), qs(t.weight.coefficients), L(t.argument.coefficients.map(el)), el(t.norm)]);
  const primitive = (p: X) => L([el(p.fieldPart), L(p.terms.map(term))]);
  const primitiveDerivative = (d: X) => L([der(d.field), L(d.terms.map((t: X) => L([L(t.coefficients.map(der)),
    L(t.logarithmicDerivative.coefficients.map(el)), el(t.trace.trace), OWN]))), el(d.derivative)]);
  const nested = (p: X) => L(p.coefficients.map(poly));
  const residue = (r: X) => {
    const e = r.evidence, logs: X[] = [];
    for (const group of e.groups) for (const c of group.components) logs.push(c.term);
    const chain = e.nonconstant === null ? '-' : L([L(e.coefficients.slice(0, e.nonconstant + 1).map(der)), el(e.scalar),
      L(e.prs.steps.map((s: X) => L([nested(s.pseudo.quotient), nested(s.next), opt(s.negativePrincipal, poly)]))), OWN]);
    return L([L(e.monic.coefficients.map(el)), opt(e.nonconstant, int), L(r.descent.map(constant)), L(logs.map(term)), chain]);
  };
  const reduction = (r: X, laurent: boolean) => laurent
    ? L([L(r.powers.map(int)), L(r.steps.map((s: X) => L([int(s.power), el(s.coefficient), parametric(s.rde), opt(s.correction, el), opt(s.derivative, der)]))),
      el(r.fieldPart), el(r.remainder), opt(r.failure, int)])
    : L([L(r.steps.map((s: X) => L([int(s.degree), el(s.leading), limited(s.limited), opt(s.correction, el), opt(s.derivative, der)]))),
      el(r.fieldPart), opt(r.remainder, el), opt(r.failure, int)]);
  const decision = (r: X) => {
    const levels: string[] = [];
    for (let x = r; x; x = x.parent) levels.push(L([x.stage, x.kind, el(x.input),
      x.hermite ? L([el(x.hermite.fieldPart), der(x.hermite.derivative), el(x.hermite.laurent), el(x.hermite.residual)]) : '-',
      opt(x.residue, residue), x.remainder ? L([primitive(x.remainder.logarithms), primitiveDerivative(x.remainder.derivative), el(x.remainder.value)]) : '-',
      opt(x.polynomial, (p: X) => reduction(p, false)), opt(x.laurent, (p: X) => reduction(p, true)), opt(x.embedding, primitive),
      opt(x.primitive, primitive), opt(x.derivative, primitiveDerivative), x.obstruction ? `${x.obstruction.kind}@${x.obstruction.index ?? '-'}@${x.obstruction.level}` : '-', OWN]));
    return L(levels);
  };
  return { pole, constant, relations, membership, resonance, normalization, denominator, equation, degree, solution, homogeneous,
    parametric, limited, recursiveAdmission, structuredAdmission, decision };
}
