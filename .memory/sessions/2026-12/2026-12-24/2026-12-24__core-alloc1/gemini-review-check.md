# Gemini's allocator review, checked claim by claim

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

The review answers `gemini-review-handoff.md`. Each claim was checked against source code, the app or a measurement on 2026-12-24. "The sample" is 110 problems, three copies of each build in one Chromium page, SIMD build; every answer was identical.

## Adopted

1. **Its 20 block sizes** (8-byte steps to 64, then wider, up to 512) and **small chunks that grow** (4 KiB up to 65,408 bytes), with a chunk's leftover reused. Same speed as the prototype, less memory:

| Memory growth per problem (KiB) | Today | Prototype | His sizes, simple lists | His 4 KiB slabs |
|---|---|---|---|---|
| Equation: mean | 336 | 436 | **379** | 425 |
| Equation: largest | 10,624 | 11,136 | **10,432** | 10,112 |
| Integration: mean | 94 | 189 | **144** | 182 |
| Integration: largest | 384 | 640 | **512** | 512 |

2. **A 64 KiB chunk is a bad size.** `dlmalloc` 0.2.14 adds its own bytes and rounds up to whole pages (`sys_alloc`), so the first chunk takes two pages. It explains about half of Integration's extra memory, not all of it, and the second page is not lost: later requests use it.
3. **Pointers stay pointers** (no `usize` round trip), no `&mut` into the static, no code that can panic, `#[inline(never)]` on the slow path, one place that records a failed allocation.
4. **A recorded Miri run,** with both aliasing models and strict provenance.
5. **The test module joins:** `rezanova-bench` uses the allocator too, so its nine Equation cases run as the app's do.
6. **A warm-up solve** in the background after loading. This is the review's best point. First solve in a new browser, 15 typed problems, best of 3, today's build:

| | Without | After one warm-up | |
|---|---|---|---|
| Equation | 45.4 ms | about 22 ms | 2.05× |
| Integration | 32.0 ms | about 13 ms | 2.54× |

7. **Streaming compilation.** V8 saves compiled code only for `compileStreaming` and `instantiateStreaming` ([V8 blog](https://v8.dev/blog/wasm-code-caching)). The app uses `fetch` and `WebAssembly.compile`, so nothing is saved between visits. To be measured.

## Already so

- **One compiled module, a standby worker, one worker per problem:** the engine pool does this (`src/lib/wasm-engine/pool.ts`). Only the Equation page starts it early; Integration's does not.
- **`realloc` keeps the old block on failure and copies the smaller length; every failed `System` call sets the flag:** the prototype did both. The handoff's shortened code did not show it.
- **`panic = "abort"`** in release builds.

## Measured, and not adopted

- **4 KiB slabs with reclaiming.** Same speed (Equation typed 1.35× against 1.32×, Integration 1.17× for both), more memory on average, about twice the `unsafe` code. The out-of-memory pattern it guards against did not appear, even on the six heaviest problems that finish:

| Memory at the end (MiB) | cadspeed-008 | katsura-6 | cyclic-6 | eco-8 | bacillus | cyclic-5-c |
|---|---|---|---|---|---|---|
| Today | 1.6 | 11.4 | 41.1 | 5.0 | 14.4 | 3.3 |
| His sizes, simple lists | 2.1 | 11.4 | 41.3 | 5.8 | 18.0 | 3.8 |
| Slabs | 1.8 | 10.5 | 41.2 | 5.4 | 16.4 | 3.7 |

  The limit is 1,024 MiB. Problems that do not finish were not measured. If one ever comes near the limit, slabs are the known next step.
- **Medians instead of the fastest run.** The allocator's gain is the same with either (typed Equation 1.32× and 1.31×). On identical code, medians raise more false alarms: 38% of problems against 29% in this crowded page. The benchmark keeps the fastest run.
- **Cheaper clearing of small blocks.** 38% of Equation's allocations ask for zeroed memory, but clearing by whole words gained nothing beyond the noise.

## Wrong or overstated

- **"1.43× beat Amdahl's law, which proves locality and inlining."** The 20.2% was a share of time over a group; 1.43× is a mean of ratios. For the same work, memory time in typed Equation problems fell from 1,807 to 505 ms of 8,083, and the total by 1.27×, which is inside the limit of 1.29×. The engine's own code got 9% faster there and did not change in Integration. So locality helps a little at most.
- **"Every class is a multiple of 16 on 16-byte-aligned chunks."** Not in a chunk that mixes sizes: after a 24-byte block the next one is off. Blocks with alignment over 8 go to `System`. They are rare: about 31 thousand of 217 million in Equation, none in Integration.
- **"Unsound"** for the `usize` chunk. Rust allows it (exposed provenance); it only fails the strict check. `&mut` across `System.alloc` is a risk only if something re-enters, and nothing does today. Both are fixed anyway.
- **"47% bloat" as evidence of a real risk.** That number came from all problems in one instance, which the app never does.
- **"The first solve includes worker start-up."** That measurement timed only the solve inside a started worker. The explanation by V8's baseline code fits: V8 swaps in optimized code only at a later call ([V8 blog](https://v8.dev/blog/wasm-dynamic-tiering)).

## For later gates

- **Numbers of up to 96 bits stored inline** (BIGINT8): checked that they fit today's 16 bytes in safe Rust. The gain is not measured.
- **Scratch memory reused in GCD and division** (BIGINT5, BIGINT11): measured again on top of the allocator.

## Not checked

Firefox and Safari behaviour, mobile Safari's memory limits, the speed-up figures it quotes from papers, and hardware counters.
