// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import {
  checkTokens, countValueColours, countValuePaint, lowerBaseline, scanCss, scanScript, scriptStrings, validate, writeBaseline,
} from './colour-literals-core.mjs';

function fixture(files) {
  const root = mkdtempSync(path.join(tmpdir(), 'calcwiz-colours-'));
  mkdirSync(path.join(root, 'tools'));
  for (const [p, text] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(root, p)), { recursive: true });
    writeFileSync(path.join(root, p), text);
  }
  return root;
}

test('counts raw colours in CSS values', () => {
  assert.equal(countValueColours('#fff', 'color'), 1);
  assert.equal(countValueColours('#a1b2c3d4 #abcd', 'background'), 2);
  assert.equal(countValueColours('rgba(0, 0, 0, 0.4)', 'color'), 1);
  assert.equal(countValueColours('hsl(10 20% 30%) oklch(50% 0.1 120) color(srgb 1 0 0)', 'color'), 3);
  assert.equal(countValueColours('1px solid red', 'border'), 1);
  assert.equal(countValueColours('white', 'color'), 1);
  assert.equal(countValueColours('red', 'grid-area'), 0, 'a name in a non-colour property is not a colour');
  assert.equal(countValueColours('transparent', 'background'), 0);
  assert.equal(countValueColours('currentColor', 'border-color'), 0);
  assert.equal(countValueColours('var(--surface-panel)', 'background'), 0);
  assert.equal(countValueColours('color-mix(in srgb, var(--ink-primary) 20%, transparent)', 'color'), 0);
  assert.equal(countValueColours("url(\"data:image/svg+xml,<svg stroke='%23e03131'/>\")", 'background'), 1);
  assert.equal(countValueColours('url(#gradient)', 'fill'), 0, 'an anchor is not a colour');
  assert.equal(countValueColours("'Inter', system-ui", 'font-family'), 0);
});

test('counts gradients, shadows and blurs that are not tokens', () => {
  assert.equal(countValuePaint('linear-gradient(180deg, var(--a), var(--b))', 'background'), 1);
  assert.equal(countValuePaint('radial-gradient(circle, red, blue), repeating-linear-gradient(red, blue)', 'background'), 2);
  assert.equal(countValuePaint('0 1px 2px rgba(0, 0, 0, 0.2)', 'box-shadow'), 1);
  assert.equal(countValuePaint('var(--shadow-panel)', 'box-shadow'), 0);
  assert.equal(countValuePaint('none', 'box-shadow'), 0);
  assert.equal(countValuePaint('blur(12px)', 'backdrop-filter'), 1);
  assert.equal(countValuePaint('var(--backdrop-popover)', 'backdrop-filter'), 0);
  assert.equal(countValuePaint('grayscale(1)', 'filter'), 0);
});

test('scans a stylesheet and the strings of a script', () => {
  assert.deepEqual(scanCss('/* #fff in a comment */ .a { color: #000; box-shadow: 0 0 1px red; --x: rgba(0,0,0,.1); }'),
    { colours: 3, paint: 1 });
  assert.deepEqual(scriptStrings("const a = '#fff'; // '#000'\n/* \"#111\" */ const b = `x ${'#222'} y #333`;"),
    ['#fff', 'x   y #333'], 'comments dropped, interpolations blanked');
  assert.deepEqual(scanScript("const c = 'rgba(0,0,0,0.5)'; const g = 'linear-gradient(red, blue)'; const id = '#1';"),
    { colours: 1, paint: 1 });
});

test('the baseline only goes down; new files and stale entries fail; theme files are exempt', () => {
  const root = fixture({
    'src/a.css': '.a { color: #000; }',
    'src/b.ts': "export const c = '#fff';",
    'src/styles/themes/instrument.css': ':root[data-theme="instrument"] { --surface-panel: #123456; }',
  });
  writeBaseline(root, { 'src/a.css': { colours: 1, paint: 0 } });
  let r = validate({ rootDir: root, known: {} });
  assert.equal(r.ok, false);
  assert.match(r.errors.join('\n'), /src\/b\.ts has 1 raw colours/);
  assert.doesNotMatch(r.errors.join('\n'), /instrument/);

  writeFileSync(path.join(root, 'src/b.ts'), 'export const c = 1;');
  writeFileSync(path.join(root, 'src/a.css'), '.a { color: #000; background: #111; }');
  r = validate({ rootDir: root, known: {} });
  assert.match(r.errors.join('\n'), /src\/a\.css has 2 raw colours, more than its 1/);

  writeFileSync(path.join(root, 'src/a.css'), '.a { color: var(--surface-panel); }');
  r = validate({ rootDir: root, known: {} });
  assert.match(r.errors.join('\n'), /down to 0 colours.*lower its entry/);
  assert.deepEqual(lowerBaseline({ rootDir: root }), {});
  assert.equal(validate({ rootDir: root, known: {} }).ok, true);

  writeBaseline(root, { 'src/gone.css': { colours: 1, paint: 0 } });
  assert.match(validate({ rootDir: root, known: {} }).errors.join('\n'), /lists "src\/gone\.css" but that file is gone/);
});

test('lowering never raises an entry or adds a file', () => {
  const root = fixture({ 'src/a.css': '.a { color: #000; background: #111; }', 'src/b.css': '.b { color: red; }' });
  writeBaseline(root, { 'src/a.css': { colours: 1, paint: 0 } });
  assert.deepEqual(lowerBaseline({ rootDir: root, write: false }), { 'src/a.css': { colours: 1, paint: 0 } });
});

test('theme tokens: every theme defines the same set; prefixed tokens must exist', () => {
  const root = fixture({
    'src/styles/themes/instrument.css': ':root[data-theme="instrument"] { --surface-panel: #000; --ink-primary: #fff; }',
    'src/styles/themes/paper.css': ':root[data-theme="paper"] { --surface-panel: #eee; }',
    'src/a.css': '.a { color: var(--ink-primary); background: var(--surface-shell); width: var(--math-scale); }',
    'src/b.css': '.b { --tab-gap: 4px; gap: var(--tab-gap); }',
  });
  const errors = checkTokens(root, {}).join('\n');
  assert.match(errors, /paper\.css does not define --ink-primary/);
  assert.match(errors, /a\.css reads --surface-shell, which no theme file defines/);
  assert.doesNotMatch(errors, /math-scale|tab-gap/, 'unprefixed and locally defined properties are not tokens');
});

test('theme tokens: another stylesheet\'s variables exist; known undefined reads are listed and must stay read', () => {
  const root = fixture({
    'src/styles/themes/instrument.css': ':root[data-theme="instrument"] { --ink-primary: #fff; }',
    'src/shell.css': ':root { --surface-ink: #eee; }',
    'src/guide.css': '.g { color: var(--surface-ink); border-color: var(--border-subtle); }',
  });
  assert.deepEqual(checkTokens(root, { 'src/guide.css': ['border-subtle'] }), []);
  assert.match(checkTokens(root, {}).join('\n'), /guide\.css reads --border-subtle/);
  assert.match(checkTokens(root, { 'src/guide.css': ['border-subtle', 'surface-ink'] }).join('\n'),
    /KNOWN_UNDEFINED lists --surface-ink in src\/guide\.css, which no longer reads it undefined/);
});

test('the repository is within its baseline', () => {
  const r = validate({ rootDir: process.cwd() });
  assert.deepEqual(r.errors, []);
});
