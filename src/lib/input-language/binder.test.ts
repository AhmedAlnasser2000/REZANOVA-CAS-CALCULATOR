// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { BUILD_IDENTITY, instantiateBinder } from './binder';
import { INPUT_WASM_PATH, nodeBinder } from './binder-node';
import { readFileSync } from 'node:fs';

describe('the input module behind the binder interface', () => {
  it('binds rows into the contract-version-2 bound problem', async () => {
    const p = (await nodeBinder()).bind([{ math: 'x^2=2' }, { keyword: 'param', main: 'a>0' }]);
    expect(p.version).toBe(2);
    expect(p.rows.map(r => r.kind)).toEqual(['math', 'decl']);
    expect(p.symbols.map(s => s.key)).toEqual(expect.arrayContaining(['x', 'a']));
    expect(p.blocked).toBe(false);
  });

  it('names its build: the input crate version and the hash of its sources (W0B-2 CONTRACT1)', async () => {
    const { build } = await nodeBinder();
    expect(build).toMatch(BUILD_IDENTITY);
    expect(build.startsWith('rezanova-input 0.1.0 fnv1a64:')).toBe(true);
  });

  it('loads the meanings document once', async () => {
    const { meanings } = await nodeBinder();
    expect(meanings.find(m => m.id === 'elementary-charge')?.kind).toBe('exact-constant');
    expect(meanings.find(m => m.id === 'pi')?.constant).toBe(true);
  });

  it('keeps working after memory grows (views are taken after each call)', async () => {
    const binder = await instantiateBinder(readFileSync(INPUT_WASM_PATH));
    const long = Array.from({ length: 400 }, (_, i) => `x_{${i}}`).join('+');
    expect(binder.bind([{ math: `${long}=1` }]).symbols.length).toBeGreaterThanOrEqual(400);
    expect(binder.bind([{ math: 'y=1' }]).symbols.map(s => s.key)).toContain('y');
  });

  it('reports an error row as a blocking diagnostic, not a refusal', async () => {
    const p = (await nodeBinder()).bind([{ keyword: 'param', main: 'k' }, { keyword: 'var', main: 'k' }]);
    expect(p.blocked).toBe(true);
    expect(p.diagnostics.some(d => d.rule === 'redeclared' && d.level === 'error')).toBe(true);
  });
});
