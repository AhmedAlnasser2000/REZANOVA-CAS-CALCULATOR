import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import {
  DORMANT_STARTUP_MODULES,
  checkStartupClosure,
  collectStartupClosure,
  formatStartupClosureReport,
} from './startup-closure-core.mjs';

function fixture(files) {
  const rootDir = fs.mkdtempSync(path.join(os.tmpdir(), 'startup-closure-'));
  for (const [file, text] of Object.entries(files)) {
    const absolute = path.join(rootDir, file);
    fs.mkdirSync(path.dirname(absolute), { recursive: true });
    fs.writeFileSync(absolute, text);
  }
  return rootDir;
}

test('follows static value imports and re-exports, with extension and index resolution', () => {
  const rootDir = fixture({
    'src/main.tsx': "import App from './App';\nimport './side-effect';\n",
    'src/App.tsx': "export { helper } from './lib';\nimport {\n  a,\n  b,\n} from './multi';\n",
    'src/side-effect.ts': '',
    'src/lib/index.ts': 'export const helper = 1;\n',
    'src/multi.ts': 'export const a = 1; export const b = 2;\n',
  });
  const closure = collectStartupClosure({ rootDir });
  assert.deepEqual(
    [...closure.keys()].sort(),
    ['src/App.tsx', 'src/lib/index.ts', 'src/main.tsx', 'src/multi.ts', 'src/side-effect.ts'],
  );
});

test('does not follow type-only imports, dynamic imports or package imports', () => {
  const rootDir = fixture({
    'src/main.tsx': [
      "import type { Shape } from './types-only';",
      "export type { Other } from './types-export';",
      "const Lazy = () => import('./lazy');",
      "import React from 'react';",
      '// import { commented } from "./commented";',
    ].join('\n'),
    'src/types-only.ts': 'export type Shape = 1;\n',
    'src/types-export.ts': 'export type Other = 1;\n',
    'src/lazy.ts': 'export default 1;\n',
    'src/commented.ts': 'export const commented = 1;\n',
  });
  assert.deepEqual([...collectStartupClosure({ rootDir }).keys()], ['src/main.tsx']);
});

test('counts an import whose specifiers are all type-qualified, as verbatimModuleSyntax keeps it', () => {
  const rootDir = fixture({
    'src/main.tsx': "import { type Shape } from './kept';\n",
    'src/kept.ts': 'export type Shape = 1;\n',
  });
  assert.ok(collectStartupClosure({ rootDir }).has('src/kept.ts'));
});

test('reports a dormant module with its import chain', () => {
  const rootDir = fixture({
    'src/main.tsx': "import './AppMain';\n",
    'src/AppMain.tsx': "import { useCalculusRuntime } from './app/runtime/useCalculusRuntime';\n",
    'src/app/runtime/useCalculusRuntime.ts': 'export function useCalculusRuntime() {}\n',
  });
  const result = checkStartupClosure({ rootDir, forbidden: ['src/app/runtime/useCalculusRuntime.ts'] });
  assert.equal(result.ok, false);
  assert.deepEqual(result.violations, [{
    file: 'src/app/runtime/useCalculusRuntime.ts',
    chain: ['src/main.tsx', 'src/AppMain.tsx', 'src/app/runtime/useCalculusRuntime.ts'],
  }]);
  assert.match(formatStartupClosureReport(result), /src\/main\.tsx -> src\/AppMain\.tsx -> src\/app\/runtime\/useCalculusRuntime\.ts/);
});

test('passes when the dormant module is only reachable through a dynamic import', () => {
  const rootDir = fixture({
    'src/main.tsx': "const load = () => import('./app/runtime/useCalculusRuntime');\n",
    'src/app/runtime/useCalculusRuntime.ts': 'export function useCalculusRuntime() {}\n',
  });
  assert.equal(checkStartupClosure({ rootDir, forbidden: ['src/app/runtime/useCalculusRuntime.ts'] }).ok, true);
});

test('fails when a listed dormant module no longer exists, so the list cannot rot', () => {
  const rootDir = fixture({ 'src/main.tsx': '' });
  const result = checkStartupClosure({ rootDir, forbidden: ['src/gone.ts'] });
  assert.equal(result.ok, false);
  assert.deepEqual(result.missing, ['src/gone.ts']);
});

test('the repository startup closure holds none of the dormant modules', () => {
  const result = checkStartupClosure({ rootDir: process.cwd() });
  assert.equal(result.ok, true, formatStartupClosureReport(result));
  assert.ok(DORMANT_STARTUP_MODULES.length > 0);
});
