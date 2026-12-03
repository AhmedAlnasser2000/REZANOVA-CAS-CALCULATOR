// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Binds rows through the input language's WebAssembly module (plain build) in the test process, so a check can
// confirm that the LaTeX a field produced reads as intended. Build the module first (npm run test:mathlive-ext does).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { decodeBoundProblem, ROWS, VERSION, type BoundProblem, type RowInput } from '../../../tools/input-parity/contract';

const WASM = fileURLToPath(new URL('../../../crates/target/wasm32-unknown-unknown/release/rezanova_input_wasm.wasm', import.meta.url));

type Exports = {
  memory: WebAssembly.Memory;
  ri_alloc(len: number): number;
  ri_free(ptr: number, len: number): void;
  ri_bind(ptr: number, len: number): number;
  ri_out_ptr(): number;
  ri_out_len(): number;
};
let module: Exports | undefined;

export async function bindRows(rows: readonly RowInput[]): Promise<BoundProblem> {
  module ??= (await WebAssembly.instantiate(readFileSync(WASM), {})).instance.exports as unknown as Exports;
  const ex = module;
  const bytes = new TextEncoder().encode(JSON.stringify({ contract: ROWS, version: VERSION, rows }));
  const ptr = ex.ri_alloc(bytes.length);
  new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
  const status = ex.ri_bind(ptr, bytes.length);
  ex.ri_free(ptr, bytes.length);
  const out = new TextDecoder().decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()));
  if (status !== 0) throw new Error(`the module refused the rows: ${out}`);
  return decodeBoundProblem(out);
}
