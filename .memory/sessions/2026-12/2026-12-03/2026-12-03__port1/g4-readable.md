# PORT1 G4: the readability algebra for rational answers (results)

Built on 2026-12-03 in `crates/rezanova-integration`. Reported to the owner, then committed with the owner's OK. These are new algorithms with no TypeScript counterpart, so every result is checked by exact differentiation instead of by parity.

## What G4 contains

- **`quadratic`:** real quadratic fields Q(√d), with exact signs, square roots within the field, and square factors removed from d. The `RealField` trait covers both Q and Q(√d).
- **`sturm`:** exact real-root counting by Sturm sequences over Q or Q(√d).
- **`realform`:** for each irreducible factor f of a log term's modulus:
  - its roots u + iv in closed form: H(u) = res_v(Re f(u+iv), Im f(u+iv)) is factored, and each v found from a GCD;
  - accepted only when every root is covered within Q or one Q(√d);
  - then Bronstein's LogToReal: a real root gives u·ln|S(u, x)|, and a pair gives u·ln(A² + B²) + v·LogToAtan(A, B), with Rioboo's LogToAtan as a loop, so the arctangents take **polynomial** arguments and the result is continuous on the whole real line.
- **`readable`:** the record, built in this order:
  1. the familiar pieces, grouped by field;
  2. conjugate √d pairs written as a rational multiple of ln of the norm plus a √d multiple of ln of the quotient;
  3. equal coefficients merged (the owner's choice);
  4. logs of polynomials rather than of reciprocals;
  5. arctangent arguments with a positive leading coefficient;
  6. log arguments scaled to integer components;
  7. |·| dropped where Sturm proves an argument positive;
  8. conditions merged by polynomial, each flagged when Sturm proves it can never fail for real x.
- **`check_readable`:**
  - every canonical factor is covered exactly once;
  - each group's derivative, in its own field, equals the traces of the factors it replaces (G3's `certify_term`);
  - the whole derivative equals the integrand;
  - the conditions and flags are re-proved.

## Results

**Textbook forms** (asserted exactly, and each proved by differentiation):

| Integral | Readable form |
| --- | --- |
| ∫1/(x² + 1) | arctan x |
| ∫1/(x² − 1) | ½·ln\|(x − 1)/(x + 1)\| |
| ∫1/(x² + 2) | (√2/2)·arctan((√2/2)·x) |
| ∫1/(x² − 2) | (√2/4)·ln\|(x − √2)/(x + √2)\| |
| ∫1/(x³ + 1) | ⅓·ln\|x + 1\| − ⅙·ln(x² − x + 1) + (√3/3)·arctan((2x − 1)/√3) |
| ∫1/(x⁴ + 1) | (√2/8)·ln((x² + √2x + 1)/(x² − √2x + 1)) + (√2/4)·arctan(√2x + 1) + (√2/4)·arctan(√2x − 1) |
| ∫x/(x² + 2x + 5) | ½·ln(x² + 2x + 5) − ½·arctan((x + 1)/2) |
| ∫1/(x⁵ − x − 1) | stays the exact root sum (an irreducible quintic) |

**Coverage on the 114 corpus answers:**

| Kind of answer | Count |
| --- | --- |
| Fully familiar | 85 |
| Partly familiar | 1 |
| Root sum only (irreducible cubic or higher residues, which no single square root expresses) | 14 |
| No log part | 14 |

**Conditions:** 145 of 293 are proved always true for real x, so under the owner's choice about half drop from the main line.

**Mutations rejected:**
- a changed coefficient or argument;
- |·| removed where the argument changes sign;
- a dropped piece or group;
- a flipped always-true flag.

**Speed:** optimized native build, mean of 5 runs.
- Building the readable form: 30.7 ms for all 114 cases (median 0.11 ms; the slowest, `seeded-repeated-26`, 1.8 ms).
- The derivative check: 507 ms in all (median 0.47 ms).

**For later:** pieces in different fields (for example √2 and √3 in one answer) stay in separate groups and do not merge across them.
