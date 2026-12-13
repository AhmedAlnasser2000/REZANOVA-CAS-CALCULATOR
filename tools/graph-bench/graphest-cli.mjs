#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Graphest, measured through its command-line renderer (GRAPH-E0). Graphest has
// no sliders, so each slider scenario is drawn as a still graph with a = 1 and
// timed to its finished picture; a second run with a short time limit saves
// what an unfinished picture looks like. Compare with the Calcwiz `static`
// suite of run.mjs. Non-gating, run by hand.
//
//   node tools/graph-bench/graphest-cli.mjs --graph playground/sources/mirrors/graphest/target/release/graph
//
// Options: --repeat <n> (default 5), --out <dir>, --cases id,id (scenario ids),
//          --bounds xmin,xmax,ymin,ymax and --size width,height (defaults: the
//          Calcwiz viewport of the slider suite), --unfinished-ms <n> (the
//          short limit, default 100).
import { spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { GRAPH_BENCH_SLIDER_SCENARIOS } from './cases.mjs';
import { aggregateRuns, markdownTable } from './summary.mjs';

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : fallback;
};
const graph = option('--graph', null);
if (!graph) throw new Error('Name the Graphest renderer with --graph <path to its graph program>');
const repeat = Math.max(1, Number(option('--repeat', '5')));
const outDir = path.resolve(option('--out', '.task_tmp/graph-bench/graphest'));
const bounds = option('--bounds', '-10.187919463087248,10.187919463087248,-6,6').split(',');
const size = option('--size', '1012,596').split(',');
const unfinishedMs = option('--unfinished-ms', '100');
const wanted = option('--cases', '')?.split(',').filter(Boolean) ?? [];
const scenarios = GRAPH_BENCH_SLIDER_SCENARIOS.filter((scenario) => wanted.length === 0 || wanted.includes(scenario.id));

await fs.mkdir(outDir, { recursive: true });
const draw = (relation, output, extra) => {
  const began = performance.now();
  // The relation follows `--`, so one that begins with a minus sign is not read as an option.
  const result = spawnSync(graph, ['--bounds', ...bounds, '--size', ...size, '--output', output, ...extra, '--', relation], { encoding: 'utf8' });
  return { ms: performance.now() - began, status: result.status, stderr: result.stderr?.trim().split('\n').at(-1) ?? '' };
};
const results = [];
for (const scenario of scenarios) {
  const id = `static-${scenario.id}`;
  if (!scenario.graphest) { results.push({ case: id, error: 'Graphest cannot draw this scenario' }); continue; }
  for (let iteration = 1; iteration <= repeat; iteration += 1) {
    const run = draw(scenario.graphest, path.join(outDir, `graphest-${scenario.id}.png`), ['--output-once']);
    results.push(run.status === 0 ? { case: id, iteration, finishedMs: Number(run.ms.toFixed(1)) }
      : { case: id, iteration, error: `exit ${run.status}: ${run.stderr}` });
  }
  // What the picture looks like when the work is cut short.
  draw(scenario.graphest, path.join(outDir, `graphest-${scenario.id}-unfinished.png`), ['--output-once', '--timeout', unfinishedMs]);
  process.stderr.write(`[graph-bench] graphest ${id} done\n`);
}
const table = markdownTable(aggregateRuns(results), [{ key: 'finishedMs', title: 'Finished picture (ms)' }]);
const heading = `Graphest command-line renderer, ${size.join(' by ')} pixels, ${repeat} repeat(s); the time includes starting the program`;
await fs.writeFile(path.join(outDir, 'graphest-report.json'), `${JSON.stringify({ graph, bounds, size, repeat, capturedAt: new Date().toISOString(), results }, null, 2)}\n`);
await fs.writeFile(path.join(outDir, 'graphest-summary.md'), `${heading}\n\n${table}\n`);
process.stdout.write(`${heading}\n\n${table}\n`);
