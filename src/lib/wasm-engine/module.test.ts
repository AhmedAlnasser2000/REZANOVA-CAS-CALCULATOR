// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it, vi } from 'vitest';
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

  /** A served module file; `type` is the server's Content-Type. */
  const served = (bytes: Uint8Array<ArrayBuffer>, type = 'application/wasm') => new Response(bytes.slice(), { headers: { 'Content-Type': type } });

  it('compiles each module once and refuses one that does not import its memory', async () => {
    let fetches = 0;
    const fetchModule = async () => { fetches++; return served(moduleImportingMemory(5)); };
    const urls = { plain: 'p.wasm', simd: 's.wasm' };
    const a = await compileEngine(urls, 'plain', fetchModule);
    const b = await compileEngine(urls, 'plain', fetchModule);
    expect(a).toBe(b);
    expect(fetches).toBe(1);
    expect(a.initialPages).toBe(5);
    const bare = async () => served(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]));
    await expect(compileEngine({ plain: 'bare.wasm', simd: 'bare.wasm' }, 'plain', bare)).rejects.toThrow('must import its memory');
  });

  it('compiles from the response, so the browser can keep the code, and from the bytes where it cannot (CORE-ALLOC1)', async () => {
    const streaming = vi.spyOn(WebAssembly, 'compileStreaming'), fromBytes = vi.spyOn(WebAssembly, 'compile');
    try {
      const streamed = await compileEngine({ plain: 'streamed.wasm', simd: 's.wasm' }, 'plain', async () => served(moduleImportingMemory(6)));
      expect([streamed.initialPages, streamed.module instanceof WebAssembly.Module]).toEqual([6, true]);
      expect([streaming.mock.calls.length, fromBytes.mock.calls.length]).toEqual([1, 0]);
      // A server that does not name the type: the browser refuses to stream.
      const untyped = await compileEngine({ plain: 'untyped.wasm', simd: 's.wasm' }, 'plain', async () => served(moduleImportingMemory(7), 'application/octet-stream'));
      expect([untyped.initialPages, untyped.module instanceof WebAssembly.Module]).toEqual([7, true]);
      expect(fromBytes.mock.calls.length).toBe(1);
      // A browser without streaming.
      vi.stubGlobal('WebAssembly', Object.assign(Object.create(WebAssembly), { compileStreaming: undefined }));
      const old = await compileEngine({ plain: 'old.wasm', simd: 's.wasm' }, 'plain', async () => served(moduleImportingMemory(8)));
      expect(old.initialPages).toBe(8);
    } finally { vi.unstubAllGlobals(); vi.restoreAllMocks(); }
  });

  it('tries again after a module could not be fetched or compiled', async () => {
    const urls = { plain: 'flaky.wasm', simd: 's.wasm' };
    await expect(compileEngine(urls, 'plain', async () => { throw new Error('offline'); })).rejects.toThrow('offline');
    await expect(compileEngine(urls, 'plain', async () => served(new Uint8Array([1, 2, 3])))).rejects.toThrow();
    expect((await compileEngine(urls, 'plain', async () => served(moduleImportingMemory(9)))).initialPages).toBe(9);
  });
});
