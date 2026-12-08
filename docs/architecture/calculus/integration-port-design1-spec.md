# PORT-DESIGN1: porting Integration's kernel to Rust

Date: 2026-12-03. Owner: Claude (Opus 5.5). Status: **approved by the owner (2026-12-03)**. Documents only: no code, no crate.

This is the design that every port slice follows (PORT1–PORT4 in the roadmap's [Changes carried within Phase 1](integration-reconstruction-roadmap.md#changes-carried-within-phase-1)). It settles how the reconstruction kernel `src/lib/symbolic-engine/integration/core/` becomes `crates/rezanova-integration`.
- Phase 1's stages 1–8 are settled again in Rust by parity.
- Stage 9 (9A–9D) is then built in Rust.

## 1. Scope and decisions

**Owner decisions (2026-12-03):**
- **Sharing.** Integration uses what `rezanova-bigint` provides and builds all of its own exact algebra on top. There is no shared algebra layer, and the "no shared math logic" rule of 2026-10-16 stands. Nothing is copied from `rezanova-equation`.
- **Parity.** Answers must be identical to the TypeScript referee's on the corpus (§5). Rust's proofs and artifacts get their own formats, checked by Rust's own independent verifier. Old saved problems are re-solved, not replayed.
- **Limits.** The Rust kernel keeps work and allocation budgets only, with no integer-size or degree caps (§6).
- **Slices.** The roadmap's PORT rows follow the measured dependencies (§2).
- **The WebAssembly loader is open.** It waits for W0C-1, when the owner settles with the Equation agent whether one loader serves every workspace or each workspace has its own. Nothing in this design depends on the answer (§7). **Settled 2026-12-07 (user, W0C-1):** one loader for every workspace, with no maths in it, built in Equation's PORT1 ([W0C-1 specification](../equation/w0c1-port-spec.md) §7).

**Out of scope:**
- code, which starts with PORT1;
- any change to the TypeScript kernel, which is frozen as the referee;
- the adapters, presentation, UI and result contract, which stay in TypeScript;
- the old Calculus engine, the other folders of `src/lib/symbolic-engine/integration/` (about 40,000 lines), which is not ported. Its tests are deleted (CI-LANES2), and its code is removed in its own milestone (user decisions, 2026-12-03);
- Phase 2.

## 2. Inventory of `core/`

Measured on `main` at `f301f68f` by a read-only script. The script is kept outside the repository; the numbers are reproducible from the import statements.

| Measure | Value |
| --- | --- |
| Production files | 431 files, 34,010 lines, 32,502 code lines |
| Of which saved formats (`*-wire*`) | 107 files, 6,136 code lines |
| Test files (`*.test.ts` and `__tests__/`) | 263 files, 16,913 lines |
| Longest import chain | 34 levels |
| Import cycles | 8 (sizes 36, 17, 13, 6, 5, 2, 2, 2) |
| Imports from the New Integration adapters | 89, through `service.ts`, `artifact.ts`, `correspondence.ts`, `result.ts`, the lowering files and four others |

**Slices by dependency.** Each slice is the import closure of its entry points, minus the earlier slices. No file in an earlier slice imports a later one, so the order holds without exceptions.

| Slice | Entry points | Files | Code lines | Of which saved formats | Largest groups (code lines) |
| --- | --- | --- | --- | --- | --- |
| PORT1 | the rational path: `rational-decision`, `formal-primitive`, `rational` and their evidence | 85 | 7,847 | 438 | number-field 687, algebraic-field 308, rational-function 273, differential-field 244, multivariate factorization 219 |
| PORT2 | the exponential path: `exponential-rational-decision`, `exponential-normalization`, `differential-field`, the first-level evidence | 84 | 6,762 | 845 | recursive RDE 950, first-level 867, exponential normalization 576, exponential sums 463 |
| PORT3 | the transcendental decision, logarithmic and recursive gates | 47 | 2,550 | 1,387 | transcendental decision 247, recursive RDE 200, compact recursive 198 |
| PORT4 | everything else: the algebraic side | 215 | 15,343 | 3,466 | algebraic curve 805, genus one 589, algebraic constant 536, algebraic divisor 494 |

**Two findings that change the roadmap's slice text:**
- **PORT1 is wider than "exact algebra and the rational decision".** The kernel's bottom is one import cycle of 36 files. It mixes polynomials, factorization, number fields, the algebraic field, the differential field and the codecs, so the rational path needs the base of all of them. Section 3 breaks the cycle on purpose instead of copying it.
- **PORT2 reaches further than the exponential class.** The adopted exponential path depends on recursive Risch equations, limited integration and parts of the logarithmic decision. These move from PORT3 to PORT2, and PORT3 shrinks to the transcendental decision assembly, its compact evidence and their formats.

The stages each slice settles are unchanged in total. The roadmap's PORT rows now follow these contents (owner decision, 2026-12-03).

## 3. The crate: `crates/rezanova-integration`

**Dependencies:**
- `rezanova-bigint`;
- `rezanova-input`, from the adoption step on, when the kernel reads that tree. Until then, the bounds in §7 and §8 use its `MAX_DEPTH`.

**House rules:**
- no outside crates, even in tests;
- `#![forbid(unsafe_code)]`;
- the pinned toolchain;
- the 1,300 code-line file rule (1,500 for tests);
- ordered maps only (`BTreeMap`, sorted vectors), never randomly seeded hash maps;
- no wall-clock limits.

**Layers.** A module imports only lower layers. Algorithms are generic over small traits (`Ring`, `Field`, `EuclideanDomain`, `DifferentialField`), so a higher field reuses a lower algorithm without importing back.

| Layer | Contents | From the TypeScript groups |
| --- | --- | --- |
| L0 | execution context, typed errors, metering | `execution`, `owned-*`, arithmetic frames |
| L1 | scalars: rationals over big integers, small primes, finite fields F_p | `rational`, `factorization-integer`, `modular-*` |
| L2 | polynomials (dense, sparse, recursive) over a `Field`: division, Euclid, subresultants and resultants, square-free; exact linear algebra | `polynomial-*`, `primitive-euclid`, `subresultant-*`, `arithmetic-linear`, `fraction-*` |
| L3 | fields and factorization: Q(x), number fields, quotient algebras; integer, rational, modular, Hensel and sparse multivariate factorization; number-field GCD, resultants and norms | `rational-function`, `number-field-*`, `quotient-algebra`, `factorization-*` |
| L4 | differential fields and towers: derivations, admission, recursive towers | `differential-*`, `recursive-certified-tower`, `structured-differential-admission`, `transcendental-domain` |
| L5 | transcendental algorithms: Hermite reduction, LRT, formal root-log sums, Risch equations, limited integration, logarithmic derivatives, the decisions | `rational-decision*`, `formal-primitive`, `exponential-*`, `recursive-rde*`, `rational-limited*`, `logarithmic-*`, `transcendental-*` |
| L6 | algebraic function fields: curves, integral bases, places, divisors, Riemann–Roch, finite-field reductions and torsion, the specialized genus-0/1, Cantor, balanced and Pell routes, the algebraic decision | `algebraic-*`, `genus-*`, `hyperelliptic-*`, `elliptic-*`, `positive-*`, `reduced-*`, `balanced-*`, `cantor-*`, `polynomial-pell` |
| L7 | verification, Rust proof formats, the boundary API | `*-evidence`, `primitive-verification`, the `*-wire*` groups (redesigned, §5), `artifact-bounds` |

**Breaking the base cycle.** These are the imports that close it today:
- the polynomial code imports the algebraic field (`rational-function`, `polynomial-linear-power`, `rational-modular-gcd`);
- factorization imports the differential field (`factorization-domain`);
- polynomial division imports number-field GCD;
- the codecs import the math, and the math imports the codecs (`stack-codec`, `decision-wire-algebra`, `recursive-artifact-graph`).

In Rust:
- polynomial algorithms are generic over `Field`;
- number-field GCD and resultants are specialized implementations in L3, chosen through the trait;
- the algebraic and differential fields implement the traits in L4 and L6;
- proof formats live only in L7, and no mathematical module imports a format.

Breaking the cycle must not change any answer; §5's corpus checks that.

**Deep recursion.** User-controlled depth (nested expressions, tower height, construction height) is walked with explicit work stacks, never native recursion per level. This is what the TypeScript kernel already does since `INTEGRATION-CONSTRUCTION-HEIGHT1`. It also meets INPUT1's rule for crates that walk a user's tree: small stack use per level, and depth tests against `MAX_DEPTH`, never a literal.

## 4. What comes from `rezanova-bigint`

**Used from the crate:**
- integers, division, GCD and extended GCD;
- modular inverse and power, Montgomery arithmetic;
- integer roots and perfect powers;
- decimal conversion;
- the word-based cost model (`rezanova-bigint/src/cost.rs`), charged before each integer operation.

**Integration's own:**
- **small primes,** tested by trial division under metering, as `isFactorPrime` does today ([factorization-modular.ts](../../../src/lib/symbolic-engine/integration/core/factorization-modular.ts));
- **everything algebraic.**

Any integer-level gap found during PORT1 becomes a request to the big-integer session; Integration does not add code to that crate.

## 5. Parity and the referee

**What must be identical:**
- **Adopted classes** (rational functions, one exponential family): the schema-7 result documents must be byte-identical between the two engines. The same TypeScript projection produces them from either engine's output.
- **Classes not yet adopted** (PORT3, PORT4): no schema-7 projection exists for them yet. A canonical answer record is compared byte for byte instead:
  - the verdict: elementary, not elementary, or undecided with its stop;
  - the primitive in canonical exact form;
  - the obstruction kind;
  - the conditions with their origins.
  
  PORT1 defines the record, and later slices extend it.

**Not compared:** work and allocation counts, timings, proof and artifact bytes.

**Resource stops** are compared by outcome class. Rust is never worse on the corpus: it may not stop where TypeScript finished. A Rust answer where TypeScript stopped is accepted and recorded.

**Normalization.** Byte-identical answers need identical normalizations: the scaling of root polynomials, term order, condition order. These are ported faithfully. A difference is a parity failure to fix, never an accepted variance.

**The corpus:**
- the New Integration inputs, from its tests and Playwright cases;
- the fixtures in `core/__tests__/`: the performance fixtures, the exponential-rational, logarithmic-rational, transcendental, balanced, general genus-one, nested, compact-family and resultant fixtures, and `fixtures/`;
- the performance workloads: the 7 hard targets, 54 wider and 13 rational workloads of `INTEGRATION-PERFORMANCE1`;
- the inputs of the 263 core test files.

Expected results are exported by running the TypeScript referee. The export tool and the comparison harness are built in PORT1.

**Verification.** Rust keeps the solver/verifier separation of `INTEGRATION-SOLVER-VERIFIER-SEPARATION1`:
- a candidate first;
- then independent verification: exact differentiation for primitives, and certificate checks for non-elementarity;
- then a separately prepared export.

The answer-first lifecycle is unchanged.

**Rust proof formats:**
- versioned from the first byte (a format identifier and a version);
- canonically encoded, so the same proof always gives the same bytes;
- decoded within bounds, with today's byte, node and depth limits (`MAX_INTEGRATION_ARTIFACT_BYTES`, `INTEGRATION_BOUNDS`);
- replayed with producers disabled: verification never reruns a producer.

**Old TypeScript envelopes** are rejected by the Rust path, and saved problems are re-solved from their source. This follows AGENTS.md's rule that historical compatibility is not required before v0.5.0, with notice where a stored result is removed.

## 6. Metering and determinism

**Today** (`core/execution.ts`, defaults in `src/lib/calculus/new-integration/types.ts`):
- four limits: work 20,000,000,000; allocation 1,000,000,000,000; integer bits 2,048; degree 256;
- integer operations charged by bit length;
- six typed errors: invalid input, domain mismatch, division by zero, nonexact division, resource limit, verification failed.

**In Rust (owner decision, 2026-12-03): work and allocation budgets only.**
- **No integer-size or degree caps.** Like Equation's Rust core, the kernel has no size, degree or depth limit; a computation runs until its work or allocation budget, or Stop. A case where TypeScript stopped at its 2,048-bit or degree-256 cap may get an answer in Rust; the parity report records it as better than the referee.
- **The same six error kinds,** so outcome classes compare. A resource stop now means work or allocation.
- **The TypeScript request** keeps its four limit fields until the adoption step; the Rust kernel reads only work and allocation.
- **Integer operations are charged through the big-integer cost model** before they run.
- **Work units differ from TypeScript's,** so PORT1 re-measures the default budgets on the corpus. Every case that finishes in TypeScript must finish in Rust.

**Determinism:**
- WebAssembly and native stop at the same point, because cost is counted in words, not digits;
- no randomness and ordered maps only;
- Stop is the worker being ended, and the worker's memory maximum applies.

## 7. The boundary

**Today:** the worker ([integration.worker.ts](../../../src/lib/calculus/new-integration/integration.worker.ts)) runs `solve`, posting `candidate` and then `verified` (or `failure`), and later `export`. The adapters:
- lower the source text (`lowering.ts`, `exponential-lowering.ts`);
- call the kernel;
- project its results into schema 7 (`result.ts`, `exponential-result.ts`, `normalization-result.ts`, `correspondence.ts`, `source-target.ts`);
- handle artifacts (`artifact.ts`: `readEnvelope`, `replaySaved`, `exportSaved`).

**With Rust:**
- **The input** is one plain-data record:
  - the variable;
  - the expression tree (the rational and exponential nodes today's lowering produces);
  - the exclusions with their provenance;
  - the limits.
  
  It is shaped so that `rezanova-input`'s tree can produce it later with no MathJSON inside the kernel.
- **The output** is one plain-data record carrying what today's projection reads: the candidate, the verified result data, the non-elementarity class, restrictions with origins, the Rust proof bytes, usage and the stop reason.
- **One crossing per stage** (solve, verify, export), with no fine-grained callbacks across the WebAssembly boundary.
- **The adapters keep lowering and projection in TypeScript.** At each switch-over (rational at PORT1, exponential at PORT2) they call the Rust module instead of the TypeScript kernel.
- **Integration keeps its own worker host,** and its OOE semantics are unchanged.
- **The loader is the open item (§1).** PORT1 is built and tested natively and in both WebAssembly builds (plain and SIMD, as the big-integer crate is) through a test harness. Only the app switch-over waits for the loader.

## 8. The test port

- **The corpus as data** (§5), run against both engines by the PORT1 harness.
- **Rust unit tests per module:** laws, edge cases, resource stops and depth tests against `MAX_DEPTH`. They port the intent of the TypeScript tests, not their lines.
- **A slow lane in Rust too,** for the slow kernel cases (today the whole TypeScript kernel runs in the slow lane, CI-LANES2), outside the default test run.
- **CI:** the existing `rust-core` job runs the crate's checks. The corpus comparison joins CI when the harness exists.

## 9. The slices as gates

Gates are checkpoints, not commit boundaries (AGENTS.md). Each slice ends at parity on its share of the corpus.

| Slice | Carries | Gates | Exit evidence |
| --- | --- | --- | --- |
| PORT1 | Stages 1–4 and their follow-ups, for the kernel parts | **G1** L0–L3 with the base cycle broken; **G2** the rational decision; **G3** the verifier, Rust proof formats and export; **G4** the readability algebra; **G5** the harness and the rational parity report; **G6** the switch-over (ui; waits for the loader) | Byte-identical schema 7 on the rational corpus, never worse on stops; Playwright on the real app at G6 |
| PORT2 | Stages 5–6 for the exponential path, including the recursive RDE, limited-integration and logarithmic pieces it depends on | Differential fields and towers; normalization; the exponential decision; the exponential readability algebra; the switch-over (ui) | Byte-identical schema 7 on the exponential corpus; Playwright |
| PORT3 | The broader stage-6 gates: the transcendental decision assembly, compact evidence | Parity on canonical answer records (backend) | The parity report |
| PORT4 | Stages 7–8, the answer lifecycle, multiple-case performance, construction height | The algebraic layers and decision; the specialized routes; parity (backend) | The parity report; the TypeScript kernel leaves the app (deleting it is the owner's call) |

**PORT1 G4's readability algebra:**
- splitting rational roots out, with complete factoring over Q;
- Rioboo's real forms (arctangents of polynomials);
- shorter forms;
- proving a condition always true by real-root counting;
- checking the readable form by differentiation.

Option A's main line then reaches users through READABLE-UI2.

Stage 9 (9A–9D) and the research step follow the roadmap, built in Rust on PORT3 and PORT4.

## 10. Risks and open items

- **The loader** (§1): the app switch-over waits for it, not the Rust work.
- **Re-measured budgets:** the "never worse" rule catches a case where Rust stops early.
- **Byte-identical answers depend on faithful normalization;** a difference is fixed, never accepted.
- **Breaking the base cycle must not change answers;** checked on the corpus.
- **Speed is unmeasured for Integration.** SPIKE1 measured Equation's kernels only. PORT1 records TypeScript, WebAssembly and native timings on the corpus.
- **Rust proof formats** are versioned from the start, so later changes never silently invalidate saved proofs.
- **The input record** is designed now; it is joined to `rezanova-input` when INPUT1's binder (part 4b) and the adoption step arrive.

## 11. Roadmap edits

- **Approved by the owner (2026-12-03):** the PORT1–PORT4 rows' "Carries" text follows §2's slice contents. This is already made in the roadmap.
- **Done after approval (2026-12-03):** the PORT-DESIGN1 row is marked done, pointing here.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
