# PORT1 G2: the rational decision (results)

Built on 2026-12-03 in `crates/rezanova-integration`. The results were reported to the owner, then G2 was committed with the owner's OK.

## What G2 contains

| Module | Ports | How parity is reached |
| --- | --- | --- |
| `normalize` | `exponential-normalization`, `-expression`, `-classification` (the rational branch), `requireRationalVariable`, `exponential-sum-bridge` | The lowered tree arrives as a flat list of nodes in the kernel's visiting order (checked, no recursion). Values are computed in Q(x). Restrictions keep TypeScript's order, node numbers, kinds and provenance, and errors keep its codes. On the rational path TypeScript's multivariate values are constants (its basis holds only the constant element), so their cancelled form is the canonical Q(x) value. |
| `hermite` | `constant-rational-hermite`, `hermite-reduction` | The rational part (zero integration constant) and the residual are unique. |
| `primitive` | `formal-primitive` | A term's modulus, its weight reduced mod q, and its argument reduced mod q. The norm is the Brown resultant over Q[x][a], as computed by the ported subresultants. |
| `lrt` | `lrt-reduction` | A faithful port: the PRS, the resultant's degree check, the square-free groups, the partition stack (factor popped first), the unit analyses from the top coefficient down, the selection and the monic normalization. |
| `decision` | `rational-decision-internal`, `rational-elementary-evidence` (producing side) | The candidate (Hermite, then LRT, factor-first order) and its conditions: the input denominator, the rational denominator and the log norms. |

**Moved to G3:** `shared-denominator`, because only the verifier's proof arithmetic uses it.

**Boundary:**
- The LaTeX lowering stays TypeScript (PORT-DESIGN1).
- Exponential atoms return `unsupported`; they are PORT2's. One corpus case, (e^x/e^x)·(1/x), is rational in TypeScript after cancellation but contains exponential atoms, so Rust leaves it to PORT2.

## Checks

- **Corpus:** `tools/integration-port/corpus.json` has 119 cases: G0's 55, normalization shapes (cancellations, nested fractions, negative and zero powers, decimals, errors, exponentials, other variable names), and 40 seeded functions with repeated denominator factors.
- **Differential vectors:** `tools/integration-port/vectors-g2.ts` writes `tests/vectors/g2.tsv`. The file is deterministic: a rerun is identical. All 119 lines match Rust byte for byte:
  - 114 complete results: restrictions, integrand, rational part, LRT terms and conditions;
  - 3 normalization errors (two `division-by-zero`, one `invalid-input`);
  - 2 exponential cases, `unsupported` in Rust.
  
  A corrupted line fails the test.
- **Stops:** the stop sweep now also covers Hermite, LRT, the candidate, and normalization with the candidate.
- **The usual gate set** passes:
  - tests at both digit sizes (38 unit tests and 3 integration tests);
  - clippy in all four configurations;
  - formatting;
  - ESLint and type checks on the exporters;
  - file sizes.

## Gains over the TypeScript kernel

**Method:**
- Normalization plus the rational candidate; the lowering is excluded on both sides.
- Mean of 5 runs per case.
- TypeScript under the app's real limits (`DEFAULT_INTEGRATION_LIMITS`), through vite-node on Node 24.
- Rust as an optimized native build.
- Scratch scripts in `.task_tmp/port1/`.

**Results:**
- **The 114 cases with a candidate:** TypeScript 7,171.8 ms in all, Rust 64.9 ms, **111× faster**. Per case the median is 115× (50× to 772×).
- **The slowest TypeScript cases:**
  - `seeded-9`: 522.0 ms against 4.1 ms (127×);
  - `seeded-repeated-26`: 437.3 ms against 3.4 ms (127×);
  - `seeded-repeated-38`: 377.2 ms against 3.1 ms (123×).
- **∫1/(x⁷ − x − 1)**, a TypeScript cap case: 153.6 ms against 3.1 ms (50×). TypeScript produces all three cap cases' candidates under the app's limits. Its 2,048-bit cap stops them later, in verification (G3's ground).

**Read fairly:**
- TypeScript's producers re-verify each step, while Rust leaves verification to G3's independent verifier. That verifier's cost counts in G5's end-to-end timings.
- The app will run WebAssembly, not native code; G5 measures it.
