// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// W0C-1 PORT2b: a Rust response in the product mode (quadratic refinement, correctly rounded floats) against the
// recorded one (crates/rezanova-equation/tests/vectors/responses.tsv), as tools/equation-port/engine-check.ts (Node) and
// tools/equation-port/browser/ (Chromium) check it. The native and WebAssembly harness tests prove every root binder
// isolates the same root (src/harness/respond.rs); here the loader's side is checked: the same text everywhere except
// the root binders' regions and the copy text that prints them.

/** A response vector: the request, and the recorded response (without usage) and preview. */
export interface ResponseVector {
  readonly name: string;
  readonly request: unknown;
  readonly response: Record<string, unknown>;
  readonly preview: unknown;
}

/** The vectors of responses.tsv's text. */
export function responseVectors(text: string): ResponseVector[] {
  return text.split('\n').filter(Boolean).map(line => {
    const [name, , input, expected] = line.split('\t');
    const { request } = JSON.parse(input) as { request: unknown };
    const { response, preview } = JSON.parse(expected) as { response: Record<string, unknown>; preview: unknown };
    return { name, request, response, preview };
  });
}

const REGIONS: Record<string, readonly string[]> = {
  'real-algebraic': ['lo', 'hi'], 'indexed-real-root': ['lo', 'hi'], 'complex-algebraic': ['re', 'im', 'radius'],
};
const LATEX_REGIONS = ['\\text{ with } \\left|', '\\text{ in } \\left('];
const TEXT_REGIONS = [' with |', ' in ('];

/** Copy text with each row cut where it starts printing a root's region. */
function cut(text: string, separator: string, markers: readonly string[]): string {
  return text.split(separator).map(row => {
    const ends = markers.map(m => { const at = row.indexOf(m); return at < 0 ? Infinity : at + m.length; });
    const end = Math.min(...ends);
    return end === Infinity ? row : row.slice(0, end);
  }).join(separator);
}

/** The value with every root binder's region left out and the copy text cut where it prints one. */
function withoutRegions(v: unknown): unknown {
  if (Array.isArray(v)) return v.map(withoutRegions);
  if (v === null || typeof v !== 'object') return v;
  const o = v as Record<string, unknown>;
  const skip = 'symbol' in o && typeof o.kind === 'string' ? REGIONS[o.kind] ?? [] : [];
  const out: Record<string, unknown> = {};
  for (const [k, x] of Object.entries(o)) {
    if (skip.includes(k)) continue;
    out[k] = k === 'copyLatex' && typeof x === 'string' ? cut(x, ' \\\\ ', LATEX_REGIONS)
      : k === 'plainText' && typeof x === 'string' ? cut(x, '\n', TEXT_REGIONS) : withoutRegions(x);
  }
  return out;
}

/**
 * Whether the record stopped on its work limit and Rust answers (PORT3, spec §13): "better", which the native and
 * WebAssembly harnesses also tally. The service answers only after independent verification.
 */
export function better(v: ResponseVector, responseText: string): boolean {
  const theirs = v.response.document as { error?: string }, ours = (JSON.parse(responseText) as { document?: { outcomeKind?: string } }).document;
  return theirs.error === 'No answer (stopped).' && ours?.outcomeKind === 'success';
}

/**
 * Whether the record stopped on its work limit and Rust's product mode, faster, reaches a typed refusal instead
 * (PORT4, spec §14): equal to the stop (user, 2026-12-09), as the native and WebAssembly harnesses tally it.
 */
export function refusedWhereStopped(v: ResponseVector, responseText: string): boolean {
  const theirs = v.response.document as { error?: string };
  const ours = (JSON.parse(responseText) as { document?: { primary?: { outcome?: { kind?: string } } } }).document;
  return theirs.error === 'No answer (stopped).' && ['incomplete', 'undecided', 'unsupported'].includes(ours?.primary?.outcome?.kind ?? '');
}

/** Why a product-mode response and preview differ from the recorded ones by meaning, or undefined when they do not (or are better, or a refusal where the record stopped). */
export function meaningDiffers(v: ResponseVector, responseText: string, previews: readonly string[]): string | undefined {
  if (better(v, responseText) || refusedWhereStopped(v, responseText)) return undefined;
  const { usage, ...response } = JSON.parse(responseText) as Record<string, unknown>;
  if (typeof usage !== 'object' || usage === null) return 'no usage';
  if (Object.keys(response).join() !== Object.keys(v.response).join()) return `keys ${Object.keys(response).join()}`;
  if (JSON.stringify(withoutRegions(response)) !== JSON.stringify(withoutRegions(v.response))) return 'the response differs';
  if (previews.length !== (v.preview === null ? 0 : 1)) return `${previews.length} previews (the record has ${v.preview === null ? 0 : 1})`;
  if (previews.length && JSON.stringify(withoutRegions(JSON.parse(previews[0]))) !== JSON.stringify(withoutRegions(v.preview))) return 'the preview differs';
  return undefined;
}
