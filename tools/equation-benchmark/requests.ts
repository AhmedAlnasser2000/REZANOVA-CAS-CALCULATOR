// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * W1b: writes or checks benchmarks/equation/requests.jsonl (the reading is in reading.ts).
 *
 *   vite-node tools/equation-benchmark/requests.ts           writes the file
 *   vite-node tools/equation-benchmark/requests.ts --check   fails if the stored requests differ from today's reading
 *
 * With --suite, the same for W2e's stress suite (benchmarks/equation/w2e-stress.jsonl and its requests file).
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { readCases, readRequests, REQUESTS, STRESS, STRESS_REQUESTS, withoutBuild, type StoredRequest } from './reading';

const suite = process.argv.includes('--suite');
const REQUESTS_FILE = suite ? STRESS_REQUESTS : REQUESTS;
const fresh = await readRequests(readCases(suite ? STRESS : undefined));
if (process.argv.includes('--check')) {
  const stored = readFileSync(REQUESTS_FILE, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l) as StoredRequest);
  const differ = fresh.filter((s, i) => !stored[i] || withoutBuild(s) !== withoutBuild(stored[i])).map(s => s.id);
  if (stored.length !== fresh.length || differ.length) {
    process.stderr.write(`benchmark requests differ from today's reading (${stored.length} stored, ${fresh.length} read): ${differ.slice(0, 10).join(', ')}\n`);
    process.exit(1);
  }
  process.stdout.write(`benchmark requests: ${fresh.length} cases read as stored\n`);
} else {
  writeFileSync(REQUESTS_FILE, fresh.map(s => JSON.stringify(s)).join('\n') + '\n');
  const refused = fresh.filter(s => 'refused' in s).map(s => s.id);
  process.stdout.write(`benchmark requests: ${fresh.length} cases written${refused.length ? `; refused by the page: ${refused.join(', ')}` : ''}\n`);
}
