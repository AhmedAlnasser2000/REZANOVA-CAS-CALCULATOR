# Verification summary: BIGINT8

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Machine: a 4-core cloud machine; Chromium 159. The checks of the whole project on every build run in the pull request's CI; what ran here is listed.

## The plan's conditions

| Condition | Result |
|---|---|
| Sums of a·b·2ᵏ at least 1.5× faster than `BigInt` at 1 to 8 words, both browser builds | **Met:** 2.15× to 22× (`benchmarks/bigint8/`) |
| Every core benchmark answer identical | **Met,** in every run |
| No problem more than 2% slower | **Not met by timing, met by counting.** See below |
| The app's modules do not grow by more than 1 KB | **Met:** Equation's is 4.8 KB smaller, Integration's 1.4 KB |
| All checks green | On the pull request |

## Speed on real problems

The whole branch against `main` (`1aa2f50d`), all 630 problems (`benchmarks/core/results-bigint8-2026-12.json`), and the executed instructions of the same two builds. Above 1 is faster, or fewer instructions:

| Group | Timing | Instructions: mean / worst problem |
|---|---|---|
| Equation, typed | 0.998× | 0.9993 / 0.9933 |
| Equation, heavy | 1.007× | 1.0013 / 0.9948 |
| Integration, typed | **1.056×** | **1.079** / 1.044 |
| Integration, heavy | **1.190×** | **1.182** / 1.071 |
| Graphing | 1.031× | not counted |

Integration's gain is its fraction fix.

**The core benchmark reported failures in each of its runs,** each time on other problems:

| Run | What was compared | Failures |
|---|---|---|
| 1 | part B alone | 2 single problems (0.979×, 0.976×) |
| 2 | part B with the first review's changes | 4 single problems, Equation's and Integration's heavy groups |
| 3 | the first rewording | all four Equation and Integration groups. **This one was real:** 1 to 2% more instructions, so the wording was changed |
| 4 | the whole branch against `main` | 3 single problems: `p1-rad-001` 0.941×, `p1-param-005` 0.978×, `w2-numfield-005` 0.965× |

- **The three of the last run** execute 0.00%, −0.02% and +0.05% more instructions than on `main`, and never use part B's loops.
- **The six single problems of runs 1 and 2:** five never use the loops, the sixth calls them 8 times with short numbers.
- **The machine:** a build compared with itself failed the same benchmark once in three tries on Integration's heavy group.
- **The owner kept part B** knowing that the condition was not met by the letter (`decisions.md`).
- **Limit of the count:** it shows added work, not a slower memory layout. The counter is described in `measurements.md` §6.

## Correctness

| Check | Result |
|---|---|
| `rezanova-bigint`, all tests, 64-bit and 32-bit digits, on the final code with `main` merged | passed |
| Lint for the whole workspace, 64-bit digits | passed |
| `Fixed` against `BigInt`: 25 sizes, products at 1 to 8 words, unequal pairs | passed |
| The WebAssembly module against JavaScript's BigInt | 224,267 checks passed in the plain build, 224,572 in the SIMD build |
| Very long shifts | 40 checks failed before the fix in the SIMD build, none after |
| Recorded answers, SIMD build: Equation and Integration modules against the native records, work and memory included | passed |
| Integration's whole suite with the fraction fix, both digit sizes | passed |
| `rezanova-primes` on the changed crate, both digit sizes | passed |
| Rust 1.88 | builds; `tests/fixed.rs` passes (the reviewer) |
| Deliberate mistakes | 29 of 29 in `Fixed`, 10 of 10 in part B's loops, 6 of 7 in the fraction fix (the seventh changed nothing) and the reviewer's 17: 15 at first, all after the fixes |

## Reviews

- **Outside review of the plan** (Gemini): `gemini-review-check.md`.
- **Independent review of the branch:** no wrong answer found; seven small findings, fixed (`independent-review.md`).
- **Numerics, Integration, Equation and Graphing:** all fine (`interface-review-request.md`).
