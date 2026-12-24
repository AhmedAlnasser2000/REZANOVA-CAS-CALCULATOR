// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { loadProblems, verdict } from './core-bench-core.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const five = (r) => [r, r, r, r, r];
const row = (over) => ({ group: 'g', id: 'p', baseMs: 5, ratios: five(1), same: true, ...over });

test('a problem that looks slower runs again, and fails only if it is still slower', () => {
  const first = verdict([row({ ratios: five(0.97) })]);
  assert.deepEqual(first.rerun, ['p']);
  assert.deepEqual(first.failures, []);
  const second = five(0.97).concat(five(0.97));
  assert.deepEqual(verdict([row({ ratios: five(0.97), second })]).failures, [{ group: 'g', id: 'p', why: 'slower', ratio: 0.97 }]);
  const cleared = verdict([row({ ratios: five(0.9), second: five(1.01) })]);
  assert.deepEqual([cleared.rerun, cleared.failures], [[], []]);
  assert.equal(cleared.groups[0].mean, 1.01, 'the second pass replaces the first');
});

test('one odd round does not make a problem slower', () => {
  assert.deepEqual(verdict([row({ ratios: [0.5, 1, 1.01, 1, 0.99] })]).rerun, []);
});

test('a problem under a millisecond counts in its group only', () => {
  const v = verdict([row({ id: 'tiny', baseMs: 0.4, ratios: five(0.97) }), ...[1, 2, 3, 4].map((i) => row({ id: `p${i}`, ratios: five(1.01) }))]);
  assert.deepEqual([v.rerun, v.failures], [[], []]);
});

test('a group whose geometric mean is below 0.99 fails', () => {
  const v = verdict([row({ id: 'a', ratios: five(0.985) }), row({ id: 'b', ratios: five(0.985) }), row({ group: 'h', id: 'c' })]);
  assert.deepEqual(v.failures, [{ group: 'g', id: null, why: 'group slower', ratio: 0.985 }]);
  assert.deepEqual(v.groups.map((g) => [g.group, g.problems]), [['g', 2], ['h', 1]]);
});

test('an answer that differs fails, however fast it is', () => {
  const v = verdict([row({ ratios: five(2), same: false })]);
  assert.deepEqual(v.failures, [{ group: 'g', id: 'p', why: 'the answers differ', ratio: 2 }]);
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
