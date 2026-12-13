// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Time-balanced shards for the slow Integration lane (CI-LANES4). Vitest's own sharding gives each shard the same
// number of files, ordered by a hash of the path, whatever they cost, so one shard got 48 minutes and the other 30.
// Here each file weighs its measured time on CI (tools/integration-heavy-durations.json, refreshed by
// tools/integration-heavy-durations.mjs), and the heaviest file goes first into the lightest shard. A file missing from
// the table weighs the table's median. The result depends only on the file list and the table, so every CI job computes
// the same split. Used by vitest.integration-heavy.config.ts's sequencer; tested by integration-heavy-shards.test.mjs.
import { readFileSync } from 'node:fs';

/** The measured times (ms) by repository path. */
export const DURATIONS = JSON.parse(readFileSync(new URL('./integration-heavy-durations.json', import.meta.url), 'utf8')).files;

/**
 * Splits `paths` into `count` shards by weight: heaviest first (ties by path), each into the lightest shard so far
 * (ties by lowest index). Returns the shards in order, each with its files and its total weight.
 */
export function assignShards(paths, durations, count) {
  if (!Number.isInteger(count) || count < 1) throw new Error(`shard count must be a positive integer, not ${count}`);
  const known = Object.values(durations).sort((a, b) => a - b);
  const median = known.length > 0 ? known[Math.floor((known.length - 1) / 2)] : 1;
  const weight = (path) => durations[path] ?? median;
  const order = [...new Set(paths)].sort((a, b) => weight(b) - weight(a) || (a < b ? -1 : a > b ? 1 : 0));
  const shards = Array.from({ length: count }, () => ({ files: [], weight: 0 }));
  for (const path of order) {
    let lightest = 0;
    for (let i = 1; i < count; i++) if (shards[i].weight < shards[lightest].weight) lightest = i;
    shards[lightest].files.push(path);
    shards[lightest].weight += weight(path);
  }
  return shards;
}
