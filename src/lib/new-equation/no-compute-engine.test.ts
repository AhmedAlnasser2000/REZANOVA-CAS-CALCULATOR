// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';

/**
 * Compute Engine is out of Equation's input (language spec decision 2026-12-01; W0B-1 WIRING1 part 1a): the rows are
 * read by the input binder. Its old reader survives only as test and tool code (`testing/`). This walks the static and
 * dynamic imports (and worker URLs) from each entry and fails if either is reachable. The page itself still reaches
 * Compute Engine through the shared math display (answers are rendered by MathStatic), which is not input.
 */
const ROOT = path.resolve(import.meta.dirname, '../../..');
const SPEC = /(?:^|\n)\s*(?:import|export)\s+(?!type\b)(?:[^'";]*?\sfrom\s+)?['"]([^'"]+)['"]|import\(\s*['"]([^'"]+)['"]\s*\)|new URL\(\s*['"]([^'"]+)['"]\s*,\s*import\.meta\.url/g;

function resolve(from: string, spec: string): string | undefined {
  const base = path.resolve(path.dirname(from), spec.replace(/\?[a-z]+$/, ''));
  for (const candidate of [base, `${base}.ts`, `${base}.tsx`, path.join(base, 'index.ts')]) {
    if (existsSync(candidate) && !candidate.endsWith('/')) try { readFileSync(candidate, 'utf8'); return candidate; } catch { /* a directory */ }
  }
  return undefined;
}

/** Every file and package reachable from `entry`. */
function reach(entry: string): { files: Set<string>; packages: Set<string> } {
  const files = new Set<string>(), packages = new Set<string>(), pending = [path.join(ROOT, entry)];
  while (pending.length) {
    const file = pending.pop() as string;
    if (files.has(file)) continue;
    files.add(file);
    if (!/\.tsx?$/.test(file)) continue;
    const text = readFileSync(file, 'utf8');
    for (const m of text.matchAll(SPEC)) {
      const spec = m[1] ?? m[2] ?? m[3];
      if (spec.startsWith('.')) { const next = resolve(file, spec); if (next) pending.push(next); }
      else packages.add(spec.startsWith('@') ? spec.split('/').slice(0, 2).join('/') : spec.split('/')[0]);
    }
  }
  return { files, packages };
}

const testingCode = (files: Set<string>) => [...files].filter(f => f.includes(`${path.sep}new-equation${path.sep}testing${path.sep}`)).map(f => path.relative(ROOT, f));

describe('Compute Engine stays out of Equation input', () => {
  for (const entry of ['src/lib/new-equation/problem.worker.ts', 'src/lib/new-equation/engine-pool.ts', 'src/app/runtime/useNewEquationRuntime.ts']) {
    it(`${entry} reaches neither Compute Engine nor the test-only reader`, () => {
      const { files, packages } = reach(entry);
      expect(files.size).toBeGreaterThan(3);
      expect([...packages].filter(p => p === '@cortex-js/compute-engine')).toEqual([]);
      expect(testingCode(files)).toEqual([]);
    });
  }

  it('the page never reaches the test-only reader', () => {
    expect(testingCode(reach('src/app/new-equation/NewEquationPage.tsx').files)).toEqual([]);
  });

  it('the walk finds what it should (the test-only reader does reach Compute Engine)', () => {
    expect(reach('src/lib/new-equation/testing/latex-rows.ts').packages.has('@cortex-js/compute-engine')).toBe(true);
  });
});
