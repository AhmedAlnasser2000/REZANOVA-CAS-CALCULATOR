// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0C-2 PARITY1: New Equation's Rust engine in Node, for tests, goldens and tools. It runs the same module the app runs
// (the plain build that tools/build-equation-wasm.mjs copies) through the shared loader's own host, one fresh instance
// per run as the pool's workers, synchronously.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { EngineHost, type EngineOutcome } from '../wasm-engine/host';
import { PAGE_BYTES, importedMemoryMinimum } from '../wasm-engine/module';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../wasm-engine/equation';
import { enginePreview, engineResponse, type EquationEngine } from './engine';
import type { EquationPreview, EquationRequest, EquationResponse } from './types';

/** The plain module the app loads. */
export const EQUATION_WASM_PATH = path.join(path.dirname(fileURLToPath(import.meta.url)), 'generated', 'rezanova-equation.wasm');

let compiled: { module: WebAssembly.Module; initialPages: number } | undefined;

function load() {
  if (!compiled) {
    let bytes: Uint8Array<ArrayBuffer>;
    try { bytes = new Uint8Array(readFileSync(EQUATION_WASM_PATH)); }
    catch { throw new Error(`The Equation module is missing (${EQUATION_WASM_PATH}). Run \`npm run build:equation-wasm\` first.`); }
    const initialPages = importedMemoryMinimum(bytes);
    if (initialPages === undefined) throw new Error('the Equation module must import its memory');
    compiled = { module: new WebAssembly.Module(bytes), initialPages };
  }
  return compiled;
}

/** `req_solve(input)` on a fresh instance; `onPreview` hears the decided answer's preview. */
export function solveWithRust(input: string, onPreview?: (text: string) => void): EngineOutcome {
  const { module, initialPages } = load();
  const host = new EngineHost(module, initialPages, EQUATION_MEMORY_MAXIMUM_BYTES / PAGE_BYTES, EQUATION_EXPORT_PREFIX, EQUATION_CALLABLE);
  return host.call('solve', input, onPreview);
}

/** The engine for the page's runtime in Node tests. */
export const nodeEquationEngine: EquationEngine = async (input, signal, onPreview) =>
  signal.aborted ? { kind: 'stopped' } : solveWithRust(input, onPreview);

/** A whole request, synchronously: Rust's response as the page's, and the preview it handed over first, if any. */
export function executeEquationWithRust(request: EquationRequest, onPreview?: (preview: EquationPreview) => void): EquationResponse {
  const started = performance.now();
  const outcome = solveWithRust(JSON.stringify(request), text => onPreview?.(enginePreview(text)));
  const response = engineResponse(outcome, request, performance.now() - started);
  if (response === 'stopped') throw new Error('a synchronous run cannot be stopped');
  return response;
}
