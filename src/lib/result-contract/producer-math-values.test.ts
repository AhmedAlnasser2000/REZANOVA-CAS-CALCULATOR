import { describe, expect, it } from 'vitest';
import { createCalculusResultOutcome } from '../calculus/workspace/result-document';
import type { ResultProducerDraft } from '../../types/calculator';
import {
  canonicalMathValueFromProof,
  declareProducerOwnedAnswerMathJson,
  proveAnswerMathJson,
} from './proven-answer-mathjson';
import { requireCanonicalResultAuthority } from './native-result';

const proof = proveAnswerMathJson({
  canonicalLatex: 'x=1',
  candidate: declareProducerOwnedAnswerMathJson({
    mathJson: ['Equal', 'x', 1],
    owner: 'calculus',
    routeId: 'calculus.integrals',
    source: 'workspace-adapter-test',
  }),
});
if (!proof.ok) throw new Error(proof.failure.message);
const primaryMath = canonicalMathValueFromProof(proof.evidence);
const options = { mathValues: { primaryMath } } as const;
const success = {
  kind: 'success' as const,
  title: 'Typed producer value',
  exactLatex: 'x=1',
  warnings: [],
};

function expectNativeProvenPrimary(
  outcome: Exclude<ResultProducerDraft, { kind: 'prompt' }>,
) {
  expect(outcome.canonicalResult?.primaryMath).toEqual(primaryMath);
  expect(requireCanonicalResultAuthority(outcome, 'Producer math-value test')
    .canonicalResult).toBeDefined();
}

describe('workspace canonical producer math values', () => {
  it('passes direct proven values through the Calculus owner', () => {
    expectNativeProvenPrimary(createCalculusResultOutcome(success, options));
  });
});
