// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Integration PORT4 G1: TypeScript's page answers for the switch-over's parity check. Every source of PORT1's corpus
// (corpus.json), PORT2's (corpus-exponential.json) and the reading step's edge cases (corpus-page.json) is answered once
// by page-one.ts, each in its own process, four at a time; a case still running after 3 minutes (the owner's ceiling) is
// stopped and recorded as `ceiling`, never retried. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/page-cases.ts crates/rezanova-integration/tests/vectors/page.tsv
// One line per case, tab-separated: name, the source (JSON), limits (`work,allocation` or `-`), the parsed tree (JSON), the outcome, the
// stop reason (or `-`), the document (JSON), the early answer's presentation (JSON or `-`), whether presenting the
// document's primary part gives that presentation (`same`, `differs` or `-`), and TypeScript's time in milliseconds.
import { spawn } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import type { PageCase } from './page-one';

const CEILING_MS = 180_000, PARALLEL = 4;
const viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node'), runner = 'tools/integration-port/page-one.ts';
const files = ['corpus.json', 'corpus-exponential.json', 'corpus-page.json'].map(f => path.join('tools/integration-port', f));
const read = (file: string) => { const d = JSON.parse(readFileSync(file, 'utf8')) as PageCase[] | {cases: PageCase[]}; return Array.isArray(d) ? d : d.cases; };
const jobs = files.flatMap(file => read(file).map((c, i) => ({file, i, c})));
const out = process.argv[2];
if (!out) throw new Error('usage: page-cases.ts <page.tsv>');

function one(job: typeof jobs[number]): Promise<string> {
  return new Promise(resolve => {
    const child = spawn(viteNode, [runner, job.file, `${job.i}`], {stdio: ['ignore', 'pipe', 'inherit'], env: {...process.env, PORT4_PAGE_ONE: '1'}});
    let text = '';
    const timer = setTimeout(() => child.kill('SIGKILL'), CEILING_MS);
    child.stdout.on('data', d => { text += d; });
    child.on('close', () => {
      clearTimeout(timer);
      const limits = job.c.limits ? `${job.c.limits.work},${job.c.limits.allocation}` : '-';
      const line = text.trim().split('\n').pop() ?? '';
      const source = JSON.stringify(job.c.source);
      if (!line.startsWith('{')) { resolve([job.c.name, source, limits, '-', 'ceiling', 'ceiling', '-', '-', '-', `${CEILING_MS}`].join('\t')); return; }
      const r = JSON.parse(line);
      resolve([job.c.name, source, limits, JSON.stringify(r.tree), r.outcome, r.stop ?? '-', r.document, r.preview === null ? '-' : JSON.stringify(r.preview),
        r.previewFromFinal === null ? '-' : r.previewFromFinal ? 'same' : 'differs', r.ms.toFixed(3)].join('\t'));
    });
  });
}

const lines: string[] = new Array(jobs.length);
let next = 0;
async function worker() { while (next < jobs.length) { const k = next++; lines[k] = await one(jobs[k]); if (k % 25 === 0) console.error(`${k + 1}/${jobs.length}`); } }
await Promise.all(Array.from({length: PARALLEL}, worker));
writeFileSync(out, `${lines.join('\n')}\n`);
console.error(`${jobs.length} cases written to ${out}`);
