# PORT1 G1: the foundation (results)

Built on 2026-12-03 in `crates/rezanova-integration`. The owner asked for each gate's results, including the gains over the TypeScript kernel, before its commit. They were reported, then G1 was committed.

## What G1 contains

| Layer | Module | Ports | How parity is reached |
| --- | --- | --- | --- |
| L0 | `execution` | `execution` | Work and allocation budgets only, typed errors, integer costs from `rezanova-bigint`'s cost model. There is no integer-size or degree cap (PORT-DESIGN1 §6). |
| L1 | `integer`, `rational`, `field` | `rational`, `field` | Canonical rationals are unique. |
| L1 | `finite` | `factorization-modular` (primes, F_p), `factorization-finite` (splitting) | Small primes by trial division, as `isFactorPrime` does. Berlekamp's algorithm is deterministic. |
| L2 | `poly` | `polynomial`, `polynomial-domain`, `polynomial-division`, `pseudo-division`, `monic-division` | Divisions, monic GCDs and minimal Bézout cofactors are unique. Pseudo-division keeps the kernel's exponent and multiplier convention. |
| L2 | `subresultant` | `subresultant` | A faithful port of Brown's PRS, with the same scaling, signs, swapped-order rule and indexing. Its values depend on the algorithm, so they are checked against the TypeScript kernel byte for byte. |
| L2 | `square_free` | `polynomial-square-free` | Unique (scalar, then monic factors by increasing multiplicity). |
| L2 | `linear` | `arithmetic-linear`, `linear-system` | Gauss–Jordan with the kernel's row operations. The reduced form, particular solution and nullspace basis are unique. |
| L2 | `multivariate` | `multivariate-polynomial`, `multivariate-gcd` | The recursive primitive PRS. The GCD is unique once normalized to leading coefficient one. |
| L3 | `rational_function` | `rational-function` | The canonical form is unique, so the kernel's fast paths are unnecessary. Generic over the coefficient field, so Q(t)(x) needs nothing extra. |
| L3 | `quotient` | `quotient-algebra` (executed functions), `quotient-trace` | Reduced representatives, unit/zero-divisor splits and traces are unique. The trace is cross-checked by Newton sums, as the kernel's verifier does. |
| L3 | `factor` | `factorization-rational`, `factorization-integer`, `factorization-square-free` (univariate) | For G4. Monic irreducible factors over Q are unique, so the result equals the TypeScript factorizer's as a set. |

**Covered by uniqueness, with no separate port:**
- **`primitive-euclid`** (Bézout over K(t)[x]): the generic extended GCD over the fraction field gives the same unique result. It has its own test.
- **The rational branches of `number-field-polynomial-gcd` and `polynomial-linear-power`:** fast paths that return the same monic GCD.

**Replaced by Rust ownership, as PORT-DESIGN1 decided:** the owner registries, frames, caches, recursion trampolines (`recursive-execution`) and per-step re-verification. Self-checks that a later proof needs stay as functions: Bézout, unit analysis and splits, linear solutions. Final answers get the independent verifier in G3.

**Moved to G2, because they belong to the decision:**
- the differential field (Q(x) with d/dx, and its tower interface);
- the input normalization (`exponential-normalization*`: the rational classification and its restrictions with provenance);
- `shared-denominator`;
- `formal-primitive`.

**A deliberate change: factorization's recombination.**
- **TypeScript** tries every subset of the modular factors in mask order (2^r − 2 candidates), and on the first hit factors both parts again from scratch: a new prime, Berlekamp and Hensel lifting for each.
- **Rust** recombines once, by increasing subset size (Zassenhaus), removing each factor as soon as it is found.
- **The factors are the same.** Only the search changes, and G4's output has no TypeScript counterpart.

## Checks

- **Unit tests:** 35, covering ring and field laws, division identities, Bézout, the swap and degenerate subresultant cases against a Sylvester-determinant oracle, edge cases, tampered-proof rejection, and seeded families (LCG seed 20261203).
- **Differential vectors:** 273 vectors exported from the frozen TypeScript kernel by `tools/integration-port/vectors.ts` (deterministic; a rerun reproduces the file byte for byte). Rust matches all 273 byte for byte:
  - 40 pseudo-divisions;
  - 40 extended GCDs;
  - 40 subresultant chains over Q;
  - 45 subresultant chains over Q[t], 30 of them in LRT's shape D(x), A(x) − t·D′(x);
  - 40 canonical fractions;
  - 25 square-free decompositions;
  - 25 complete factorizations;
  - 18 traces.
  
  A corrupted expected value makes the test fail, so the comparison is live.
- **Resource stops:** every module under every work and allocation budget from zero to what it needs. It either finishes with the unlimited answer or stops with the typed stop, and stays stopped afterwards.
- **Both digit sizes:** all tests pass with 64-bit digits and with forced 32-bit digits.
- **Clippy** with `-D warnings`: 64-bit, 32-bit, wasm32 and wasm32 SIMD.
- **Also passing:** `cargo fmt --check`; the Rust policy check and its tests; the file-size check (largest crate file 358 code lines; 2,753 production code lines in all); lint on the exporter.
- **WebAssembly:** for now the crate builds and passes clippy for wasm32. Running the vectors inside WebAssembly comes with G5's Node harness, which will replay `g1.tsv` in both WebAssembly builds next to the corpus records.

## Gains over the TypeScript kernel

**Timing method:**
- Same machine; the same 273 inputs; mean of 20 passes.
- TypeScript runs under the app's real limits (`DEFAULT_INTEGRATION_LIMITS`), through vite-node on Node 24.
- Rust is an optimized native build. Its times include building the input polynomials; TypeScript's do not.
- Scratch timing scripts stay in `.task_tmp/port1/`.

| Operation | Cases | TypeScript (ms) | Rust native (ms) | Faster |
| --- | --- | --- | --- | --- |
| pseudo-division | 40 | 5.12 | 0.21 | 24× |
| extended GCD | 40 | 19.44 | 0.57 | 34× |
| subresultants over Q | 40 | 22.93 | 0.82 | 28× |
| subresultants over Q[t] (LRT) | 45 | 406.87 | 12.08 | 34× |
| canonical fractions | 40 | 27.44 | 0.40 | 69× |
| square-free decomposition | 25 | 58.56 | 0.86 | 68× |
| complete factorization | 25 | 132.96 | 1.16 | 115× |
| traces | 18 | 11.35 | 0.18 | 63× |
| **all** | **273** | **684.5** | **16.3** | **42×** |

**Read these numbers fairly:**
- **Per-step checks are left out.** The TypeScript time includes the kernel's per-step re-verification, which Rust replaces with one final-answer verifier (G3). That verifier's cost counts in G5's end-to-end timings.
- **The app will run WebAssembly, not native code.** WebAssembly is usually slower than native; G5 measures it per case.
- **G1 is the algebra only.** The whole integration's speed is measured at G5.

**No integer cap:**
- None of these 273 inputs reaches TypeScript's 2,048-bit cap.
- The cap stopped three of G0's 55 corpus cases, among them ∫dx/(x⁷ − x − 1), during verification. That happens at the G2/G3 level, where Rust has no such cap.
- Rust factors x⁷ − x − 1 and proves it irreducible in a unit test.
