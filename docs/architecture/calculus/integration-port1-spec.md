# PORT1: the first Rust slice of Integration (exact algebra and the rational decision)

Date: 2026-12-03. Owner: Claude (Opus 5.5). Status: **approved by the owner (2026-12-03)**. One pull request, one commit per gate.

PORT1 is the first port slice in the roadmap's [Changes carried within Phase 1](integration-reconstruction-roadmap.md#changes-carried-within-phase-1). It follows the approved [PORT-DESIGN1](integration-port-design1-spec.md): the crate layout, the parity standard, metering and the boundary are settled there and are not repeated here.

## 1. Decisions (owner, 2026-12-03)

- **Delivery:** one pull request at the end of PORT1, with one commit per gate (G0–G5).
- **Done at parity.** PORT1 is complete when Rust matches the TypeScript referee on the rational corpus, natively and in both WebAssembly builds. Switching the app's rational answers to Rust is its own small step once the loader exists (W0C-1).
- **Order:** PORT1 comes before OLD-CODE-REMOVAL.

## 2. What PORT1 carries

The kernel parts of Phase 1's stages 1–4 and their follow-ups:
- exact algebra;
- the rational representation;
- the rational decision;
- proof performance;
- the rational result contract's kernel side.

Plus the readability algebra for rational answers (READABLE-UI2 puts it on screen later).

## 3. The gates

Gates are checkpoints inside the one pull request, each verified and recorded in the dossier before the next starts.

### G0: scope by execution (backend)

The import closure (PORT-DESIGN1 §2: 85 files) overstates what the rational path runs, because the kernel's foundation cycle pulls in number-field, algebraic-field and differential-field code.
- **Method:** run the rational corpus (§4) through the TypeScript kernel with V8 coverage and list the functions it actually executes.
- **Ported in PORT1:** only those functions.
- **Moved to later slices:** closure code the rational path never executes moves to the slice that does execute it. The roadmap's PORT rows are updated with the measured result.
- **The coverage script** runs outside git. Its function list and counts go in the dossier.
- **Result (2026-12-03):** the rational path executes 49 of the closure's 85 files (4,188 code lines), plus the classification part of exponential normalization, the linear-system solver and the procedure-reuse table. Univariate factorization over Q is added for G4, and the other 29 files are deferred. See `.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g0-scope.md`.

### G1: the foundation (backend)

**Layers L0–L3 of the design,** with the foundation cycle broken by traits:
- **L0:** the execution context. Work and allocation budgets only; typed errors; integer operations charged through `rezanova-bigint`'s cost model.
- **L1:** rationals over big integers; small primes by trial division; finite fields F_p.
- **L2:** dense univariate polynomials generic over a `Field` trait; recursive and multivariate polynomials only as far as G0 requires; division, pseudo-division, monic division; primitive Euclid and subresultants (Brown's PRS) with resultants; square-free decomposition; exact linear algebra.
- **L3:** Q(x); quotient algebras Q[a]/(q) for residue fields; factorization over Q (Berlekamp over F_p, Hensel lifting, recombination, as `factorization-*` does); modular GCD over Q with rational reconstruction; number-field GCD as far as G0 requires.

**Tests:**
- laws (ring and field axioms, division identities, Bézout);
- edge cases;
- resource stops;
- deterministic pseudo-random families, with the same seeds as the TypeScript tests;
- differential vectors exported from the TypeScript kernel and compared byte for byte.

**Result (2026-12-03):** reported to the owner, then committed.
- L0–L3 are in `crates/rezanova-integration`.
- 273 differential vectors from the TypeScript kernel match byte for byte.
- On those inputs Rust is 42× faster natively than the TypeScript kernel (24–115× per operation).
- The differential field, the input normalization and the shared denominator move to G2, because they belong to the decision.

See `.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g1-foundation.md`.

### CI gate: CI-LANES3 (delivered as its own pull request)

After CI-LANES2, the slow lane failed on CI: a missing git-ignored output folder, and two per-test limits too low for CI's runners. By the owner's decision (2026-12-03), the fix is PORT1's gate before G2, delivered as its own pull request (#50) so `main` turns green sooner. The raised limits are a stopgap; the slow cases are to be fixed later (SLOW-CASES). Dossier: `2026-12-03__ci-lanes3`.

### G2: the rational decision (backend)

- **Hermite reduction,** with constant Hermite steps.
- **Lazard–Rioboo–Trager:** residue algebra, components, the bivariate PRS.
- **The formal root-log primitive:** rational part plus all-roots log sums, as in `formal-primitive`.
- **Conditions:** the integrand's restrictions with their provenance, and the answer's conditions.
- **The candidate,** in the solver/verifier separation.

**Boundary:** the LaTeX lowering stays TypeScript (PORT-DESIGN1). Rust receives the lowered expression tree as plain data: a flat list of nodes in the TypeScript kernel's visiting order, its root, and the supplied restrictions. Exponential atoms are PORT2's and return `unsupported`.

**Result (2026-12-03):** reported to the owner, then committed.
- **Modules:** `normalize`, `hermite`, `primitive`, `lrt` and `decision` in `crates/rezanova-integration`.
- **Parity:** all 119 vectors from the corpus `tools/integration-port/corpus.json` match the TypeScript kernel byte for byte:
  - the restrictions with their nodes and provenance;
  - the rational part;
  - the LRT terms in TypeScript's order;
  - the norms and conditions;
  - the error codes.
- **Speed:** on those inputs Rust is 111× faster natively (median 115×).
- **Moved:** `shared-denominator` moves to G3, because only the verifier uses it.

See `.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g2-decision.md`.

### G3: the verifier and Rust proof formats (backend)

- **Independent verification** of a candidate against the separately supplied target: the derivative identity, units, traces and log identities, as `primitive-verification-internal` and `rational-proof-arithmetic` do. It includes `shared-denominator`'s proof arithmetic (moved here from G2).
- **Rust proof format, version 1:**
  - a format identifier and version;
  - canonical bytes;
  - bounded decoding with today's byte, node and depth limits;
  - replay with producers disabled;
  - export.
- **Mutation tests:** tampered proofs must be rejected.

**Owner decisions (2026-12-03):**
- the proof file is compact binary; the display is unaffected;
- a saved proof holds the answer plus its derivative certificate, so reopening checks identities and never reruns a producer.

**Result (2026-12-03):** reported to the owner, then committed.
- **Modules:** `verify` (with `verify/check`) and `proof` (with `proof/wire`).
- **The corpus:** all 114 corpus answers certify, export, replay and re-encode to the same bytes.
- **Mutation tests:** every tampered value and byte is rejected. They exposed three non-canonical forms, now rejected: an added constant, a scaled log argument, and a weight that is not the residue.
- **Speed:** verification is 75× faster natively; export is about 12,000× faster.
- **Size:** saved proofs are 230× smaller.
- **The cap cases:** Rust verifies the three cases TypeScript stops on at its 2,048-bit cap.

See `.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g3-verifier.md`.

### G4: the readability algebra for rational answers (backend)

New algorithms with no TypeScript counterpart, so no parity applies; each result is checked by exact differentiation instead:
- **Complete factoring** of each residue polynomial over Q, with rational roots split out as plain `c·log|G(x, c)|` terms.
- **Rioboo's real form:** LogToReal and LogToAtan turn complex-conjugate log pairs into `log(A² + B²)` and arctangents of polynomials, continuous on the whole real line (Bronstein, *Symbolic Integration I*, §2.8).
- **Shorter forms** when smaller: the pole/residue form, and log arguments scaled to integer coefficients.
- **Always-true conditions** proved by real-root counting (Sturm sequences), for example `x² + 1 ≠ 0`.
- **The derivative check** of the readable form against the integrand.

**The output** is a readable-form record beside the canonical result. How it reaches the screen is READABLE-UI2's question, including the still-open choice of building it at display time with no schema change.

**Owner decisions (2026-12-03):**
- **Coverage, up to one square root:** rational residues, quadratic factors, and higher factors whose roots' real and imaginary parts lie in one real Q(√d), such as 1/(x⁴+1). Anything else stays a root sum.
- **Log style:** logs with equal coefficients merge into one log of a product or a quotient.
- **Conditions:** those proved always true for real x drop from the main line and stay in the Exact form list.

**Result (2026-12-03):** reported to the owner, then committed.
- **Modules:** `quadratic`, `sturm`, `realform` and `readable`.
- **The check:** every one of the 114 corpus answers gets a readable form that passes the derivative check.
- **Coverage:** 85 answers are fully familiar, 1 partly, 14 stay root sums (irreducible cubic or higher residues), and 14 have no log part.
- **Conditions:** 145 of 293 are proved always true.
- **Textbook forms:** the classic integrals read as in a textbook, ∫1/(x⁴+1) included.

See `.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g4-readable.md`.

### G5: the referee harness and the parity report (backend)

- **Output record:** a TypeScript function turns the TypeScript kernel's rational result into PORT-DESIGN1's plain-data output record. A second function projects a record into schema 7. The round trip must reproduce today's schema-7 document byte for byte on the whole corpus; that proves the record carries everything.
- **Expected records:** an export tool runs the TypeScript referee on the corpus and stores the records as data.
- **Comparison:** Rust produces records natively and in both WebAssembly builds (plain and SIMD). The WebAssembly builds are loaded by a test-only Node harness, as the big-integer checks do today; this is not the product loader. Records are compared byte for byte.
- **Budgets:** the default work and allocation budgets are re-measured so that every corpus case finishing in TypeScript finishes in Rust.
- **Timings:** TypeScript, WebAssembly and native timings are recorded per case.
- **The parity report** goes in the dossier.

**Owner decisions (2026-12-03):**
- **The real boundary now:** a `rezanova-integration-wasm` crate in INPUT1's style, a versioned JSON problem in and a versioned JSON result out through raw exports. The app uses the same crate at switch-over; test-only exports sit behind a cargo feature.
- **Budgets:** the same stop time as today.

**Result (2026-12-03):** reported to the owner before the commit.
- **Modules:** `contract` (with its JSON reader and writer) and `harness` in the kernel; the boundary crate `rezanova-integration-wasm`; the records adapter `rust-records.ts`; the exporter `records.ts` and the WebAssembly check `wasm-parity.mjs`.
- **The round trip:** all 169 TypeScript antiderivatives on the corpus project back from their records into today's schema-7 document byte for byte.
- **Parity:** on the 178-case corpus, 175 records are identical to TypeScript's and 3 are better (TypeScript stops at its 2,048-bit cap; Rust answers). There are no mismatches.
- **The same answer everywhere:** the full results are identical natively with both digit sizes and in both WebAssembly builds. The G1 and G2 vectors replay inside both builds.
- **Speed:** the plain WebAssembly build is 50× faster than TypeScript overall (native 72×), while also verifying, building the readable form and writing the proof.
- **Budgets:** work 3.86·10¹⁰, allocation 1.16·10¹⁰ (the same stop times as TypeScript's defaults); every corpus case finishes far below them.

See `.memory/sessions/2026-12/2026-12-03/2026-12-03__port1/g5-parity.md`.

## 4. The rational corpus

- **New Integration's rational cases:** the inputs of its service, result and runtime tests, and its Playwright cases.
- **Saved fixtures:** `core/__tests__/fixtures/rational-decision-v1-*.json`.
- **Performance workloads:** the 13 rational workloads of `INTEGRATION-PERFORMANCE1` (`performance-rational-fixtures.ts`), plus the rational hard targets.
- **Core tests:** the inputs of the rational, Hermite, LRT and modular-GCD tests.
- **Deterministic generated families:** seeded random rational functions, by degree and coefficient size, to widen coverage beyond hand-picked cases.

The export tool deduplicates and stores each input with its expected record and the referee's version.

## 5. Crate and tooling

- **`crates/rezanova-integration`:**
  - workspace member;
  - depends only on `rezanova-bigint`;
  - `#![no_std]` with `alloc`, as `rezanova-bigint` and `rezanova-input` are;
  - `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`;
  - files within 1,300 code lines.
- **`tools/run-rust-core.mjs`:** adds the crate to tests at both digit sizes, clippy, and the WebAssembly builds. The harness's parity check joins the `rust-core` job. Long corpus cases go to a slow lane, as CI-LANES2 does for the TypeScript kernel.
- **No outside crates,** ordered maps only, no wall-clock limits, deep recursion by explicit stacks.
- **New TypeScript code is limited to the harness and the record functions** in `tools/` and the New Integration adapters. The TypeScript kernel stays frozen.

## 6. Exit criteria

1. G0's scope list is recorded, and the roadmap's PORT rows are updated with it.
2. Every G1–G3 module passes its laws, edge cases and resource stops, at both digit sizes and in WebAssembly.
3. G4's readable forms pass the derivative check on the corpus. Rational roots are split out, and conjugate pairs give continuous real forms.
4. **Parity:** every corpus case gives a byte-identical record from Rust, natively and in both WebAssembly builds. Stops are never worse.
5. Budgets are re-measured and the timings recorded.
6. The memory records (dossier, decisions, journal, current-state, roadmap) are complete; then one pull request.

## 7. Risks

- **G0 may show the rational path still needs much of the cycle's code.** Then PORT1 stays near its 85-file closure. The plan is unchanged; only the size is.
- **Normalization differences block byte-identical records.** They are fixed in Rust, never accepted.
- **Speed is unknown until G5.** A slower Rust case is recorded and investigated, but it does not block parity.
- **The open display-time question** affects only READABLE-UI2, not G4.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
