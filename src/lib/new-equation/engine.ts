// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0C-2 PARITY1: New Equation's page answers with Rust (`req_solve`, crates/rezanova-equation-wasm) through W0C-1's
// shared loader (docs/architecture/equation/w0c2-parity1-spec.md §4). Rust reads the solver rows, solves and verifies,
// builds the schema-7 document and lays out the display rows; its decided answer's preview arrives first. The page
// measures the time. No TypeScript solver module is imported here.
import type { PoolOutcome } from '../wasm-engine/pool';
import { crashMessage } from '../wasm-engine/pool';
import { equationError } from './error';
import type { EquationPreview, EquationRequest, EquationResponse } from './types';

/** Runs `req_solve(input)`; `onPreview` hears the decided answer's preview. The loader's pool in the app; a host in tests. */
export type EquationEngine = (input: string, signal: AbortSignal, onPreview: (text: string) => void) => Promise<PoolOutcome>;

/** A failed run as a response (no answer): the request, a current error document and no presentations. */
export function equationFailure(request: EquationRequest, message: string, title?: string): EquationResponse {
  return { request, document: equationError(message, title), rowNotes: request.rows.map(() => ({ kind: 'empty' })), domainConditions: [], assumptionsComplete: true,
    elapsedMs: 0, usage: { work: 0, allocation: 0 } };
}

/** The message when the engine's memory (its 1 GiB maximum) runs out: a stop, as the work and memory limits are. */
export const MEMORY_STOPPED = 'Stopped: the engine ran out of memory.';

/** Rust's answer as the page's response, `'stopped'` for Stop, or a failure document for a memory stop, a crash or a refused request. */
export function engineResponse(outcome: PoolOutcome, request: EquationRequest, elapsedMs: number): EquationResponse | 'stopped' {
  switch (outcome.kind) {
    case 'stopped': return 'stopped';
    case 'memory': return { ...equationFailure(request, MEMORY_STOPPED, 'Stopped'), elapsedMs };
    case 'crash': return { ...equationFailure(request, crashMessage(outcome)), elapsedMs };
    case 'answer': break;
  }
  if (outcome.status !== 0) return { ...equationFailure(request, outcome.text), elapsedMs };
  const r = JSON.parse(outcome.text) as Omit<EquationResponse, 'elapsedMs'>;
  return { ...r, elapsedMs };
}

/** Rust's preview text as the page's preview. */
export function enginePreview(text: string): EquationPreview {
  return JSON.parse(text) as EquationPreview;
}
