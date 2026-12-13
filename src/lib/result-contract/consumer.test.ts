// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { CanonicalRuntimeOutcome } from '../../types/calculator';
import { readCanonicalRuntimeResult } from './consumer';
import {
  canonicalDocumentFixture,
  canonicalRuntimeResultFixture,
  fixtureMath,
  mathValue,
} from '../../test-utils/canonical-result-current-fixture';

describe('canonical result consumer resolution', () => {
  it('returns validated native canonical truth', () => {
    const canonicalResult = canonicalDocumentFixture({
      outcomeKind: 'success',
      title: 'Canonical',
      primary: { kind: 'math', value: fixtureMath('x=1') },
      warnings: ['Canonical warning'],
    });

    expect(readCanonicalRuntimeResult({ kind: 'success', canonicalResult })).toMatchObject({
      ok: true,
      source: 'native',
      rawDocument: canonicalResult,
      presentation: {
        outcomeKind: 'success',
        title: 'Canonical',
        primaryLatex: 'x=1',
        warnings: ['Canonical warning'],
      },
      semantics: {
        primary: { kind: 'math', value: { canonicalLatex: 'x=1' } },
      },
    });
  });

  it('normalizes typed semantics while preserving adapter-owned presentation', () => {
    const x = mathValue('x', 'x');
    const one = mathValue('1', 1);
    const outcome = canonicalRuntimeResultFixture({
      outcomeKind: 'success',
      title: 'Typed derivative',
      primary: { kind: 'math', value: one },
      request: {
        kind: 'derivative-at-point',
        presentationLatex: '\\left.\\frac{d}{dx}(x)\\right|_{x=1}',
        body: x,
        appliedVariablePath: [x],
        point: one,
      },
      supplements: [{
        role: 'condition',
        presentationLatex: 'x>0',
        math: mathValue('x>0', ['Greater', 'x', 0]),
      }],
      warnings: [],
    });

    expect(readCanonicalRuntimeResult(outcome)).toMatchObject({
      ok: true,
      presentation: {
        primaryLatex: '1',
        requestLatex: '\\left.\\frac{d}{dx}(x)\\right|_{x=1}',
        supplements: ['x>0'],
      },
      semantics: {
        request: {
          kind: 'derivative-at-point',
          body: { canonicalLatex: 'x', mathJson: 'x' },
          point: { canonicalLatex: '1', mathJson: 1 },
        },
        supplements: [{ role: 'condition', math: { canonicalLatex: 'x>0' } }],
      },
    });
  });

  it('reads table cells as values or typed undefined cells, and supplements with their roles', () => {
    const canonicalResult = canonicalDocumentFixture({
      outcomeKind: 'success',
      title: 'Table',
      primary: { kind: 'math', value: mathValue('1', 1) },
      supplements: [{ role: 'general', presentationLatex: 'x>0', math: mathValue('x>0', ['Greater', 'x', 0]) }],
      table: {
        headers: ['x', 'f(x)'],
        rows: [
          { x: mathValue('0', 0), primary: { kind: 'value', value: mathValue('1', 1) } },
          { x: mathValue('1', 1), primary: { kind: 'undefined', reason: 'pole', presentationLatex: '\\text{undefined}' } },
        ],
      },
      warnings: [],
    });
    const resolution = readCanonicalRuntimeResult({ kind: 'success', canonicalResult });
    expect(resolution.ok).toBe(true);
    if (!resolution.ok) return;
    expect(resolution.semantics.request).toBeUndefined();
    expect(resolution.semantics.supplements).toEqual([{ role: 'general', math: mathValue('x>0', ['Greater', 'x', 0]) }]);
    expect(resolution.semantics.table?.rows.map((row) => row.primary.kind)).toEqual(['value', 'undefined']);
  });

  it('rejects prompt control outcomes', () => {
    expect(readCanonicalRuntimeResult({
      kind: 'prompt',
      title: 'Choose a target',
      message: 'Select a variable.',
      targetMode: 'equation',
      carryLatex: 'x+y=1',
      warnings: [],
    })).toMatchObject({
      ok: false,
      failure: { reason: 'prompt-outcome' },
    });
  });

  it('fails closed on an invalid native document', () => {
    const outcome = {
      kind: 'success',
      canonicalResult: { version: 7 },
    } as unknown as CanonicalRuntimeOutcome;
    expect(readCanonicalRuntimeResult(outcome)).toMatchObject({
      ok: false,
      failure: { reason: 'invalid-document' },
    });
  });

  it('fails closed when runtime and document outcome kinds disagree', () => {
    const canonicalResult = canonicalDocumentFixture({
      outcomeKind: 'error',
      title: 'Controlled stop',
      error: 'No real solution.',
      warnings: [],
    });

    expect(readCanonicalRuntimeResult({
      kind: 'success',
      canonicalResult,
    } as unknown as CanonicalRuntimeOutcome)).toMatchObject({
      ok: false,
      failure: {
        reason: 'invalid-document',
        message: 'Runtime kind must match the canonical result document outcome kind.',
      },
    });
  });
});
