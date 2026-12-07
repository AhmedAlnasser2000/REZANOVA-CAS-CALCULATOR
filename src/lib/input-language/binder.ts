// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The input language's WebAssembly module (`rezanova-input-wasm`, plain build) behind one interface (W0B-1 WIRING1,
// docs/architecture/equation/w0b1-wiring1-spec.md §3). The module exports raw functions: the caller allocates the
// input in the module's memory, binds, frees it, and reads the output where `ri_out_ptr`/`ri_out_len` say. Memory can
// grow during a call, so every view of it is taken after the call. Used by the Equation page's worker, the Node test
// helper, the MathLive prototype and the tools.
import { decodeBoundProblem, decodeMeanings, decodeRules, ROWS, VERSION, type BoundProblem, type MeaningEntry, type RowInput, type RuleEntry } from './contract';

interface Exports {
  readonly memory: WebAssembly.Memory;
  ri_alloc(len: number): number;
  ri_free(ptr: number, len: number): void;
  ri_bind(ptr: number, len: number): number;
  ri_meanings(): number;
  ri_rules(): number;
  ri_build(): number;
  ri_out_ptr(): number;
  ri_out_len(): number;
  ri_version(): number;
}

export interface Binder {
  /** The rows' bound problem (contract version 2). Throws when the module refuses the rows document. */
  bind(rows: readonly RowInput[]): BoundProblem;
  /** The meanings document: every constant, set and plain name a meaning slot can hold. */
  readonly meanings: readonly MeaningEntry[];
  /** The rules document: every rule's id, level and title (W0B-1 WIRING1 part 1b). */
  readonly rules: readonly RuleEntry[];
  /** The module's build identity: the input crate's version and the hash of its sources (W0B-2 CONTRACT1). */
  readonly build: string;
}

/** The module's build identity: `rezanova-input <version> fnv1a64:<16 hex digits>`. */
export const BUILD_IDENTITY = /^rezanova-input \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/;

/** The binder over an instantiated module; throws if the module speaks another contract version. */
export function createBinder(instance: WebAssembly.Instance): Binder {
  const ex = instance.exports as unknown as Exports;
  if (ex.ri_version() !== VERSION) throw new Error(`the input module speaks contract version ${ex.ri_version()}, not ${VERSION}`);
  const encoder = new TextEncoder(), decoder = new TextDecoder();
  const output = () => decoder.decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()));
  ex.ri_meanings();
  const meanings = decodeMeanings(output());
  ex.ri_rules();
  const rules = decodeRules(output());
  ex.ri_build();
  const build = output();
  if (!BUILD_IDENTITY.test(build)) throw new Error(`the input module's build identity is malformed: ${build}`);
  return {
    meanings,
    rules,
    build,
    bind(rows) {
      const input = encoder.encode(JSON.stringify({ contract: ROWS, version: VERSION, rows }));
      const ptr = ex.ri_alloc(input.length);
      new Uint8Array(ex.memory.buffer, ptr, input.length).set(input);
      const status = ex.ri_bind(ptr, input.length);
      ex.ri_free(ptr, input.length);
      const out = output();
      if (status !== 0) throw new Error(`the input module refused the rows: ${out}`);
      return decodeBoundProblem(out);
    },
  };
}

/** Instantiates the module from its bytes. */
export async function instantiateBinder(bytes: BufferSource): Promise<Binder> {
  return createBinder((await WebAssembly.instantiate(bytes, {})).instance);
}

/**
 * Fetches and instantiates the module from `url`, streaming when the server sends `application/wasm` and falling back
 * to the bytes when it does not (some local servers and desktop asset protocols send another type).
 */
export async function loadBinder(url: string): Promise<Binder> {
  if (typeof WebAssembly.instantiateStreaming === 'function') {
    try {
      return createBinder((await WebAssembly.instantiateStreaming(fetch(url), {})).instance);
    } catch (error) {
      if (!(error instanceof TypeError)) throw error;
    }
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`the input module could not be loaded (HTTP ${response.status})`);
  return instantiateBinder(await response.arrayBuffer());
}
