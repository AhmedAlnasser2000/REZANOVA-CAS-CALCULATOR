// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { CanonicalRuntimeOutcome } from '../../types/calculator';
import {
  CANONICAL_RUNTIME_OUTCOME_MAX_ACTIONS,
  createCanonicalRuntimeResult,
  requireCanonicalRuntimeOutcome,
  validateCanonicalRuntimeOutcome,
} from './runtime-outcome';
import { canonicalDocumentFixture, mathValue, sendAction } from '../../test-utils/canonical-result-current-fixture';

function successOutcome(): CanonicalRuntimeOutcome {
  return {
    kind: 'success',
    canonicalResult: canonicalDocumentFixture({
      outcomeKind: 'success',
      title: 'Calculate',
      primary: { kind: 'math', value: mathValue('4', 4) },
      warnings: [],
    }),
    actions: [sendAction('equation', mathValue('x=4', ['Equal', 'x', 4]))],
    runtimeAdvisories: {
      stopReason: { kind: 'planner-hard-stop', source: 'planner' },
    },
  };
}

describe('canonical runtime outcome contract', () => {
  it('round-trips canonical results, math-valued actions, and advisories through structured clone', () => {
    const cloned = structuredClone(successOutcome());
    const validation = validateCanonicalRuntimeOutcome(cloned);

    expect(validation).toMatchObject({ ok: true });
    if (!validation.ok) throw new Error(validation.failure.message);
    expect(validation.validated.value).toEqual(cloned);
    expect(validation.validated.nodeCount).toBeGreaterThan(1);
    expect(validation.validated.byteLength).toBeGreaterThan(1);
  });

  it('preserves prompt control flow without requiring a result document', () => {
    expect(requireCanonicalRuntimeOutcome({
      kind: 'prompt',
      title: 'Equation',
      message: 'Open Equation mode?',
      targetMode: 'equation',
      carryLatex: 'x=1',
      warnings: [],
    })).toEqual({
      kind: 'prompt',
      title: 'Equation',
      message: 'Open Equation mode?',
      targetMode: 'equation',
      carryLatex: 'x=1',
      warnings: [],
    });
  });

  it('creates checked current results and refuses actions of a retired version', () => {
    const one = mathValue('1', 1);
    const document = canonicalDocumentFixture({
      outcomeKind: 'success',
      title: 'Typed result',
      primary: { kind: 'math', value: one },
      warnings: [],
    });
    const outcome = createCanonicalRuntimeResult(document, { actions: [sendAction('equation', one)] });
    expect(requireCanonicalRuntimeOutcome(structuredClone(outcome))).toEqual(outcome);
    for (const version of [undefined, 1, 2, 6, 8]) {
      expect(validateCanonicalRuntimeOutcome({
        kind: 'success',
        canonicalResult: document,
        actions: [{ ...(version === undefined ? {} : { version }), kind: 'send', target: 'equation', math: one }],
      })).toMatchObject({
        ok: false,
        failure: { reason: 'action-version-mismatch', path: '$.actions[0].version' },
      });
    }
  });

  it('refuses a result document of a retired or future version', () => {
    const document = canonicalDocumentFixture({ outcomeKind: 'success', title: 'Typed result', primary: { kind: 'math', value: mathValue('1', 1) }, warnings: [] });
    for (const version of [1, 2, 6, 8]) {
      expect(validateCanonicalRuntimeOutcome({ kind: 'success', canonicalResult: { ...document, version } }))
        .toMatchObject({ ok: false, failure: { reason: 'invalid-document' } });
    }
  });

  it('rejects document-kind mismatch and free-standing action LaTeX', () => {
    expect(validateCanonicalRuntimeOutcome({
      ...successOutcome(),
      kind: 'error',
    })).toMatchObject({
      ok: false,
      failure: { reason: 'invalid-outcome', path: '$.kind' },
    });
    expect(validateCanonicalRuntimeOutcome({
      ...successOutcome(),
      actions: [{ version: 7, kind: 'send', target: 'equation', latex: 'x=4' }],
    })).toMatchObject({
      ok: false,
      failure: { reason: 'invalid-action', path: '$.actions[0]' },
    });
  });

  it('rejects invalid action MathJSON, undeclared fields, and action-count overflow', () => {
    expect(validateCanonicalRuntimeOutcome({
      ...successOutcome(),
      actions: [{
        version: 7,
        kind: 'send',
        target: 'equation',
        math: { canonicalLatex: 'x=4', mathJson: () => 4 },
      }],
    })).toMatchObject({ ok: false });
    expect(validateCanonicalRuntimeOutcome({
      ...successOutcome(),
      displayLatex: '4',
    })).toMatchObject({
      ok: false,
      failure: { reason: 'invalid-outcome' },
    });
    expect(validateCanonicalRuntimeOutcome({
      ...successOutcome(),
      actions: Array.from({ length: CANONICAL_RUNTIME_OUTCOME_MAX_ACTIONS + 1 }, () => ({
        version: 7,
        kind: 'send',
        target: 'equation',
        math: { canonicalLatex: 'x=4' },
      })),
    })).toMatchObject({
      ok: false,
      failure: { reason: 'invalid-action', path: '$.actions' },
    });
  });

  it('fails closed on cyclic or non-plain worker payloads', () => {
    const cyclic: Record<string, unknown> = {};
    cyclic.self = cyclic;
    expect(validateCanonicalRuntimeOutcome(cyclic)).toMatchObject({
      ok: false,
      failure: { reason: 'cyclic-value' },
    });
    expect(validateCanonicalRuntimeOutcome(new (class RuntimePayload {})())).toMatchObject({
      ok: false,
      failure: { reason: 'non-plain-object' },
    });
  });
});
