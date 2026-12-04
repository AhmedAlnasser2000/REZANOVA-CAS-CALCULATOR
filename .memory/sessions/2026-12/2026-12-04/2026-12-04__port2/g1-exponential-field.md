# PORT2 G1: the exponential field and the exponential normalization (results)

Built on 2026-12-04 in `crates/rezanova-integration`. Reported to the owner before the commit.

## The owner's decision

**A permanent trait, with the exponential built on it now** (2026-12-04).
- `differential::Differential` is the lasting contract, "a field with a derivative". The decision code (G2) is written against it.
- **Two fields implement it now:** Q(x), and one exponential over any differential base, used as Q(x)(t).
- **PORT3 adds** a logarithmic extension and a run-time stacker for towers whose height depends on the input, on the same trait. Nothing in PORT2 is replaced.
- **No logarithmic or multi-level code** is written in PORT2.

## What G1 contains

- **`differential`:**
  - the trait, and Q(x) with d/dx;
  - `Exponential<F>`, one exponential monomial over any differential base F, with t′ = a′·t: the field F(t) of canonical fractions of polynomials in t over F;
  - the total derivative of polynomials in t, and D(n/d) = (P(n)·d − n·P(d))/d²;
  - powers, the generator and the embedding of F.
- **The GCD hook:** reducing fractions in F(t) needs the GCD of polynomials in t over F, through `Differential::poly_gcd`. Its default is Euclid's algorithm. Q(x) overrides it: clear the denominators into Q[x][t], run Brown's subresultant PRS there with exact divisions only, and make the last nonzero remainder monic in t. The monic GCD is unique, so the canonical fractions are the TypeScript kernel's.
  - **Measured:** Euclid over Q(x) took up to 2.5 s for one derivative on the corpus.
  - **The first replacement failed:** a recursive primitive PRS over Q[t, x] (PORT1's multivariate GCD) stalled on a field-law case, using over 10¹² work units before its budget stopped it.
  - **The PRS fixed both:** that sum takes 135 ms, and the whole G1 vector test went from 10.4 s to 0.12 s.
- **`admission`:** admitting t = e^a over Q(x), as `buildExponential` and `verifyAdmission` do.
  - **The batch:** every argument a rational multiple of one nonconstant argument, scaled to integer exponents with gcd 1 and a positive leading coefficient; each original argument becomes the alias t^k.
  - **The transcendence obstruction:** a polynomial part (`polynomial-part`), or a finite pole of order m whose derivative has order m + 1 (`finite-pole`).
  - **The rest of the record:** the square-free decomposition of a's denominator, the condition that it is nonzero, and the rule t′ = a′t.
  - **Refusals keep TypeScript's reasons:** `constant-extension` and `not-rational-multiples`.
  - **`check_admission`** re-proves every hypothesis without running a producer.
- **`normalize`, generalized: one implementation for every integrand, as in TypeScript.**
  - **The basis (`normalize/basis`):** the arguments and the constant 1 over a common denominator, the reduced row echelon form over Q, scales, the basis and integer coordinates.
  - **Each node's value:** a fraction of multivariate polynomials over Q(x) in the basis's exponentials, reduced by the GCD and scaled to a denominator whose first term has coefficient one.
  - **The restrictions,** including `argument-denominator`.
  - **The classification (`normalize/classify`):** rational, one exponential family (argument and sorted power terms), or unsupported (`constant-extension`, `independent-families`).
  - **PORT1's `normalize` is now the rational path's view of it.** Integrands with exponential atoms stay `unsupported` there, as PORT1's records require.
- **`execution_input`:** the integrand as the decision receives it (port of `constructExecutionInput` and `classifiedFieldInput`). An exponential classification is admitted as Q(x)(t) and becomes Σ cₖtᵏ / Σ dₖtᵏ.
- **Replaced by Rust types:** TypeScript's owner registries, owner chains, immutability checks and forged-prototype checks.

## The corpus and vectors

- **`tools/integration-port/corpus-exponential.json`:** G0's 89 cases as data.
- **`tools/integration-port/vectors-exp-g1.ts`** writes two files:
  - **`exp-g1.tsv`,** 86 corpus vectors (the lowering rejects 3 sources: e^{e^x}, 2^x and e^e). Per case:
    - the lowered nodes;
    - the basis, restrictions, root value and classification;
    - the admission of all exponential arguments;
    - for one exponential family: the app's admission, the integrand in Q(x)(t) and its derivative.

    80 are exponential, 3 rational, 2 unsupported and 1 an error (1/(e^x − e^x)).
  - **`exp-laws.tsv`,** 34 law vectors:
    - sums, products, quotients and derivatives of seeded elements of Q(x)(t) over 8 arguments (x, 2x, −x, x², 1/x, x/(x+1), x² + x, (x−1)/(x+1)²);
    - 10 admission batches.
- **The canonical text (`text.ts`)** gains Q(x), polynomials over Q(x), Q(x)(t) and multivariate fractions; the Rust harness (`harness/exp`) prints and parses the same.

## Results

- **Parity:** all 86 corpus vectors and all 34 law vectors match the TypeScript kernel byte for byte. This holds natively with 64-bit and 32-bit digits and inside the plain and SIMD WebAssembly harness builds.
- **PORT1 is unchanged where it is compared.**
  - The G1 and G2 vectors, the proof and readable tests, and the 178-case records still give 175 identical and 3 better.
  - Every full result is byte-identical to PORT1's apart from usage. That was checked against `09aaa9d3`'s code on all 178 problems.
  - The work counts rose a little (for example 84,455 → 105,770 on a small case), because the rational path now runs the general normalization. So the records digest was re-pinned (`486ef021a946d761` → `187e053e0d49885f`).

**Speed.** Each side is measured on the same steps: TypeScript through vite-node on Node 24, mean of 5 runs after a warm-up pass; Rust as an optimized native build, one warm-up run, then the mean of 5. Lowering is excluded.

| Step | TypeScript | Rust | Overall | Per case |
| --- | ---: | ---: | ---: | --- |
| Normalization, admission and execution input (86 cases) | 4,301 ms | 80.6 ms | 53× | median 15×, 7×–146× |
| The integrand's derivative in Q(x)(t) (80 cases) | 54,095 ms | 22.4 ms | 2,415× | median 167×, 7×–4,638× |

- **The slowest TypeScript derivatives** take 7.8–9.7 s each (`seeded-3`, `-20`, `-4`, `-7`); Rust takes about 2 ms.
- **TypeScript's derivative time includes its dual-number check;** Rust's verification comes at G3.

## Tests added

- **`tests/vectors_exp_g1.rs`:** the two vector files, through the shared harness.
- **Unit tests:**
  - **`differential`:**
    - t′ = a′t for four arguments;
    - D agrees with d/dx on Q(x);
    - Leibniz's rule, the quotient rule, additivity and constants;
    - the Q(x) GCD against Euclid;
    - canonical powers and fractions.
  - **`admission`:**
    - scaling, orientation and aliases;
    - both obstructions;
    - the refusals;
    - the check rejecting a constant argument, exponents with gcd 2, an alias that does not reconstruct, the wrong obstruction, missing conditions, a wrong rule and a negative orientation.
- **The stop sweep** gains the exponential normalization, the admission, the execution input and the derivative.
