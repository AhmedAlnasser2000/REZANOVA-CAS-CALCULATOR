# PORT2 G2a: Hermite reduction in t, and the residues and log terms (results)

Built on 2026-12-04 in `crates/rezanova-integration`. By the owner's decision for this gate only, G2a is committed once complete and verified, without a separate report; G2b follows directly and ends with the usual report.

## What G2a contains

- **`exp_hermite`:** Hermite reduction in t over a differential base (port of `first-level-rational-hermite`), generic over the `Differential` trait.
  - The power of t dividing the denominator is split off first: t is special, since t′ = a′t is divisible by t.
  - **Each square-free block v^m of the normal denominator:**
    - the block's share of the numerator comes from a Bézout identity;
    - the steps from m down to 2 each remove one power of v, since v is normal (gcd(v, D(v)) = 1 for the total derivative D);
    - what remains joins the residual.
  - **The result:** f = D(field part) + Laurent part + residual, with a square-free normal denominator in the residual.
  - **`check_exp_hermite`** checks that identity.
- **`exp_residue`:** the residues and log terms of the residual (port of `first-level-rational-residue`, `-residue-algebra`, `-selection` and the log-term construction).
  - **The resultant:** R(z) = res_t(D, A − z·D′) by Brown's subresultant PRS over Q(x)[z] (PORT1's generic `subresultant`), made monic.
  - **A coefficient of R with a nonzero derivative** is a nonconstant residue, which proves the integral non-elementary. The first such coefficient is the witness.
  - **Otherwise R descends to Q[z],** and each factor of its square-free decomposition gives log arguments. As in PORT1's `lrt`, the selection uses:
    - the indexed subresultant of that degree, or D itself;
    - made monic over Q(x)[z]/(q);
    - with zero divisors splitting q, in PORT1's partition order.
  - **Each term is TypeScript's:** the modulus q, the weight z mod q, the argument as a polynomial in z over Q(x)(t) reduced mod q, and its norm res_z(q, argument).

## Vectors

- **The exporter:** `tools/integration-port/vectors-exp-g2.ts` writes `tests/vectors/exp-g2.tsv`, one line per corpus integrand of one exponential family (80), with G2a's fields:
  - the special power, the field part, the Laurent part and the residual;
  - then the monic resultant, the nonconstant witness, the square-free decomposition and the log terms.
- **The shared head:** the lowered head is shared with G1's exporter in `lowered-text.ts`. G1's vectors regenerate byte-identically.
- **On the corpus:**
  - 38 integrands have no residual;
  - 24 have a nonconstant residue (exactly G0's 24 `nonconstant-residue` proofs);
  - 18 have constant residues with log terms.

## Results

- **Parity:** all 80 vectors match the TypeScript kernel byte for byte, natively with 64-bit and 32-bit digits and inside the plain and SIMD WebAssembly harness builds.
- **Hermite's identity** holds on every corpus integrand. The law tests cover:
  - the special power;
  - Laurent-only and square-free inputs;
  - a broken reduction, which fails the check.
- **The stop sweep** covers Hermite and the residues.
- **Speed (indicative; G2b measures the whole decision):** these stages take TypeScript's exporter 12.7 s on the corpus, including lowering and normalization, and Rust's replay 0.12 s.
