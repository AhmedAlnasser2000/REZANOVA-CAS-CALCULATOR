# PRIMES2 specification: `rezanova-primes` P2 (big-number primality and N±1 proofs)

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24; to be planned, reviewed by Gemini, then built.** Roadmap: `docs/architecture/primes/primes-roadmap.md` (P2). Previous gate: PRIMES1 (P0 + P1), `docs/architecture/primes/primes1-spec.md`, merged as PR #165.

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
  - `rezanova-primes` declares its own figures for big-number steps in its cost table, as PRIMES1 did for words. A modular product modulo an n-word N is charged as two of bigint's `mul` figures (the product plus a Montgomery reduction); a modular power and a gcd use bigint's `mod_pow` and `gcd` figures. Sizes come from bit lengths (bigint's 64-bit `words`), so counts are the same on 32- and 64-bit digits.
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

New step lines, ascending by p, each p once, the last being the certified prime, as in v1. Each step implements a named theorem of Brillhart, Lehmer and Selfridge (*Math. Comp.* 29, 1975, 620–647), "BLS", or Morrison (*Math. Comp.* 29, 1975, 181–182). Both papers were supplied by the owner on 2026-12-24.

The notation is BLS's:
- N − 1 = F₁R₁, with F₁ the even factored portion, (F₁, R₁) = 1 and R₁ > 1;
- N + 1 = F₂R₂, likewise;
- F̄₁ = F₁/2 and F̄₂ = F₂/2.

| Step | Theorem | What the line carries |
| --- | --- | --- |
| `pocklington` | BLS Theorem 4 with Corollary 1 (F₁ > √N); or with Corollary 3 (all prime factors of R₁ are ≥ B₁, condition (II) holds, and B₁F₁ > √N) | F₁'s factorization; a witness a_i for each prime p_i dividing F₁ (condition (I): N is a pseudoprime to base a_i, and (a_i^((N−1)/p_i) − 1, N) = 1); for the B₁ form, B₁ and the witness for R₁ (condition (II)) |
| `bls-cube` | BLS Theorem 5 (parameter m ≥ 1, with λF₁ + 1 ∤ N for 1 ≤ λ < m, and inequality (4)); or Theorem 7 (B₁, condition (II), inequality (10)). In both, N is prime if and only if s = 0 or r² − 8s is not a square, where R₁ = 2F₁s + r and 1 ≤ r < 2F₁ | as for `pocklington`, plus m or B₁ |
| `morrison` | Morrison's theorem = BLS Theorem 16, with Corollary 8 (F₂ > √N + 1); or with Corollary 10 (B₂, condition (IV), B₂F₂ > √N + 1) | F₂'s factorization; **one discriminant D** with (D/N) = −1, and for each prime q_i dividing F₂ a Lucas pair (P_i, Q_i) with P_i² − 4Q_i = D, N dividing U_(N+1), and (U_((N+1)/q_i), N) = 1 (condition (III)); for the B₂ form, B₂ and the pair for R₂ (condition (IV), **with the same D** as (III): the paper's ε_n = (D/n) is shared; without it the composite 209 = 11·19 passes, as Gemini's review showed and we confirmed) |
| `bls-cube-plus` | BLS Theorem 17 (m) or Theorem 19 (B₂). N is prime if and only if s = 0 or r² + 8s is not a square, where R₂ = 2F₂s + r and \|r\| < F₂ | as for `morrison`, plus m or B₂ |
| `bls-combined` | BLS Theorem 20 (conditions (I)–(IV) with one D, B₁, B₂, m; G as defined there; N < G(B₁B₂F₁F̄₂ + 1)). Corollary 11 is not used: the checker tests Theorem 20's inequality directly | both factorizations, the witnesses and Lucas pairs, R₁'s witness and R₂'s pair, B₁, B₂ and m |

BLS Theorem 21 (algebraic factors of N ± 1) is not used in P2.

**Beyond the paper's text, the checker also tests explicitly:**
- N odd and N > 1;
- the exact products F₁R₁ = N − 1 and F₂R₂ = N + 1;
- canonical witnesses 2 ≤ a < N;
- for each Lucas pair, P² − 4Q = D, Q ≠ 0 and gcd(N, Q) = 1;
- s ≥ 0 and r in its stated range;
- r² − 8s and r² + 8s evaluated in signed arithmetic, with a negative value not a square.

R₁ = 1 (or R₂ = 1) is allowed in the plain `pocklington` (Corollary 1) and `morrison` (Corollary 8) forms, whose proofs do not use R > 1. It is rejected in every form that uses (II), (IV), or R = 2Fs + r.

A bound B₁ or B₂ asserts that R₁ or R₂ has no prime factor below it. The checker confirms this by its own trial division, so B ≤ 2^16.

Every q that is not below 2^16 is the p of an earlier step, as in v1.

**The exact conditions of each step are taken from the theorems in the table, not paraphrased.** The plan transcribes each statement verbatim from the papers into `check.rs`'s documentation, including BLS's standing assumptions: F₁ and F₂ even, (F₁, R₁) = (F₂, R₂) = 1, and R₁, R₂ > 1. Every condition gets a test that fails without it, by hand-mutation as in PRIMES1.

**The checker stays the trust anchor:**
- it uses `BigInt` operations and its own trial division only, with no tables and nothing from the search code;
- it is unmetered;
- it rejects non-canonical certificates;
- PRIMES1's 2^128 limit on proof steps is lifted, with a stated bound on the work per step: exponents are below bit-length(N), and a size limit on N is stated in bits;
- Konyagin–Pomerance's F ≥ N^(3/10) is not used in P2.

## 6. Provers (untrusted search)

**Big-number BPSW:**
- Jacobi and Kronecker symbols, and the strong Lucas test with V and Euler checks, on `BigInt`;
- a Selfridge search that runs out: strong tests to the bases 3 to 37 first, where any failure is an unconditional `Composite(Base)`; if all pass, `Undecided`, since n > ψ13 there.

**Partial factorization of N ± 1,** each step bounded and charged:
1. trial division by the primes below 2^16;
2. perfect powers;
3. the PRIMES1 word cascade on cofactors below 2^128;
4. Pollard P−1, stage 1 only, with B1 = 2^16, on `BigInt` cofactors (owner's decision, 2026-12-24, from the outside review). Stage 2, P+1 and ECM stay in P3;
5. Pollard–Brent rho on `BigInt` cofactors, with a declared iteration bound.

The found prime factors are proved recursively, by the cheapest step that applies.

**Choice of step.** With F₁ | N − 1 and F₂ | N + 1 the factored parts, and B the trial-division bound reached (at most 2^16), the prover takes the first step whose theorem's inequality holds, cheapest first:
1. `pocklington`;
2. `morrison`;
3. `bls-cube`;
4. `bls-cube-plus`;
5. `bls-combined`, with m chosen as BLS's Remark 3 to Theorem 5 describes.

Otherwise the answer is `Undecided`. The effort's ledger records how many bits of N − 1 and N + 1 were factored, under a new `Method` variant. The factors themselves are not kept in P2; resuming from a partial factorization is P3's partial-factorization state machine.

Before the recursive proofs, a cheap feasibility test uses Theorem 20's own inequality, with B₁ = B₂ = the trial bound reached. FLINT's lcm(F₁, F₂)³ > N is not used: it would discard the bound's advantage (Gemini's review).

**Witnesses:** the smallest a ≥ 2, and the smallest (P, Q) in a fixed order, with P stepping only over values whose parity makes Q = (P² − D)/4 an integer. A 1 < gcd(N, Q) < N gives `Composite(Factor)`. Searches are bounded; a Fermat failure gives `Composite(Base(a))`.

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
- from the outside review (Gemini, 2026-12-24):
  - mismatched discriminants (209 = 11·19);
  - duplicate or split prime factors;
  - composite base primes below 2^16 (561, 1105, 65535);
  - forward and self references;
  - composites at exactly a bound (for example 365 = 5·73 for Theorem 17);
  - r² − 8s < 0;
  - witnesses outside [2, N);
  - degenerate Lucas pairs (Q = 0, gcd(N, Q) > 1);
  - a wrong index;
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

- **The checker's conditions must match the theorems exactly.** This is mitigated by verbatim transcription from the papers (BLS 1975 and Morrison 1975, both in hand since 2026-12-24), a test per condition and the Gemini review.
- **The safety filter.** The factoring code may trigger it again; the fallback order applies.
- **Primo's licence** permits free use. Its output is used as frozen data only, never shipped.
- **Coverage.** Most random big primes stay `Probable` until P5. This is stated in every answer's label and in the coverage report.

## 15. Outside review (Gemini, 2026-12-24)

Checked point by point against the papers, with each claim tested where possible.

**Adopted:**
- condition (IV) shares (III)'s D (a confirmed forgery without it);
- Theorem 20 tested directly, with no Corollary 11;
- the feasibility test by Theorem 20 in place of lcm³;
- R = 1 allowed in the plain Corollary 1 and 8 forms;
- the explicit hidden-hypothesis checks;
- the extra forgery classes;
- P parity and gcd(N, Q) in the prover;
- small-base strong tests before "undecided";
- Primo format references (`tomato42/ecpp-verifier`, `danaj/Math-Prime-Util-GMP`, both verified to exist);
- a modular product charged as two `mul` figures.

**Corrected in the review itself:** its claim that Corollary 11(b) is unsound. The paper's proof uses the sharper bound N < G[B(B+2)F₁F̄₂ + 1]. The point is moot, since Corollary 11 is not used.

**Not adopted:**
- Q = 1 BPSW: it would change PRIMES1's test;
- batched gcds in the checker: kept simple for P6;
- Lehmer Jacobi: not on a hot path.

**Unverified references:** Hamburg's IACR ePrint 2025/2083 (site blocked here) and Brillhart's 1982 table errata (about tables, not theorems). The record of the check is in the gate's dossier.
