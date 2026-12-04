import { describe, expect, it } from 'vitest';
import {
  buildSimplifyReadbackPolicy,
  preservedFactsFromDomainConstraints,
  preservedFactsFromDomainHazards,
  SIMPLIFY_EQUIVALENCE_TRUST_LEVELS,
  SIMPLIFY_FORM_INTENTS,
} from './simplify-policy';

describe('simplify-policy', () => {
  it('locks the bounded form-intent vocabulary for SIMPLIFY-CORE0', () => {
    expect(SIMPLIFY_FORM_INTENTS).toEqual([
      'preserve',
      'canonical',
      'readable',
      'factored',
      'expanded',
      'canceled',
      'partial-fraction',
    ]);
  });

  it('locks the bounded equivalence-trust vocabulary', () => {
    expect(SIMPLIFY_EQUIVALENCE_TRUST_LEVELS).toEqual([
      'exact-normalized',
      'derivative-verified',
      'numeric-confidence',
      'display-only',
      'blocked',
    ]);
  });

  it('dedupes preserved facts and notes without rewriting expressions', () => {
    const policy = buildSimplifyReadbackPolicy({
      formIntent: 'partial-fraction',
      equivalenceTrust: 'derivative-verified',
      preservedFacts: [
        { kind: 'denominator-exclusion', expressionLatex: 'x-1' },
        { kind: 'denominator-exclusion', expressionLatex: 'x-1' },
        { kind: 'domain-hazard', hazard: 'denominator-nonzero' },
      ],
      notes: [
        'Readable partial fraction form.',
        'Readable partial fraction form.',
        '',
      ],
    });

    expect(policy).toEqual({
      formIntent: 'partial-fraction',
      equivalenceTrust: 'derivative-verified',
      preservedFacts: [
        { kind: 'denominator-exclusion', expressionLatex: 'x-1' },
        { kind: 'domain-hazard', hazard: 'denominator-nonzero' },
      ],
      notes: ['Readable partial fraction form.'],
    });
  });

  it('maps domain constraints and hazards into preserved policy facts', () => {
    expect(preservedFactsFromDomainConstraints([
      { kind: 'nonzero', expressionLatex: 'x^2-1' },
    ])).toEqual([
      { kind: 'denominator-exclusion', expressionLatex: 'x^2-1' },
    ]);

    expect(preservedFactsFromDomainHazards([
      'denominator-nonzero',
      'denominator-nonzero',
      'log-argument-positive',
    ])).toEqual([
      { kind: 'domain-hazard', hazard: 'denominator-nonzero' },
      { kind: 'domain-hazard', hazard: 'log-argument-positive' },
    ]);
  });
});
