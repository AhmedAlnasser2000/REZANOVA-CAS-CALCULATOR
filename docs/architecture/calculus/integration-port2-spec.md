# PORT2: the second Rust slice of Integration (the exponential decision)

Date: 2026-12-04. Owner: Claude (Opus 5.5). Status: **approved by the owner (2026-12-04)**. One pull request, one commit per gate.

PORT2 is the second port slice in the roadmap's [Changes carried within Phase 1](integration-reconstruction-roadmap.md#changes-carried-within-phase-1). It follows the approved [PORT-DESIGN1](integration-port-design1-spec.md) and builds on [PORT1](integration-port1-spec.md). The crate layout, the parity standard, metering, the boundary and the contract are settled there and are not repeated here.

## 1. Decisions (owner, 2026-12-04)

- **Delivery as in PORT1:**
  - one pull request at the end, with one commit per gate (G0–G5);
  - each gate's results, with its gains over TypeScript, are reported before its commit.
- **Done at parity, as in PORT1.** PORT2 is complete when Rust matches the TypeScript referee on the exponential corpus, natively and in both WebAssembly builds. Switching the app's rational and exponential answers to Rust is its own step once the shared loader exists (W0C-1).

## 2. What PORT2 carries

The kernel parts of Phase 1's stages 5–6 that the app's exponential path runs:
- **the exponential field** Q(x)(t), with t = e^{a(x)}, t′ = a′(x)·t and a(x) rational;
- **the exponential normalization:** the integrand classified as rational, one exponential family, or unsupported (independent families, a needed constant extension);
- **the exponential decision:**
  - Hermite reduction in t;
  - residues and logarithms;
  - the polynomial and Laurent parts through the Risch differential equation over Q(x);
  - exponential sums;
  - the candidate: either an antiderivative (a field part plus root-log terms) or a proof of non-elementarity (a Laurent component or a nonconstant residue);
- **the exponential answer lifecycle:** independent verification, Rust proof formats and export;
- **the readability algebra for exponential answers.**

**What G0 moved to PORT3.** The recursive Risch differential equation, limited integration and the logarithmic decision were in PORT2's import closure, but the exponential path never runs them (§3 G0).

## 3. The gates

Gates are checkpoints inside the one pull request, each verified and recorded in the dossier before the next starts. Each gate is planned before it starts, and the owner's choices are asked at that gate.

### G0: scope by execution (backend)

- **Method:** as in PORT1:
  - run the exponential corpus (§4) through New Integration's real service (solve, verify, export, then replay of each saved artifact) under V8 coverage;
  - port only the functions the path executes.
- **Result (2026-12-04):**
  - **The run:** 89 cases.
    - 51 exponential antiderivatives;
    - 29 proofs of non-elementarity (24 nonconstant-residue, 5 Laurent);
    - 3 rational after cancellation;
    - 5 unsupported and 1 invalid.

    All 79 saved artifacts replay.
  - **The path executes 46 of the closure's 84 files.** With 3 of PORT1's deferred files, the scope to port is 30 kernel files (2,016 code lines), plus the exponential branches of files PORT1 ported (exponential admission, differential derivatives, the full rational decision).
  - **TypeScript's 11 saved-format files are not ported;** Rust keeps its own proof format.
  - **The other 38 closure files (3,513 code lines) never run, and move to PORT3:** the recursive RDE, limited integration and the logarithmic decision. Every import that pulled them in serves another class: logarithmic fields, deeper towers, or an RDE coefficient with a simple pole, which k·a′(x) never has.

  See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g0-scope.md`.

### G1: the exponential field and normalization (backend)

- **The exponential field Q(x)(t):**
  - its admission (`buildExponential`), owner chains and conditions;
  - elements as fractions of polynomials in t over Q(x);
  - the derivation and total derivatives (`differential-derivative`, `differential-coefficient-order`);
  - the first-level and arithmetic domains the decision works in.
- **The exponential normalization:** what PORT1's normalization stops at (exponential atoms are `unsupported` there).
  - the multivariate basis over the exponential families;
  - every classification kind, so that an integrand comes out rational, one exponential family over Q(x), or unsupported for the same reasons TypeScript gives.
- **Tests:** laws (the derivation is a derivation; t′ = a′t), edge cases and resource stops at both digit sizes, plus differential vectors from the TypeScript kernel compared byte for byte, as in PORT1 G1–G2.

**Owner decision (2026-12-04): a permanent trait, with the exponential built on it now.**
- `Differential` is the lasting contract ("a field with a derivative").
- Q(x) and one exponential over any differential base implement it now.
- PORT3 adds the logarithm and a run-time stacker for towers on the same trait, reusing PORT2's math.
- No logarithmic or multi-level code is written in PORT2.

**Result (2026-12-04):** reported to the owner before the commit.
- **Modules:** `differential`, `admission`, `execution_input`, and `normalize` generalized (with `normalize/basis` and `normalize/classify`).
- **Parity:** all 86 exponential corpus vectors and 34 field-law vectors match TypeScript byte for byte, natively at both digit sizes and in both WebAssembly builds.
- **PORT1 unchanged where it is compared:** 175 identical and 3 better on the rational records. The digest was re-pinned because usage rose slightly on the general normalization.
- **Fractions over Q(x)** are reduced through Brown's subresultant PRS over Q[x], instead of Euclid over Q(x), which took seconds per derivative.
- **Speed:** Rust is 53× faster on normalization, admission and input, and 2,415× faster on the integrand's derivative (TypeScript 54 s, Rust 22 ms on the corpus).

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g1-exponential-field.md`.

### G2: the exponential decision (backend)

- **Hermite reduction in t** (`first-level-rational-hermite`, `exponential-rational-hermite`).
- **Residues, selection and logarithms** (`first-level-rational-residue`, `-residue-algebra`, `-selection`): the resultant in t, the residue selection, and the log terms.
- **The polynomial and Laurent parts:** the exponential sums (`exponential-sum-*`) and the Risch differential equation over Q(x) (`rational-rde`, `rde-algebra`, `rde-denominator`, `rde-polynomial`), as far as G0 shows they run.
- **The candidate** (`exponential-rational-decision`, `first-level-elementary-evidence`, `hyperexponential-decision`): elementary, or non-elementary with its obstruction.
- **Tests:** byte-identical differential vectors (normalization, candidate and obstruction) on the corpus, plus laws, stops and both digit sizes.

**Owner decision (2026-12-04): two gates.**
- **G2a:** Hermite, the residues and log terms, and the `nonconstant-residue` obstruction.
- **G2b:** the Laurent part through the Risch equation, the `laurent` obstruction, and the candidate.
- **This time only,** G2a is committed once complete and verified, without a report. G2b follows directly, asks the owner only where needed, and ends with the usual report before its commit.

**G2a result (2026-12-04):**
- **Modules:** `exp_hermite` and `exp_residue`.
- **Parity:** all 80 G2 vectors (Hermite's field part, Laurent part and residual; the monic residue resultant; the nonconstant witness or the constant residues' decomposition; the log terms) match TypeScript byte for byte, natively and in both WebAssembly builds.
- **On the corpus:** 24 integrands have a nonconstant residue (G0's 24 proofs) and 18 have constant residues with log terms.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g2a-hermite-residues.md`.

**G2b result (2026-12-04):**
- **Modules:** `rde` (the rational Risch equation), `exp_sum` (the Laurent part term by term) and `exp_decision` (the candidate and its conditions).
- **Parity:** all 80 G2 vectors now also carry the candidate (kind, Laurent remainder, each Risch equation's bounds and solution, the antiderivative, the conditions) and match TypeScript byte for byte, natively and in both WebAssembly builds.
- **On the corpus:** 51 elementary, 24 nonconstant-residue and 5 Laurent proofs, exactly G0's outcomes. Every elementary candidate differentiates back to its integrand.
- **Speed:** the whole decision runs in 65 ms against TypeScript's 7,770 ms (119×; per-case median 56×). TypeScript's producer includes some self-checks that Rust adds in G3.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g2b-laurent-candidate.md`.

### G3: the verifier and Rust proof format for exponential answers (backend)

- **Independent verification:**
  - the derivative identity in Q(x)(t) for an antiderivative;
  - the certificates that prove non-elementarity (the Laurent component's RDE has no solution, or a residue is not constant).
- **Rust proof format, version 1:** new kinds for exponential antiderivatives and non-elementarity proofs, with the same rules as PORT1 G3 (canonical bytes, bounded decoding, replay with producers disabled).
- **Mutation tests:** tampered proofs must be rejected.

**Owner decisions (2026-12-04):**
- **Non-elementary proofs** follow PORT1's rule for answers: a saved proof holds the claim plus its certificates, and reopening checks identities only, never rerunning the decision.
- **Delivery:** two gates.
  - G3a (exponential answers) is committed once complete and verified, without a report.
  - G3b (non-elementarity proofs) follows directly, asks the owner only where needed, and ends with the usual report with gains for both halves before its commit.

**G3a result (2026-12-04):**
- **Modules:** `exp_primitive` (the answer's parts, log-term certificates and conditions), `exp_verify` (certify and the identity-only `check_exponential`) and proof kind 2 (`proof/exp.rs`, with wire forms for Q(x)(t)).
- **The corpus:** all 51 corpus answers certify, export, replay and re-encode to the same bytes.
- **Rejected:** every tampered value and byte. Correct but non-canonical answers (an added constant, a scaled log argument) are rejected by the canonical-form rules themselves.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g3a-exponential-answers.md`.

**G3b result (2026-12-04):**
- **Modules:** `exp_certificate` (certificates of a nonconstant residue and of a Laurent coefficient without a rational Risch solution, with the identity-only `check_nonelementary`) and proof kinds 3 and 4 (`proof/negative.rs`).
- **The corpus:** all 29 corpus proofs certify, export, replay and re-encode identically.
- **Rejected:** every tampered value and byte.
- **Uniqueness:** the mutation tests required Hermite's field-part shape and a normalized inconsistency witness.
- **Gains of G3 (native):** verification 54× faster (median 39×), export about 36,000× faster, saved proofs 524× smaller. TypeScript cannot save 4 of the 24 nonconstant-residue proofs (artifact node limit); Rust saves all.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g3b-nonelementary-proofs.md`.

### G4: the readability algebra for exponential answers (backend)

- **Familiar forms for answers in t = e^{a(x)}:** for example, ∫e^x/(e^{2x} + 1) dx = arctan(e^x), extending PORT1 G4's real forms, log merging and always-true conditions.
- **Checked by differentiation.**
- **The owner's style choices** are asked when G4 is planned.

**Owner decisions (2026-12-04):**
- **Scope:** number coefficients now. A log argument with x next to eˣ stays an exact root sum, as a named follow-up: it changes only how such answers read, never what is computed, proved or saved.
- **Style:** plain exponentials only, never hyperbolic rewriting.
- **Carried over:** PORT1's choices (up to one square root, equal coefficients merged, always-true conditions off the main line).
- **Delivery:** one gate, reported before the commit.

**Result (2026-12-04):**
- **Modules:** `readable_exp`, with PORT1's `readable` refactored (`log_groups`, `check_groups`, a `Positivity` mode, no change in behavior) and `sturm::positive_on_half_line`.
- **The corpus:** all 51 answers pass the derivative check. Every answer with logs (19) reads fully familiar, e.g. arctan(eˣ), x − ln(eˣ+1), ½·arctan((eˣ+1)/2). 70 of the answers' 86 merged conditions are proved always true.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g4-readable.md`.

### G5: the referee harness and the parity report (backend)

- **The contract and records** widen to exponential outcomes (`exponential-antiderivative`, `non-elementary`). The round trip through `projectResultRecord` must reproduce today's schema-7 exponential documents byte for byte on the whole corpus.
- **Parity:** natively and in both WebAssembly builds (plain and SIMD). Stops are never worse.
- **Budgets and timings** are re-measured.
- **The rational corpus** keeps running as a regression.

**Owner decisions (2026-12-04):**
- **Delivery:** G5a (contract, records, round trip and parity on today's exponential corpus) is committed once verified, without a report. G5b (the widened corpus, budgets, timings and the parity report) follows and is reported before its commit.
- **The pull request:** at first, open it right after G5. Then the owner changed this: do not push or open it after G5. The repository changed a lot elsewhere, and the owner will explain once the Equation agent's work is done.

**G5a result (2026-12-04):**
- **Modules:** `exponentialResultRecord` and the extended `projectResultRecord` (`rust-records.ts`); the shared referee (`referee.ts`, with `records.ts` and the new `records-exp.ts`); Rust's `contract/exp.rs`; `replay_rational` for cancelling exponentials.
- **The round trip:** all 83 exponential answers and non-elementary results project back into today's schema-7 documents byte for byte.
- **Parity:** all 86 exponential records are identical to TypeScript's.
- **PORT1's records:** unchanged, except its 2 exponential cases, which Rust now answers identically to the referee.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g5a-contract-records.md`.

**G5b result (2026-12-04):**
- **The corpus:** widened to 111 cases. 21 integrands were captured from the exponential core tests (by a temporary hook, reverted) and 1 newer test source was added.
- **Parity:** all 108 exponential records are identical to TypeScript's, natively at both digit sizes and in both WebAssembly builds. None is worse, and TypeScript stops on none. All 105 answers and non-elementary results round-trip into today's documents.
- **Budgets:** unchanged. Rust's largest case uses about 0.02% of the work budget.
- **Speed:** plain WebAssembly is 113× faster than TypeScript on the whole corpus (median 20×), while also verifying, building the readable form and writing the proof.
- **The x-next-to-eˣ follow-up:** 5 answers keep root sums because they have x next to eˣ. That follow-up now has real cases.

See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port2/g5-parity.md`.

## 4. The exponential corpus

- **New Integration's exponential cases:** the inputs of its exponential service, result and replay tests, and its Playwright cases.
- **Structured families:**
  - polynomial and Laurent parts;
  - logs and arctangents in t;
  - Hermite steps;
  - other arguments (2x, x/3, x², 1/x, x/(x + 1));
  - both obstructions;
  - unsupported classes, which must stay unsupported.
- **Seeded rational functions in t = e^x** (seed 20261204).
- **From G5 on:** the integrands that the exponential core tests feed to the decision, captured by a temporary hook that is reverted and never committed (as in PORT1 G5), and the exponential performance workloads.

## 5. Crate and tooling

- **Unchanged from PORT1:**
  - the crate `crates/rezanova-integration`;
  - the boundary `crates/rezanova-integration-wasm`;
  - the contract;
  - the rules: no outside crates, `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, ordered maps only, deep recursion by explicit stacks, depth tests against `MAX_DEPTH`, and the file-size rule.
- **New TypeScript code** is limited to the harness, the exporters in `tools/integration-port/` and the records adapter. The TypeScript kernel stays frozen.

## 6. Exit criteria

1. G0's scope list is recorded, and the roadmap's PORT2 and PORT3 rows follow it.
2. Every G1–G3 module passes its laws, edge cases and resource stops, at both digit sizes and in WebAssembly.
3. G4's readable forms pass the derivative check on the corpus.
4. **Parity:** every exponential corpus case gives a byte-identical record from Rust natively and in both WebAssembly builds, or a better one where TypeScript stops. Stops are never worse. The rational corpus stays at parity.
5. Budgets are re-measured and the timings recorded.
6. The memory records are complete; then one pull request.

## 7. Risks

- **Coverage measures the corpus, not the theory.** A branch the corpus never reaches is not ported. G2's vectors and G5's widened corpus (the core tests' integrands) are where such a gap would show; it is then ported, never worked around. The resonance branch is excluded by proof (§3 G0), not by coverage.
- **TypeScript is slow on the seeded cases** (16–18 s each), so the corpus runs in the slow lane where needed. That is CI-LANES4's lane rule, not a reason to drop cases.
- **Byte-identical answers depend on faithful normalization and term order;** a difference is fixed, never accepted.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
