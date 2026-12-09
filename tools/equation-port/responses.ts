// W0C-1 PORT2b and PORT3: the Equation response's vectors (docs/architecture/equation/w0c1-port-spec.md §12, §13). The
// frozen TypeScript engine (the referee) answers every corpus run in the share with executeEquation, preview included;
// Rust must reproduce each response byte for byte (crates/rezanova-equation/tests/vectors.rs natively,
// tools/equation-port/wasm-parity.mjs in WebAssembly).
//   vite-node tools/equation-port/responses.ts
// Writes, tab-separated, one vector per line:
// - crates/rezanova-equation/tests/vectors/responses.tsv: name (`case/domain`, or `request/…`, `stored/…` and
//   `rows/…` for the request checks), `respond`, input JSON ({ route, request, v8 }) and expected JSON ({ response, preview }): the response
//   without `usage` and `elapsedMs` (they are the engine's own), and the preview handed over before verification, or
//   null. `v8` holds V8's own Math.sin, cos and log2 values used by the run's guesses, as in PORT1 and PORT2a.
// - crates/rezanova-equation/tests/vectors/responses-slow.tsv: the same for the runs in SLOW, which take over a second
//   in TypeScript (spec §13). They run nowhere until their gate (user, 2026-12-09): the referee keeps their recorded
//   lines instead of answering them again, and fails if a line is missing or its request has changed.
// - crates/rezanova-equation/tests/vectors/routes.tsv: every corpus run that reaches the solver, `route`, its request
//   and decide.ts's route (spec §12): Rust's router must name the same one, or say it needs the CAD check.
import { readFileSync, writeFileSync } from 'node:fs';
import type { BoundProblem } from '../../src/lib/input-language/contract';
import { problemRecord } from '../../src/lib/new-equation/problem-record';
import { autoTargets, equationRows, parseRow } from '../../src/lib/new-equation/testing/latex-rows';
import { DEFAULT_EQUATION_LIMITS, validEquationRequest, type EquationPreview, type EquationRequest } from '../../src/lib/new-equation/types';
import { routesToCad } from '../../src/lib/symbolic-engine/equation/core/cad/solve';
import { hasConstraintKernels, hasTranscendentalKernels } from '../../src/lib/symbolic-engine/equation/core/decide';
import { ExecutionContext } from '../../src/lib/symbolic-engine/equation/core/execution';
import { hasTranscendentalConstants } from '../../src/lib/symbolic-engine/equation/core/parameters/constants';
import { ExpressionStore } from '../../src/lib/symbolic-engine/equation/core/representation/expression';
import { lowerEquation, EquationInputError } from '../../src/lib/symbolic-engine/equation/service/input';
import { executeEquation } from '../../src/lib/symbolic-engine/equation/service/service';
import { recordingFloats } from './pipeline';

type Domain = 'real' | 'complex';
type Case = { id: string; latex: string; targets?: string[]; domains?: Domain[] };

/** decide.ts's route for a request (its branches in order), or `input-refused` when reading the rows refuses them. */
function routeOf(request: EquationRequest): string {
  const store = new ExpressionStore(new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS }));
  let problem;
  try {
    problem = lowerEquation(store, request).problem;
  } catch (e) {
    if (e instanceof EquationInputError) return 'input-refused';
    throw e;
  }
  const s = problem.store;
  const roots = problem.relations.flatMap(r => [r.lhs, r.rhs]);
  if (problem.domain === 'real' && s.postorder(roots).some(n => { const k = s.node(n); return k.kind === 'constant' && k.name === 'i'; })) return 'real-restriction';
  if (routesToCad(problem)) return 'cad';
  if (problem.formulas.length) return 'formulas';
  if (problem.domain === 'complex' && hasConstraintKernels(problem)) return 'complex-constraint';
  if (problem.targets.length > 1) return 'system';
  if (problem.parameters.length) return 'parametric';
  if (hasTranscendentalKernels(problem) || hasConstraintKernels(problem)) return 'closed-form';
  return hasTranscendentalConstants(problem) ? 'constants' : 'polynomial';
}

/** The routes Rust answers (spec §4): the polynomial decision, rows refused while reading and the ℂ refusal (PORT2b);
 *  the closed-form and constants routes (PORT3). */
const SHARE = new Set(['polynomial', 'input-refused', 'complex-constraint', 'closed-form', 'constants']);

/** The runs over a second in TypeScript, measured once (2026-12-08) and fixed here, so re-recording never moves a run
 *  between the files. */
const SLOW = new Set([
  'L430/complex', 'L1472/real', 'L430/real', 'E7/complex', 'L1008/real', 'L1122/real', 'L1467/real', 'L927/complex',
  'L474/real', 'L76/real', 'L966/complex', 'L1313/real', 'L473/real',
]);

const request = (latex: readonly string[], targets: string[], over: Partial<EquationRequest> = {}): EquationRequest =>
  ({ ...equationRows(latex), targets, domain: 'real', limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6, ...over });

/** The record of the request's own rows (the solver copies it, so a hand-made reading of them is enough). */
const BUILD = 'rezanova-input 0.1.0 fnv1a64:0123456789abcdef';
const stored = (r: EquationRequest, symbols: BoundProblem['symbols'] = []): EquationRequest =>
  ({ ...r, problem: problemRecord({ symbols, readings: [] } as unknown as BoundProblem, r.input, null, r.limits, BUILD) });

/** 1,200 symbols: a valid stored problem that takes the answer over its 10,000-node limit (`PROBLEM_NOT_STORED`). */
const many = Array.from({ length: 1_200 }, (_, i) => ({ key: `s${i}`, display: `s${i}`, kind: { k: 'var' }, origin: { k: 'inline', row: 0 }, target: false }));

/** Requests the request check and the stored problem decide (spec §12): valid, refused, and at each bound. */
function requestChecks(): [string, unknown][] {
  const ok = request(['x^2=4'], ['x']);
  const wide = 'x'.repeat(64 * 1024 + 1);
  const checks: [string, unknown][] = [
    ['request/valid', ok],
    ['request/digits-1', request(['x^3=2'], ['x'], { digits: 1 })],
    ['request/digits-50', request(['x^3=2'], ['x'], { digits: 50 })],
    ['request/digits-51', request(['x^3=2'], ['x'], { digits: 51 })],
    // A rational answer whose decimal ties at 6 places (1/128 = 0.0078125): rounded away from zero, either sign.
    ['request/decimal-tie', request(['128x=1'], ['x'])],
    ['request/decimal-tie-negative', request(['128x=-1'], ['x'])],
    ['request/digits-0', { ...ok, digits: 0 }],
    ['request/digits-fraction', { ...ok, digits: 1.5 }],
    ['request/digits-text', { ...ok, digits: '6' }],
    ['request/extra-key', { ...ok, extra: true }],
    ['request/no-input', { rows: ok.rows, targets: ok.targets, domain: ok.domain, limits: ok.limits, digits: ok.digits, more: 1 }],
    ['request/empty-input', { ...ok, input: [] }],
    ['request/bad-input-row', { ...ok, input: [{ math: 5 }] }],
    ['request/source-too-large', { ...ok, input: [{ math: wide }] }],
    ['request/empty-rows', { ...ok, rows: [] }],
    ['request/row-source-out-of-range', { ...ok, rows: ok.rows.map(r => ({ ...r, source: 3 })) }],
    ['request/row-without-kind', { ...ok, rows: ok.rows.map(r => without(r, ['kind'])) }],
    ['request/targets-not-text', { ...ok, targets: [1] }],
    ['request/target-not-a-name', { ...ok, targets: ['2x'] }],
    ['request/targets-twice', { ...ok, targets: ['x', 'x'] }],
    ['request/missing-target', { ...ok, targets: ['z'] }],
    ['request/domain-integer', { ...ok, domain: 'integer' }],
    ['request/work-zero', { ...ok, limits: { ...ok.limits, work: 0 } }],
    ['request/work-fraction', { ...ok, limits: { ...ok.limits, work: 2.5 } }],
    ['request/allocation-unsafe', { ...ok, limits: { ...ok.limits, allocation: 2 ** 53 } }],
    ['request/limits-extra', { ...ok, limits: { ...ok.limits, time: 1 } }],
    ['request/complex-order', request(['x^2<4'], ['x'], { domain: 'complex' })],
    ['stored/valid', stored(ok)],
    ['stored/empty-answer', stored(request(['x^2=-1'], ['x']))],
    ['stored/rows-refused', stored(request(['x^2<4'], ['x'], { domain: 'complex' }))],
    ['stored/other-rows', { ...stored(ok), problem: { ...stored(ok).problem!, rows: [{ math: 'x^2=9' }] } }],
    ['stored/wrong-version', { ...stored(ok), problem: { ...stored(ok).problem!, version: 2 } }],
    ['stored/bad-note', { ...stored(ok), problem: { ...stored(ok).problem!, notes: [{ rule: 'Not A Rule', row: 0, text: 'x' }] } }],
    ['stored/too-large', stored(ok, many as unknown as BoundProblem['symbols'])],
    // Several rows: each note on its own row (the corpus runs have one row each).
    ['rows/two-relations', request(['x^2=4', 'x>0'], ['x'])],
    ['rows/blank-first', request(['', 'x^2=9'], ['x'])],
    ['rows/stray-name', request(['x=1', 'b>0'], ['x'])],
    ['rows/orders-over-complex', request(['x=0', 'x^2<4', 'x>1'], ['x'], { domain: 'complex' })],
  ];
  return checks;
}

/** `o` without `keys`, its other keys in order. */
const without = (o: object, keys: readonly string[]) => Object.fromEntries(Object.entries(o).filter(([k]) => !keys.includes(k)));

/** One response vector: the referee's answer, with the preview it handed over (at most one). */
function respond(name: string, route: string, req: unknown): string {
  const previews: EquationPreview[] = [];
  const { value, v8 } = recordingFloats(() => executeEquation(req as EquationRequest, p => previews.push(p)));
  if (previews.length > 1) throw new Error(`${name}: ${previews.length} previews`);
  const response = without(value, ['usage', 'elapsedMs']);
  const text = [name, 'respond', JSON.stringify({ route, request: req, v8 }), JSON.stringify({ response, preview: previews[0] ?? null })];
  for (const t of text) if (/[\t\n]/u.test(t)) throw new Error(`a tab or newline in ${name}`);
  return text.join('\t');
}

const all = (JSON.parse(readFileSync('tools/equation-parity/corpus.json', 'utf8')) as { cases: Case[] }).cases;
const SLOW_FILE = 'crates/rezanova-equation/tests/vectors/responses-slow.tsv';
const recorded = new Map(readFileSync(SLOW_FILE, 'utf8').split('\n').filter(Boolean).map(line => [line.split('\t')[0], line]));
/** A slow run's recorded line, kept as it is: its request and route must still be the ones recorded. */
function keep(name: string, route: string, req: EquationRequest): string {
  const line = recorded.get(name);
  if (line === undefined) throw new Error(`${name}: no recorded line in ${SLOW_FILE} (slow runs are not answered again until their gate)`);
  const input = JSON.parse(line.split('\t')[2]) as { route: string; request: unknown };
  if (input.route !== route || JSON.stringify(input.request) !== JSON.stringify(req)) throw new Error(`${name}: its request or route changed since it was recorded`);
  return line;
}
const responses: string[] = [], slow: string[] = [], routes: string[] = [];
const counts = new Map<string, number>();
for (const c of all) {
  for (const domain of ['real', 'complex'] as const) {
    if (c.domains && !c.domains.includes(domain)) continue;
    const row = parseRow(c.latex);
    if (row.kind === 'error') continue;
    const name = `${c.id}/${domain}`;
    const req = request([c.latex], c.targets ?? autoTargets([row]), { domain });
    const route = routeOf(req);
    counts.set(route, (counts.get(route) ?? 0) + 1);
    const line = [name, 'route', JSON.stringify({ request: req }), JSON.stringify(route)];
    for (const t of line) if (/[\t\n]/u.test(t)) throw new Error(`a tab or newline in ${name}`);
    routes.push(line.join('\t'));
    if (!SHARE.has(route)) continue;
    if (route === 'polynomial' && req.rows.some(r => r.kind === 'relation' && r.logic)) throw new Error(`${name}: logic rows on the polynomial route`);
    if (SLOW.has(name)) slow.push(keep(name, route, req));
    else responses.push(respond(name, route, req));
  }
}
for (const name of SLOW) if (!slow.some(line => line.startsWith(`${name}\t`))) throw new Error(`${name}: not a run in the share`);
for (const [name, req] of requestChecks()) {
  // A valid request must take a route in the share: Rust answers the others "Not solved by the Rust engine yet."
  if (validEquationRequest(req)) {
    const route = routeOf(req);
    if (!SHARE.has(route)) throw new Error(`${name}: the ${route} route is not in the share`);
  }
  responses.push(respond(name, 'request', req));
}

writeFileSync('crates/rezanova-equation/tests/vectors/responses.tsv', `${responses.join('\n')}\n`);
writeFileSync(SLOW_FILE, `${slow.join('\n')}\n`);
writeFileSync('crates/rezanova-equation/tests/vectors/routes.tsv', `${routes.join('\n')}\n`);
const kinds = new Map<string, number>();
for (const line of [...responses, ...slow]) {
  const { response, preview } = JSON.parse(line.split('\t')[3]) as { response: { document: { outcomeKind?: string } }; preview: unknown };
  const k = `${response.document.outcomeKind ?? '?'}${preview ? ' (preview)' : ''}`;
  kinds.set(k, (kinds.get(k) ?? 0) + 1);
}
console.log(`responses: ${responses.length} + ${slow.length} slow, kept as recorded (${[...kinds].sort().map(([k, n]) => `${n} ${k}`).join(', ')})`);
console.log(`routes: ${routes.length} (${[...counts].sort().map(([k, n]) => `${n} ${k}`).join(', ')})`);
