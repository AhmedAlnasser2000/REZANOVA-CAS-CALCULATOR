// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';

/**
 * The MathLive freeze (AGENTS.md; user decision 2026-12-05): MathLive stays until our native editor replaces it in
 * every workspace (the Equation Phase 2 roadmap's E row), and new code uses it only through `MathEditor`. These are the
 * source files that import MathLive today. The list only shrinks: a file not on it fails the check, and so does a file
 * on it that no longer imports MathLive (remove it from the list in the same change).
 *
 * Its version is pinned exactly, and raised only where a security fix demands it (user decision 2026-12-26).
 */
const PINNED = '0.111.4';
const ALLOWED = [
  'src/app/new-equation/EquationRow.tsx',
  'src/app/new-equation/NewEquationPage.tsx',
  'src/app/new-equation/symbols.ts',
  'src/app/new-integration/NewIntegrationPage.tsx',
  'src/app/shell/notebook/canvas/NotebookRichCanvas.tsx',
  'src/app/shell/notebook/math-field/NotebookMathField.tsx',
  'src/app/shell/notebook/math-field/NotebookMathFieldController.tsx',
  'src/app/shell/notebook/math-field/notebookMathFieldContext.ts',
  'src/app/shell/notebook/publication/NotebookPrintProjection.tsx',
  'src/components/MathEditor.tsx',
  'src/components/math-editor-shortcuts.ts',
  'src/lib/display/math-static-markup-cache.ts',
  'src/lib/mathlive-ext/adapter.ts',
  'src/lib/mathlive-ext/meanings.ts',
  'src/lib/mathlive-ext/overlay/completion.ts',
  'src/lib/mathlive-ext/overlay/layer.ts',
  'src/lib/mathlive-ext/snap.ts',
  'src/lib/notebook/publication/pdf.ts',
  'src/lib/notebook/publication/web.ts',
  'src/lib/virtual-keyboard/layouts.ts',
  'src/main.tsx',
  'src/mathlive-runtime.ts',
  'src/mathlive.d.ts',
];

const ROOT = path.resolve(import.meta.dirname, '../..');
// Static and type imports, re-exports, side-effect imports and dynamic imports of `mathlive` or a path inside it.
const MATHLIVE = /(?:^|\n)\s*(?:import|export)\b[^'";]*?['"]mathlive(?:\/[^'"]*)?['"]|import\(\s*['"]mathlive(?:\/[^'"]*)?['"]\s*\)/;

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap(name => {
    const full = path.join(dir, name);
    if (statSync(full).isDirectory()) return sources(full);
    return /\.tsx?$/.test(name) && !/\.(test|spec)\.tsx?$/.test(name) ? [full] : [];
  });
}

describe('the MathLive freeze', () => {
  const importing = sources(path.join(ROOT, 'src'))
    .filter(file => MATHLIVE.test(readFileSync(file, 'utf8')))
    .map(file => path.relative(ROOT, file).split(path.sep).join('/'))
    .sort();

  it('lets no new source file import MathLive (use MathEditor)', () => {
    expect(importing.filter(file => !ALLOWED.includes(file))).toEqual([]);
  });

  it('is pinned to one version, in package.json and in what is installed', () => {
    const read = (file: string) => JSON.parse(readFileSync(path.join(ROOT, file), 'utf8'));
    expect(read('package.json').dependencies.mathlive).toBe(PINNED);
    expect(read('package-lock.json').packages['node_modules/mathlive'].version).toBe(PINNED);
    expect(read('node_modules/mathlive/package.json').version).toBe(PINNED);
  });

  it('keeps the list exact, so it only shrinks', () => {
    expect(ALLOWED.filter(file => !importing.includes(file))).toEqual([]);
  });
});
