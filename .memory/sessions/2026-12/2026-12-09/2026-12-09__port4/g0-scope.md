# Integration PORT4 G0: scope by execution

Measured on 2026-12-09 at `1435dbdb` with Node's built-in V8 coverage (`NODE_V8_COVERAGE`, no new dependency), as in PORT1–3. The scripts stay outside git (`.task_tmp/port4-g0/`).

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

- **The run:** every kernel test file except the three slow cases (owner: never run again), 216 files, through Vitest with worker threads (forked workers exit without writing their coverage) and the slow lane's limits: 211 pass, the five `*-measurements` files are skipped unless asked for; 1,787 tests, 45 minutes.
- **Counting:** a file counts as executed only when one of its own functions ran (the module's top level and Vitest's wrapper are skipped).
- **Already ported:** PORT1's, PORT2's and PORT3's executed files and the factorization files PORT1 added.
- **Layers:** the imports among the files to port (PORT-DESIGN1's inventory), their import cycles (Tarjan) and longest-path layers; the gates follow them, and no gate imports a later gate's file.

## Result

- **To port: 168 files, 13,673 code lines:** 152 of PORT4's slice (11,877), the 15 algebraic-number files PORT1 deferred (1,737), and `exponential-sum-types` (59).
- **Already in Rust and run again:** 153 files (12,917 lines). **Saved formats run, not ported:** 106 files (5,824 lines). **Never run:** `recursive-rde-types`, `exponential-normalization-types` (types only) and `decision-candidate`.
- **Construction height** has no kernel files of its own: its 15 test files drive the existing modules on deep towers.
- **Import cycles:** 13 files (the positive-characteristic fields and reduced curves), 9 (the algebraic field with its modular GCD, resultant and norm), 2 (the curve and its base change); 29 layers.

## The files to port, by gate


### G2: Algebraic numbers: number-field arithmetic (20 files, 1,994 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-derivative` | PORT1 deferred | 143 | baseDerivative, children, differentiateAlgebraic, differentiateAlgebraicWithin, dual, evaluate, get, remember, retain, verifyAlgebraicChainWithin, verifyAlgebraicDerivative, verifyAlgebraicDerivativeWithin |
| `algebraic-factorization` | PORT1 deferred | 189 | algebraicFactorNormValue, algebraicNormPolynomial, factorAlgebraicPolynomial, factorAlgebraicPolynomialFrames, factorAlgebraicPolynomialWithin, finiteConstantOwner, normInputs, produceAlgebraicFactorNormWithin, translatePolynomial, verifyAlgebraicFactorNormWithin, verifyAlgebraicFactorizationFram… |
| `algebraic-field` | PORT1 deferred | 308 | <instance_members_initializer>, AlgebraicField, UnsupportedAlgebraicDomain, add, algebraicHeight, algebraicOwnerChain, arithmeticFrames, assert, assertAlgebraicOwner, coefficientBinary, constructAlgebraicExtension, constructAlgebraicExtensionWithin, embed, equal, exactDivide, fromEvidence, fromIn… |
| `algebraic-matrix` | PORT4 | 68 | determinantFromInverse, equalExactMatrices, freezeExactMatrix, inverseSystem, invertExactMatrix, matrixAllocation, multiplyExactMatrices, transposeExactMatrix, verifyExactMatrixInverse |
| `algebraic-proof-reuse` | PORT1 deferred | 47 | enter, immutable, reuseAlgebraicVerification |
| `algebraic-reduction-errors` | PORT4 | 4 | requireGoodReduction, verifyGoodReductionClaim |
| `arithmetic-polynomial-module` | PORT4 | 130 | apply, arithmeticModuleCoordinates, arithmeticModuleHermite, copy, dimensions, freezePolynomialMatrix, identity, normalize, perform, verifyArithmeticModuleHermite |
| `modular-arithmetic-frames` | PORT1 deferred | 117 | add, divide, enter, modularExtensionArithmetic, modularRequest, multiply, multiplyMod, registerModularArithmetic, runModularArithmetic, scale, subtract |
| `modular-coefficient-matrix` | PORT1 deferred | 33 | modularCoefficientLuWithin |
| `modular-coefficient-polynomial` | PORT1 deferred | 133 | <instance_members_initializer>, ModularCoefficientPolynomialRing, add, assert, assertStructure, bezout, divide, make, multiply, scale, subtract, verifyBezout |
| `nested-modular-ring` | PORT1 deferred | 89 | #bind, <instance_members_initializer>, NestedModularRing, add, assert, equal, inverse, isZero, make, multiply, negate, one, zero |
| `number-field-artifact` | PORT4 | 22 | encodeNumberFieldEvidenceWithin, numberFieldEvidenceBodyWithin |
| `number-field-modular-gcd` | PORT1 deferred | 122 | bind, certificate, mapPolynomial, produceNumberFieldModularGcd, produceNumberFieldModularGcdWithin, retained, save, source, verifyNumberFieldModularGcd, verifyNumberFieldModularGcdWithin |
| `number-field-modular-image` | PORT1 deferred | 215 | add, assert, bind, composeDescriptor, constructModularImage, coordinates, equal, fromCoordinates, inverse, isZero, multiply, native, negate, numberFieldModularDescriptor, numberFieldModularImage, one, operationDomains, registerImage, zero |
| `number-field-modular-resultant` | PORT1 deferred | 112 | boundary, determinant, produceNumberFieldModularResultant, produceNumberFieldModularResultantWithin, reconstructs, source, sylvester, verifyNumberFieldModularResultant, verifyNumberFieldModularResultantWithin |
| `number-field-modular-ring` | PORT1 deferred | 50 | <instance_members_initializer>, NumberFieldModularRing, add, assert, equal, inverse, isZero, make, multiply, negate, one, zero |
| `number-field-polynomial-norm` | PORT1 deferred | 55 | produceNumberFieldPolynomialNorm, produceNumberFieldPolynomialNormWithin, requireNumberFieldPolynomialNormInputWithin, verifyNumberFieldNormConversionWithin, verifyNumberFieldPolynomialNorm, verifyNumberFieldPolynomialNormWithin |
| `number-field-polynomial-resultant` | PORT1 deferred | 93 | bound, boundary, evaluateNumberFieldPolynomial, interpolation, produceNumberFieldPolynomialResultant, produceNumberFieldPolynomialResultantWithin, requireNumberFieldBivariateRing, specializeNumberFieldBivariate, verifyNumberFieldPolynomialResultant, verifyNumberFieldPolynomialResultantWithin |
| `rational-modular-gcd` | PORT1 deferred | 31 | boundOf, integerPolynomial, rationalModularGcd, rationalValue |
| `subresultant-specialization` | PORT4 | 33 | evaluate, specialize, specializeSubresultants |

### G3: Curves over finite fields: arithmetic, places, divisors (21 files, 1,332 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `positive-arithmetic-frames` | PORT4 | 90 | add, divide, enter, multiply, negate, positiveArithmeticRequest, positiveExtensionArithmetic, registerPositiveArithmetic, runPositiveArithmetic, scale, subtract |
| `positive-extension` | PORT4 | 150 | <instance_members_initializer>, PositiveFiniteExtension, add, assert, element, embed, enter, equal, exactDivide, finiteInverseFrobenius, finiteIrreducibility, fromInteger, generator, index, indices, inverse, isPositiveFiniteExtension, isZero, make, multiply, negate, subtract, verifyFiniteExtensio… |
| `positive-factorization` | PORT4 | 69 | factorPositivePolynomial, recurse, retain, squareFreeFactors, verifyPositiveFactorization |
| `positive-field` | PORT4 | 85 | <instance_members_initializer>, PositivePrimeField, add, assert, element, equal, exactDivide, fromInteger, immutablePositiveEvidence, index, inverse, isZero, multiply, negate, positivePower, requirePositiveField, subtract |
| `positive-field-evidence` | PORT4 | 23 | verifyConstruction, verifyFiniteFieldConstructionWithin |
| `positive-fraction` | PORT4 | 39 | <instance_members_initializer>, PositiveFractionField, add, assert, equal, exactDivide, fromCoefficient, fromInteger, inverse, isPositiveFractionField, isZero, make, multiply, negate, reciprocalPositiveFraction, reverse, subtract |
| `positive-hess` | PORT4 | 142 | applyStep, identity, indices, orderAtZero, positiveFractionOrderAtZero, profile, profiles, shiftPolynomial, solvePositiveHessSpace, spaceBasis, stepFactors, verifyPositiveHessSpace |
| `positive-lattice` | PORT4 | 47 | cleared, positiveDenominators, positiveLattice, positiveLatticeCoordinates, positivePreimage, verifyPositiveDenominators, verifyPositiveLattice, verifyPositivePreimage |
| `positive-local-module` | PORT4 | 30 | apply, copy, identity, monomial, normalizePositiveLocalModule, perform, truncated, verifyPositiveLocalModule |
| `positive-module` | PORT4 | 10 | add, assert, degree, divide, equal, isZero, leading, multiply, negate, one, positiveModuleHermite, positiveModuleMechanics, scale, verifyPositiveModule, zero |
| `positive-polynomial` | PORT4 | 88 | <instance_members_initializer>, PositivePolynomialRing, add, assert, assertPositivePolynomialRingOwner, assertStructure, constant, degree, derivative, divide, equal, exactDivide, isZero, leading, make, monic, multiply, negate, one, positiveBezout, powMod, scale, shift, subtract, verifyPositiveBez… |
| `reduced-class` | PORT4 | 43 | add, addFiniteDivisorClasses, checkClass, decideFiniteClassPrincipality, expandFiniteClassWitness, factors, output, principalFactors, reduceFiniteDivisorClass, shifted, verifyFiniteClassPrincipality, verifyFiniteDivisorClass |
| `reduced-class-equality` | PORT4 | 16 | decideReducedClassEquality, verifyReducedClassEquality |
| `reduced-curve` | PORT4 | 100 | <instance_members_initializer>, ReducedCurveAlgebra, ReducedCurveField, add, assert, constructReducedCurveOrder, convert, equal, fromEvidence, fromInteger, fromScalar, generator, inverse, isReducedCurveField, isZero, make, multiply, negate, orderTables, polynomial, reducedOrderCoordinates, reduce… |
| `reduced-divisor` | PORT4 | 65 | addReducedDivisors, assertReducedDivisor, constructReducedDivisor, equalReducedDivisors, normMatrix, principalNormMatrix, principalReducedDivisor, reducedPolynomialOrder, reducedValuation, scaleReducedDivisor, support, verifyReducedDivisor, verifyReducedDivisorValue, verifyReducedPolynomialOrder,… |
| `reduced-divisor-order` | PORT4 | 37 | ceilIntegerSquareRoot, decideReducedDivisorOrder, factorPositiveInteger, finiteJacobianBound, representative, verifyFiniteJacobianBound, verifyPositiveIntegerFactors, verifyReducedDivisorOrder |
| `reduced-ideal` | PORT4 | 43 | assertReducedIdeal, constructReducedIdeal, equalReducedIdeals, inverseConstraints, invertReducedIdeal, multiplyReducedIdeals, powerReducedIdeal, products, reconstructReducedIdeal, reducedIdealContains, reducedIdealPowerBasis, reducedOrderVectorProduct, reducedUnitIdeal, reducedUnitVector, verifyR… |
| `reduced-model` | PORT4 | 52 | atZero, constructReducedCurveModel, laurent, reducedChartTransitions, verifyReducedCurveModel, verifyReducedModelEvidence |
| `reduced-normality` | PORT4 | 65 | certifyReducedOrderMaximality, constructRadicalEvidence, idealizerConstraints, radicalInput, residue, traceRequest, verifyReducedOrderMaximality |
| `reduced-place` | PORT4 | 112 | assertReducedPlace, decomposeReducedPlaces, equal, equalReducedPlaces, evaluateReducedPlaceIntegral, idealInput, mapRequest, one, reconstructReducedPlace, reducedResidueCoordinates, residueAlgebra, residuePolynomial, ringTables, seedVector, vectorProduct, verifyReducedPlace, verifyReducedPlaceDec… |
| `reduced-riemann-roch` | PORT4 | 26 | lattice, solveReducedRiemannRoch, verifyLattice, verifyReducedRiemannRoch |

### G4: Algebraic numbers: presentations, embeddings and splitting (11 files, 797 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-embedding` | PORT4 | 93 | <instance_members_initializer>, AlgebraicEmbedding, ancestor, assertAlgebraicEmbedding, enter, extension, identity, map, rationals |
| `algebraic-invariants` | PORT4 | 67 | algebraicInvariants, algebraicInvariantsWithin, matrix, verifyAlgebraicInvariants, verifyAlgebraicInvariantsWithin |
| `algebraic-normalized-value` | PORT4 | 40 | algebraicNormalizedValueCodec |
| `algebraic-number-reduction` | PORT4 | 51 | constructAlgebraicNumberReductions, integralConstantPresentation, reduceAlgebraicConstant, reduceRationalConstant, verifyAlgebraicNumberReduction |
| `algebraic-presentation` | PORT4 | 178 | algebraicCoordinates, algebraicPrimitivePresentationWithin, convert, coordinatePlan, coordinates, native, powerMatrix, presentationValue, primitiveCoordinates, remember, reverse, verifyAlgebraicPresentationWithin |
| `constant-minimal-polynomial` | PORT4 | 55 | coefficients, constantMinimalPolynomialWithin, request, verifyConstantMinimalPolynomialWithin |
| `number-field-coordinates` | PORT4 | 82 | compose, coordinates, native, numberFieldCoordinatesWithin |
| `number-field-presentation` | PORT4 | 61 | constructNumberFieldPresentationWithin, numberFieldPresentationValueWithin, polynomialCoordinates, verifyNumberFieldPresentationWithin |
| `number-field-row-content` | PORT4 | 12 | numberFieldRowUnit |
| `number-field-splitting` | PORT4 | 87 | nextEmbedding, request, roots, splitNumberFieldPolynomialWithin, verifyNumberFieldSplittingWithin |
| `relative-number-field` | PORT4 | 71 | basis, constructRelativeNumberFieldWithin, coordinates, native, reconstructRelativeNumberFieldWithin, relativeNumberFieldCoordinates, relativeNumberFieldValue, verifyRelativeNumberFieldWithin |

### G5: Cantor, balanced and Pell arithmetic over Q (8 files, 840 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `balanced-cantor-arithmetic` | PORT4 | 184 | a, addBalancedDivisors, balancedAdditionFunctions, balancedMultipleFunctions, balancedNormalizationFunctions, bits, constructBalancedPair, degree, equalBalancedDivisors, flip, flipWeights, inverseBalancedDivisor, method, multiplyBalancedDivisor, neutralBalancedDivisor, normalizeBalancedDivisor, p… |
| `balanced-cantor-model` | PORT4 | 31 | constructBalancedInfinity, verifyBalancedInfinity |
| `cantor-arithmetic` | PORT4 | 237 | addCantorPairs, cantorAdditionFunctions, cantorCompositionValue, cantorMultipleFunctions, cantorNormQuotient, composeCantorPairs, constructCantorPair, degree, digits, equalCantorPairs, multiplyCantorPair, multiplyModulo, normCoefficient, productCoefficient, reduceCantorPair, verifyCantorAddition,… |
| `elliptic-rational-orders` | PORT4 | 1 | anonymous functions only |
| `hyperelliptic-balanced` | PORT4 | 90 | addBalancedMumfordWithin, constructBalancedDomain, constructBalancedDomainWithin, constructBalancedMumford, constructBalancedMumfordWithin, multiplyBalancedMumford, multiplyBalancedMumfordWithin, reconstructBalancedDomainWithin, source, verifyBalancedDomainWithin, verifyBalancedMumfordAdditionWit… |
| `hyperelliptic-cantor` | PORT4 | 97 | add, addMumfordPairs, addMumfordPairsWithin, assert, assertCantorDomain, bezout, cantorPolynomialArithmetic, constructCantorDomain, constructMumfordPair, constructMumfordPairWithin, equal, equalMumfordPairs, exactDivide, make, multiply, multiplyMumfordPair, multiplyMumfordPairWithin, negate, one,… |
| `polynomial-pell` | PORT4 | 63 | add, arithmetic, assert, bezout, degree, derivative, divide, equal, isZero, leading, make, multiply, negate, one, solvePolynomialPell, solvePolynomialPellWithin, source, subtract, verifyBezout, verifyDivision, verifyPolynomialPell, verifyPolynomialPellWithin, zero |
| `polynomial-pell-arithmetic` | PORT4 | 137 | empty, polynomialPart, solvePellArithmetic, verifyNorm, verifyPellArithmetic |

### G6: Curves over finite fields: Jacobian orders (good reduction) (10 files, 797 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `finite-class-order-search` | PORT4 | 24 | findFiniteClassOrderMultiple |
| `positive-balanced-cantor` | PORT4 | 77 | addPositiveBalancedDivisorsWithin, constructPositiveBalancedDivisor, constructPositiveBalancedDivisorWithin, constructPositiveBalancedDomain, multiplyPositiveBalancedDivisor, multiplyPositiveBalancedDivisorWithin, reconstructPositiveBalancedDomainWithin, source, verifyPositiveBalancedAdditionWith… |
| `positive-balanced-order` | PORT4 | 68 | add, decidePositiveBalancedOrder, decidePositiveBalancedOrderWithin, equal, key, neutral, text, verifyPositiveBalancedOrder, verifyPositiveBalancedOrderWithin, zero |
| `positive-cantor` | PORT4 | 76 | add, addPositiveMumfordPairsWithin, assert, bezout, constructPositiveCantorDomain, constructPositiveMumfordPair, constructPositiveMumfordPairWithin, equal, exactDivide, make, multiply, multiplyPositiveMumfordPair, multiplyPositiveMumfordPairWithin, negate, one, positiveCantorArithmetic, reconstru… |
| `positive-cantor-order` | PORT4 | 74 | add, decidePositiveCantorOrder, decidePositiveCantorOrderWithin, equal, key, neutral, search, text, verifyPositiveCantorOrder, verifyPositiveCantorOrderWithin, zero |
| `positive-pell` | PORT4 | 43 | add, arithmetic, assert, bezout, degree, derivative, divide, equal, isZero, leading, make, multiply, negate, one, solvePositivePell, solvePositivePellWithin, source, subtract, verifyBezout, verifyDivision, verifyPositivePell, verifyPositivePellField, verifyPositivePellWithin, zero |
| `reduced-balanced-model` | PORT4 | 108 | constructReducedBalancedModelWithin, equation, infinityResidue, initialWeight, reconstructReducedBalancedModelWithin, residuePolynomial, transportReducedBalancedPlaceWithin, verifyModel, verifyReducedBalancedModelWithin, verifyReducedBalancedTransportWithin |
| `reduced-balanced-order` | PORT4 | 72 | append, appendFunctions, appendTransport, decideReducedBalancedOrder, decideReducedBalancedOrderWithin, equal, nativePolynomial, neutral, verifyReducedBalancedOrder, verifyReducedBalancedOrderWithin |
| `reduced-cantor-order` | PORT4 | 173 | append, appendFunctions, appendTransport, constructModel, decideReducedCantorOrder, decideReducedCantorOrderWithin, equal, equation, nativePolynomial, neutral, reconstructReducedCantorModelWithin, residuePolynomial, transport, verifyModel, verifyReducedCantorModelWithin, verifyReducedCantorOrder,… |
| `reduced-infinity-pell-order` | PORT4 | 82 | decideReducedInfinityPellOrderWithin, presentation, verifyReducedInfinityPellOrderWithin |

### G7: Function fields: orders, integral bases, constants (8 files, 737 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-conditions` | PORT4 | 55 | add, algebraicConditions, algebraicConstructionSources, traverse, verifyAlgebraicConditions |
| `algebraic-constant-field` | PORT4 | 193 | algebraicConstantCoordinates, algebraicConstantEmbedding, certifyAlgebraicConstantField, certifyAlgebraicConstantFieldFrames, certifyAlgebraicConstantFieldWithin, conditionSources, constantCoordinatesWithin, homogeneousRank, relationRequest, selectedMatrix, transportLinearConstants, verifyAlgebra… |
| `algebraic-constant-space` | PORT4 | 107 | algebraicConstantSpaceWithin, commonOrderMatrix, degreeBounds, infinityColumns, intersectionBasis, intersectionSystem, intersectionVectors, verifyAlgebraicConstantSpaceWithin |
| `algebraic-function-power` | PORT4 | 8 | algebraicFunctionPower |
| `algebraic-integral-basis` | PORT4 | 172 | algebraicIdealizerWithin, algebraicIntegralBasisWithin, clearedMatrix, constraintMatrix, idealizerBasis, idealizerMatrix, inclusionMatrix, initialBasis, radicalInput, radicalMatrix, residueSystem, verifyAlgebraicIdealizerWithin, verifyAlgebraicIntegralBasisWithin, verifyAttempt |
| `algebraic-integral-model` | PORT4 | 88 | algebraicIntegralModelWithin, polynomialDenominators, reciprocalScalar, shift, verifyAlgebraicIntegralModelWithin, verifyPolynomialDenominators |
| `algebraic-order` | PORT4 | 89 | QPolynomialField, constructAlgebraicOrderWithin, equal, modelBase, newtonTrace, orderColumn, orderCoordinates, orderTables, polynomialScalar, verifyAlgebraicOrderWithin |
| `polynomial-module` | PORT4 | 25 | add, assert, degree, divide, equal, isZero, leading, mechanics, multiply, negate, one, polynomialModuleCoordinates, polynomialModuleHermite, rowUnit, scale, subtract, verifyPolynomialModuleHermite, zero |

### G8: Algebraic curves and their models (15 files, 1,669 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-coefficient-system` | PORT4 | 50 | cleared, combineAlgebraicConstantColumns, constructAlgebraicCoefficientSystem, coordinates, system, verifyAlgebraicCoefficientSystem |
| `algebraic-constant-quotient` | PORT4 | 117 | assertAlgebraicConstantQuotient, constantQuotientValue, constantQuotientWeight, convert, convertAlgebraicConstantValue, convertRelativeScalar, mapAlgebraicConstantBaseChangeValue, reconstructAlgebraicConstantQuotientWithin, scalarFromCoordinates, scalarImage, scalarPolynomial, verifyAlgebraicCons… |
| `algebraic-curve` | PORT4 | 215 | assertAlgebraicCurveOwner, certifyAlgebraicCurve, certifyAlgebraicCurveWithin, constructCurveOrderFromLatticeWithin, constructOrder, convert, curveOrderCoordinates, curveOrderNative, immutableCurveEvidence, newtonTrace, orderSources, polynomialCoordinate, rationalNative, reconstructAlgebraicCurve… |
| `algebraic-curve-base-change` | PORT4 | 166 | baseChangeAlgebraicCurve, baseChangeAlgebraicCurveWithin, changedOrder, convert, coordinates, fromLift, maps, native, originalValue, reconstructAlgebraicConstantBaseChangeWithin, scalarNative, toLift, transport, transpose, verifyAlgebraicConstantBaseChange, verifyAlgebraicConstantBaseChangeWithin |
| `algebraic-curve-coordinates` | PORT4 | 152 | constantNative, constructAlgebraicCurveCoordinatesWithin, convert, coordinates, evaluate, expandedBasis, maps, native, reciprocalCurveScalar, scalarNative, scalarRational, shift, verifyAlgebraicCurveCoordinatesWithin |
| `algebraic-curve-lattice` | PORT4 | 122 | constructCurveLattice, curveDenominators, curveLatticeCoordinates, intersectCurveLattices, intersectionGenerators, intersectionInput, latticeInput, preimageCurveLattice, preimageGenerators, verifyCurveDenominators, verifyCurveLattice, verifyCurveLatticeIntersection, verifyCurveLatticePreimage |
| `algebraic-fractional-ideal` | PORT4 | 153 | assertCurveIdeal, constructCurveIdeal, curveIdealContainsVector, curveIdealPowerBasis, equalCurveIdeals, inverseConstraints, invertCurveIdeal, multiplyCurveIdeals, multiplyCurveOrderVectors, productVectors, reconstructCurveIdeal, unitCurveIdeal, vectorUnit, verifyCurveIdealInverse, verifyCurveIde… |
| `algebraic-global-functions` | PORT4 | 68 | coefficient, constructAlgebraicGlobalFunctions, constructAlgebraicGlobalFunctionsWithin, coordinateAlgebraicGlobalFunction, coordinateAlgebraicGlobalFunctionWithin, coordinateSources, reconstructAlgebraicGlobalFunctionsWithin, verifyAlgebraicGlobalFunctionCoordinateWithin, verifyAlgebraicGlobalFu… |
| `algebraic-hess-lattice` | PORT4 | 142 | applyStep, curveScalarOrderAtZero, identity, indices, orderAtZero, profile, profiles, shiftPolynomial, solveHessLatticeSpace, spaceBasis, stepFactors, verifyHessLatticeSpace |
| `algebraic-residue-algebra` | PORT4 | 106 | constructCurveResidueAlgebra, curveResiduePowerCoordinates, equality, multiply, oneVector, primitive, residueCurvePolynomial, tables, verifyCurveResidueAlgebra |
| `elliptic-curve-model` | PORT4 | 89 | assertEllipticModel, ellipticNativeConstant, ellipticNativeConstantInCurveWithin, evaluateEllipticPolynomial, reconstructEllipticCurveModelWithin, tryEllipticCurveModel, tryEllipticCurveModelWithin, verifyEllipticCurveModel, verifyEllipticCurveModelWithin, verifyModel |
| `hyperelliptic-curve-model` | PORT4 | 57 | assertSplitHyperellipticModel, hyperellipticNativePolynomial, reconstructSplitHyperellipticModelWithin, trySplitHyperellipticModel, trySplitHyperellipticModelWithin, verifyModel, verifySplitHyperellipticModel, verifySplitHyperellipticModelWithin |
| `quadratic-curve-presentation` | PORT4 | 48 | quadraticCurveEquationWithin, quadraticCurveNativeBasis, quadraticNativePolynomial, verifyQuadraticCurvePresentationWithin |
| `ramified-hyperelliptic-model` | PORT4 | 43 | assertRamifiedHyperellipticModel, ramifiedNativePolynomial, reconstructRamifiedHyperellipticModelWithin, tryRamifiedHyperellipticModel, tryRamifiedHyperellipticModelWithin, verifyModel, verifyRamifiedHyperellipticModel, verifyRamifiedHyperellipticModelWithin |
| `rational-curve-parametrization` | PORT4 | 141 | check, evaluate, generator, nativeX, polynomial, rationalCurveBackwardWithin, rationalCurveForwardWithin, tryRationalCurveParametrization, tryRationalCurveParametrizationWithin, verifyRationalCurveParametrization, verifyRationalCurveParametrizationWithin |

### G9: Places, divisors and Riemann-Roch (22 files, 1,676 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-canonical-geometry` | PORT4 | 46 | canonicalEntries, constructAlgebraicCanonicalGeometryWithin, verifyAlgebraicCanonicalGeometryWithin, verifyCanonical |
| `algebraic-covered-uniformizer` | PORT4 | 28 | basePrimeValue, constructAlgebraicCoveredUniformizerWithin, verifyAlgebraicCoveredUniformizerWithin |
| `algebraic-curve-geometry` | PORT4 | 51 | certifyAlgebraicCurveGeometry, certifyAlgebraicCurveGeometryWithin, verifyAlgebraicCurveGeometry, verifyAlgebraicCurveGeometryWithin, verifyGeometry |
| `algebraic-divisor` | PORT4 | 159 | addAlgebraicDivisorsWithin, assertAlgebraicDivisor, combineEntries, conditionSources, constructAlgebraicDivisor, constructAlgebraicDivisorWithin, equalAlgebraicDivisors, normalizationMatrix, normalizePrincipal, principalAlgebraicDivisor, principalAlgebraicDivisorWithin, scaleAlgebraicDivisorWithi… |
| `algebraic-factored-function` | PORT4 | 53 | constructAlgebraicFactoredFunctionWithin, expandAlgebraicFactoredFunction, verifyAlgebraicFactoredFunctionWithin |
| `algebraic-good-reduction` | PORT4 | 65 | accept, certifyAlgebraicGoodReduction, constructAlgebraicGoodReductionWithin, convert, findAlgebraicGoodReductionWithin, reduceCurveScalar, reducedInput, verifyAlgebraicGoodReduction, verifyAlgebraicGoodReductionWithin, verifyGoodReductionEvidence |
| `algebraic-ideal-power` | PORT4 | 46 | powerCurveIdeal, verifyCurveIdealPower |
| `algebraic-local` | PORT4 | 175 | algebraicLocalParameterWithin, digitLifts, digits, expandAlgebraicPlace, expandAlgebraicPlaceWithin, parameterValue, precisionSize, quotientCoordinates, quotientSlots, request, residueLifts, verifyAlgebraicLocalExpansion, verifyAlgebraicLocalExpansionWithin, verifyAlgebraicLocalParameterWithin |
| `algebraic-place` | PORT4 | 180 | assertAlgebraicPlace, component, decomposeAlgebraicPlaces, decomposeAlgebraicPlacesWithin, equalAlgebraicPlaces, evaluateAlgebraicPlaceIntegral, primeIdealGenerators, principalPrime, reconstructAlgebraicPlaceWithin, residueColumns, residueRequest, verifyAlgebraicPlaceDecomposition, verifyAlgebrai… |
| `algebraic-place-integral-model` | PORT4 | 26 | constructAlgebraicPlaceIntegralModel, mapped, polynomial, selected, tryBasis, verifyAlgebraicPlaceIntegralModel |
| `algebraic-principality` | PORT4 | 48 | decideAlgebraicPrincipality, decideAlgebraicPrincipalityWithin, verifyAlgebraicPrincipality, verifyAlgebraicPrincipalityWithin |
| `algebraic-riemann-roch` | PORT4 | 101 | algebraicRiemannRochCoordinates, algebraicRiemannRochCoordinatesWithin, conditions, divisorLattice, solveAlgebraicRiemannRoch, solveAlgebraicRiemannRochWithin, verifyAlgebraicRiemannRoch, verifyAlgebraicRiemannRochWithin, verifyDivisorLattice |
| `algebraic-rr-constant-projection` | PORT4 | 25 | normalizeAlgebraicPrimitiveCoordinates, verifyAlgebraicConstantProjection |
| `algebraic-rr-principality` | PORT4 | 12 | decideAlgebraicRrPrincipalityWithin, verifyAlgebraicRrPrincipalityWithin |
| `algebraic-valuation` | PORT4 | 122 | algebraicValuation, algebraicValuationWithin, curvePolynomialOrder, integralCoordinates, normMatrix, verifyAlgebraicValuation, verifyAlgebraicValuationWithin, verifyCurvePolynomialOrder, verifyUnitCurveIdeal |
| `hyperelliptic-balanced-divisor` | PORT4 | 84 | append, appendFormal, decideBalancedPrincipality, decideBalancedPrincipalityWithin, reduceBalancedDivisorWithin, sources, verifyBalancedDivisorClassWithin, verifyBalancedPrincipality, verifyBalancedPrincipalityWithin |
| `hyperelliptic-balanced-place` | PORT4 | 86 | constructBalancedCurveModelWithin, initialWeight, neutralBalancedCurveDivisor, residuePolynomial, transportBalancedPlaceWithin, verifyBalancedCurveModelWithin, verifyBalancedPlaceTransportWithin |
| `hyperelliptic-cantor-divisor` | PORT4 | 106 | append, appendAddition, appendReduction, expandCantorFunctionWithin, multipleFactors, neutral, reduceCantorDivisor, reduceCantorDivisorWithin, sources, transportFactors, verifyCantorDivisorClass, verifyCantorDivisorClassWithin |
| `hyperelliptic-cantor-place` | PORT4 | 72 | neutral, residuePolynomial, transportCantorPlaceWithin, verifyCantorPlaceTransportWithin |
| `hyperelliptic-cantor-principality` | PORT4 | 32 | decideCantorPrincipality, decideCantorPrincipalityWithin, verifyCantorPrincipality, verifyCantorPrincipalityWithin |
| `hyperelliptic-infinity-principality` | PORT4 | 73 | tryDecideHyperellipticInfinityPrincipality, tryDecideHyperellipticInfinityPrincipalityWithin, verifyHyperellipticInfinityPrincipality, verifyHyperellipticInfinityPrincipalityWithin |
| `hyperelliptic-pell-unit` | PORT4 | 86 | constructHyperellipticPellInfinityWithin, constructHyperellipticPellUnit, constructHyperellipticPellUnitWithin, constructSplitHyperellipticInfinityWithin, sources, verifyHyperellipticPellInfinityWithin, verifyHyperellipticPellUnit, verifyHyperellipticPellUnitWithin, verifySplitHyperellipticInfini… |

### G10: Differentials, residues, Hermite and the genus-zero route (22 files, 1,812 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-covered-residues` | PORT4 | 65 | constructAlgebraicCoveredResidues, constructAlgebraicCoveredResiduesWithin, verify, verifyAlgebraicCoveredResidueWithin, verifyAlgebraicCoveredResiduesWithin |
| `algebraic-differential` | PORT4 | 52 | algebraicIntegrationConditionSources, certifyAlgebraicDifferential, certifyAlgebraicDifferentialWithin, differentialPrimitiveBoundEntries, verifyAlgebraicDifferential, verifyAlgebraicDifferentialWithin |
| `algebraic-differential-reduction` | PORT4 | 52 | reduceAlgebraicDifferential, reduceAlgebraicDifferentialWithin, verifyAlgebraicDifferentialReduction, verifyAlgebraicDifferentialReductionWithin |
| `algebraic-differential-residues` | PORT4 | 39 | algebraicDifferentialResidues, algebraicDifferentialResiduesWithin, candidates, order, sites, verifyAlgebraicDifferentialResidues, verifyAlgebraicDifferentialResiduesWithin |
| `algebraic-elementary-evidence` | PORT4 | 40 | checkCompactAlgebraicCandidate, checkCompactAlgebraicCandidateWithin, constructCompactAlgebraicCandidateWithin, verifyCompactAlgebraicElementary, verifyCompactAlgebraicElementaryWithin |
| `algebraic-exact-differential` | PORT4 | 70 | solveAlgebraicExactDifferential, solveAlgebraicExactDifferentialWithin, verifyAlgebraicExactDifferential, verifyAlgebraicExactDifferentialWithin |
| `algebraic-hermite` | PORT4 | 168 | basis, constructAlgebraicConnectionWithin, modularSystem, nextNumerators, reduceAlgebraicHermite, reduceAlgebraicHermiteWithin, sameSystem, value, verifyAlgebraicConnectionWithin, verifyAlgebraicHermite, verifyAlgebraicHermiteWithin |
| `algebraic-infinity-reduction` | PORT4 | 118 | blockSystem, reduceAlgebraicInfinity, reduceAlgebraicInfinityWithin, requests, sameSystem, verifyAlgebraicInfinityReduction, verifyAlgebraicInfinityReductionWithin |
| `algebraic-integral-residue` | PORT4 | 37 | tryAlgebraicIntegralResidueWithin, verifyAlgebraicIntegralResidueWithin |
| `algebraic-native-elementary` | PORT4 | 38 | checkNativeAlgebraicCandidate, checkNativeAlgebraicCandidateWithin, constructNativeAlgebraicCandidateWithin, verifyNativeAlgebraicElementary, verifyNativeAlgebraicElementaryWithin |
| `algebraic-native-primitive` | PORT4 | 141 | assembleNativeAlgebraicPrimitiveWithin, constructNativeAlgebraicPrimitive, constructNativeAlgebraicPrimitiveWithin, differentiateNativeAlgebraicPrimitive, differentiateNativeAlgebraicPrimitiveWithin, embedWeight, logarithmicDerivative, reconstructNativeAlgebraicPrimitiveWithin, sources, verifyNat… |
| `algebraic-pole-coverage` | PORT4 | 110 | candidates, canonicalOrder, certifyAlgebraicPoleCoverage, certifyAlgebraicPoleCoverageWithin, isImmutableProducedPoleCoverage, normalize, verifyAlgebraicPoleCoverage, verifyAlgebraicPoleCoverageWithin, verifyCoverage, verifyNormalization |
| `algebraic-primitive` | PORT4 | 171 | argumentConditions, assembleAlgebraicPrimitiveWithin, constantValue, constructAlgebraicPrimitive, constructAlgebraicPrimitiveWithin, constructAlgebraicTraceLogTermWithin, differentiateAlgebraicPrimitive, differentiateAlgebraicPrimitiveWithin, logDerivative, normMatrix, primitiveConditions, recons… |
| `algebraic-rational-primitive` | PORT4 | 116 | argument, embedRationalAlgebraicPrimitive, embedRationalAlgebraicPrimitiveWithin, evaluate, p, rationalValue, rootConstruction, sourceConditions, value, verifyAlgebraicRationalPrimitiveEmbedding, verifyAlgebraicRationalPrimitiveEmbeddingWithin, verifyRoot |
| `algebraic-residue-data` | PORT4 | 87 | assembleAlgebraicResidueDataWithin, constructAlgebraicResidueDataWithin, totalResidue, verifyAlgebraicLocalResidueWithin, verifyAlgebraicResidueDataWithin |
| `algebraic-residue-relations` | PORT4 | 76 | combineAlgebraicResidueDataWithin, combineAlgebraicResiduesWithin, denominator, entries, request, sameSystem, verifyAlgebraicResidueRelationsDataWithin, verifyAlgebraicResidueRelationsWithin |
| `algebraic-residue-splitting` | PORT4 | 74 | splitAlgebraicResidueDataWithin, splitAlgebraicResiduesWithin, verifyAlgebraicResidueSplittingDataWithin, verifyAlgebraicResidueSplittingWithin |
| `genus-zero-constant-extension` | PORT4 | 55 | tryGenusZeroConstantParameter, tryGenusZeroConstantParameterWithin, verifyGenusZeroConstantParameter, verifyGenusZeroConstantParameterWithin |
| `genus-zero-integration` | PORT4 | 91 | convertActiveValue, integrateActive, polynomial, polynomialAtConstant, toAbsolute, tryProduceGenusZeroCandidate, tryProduceGenusZeroCandidateWithin |
| `genus-zero-parameter` | PORT4 | 125 | evaluate, genusZeroBackwardWithin, genusZeroForwardWithin, polynomial, recover, tryGenusZeroParameter, tryGenusZeroParameterWithin, variable, verifyGenusZeroParameter, verifyGenusZeroParameterWithin, xNative |
| `primitive-verification` | PORT4 | 20 | differentiatePrimitive, verifyPrimitiveDerivative |
| `rational-curve-exact-differential` | PORT4 | 67 | trySolveRationalCurveExactDifferential, trySolveRationalCurveExactDifferentialWithin, verifyRationalCurveExactDifferential, verifyRationalCurveExactDifferentialWithin |

### G11: Genus one and torsion (19 files, 1,255 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-divisor-good-reduction` | PORT4 | 13 | findDivisorGoodReductionWithin |
| `algebraic-divisor-specialization` | PORT4 | 49 | basePrime, input, nativeBasis, specializeAlgebraicDivisor, specializeAlgebraicDivisorWithin, specializeAlgebraicPlace, verifyAlgebraicDivisorSpecialization, verifyAlgebraicPlaceSpecialization |
| `algebraic-divisor-torsion` | PORT4 | 38 | decideAlgebraicDivisorTorsion, decideAlgebraicDivisorTorsionWithin, reducedOrder, verifyAlgebraicDivisorTorsion, verifyAlgebraicDivisorTorsionWithin |
| `balanced-divisor-torsion` | PORT4 | 89 | reduced, tryDecideBalancedDivisorTorsion, tryDecideBalancedDivisorTorsionWithin, verifyBalancedDivisorTorsion, verifyBalancedDivisorTorsionWithin, verifyBalancedTorsionEvidence, verifyReduced |
| `elliptic-arithmetic-model` | PORT4 | 23 | assertEllipticArithmeticModel, ellipticArithmeticNativeConstant |
| `elliptic-divisor-torsion` | PORT4 | 69 | sources, tryDecideEllipticDivisorTorsion, tryDecideEllipticDivisorTorsionWithin, verifyEllipticDivisorTorsion, verifyEllipticDivisorTorsionWithin, witness |
| `elliptic-group` | PORT4 | 133 | addEllipticPoints, assertEllipticPoint, digits, ellipticInfinity, ellipticPoint, equalEllipticPoints, linear, multiplyEllipticPoint, negateEllipticPoint, verifyEllipticAddition, verifyEllipticMultiple, vertical |
| `elliptic-miller` | PORT4 | 85 | append, ellipticMultipleFactors, expandEllipticFactors, reduceEllipticDivisorWithin, sources, verifyEllipticDivisorClassWithin |
| `elliptic-place` | PORT4 | 56 | constantResidue, isEllipticRationalPlace, rationalPlaceConstantWithin, transportEllipticPlace, verifyEllipticPlaceTransport |
| `elliptic-rational-order-filter` | PORT4 | 99 | add, checkPoint, convert, equal, image, multiple, produceRationalEllipticFiltersWithin, rational, verifyRationalEllipticFiltersWithin |
| `genus-one-coordinate-arithmetic` | PORT4 | 35 | convertGenusOneNativeWithin, evaluate, inverseGenusOneCoordinates, multiplyGenusOneCoordinates, pair |
| `genus-one-coordinates` | PORT4 | 86 | assertGenusOneCoordinates, checkOwners, constructGenusOneCoordinates, constructGenusOneCoordinatesWithin, isGenusOneCoordinates, nativePolynomial, oldVariable, reconstructGenusOneCoordinatesWithin, recover, verifyCoordinates, verifyGenusOneCoordinates, verifyGenusOneCoordinatesWithin, verifyGenus… |
| `genus-one-dispatch` | PORT4 | 18 | tryDecideGeneralGenusOneTorsionWithin |
| `genus-one-divisor-class` | PORT4 | 79 | pointCoordinates, reduceGenusOneDivisorWithin, request, sources, verifyClass, verifyGenusOneDivisorClassWithin |
| `genus-one-place` | PORT4 | 39 | localValue, transportGenusOnePlaceWithin, verifyGenusOneLocalValueWithin, verifyGenusOnePlaceTransportWithin |
| `genus-one-presentation` | PORT4 | 106 | assertGenusOnePresentation, columns, constructGenusOnePresentation, constructGenusOnePresentationWithin, equation, nativeConstant, reconstructGenusOnePresentationWithin, sources, verifyGenusOnePresentation, verifyGenusOnePresentationWithin, verifyPresentation |
| `genus-one-torsion` | PORT4 | 77 | decideGenusOneRationalTorsion, decideGenusOneRationalTorsionWithin, factors, rationalConstants, sources, verifyGenusOneRationalTorsion, verifyGenusOneRationalTorsionWithin, verifyTorsion |
| `hyperelliptic-infinity-torsion` | PORT4 | 73 | reduced, tryDecideHyperellipticInfinityTorsion, tryDecideHyperellipticInfinityTorsionWithin, verifyHyperellipticInfinityTorsion, verifyHyperellipticInfinityTorsionWithin |
| `ramified-divisor-torsion` | PORT4 | 88 | reduced, tryDecideRamifiedDivisorTorsion, tryDecideRamifiedDivisorTorsionWithin, verifyRamifiedDivisorTorsion, verifyRamifiedDivisorTorsionWithin, verifyReduced |

### G12: The algebraic decision (11 files, 753 code lines)

| File | Slice | Code lines | Functions executed |
| --- | --- | ---: | --- |
| `algebraic-covered-relations` | PORT4 | 33 | combineAlgebraicCoveredResiduesWithin, constructAlgebraicCoveredLogarithmsWithin, splitAlgebraicCoveredResiduesWithin, verifyAlgebraicCoveredLogarithmsWithin, verifyAlgebraicCoveredRelationsWithin, verifyAlgebraicCoveredSplittingWithin |
| `algebraic-decision` | PORT4 | 109 | checkAlgebraicCandidate, checkAlgebraicCandidateWithin, integrateAlgebraic, integrateAlgebraicWithin, produceAlgebraicCandidate, produceAlgebraicCandidateWithin, returned, verifyAlgebraicDecision, verifyAlgebraicDecisionWithin |
| `algebraic-geometric-decision` | PORT4 | 84 | checkGeometricAlgebraicCandidate, checkGeometricAlgebraicCandidateWithin, produceGeometricAlgebraicCandidate, produceGeometricAlgebraicCandidateWithin, returned, verifyGeometricAlgebraicDecision, verifyGeometricAlgebraicDecisionWithin |
| `algebraic-geometric-logarithms` | PORT4 | 118 | componentValue, constructGeometricAlgebraicLogarithmDataWithin, constructGeometricAlgebraicLogarithmsWithin, sources, verifyGeometricAlgebraicLogarithmDataWithin, verifyGeometricAlgebraicLogarithmsWithin |
| `algebraic-lazy-decision` | PORT4 | 84 | checkLazyAlgebraicCandidate, checkLazyAlgebraicCandidateWithin, produceLazyAlgebraicCandidate, produceLazyAlgebraicCandidateWithin, verifyLazyAlgebraicDecision, verifyLazyAlgebraicNegativeWithin |
| `algebraic-logarithmic-construction` | PORT4 | 105 | constructAlgebraicLogarithmsWithin, identityQuotient, sources, verifyAlgebraicLogarithmicConstructionWithin |
| `algebraic-principal-multiple-dispatch` | PORT4 | 105 | decideAlgebraicPrincipalMultipleWithin, principalMultipleFactorInverse, principalMultipleFactors, principalMultipleOrder, verifyAlgebraicPrincipalMultipleWithin |
| `exponential-rational-residue-algebra` | PORT4 | 1 | anonymous functions only |
| `exponential-rational-selection` | PORT4 | 15 | selectExponentialResidues, verifyExponentialSelection |
| `exponential-sum-types` | PORT2 | 59 | anonymous functions only |
| `rational-logarithmic-membership` | PORT4 | 40 | project, solveRationalLogarithmicMembership, verifyRationalLogarithmicMembership, verifyRationalLogarithmicMembershipWithin |

## The capture run

- **How:** the same 216 files once (211 pass, 1,787 tests, 15 minutes), with a Vite plugin in the scratch config wrapping every exported function of the 167 files to port (807) as the tests loaded them; no kernel file was edited. A call was kept when its inputs were plain data (numbers, polynomials, fractions and field elements over Q, Q(x), number fields and finite fields, curves by their field chain, the limits and bounds), once per distinct input, with TypeScript's outcome.
- **Kept:** 17,446 distinct calls from 115 test files, and 47 distinct problems (curve and integrand) over 126 decision calls.

| Gate | Cases | Functions with cases / called |
| --- | ---: | ---: |
| G2 | 9,280 | 40 / 69 |
| G3 | 2,196 | 29 / 98 |
| G4 | 915 | 12 / 30 |
| G5 | 61 | 6 / 72 |
| G6 | 55 | 6 / 56 |
| G7 | 1,063 | 12 / 31 |
| G8 | 2,439 | 28 / 101 |
| G9 | 795 | 12 / 102 |
| G10 | 526 | 29 / 103 |
| G11 | 0 | 0 / 74 |
| G12 | 116 | 8 / 42 |

- **Skipped calls** carried proof objects or closures (3.5 million attempts), number-field modular rings (67,000), embeddings (3,100) or a non-rational differential field (72); none was a decision call. Their functions get cases from TypeScript solving the 47 problems once each, and from the test sources.
- **Where:** `.task_tmp/port4-g0/capture/` (`by-gate/G*.jsonl`, `summary.json`, the tooling), outside git.
