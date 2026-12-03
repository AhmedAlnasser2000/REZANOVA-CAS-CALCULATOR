# PORT1 G0: scope by execution

Measured on 2026-12-03 at `b3e75a0d` with Node's built-in V8 coverage (`NODE_V8_COVERAGE`, no new dependency). New Integration's real service (`executeIntegration`: solve, verify, export) ran on the rational corpus, and each saved artifact was replayed (`action: 'verify'`). The scripts stay outside git.

## The corpus run

- **The cases:** 55 in total.
  - 9 of New Integration's test inputs;
  - the 10 rational performance fixtures of `INTEGRATION-PERFORMANCE1`;
  - 12 structured families: repeated factors, irreducible quadratics, rational and irrational residues, degree loss;
  - 24 seeded random rational functions (seed 20261203).
- **Results:** 52 solved, verified and replayed as rational antiderivatives. 3 stopped at the TypeScript kernel's 2,048-bit integer cap during verification (`resource-limit: integer-product-bits`): `\int \frac{1}{x^{7}-x-1}\,dx`; `\int \frac{x^{3}+x^{2}+4x-4}{-3x^{5}-x^{4}-3x^{3}-3x^{2}-5x+4}\,dx`; `\int \frac{5x-5}{-x^{5}+2x^{4}+4x^{3}+4x^{2}+2x+3}\,dx`. The Rust kernel has no size caps (PORT-DESIGN1 §6), so these may become answers that are better than the referee.

## PORT1's measured scope

- **The closure's files the rational path executes:** 49 of 85, 4188 code lines (of 7,847).
- **From PORT2's closure, the rational path also executes** the classification part of exponential normalization (every input is classified before rational routing), the linear-system solver and the procedure-reuse table: linear-system, recursive-procedure-reuse, exponential-normalization, exponential-normalization-basis, exponential-normalization-expression, exponential-normalization-classification, exponential-normalization-wire, exponential-normalization-wire-values.
- **Added for G4 (readability), although the decision path never runs it:** univariate factorization over Q (factorization-rational, factorization-integer, factorization-finite, factorization-local, factorization-square-free, factorization-domain, factorization-conversion; 769 code lines). The TypeScript factorizer then serves as a test oracle.
- **Deferred to the slice whose path executes it** (measured again at that slice's G0): the other 29 never-executed files (algebraic-field, differential-derivative, differential-coefficient-order, rational-modular-gcd, factorization-modular, number-field-modular-gcd, modular-rational-reconstruction, number-field-modular-image, modular-coefficient-polynomial, number-field-modular-ring, nested-modular-ring, modular-arithmetic-frames, fraction-arithmetic-frames, polynomial-arithmetic-frames, algebraic-factorization, recursive-polynomial-factorization, factorization-multivariate, factorization-sparse, factorization-sparse-square-free, number-field-polynomial-norm, algebraic-derivative, algebraic-proof-reuse, number-field-polynomial-resultant, number-field-modular-resultant, arithmetic-matrix, modular-coefficient-matrix, rational-decision, rational-decision-wire, hermite-wire).

## Executed functions, per file

| File | Code lines | Functions executed on the rational path |
| --- | --- | --- |
| `algebraic-artifact-edges` | 24 | packAlgebraicArtifactEdges, unpackAlgebraicArtifactEdges |
| `algebraic-artifact-keys` | 68 | atom, compact, expand, keySignature, packAlgebraicArtifactData, read, unpackAlgebraicArtifactData |
| `arithmetic-linear` | 166 | apply, augmented, dot, freezeRows, perform, solveArithmeticLinearSystem, verifyArithmeticLinearSolution |
| `artifact-bounds` | 67 | charge, checkArtifactBounds, enter, inspectExactArtifact, optionalArtifactExport, string |
| `constant-rational-hermite` | 95 | reduceConstantRationalHermite, verifyConstantRationalHermite |
| `decision-wire-algebra` | 132 | array, bezout, check, decode, encode, finish, fraction, integer, list, literal, numerator.numerator, optional, polynomial, prsEvidence, quotientElement, record, scalar, structure, unitEvidence |
| `differential-admission` | 205 | requireRationalVariable |
| `differential-field` | 244 | DifferentialField, add, assert, assertDifferentialFieldOwner, checkDifferentialBounds, embed, equal, exactDivide, extend, fraction, fromInteger, generator, inverse, isZero, make, multiply, negate, rationalFunctions, rationals, retainEmbedding, retainUnit, scalar |
| `exact-data-entries` | 17 | exactDataEntries |
| `exact-wire` | 65 | decodePolynomial, decodeRational, decodeScalar, encodePolynomial, encodeRational, encodeScalar, record |
| `execution` | 139 | #alive, #stop, AlgebraError, ExecutionContext, add, allocate, degree, demand, get operationToken, get usage, integer, integerText, multiply, onOperationEnd, operation, quotient, remainder, tick |
| `exponential-normalization` | 124 | fraction, normalizeExponentialExpression, polynomialPower, put, raw, restrictions, verify, verifyExponentialNormalization |
| `exponential-normalization-basis` | 97 | constructExponentialBasis, expected, inputs, lcm, matrix, verifyExponentialBasis |
| `exponential-normalization-classification` | 67 | classifyExponentialFraction, verifyExponentialClassification |
| `exponential-normalization-expression` | 41 | normalizationNodes, visit |
| `exponential-normalization-wire` | 100 | checkSource, decode, decodeExponentialNormalization, encode, encodeExponentialNormalization, evidenceCodec, nodesCodec, sourceCodec |
| `exponential-normalization-wire-values` | 108 | check, decode, encode, normalizationBaseCodec, normalizationContentCodec, normalizationGcdCodec, normalizationInteger, normalizationKind, normalizationLinearCodec, normalizationPolynomialCodec, normalizationText |
| `exponential-sum-bridge` | 44 | binding, check, coefficients, compare, convert, fromRationalPrimitiveInput, toRationalPrimitiveInput |
| `field` | 65 | divide, exactDivide, fromInteger, isZero, requireField, requireIntegralDomain, ringPower |
| `formal-primitive` | 124 | FormalPrimitiveDomain, assert, assertTerm, liftArgument, liftModulusForNorm, liftResidue, make, term, termFromEvidence, transpose, verifyConditions, verifyTerm |
| `fraction-coefficient` | 21 | fractionCoefficient, registerFractionCoefficient, registerRationalCoefficient |
| `hermite-reduction` | 14 | hermiteReduce |
| `linear-system` | 10 | solveLinearSystem, verifyLinearSolution |
| `lrt-reduction` | 153 | lrtInputs, lrtReduce, specializeComponent, verifyLrt |
| `monic-division` | 30 | monicDivide, verifyMonicDivision |
| `multivariate-gcd` | 164 | check, checkContent, checkPseudo, compute, content, lower, multivariateGcd, power, pseudo, verifyMultivariateGcd |
| `multivariate-polynomial` | 141 | MultivariateRing, add, assert, assertMultivariateRing, coefficients, compare, constant, create, equal, exactDivide, isZero, lift, make, monic, multiply, negate, one, outerDegree, outerLeading, scale, subtract, zero |
| `number-field-polynomial-gcd` | 40 | numberFieldPolynomialGcd |
| `owned-arithmetic-frames` | 32 | hasOwnedArithmetic |
| `owned-validation` | 89 | check, known, remember |
| `polynomial` | 108 | PolynomialRing, add, assert, assertStructure, constant, degree, derivative, equal, isZero, leading, make, multiply, negate, one, power, scale, subtract, validate, zero |
| `polynomial-coefficient-identity` | 21 | verifyCoefficientProductSum |
| `polynomial-division` | 100 | division, exactDivide, extendedGcd, polynomialDivide, polynomialGcd, polynomialGcdExecution, verifyBezout, verifyDivision |
| `polynomial-domain` | 69 | PolynomialDomain, add, assert, equal, exactDivide, fromInteger, isZero, multiply, negate |
| `polynomial-linear-power` | 22 | checkedLinearPower, checkedLinearPowerGcd |
| `polynomial-square-free` | 45 | squareFree, verifySquareFree |
| `primitive-euclid` | 89 | clear, compute, divide, lift, normalize, primitive, primitiveExtendedGcd, primitiveExtendedGcdExecution, transition |
| `primitive-verification-internal` | 79 | checkRootLogDerivative, differentiatePrimitiveWithin, differentiateRootLogWithin, verifyPrimitiveDerivativeWithin, verifyPrimitiveWithin, verifyRootLogDerivativeWithin |
| `primitive-wire` | 90 | array, decodePrimitiveInDomain, encodePrimitiveWithin, record |
| `pseudo-division` | 43 | pseudoDivide, verifyPseudoDivision |
| `quotient-algebra` | 128 | SquareFreeQuotientAlgebra, add, analyzeUnit, assert, assertSquareFreeQuotientAlgebraOwner, equal, fromInteger, isZero, make, multiply, negate, verifySplit, verifyUnit |
| `quotient-trace` | 47 | quotientTrace, verifyQuotientTrace |
| `rational` | 75 | assertRational, integerGcd, integerInput, rational, rationalAdd, rationalEqual, rationalInverse, rationalMultiply, rationalNegate |
| `rational-decision-internal` | 53 | produceRationalCandidateWithin |
| `rational-elementary-evidence` | 42 | candidate, checkCompactRationalCandidateWithin, produceCompactRationalCandidateWithin, verifyCompactRationalElementaryWithin |
| `rational-elementary-wire` | 36 | codecs, decodeCompactRationalElementaryWithin, encodeCompactRationalElementaryWithin |
| `rational-function` | 273 | RationalFunctionField, add, assert, assertStructure, derivative, equal, exactDivide, fromCoefficient, fromInteger, inverse, isZero, make, monomial, multiply, negate, order, read, removePower, shift |
| `rational-gcd-evidence` | 31 | hasRationalGcdEvidenceScope |
| `rational-primitive-evidence-codecs` | 18 | decode, encode, rationalPrimitiveDerivativeCodec, termCodec |
| `rational-proof-arithmetic` | 47 | verifyRationalLogIdentity, verifyRationalTrace, verifyRationalUnit |
| `recursive-artifact-graph` | 202 | append, buildRecursiveArtifactGraphWithin, decodeRecursiveArtifactEdgesWithin, encodeRecursiveArtifactEdgesWithin, enter, finish, intern, recursiveArtifactGraphWriterWithin, reference, references, replayRecursiveArtifactGraphWithin, signature |
| `recursive-execution` | 13 | resumeRecursive, runRecursiveExecution |
| `recursive-procedure-reuse` | 69 | (module-level only) |
| `scoped-proof` | 52 | check, immutable |
| `shared-denominator` | 97 | SharedDenominator, add, equal, integer, modulus, multiply, negate, newtonSums, scalar, shifted, subtract, verifyView, view, zeroModulo |
| `stack-codec` | 114 | choiceCodec, codecChild, decode, deferredCodec, encode, enter, execute, finish, mappedCodec, optionalStackCodec, stackCodec |
| `subresultant` | 155 | coefficientDivide, sign, subresultants, verifySubresultants |
