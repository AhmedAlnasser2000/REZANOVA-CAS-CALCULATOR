// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The WebAssembly engine loader's module side (W0C-1 PORT1; docs/architecture/equation/w0c1-port-spec.md §7). One
 * loader for every workspace, with no maths in it (user decision 2026-12-07): it picks the SIMD or plain build once,
 * compiles each module once, and reads how much memory a module needs, so the host can give it its own memory with the
 * workspace's maximum.
 */

/** WebAssembly's page size. */
export const PAGE_BYTES = 65_536;

/** A minimal module using a SIMD instruction: `WebAssembly.validate` accepts it only where SIMD is available. */
export const SIMD_PROBE: Uint8Array<ArrayBuffer> = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]);

export type EngineBuild = 'plain' | 'simd';

/** The build this platform can run: SIMD where `WebAssembly.validate` accepts the probe, else plain. */
export function chooseBuild(validate: (bytes: Uint8Array<ArrayBuffer>) => boolean = b => WebAssembly.validate(b)): EngineBuild {
  try { return validate(SIMD_PROBE) ? 'simd' : 'plain'; } catch { return 'plain'; }
}

/** The pages a module's imported memory needs at least (its declared minimum), or undefined when it imports none. */
export function importedMemoryMinimum(bytes: Uint8Array): number | undefined {
  let i = 8;
  const leb = () => { let v = 0, shift = 0, b: number; do { b = bytes[i++]; v += (b & 0x7f) * 2 ** shift; shift += 7; } while (b & 0x80); return v; };
  const name = () => { const n = leb(); i += n; };
  while (i < bytes.length) {
    const id = bytes[i++], size = leb(), end = i + size;
    if (id !== 2) { i = end; continue; }
    for (let count = leb(); count > 0; count--) {
      name(); name();
      const kind = bytes[i++];
      if (kind === 0) leb();
      else if (kind === 1) { i++; const flags = leb(); leb(); if (flags & 1) leb(); }
      else if (kind === 2) { const flags = leb(), min = leb(); if (flags & 1) leb(); return min; }
      else if (kind === 3) { i++; i++; }
      else throw new Error(`an unknown import kind ${kind}`);
    }
    return undefined;
  }
  return undefined;
}

/** A compiled engine module and the pages its memory needs at least. */
export interface CompiledEngine { readonly module: WebAssembly.Module; readonly initialPages: number; readonly build: EngineBuild }

const compiled = new Map<string, Promise<CompiledEngine>>();

/** Fetches and compiles a module once per URL. */
export function compileEngine(urls: Readonly<Record<EngineBuild, string>>, build: EngineBuild = chooseBuild(),
  fetchBytes: (url: string) => Promise<ArrayBuffer> = async url => (await fetch(url)).arrayBuffer()): Promise<CompiledEngine> {
  const url = urls[build];
  let hit = compiled.get(url);
  if (!hit) {
    hit = (async () => {
      const bytes = new Uint8Array(await fetchBytes(url));
      const initialPages = importedMemoryMinimum(bytes);
      if (initialPages === undefined) throw new Error('the engine module must import its memory');
      return { module: await WebAssembly.compile(bytes), initialPages, build };
    })();
    hit.catch(() => compiled.delete(url));
    compiled.set(url, hit);
  }
  return hit;
}
