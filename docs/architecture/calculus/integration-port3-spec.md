# PORT3: the third Rust slice of Integration (the transcendental decision)

Date: 2026-12-04. Owner: Claude (Opus 5.5). Status: **G0 done; G1 next** (owner decisions of 2026-12-04). One pull request, one commit per gate.

PORT3 is the third port slice in the roadmap's [Changes carried within Phase 1](integration-reconstruction-roadmap.md#changes-carried-within-phase-1). It follows the approved [PORT-DESIGN1](integration-port-design1-spec.md) and builds on [PORT1](integration-port1-spec.md) and [PORT2](integration-port2-spec.md). The crate layout, the parity standard, metering, the boundary and the contract are settled there and are not repeated here.

## 1. Decisions (owner, 2026-12-04)

- **Scope:** the measured scope of G0 (§3), 59 files. The algebraic-number arithmetic that PORT3's path never runs stays deferred to PORT4, where it first runs.
- **Delivery as in PORT2:** each gate in two halves. The first half is committed once verified, without a report. The second half is reported, with its results and gains over TypeScript, before its commit. One pull request at the end.
- **Backend only.** PORT3 has no readability gate. Readable forms for logarithmic and tower answers come with their adoption into the app, as the roadmap plans.
- **The corpus:** the towers and integrands of PORT3's kernel tests and their fixtures, plus structured families and seeded random towers (§4).
- **Done at parity.** PORT3 is complete when Rust matches the TypeScript referee on the corpus, natively and in both WebAssembly builds. The app does not use these classes yet.
- **The slow cases stay out of PORT3.** They are fixed inside PORT4, as the roadmap plans; until then they are ignored, never disabled or removed (owner, 2026-12-04).

## 2. What PORT3 carries

The kernel parts of Phase 1's stage 6 that the transcendental decision runs:
- **factorization over towers:** modular, multivariate and sparse factorization, the recursive polynomial factorizer, and the matrices they use;
- **the one-level logarithmic decision:** the field Q(x)(t) with t = log(a(x)), its Hermite reduction, residues, polynomial part and primitive, with limited integration and the parametric Risch differential equation over Q(x), and the logarithmic relations between constants;
- **towers:** admission of a logarithm or an exponential over a certified tower (the structure-theorem checks), the certified tower, the recursive Risch differential equation (denominator, degree bound, polynomial part, poles, resonance, normalization), recursive limited integration and the logarithmic relations, descent and membership over a tower;
- **the transcendental decision assembly:** Hermite reduction at each level, residues, the polynomial part for a primitive monomial, the Laurent part for a hyperexponential one, the recursion to the parent field, the bridges between levels, conditions and restrictions;
- **the answer lifecycle for tower answers:** independent verification and Rust proof formats for antiderivatives and for the four obstructions (a normal residue, a logarithmic coefficient, an exponential component, a parent decision).

## 3. The gates

Gates are checkpoints inside the one pull request, each verified and recorded in the dossier before the next starts. Each gate is planned before it starts, and the owner's choices are asked at that gate.

### G0: scope by execution (backend)

- **Method:**
  - run PORT3's kernel tests under Node's V8 coverage (Vitest with worker threads);
  - count a file as executed only when one of its own functions ran, not when it was only loaded;
  - port only what the path executes, as in PORT1 and PORT2.
- **Result (2026-12-04, on `1e9cc3c3`):**
  - **The run:** 46 test files, 594 tests, 154 s. `construction-height-transcendental` stays out: construction height is PORT4's, and the file takes about 400 s.
  - **Two files leave the measurement:**
    - `decision-candidate` tests a module that the algebraic decision shares, and runs 76 of PORT4's files;
    - `rational-logarithmic-membership` tests a module that only the algebraic side imports.

    The other 44 run no PORT4 file.
  - **The scope to port: 59 files, 5,328 code lines.** PORT-DESIGN1's import graph gave 47 files and 2,550 lines.

    | From | Files | Code lines |
    | --- | ---: | ---: |
    | PORT1's deferred list | 9 | 909 |
    | PORT2's closure (moved by PORT2 G0) | 34 | 3,376 |
    | PORT3's slice | 16 | 1,043 |

  - **Already in Rust and run again:** 75 files. 24 of them run functions that PORT1's and PORT2's paths never ran, such as logarithm admission, the hyperexponential decision, the multi-level domain and the RDE's resonance branch.
  - **TypeScript's 39 saved-format files run but are not ported;** Rust keeps its own proof format.
  - **Never run, so not ported now:**
    - the 15 algebraic-number files of PORT1's deferred list (`algebraic-field`, the number-field GCDs, resultants and norms), which are only loaded;
    - 4 files of PORT2's closure (`decision-candidate` and three type-only modules).
  - **No TypeScript front end builds towers from written integrals.** The corpus is exported from the fixture towers as data.

  See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port3/g0-scope.md`.

### G1: factorization over towers (backend)

Modular, multivariate and sparse factorization, the recursive polynomial factorizer, the arithmetic matrices and rational reconstruction: PORT1's 9 deferred files that PORT3 runs.

### G2: the one-level logarithmic decision (backend)

The logarithmic field and its decision, limited integration and the parametric RDE over Q(x), integer roots, ordered restrictions and the logarithmic relations between constants.

### G3: towers (backend)

Admission over a certified tower, the certified tower, the recursive RDE, recursive limited integration, and the logarithmic relations, descent and membership over a tower.

### G4: the transcendental decision assembly (backend)

The decision over a tower, level by level, with its conditions and restrictions, and the hyperexponential decision's remaining branches.

### G5: verification and Rust proof kinds for tower answers (backend)

The independent verifier (exact differentiation in the tower for antiderivatives, certificate checks for the four obstructions), new proof kinds in Rust's format, and replay with producers disabled.

### G6: the canonical records and the parity report (backend)

The canonical answer record (PORT-DESIGN1 §5) widened to tower answers, the exporter of fixture towers and integrands, and parity natively and in both WebAssembly builds. Budgets and timings are re-measured; the rational and exponential corpora keep running as regressions.

## 4. The corpus

- **The kernel tests' cases:** the towers and integrands that PORT3's 44 test files and their fixtures build (`transcendental-support`, the compact and negative fixtures, the logarithmic fixtures, the replay support).
- **Structured families:** one logarithm, one exponential, nested logarithms, mixed towers in both orders, each of the four obstructions, and towers that admission must refuse.
- **Seeded random towers** (seed 20261204).
- **Export:** as data (the tower's levels with their arguments, and the integrand), since TypeScript has no text front end for towers.

## 5. Crate and tooling

- **Unchanged from PORT1 and PORT2:**
  - the crate `crates/rezanova-integration`;
  - the boundary `crates/rezanova-integration-wasm`;
  - the contract;
  - the rules: no outside crates, `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, ordered maps only, deep recursion by explicit stacks, depth tests against `MAX_DEPTH`, and the file-size rule.
- **The `Differential` trait** (PORT2 G1) gains the logarithm and a run-time stacker for towers, as PORT2 planned.
- **New TypeScript code** is limited to the exporters in `tools/integration-port/` and the records adapter. The TypeScript kernel stays frozen.

## 6. Exit criteria

1. G0's scope list is recorded, and the roadmap's PORT3 row follows it.
2. Every G1–G5 module passes its laws, edge cases and resource stops, at both digit sizes and in WebAssembly.
3. **Parity:** every corpus case gives a byte-identical canonical record from Rust natively and in both WebAssembly builds, or a better one where TypeScript stops. Stops are never worse. The rational and exponential corpora stay at parity.
4. Budgets are re-measured and the timings recorded.
5. The memory records are complete; then one pull request.

## 7. Risks

- **Coverage measures the tests, not the theory.** A branch no corpus case reaches is not ported. The structured families and seeded towers are where such a gap would show; it is then ported, never worked around.
- **The import cycle.** About 34 of the 59 files form one import cycle (the recursive RDE, admission, limited integration and the decision call each other through the parent field). Rust allows this inside one crate; the gates follow the algorithm's layers, and each gate's tests drive its layer through the earlier ones.
- **Byte-identical answers depend on faithful normalization and term order;** a difference is fixed, never accepted.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
