// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Independent replay tests forbid every search/derivative producer in the tower. */
import { vi } from 'vitest';
import { DifferentialField } from '../differential-field';
import * as rde from '../recursive-rde';
import * as degree from '../recursive-rde-degree';
import * as polynomial from '../recursive-rde-polynomial';
import * as limited from '../recursive-limited-integration';
import * as relations from '../recursive-logarithmic-relations';
import * as membership from '../recursive-logarithmic-membership';
import * as admission from '../recursive-differential-admission';
import * as factor from '../recursive-polynomial-factorization';
import * as linear from '../linear-system';
import * as roots from '../recursive-integer-roots';
import * as integerRoots from '../rde-integer-roots';
import * as derivative from '../differential-derivative';
import * as rationalRde from '../rational-parametric-rde';
import * as rationalRelations from '../rational-logarithmic-relations';
import * as structuredAdmission from '../structured-differential-admission';
import * as transcendental from '../transcendental-decision';
import * as transcendentalPrimitive from '../transcendental-primitive';
export function disableRecursiveProducers(): void {
  const forbidden = () => { throw Error('producer invoked during independent recursive replay'); };
  vi.spyOn(rde, 'solveRecursiveParametricRde').mockImplementation(forbidden);
  vi.spyOn(rde, 'solveRecursiveParametricRdeWithin').mockImplementation(forbidden);
  vi.spyOn(rde, 'solveRecursiveParametricRdeFrames').mockImplementation(forbidden);
  vi.spyOn(rde, 'solveRecursiveHomogeneousRdeWithin').mockImplementation(forbidden);
  vi.spyOn(rde, 'solveRecursiveHomogeneousReductionWithin').mockImplementation(forbidden);
  vi.spyOn(rde, 'solveRecursiveHomogeneousRdeFrames').mockImplementation(forbidden);
  vi.spyOn(rde, 'solveRecursiveHomogeneousReductionFrames').mockImplementation(forbidden);
  vi.spyOn(degree, 'boundRecursiveDegree').mockImplementation(forbidden);
  vi.spyOn(degree, 'boundRecursiveDegreeWithin').mockImplementation(forbidden);
  vi.spyOn(degree, 'boundRecursiveDegreeFrames').mockImplementation(forbidden);
  vi.spyOn(polynomial, 'solveRecursivePolynomial').mockImplementation(forbidden);
  vi.spyOn(polynomial, 'solveRecursivePolynomialFrames').mockImplementation(forbidden);
  vi.spyOn(limited, 'solveRecursiveLimitedIntegration').mockImplementation(forbidden);
  vi.spyOn(limited, 'solveRecursiveLimitedIntegrationWithin').mockImplementation(forbidden);
  vi.spyOn(limited, 'solveRecursiveLimitedIntegrationFrames').mockImplementation(forbidden);
  vi.spyOn(relations, 'solveRecursiveLogarithmicDerivativeRelations').mockImplementation(forbidden);
  vi.spyOn(relations, 'solveRecursiveLogarithmicRelationsWithin').mockImplementation(forbidden);
  vi.spyOn(membership, 'solveRecursiveLogarithmicMembershipWithin').mockImplementation(forbidden);
  vi.spyOn(admission, 'certifyRecursiveDifferentialExtension').mockImplementation(forbidden);
  vi.spyOn(structuredAdmission, 'certifyStructuredDifferentialExtension').mockImplementation(forbidden);
  vi.spyOn(structuredAdmission, 'certifyStructuredDifferentialExtensionWithin').mockImplementation(forbidden);
  vi.spyOn(transcendental, 'produceTranscendentalCandidate').mockImplementation(forbidden);
  vi.spyOn(transcendental, 'produceTranscendentalCandidateWithin').mockImplementation(forbidden);
  vi.spyOn(transcendental, 'produceTranscendentalCandidateFrames').mockImplementation(forbidden);
  vi.spyOn(transcendental, 'integrateTranscendental').mockImplementation(forbidden);
  vi.spyOn(transcendental, 'integrateTranscendentalWithin').mockImplementation(forbidden);
  vi.spyOn(transcendentalPrimitive, 'differentiateTranscendentalPrimitive').mockImplementation(forbidden);
  vi.spyOn(transcendentalPrimitive, 'differentiateTranscendentalPrimitiveWithin').mockImplementation(forbidden);
  vi.spyOn(factor, 'factorRecursivePolynomial').mockImplementation(forbidden);
  vi.spyOn(factor, 'factorRecursivePolynomialWithin').mockImplementation(forbidden);
  vi.spyOn(linear, 'solveLinearSystem').mockImplementation(forbidden);
  vi.spyOn(roots, 'integerRootsRecursive').mockImplementation(forbidden);
  vi.spyOn(integerRoots, 'positiveIntegerRoots').mockImplementation(forbidden);
  vi.spyOn(derivative, 'differentiate').mockImplementation(forbidden);
  vi.spyOn(derivative, 'differentiateWithin').mockImplementation(forbidden);
  vi.spyOn(derivative, 'composeDifferentialDerivative').mockImplementation(forbidden);
  vi.spyOn(rationalRde, 'solveRationalParametricRde').mockImplementation(forbidden);
  vi.spyOn(rationalRelations, 'solveRationalLogarithmicDerivativeRelations').mockImplementation(forbidden);
  vi.spyOn(DifferentialField, 'certified').mockImplementation(forbidden);
}
