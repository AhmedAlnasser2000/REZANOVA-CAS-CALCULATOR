// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { SIMD_PROBE, chooseBuild, compileEngine, importedMemoryMinimum } from './module';

/** A module with one function import and a memory import of `min` pages (max `max` when given). */
function moduleImportingMemory(min: number, max?: number): Uint8Array<ArrayBuffer> {
  const leb = (v: number) => { const out: number[] = []; do { let b = v & 0x7f; v >>>= 7; if (v) b |= 0x80; out.push(b); } while (v); return out; };
  const name = (s: string) => [s.length, ...[...s].map(c => c.charCodeAt(0))];
  const types = [1, 0x60, 0, 0];
  const imports = [2, ...name('env'), ...name('f'), 0, 0, ...name('env'), ...name('memory'), 2, max === undefined ? 0 : 1, ...leb(min), ...(max === undefined ? [] : leb(max))];
  const section = (id: number, body: number[]) => [id, ...leb(body.length), ...body];
  return new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, ...section(1, types), ...section(2, imports)]);
}

describe('the engine module side (W0C-1 PORT1)', () => {
  it('chooses SIMD only where the probe validates', () => {
    expect(chooseBuild(() => true)).toBe('simd');
    expect(chooseBuild(() => false)).toBe('plain');
    expect(chooseBuild(() => { throw new Error('no validate'); })).toBe('plain');
    expect(chooseBuild()).toBe(WebAssembly.validate(SIMD_PROBE) ? 'simd' : 'plain');
  });

  it("reads the imported memory's minimum", () => {
    expect(importedMemoryMinimum(moduleImportingMemory(17))).toBe(17);
    expect(importedMemoryMinimum(moduleImportingMemory(300, 70_000))).toBe(300);
    expect(WebAssembly.validate(moduleImportingMemory(17))).toBe(true);
    expect(importedMemoryMinimum(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))).toBeUndefined();
  });

  it('compiles each module once and refuses one that does not import its memory', async () => {
    let fetches = 0;
    const bytes = moduleImportingMemory(5);
    const fetchBytes = async () => { fetches++; return bytes.slice().buffer; };
    const urls = { plain: 'p.wasm', simd: 's.wasm' };
    const a = await compileEngine(urls, 'plain', fetchBytes);
    const b = await compileEngine(urls, 'plain', fetchBytes);
    expect(a).toBe(b);
    expect(fetches).toBe(1);
    expect(a.initialPages).toBe(5);
    const bare = async () => new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]).buffer;
    await expect(compileEngine({ plain: 'bare.wasm', simd: 'bare.wasm' }, 'plain', bare)).rejects.toThrow('must import its memory');
  });
});
