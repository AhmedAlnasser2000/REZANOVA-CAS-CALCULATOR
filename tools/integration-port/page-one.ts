// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Integration PORT4 G1: TypeScript's page service (the referee, frozen) answers one typed integral, in its own process,
// so page-cases.ts can stop it at the owner's 3-minute ceiling. Prints one JSON line:
//   {tree, preview, previewFromFinal, document, outcome, stop, failedStage, ms}
// - tree: the Compute Engine parse the page sends to Rust (the same call as lowering.ts's parseIntegralSource);
// - preview: the early answer's presentation TypeScript showed, or null;
// - previewFromFinal: whether presenting the checked document's primary part gives the same presentation;
// - document: the response's schema-7 document as JSON text; ms: the service's time, in milliseconds.
//   PORT4_PAGE_ONE=1 node_modules/.bin/vite-node tools/integration-port/page-one.ts <corpus.json> <index>
import { readFileSync } from 'node:fs';
import { ComputeEngine } from '@cortex-js/compute-engine';
import { startIntegration } from '../../src/lib/calculus/new-integration/service';
import { previewPresentation } from '../../src/lib/calculus/new-integration/preview';
import { TYPESCRIPT_INTEGRATION_LIMITS, type IntegrationPreview } from '../../src/lib/calculus/new-integration/types';

export interface PageCase { name: string; source: string; limits?: {work: number; allocation: number} }

function parseTree(source: string): unknown {
  try {
    const ce = new ComputeEngine();
    return ce.parse(source, {form: 'raw', parseNumbers: 'decimal'}).toMathJson({shorthands: [], fractionalDigits: 'max', prettify: false});
  } catch (e) { return {parseError: e instanceof Error ? e.message : String(e)}; }
}

if (process.env.PORT4_PAGE_ONE === '1') {
  const data = JSON.parse(readFileSync(process.argv[2], 'utf8')) as PageCase[] | {cases: PageCase[]};
  const cases = Array.isArray(data) ? data : data.cases;
  const c = cases[Number(process.argv[3])];
  const limits = {...TYPESCRIPT_INTEGRATION_LIMITS, ...(c.limits ?? {})};
  let preview: IntegrationPreview | undefined;
  const started = performance.now();
  const pending = startIntegration({request: {source: c.source, limits}}, p => { preview = p; });
  const ms = performance.now() - started, response = pending.response, document = response.document;
  const fromFinal = document.primary === undefined ? null : previewPresentation(document.primary) ?? null;
  process.stdout.write(`${JSON.stringify({tree: parseTree(c.source), preview: preview?.presentation ?? null,
    previewFromFinal: preview === undefined ? null : JSON.stringify(fromFinal) === JSON.stringify(preview.presentation),
    document: JSON.stringify(document), outcome: document.outcomeKind, stop: response.stop ?? null,
    failedStage: response.failedStage ?? null, ms})}\n`);
}
