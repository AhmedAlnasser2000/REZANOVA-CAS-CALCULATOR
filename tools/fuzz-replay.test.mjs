// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import test from 'node:test';

import { LIMITS, TARGETS, fuzzArguments, seedsFor, toolchainChannel } from './fuzz-replay.mjs';

const CORPUS = JSON.stringify({ cases: [{ id: 'P1', latex: 'x^2=4' }, { id: 'P2', latex: 'x^2=4' }, { id: 'P3', latex: '\\sin x=0' }] });
const request = (math) => ({ rows: [], input: [{ math }], targets: ['x'], domain: 'real', limits: { work: 20000000000, allocation: 1000000000000 }, digits: 6 });
const VECTORS = [
  `P1/real\trespond\t${JSON.stringify({ route: 'polynomial', request: request('x^2=4'), v8: [] })}\t{"response":{}}`,
  `P2/real\trespond\t${JSON.stringify({ route: 'polynomial', request: request('x^3=8'), v8: [] })}\t{"response":{}}`,
  '',
].join('\n');

test('there are three targets, each with the same time and memory limits', () => {
  assert.deepEqual(TARGETS, ['input_parse', 'input_bind', 'equation_solve']);
  assert.deepEqual(LIMITS, ['-timeout=10', '-rss_limit_mb=2048']);
});

test('the reader is seeded with every different corpus row, and with the row that ran past a minute', () => {
  const seeds = seedsFor('input_parse', { corpus: CORPUS, vectors: VECTORS });
  assert.deepEqual([...new Set(seeds)].length, seeds.length, 'no seed twice');
  assert.ok(seeds.includes('x^2=4') && seeds.includes('\\sin x=0'));
  assert.ok(seeds.includes('x^{999999999}=1'));
});

test('the binder is seeded with one rows document per corpus row, a declaration, and broken documents', () => {
  const seeds = seedsFor('input_bind', { corpus: CORPUS, vectors: VECTORS });
  assert.ok(seeds.includes('{"contract":"rezanova-input/rows","version":2,"rows":[{"math":"x^2=4"}]}'));
  assert.ok(seeds.some((seed) => seed.includes('"keyword":"param"')));
  assert.ok(seeds.includes('{'), 'a document that is not JSON');
  for (const seed of seeds.filter((text) => text.startsWith('{"contract"'))) JSON.parse(seed);
});

test('the engine is seeded with the recorded requests themselves', () => {
  const seeds = seedsFor('equation_solve', { corpus: CORPUS, vectors: VECTORS });
  assert.deepEqual(seeds.filter((seed) => seed.startsWith('{"rows"')).map((seed) => JSON.parse(seed).input[0].math), ['x^2=4', 'x^3=8']);
  assert.ok(seeds.includes('[]'), 'a request that is not an object');
});

test('every `step`-th request is taken when asked, so a pull request replays a sample', () => {
  const many = Array.from({ length: 10 }, (_, index) => `P${index}\trespond\t${JSON.stringify({ request: request(`x=${index}`) })}\t{}`).join('\n');
  const seeds = seedsFor('equation_solve', { corpus: CORPUS, vectors: many, step: 4 });
  assert.deepEqual(seeds.filter((seed) => seed.startsWith('{"rows"')).map((seed) => JSON.parse(seed).input[0].math), ['x=0', 'x=4', 'x=8']);
});

test('a replay runs every saved input once and nothing random; a fuzzing run has a time limit and saves what it finds', () => {
  const replay = fuzzArguments({ channel: 'nightly-2026-12-10', target: 'input_parse', fuzzDir: '/repo/fuzz' });
  assert.deepEqual(replay, [
    '+nightly-2026-12-10', 'fuzz', 'run', '-a', '--fuzz-dir', '/repo/fuzz', 'input_parse',
    '/repo/fuzz/corpus/input_parse', '/repo/fuzz/findings/input_parse', '/repo/fuzz/seeds/input_parse',
    '--', '-runs=0', '-timeout=10', '-rss_limit_mb=2048', '-artifact_prefix=/repo/fuzz/artifacts/input_parse/',
  ]);
  const fuzzing = fuzzArguments({ channel: 'nightly-2026-12-10', target: 'input_parse', fuzzDir: '/repo/fuzz', seconds: 600 });
  assert.ok(fuzzing.includes('-max_total_time=600') && !fuzzing.includes('-runs=0'));
  const folders = fuzzing.filter((argument) => argument.startsWith('/repo/fuzz/') && !argument.startsWith('/repo/fuzz/artifacts'));
  assert.deepEqual(folders, ['/repo/fuzz/corpus/input_parse', '/repo/fuzz/findings/input_parse', '/repo/fuzz/seeds/input_parse'], 'a run writes only to the first input folder, the corpus; the kept findings and the seeds are read');
});

test('the compiler is the one the fuzz folder pins', () => {
  assert.equal(toolchainChannel('[toolchain]\nchannel = "nightly-2026-12-10"\nprofile = "minimal"\n'), 'nightly-2026-12-10');
  assert.throws(() => toolchainChannel('[toolchain]\nchannel = "nightly"\n'), /one dated nightly/u);
  assert.throws(() => toolchainChannel('[toolchain]\nchannel = "1.100.1"\n'), /one dated nightly/u);
});
