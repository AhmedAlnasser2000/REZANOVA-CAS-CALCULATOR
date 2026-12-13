// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Integration PORT4 G1: New Integration's Rust engine in Node, for tests, goldens and tools. It runs the same module the
// app runs (the plain build that tools/build-integration-wasm.mjs copies) through the shared loader's own host, one
// fresh instance per run as the pool's workers, synchronously.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { EngineHost, type EngineOutcome } from '../../wasm-engine/host';
import { PAGE_BYTES, importedMemoryMinimum } from '../../wasm-engine/module';
import { INTEGRATION_CALLABLE, INTEGRATION_EXPORT_PREFIX, INTEGRATION_MEMORY_MAXIMUM_BYTES } from '../../wasm-engine/integration';
import { enginePreview, engineRequest, engineResponse, type IntegrationEngine } from './engine';
import { integrationError } from './error';
import type { IntegrationJob, IntegrationPreview, IntegrationResponse } from './types';

/** The plain module the app loads. */
export const INTEGRATION_WASM_PATH = path.join(path.dirname(fileURLToPath(import.meta.url)), 'generated', 'rezanova-integration.wasm');

let compiled: {module: WebAssembly.Module; initialPages: number} | undefined;

function load() {
  if (!compiled) {
    let bytes: Uint8Array<ArrayBuffer>;
    try { bytes = new Uint8Array(readFileSync(INTEGRATION_WASM_PATH)); }
    catch { throw new Error(`The Integration module is missing (${INTEGRATION_WASM_PATH}). Run \`npm run build:integration-wasm\` first.`); }
    const initialPages = importedMemoryMinimum(bytes);
    if (initialPages === undefined) throw new Error('the Integration module must import its memory');
    compiled = {module: new WebAssembly.Module(bytes), initialPages};
  }
  return compiled;
}

/** `rint_solve(input)` on a fresh instance; `onPreview` hears the early answer. */
export function solveWithRust(input: string, onPreview?: (text: string) => void): EngineOutcome {
  const {module, initialPages} = load();
  const host = new EngineHost(module, initialPages, INTEGRATION_MEMORY_MAXIMUM_BYTES / PAGE_BYTES, INTEGRATION_EXPORT_PREFIX, INTEGRATION_CALLABLE);
  return host.call('solve', input, onPreview);
}

/** The engine for the page's runtime in Node tests. */
export const nodeIntegrationEngine: IntegrationEngine = async (input, signal, onPreview) =>
  signal.aborted ? {kind: 'stopped'} : solveWithRust(input, onPreview);

/** The page's whole job, synchronously: the parse, Rust's answer, the page's response, and its early answer. */
export function executeIntegrationWithRust(job: IntegrationJob): IntegrationResponse & {preview?: IntegrationPreview} {
  const started = performance.now();
  const input = engineRequest(job);
  if (typeof input !== 'string') return {document: integrationError(input.parseError), request: job.request, elapsedMs: 0, usage: {work: 0, allocation: 0}, checks: [], failedStage: 'solve'};
  let preview: IntegrationPreview | undefined;
  const outcome = solveWithRust(input, text => { preview = enginePreview(text, job.request, performance.now() - started); });
  const response = engineResponse(outcome, job, performance.now() - started);
  if (response === 'stopped') throw new Error('a synchronous run cannot be stopped');
  return preview === undefined ? response : {...response, preview};
}
