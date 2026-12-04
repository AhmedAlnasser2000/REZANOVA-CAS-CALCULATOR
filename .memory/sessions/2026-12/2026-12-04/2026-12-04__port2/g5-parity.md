# PORT2 G5b: the widened corpus, budgets, timings and the parity report

Built on 2026-12-04 in `~/.cache/rezanova-worktrees/port2`, after G5a (`44c62623`). Reported before the commit, and committed with the owner's OK. By the owner's later decision, the PORT2 pull request is not pushed after G5: the repository changed a lot elsewhere, and the owner will explain once the Equation agent's work is done.

## The corpus (spec §4)

`tools/integration-port/corpus-exponential.json` now holds 111 cases; G5 adds 22 to G0's 89.

| Source | Cases |
| --- | --- |
| G0's cases (New Integration's exponential test and Playwright sources, structured families, seeded functions) | 89 |
| The integrands the exponential core tests feed the decision, captured at `produceExponentialRationalCandidateWithin` by a temporary hook that was reverted (12 heavy-lane core test files, plus New Integration's exponential tests) | 21 |
| New Integration's newer test sources (`rust-records.test.ts`) | 1 |

**How the captured integrands were added:**
- **Captured:** 41 distinct first-level integrands.
  - 17 were already in the corpus;
  - 3 are rational (0, 2, 1/(x²+1)), fed to the exponential decision with no t, so they belong to PORT1's corpus.
- **Written as sources:** each new one is a LaTeX source, and TypeScript's lowering reads it back to the same integrand. 2 come back with a coarser generator (e^{3x} for a function of e^{3x}), the same function in a rescaled field.
- **Workloads:** the exponential performance workload file (`differential-performance.test.ts`) was among the captured core tests.

## Parity

**The round trip:** all 105 TypeScript answers and non-elementary results project back from their records into today's schema-7 documents byte for byte: 69 exponential antiderivatives, 4 rational answers whose exponentials cancel, 26 nonconstant-residue proofs and 6 Laurent proofs.

**Rust against the referee, natively with 64-bit and 32-bit digits and in the plain and SIMD WebAssembly builds:**

| Outcome | Cases |
| --- | ---: |
| Identical to TypeScript | 108 of 108 |
| Better (Rust answers where TypeScript stops) | 0 (TypeScript stops on none) |
| Worse | 0 |

- **The same everywhere:** the exponential results' digest (`43acf93c009f839b`) is identical in all four configurations.
- **The vectors:** G1 (108 corpus, 34 laws) and G2 (101 decision) vectors match byte for byte on the widened corpus.
- **The laws:** every answer certifies, exports, replays and differentiates back to its integrand; every non-elementarity proof certifies and replays; every readable form passes its derivative check.
- **PORT1's corpus** runs as a regression: 178 problems, 175 identical, 3 better, none worse. Its 2 exponential cases are now answered identically to the referee.

## Budgets

- **The default budgets stay:** work 3.86·10¹⁰ and allocation 1.16·10¹⁰, PORT1's measured equivalents of TypeScript's stop time (the owner's rule).
- **TypeScript** finishes every exponential case under the app's limits.
- **Rust's largest case** uses 7.4·10⁶ work and 5.6·10⁶ allocation, about 0.02% and 0.05% of the budgets.

## Timings

**Method:**
- **TypeScript:** `records-exp.ts`'s own measurement: producing and checking per case, under the app's limits, one process.
- **Rust:** the whole `solve_json` per case, which also verifies, builds the readable form and writes the proof:
  - plain and SIMD WebAssembly through `wasm-parity.mjs --timings`;
  - native from a scratch timer, mean of 5 runs.
- **Scratch tools:** `.task_tmp/port2-g5/`, not committed.

| Outcome | Cases | TypeScript | WebAssembly (plain) | SIMD | Native |
| --- | ---: | ---: | ---: | ---: | ---: |
| Exponential antiderivatives | 69 | 59,236 ms | 446 ms (133×) | 464 ms (128×) | 305 ms (194×) |
| Rational (exponentials cancel) | 4 | 20 ms | 1.4 ms (15×) | 1.4 ms (14×) | 0.9 ms (23×) |
| Non-elementary | 32 | 12,438 ms | 187 ms (66×) | 194 ms (64×) | 124 ms (100×) |
| **All solved** | 105 | **71,694 ms** | **635 ms (113×)** | 660 ms (109×) | 429 ms (167×) |

- **Typical case:** plain WebAssembly is 20× faster at the per-case median.
- **The slowest TypeScript cases** are three captured core integrands: 21.7 s, 14.0 s and 9.6 s in TypeScript, against 76 ms, 52 ms and 38 ms in plain WebAssembly.

## One finding for the owner

5 of the 69 answers keep exact root sums in their readable form. Each has x next to eˣ in a log argument, for example ∫(1+eˣ)/(x+eˣ) = ln|eˣ+x|. These came from the core tests. They are the owner's G4 follow-up (x next to eˣ), which now has real corpus cases.

## What G5b changed besides data

- **`wasm-parity.mjs`:** an exponential atom now solves, and independent families stay `unsupported`. The check had still expected PORT1's `unsupported`, which failed the G5a suite's WebAssembly step. The fix is verified on both builds.
- **The pinned counts** in the proof, readable, vector, contract and records tests follow the widened corpus.
