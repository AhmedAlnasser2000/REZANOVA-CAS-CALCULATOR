// W0C-1 PORT1 (spec §6–§7): the shared loader's worker side against Equation's real engine modules, in Node
// (`npm run test:equation-engine`, after tools/equation-port/build-engine.mjs). The pool's worker handling is
// covered by src/lib/wasm-engine/pool.test.ts and in a real browser by tools/equation-port/browser/.
// PORT2b (spec §12): every response vector (the 1,002 corpus runs in the share and the request checks) goes through
// the product module in both builds: each document passes TypeScript's schema-7 validator, a preview arrives during
// the call (before its answer) exactly where the referee gave one, and the response equals the referee's by meaning
// (tools/equation-port/response-meaning.ts); a run outside the share answers "Not solved by the Rust engine yet.".
// PORT3 (spec §13): the share adds the closed-form and constants routes, and the slow responses (responses-slow.tsv)
// are checked too. Where TypeScript stopped on its work limit and Rust answered, the answer is "better" (it must be a
// success the validator approves).
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { validateCanonicalResultDocument } from '../../src/lib/result-contract/current';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../../src/lib/wasm-engine/equation';
import { EngineHost } from '../../src/lib/wasm-engine/host';
import { PAGE_BYTES, chooseBuild, importedMemoryMinimum } from '../../src/lib/wasm-engine/module';
import { harnessFile, wasmFile } from '../wasm-builds.mjs';
import { better, meaningDiffers, responseVectors } from './response-meaning';

const maximumPages = EQUATION_MEMORY_MAXIMUM_BYTES / PAGE_BYTES;
const load = (file: string, maximum = maximumPages) => {
  const bytes = new Uint8Array(readFileSync(file));
  const min = importedMemoryMinimum(bytes);
  assert.ok(min !== undefined && min > 0 && min < maximum, `the module needs ${min} pages`);
  return new EngineHost(new WebAssembly.Module(bytes), min, maximum, EQUATION_EXPORT_PREFIX, [...EQUATION_CALLABLE, 'test']);
};

assert.equal(chooseBuild(), 'simd', 'Node 24 runs the SIMD build');
const vectors = ['responses', 'responses-slow'].flatMap(file => responseVectors(readFileSync(`crates/rezanova-equation/tests/vectors/${file}.tsv`, 'utf8')));
const SHARE = ['polynomial', 'input-refused', 'complex-constraint', 'closed-form', 'constants'];
/** One corpus run on each route outside the share (routes.tsv), in corpus order. */
const outside = new Map<string, unknown>();
for (const line of readFileSync('crates/rezanova-equation/tests/vectors/routes.tsv', 'utf8').split('\n').filter(Boolean)) {
  const [, , input, expected] = line.split('\t');
  const route = JSON.parse(expected) as string;
  if (!SHARE.includes(route) && !outside.has(route)) outside.set(route, (JSON.parse(input) as { request: unknown }).request);
}
for (const build of ['plain', 'simd'] as const) {
  const host = load(wasmFile('rezanova_equation_wasm', build));
  assert.match(host.build, /^rezanova-equation \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/u);
  const started = Date.now();
  let previews = 0, betterRuns = 0;
  for (const v of vectors) {
    const heard: string[] = [];
    const outcome = host.call('solve', JSON.stringify(v.request), text => heard.push(text));
    assert.equal(outcome.kind, 'answer', v.name);
    if (outcome.kind !== 'answer') throw new Error('unreachable');
    assert.equal(outcome.status, 0, v.name);
    const response = JSON.parse(outcome.text) as { document: unknown };
    const checked = validateCanonicalResultDocument(response.document);
    assert.ok(checked.ok, `${v.name}: the schema-7 validator refuses the Rust document (${checked.ok ? '' : checked.failure.message})`);
    if (better(v, outcome.text)) betterRuns++;
    const why = meaningDiffers(v, outcome.text, heard);
    assert.equal(why, undefined, `${v.name}: ${why}`);
    previews += heard.length;
  }
  for (const [route, request] of outside) {
    const heard: string[] = [];
    const outcome = host.call('solve', JSON.stringify(request), text => heard.push(text));
    assert.ok(outcome.kind === 'answer' && outcome.status === 0, route);
    const response = JSON.parse(outcome.kind === 'answer' ? outcome.text : '{}') as { document: { error?: string } };
    assert.ok(validateCanonicalResultDocument(response.document).ok, route);
    assert.equal(response.document.error, 'Not solved by the Rust engine yet.', route);
    assert.equal(heard.length, 0, `${route}: a preview`);
  }
  // Only the callable names: not the loader's own functions, nor a harness export the workspace does not list.
  assert.throws(() => host.call('alloc', 'x'), /does not offer alloc/u);
  assert.throws(() => host.call('vectors', 'x'), /does not offer vectors/u);
  console.log(`${build}: ${host.build}; ${vectors.length - betterRuns} responses by meaning and ${betterRuns} better than TypeScript (it stopped), with the schema-7 validator's approval, and ${previews} previews where the referee gave them; ${outside.size} routes outside the share are not ported yet (${[...outside.keys()].join(', ')}); other names are refused (${Math.round((Date.now() - started) / 1000)} s)`);
}

// The memory stop: a maximum 16 pages above the module's minimum.
const harness = harnessFile('rezanova_equation_wasm', 'plain');
const bytes = new Uint8Array(readFileSync(harness));
const small = load(harness, (importedMemoryMinimum(bytes) ?? 0) + 16);
assert.deepEqual(small.call('test', 'memory'), { kind: 'memory' });
assert.ok(small.dead);
assert.throws(() => small.call('solve', '{}'), /trapped before/u);
// A crash, with what a report needs.
const crashing = load(harness);
assert.throws(() => crashing.call('vectors', ''), /does not offer vectors/u);
const crash = crashing.call('test', 'panic');
assert.equal(crash.kind, 'crash');
if (crash.kind === 'crash') assert.equal(crash.build, crashing.build);
console.log('the memory stop and a crash are typed; a host that trapped refuses further calls');
