# PORT3 G0: scope by execution

Measured on 2026-12-04 at `1e9cc3c3` with Node's built-in V8 coverage (`NODE_V8_COVERAGE`, no new dependency). The scripts stay outside git (`.task_tmp/port3-g0/`).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## Method

- **The run:** PORT3's kernel tests through Vitest with worker threads (`--pool=threads`; forked workers exit without writing their coverage).
  - 46 test files: the transcendental, logarithmic, limited-integration, recursive, compact, parametric-RDE, integer-root, admission, restriction, hyperexponential and recursive-factorization tests.
  - 594 tests pass, in 154 s.
  - `construction-height-transcendental` stays out: construction height is PORT4's, and the file takes about 400 s.
- **Counting:** a file counts as executed only when one of its own functions ran. The script's top level and Vitest's module wrapper run whenever a file is only imported, so they are skipped. (Counting them had first shown the algebraic-number files as run: they are imported, never called.)
- **Attribution:** each test file was also run on its own.
  - `decision-candidate` runs 76 PORT4 files: it tests a module shared with the algebraic decision.
  - `rational-logarithmic-membership` tests a module that only PORT4 imports.

  Both leave the measurement. The other 44 files run no PORT4 file.
- **Already ported:** PORT1's and PORT2's G0 tables of executed files, plus the 7 factorization files PORT1 added for readability.

## Result

- **To port: 59 files, 5,328 code lines.**
  - 9 of PORT1's deferred files (909 lines): factorization over towers.
  - 34 of PORT2's closure (3,376 lines), the ones PORT2's G0 moved here: the logarithmic decision, limited integration, the parametric and recursive RDE, tower admission.
  - 16 of PORT3's slice (1,043 lines): the transcendental decision and its evidence.
- **Already in Rust and run again:** 75 files. 24 of them run functions that PORT1's and PORT2's paths never ran (second table).
- **Saved formats:** 39 files (2,105 lines) run, and are not ported.
- **Never run:**
  - 15 of PORT1's deferred files, all algebraic-number arithmetic: algebraic-field, rational-modular-gcd, number-field-modular-gcd, number-field-modular-image, modular-coefficient-polynomial, number-field-modular-ring, nested-modular-ring, modular-arithmetic-frames, algebraic-factorization, number-field-polynomial-norm, algebraic-derivative, algebraic-proof-reuse, number-field-polynomial-resultant, number-field-modular-resultant, modular-coefficient-matrix. They stay deferred to PORT4 (owner, 2026-12-04).
  - 4 of PORT2's closure: decision-candidate, recursive-rde-types, exponential-sum-types, exponential-normalization-types.
- **No TypeScript front end builds towers** from written integrals; the corpus is exported from the fixture towers as data.
- **The import cycle:** about 34 of the 59 files form one import cycle through the parent field (the recursive RDE, admission, limited integration and the decision).

## The 59 files to port

| File | From | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `arithmetic-matrix` | PORT1 deferred | 68 | freezeExactMatrix, matrixAllocation |
| `compact-rational-linear` | PORT3 | 126 | dot, freeCoordinates, rankSelection, solveCompactRationalLinearSystem, solveCompactRationalLinearSystemWithin, validate, verifyCompactRationalLinearSystem, verifyCompactRationalLinearSystemWithin |
| `compact-recursive-limited` | PORT3 | 51 | completeCompactRecursiveLimitedIntegrationWithin, solveCompactRecursiveLimitedIntegration, solveCompactRecursiveLimitedIntegrationWithin, verifyCompactRecursiveLimitedIntegration, verifyCompactRecursiveLimitedIntegrationWithin |
| `compact-recursive-rde` | PORT3 | 63 | completeCompactRecursiveParametricRdeWithin, solveCompactRecursiveParametricRde, solveCompactRecursiveParametricRdeWithin, verifyCompactRecursiveHomogeneousRdeWithin, verifyCompactRecursiveParametricRde, verifyCompactRecursiveParametricRdeWithin |
| `differential-proof-bounds` | moved from PORT2 | 9 | differentialProofBounds |
| `factorization-modular` | PORT1 deferred | 178 | <instance_members_initializer>, FactorModularRing, FactorPrimeField, add, assert, bind, derivative, divide, equal, inverse, isFactorPrime, make, modularBezout, monic, multiply, multiplyMod, one, plus, powMod, residue, scale, subtract, times, verifyFactorPrime, verifyModularBezout, x, zero |
| `factorization-multivariate` | PORT1 deferred | 219 | choose, factorMultivariatePolynomial, leading, liftMultivariate, localInput, localProduct, multivariateFactorLeaves, normBound, recover, recoveredRaw, seedInverses, validatePrimitive, verifyLocal, verifyMultivariateCoverage, verifyMultivariateFactorTree, verifyRecovery |
| `factorization-sparse` | PORT1 deferred | 70 | factorPartialDegrees, factorSpecializationPoints, shiftFactorPolynomial, sparseFactorDivide, specializeFactorPolynomial, verifySparseFactorDivision |
| `factorization-sparse-square-free` | PORT1 deferred | 67 | power, sparseFactorDerivative, sparseFactorPrimitive, sparseFactorSquareFree, verifySparseFactorPrimitive, verifySparseFactorSquareFree |
| `fraction-arithmetic-frames` | PORT1 deferred | 84 | fractionArithmeticFrames, monomial, normalize, order, remove, shift |
| `logarithmic-rational-bridge` | moved from PORT2 | 11 | embedRationalPrimitive, verifyRationalPrimitiveEmbedding |
| `logarithmic-rational-conditions` | moved from PORT2 | 12 | logarithmicConditions, verifyLogarithmicConditions |
| `logarithmic-rational-decision` | moved from PORT2 | 137 | checkLogarithmicRationalCandidateWithin, integrateLogarithmicRational, logarithmicResidueTerms, produceLogarithmicRationalCandidateWithin, sameTerms, verifyLogarithmicRationalDecision, verifyLogarithmicRationalDecisionWithin |
| `logarithmic-rational-domain` | moved from PORT2 | 18 | LogarithmicRationalDomain, assertLogarithmicRationalDomain, requireLogarithmicField |
| `logarithmic-rational-hermite` | moved from PORT2 | 17 | logarithmicHermite, verifyLogarithmicHermite |
| `logarithmic-rational-polynomial` | moved from PORT2 | 92 | logarithmicBaseValue, logarithmicCorrection, reduceLogarithmicPolynomial, verifyLogarithmicPolynomial |
| `logarithmic-rational-primitive` | moved from PORT2 | 27 | differentiateLogarithmicPrimitive, logarithmicLogTerm, logarithmicPrimitive, verifyLogarithmicPrimitive |
| `logarithmic-rational-residue` | moved from PORT2 | 11 | logarithmicResidues, verifyLogarithmicResidues |
| `logarithmic-rational-selection` | PORT3 | 15 | anonymous functions only |
| `modular-rational-reconstruction` | PORT1 deferred | 23 | modularRationalReconstruction |
| `ordered-restrictions` | moved from PORT2 | 137 | concatenateRestrictions, emptyRestrictions, mapRestrictions, materializeRestrictions, nodeKind, prefixRestrictions, record, restrictionEntries, restrictionEntry, restrictionRoot, restrictionSequence, someRestriction, verifyOrderedRestrictions, visit |
| `polynomial-arithmetic-frames` | PORT1 deferred | 75 | polynomialAddFrames, polynomialBezoutFrames, polynomialDivideFrames, polynomialExactDivideFrames, polynomialGcdFrames, polynomialMultiplyFrames, polynomialNegateFrames, polynomialScaleFrames, polynomialSubtractFrames |
| `rational-limited-integration` | moved from PORT2 | 232 | check, coefficientSystem, combination, commonDenominator, familyPair, inputs, limitedIntegrationDomain, matrixStorage, native, normalization, reduce, sameVector, solveRationalLimitedIntegration, verifyCommon, verifyNormalization, verifyRationalLimitedIntegration, verifyWithin |
| `rational-logarithmic-relations` | moved from PORT2 | 129 | combination, constraint, denominator, projectedSystem, radicalValuations, solveRationalLogarithmicDerivativeRelations, validate, verifyRationalLogarithmicDerivativeRelations, verifyRationalLogarithmicRelationsWithin |
| `rational-padic-matrix` | PORT3 | 79 | integerRows, invertRationalBlockPadicWithin, isInverse, modularInverse |
| `rational-parametric-rde` | moved from PORT2 | 202 | checkClearing, checkPolynomial, clear, fraction, input, matrix, pair, polynomial, sameMatrix, scalar, solveRationalParametricRde, target, value, verifyRationalParametricRde, verifyRationalParametricRdeWithin |
| `rde-integer-roots` | moved from PORT2 | 134 | cauchy, check, evaluateInteger, positiveIntegerRoots, scalarSign, squareFreePart, variation, verifyIntegerRoots |
| `recursive-certified-tower` | moved from PORT2 | 127 | <instance_members_initializer>, CertifiedTowerView, assertCertifiedTower, base, firstLevel, keys, rationalFunctions, recursive, structuredWithin, verifyCertifiedTower, verifyCertifiedTowerWithin, verifyTowerEvidence |
| `recursive-coefficient-system` | moved from PORT2 | 121 | coefficient, descendCoefficientSystem, descendCoefficientSystemWithin, matrixCapacity, rationalRows, samePowers, support, validate, verifyCoefficientSystem, verifyCoefficientSystemWithin |
| `recursive-conditions` | moved from PORT2 | 62 | certifiedTowerConditionSources, entry, recursiveConditions, subtreesWithin, verifyRecursiveConditions |
| `recursive-constant-extraction` | moved from PORT2 | 40 | extractRecursiveConstant, verifyRecursiveConstantExtraction |
| `recursive-differential-admission` | moved from PORT2 | 128 | certifyRecursiveDifferentialExtension, invariant, rate, recursiveConstructionArgument, recursiveConstructionIsHyper, sources, validate, verifyRecursiveAdmissionEvidenceWithin, verifyRecursiveDifferentialAdmissionWithin, verifyRecursiveDifferentialExtension |
| `recursive-hyperexponential-resonance` | moved from PORT2 | 69 | admissionCoordinates, projection, rationalRatio, solveHyperexponentialResonance, verifyHyperexponentialResonance |
| `recursive-integer-roots` | moved from PORT2 | 79 | comparisonInput, integerRootsRecursive, polynomialIn, reflected, verifyRecursiveIntegerRoots, verifyRecursiveIntegerRootsWithin |
| `recursive-limited-integration` | moved from PORT2 | 122 | normalizeRecursiveLimitedPair, recursiveLimitedConditionSources, recursiveLimitedProjectionSystem, solveRecursiveLimitedIntegration, solveRecursiveLimitedIntegrationFrames, solveRecursiveLimitedIntegrationWithin, verifyRecursiveLimitedFamilyMappingWithin, verifyRecursiveLimitedIntegration, verifyRecursiveLimitedIntegrationFrames, verifyRecursiveLimitedIntegrationWithin |
| `recursive-logarithmic-descent` | moved from PORT2 | 119 | constantCombination, constraints, derivativePolynomial, fraction, nativePolynomial, produceLogarithmicDescent, values, verifyLogarithmicDescent |
| `recursive-logarithmic-membership` | moved from PORT2 | 50 | project, solveRecursiveLogarithmicMembership, solveRecursiveLogarithmicMembershipWithin, verifyRadicalRelationMapping, verifyRecursiveLogarithmicMembership, verifyRecursiveLogarithmicMembershipWithin |
| `recursive-logarithmic-relations` | moved from PORT2 | 164 | conditionSources, liftedFactor, lowerInputs, projected, recursiveBasis, recursiveFactors, sameRelation, scalar, solveRecursiveLogarithmicDerivativeRelations, solveRecursiveLogarithmicRelationsWithin, validate, vectorCombination, verifyRecursiveLogarithmicDerivativeRelations, verifyRecursiveLogarithmicRelationsWithin |
| `recursive-polynomial-factorization` | PORT1 deferred | 125 | checkFactor, factorRecursivePolynomial, factorRecursivePolynomialWithin, power, rationalInput, verifyRecursiveFactorizationInternal, verifyRecursivePolynomialFactorization |
| `recursive-rde` | moved from PORT2 | 191 | independenceSystem, producedPair, recursiveRdeAffinePairWithin, recursiveRdeConditionSources, recursiveRdeSliceSystemWithin, solveRecursiveHomogeneousRdeFrames, solveRecursiveHomogeneousReductionFrames, solveRecursiveHomogeneousReductionWithin, solveRecursiveParametricRde, solveRecursiveParametricRdeFrames, solveRecursiveParametricRdeWithin, validate, verifyRecursiveAffineFamilyMappingWithin, verifyRecursiveHomogeneousRdeFrames, verifyRecursiveHomogeneousReductionFrames, verifyRecursiveHomogeneousReductionWithin, verifyRecursiveParametricRde, verifyRecursiveParametricRdeFrames, verifyRecursiveParametricRdeWithin |
| `recursive-rde-degree` | moved from PORT2 | 88 | boundRecursiveDegree, boundRecursiveDegreeFrames, boundRecursiveDegreeWithin, data, limitedDegree, upper, verifyRecursiveDegreeBound, verifyRecursiveDegreeBoundFrames, verifyRecursiveDegreeBoundWithin |
| `recursive-rde-denominator` | moved from PORT2 | 115 | boundRecursiveDenominator, denominator, poleBound, primeList, specialAlpha, verifyRecursiveDenominatorBound |
| `recursive-rde-equation` | moved from PORT2 | 41 | recursivePolynomialEquation, verifyRecursivePolynomialEquation |
| `recursive-rde-family` | moved from PORT2 | 55 | homogeneousPolynomialConstraints, nativeCombination, polynomialCombination, rationalInOwner, rationalVectorCombination, verifyRecursiveRdePair |
| `recursive-rde-normalization` | moved from PORT2 | 73 | actualPolynomialPower, gauge, normalizeRecursiveRde, primeList, verifyRecursiveWeakNormalization |
| `recursive-rde-poles` | moved from PORT2 | 114 | checkedDerivativePolynomial, fractionValuation, indicial, normalPoleResonance, polynomialValuation, positiveRoot, recursiveFraction, recursivePolynomialValue, verifyFractionValuation, verifyNormalPoleResonance, verifyPolynomialValuation |
| `recursive-rde-polynomial` | moved from PORT2 | 235 | coefficientAt, constrain, degree, finish, initial, monomial, produceSpde, remap, removeCorrections, replayCoefficient, replaySpde, scalarEquation, solveRecursivePolynomialFrames, verifyConstraint, verifyRecursivePolynomialSolutionFrames |
| `restriction-classification` | PORT3 | 34 | advance, classifyRestrictions, embedClassifiedRestrictions, key |
| `structured-differential-admission` | moved from PORT2 | 215 | certifyStructuredDifferentialExtensionWithin, checkEvidence, constructionShape, levels, previousArgument, requireImmutableStructuredAdmission, sources, structuredAdmissionSystem, validate, verifyStructuredAdmissionEvidenceWithin, verifyStructuredDifferentialAdmissionWithin |
| `transcendental-artifact` | PORT3 | 49 | artifactBody, compactTranscendentalArtifactBody, compactTranscendentalCodecEnvelopeWithin, envelope, transcendentalArtifactBody, transcendentalCodecEnvelopeWithin, transcendentalEnvelope |
| `transcendental-bridge` | PORT3 | 45 | convert, embedTranscendentalPrimitiveWithin, embedTranscendentalRationalPrimitiveWithin, rationalBase, verifyTranscendentalPrimitiveEmbedding, verifyTranscendentalRationalEmbedding |
| `transcendental-conditions` | PORT3 | 44 | transcendentalConditions, verifyTranscendentalConditions, verifyTranscendentalRestrictionSequence |
| `transcendental-decision` | PORT3 | 186 | add, base, checkObstruction, checkTranscendentalCandidateFrames, checkTranscendentalCandidateWithin, integrateTranscendental, integrateTranscendentalFrames, integrateTranscendentalWithin, logs, obstruction, produceTranscendentalCandidate, produceTranscendentalCandidateFrames, produceTranscendentalCandidateWithin, sameTerms, transcendentalDecisionConditions, verifyTranscendentalDecision, verifyTranscendentalDecisionFrames, verifyTranscendentalDecisionWithin, verifyTranscendentalResiduePrefixWithin |
| `transcendental-elementary-evidence` | PORT3 | 56 | candidate, checkCompactTranscendentalCandidate, checkCompactTranscendentalCandidateWithin, produceCompactTranscendentalCandidate, produceCompactTranscendentalCandidateWithin, verifyCompactTranscendentalElementary, verifyCompactTranscendentalElementaryWithin |
| `transcendental-laurent` | PORT3 | 64 | extractTranscendentalLaurent, reduceTranscendentalLaurentWithin, transcendentalMonomial, verifyTranscendentalLaurent, verifyTranscendentalLaurentFamily |
| `transcendental-negative-evidence` | PORT3 | 111 | checkCompactTranscendentalDecisionCandidate, checkCompactTranscendentalDecisionCandidateWithin, compactTranscendentalNegativeFrames, compactTranscendentalNegativeWithin, produceCompactTranscendentalDecisionCandidate, produceCompactTranscendentalDecisionCandidateWithin, verifyCompactTranscendentalNegative, verifyCompactTranscendentalNegativeFrames, verifyCompactTranscendentalNegativeWithin |
| `transcendental-polynomial` | PORT3 | 62 | correction, reduceTranscendentalPolynomialWithin, transcendentalParentValue, verifyTranscendentalPolynomial, verifyTranscendentalPolynomialFamily |
| `transcendental-primitive` | PORT3 | 35 | differentiateTranscendentalPrimitive, differentiateTranscendentalPrimitiveWithin, transcendentalLogTerm, transcendentalLogTermWithin, transcendentalPrimitive, transcendentalPrimitiveWithin, verifyTranscendentalPrimitive, verifyTranscendentalPrimitiveWithin |
| `transcendental-residue` | PORT3 | 23 | transcendentalResiduesWithin, verifyTranscendentalResidues |

## Functions newly run in files already in Rust

Measured against PORT1's and PORT2's tables; class field initializers are left out.

| File | Code lines | Functions that PORT1 and PORT2 never ran |
| --- | ---: | --- |
| `decision-wire-algebra` | 132 | division, squareFreeEvidence |
| `differential-admission` | 205 | buildExponential, buildLogarithm, conditions, copyAdmission, decomposition, parts, power, scalarValue, unsupported, verifyAdmission |
| `differential-derivative` | 96 | differentiate, verifyDerivative |
| `differential-field` | 244 | arithmeticFrames, certified, formal, read, subtract |
| `differential-owner-chain` | 32 | index |
| `execution` | 139 | exhaust |
| `field` | 65 | subtract |
| `first-level-rational-primitive` | 128 | firstLevelPrimitiveWithin |
| `fraction-coefficient` | 21 | isRationalCoefficient |
| `hermite-reduction` | 14 | verifyHermite |
| `hyperexponential-decision` | 108 | denominator, inputs, integrateHyperexponential, verify, verifyHyperexponentialDecision |
| `multivariate-gcd` | 164 | multivariateContent, transition, verifyMultivariateContent |
| `owned-arithmetic-frames` | 32 | arithmeticRequest, enter, registerOwnedArithmetic, runOwnedArithmetic |
| `owned-validation` | 89 | enter, immutableExactEvidenceWithin, requireImmutableExactEvidence, retainImmutableExactEvidence |
| `polynomial` | 108 | assertPolynomialRingOwner |
| `rational-decision-internal` | 53 | checkRationalCandidateWithin, integrateRationalWithin, verifyRationalDecisionWithin |
| `rational-gcd-evidence` | 31 | checkedRationalGcdPrimeField, field, rationalGcdPrimeFields, recordRationalGcdEvidence, scope |
| `rde-algebra` | 100 | nestedInputs |
| `rde-denominator` | 113 | maximum, resonance |
| `recursive-artifact-graph` | 202 | atom, blockIndex, list, packRecursiveArtifactGraph, packRecursiveArtifactGraphBlocksWithin, record, unpackGraphBlocksWithin, unpackRecursiveArtifactGraph |
| `recursive-procedure-reuse` | 69 | contains, get, recursiveProcedureKey, retain, scopeWithin, valueKey |
| `scoped-proof` | 52 | remove |
| `stack-codec` | 114 | encodeStackCodecGraph, get, handle, memoStackCodec |
| `transcendental-domain` | 68 | TranscendentalDomain, UnsupportedTranscendentalTower, requireExpLogTowerWithin |
