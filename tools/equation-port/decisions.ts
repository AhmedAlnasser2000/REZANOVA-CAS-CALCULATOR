// W0C-1 PORT2a: the polynomial decision's runs and their written outcomes, shared by the referee (outcomes.ts) and the
// benchmark (bench/ts.ts), so both run exactly the same pipeline (docs/architecture/equation/w0c1-port-spec.md §11).
// A run is one corpus case in one domain that decide.ts routes to decidePolynomialProblem; its input is the bridge's
// rows as MathJSON, read as lowerEquation reads them (readRelations, then relationProblem).
import { readFileSync } from 'node:fs';
import { autoTargets, equationRows, parseRow } from '../../src/lib/new-equation/testing/latex-rows';
import { DEFAULT_EQUATION_LIMITS } from '../../src/lib/new-equation/types';
import type { Rational } from '../../src/lib/symbolic-engine/equation/core/algebra/rational';
import { routesToCad } from '../../src/lib/symbolic-engine/equation/core/cad/solve';
import { hasConstraintKernels, hasTranscendentalKernels } from '../../src/lib/symbolic-engine/equation/core/decide';
import { decidePolynomialProblem } from '../../src/lib/symbolic-engine/equation/core/decision/solve';
import { verifyOutcome } from '../../src/lib/symbolic-engine/equation/core/decision/verify';
import { ExecutionContext } from '../../src/lib/symbolic-engine/equation/core/execution';
import { hasTranscendentalConstants } from '../../src/lib/symbolic-engine/equation/core/parameters/constants';
import { ExpressionStore } from '../../src/lib/symbolic-engine/equation/core/representation/expression';
import { readRelations, writeExpression, writeRelation } from '../../src/lib/symbolic-engine/equation/core/representation/mathjson';
import { relationProblem, type Condition, type RelationProblem } from '../../src/lib/symbolic-engine/equation/core/representation/relation';
import type { Endpoint, EquationOutcome, Interval, PointValue, SolutionSet } from '../../src/lib/symbolic-engine/equation/core/representation/solution-set';
import type { ProofLog } from '../../src/lib/symbolic-engine/equation/core/representation/transform';
import { lowerEquation, EquationInputError } from '../../src/lib/symbolic-engine/equation/service/input';
import { root } from './pipeline';

export type Domain = 'real' | 'complex';
export interface DecisionRun { readonly name: string; readonly rows: readonly unknown[]; readonly targets: readonly string[]; readonly domain: Domain }

/** decide.ts's route, up to the polynomial decision (the branches before it, in its order). */
function polynomialRoute(problem: RelationProblem): boolean {
  const s = problem.store;
  const roots = problem.relations.flatMap(r => [r.lhs, r.rhs]);
  const imaginary = problem.domain === 'real' && s.postorder(roots).some(n => { const k = s.node(n); return k.kind === 'constant' && k.name === 'i'; });
  if (imaginary || routesToCad(problem) || problem.formulas.length) return false;
  if (problem.domain === 'complex' && hasConstraintKernels(problem)) return false;
  if (problem.targets.length > 1 || problem.parameters.length) return false;
  if (hasTranscendentalKernels(problem) || hasConstraintKernels(problem)) return false;
  return !hasTranscendentalConstants(problem);
}

/** The corpus runs that reach the polynomial decision, with their rows, in corpus order (real, then complex). */
export function polynomialRuns(): DecisionRun[] {
  type Case = { id: string; latex: string; targets?: string[]; domains?: Domain[] };
  const all = (JSON.parse(readFileSync('tools/equation-parity/corpus.json', 'utf8')) as { cases: Case[] }).cases;
  const runs: DecisionRun[] = [];
  for (const c of all) {
    for (const domain of ['real', 'complex'] as const) {
      if (c.domains && !c.domains.includes(domain)) continue;
      const row = parseRow(c.latex);
      if (row.kind === 'error') continue;
      const store = new ExpressionStore(new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS }));
      const targets = c.targets ?? autoTargets([row]);
      const request = { ...equationRows([c.latex]), targets, domain, limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 };
      let lowered;
      try {
        lowered = lowerEquation(store, request);
      } catch (e) {
        if (e instanceof EquationInputError) continue;
        throw e;
      }
      if (!polynomialRoute(lowered.problem)) continue;
      if (lowered.assumptions.length || request.rows.some(r => r.kind === 'relation' && r.logic)) throw new Error(`${c.id}: rows that are not plain relations`);
      runs.push({ name: `${c.id}/${domain}`, rows: request.rows.filter(r => r.kind === 'relation').map(r => r.json), targets, domain });
    }
  }
  return runs;
}

// ---- the written outcome ----

const r = (v: Rational) => `${v.numerator}/${v.denominator}`;

function value(store: ExpressionStore, v: PointValue): unknown {
  switch (v.kind) {
    case 'rational': return { kind: 'rational', value: r(v.value) };
    case 'algebraic': return 'form' in v && v.form !== undefined ? { kind: 'algebraic', root: root(v.root), form: writeExpression(store, v.form) } : { kind: 'algebraic', root: root(v.root) };
    case 'expression': return { kind: 'expression', expr: writeExpression(store, v.id) };
    case 'root': return { kind: 'root', poly: writeExpression(store, v.poly), variable: v.variable, index: v.index, ...(v.lo ? { lo: r(v.lo) } : {}), ...(v.hi ? { hi: r(v.hi) } : {}) };
  }
}
const end = (store: ExpressionStore, e: Endpoint) => (e.kind === 'infinity' ? { kind: 'infinity', sign: e.sign } : value(store, e));
const interval = (store: ExpressionStore, i: Interval) => ({ lo: end(store, i.lo), hi: end(store, i.hi), loClosed: i.loClosed, hiClosed: i.hiClosed });

function set(store: ExpressionStore, s: SolutionSet): unknown {
  switch (s.kind) {
    case 'finite': return { kind: s.kind, variables: s.variables, points: s.points.map(p => p.map(v => value(store, v))) };
    case 'cofinite': return { kind: s.kind, variables: s.variables, except: s.except.map(p => p.map(v => value(store, v))) };
    case 'intervals': return { kind: s.kind, variables: s.variables, intervals: s.intervals.map(i => interval(store, i)) };
    case 'union': return { kind: s.kind, sets: s.sets.map(x => set(store, x)) };
    default: return { kind: s.kind };
  }
}

const condition = (store: ExpressionStore, c: Condition) => ('other' in c && c.other !== undefined
  ? { kind: c.kind, expr: writeExpression(store, c.expr), other: writeExpression(store, c.other) }
  : { kind: c.kind, expr: writeExpression(store, c.expr) });

function problem(store: ExpressionStore, p: RelationProblem): unknown {
  return {
    domain: p.domain, targets: p.targets, parameters: p.parameters, relations: p.relations.map(x => writeRelation(store, x)),
    conditions: p.conditions.map(c => condition(store, c)), hash: p.hash,
  };
}

function proof(store: ExpressionStore, log: ProofLog): unknown {
  return {
    root: log.root,
    records: log.records.map(rec => ({
      rule: rec.rule, from: rec.from,
      to: rec.to.map(t => ({ state: t.state, added: t.added.map(c => condition(store, c)), removed: t.removed.map(c => condition(store, c)) })),
      kind: rec.kind, progress: rec.progress,
      measure: { name: rec.measure.name, before: rec.measure.before.map(String), after: rec.measure.after.map(String) },
      obligations: [...rec.obligations],
    })),
    states: [...log.states.entries()].map(([hash, p]) => [hash, problem(store, p)]),
  };
}

/** An outcome written in full: kind and reason, the set recursively, the proof log with every state. */
export function outcomeJson(store: ExpressionStore, o: EquationOutcome): unknown {
  switch (o.kind) {
    case 'solved': return { kind: o.kind, set: set(store, o.set), proof: proof(store, o.proof) };
    case 'empty': return { kind: o.kind, proof: proof(store, o.proof) };
    case 'resource': return { kind: o.kind, stop: o.stop };
    default: return { kind: o.kind, reason: o.reason };
  }
}

/** One run with the app's default limits: decided, then verified; the written outcome and the verification. */
export function decide(run: DecisionRun): { outcome: unknown; verified: string } {
  const ctx = new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS });
  const store = new ExpressionStore(ctx);
  for (const row of run.rows) { const size = JSON.stringify(row).length; ctx.allocate(size); ctx.tick(size); }
  const relations = run.rows.flatMap(row => {
    const read = readRelations(store, row);
    if (read.kind !== 'ok') throw new Error(`${run.name}: a row is not read (${JSON.stringify(read)})`);
    return read.value;
  });
  const p = relationProblem(store, { domain: run.domain, targets: [...run.targets], relations });
  const outcome = decidePolynomialProblem(p);
  let verified = 'ok';
  try {
    verifyOutcome(p, outcome);
  } catch (e) {
    verified = e instanceof Error ? e.message : String(e);
  }
  return { outcome: outcomeJson(store, outcome), verified };
}
