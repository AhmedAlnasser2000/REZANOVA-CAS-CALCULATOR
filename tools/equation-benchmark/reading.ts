// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * W1b: the benchmark's requests, read as the Equation page reads them (docs/architecture/equation/w1-spec.md §4).
 *
 * Every case in benchmarks/equation/cases.jsonl is read by the input binder, the bridge and the problem record, exactly
 * as src/lib/new-equation/bridge/page-reading.test.ts reads the corpus, with the page's default limits. The requests
 * are stored in benchmarks/equation/requests.jsonl, one line per case: `{"id", "request"}`, or `{"id", "refused"}` when
 * the page would not send the problem. The native harness (crates/rezanova-equation/tests/benchmark.rs) answers them.
 *
 * The command line is tools/equation-benchmark/requests.ts; the drift test is benchmark-reading.test.ts.
 *
 * The input module's build identity (`problem.binder.build`) is stored but never compared: it changes with every build
 * of the module, not with the reading.
 */
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { RowInput } from '../../src/lib/input-language/contract';
import { nodeBinder } from '../../src/lib/input-language/binder-node';
import { lowerProblem } from '../../src/lib/new-equation/bridge/index';
import { automaticTargets } from '../../src/lib/new-equation/bridge/lower';
import { problemRecord } from '../../src/lib/new-equation/problem-record';
import { DEFAULT_EQUATION_LIMITS, type EquationRequest } from '../../src/lib/new-equation/types';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
export const CASES = path.join(root, 'benchmarks/equation/cases.jsonl');
export const REQUESTS = path.join(root, 'benchmarks/equation/requests.jsonl');
/** W2e's stress suite (w2-spec.md §8.2): measured by Gate 0, in no graded lane until the build (decision 62). */
export const STRESS = path.join(root, 'benchmarks/equation/w2e-stress.jsonl');
export const STRESS_REQUESTS = path.join(root, 'benchmarks/equation/w2e-stress-requests.jsonl');

export interface BenchmarkCase { id: string; rows: string[]; domain: 'real' | 'complex'; targets?: string[] }
export type StoredRequest = { id: string; request: EquationRequest } | { id: string; refused: string[] };

export const readCases = (file = CASES): BenchmarkCase[] =>
  readFileSync(file, 'utf8').split('\n').filter(Boolean).map(line => JSON.parse(line) as BenchmarkCase);

/** Every case read as the page reads it. */
export async function readRequests(cases: BenchmarkCase[]): Promise<StoredRequest[]> {
  const binder = await nodeBinder();
  return cases.map((c): StoredRequest => {
    const rows: RowInput[] = c.rows.map(math => ({ math }));
    const bound = binder.bind(rows);
    const lowered = lowerProblem(bound);
    if (bound.blocked || lowered.refusals.length) {
      const errors = bound.diagnostics.filter(d => d.level === 'error').map(d => `${d.rule}: ${d.message}`);
      return { id: c.id, refused: [...errors, ...lowered.refusals.map(r => r.message)] };
    }
    const targets = c.targets ?? automaticTargets(lowered);
    const limits = { ...DEFAULT_EQUATION_LIMITS };
    const request: EquationRequest = {
      rows: [...lowered.rows], input: rows, targets, domain: c.domain, limits, digits: 6,
      problem: problemRecord(bound, rows, c.targets ?? null, limits, binder.build),
    };
    return { id: c.id, request };
  });
}

/** A stored line without the input module's build identity (it sits at `problem.binder.build`). */
export const withoutBuild = (s: StoredRequest): string =>
  'request' in s
    ? JSON.stringify({ ...s, request: { ...s.request, problem: s.request.problem && { ...s.request.problem, binder: { ...s.request.problem.binder, build: undefined } } } })
    : JSON.stringify(s);
