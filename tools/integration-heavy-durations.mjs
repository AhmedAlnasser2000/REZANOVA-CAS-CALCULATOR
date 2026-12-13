#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Refreshes tools/integration-heavy-durations.json (CI-LANES4): each slow-lane test file's time on CI, which the
// time-balanced sharder (tools/integration-heavy-shards.mjs) uses to split the lane. It reads saved CI job logs, every
// shard of one run, and takes Vitest's per-file lines (`✓ path (n tests) 1234ms`). Usage:
//   gh api repos/<owner>/<repo>/actions/jobs/<job id>/logs > shard-1.log   (once per shard)
//   node tools/integration-heavy-durations.mjs --source "CI run <id>, <date>" shard-1.log shard-2.log …
// Refresh it when the lane's files or speeds change noticeably; a file missing from the table weighs the median.
import { readFileSync, writeFileSync } from 'node:fs';

const OUT = new URL('./integration-heavy-durations.json', import.meta.url);
const LINE = /[✓×] (src\/\S+\.test\.ts) \(\d+ tests?[^)]*\) (\d+)ms/u;

/** Per-file times (ms) from Vitest log text; a file seen twice keeps its longest time. */
export function parseDurations(texts) {
  const files = {};
  for (const text of texts) {
    // The logs carry ANSI color codes.
    for (const line of text.replace(/\u001b\[[0-9;]*m/gu, '').split('\n')) {
      const match = LINE.exec(line);
      if (match) files[match[1]] = Math.max(files[match[1]] ?? 0, Number(match[2]));
    }
  }
  return Object.fromEntries(Object.entries(files).sort(([a], [b]) => (a < b ? -1 : 1)));
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const args = process.argv.slice(2);
  const at = args.indexOf('--source');
  const source = at >= 0 ? args.splice(at, 2)[1] : undefined;
  if (!source || args.length === 0) throw new Error('usage: integration-heavy-durations.mjs --source "<run and date>" <log>…');
  const files = parseDurations(args.map((file) => readFileSync(file, 'utf8')));
  writeFileSync(OUT, `${JSON.stringify({ source, unit: 'ms', files }, null, 1)}\n`);
  console.log(`${Object.keys(files).length} files written to tools/integration-heavy-durations.json`);
}
