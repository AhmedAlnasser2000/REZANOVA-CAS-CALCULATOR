// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Integration PORT4 G1: New Integration's page answers with Rust (`rint_solve`, crates/rezanova-integration-wasm)
// through W0C-1's shared loader. The page parses the typed source with the Compute Engine, as before, and sends the
// tree; Rust reads, solves and checks it and returns the page's schema-7 document, its early answer first, Rust's
// usage and checks, and the saved file. No TypeScript kernel module is imported here.
import { ComputeEngine } from '@cortex-js/compute-engine';
import { parseLatexBounded } from '../../input/bounded-latex-parse';
import type { PoolOutcome } from '../../wasm-engine/pool';
import { crashMessage } from '../../wasm-engine/pool';
import { integrationError } from './error';
import { previewPresentation } from './preview';
import type { IntegrationJob, IntegrationPreview, IntegrationRequest, IntegrationResponse } from './types';

/** Runs `rint_solve(input)`; `onPreview` hears the early answer. The loader's pool in the app; a host in tests. */
export type IntegrationEngine = (input: string, signal: AbortSignal, onPreview: (text: string) => void) => Promise<PoolOutcome>;

/** The Compute Engine's parse of the typed source, as the TypeScript lowering read it: the tree Rust reads. */
function parseIntegralTree(source: string): unknown {
  const ce = new ComputeEngine();
  return parseLatexBounded(ce, source, {form: 'raw', parseNumbers: 'decimal'}).toMathJson({shorthands: [], fractionalDigits: 'max', prettify: false});
}

/** The source a saved file names, or '' when the file cannot be read (Rust then says why). */
function fileSource(file: string): string {
  try {
    const data: unknown = JSON.parse(file);
    const request = data && typeof data === 'object' ? (data as {request?: unknown}).request : undefined;
    const source = request && typeof request === 'object' ? (request as {source?: unknown}).source : undefined;
    return typeof source === 'string' ? source : '';
  } catch { return ''; }
}

/** `rint_solve`'s request for a job: the source to parse is the saved file's when a file is opened. */
export function engineRequest(job: IntegrationJob): string | {parseError: string} {
  const action = job.artifact === undefined ? 'solve' : job.action ?? 'verify';
  const opened = action === 'open' ? fileSource(job.artifact!) : job.request.source;
  let tree: string, savedTree: string | undefined;
  try {
    tree = JSON.stringify(parseIntegralTree(opened));
    // Checking a file against the page's integral: the file's own source is read too.
    if (action === 'verify') savedTree = JSON.stringify(parseIntegralTree(fileSource(job.artifact!)));
  } catch (e) { return {parseError: e instanceof Error ? e.message : String(e)}; }
  return JSON.stringify({action, source: opened, limits: {work: job.request.limits.work, allocation: job.request.limits.allocation}, tree,
    ...(job.artifact === undefined ? {} : {file: job.artifact}), ...(savedTree === undefined ? {} : {savedTree})});
}

/** Rust's response as the page's response, or a failure document for a stop or a crash outside the engine's answer. */
export function engineResponse(outcome: PoolOutcome, job: IntegrationJob, elapsedMs: number): IntegrationResponse | 'stopped' {
  const failed = (message: string, title?: string, stop?: string): IntegrationResponse => ({document: integrationError(message, title),
    request: job.request, elapsedMs, usage: {work: 0, allocation: 0}, checks: [], failedStage: 'solve', ...(stop ? {stop} : {})});
  switch (outcome.kind) {
    case 'stopped': return 'stopped';
    case 'memory': return failed('resource-limit: memory', 'Execution limit reached', 'memory');
    case 'crash': return failed(crashMessage(outcome));
    case 'answer': break;
  }
  const r = JSON.parse(outcome.text) as {document: IntegrationResponse['document']; request: IntegrationRequest; usage: IntegrationResponse['usage'];
    checks: string[]; stop?: string; failedStage?: 'solve' | 'verify'; artifact?: string};
  return {document: r.document, request: r.request, elapsedMs, usage: r.usage, checks: r.checks,
    ...(r.stop === undefined ? {} : {stop: r.stop}), ...(r.failedStage === undefined ? {} : {failedStage: r.failedStage}),
    ...(r.artifact === undefined ? {} : {artifact: r.artifact})};
}

/** Rust's early answer as the page's preview, or undefined when its primary part has no formula to show. */
export function enginePreview(text: string, request: IntegrationRequest, elapsedMs: number): IntegrationPreview | undefined {
  const p = JSON.parse(text) as {primary: Parameters<typeof previewPresentation>[0]; usage: IntegrationPreview['usage']};
  const presentation = previewPresentation(p.primary);
  return presentation === undefined ? undefined : {request, presentation, elapsedMs, usage: p.usage};
}
