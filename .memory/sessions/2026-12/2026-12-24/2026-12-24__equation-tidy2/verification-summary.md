# EQUATION-TIDY2 part 5 · verification

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

The checks of parts 1 to 4 are in `plan.md`, Task 4. All of these ran on 2026-12-24, on the final code with `main` (PRIMES1) merged in, unless a row says otherwise.

| Check | Result |
| --- | --- |
| Equation's library tests | 553 passed, with 64-bit and with 32-bit digits; the 4 heavy ones passed optimised, at each size |
| Lints and format | clean for 64-bit digits, 32-bit digits and both WebAssembly builds |
| Recorded answers | 5,695 match natively at both digit sizes and in both WebAssembly builds, with the same totals of work and memory everywhere |
| Stored form | 384 recorded answers change it; each one, written out again, equals the old one |
| Benchmark | grades as recorded, natively at both digit sizes and in both WebAssembly builds |
| The app's loader and result validator | 5,695 answers in Node and through real browser workers |
| Eight large problems | all shown within today's limit; S₆ also solved in the real browser, and its 64 values equal ±√2 ± √3 ± √5 ± √7 ± √11 ± √13 within 5·10⁻⁷ (before the merge) |
| Selected unit and page tests | 434 and 191 passed; Notebook's and Integration's own suites are left to CI |
| Golden corpus | 16 of 16 |
| Browser, Chromium | Equation, status, tidy, large answers, security policy, offline use, canaries, History, every Guide spec: passed. `guide8`'s picture test had failed twice on a busy computer; it now waits for the finished drawing, passes three of three on a busy one, and still fails for a changed picture |
| Again with BIGINT8 merged in (`77ce6123`) | natively with 64-bit digits: all recorded answers, the same totals of work and memory, 553 library tests, the benchmark, the planted, tidied and unfolded answers |
| Static checks of `ci-linux` | 23 of 23, and the printed-fragments, result-intent and freshness checks |
| Mistakes planted in the engine | 28 of 30 caught at first. One got a test (an interval that holds several roots). One is harmless (an empty number is refused at the next step) |
| Mistakes planted in the page | 12 of 19 caught at first. Five got tests. Two are harmless (one has no effect, one only draws more slowly) |
| Freezes planted in the page | two caught in the real browser (1,376 and 723 ms); the third is caught by its unit test |

**Not real in the browser test:** the largest answer is put in place of a quick one, because the engine needs half a minute for it.

Not verified here: CI on GitHub (runs on the pull request), WebKit, the desktop app, a physical phone, the 56 parked slow runs.
