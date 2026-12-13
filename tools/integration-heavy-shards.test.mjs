// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { describe, it } from 'node:test';
import { parseDurations } from './integration-heavy-durations.mjs';
import { DURATIONS, assignShards } from './integration-heavy-shards.mjs';
import { INTEGRATION_SLOW_TESTS } from './integration-heavy-tests.mjs';

const weightOf = (shard) => shard.weight;

describe('time-balanced shards for the slow Integration lane (CI-LANES4)', () => {
  it('puts every file in exactly one shard, the same way every time', () => {
    const paths = ['a', 'b', 'c', 'd', 'e', 'b'];
    const durations = { a: 50, b: 40, c: 30, d: 20, e: 10 };
    const first = assignShards(paths, durations, 2);
    assert.deepEqual(first, assignShards([...paths].reverse(), durations, 2));
    assert.deepEqual(first.flatMap((s) => s.files).sort(), ['a', 'b', 'c', 'd', 'e']);
    assert.deepEqual(first.map(weightOf), [80, 70]);
  });

  it('weighs a file missing from the table at the median and breaks ties by path', () => {
    const shards = assignShards(['new', 'x', 'y', 'z'], { x: 1, y: 5, z: 9 }, 2);
    assert.deepEqual(shards, [{ files: ['z', 'x'], weight: 10 }, { files: ['new', 'y'], weight: 10 }]);
  });

  it('refuses a shard count that is not a positive integer', () => {
    for (const count of [0, -1, 1.5]) assert.throws(() => assignShards(['a'], {}, count), /positive integer/u);
  });

  it('balances the measured lane without the slow cases within 10% of the mean', () => {
    const lane = Object.keys(DURATIONS).filter((path) => !INTEGRATION_SLOW_TESTS.includes(path));
    const shards = assignShards(lane, DURATIONS, 4);
    const mean = shards.reduce((sum, s) => sum + s.weight, 0) / shards.length;
    assert.ok(Math.max(...shards.map(weightOf)) <= mean * 1.1, `shards ${shards.map(weightOf).join(', ')}`);
  });

  it('reads per-file times from Vitest log lines, colors and all', () => {
    const log = [
      '2026-12-03T17:40:12.1Z  \u001b[32m✓\u001b[39m src/lib/a.test.ts (3 tests) 1200ms',
      '2026-12-03T17:41:00.0Z  ✓ src/lib/b.test.ts (5 tests | 1 skipped) 300ms',
      '2026-12-03T17:42:00.0Z  ↓ src/lib/c.test.ts (2 tests | 2 skipped)',
      'unrelated line',
    ].join('\n');
    assert.deepEqual(parseDurations([log, '  ✓ src/lib/a.test.ts (3 tests) 900ms']), { 'src/lib/a.test.ts': 1200, 'src/lib/b.test.ts': 300 });
  });

  it('keeps the committed table in the tool\'s format', () => {
    const table = JSON.parse(readFileSync(new URL('./integration-heavy-durations.json', import.meta.url), 'utf8'));
    assert.equal(table.unit, 'ms');
    assert.match(table.source, /CI run \d+/u);
    assert.ok(Object.entries(table.files).every(([path, ms]) => path.endsWith('.test.ts') && Number.isInteger(ms) && ms >= 0));
  });
});
