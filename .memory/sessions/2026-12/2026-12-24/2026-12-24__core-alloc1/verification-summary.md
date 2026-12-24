# Verification summary — CORE-ALLOC1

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

## Speed (4-core cloud machine, Chromium, SIMD build)

**The core benchmark against `main` (`66fdb7a5`), all 630 problems:** passed, every answer identical, nothing slower (`benchmarks/core/results-core-alloc1-2026-12.json`).

| Group | Problems | Gain | Target |
|---|---|---|---|
| Equation, typed | 295 | **1.385×** | 1.25× |
| Equation, heavy | 33 | **1.223×** | — |
| Integration, typed | 212 | **1.217×** | 1.1× |
| Integration, heavy | 86 | **1.208×** | 1.1× |
| Graphing | 4 | 1.038× | — |

**The first solve after opening a page** (`node tools/first-solve.mjs`, a new browser for each time, 8 typed problems, best of 2; the practice problem was x² = 2):

| | Without | Rehearsed | Gain | Target |
|---|---|---|---|---|
| Equation | 82.2 ms | 39.5 ms | **2.08×** | 1.5× |
| Integration | 20.8 ms | 6.7 ms | **3.12×** | 1.5× |

- **The practice problem for Equation:** x² = 2, sin(2x) = 1, ln x = 2, a two-equation system and a rational equation gave 1.7× to 2.6×, mostly within the noise. In two closer runs (13 problems) ln x = 2 left first solves of 21.2 and 22.9 ms, x² = 2 of 25.2 and 24.7 ms, so ln x = 2 is used.
- **A later visit,** 4 typed problems, no rehearsal: 59 ms from bytes and 22 ms from the response; through a service worker 63 ms and 18 ms.

**Memory growth per problem** (KiB, a fresh instance each):

| | Mean, before | Mean, now | Largest, before | Largest, now |
|---|---|---|---|---|
| Equation | 336 | 371 | 10,624 | 10,432 |
| Integration | 94 | 133 | 384 | 512 |

**The constants,** 110 problems: a first chunk of 16 KiB was 2 to 3% faster than one of 4 KiB in the four main groups and used slightly less memory, so it replaced the planned 4 KiB. A limit of 256 bytes in place of 512 made no clear difference.

## Correctness

| Check | Result |
|---|---|
| `rezanova-alloc`: 9 tests | pass |
| 14 deliberate mistakes, one at a time | all caught. A first round missed a forgotten free list, which has its own test since |
| Miri (nightly 1.103.0, 2026-12-23), strict provenance: Stacked Borrows, Tree Borrows, and a 32-bit target | pass, no undefined behaviour |
| A threaded WebAssembly build | nightly: the crate refuses to compile. Stable: the linker refuses shared memory. Stable does not show the setting to the code, so the crate's own guard does not fire there |
| Format; clippy at both digit sizes, wasm32 and wasm32 SIMD | pass |
| WebAssembly modules, plain and SIMD: product exports and the typed memory stop | pass |
| Every recorded answer and work count replayed: Equation and Integration, plain and SIMD | pass |
| Engine loader (22 tests), the engines' unit tests and the page tests (75) | pass |
| Browser tests of the built app: both engines, offline, phone keyboard, security policy (44) | pass |
| The built app: two engine workers after opening, one closed after its rehearsal, no console error | pass (a throwaway test) |
| Memory protocol, file sizes, dead code, lint, types | pass |
| Independent review of the new code by a fresh agent (read-only) | the allocator is sound; four findings, below |
| CodeQL (GitHub's scanner) on the first push | one alert, "access of invalid pointer". Reproduced here with CodeQL 2.27.7: its path starts in the tests, which freed a block without checking that they got one. The tests check it now, and the rule reports nothing. The allocator did not change. This fix came after the merge of #161 |
| The full `test:rust-core`, unit, page and browser suites | run in the pull request's CI |

## What the review found

1. **A bug in the engine loader, also on `main` today: fixed.** Two runs that begin while the engine is still loading got the same worker. The first one's end terminated it, and the second never answered.
   - Reproduced with the pool's fakes and in the built app: on a slow connection (the module delayed by 4 s), Solve and then Restart, or Solve, a correction and Solve, stayed on "computing" for good. With the fix both answer.
   - From reading the code, not seen in the app: two tabs solving during the load could mix up their answers.
   - This gate would have exposed Integration to it, because its engine now loads ahead. The fix takes the worker before waiting for it (`pool.ts`), with three tests.
   - Ten presses in a row (the owner's question), on both pages of the built app, while loading and once loaded, at 0 and 120 ms apart: the last press gets its verified answer, one ready worker is left, no page error.
2. **The memory-stop check by a real solve never reached the solve: fixed.** Both modules' checks now take in the input first and then run a recorded problem that runs out on its way. With plenty of memory the checks fail, as they should.
3. **An untested line** (a real run while the rehearsal's own worker is loading): it has a test now, and removing the line fails it.
4. **After a failed first load the rehearsal does not come back: left as it is.** The next load happens inside a real run, which prepares the code itself.

Also measured on the way: with 256 KiB of room, 16 typed problems of both engines ran out of memory on their way, and every one was reported as the typed memory stop.

## Not measured

Firefox, Safari and phones.
