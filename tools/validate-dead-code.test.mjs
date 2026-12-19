// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { after, afterEach, describe, it } from 'node:test';

import { analyzeRepository, applyAllowList, isTestFile, readAllowList } from './dead-code-core.mjs';
import { closeTypeScript } from './typescript-native.mjs';

const roots = [];
function fixture(files) {
  const rootDir = fs.mkdtempSync(path.join(os.tmpdir(), 'rezanova-dead-code-'));
  roots.push(rootDir);
  for (const [file, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(rootDir, file)), { recursive: true });
    fs.writeFileSync(path.join(rootDir, file), text);
  }
  return rootDir;
}
afterEach(() => { while (roots.length > 0) fs.rmSync(roots.pop(), { recursive: true, force: true }); });
after(() => closeTypeScript());

const names = (entries) => entries.map((entry) => `${entry.file} ${entry.name}`).sort();

describe('dead-code check', () => {
  it('fails on a src/ file nothing reaches, and follows workers, URLs, globs, lazy imports and CSS', () => {
    const report = analyzeRepository(fixture({
      'src/main.tsx': [
        "import workerUrl from './sampler.worker.ts?worker&url';",
        "const helper = new URL('./helper.ts', import.meta.url);",
        "const pages = import.meta.glob('./pages/*.ts');",
        "const lazy = () => import('./lazy');",
        "import './main.css';",
        'console.log(workerUrl, helper, pages, lazy);',
      ].join('\n'),
      'src/main.css': "@import './theme.css';",
      'src/theme.css': 'body {}',
      'src/sampler.worker.ts': 'console.log(1);',
      'src/helper.ts': 'console.log(2);',
      'src/pages/one.ts': 'console.log(3);',
      'src/lazy.ts': 'export const value = 1;',
      'src/orphan.ts': 'export const nobody = 1;',
    }));
    assert.deepEqual(report.deadFiles, ['src/orphan.ts']);
    assert.deepEqual(report.deadExports, []);
  });

  it('fails on an export nothing imports and its own file does not use; recursion alone is no use', () => {
    const report = analyzeRepository(fixture({
      'src/main.tsx': "import { used } from './lib';\nconsole.log(used());",
      'src/lib.ts': [
        'export function used() { return helperUsedHere(); }',
        'export function helperUsedHere() { return 1; }',
        'export function dead() { return 2; }',
        'export function recursive(n: number): number { return n > 0 ? recursive(n - 1) : 0; }',
        'export type DeadType = string;',
        'const listed = 3;',
        'const listedAndUsed = 4;',
        'console.log(listedAndUsed);',
        'export { listed, listedAndUsed };',
      ].join('\n'),
    }));
    assert.deepEqual(names(report.deadExports), ['src/lib.ts DeadType', 'src/lib.ts dead', 'src/lib.ts listed', 'src/lib.ts recursive']);
  });

  it('reports test-only code and unused re-exports without failing on them, and forwards export *', () => {
    const report = analyzeRepository(fixture({
      'src/main.tsx': "import { fromBarrel } from './barrel';\nconsole.log(fromBarrel);",
      'src/barrel.ts': "export * from './impl';\nexport { unusedHere } from './other';",
      'src/impl.ts': 'export const fromBarrel = 1;\nexport const notAsked = 2;',
      'src/other.ts': 'export const unusedHere = 1;',
      'src/staged.ts': 'export const stagedBackend = 1;',
      'src/staged.test.ts': "import { stagedBackend } from './staged';\nconsole.log(stagedBackend);",
      'src/partly.ts': 'export const appUses = 1;\nexport const onlyTests = 2;',
      'src/partly.test.ts': "import { onlyTests } from './partly';\nconsole.log(onlyTests);",
      'src/app-uses.ts': "import { appUses } from './partly';\nconsole.log(appUses);",
      'tools/report.mjs': "import '../src/app-uses.ts';",
    }));
    assert.deepEqual(report.deadFiles, []);
    assert.deepEqual(names(report.deadExports), ['src/impl.ts notAsked', 'src/other.ts unusedHere']);
    assert.deepEqual(names(report.unusedReexports), ['src/barrel.ts unusedHere']);
    assert.deepEqual(report.testOnlyFiles, ['src/app-uses.ts', 'src/partly.ts', 'src/staged.ts']);
    assert.ok(names(report.testOnly).includes('src/staged.ts stagedBackend'));
    assert.ok(names(report.testOnly).includes('src/partly.ts onlyTests'));
  });

  it('applies the allow-list, and fails on an entry that matches nothing or has no reason', () => {
    const rootDir = fixture({
      'src/main.tsx': "import { kept } from './lib';\nconsole.log(kept);",
      'src/lib.ts': 'export const kept = 1;\nexport const unwired = 2;',
      'src/unwired-panel.tsx': 'export function UnwiredPanel() { return null; }',
      'tools/allow.json': JSON.stringify([
        { path: 'src/unwired-panel.tsx', reason: 'kept for a rebuild' },
        { path: 'src/lib.ts', name: 'unwired', reason: 'kept for a rebuild' },
        { path: 'src/gone.ts', reason: 'was removed' },
      ]),
      'tools/bad.json': JSON.stringify([{ path: 'src/lib.ts' }]),
    });
    const report = analyzeRepository(rootDir);
    assert.deepEqual(report.deadFiles, ['src/unwired-panel.tsx']);
    const result = applyAllowList(report, readAllowList(path.join(rootDir, 'tools/allow.json')));
    assert.equal(result.ok, false);
    assert.deepEqual(result.errors, ['allow-list entry matches nothing (remove it): src/gone.ts']);
    assert.throws(() => readAllowList(path.join(rootDir, 'tools/bad.json')), /a path and a reason/u);
  });

  it('treats tests, browser tests and test support as never checked', () => {
    for (const file of ['src/a.test.ts', 'src/b.spec.tsx', 'e2e/c.ts', 'src/lib/test-utils/d.ts', 'src/lib/__golden__/e.ts']) assert.ok(isTestFile(file), file);
    for (const file of ['src/main.tsx', 'src/lib/testing-panel.ts', 'src/lib/notebook/model.ts']) assert.ok(!isTestFile(file), file);
  });
});
