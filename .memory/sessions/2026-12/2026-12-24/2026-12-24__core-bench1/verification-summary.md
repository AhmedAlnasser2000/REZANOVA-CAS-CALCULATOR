# Verification summary — CORE-BENCH1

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

## Gate (backend)

| Check | Result |
|---|---|
| Policy, scope, gate and benchmark rule tests (28) | pass |
| Rust core policy | pass: 13 crates, our own code only |
| `rezanova-bench` tests, 64-bit digits, optimized and unoptimized (4 s) | pass |
| The same answers with 32-bit digits | pass for all 13 cases |
| The nine CAD and Gröbner answers against SPIKE1's own crate | equal |
| The two resultants, by Euclid's algorithm modulo three primes in Python | equal |
| The square-free split and the rebuilt integer | multiply back and rebuild to their inputs (unit tests) |
| `--scan`: 650 problems once in Chromium 159 | 20 over 5 s, listed in `benchmarks/core/problems.json` |
| `--same`, first design: the build against itself | **failed**: 4 problems "slower", one group 1.055× "faster" (see below) |
| `--same`, second design, one repeat | group means 1.000–1.011; **failed** by a hair on 2 of 630 problems (0.978, 0.979) |
| `--same`, a suspect repeated twice | **pass**: 630 problems, groups 1.000–1.008, no failure, 13 minutes of timing (`benchmarks/core/results-baseline-2026-12.json`) |
| A planted delay of 24 empty loop turns in every product (throwaway worktree) | caught: `w2-numfield-002` 2.9% slower; Integration's heavy group 0.996 |
| The same delay ten times longer | caught: 272 problems, `w2-numfield-002` 22% slower, groups 0.933 and 0.896 |
| Normal use against `main` (`b0a556e7`, which has no `rezanova-bench`), Integration's typed group | pass; the missing crate's problems are skipped with a note |
| Format, clippy (64-bit, 32-bit, wasm32, wasm32 SIMD), `rezanova-bench` tests at both digit sizes, the tool tests, memory, file sizes, dead code, lint of `tools/` | pass |
| The full `test:rust-core` | runs in the pull request's CI (`AGENTS.md`, Resource-Safe Verification) |

## Why the first design failed, and what replaced it

Measured with the same build on every side, Chromium 159:
- **Not the order of the runs.** The bias stayed at 1–2% whichever side went first (44 problems, 24 rounds).
- **The loaded copy.** Of four identical copies, one ran some Integration problems up to 25% slower, in every round. More rounds do not help; more copies do. The likely reason is where a copy's memory lies; that was not proved.
- **The clock.** An ordinary page's clock ticks every 100 µs, 2.5% of a 4 ms sample. An isolated page's ticks every 5 µs.

Share of comparisons of identical code that land below 0.98 (45 problems of at least 1 ms; every way to pick the copies):

| Judged by | Ordinary clock | Isolated page |
|---|---|---|
| 1 copy, 5 rounds, medians (close to the first design) | 11.7% | 13.1% |
| 3 copies, 3 rounds, fastest run (the first pass now) | 9.2% | 3.3% |
| 3 copies, 10 rounds, fastest run (like the second pass now) | 8.4% | **0.1%** |

**Earlier numbers to read with care:** the small gains measured before this (for example BIGINT5's 1.03× on Integration) came from single copies and medians, so they are within the noise. BIGINT5 is measured again with this benchmark. The 1.24× of Integration's fraction fix is far outside it.
