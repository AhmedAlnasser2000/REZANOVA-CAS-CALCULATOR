# PORT2 G3b: non-elementarity certificates and proof kinds 3 and 4 (results, with G3's gains)

Built on 2026-12-04 in `crates/rezanova-integration`, directly after G3a. Reported with the gains of both halves before the commit, and committed with the owner's OK.

## What G3b contains

- **`exp_certificate` (L7):** the certificates and their producer, `certify_nonelementary`. The owner's rule: the claim plus its certificates, checked by identities only.
  - **Nonconstant residue (kind 3):**
    - Hermite's field part F, Laurent part L and residual A/D, with f = D(F) + L + A/D;
    - L's denominator a power of t; deg A < deg D; t ∤ D;
    - D normal by s·D + u·D(D) = 1;
    - the Brown chain of D and A − z·D(D) over Q(x)[z]: each step's pseudo-quotient, next remainder and principal coefficient;
    - the resultant's scalar and monic form, with degree deg D;
    - the first monic coefficient with a nonzero derivative.
  - **Laurent (kind 4):**
    - F and the residue logs with G3a's derivative certificates, such that f − D(F) − Σ log derivatives is a Laurent polynomial in t;
    - the power k whose coefficient's equation y′ + k·g′·y = c_k fails;
    - the Risch certificate:
      - the cleared triple, checked proportional to (1, a, b);
      - A's square-free decomposition, with u·P + v·P′ = 1 for the product P of its factors;
      - each valuation split, a gcd with Bezout cofactors that divides both sides;
      - the polynomial triple, checked proportional to (A·U, B·U − A·U′, C·U²);
      - the linear system's inconsistency witness.
- **`exp_certificate/check.rs`:** `check_nonelementary`. A source test keeps it free of Hermite, resultants, GCDs, the Risch and linear solvers and unit analysis. The Hasse derivatives, the denominator bound, the degree bound and the coefficient system are recomputed from the stated values.
- **Proof kinds 3 and 4 (`proof/negative.rs`):** a new wire form for polynomials over Q(x)[z]. The condition codec is shared with kind 2.
- **Supporting changes:**
  - `rde` keeps its certificate evidence: the decomposition, the valuation splits with Bezout cofactors (`extended_gcd` instead of `gcd`), and the witness, normalized so that witness·rhs = 1;
  - `exp_residue` exposes the resultant's inputs and ring;
  - G3a's per-term check is shared as `check_log_term`.

**Departures from the plan, both soundness-neutral:**
- **Only the failing equation is certified.** The plan listed the earlier components' solutions too, but one unsolvable coefficient suffices.
- **The clearing and the polynomial equation are checked by proportionality**, not by gcd cofactors. Any common factor leaves the equation and the bounds unchanged.

**Uniqueness, found by the mutation tests:**
- **Hermite's field part:** for e^{x²}, F = x instead of 0 still left an unsolvable coefficient, so the proof was valid but not unique. The check now requires Hermite's field-part shape (proper in t, denominator prime to t), which makes F unique.
- **The witness:** for a system with no columns, any multiple of the witness worked, until it was normalized as above.

## Results

- **Round trips:** all 29 corpus proofs (24 nonconstant-residue, 5 Laurent) certify, export, replay and re-encode to the same bytes.
- **Rejected:**
  - every tampered value: binding, conditions, Hermite's parts, normality, chain steps, principal coefficients, scalar, witness index, power, cleared triple, decomposition, cofactors, splits, polynomial triple, witness, log certificates;
  - every flipped byte, every truncation and a trailing byte;
  - another integrand's proof, an answer replayed as a negative and the reverse, and out-of-bounds input.
- **Stop sweeps:** certify, check, encode, decode and replay, for both kinds.

## Gains of G3 over TypeScript (both halves)

**Method (PORT1 G3's):**
- **TypeScript:** New Integration's service with the app's default limits, its own `verification` and `export` timings and artifact size, mean of 3 runs per case, in batches of 9 cases per process.
- **Rust:** an optimized native build of `certify`, `encode` and `replay`, mean of 5 runs.
- **Scratch tools:** `.task_tmp/port2-g3/`, not committed.

| | TypeScript | Rust native | Gain |
| --- | --- | --- | --- |
| Verification, 51 answers | 1,639 ms | 31.9 ms | 51× (per case: median 35×, 12× to 218×) |
| Verification, 24 nonconstant-residue proofs | 1,817 ms | 32.2 ms | 57× (median 45×) |
| Verification, 5 Laurent proofs | 18 ms | 0.1 ms | 121× (median 57×) |
| Verification, all 80 | 3,473 ms | 64.2 ms | **54×** (median 39×, 6× to 293×) |
| Export, all 80 | 16,216 ms | 0.45 ms | about 36,000× |
| Saved size, the 76 that both save | 40,021 KiB | 76.3 KiB | **524× smaller** (median 534×) |

- **Saving:** TypeScript cannot save 4 of the 24 nonconstant-residue proofs (`seeded-3`, `-4`, `-20`, `-21`): its export stops at the artifact node limit. Rust saves each in 1.5–2.2 KB.
- **Reopening** (Rust replay: normalization, decoding and the identity checks): 51 ms for the 51 answers and 76 ms for the 29 negatives.
- **Reading these numbers fairly:**
  - TypeScript's artifact also holds the request, the normalization evidence, the correspondence and every stage's evidence, and its export builds and bounds the whole envelope.
  - Rust's certificates hold only what soundness needs.
  - These are native numbers; G5 measures WebAssembly.
