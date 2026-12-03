// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The input language's WebAssembly module in the page (plain build), read through the strict decoder of contract
// version 1. W0B-1 moves the decoder into src/ and the module into the app's worker.
import wasmUrl from '../../crates/target/wasm32-unknown-unknown/release/rezanova_input_wasm.wasm?url';
import { decodeBoundProblem, type BoundProblem, type RowInput } from '../../tools/input-parity/contract';

type Exports = {
  memory: WebAssembly.Memory;
  ri_alloc(len: number): number;
  ri_free(ptr: number, len: number): void;
  ri_bind(ptr: number, len: number): number;
  ri_out_ptr(): number;
  ri_out_len(): number;
};

export interface Binder { bind(rows: readonly RowInput[]): BoundProblem }

export async function loadBinder(): Promise<Binder> {
  const bytes = await (await fetch(wasmUrl)).arrayBuffer();
  const ex = (await WebAssembly.instantiate(bytes, {})).instance.exports as unknown as Exports;
  const encoder = new TextEncoder(), decoder = new TextDecoder();
  return {
    bind(rows) {
      const input = encoder.encode(JSON.stringify({ contract: 'rezanova-input/rows', version: 1, rows }));
      const ptr = ex.ri_alloc(input.length);
      new Uint8Array(ex.memory.buffer, ptr, input.length).set(input);
      const status = ex.ri_bind(ptr, input.length);
      ex.ri_free(ptr, input.length);
      const out = decoder.decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()));
      if (status !== 0) throw new Error(`the binder refused the rows: ${out}`);
      return decodeBoundProblem(out);
    },
  };
}
