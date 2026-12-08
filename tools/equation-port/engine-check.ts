// W0C-1 PORT1 (spec §6–§7): the shared loader's worker side against Equation's real engine modules, in Node
// (`npm run test:equation-engine`, after tools/equation-port/build-engine.mjs). The pool's worker handling is
// covered by src/lib/wasm-engine/pool.test.ts and in a real browser by tools/equation-port/browser/.
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { validateCanonicalResultDocument } from '../../src/lib/result-contract/current';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../../src/lib/wasm-engine/equation';
import { EngineHost } from '../../src/lib/wasm-engine/host';
import { PAGE_BYTES, chooseBuild, importedMemoryMinimum } from '../../src/lib/wasm-engine/module';
import { harnessFile, wasmFile } from '../wasm-builds.mjs';

const maximumPages = EQUATION_MEMORY_MAXIMUM_BYTES / PAGE_BYTES;
const load = (file: string, maximum = maximumPages) => {
  const bytes = new Uint8Array(readFileSync(file));
  const min = importedMemoryMinimum(bytes);
  assert.ok(min !== undefined && min > 0 && min < maximum, `the module needs ${min} pages`);
  return new EngineHost(new WebAssembly.Module(bytes), min, maximum, EQUATION_EXPORT_PREFIX, [...EQUATION_CALLABLE, 'test']);
};

assert.equal(chooseBuild(), 'simd', 'Node 24 runs the SIMD build');
const request = { rows: [{ kind: 'relation', json: ['Equal', 'x', 1] }], targets: ['x'], domain: 'real', limits: { work: 20_000_000_000, allocation: 1_000_000_000_000 }, digits: 6 };
for (const build of ['plain', 'simd'] as const) {
  const host = load(wasmFile('rezanova_equation_wasm', build));
  assert.match(host.build, /^rezanova-equation \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/u);
  const outcome = host.call('solve', JSON.stringify(request));
  assert.equal(outcome.kind, 'answer');
  if (outcome.kind !== 'answer') throw new Error('unreachable');
  assert.equal(outcome.status, 0);
  const response = JSON.parse(outcome.text) as { request: unknown; document: unknown; rowNotes: unknown[] };
  assert.deepEqual(response.request, request);
  assert.equal(response.rowNotes.length, 1);
  const checked = validateCanonicalResultDocument(response.document);
  assert.ok(checked.ok, 'the schema-7 validator accepts the Rust document');
  assert.equal((response.document as { error: string }).error, 'Not solved by the Rust engine yet.');
  // Only the callable names: not the loader's own functions, nor a harness export the workspace does not list.
  assert.throws(() => host.call('alloc', 'x'), /does not offer alloc/u);
  assert.throws(() => host.call('vectors', 'x'), /does not offer vectors/u);
  console.log(`${build}: ${host.build}; the response's document passes the schema-7 validator; other names are refused`);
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
