# PORT2 G0: scope by execution

Measured on 2026-12-04 at `9c36d2e4` with Node's built-in V8 coverage (`NODE_V8_COVERAGE`, no new dependency), as in PORT1's G0. New Integration's real service (`executeIntegration`: solve, verify, export) ran on the exponential corpus, and each saved artifact was replayed (`action: 'verify'`). The scripts stay outside git (`.task_tmp/2026-12-04__port2/`).

## The corpus run

- **The cases:** 89 in total.
  - 28 of New Integration's exponential test inputs (`exponential-service`, `-result` and `-replay` tests): elementary, non-elementary, mixed and cancelled, unsupported and invalid;
  - 5 of its Playwright cases;
  - 32 structured families:
    - polynomial and Laurent parts (Risch differential equation);
    - logs and arctangents in t = e^{a(x)};
    - Hermite steps;
    - arguments 2x, x/3, x², x²+x, 1/x and x/(x+1);
    - both non-elementary obstructions;
    - other variable names;
  - 24 seeded rational functions in t = e^x (seed 20261204), with numerators whose coefficients are linear in x.
- **Results:**

| Outcome | Cases |
| --- | ---: |
| Exponential antiderivatives | 51 |
| Proved non-elementary: nonconstant residue | 24 |
| Proved non-elementary: Laurent component | 5 |
| Rational antiderivatives (the exponentials cancel) | 3 |
| Unsupported (independent families, e^{e^x}, 2^x, e^1, e^e) | 5 |
| Invalid input (1/(e^x − e^x)) | 1 |

All 79 saved artifacts replay. No case stopped at a limit.

- **Time:** TypeScript took 369 s for the run (solve, verify, export and replay). The 24 seeded cases took 227 s of that, 16–18 s each for the slowest.

## PORT2's measured scope

- **The PORT2 closure** (PORT-DESIGN1 §2) has 84 files (6,762 code lines). The exponential path executes 46 of them (3,249 code lines):
  - **8 are already in Rust** from PORT1 (exponential normalization and its saved formats, the linear-system solver, the procedure-reuse table; 616 lines). Their exponential branches still need porting (second table below).
  - **38 are new** (2,633 lines). Of these, 27 are kernel code (1,887 lines) and 11 are TypeScript's saved formats (746 lines).
- **From PORT1's 29 deferred files, the exponential path executes 3:** `differential-derivative`, `differential-coefficient-order` and `rational-decision` (129 lines).
- **The scope to port: 30 kernel files, 2,016 code lines,** plus the exponential branches of files PORT1 ported. PORT1 ported 4,188 lines.
- **TypeScript's saved formats are not ported** (11 files, 746 lines). Rust keeps its own proof format, as decided in PORT1 G3; exponential answers get new kinds in it at G3.
- **Never executed: 38 files (3,513 code lines),** none of them saved formats. They move to PORT3:
  - the recursive Risch differential equation (`recursive-rde*`, `recursive-*`);
  - limited integration (`rational-limited-integration`, `recursive-limited-integration`);
  - the logarithmic decision (`logarithmic-rational-*`);
  - `rational-parametric-rde`, `rde-integer-roots`, `rational-logarithmic-relations`;
  - `structured-differential-admission`, `differential-proof-bounds`, `decision-candidate`, `ordered-restrictions`.

  The two type-only modules (`exponential-normalization-types`, `exponential-sum-types`) count as never executed but are carried with the code that uses them.
- **No file from PORT3 or PORT4 runs** on the exponential path.

**Why the import graph overstated PORT2.** PORT-DESIGN1 put the recursive RDE, limited integration and the logarithmic decision into PORT2 because the exponential path imports them. Execution shows that every such import serves another class:
- **`first-level-elementary-evidence`** imports the logarithmic decision for logarithmic fields, which the app does not adopt.
- **`transcendental-domain`** imports the certified tower for towers deeper than one level.
- **`rde-denominator`** calls `rde-integer-roots` only through `resonance`, which handles a coefficient b with a simple pole. On the exponential path the coefficient is k·a′(x) for a rational a, and the derivative of a rational function has no simple poles (a pole of order m becomes order m + 1 ≥ 2), so exponential inputs cannot reach it.

## Executed functions, per file

**The 30 kernel files to port** (27 from PORT2's closure, 3 from PORT1's deferred list):

| File | Code lines | Functions executed on the exponential path |
| --- | ---: | --- |
| `differential-coefficient-order` | 17 | differentialCoefficientOrder |
| `differential-derivative` | 96 | add, arithmeticTable, check, composeDifferentialDerivative, compute, differentiateWithin, dual, evaluate, multiply, polynomial, verifyComposedDifferentialDerivative, verifyDerivativeWithin |
| `differential-owner-chain` | 32 | differentialOwnerChain |
| `exponential-rational-bridge` | 11 | embedRationalPrimitive |
| `exponential-rational-conditions` | 12 | exponentialConditions, verifyExponentialConditions |
| `exponential-rational-decision` | 178 | checkExponentialRationalCandidateWithin, extractExponentialLaurent, produceExponentialRationalCandidateWithin, reconstructExponentialSum, residueLogTerms, sameExponentialTerms, verifyExponentialRationalDecision, verifyExponentialRationalDecisionWithin |
| `exponential-rational-domain` | 18 | ExponentialRationalDomain, assertExponentialRationalDomain, requireExponentialField |
| `exponential-rational-hermite` | 17 | differentialHermite, exponentialDenominatorPower, verifyDifferentialHermite |
| `exponential-rational-primitive` | 27 | differentiateExponentialPrimitive, exponentialPrimitive, verifyExponentialPrimitive |
| `exponential-rational-residue` | 11 | exponentialResidues, verifyExponentialResidues |
| `exponential-sum-decision` | 75 | integrateExponentialSum, verifyExponentialSumDecision |
| `exponential-sum-normalization` | 64 | checkSumInput, copySumInput, normalizeSum, sumUnsupported, verifySumNormalization |
| `exponential-sum-verification` | 143 | add, denominator, lift, sameInput, sumConditions, sumPower, sumRdeTarget, verifySumWithin |
| `first-level-elementary-evidence` | 87 | candidate, check, checkCompactExponentialCandidateWithin, produceCompactExponentialCandidateWithin, retain, verify, verifyCompactExponentialElementaryWithin |
| `first-level-rational-bridge` | 38 | convert, embedRationalPrimitive, verifyRationalPrimitiveEmbedding |
| `first-level-rational-conditions` | 63 | add, baseDenominator, firstLevelConditions, native, verifyFirstLevelConditions |
| `first-level-rational-domain` | 32 | FirstLevelRationalDomain, assertFirstLevelRationalDomain, polynomialElement, polynomialValue, totalPolynomialDerivative, verifyTotalPolynomialDerivative |
| `first-level-rational-hermite` | 113 | firstLevelDenominatorPower, firstLevelFraction, firstLevelHermite, verifyFirstLevelHermite |
| `first-level-rational-primitive` | 128 | differentiateFirstLevelPrimitive, differentiateFirstLevelPrimitiveWithin, firstLevelLogTerm, firstLevelLogTermWithin, firstLevelPrimitive, makeFirstLevelLogTerm, makeFirstLevelPrimitive, verifyFirstLevelLogTerm, verifyFirstLevelPrimitive, verifyFirstLevelPrimitiveWithin |
| `first-level-rational-residue` | 61 | firstLevelResidues, verifyFirstLevelResidues |
| `first-level-rational-residue-algebra` | 45 | descendConstantPolynomial, residueInputs, selectionArgument |
| `first-level-rational-selection` | 133 | selectFirstLevelResidues, specializeComponent, verifyFirstLevelSelection |
| `hyperexponential-decision` | 108 | hyperexponentialVariable |
| `primitive-immutability` | 20 | requireImmutableFirstLevelPrimitive |
| `rational-decision` | 16 | integrateRational, verifyRationalDecision |
| `rational-rde` | 91 | conditions, denominator, solveRationalRde, verify, verifyRationalRde |
| `rde-algebra` | 100 | assertRdeDomain, clearRde, fractions, hasse, naturalDegree, primitiveTriple, rdeDomain, verifyClearing, verifyHasse, verifyTriple |
| `rde-denominator` | 113 | boundDenominator, multiplyFactor, verifyDenominator |
| `rde-polynomial` | 99 | column, degreeBound, leadingData, polynomialEquation, rdeMatrix, verifyDegree, verifyPolynomialEquation, verifyRdeMatrix |
| `transcendental-domain` | 68 | <instance_members_initializer>, ArithmeticRationalDomain, assertArithmeticDomain, lift, requireArithmeticDomain, requireFirstLevelField |

**Exponential branches of files PORT1 ported for the rational path.** `recursive-artifact-graph`'s are TypeScript's saved format and are not ported.

| File (ported in PORT1) | Functions only the exponential path runs |
| --- | --- |
| `differential-admission` | buildExponential, conditions, copyAdmission, decomposition, parts, power, scalarValue, verifyAdmission |
| `differential-field` | certified, formal, read, subtract |
| `execution` | exhaust |
| `exponential-normalization-classification` | output |
| `fraction-coefficient` | isRationalCoefficient |
| `hermite-reduction` | verifyHermite |
| `multivariate-gcd` | transition |
| `rational-decision-internal` | checkRationalCandidateWithin, integrateRationalWithin, verifyRationalDecisionWithin |
| `recursive-artifact-graph` | atom, list, packRecursiveArtifactGraph, record, unpackRecursiveArtifactGraph |
