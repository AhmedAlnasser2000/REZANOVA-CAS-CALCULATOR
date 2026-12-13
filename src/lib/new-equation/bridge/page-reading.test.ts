// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, it } from 'vitest';
import type { RowInput } from '../../input-language/contract';
import { nodeBinder } from '../../input-language/binder-node';
import { problemRecord } from '../problem-record';
import { DEFAULT_EQUATION_LIMITS, type EquationRequest } from '../types';
import { lowerProblem } from './index';
import { automaticTargets } from './lower';

/**
 * The page's reading of the corpus, pinned (W0C-2 PARITY1; docs/architecture/equation/w0c2-parity1-spec.md §3). Before
 * the TypeScript engine was retired, every corpus row was read as the page reads it (the binder, this bridge and the
 * problem record) and both engines answered those requests byte for byte; they are the `page/…` vectors in
 * crates/rezanova-equation/tests/vectors/responses.tsv, which Rust replays in every lane. This test reads the corpus
 * again and requires the very same requests, so a change in reading is never silent: it replaces seam 1's comparison
 * with the Compute Engine reading, which needed the TypeScript engine's readers. The input module's build identity
 * (`problem.binder.build`) is left out: it changes with every build of the module, not with the reading.
 */
type Case = { id: string; latex: string; targets?: string[]; domains?: ('real' | 'complex')[] };
const root = path.resolve(import.meta.dirname, '../../../..');
/** The 66 runs parked when the `page/…` vectors were recorded (left out of them, W0C-2 PARITY1 §3). */
const PARKED = [
  'E7/complex', 'L57/complex', 'L60/real', 'L62/real', 'L62/complex', 'L76/real', 'L318/real', 'L430/real',
  'L430/complex', 'L473/real', 'L474/real', 'L587/real', 'L587/complex', 'L589/real', 'L589/complex', 'L602/real',
  'L602/complex', 'L605/real', 'L605/complex', 'L623/real', 'L646/real', 'L646/complex', 'L651/real', 'L651/complex',
  'L663/real', 'L663/complex', 'L669/real', 'L669/complex', 'L683/real', 'L685/real', 'L762/real', 'L762/complex',
  'L771/real', 'L771/complex', 'L805/real', 'L805/complex', 'L851/real', 'L851/complex', 'L857/complex',
  'L859/complex', 'L877/real', 'L877/complex', 'L904/real', 'L904/complex', 'L927/complex', 'L966/complex',
  'L1008/real', 'L1122/real', 'L1156/complex', 'L1176/real', 'L1180/complex', 'L1309/real', 'L1309/complex',
  'L1313/real', 'L1353/complex', 'L1432/complex', 'L1454/real', 'L1467/real', 'L1472/real', 'L1475/real',
  'L1476/real', 'L1477/complex', 'L1478/real', 'L1479/real', 'L1533/real', 'L1533/complex',
];

it('reads every corpus row into the requests both engines answered alike', async () => {
  const recorded = new Map<string, EquationRequest>();
  for (const line of readFileSync(path.join(root, 'crates/rezanova-equation/tests/vectors/responses.tsv'), 'utf8').split('\n')) {
    if (!line.startsWith('page/')) continue;
    const [name, , input] = line.split('\t');
    recorded.set(name, (JSON.parse(input) as { request: EquationRequest }).request);
  }
  const slow = new Set(PARKED);
  const cases = (JSON.parse(readFileSync(path.join(root, 'tools/equation-parity/corpus.json'), 'utf8')) as { cases: Case[] }).cases;
  const binder = await nodeBinder();
  const withoutBuild = (r: EquationRequest) =>
    JSON.stringify({ ...r, problem: r.problem && { ...r.problem, binder: { ...r.problem.binder, build: undefined } } });
  let read = 0, blocked = 0;
  const differ: string[] = [];
  for (const c of cases) {
    const rows: RowInput[] = [{ math: c.latex }];
    const bound = binder.bind(rows);
    const lowered = lowerProblem(bound);
    if (bound.blocked || lowered.refusals.length) { blocked++; continue; }
    const targets = c.targets ?? automaticTargets(lowered);
    for (const domain of ['real', 'complex'] as const) {
      if (c.domains && !c.domains.includes(domain)) continue;
      if (slow.has(`${c.id}/${domain}`)) continue;
      const name = `page/${c.id}/${domain}`;
      const limits = { ...DEFAULT_EQUATION_LIMITS };
      const request: EquationRequest = { rows: [...lowered.rows], input: rows, targets, domain, limits, digits: 6, problem: problemRecord(bound, rows, c.targets ?? null, limits, binder.build) };
      const pinned = recorded.get(name);
      if (!pinned || withoutBuild(pinned) !== withoutBuild(request)) differ.push(name);
      read++;
    }
  }
  expect(differ.slice(0, 5)).toEqual([]);
  expect({ read, blocked }).toEqual({ read: 2764, blocked: 125 });
  expect(recorded.size).toBe(read);
}, 120_000);
