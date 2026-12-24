# PRIMES2 specification: `rezanova-primes` P2 (big-number primality and N±1 proofs)

Date: 2026-12-24. Status: **draft for the owner's approval.** Roadmap: `docs/architecture/primes/primes-roadmap.md` (P2). Previous gate: PRIMES1 (P0 + P1), `docs/architecture/primes/primes1-spec.md`, merged as PR #165.

## 1. Intent

PRIMES1 answers questions about machine words, below 2^128. PRIMES2 takes the crate to integers of any size:
- every answer is still proved, probable or undecided;
- a proof carries a certificate that a small checker can verify without trusting the search.

The proofs here are the classical N−1, N+1 and combined tests of Pocklington, Morrison and Brillhart–Lehmer–Selfridge. They prove a prime when enough of N−1 or N+1 can be factored. General big primes, whose N±1 do not factor enough, get proofs in P5 (ECPP). Until then they are answered `Probable(Bpsw2021)`, honestly labelled.

**Owner decisions (2026-12-24):**
- the roadmap order: no ECPP in P2;
- the proof-tool study is its own gate (§9);
- Primo is run once outside the repository to make frozen sample certificates;
- build on `rezanova-bigint`'s public operations, and ask the bigint session now for products that keep values in Montgomery form (§7);
- a review handoff for Gemini once this spec and the plan are settled, before any P2 code is written.

## 2. Non-goals

- ECPP, class polynomials, full-size ECM, P−1/P+1 factoring and quadratic sieves: P3–P5.
- Machine-checking the checker: P6 (the tool is chosen in the separate study gate).
- A Number Theory workspace, or any app screen. Workspaces call the crate when their sessions choose.

## 3. The contract (unchanged from PRIMES1, extended to `BigInt`)

- **Results:** every result, certificate and work count is identical natively and in both WebAssembly builds, with 32- or 64-bit bigint digits, and does not depend on call order.
- **Determinism:** no floating point, timer, thread count or CPU-specific code. Thresholds are stated in bits, and every loop has a stated bound.
- **Answers:** `Primality::{Prime(Certificate), Composite(Witness), Probable(ProbableTest), Undecided(Effort)}` and the four factor statuses keep their PRIMES1 meanings.
- **Work:** every metered step is charged before it runs, in bigint `Cost` units, so budgets keep one currency.
  - `rezanova-primes` declares its own figures for big-number steps in its cost table, as PRIMES1 did for words. A modular product modulo an n-word N is charged as bigint's `mul` plus `div_rem` figures for those sizes; a modular power and a gcd use bigint's `mod_pow` and `gcd` figures.
  - These are declared figures, independent of how bigint implements the operation, so bigint's faster products (§7) change no work count.
  - Adding the big-number entries moves `COST_MODEL_VERSION` to 2. Equation reviews the change with the interface (§10).
- **Below 2^128,** every new function answers exactly as the word functions do, with the same work. It delegates to them.

## 4. Public functions (new)

| Function | Returns | Notes |
| --- | --- | --- |
| `is_prime(n: &BigInt, m: &mut dyn Meter)` | `Primality`: `Probable(Bpsw2021)`, `Composite`, or `Undecided` | Strengthened BPSW (Baillie–Fiori–Wagstaff 2021) at any size; trial division first. n ≤ 1 and negatives give `Composite(Small)` |
| `prove(n: &BigInt, m)` | `Prime(Certificate)`, `Composite`, or `Undecided(Effort)` | Below 2^128 it is PRIMES1's Pratt. Above, it tries N−1, then N+1, then combined, recursing on the factors it found. When too little of N±1 is factored within the budget, it returns `Undecided`, recording what was factored |
| `jacobi(a: &BigInt, n: &BigInt)` | `Option<i8>` | `None` unless n is odd and positive |
| `kronecker(a: &BigInt, n: &BigInt)` | `i8` | Defined for every n, including 0, negatives and even n |
| `Certificate::to_pari(&self)`; `from_pari(s: &str, m: &mut dyn Meter)` | `Option<String>`; `Option<Certificate>` | PARI's N−1 format, `[N, [p1, …, pk]]`, nested for large factors. `to_pari` gives `None` when a step has no N−1 form (`morrison`, `bls-combined`). PARI omits witnesses and sub-proofs for primes below 2^64, so `from_pari` searches for them, metered, on the untrusted side. Its result is accepted only through `check` |
| `Certificate::to_primo(&self)`; `from_primo(s: &str, m: &mut dyn Meter)` | `Option<String>`; `Option<Certificate>` | Primo's N−1 and N+1 step types only, for certificates whose shape Primo can express (`None` otherwise). Primo's format never constrains how our own certificates are built. Primo's ECPP steps are read at P5 |

The existing `check(&Certificate)`, `to_text` and `from_text` take the new steps (§5). The interface review covers these functions together with PRIMES1's (§10).

## 5. Certificates v2 and the checker

**Text form v2:**
- header `rezanova-primes certificate v2`;
- `from_text` still reads v1 exactly as before;
- `to_text` writes v1 when every step is v1 (`small`, `pratt`), and v2 otherwise.

New step lines, ascending by p, each p once, the last being the certified prime, as in v1:

- **`pocklington <N> <F-factors> <witnesses>`.** Pocklington's theorem as in Brillhart–Lehmer–Selfridge (1975), Theorem 4, with N − 1 = F·R and F's factorization listed.
  - Each prime q | F has its own witness a_q, with a_q^(N−1) ≡ 1 (mod N) and gcd(a_q^((N−1)/q) − 1, N) = 1.
  - If F² > N, then N is prime.
- **`bls-cube <N> <F-factors> <witnesses>`.** The cube-root N−1 test (BLS 1975, Theorem 5): the same conditions with F³ ≥ N, plus the theorem's condition on the base-F digits of N.
- **`morrison <N> <F-factors> <lucas-params>`.** The N+1 test (Morrison 1975; BLS 1975, Theorem 15), with N + 1 = F·R.
  - For each prime q | F, a Lucas pair (P, Q) with D = P² − 4Q and (D/N) = −1, N | U_(N+1), and gcd(U_((N+1)/q), N) = 1.
  - If F > √N + 1, then N is prime.
- **`bls-combined <N> <F1-factors> <F2-factors> <witnesses> <lucas-params>`.** The combined N²−1 tests (BLS 1975, §5), with partial factorizations of N − 1 and N + 1.

Every q that is not below 2^16 is the p of an earlier step, as in v1.

**The exact conditions of each step are taken from the cited theorems, not paraphrased:**
- The papers are BLS 1975 and Morrison 1975, supplied by the owner where they cannot be fetched here.
- The plan's first checker task fixes, from those papers, which theorem each step type uses, and transcribes its conditions into `check.rs`'s documentation.
- Each step line carries every parameter its theorem uses: for example the cube-root test's m, a trial-division bound B on the unfactored cofactors, or a single discriminant D when the N+1 theorem requires one for all q.
- A trial-division bound is allowed only up to 2^16, so the checker redoes that division within its stated work bound.
- Every condition gets a test that fails without it, by hand-mutation as in PRIMES1.

**The checker stays the trust anchor:**
- it uses `BigInt` operations and its own trial division only, with no tables and nothing from the search code;
- it is unmetered;
- it rejects non-canonical certificates;
- PRIMES1's 2^128 limit on proof steps is lifted, with a stated bound on the work per step: exponents are below bit-length(N), and a size limit on N is stated in bits;
- Konyagin–Pomerance's F ≥ N^(3/10) is not used in P2.

## 6. Provers (untrusted search)

**Big-number BPSW:**
- Jacobi and Kronecker symbols, and the strong Lucas test with V and Euler checks, on `BigInt`;
- Selfridge exhaustion decided by Miller–Rabin to fixed bases only where a published bound makes it exact; above that, `Undecided`.

**Partial factorization of N ± 1,** each step bounded and charged:
1. trial division by the primes below 2^16;
2. perfect powers;
3. the PRIMES1 word cascade on cofactors below 2^128;
4. Pollard–Brent rho on `BigInt` cofactors, with a declared iteration bound.

The found prime factors are proved recursively, by the cheapest step that applies.

**Choice of step.** With F₁ | N − 1 and F₂ | N + 1 the factored parts:
- `pocklington` if F₁² > N;
- `morrison` if F₂ > √N + 1;
- `bls-cube` if F₁³ ≥ N;
- `bls-combined` when its condition holds;
- otherwise `Undecided`. The effort's ledger records how many bits of N − 1 and N + 1 were factored, under a new `Method` variant. The factors themselves are not kept in P2; resuming from a partial factorization is P3's partial-factorization state machine.

Feasibility is checked cheaply first, as FLINT does (lcm(F₁, F₂)³ > N).

**Witnesses:** the smallest a ≥ 2, and the smallest (P, Q) in a fixed order. Searches are bounded; a Fermat failure gives `Composite(Base(a))`.

## 7. What the bigint session is asked for (in writing, owner's decision)

Products that keep a value in Montgomery form, on `MontgomeryCtx`: into and out of the form, product, square, add and subtract, with scratch reused, plus `cost.rs` entries for each.

**Measured today, 2026-12-24** (one thread, this machine):

| Digits | `MontgomeryCtx::mod_pow`, 2^(N−1) | `mod_mul` |
| ---: | ---: | ---: |
| 100 | 0.07 ms | 0.9 µs |
| 300 | 0.71 ms | 2.3 µs |
| 1,000 | 21.4 ms | 22.8 µs |
| 2,000 | 162 ms | 87 µs |

At 1,000 digits, `mod_mul` costs about 3.5× a product inside `mod_pow`, because it converts on every call. That makes BPSW's Lucas half about 150 ms; with in-form products it would be about 20 ms.

P2 is built on today's `mod_mul` and does not wait. When the products land, it switches to them, with no change to any answer or work count. The work counts follow `cost.rs`, not the implementation.

## 8. Tests and frozen data

Frozen data is generated once, outside the repository, with PARI/GP (installed here) and, once, Primo (its Linux build, at the owner's word). They enter tests only as data, with provenance recorded.
- Primo's site, which also holds its certificate-format documentation, is requested with an approval card when that task starts.
- If Primo needs a display, it runs under a virtual one. If it cannot run here, the owner runs it on a list of numbers given in the plan, and its files are frozen.

**Big-number BPSW agreement:**
- random odd numbers and primes of 150, 300, 600 and 1,000 digits, matched against PARI `ispseudoprime`;
- products of two primes near each size;
- the Carmichael numbers and strong base-2 pseudoprimes above 2^128 that are published.

**Proofs:**
- primes of special shapes (k·2^n ± 1, primes with smooth N±1, Mersenne exponents), with PARI's N−1 certificates (`primecert(N, 1)`);
- random primes of 40–100 digits, for the coverage report.

**Round trips:**
- our certificates exported to PARI's format and accepted by `primecertisvalid` (frozen verdicts);
- PARI's certificates imported and accepted by our checker;
- Primo's N−1 and N+1 certificates imported and checked;
- our exports in Primo's format checked by Primo once (frozen verdicts) and by the open-source `ecpp-verifier`.

**The forged-certificate corpus,** every item rejected:
- PARI 2.19.1's accepted N−1 forgeries, imported: `[15,[2,7]]`, `[4,[3]]`, `[341,[2,5,17]]`;
- for each step type, a hand-built composite that passes every condition but one;
- the PRIMES1 Pratt forgeries;
- PARI's own N−1 certificates for partial factorizations (for example `[3·2^189+1, [2]]`), imported and checked under the step our rule picks;
- PARI's ECPP forgery is kept for P5.

**Golden cases on four builds:** new ops `isprime_big`, `prove_big`, `check` with v2, `pari_in`, `pari_out` and `primo_out`. No golden output starts with `error:`.

**The budget sweep** is extended to the new functions.

## 9. The proof-tool study (separate gate, owner's decision)

PRIMES-PROOF-STUDY compares Rocq with CoqPrime against Lean 4 with Aeneas, each on a small prototype checker. It needs sites this environment blocks: Rocq's and Lean's download servers, and Mathlib's cache. I'll request access with an approval card when the study starts.

Its result feeds P6. It does not block PRIMES2, and PRIMES2 does not block it.

## 10. Interface review

Equation, Integration, Graphing and the numerics session review §4 together with PRIMES1's interface, whose answers are still pending. Their answers are folded in before PRIMES2's last commit.

## 11. Measurement targets (native, one thread; wasm32 measured beside)

| Function | Target | Reference |
| --- | --- | --- |
| `is_prime` on a random 1,000-digit odd number | measured (composites exit after trial division or the base-2 test) | — |
| `is_prime` on a 1,000-digit prime | measured until bigint's in-form products land; then within 2× PARI | FLINT 23 ms, PARI 35 ms |
| `prove` on a 1,000-digit k·2^n + 1 prime | within 1.5× one `is_prime` on it | — |
| `check` on that certificate | within one `is_prime` | — |
| Coverage: share of random primes of 40, 60, 80 and 100 digits that `prove` proves within a fixed budget | measured and reported | — |

## 12. Before the new code: PRIMES1's housekeeping

These come first, from the final review's list:
- split `word/factor.rs`, which is at 1,273 of 1,300 code lines;
- fold the duplicated helpers: the small-prime sieves, the divide-by-multiplication tables, the square filters, the meter wrappers and `pratt::pow`;
- the deferred documentation fixes from the PRIMES1 dossier (`rulings-and-minors.md` and the late items).

## 13. Delivery

- **Execution:** task by task, each reviewed, then a final whole-branch review. The fallback order after safety-filter stops stays Opus, then Sonnet 5.6, then Fable 5.2, with Fable reviewing the complicated parts.
- **Backups:** each task is pushed to the branch as a backup, with the records check green.
- **Commits, on the owner's word:**
  1. the housekeeping, plus big-number BPSW, Jacobi and Kronecker;
  2. the provers, certificates v2, the checker steps, import and export, the forgery corpus and the records.

## 14. Risks

- **The checker's conditions must match the theorems exactly.** This is mitigated by transcription from the papers (BLS 1975, Morrison 1975), a test per condition and the Gemini review. The owner can supply papers that cannot be fetched here.
- **The safety filter.** The factoring code may trigger it again; the fallback order applies.
- **Primo's licence** permits free use. Its output is used as frozen data only, never shipped.
- **Coverage.** Most random big primes stay `Probable` until P5. This is stated in every answer's label and in the coverage report.
