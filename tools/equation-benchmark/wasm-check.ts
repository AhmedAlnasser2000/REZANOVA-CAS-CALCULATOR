// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * W1b: the benchmark in both WebAssembly builds (docs/architecture/equation/w1-spec.md §4).
 *
 *   node tools/build-equation-wasm.mjs && vite-node tools/equation-benchmark/wasm-check.ts
 *
 * Every stored request that is not parked or refused is answered by the plain and the SIMD Equation modules, through
 * the shared loader's host as the app runs them, and graded as crates/rezanova-equation/tests/benchmark.rs grades it
 * natively; every grade and rung must equal the pinned ones (benchmarks/equation/grades.tsv), which the native test
 * holds too.
 */
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { EngineHost } from '../../src/lib/wasm-engine/host';
import { PAGE_BYTES, importedMemoryMinimum } from '../../src/lib/wasm-engine/module';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../../src/lib/wasm-engine/equation';
import { engineResponse } from '../../src/lib/new-equation/engine';
import type { EquationRequest } from '../../src/lib/new-equation/types';
import { CASES, REQUESTS } from './reading';

const GRADES = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../benchmarks/equation/grades.tsv');

type Json = Record<string, unknown>;
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const BUILDS = {
  plain: path.join(root, 'src/lib/new-equation/generated/rezanova-equation.wasm'),
  simd: path.join(root, 'src/lib/new-equation/generated/rezanova-equation-simd.wasm'),
};

/** The rung of a document on the outcome ladder, as benchmark.rs reads it. */
export function rung(document: Json): number {
  const primary = document.primary as Json | undefined;
  if (primary) {
    const kind = (primary.outcome as Json | undefined)?.kind;
    if (kind === 'empty') return 2;
    if (kind === 'undecided' || kind === 'unsupported' || kind === 'incomplete' || kind === 'stopped') return 5;
    if (kind !== 'solved') return 6;
    let r = 1;
    for (const root of (primary.roots as Json[] | undefined) ?? []) {
      const k = String(root.kind ?? '');
      const here = k.startsWith('isolated-') ? 4 : k === 'indexed-real-root' ? 3
        : (k === 'real-algebraic' || k === 'complex-algebraic') && root.form === undefined ? 3 : 1;
      r = Math.max(r, here);
    }
    return r;
  }
  const title = document.title, error = document.error;
  return ['Stopped', 'Solved, but too large to show', 'Check the rows'].includes(String(title)) || error === 'No answer (stopped).' ? 5 : 6;
}

const list = (v: unknown) => (Array.isArray(v) ? v.map(String) : []);
/** A case's grade from the rung and the page's text, as benchmark.rs grades it. */
export function grade(c: Json, got: number, text: string): string {
  const reference = Number(c.rung ?? 1);
  if (got === 6) return 'fail';
  if (got === 5) return reference === 5 ? 'pass' : 'gap';
  if (list(c.wrong).includes(text)) return 'fail';
  const exact = c.expected === text || list(c.alternatives).includes(text);
  if (exact && got === reference) return 'pass';
  if (list(c.weaker).includes(text)) return 'weaker form';
  return 'review';
}
const cases = new Map(readFileSync(CASES, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l) as Json).map(c => [String(c.id), c]));
const pinned = new Map(readFileSync(GRADES, 'utf8').split('\n').filter(Boolean).map(l => l.split('\t')).map(([id, g, r]) => [id, `${g}\t${r}`]));
const requests = readFileSync(REQUESTS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l) as { id: string; request?: EquationRequest });

let failed = false;
for (const [build, file] of Object.entries(BUILDS)) {
  const bytes = new Uint8Array(readFileSync(file));
  const pages = importedMemoryMinimum(bytes);
  if (pages === undefined) throw new Error(`${build}: the module must import its memory`);
  const module = new WebAssembly.Module(bytes);
  const differ: string[] = [];
  let checked = 0;
  for (const { id, request } of requests) {
    const c = cases.get(id)!;
    // Parked cases never run; weekly-lane cases (over 10 s natively) run only when REZANOVA_BENCHMARK_WEEKLY is set.
    if (!request || c.parked !== undefined || (c.lane === 'weekly' && !process.env.REZANOVA_BENCHMARK_WEEKLY)) continue;
    const host = new EngineHost(module, pages, EQUATION_MEMORY_MAXIMUM_BYTES / PAGE_BYTES, EQUATION_EXPORT_PREFIX, EQUATION_CALLABLE);
    const response = engineResponse(host.call('solve', JSON.stringify(request)), request, 0);
    if (response === 'stopped') throw new Error(`${build} ${id}: stopped`);
    const document = response.document as unknown as Json;
    const text = response.presentations?.exact?.plainText ?? String(document.error ?? '');
    const got = rung(document);
    if (pinned.get(id) !== `${grade(c, got, text)}\t${got}`) differ.push(id);
    checked++;
  }
  process.stdout.write(`${build}: ${checked} cases, ${differ.length} differ from the pinned grades${differ.length ? `: ${differ.slice(0, 8).join(', ')}` : ''}\n`);
  failed ||= differ.length > 0;
}
if (failed) process.exit(1);
