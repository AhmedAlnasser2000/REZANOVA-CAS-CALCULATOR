import { describe as group, expect, it } from 'vitest';
import { context } from '../test-support';
import { decideEquation } from '../decide';
import { EquationAlgebraError } from '../execution';
import { ExpressionStore } from '../representation/expression';
import { readRelations } from '../representation/mathjson';
import { canonicalRelation, conditionKey, relationProblem, type Condition, type Relation } from '../representation/relation';
import type { EquationOutcome } from '../representation/solution-set';
import { assumeOutcome, verifyAssumedOutcome } from './assume';
import { tidyCondition, type Satisfiable } from './tidy';

// TIDY1 step 2 (docs/architecture/equation/tidy1-spec.md §3–4): factors whose sign the assumptions fix.
function setup(json: unknown, assumed: unknown[]) {
  const store = new ExpressionStore(context());
  const read = (j: unknown) => { const r = readRelations(store, j); if (r.kind !== 'ok') throw new Error(JSON.stringify(r)); return r.value; };
  const problem = relationProblem(store, { domain: 'real', targets: ['x'], relations: read(json) });
  const assumptions: Relation[] = assumed.flatMap(a => read(a).map(r => canonicalRelation(store, r)));
  const full = decideEquation(problem);
  return { store, problem, assumptions, full, ...assumeOutcome(problem, assumptions, full) };
}
const conditionsOf = (o: EquationOutcome) => (o.kind === 'solved' && o.set.kind === 'case-tree' ? o.set.cases.flatMap(c => c.conditions) : []);
const keys = (store: ExpressionStore, cs: readonly Condition[]) => cs.map(c => conditionKey(store, c)).sort();
const rejects = (f: () => void, reason: RegExp) => {
  let caught: unknown;
  try { f(); } catch (e) { caught = e; }
  expect(caught).toBeInstanceOf(EquationAlgebraError);
  expect((caught as EquationAlgebraError).reason).toMatch(reason);
};
// I = c(eˣ − 1): the full outcome's cases carry c·I + c² > 0 and −c² − c·I ≥ 0.
const diode = ['Equal', 'I', ['Multiply', 'c', ['Add', ['Exp', 'x'], -1]]];

group('factors whose sign is known', () => {
  it('drop a positive factor: c·I + c² > 0 with c > 0 is I + c > 0, and the verifier accepts it', () => {
    const s = setup(diode, [['Greater', 'c', 0]]);
    const I = s.store.symbol('I'), c = s.store.symbol('c');
    const sum = s.store.add(I, c), negated = s.store.add(s.store.neg(I), s.store.neg(c));
    expect(keys(s.store, conditionsOf(s.outcome))).toEqual(keys(s.store, [{ kind: 'positive', expr: sum }, { kind: 'nonnegative', expr: negated }]));
    verifyAssumedOutcome(s.problem, s.assumptions, s.full, s.outcome);
  });

  it('flip for a negative factor: y = a·eˣ with a < 0 needs y < 0', () => {
    const s = setup(['Equal', 'y', ['Multiply', 'a', ['Exp', 'x']]], [['Less', 'a', 0]]);
    const y = s.store.symbol('y');
    expect(keys(s.store, conditionsOf(s.outcome))).toEqual(keys(s.store, [{ kind: 'positive', expr: s.store.neg(y) }, { kind: 'nonnegative', expr: y }]));
    verifyAssumedOutcome(s.problem, s.assumptions, s.full, s.outcome);
  });

  it('keep a factor whose strict sign is not proven (c ≠ 0 alone)', () => {
    const s = setup(diode, [['NotEqual', 'c', 0]]);
    const fullKeys = new Set(keys(s.store, conditionsOf(s.full)));
    expect(keys(s.store, conditionsOf(s.outcome)).every(k => fullKeys.has(k))).toBe(true);
    verifyAssumedOutcome(s.problem, s.assumptions, s.full, s.outcome);
  });

  it("use the case's other conditions too: c ≥ 0 with the case's c ≠ 0 proves c > 0", () => {
    const s = setup(diode, [['GreaterEqual', 'c', 0]]);
    const I = s.store.symbol('I'), c = s.store.symbol('c');
    const tidied = keys(s.store, conditionsOf(s.outcome));
    expect(tidied).toContain(conditionKey(s.store, { kind: 'positive', expr: s.store.add(I, c) }));
    expect(tidied).toContain(conditionKey(s.store, { kind: 'nonzero', expr: c }));
    verifyAssumedOutcome(s.problem, s.assumptions, s.full, s.outcome);
  });

  it('leave a condition with a symbol in a denominator alone', () => {
    const store = new ExpressionStore(context()), c = store.symbol('c'), I = store.symbol('I');
    const decide: Satisfiable = () => false;
    expect(tidyCondition(store, { kind: 'positive', expr: store.div(store.add(I, c), c) }, [{ kind: 'positive', expr: c }], decide)).toBeUndefined();
  });

  it('keep the original when the certificate is undecided or fails', () => {
    const store = new ExpressionStore(context()), c = store.symbol('c'), I = store.symbol('I');
    const condition: Condition = { kind: 'positive', expr: store.add(store.mul(c, I), store.pow(c, store.integer(2))) };
    const known: Condition[] = [{ kind: 'positive', expr: c }];
    // The sign of c is proven (both sign questions answer false); only the certificate's answer varies.
    const deciding = (certificate: boolean | undefined): Satisfiable => cs => (cs.length === 2 ? false : certificate);
    expect(tidyCondition(store, condition, known, deciding(false))).toBeDefined();
    expect(tidyCondition(store, condition, known, deciding(undefined))).toBeUndefined();
    expect(tidyCondition(store, condition, known, deciding(true))).toBeUndefined();
  });

  it('the verifier rejects a kept condition that is not equivalent (I > 0 for I + c > 0)', () => {
    const s = setup(diode, [['Greater', 'c', 0]]);
    if (s.outcome.kind !== 'solved' || s.outcome.set.kind !== 'case-tree') throw new Error('expected cases');
    const I = s.store.symbol('I'), sum = s.store.add(I, s.store.symbol('c'));
    const tampered: EquationOutcome = { ...s.outcome, set: { ...s.outcome.set, cases: s.outcome.set.cases.map(k => ({ ...k, conditions: k.conditions.map(d => (conditionKey(s.store, d) === conditionKey(s.store, { kind: 'positive', expr: sum }) ? { kind: 'positive' as const, expr: I } : d)) })) } };
    // Rejected by the equivalence check itself, before the grid and re-derivation checks.
    rejects(() => verifyAssumedOutcome(s.problem, s.assumptions, s.full, tampered), /a kept case is not a case of the full outcome/);
  });
});
