// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { fastest, loadProblems, marked, verdict } from './core-bench-core.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const row = (over) => ({ group: 'g', id: 'p', baseMs: 5, newMs: 5, same: true, ...over });
/** A row whose new time makes the ratio base over new equal `r`. */
const at = (r, over = {}) => row({ newMs: (over.baseMs ?? 5) / r, ...over });

test('a side is as fast as its fastest run, over all its copies and rounds', () => {
  assert.equal(fastest([[5.2, 9, 5.1], [6.4, 6.4, 6.5], [5.3, 5, 5.2]]), 5);
});

test('a problem that looks slower runs again twice, and fails only if it is slower every time', () => {
  const run = (r) => ({ baseMs: 5, newMs: 5 / r });
  const state = (...again) => { const v = verdict([at(0.97, { again: again.map(run) })]); return [v.rerun, v.failures]; };
  assert.deepEqual(state(), [['p'], []]);
  assert.deepEqual(state(0.96), [['p'], []], 'still slower: once more');
  assert.deepEqual(state(0.96, 0.95), [[], [{ group: 'g', id: 'p', why: 'slower', ratio: 0.95 }]]);
  assert.deepEqual(state(0.96, 0.99), [[], []]);
  assert.deepEqual(state(1.01), [[], []]);
  assert.equal(verdict([at(0.9, { again: [run(1.01)] })]).groups[0].mean, 1.01, 'the last run counts');
});

test('a problem under a millisecond counts in its group only', () => {
  const v = verdict([at(0.97, { id: 'tiny', baseMs: 0.4 }), ...[1, 2, 3, 4].map((i) => at(1.01, { id: `p${i}` }))]);
  assert.deepEqual([v.rerun, v.failures], [[], []]);
});

test('a group whose geometric mean is below 0.99 fails', () => {
  const v = verdict([at(0.985, { id: 'a' }), at(0.985, { id: 'b' }), row({ group: 'h', id: 'c' })]);
  assert.deepEqual(v.failures, [{ group: 'g', id: null, why: 'group slower', ratio: 0.985 }]);
  assert.deepEqual(v.groups.map((g) => [g.group, g.problems]), [['g', 2], ['h', 1]]);
});

test('a group where many problems look slower fails at once, without running them again', () => {
  const many = Array.from({ length: 40 }, (_, i) => at(i < 11 ? 0.95 : 1, { id: `p${i}` }));
  const v = verdict([...many, at(0.97, { group: 'h', id: 'other' })]);
  assert.deepEqual(v.rerun, ['other'], 'the other group goes on as usual');
  assert.deepEqual(v.failures, [{ group: 'g', id: null, why: '11 of 40 problems look slower', ratio: 0.986 }]);
  const few = verdict(many.map((r, i) => (i < 10 ? r : { ...r, newMs: r.baseMs })));
  assert.equal(few.rerun.length, 10, 'a quarter or less is checked problem by problem');
  assert.deepEqual(verdict([at(0.95, { id: 'a' }), at(0.95, { id: 'b' })]).rerun, ['a', 'b'], 'and so is a small group');
});

test('an answer that differs fails, however fast it is', () => {
  assert.deepEqual(verdict([at(2, { same: false })]).failures, [{ group: 'g', id: 'p', why: 'the answers differ', ratio: 2 }]);
});

test('a marked module is another file with the same code', () => {
  const module = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0, 7, 5, 1, 1, 102, 0, 0, 10, 4, 1, 2, 0, 11]);
  const other = marked(module);
  assert.ok(!other.equals(module));
  assert.ok(other.subarray(0, module.length).equals(module));
  assert.deepEqual(WebAssembly.Module.exports(new WebAssembly.Module(other)), WebAssembly.Module.exports(new WebAssembly.Module(module)));
});

test('the problems come from their recorded sources, without the parked and the too slow', () => {
  const { problems, tooSlow } = loadProblems(root);
  const ids = problems.map((p) => p.id);
  assert.equal(new Set(ids).size, ids.length, 'every id is there once');
  const by = Map.groupBy(problems, (p) => p.group);
  assert.deepEqual([...by.keys()], ['equation-typed', 'equation-heavy', 'integration-typed', 'integration-heavy', 'graph-heavy']);
  assert.ok(by.get('equation-typed').length > 250);
  assert.ok(by.get('equation-typed').every((p) => p.module === 'equation' && !p.id.startsWith('parked-')));
  assert.deepEqual([by.get('integration-typed').length, by.get('integration-heavy').length], [212, 86]);
  assert.ok(by.get('integration-heavy').every((p) => p.id.startsWith('seeded')));
  assert.equal(by.get('graph-heavy').length, 4);
  assert.equal(by.get('equation-heavy').filter((p) => p.module === 'bench').length, 9);
  for (const { id } of tooSlow) assert.ok(!ids.includes(id), id);
  for (const p of problems) assert.doesNotThrow(() => JSON.parse(p.input), p.id);
});

test('a name in the too-slow list that no source holds is an error', () => {
  assert.throws(() => loadProblems(root, { limitMs: 5000, tooSlow: [{ id: 'no-such-problem', ms: 6000 }] }), /no-such-problem/u);
});
