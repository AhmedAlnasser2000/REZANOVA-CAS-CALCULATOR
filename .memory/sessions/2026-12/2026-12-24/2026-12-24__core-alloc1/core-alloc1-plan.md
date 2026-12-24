# CORE-ALLOC1 plan: a small-block allocator, and a warm first solve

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

Status: **approved by the owner, 2026-12-24** ("Yes approved and start building"). Design and contents chosen by the owner the same day: "Simple lists, his sizes", and the warm-up "in the same pr not a separate one". Kind: `backend`, with one change to the app's engine loader. Base: `main` at `66fdb7a5`.

**Goal:** make every Equation and Integration problem faster without changing any answer: less time spent on small memory blocks, and a first solve that does not wait for the browser to prepare the code.

| | Expected | Measured on |
|---|---|---|
| Typed Equation problems | 1.3–1.4× | full benchmark and sample, prototype |
| Heavy Equation, Integration | about 1.2× | full benchmark, prototype |
| First solve after opening a page | about 2× | 15 problems, new browser each time |
| Memory per problem | +0.05 MiB on average | all 617 page problems |

## Approaches considered

| | Speed | Memory | Code | |
|---|---|---|---|---|
| **Free lists by size, his 20 sizes, growing chunks** | same | least | about 100 lines | **chosen by the owner** |
| 4 KiB slabs that can be emptied and reused | same | more on average, safer in the worst case | about 200 lines | not needed by any problem measured |
| The first prototype: 64 sizes, 64 KiB chunks | same | most | about 90 lines | replaced |

## Part A: the allocator

### Task 1: the crate
**New:** `crates/rezanova-alloc` (no math, no dependencies; `unsafe` allowed by the owner, 2026-12-24).
- `Pool<S: Source>`: `alloc`, `alloc_zeroed`, `dealloc`, `realloc` with `GlobalAlloc`'s contract. `S` supplies large blocks and chunks, so tests can watch and fail it.
- **Sizes:** 8 to 64 in steps of 8; 80, 96, 112, 128; 160 to 256 in steps of 32; 320 to 512 in steps of 64. Larger blocks and any alignment over 8 go to `S` unchanged.
- **A freed block** goes on its size's list and is reused first. **A new block** is cut from the current chunk. Chunks grow from 4 KiB to 65,408 bytes; a chunk's leftover goes on the lists.
- **A failed request** returns null and leaves the pool as it was.
- **Only for wasm32 without atomics** as a global allocator; a build with atomics must not compile. Native builds keep the system allocator.

### Task 2: tests, written first
- [ ] Random sequences of the four operations against a model: no overlap, right alignment, contents kept, zeros where promised.
- [ ] Every size from 1 to 1,100 with alignments 1 to 64.
- [ ] A failure at every request to `S`: null comes back, the old block survives, and work goes on afterwards.
- [ ] Break the code on purpose, once each, and confirm a test fails: a wrong size class, a skipped clear, a lost list head, an old block freed after a failed `realloc`, a leftover counted twice.
- [ ] Miri on a nightly toolchain in a temporary folder, with both aliasing models and strict provenance. Recorded once, not in CI. The pinned toolchain does not change.

### Task 3: the modules use it
**Files:** `rezanova-equation-wasm`, `rezanova-integration-wasm`, `rezanova-bench`.
- [ ] Their wrapper calls the pool where it calls `System` today and still records a failure.
- [ ] The new crate joins both modules' build identity (`build.rs`).
- [ ] The typed "out of memory" stop still works at a small maximum, in both modules and both builds.

### Task 4: settle the constants
- [ ] Limit 256 or 512; first chunk 4 or 16 KiB. The present values stay unless another is clearly better.

## Part B: a warm first solve

**Files:** `src/lib/wasm-engine/pool.ts`, `module.ts`, both `engine-pool.ts`, and the Integration page's runtime.

### Task 5: the warm-up
- [ ] Once per page and engine, after the standby worker is ready: a throwaway worker solves one small fixed problem and is discarded. Its answer is never shown.
- [ ] It never delays or changes a real run. If the user solves first, the warm-up is skipped or stopped. If it fails, nothing happens.
- [ ] The Integration page starts its engine when it opens, as Equation's does. Today it waits for the first solve.
- [ ] Tests in `pool.test.ts`: it runs once, a real run goes first, a failure stays silent, `dispose` ends it.

### Task 6: saved compiled code
- [ ] Try `WebAssembly.compileStreaming`, falling back to today's way. Keep it only if a second visit is measurably faster in Chromium.

## Part C: proof and records

- [ ] Core benchmark against `main`, all 630 problems, recorded as `core-alloc1`.
- [ ] A small first-solve measurement tool beside it (`tools/`), so this gain can be checked again. It never runs in CI.
- [ ] Memory growth per problem, before and after.
- [ ] `npm run test:rust-core` for the crates in scope, the unit tests of the loader, the engine's browser tests, and the usual checks. The full sets run in the pull request's CI.
- [ ] `AGENTS.md`: the allocator is the fourth shared item; the policy's `unsafe` list gains the crate. Spec, roadmap, decisions, journal, dossier.

## It passes when

- every answer is identical and no problem is more than 2% slower;
- typed Equation is at least 1.25× faster, and both Integration groups at least 1.1×;
- the first solve is at least 1.5× faster on both pages in Chromium;
- the largest memory growth of any benchmark problem rises by no more than 5 MiB.

If one is missed, I stop and bring the numbers.

## Limits

- Speed is measured in Chromium only. Firefox and Safari run the same code but were not measured.
- No phone was measured.
- The warm-up uses a moment of background work each time a page opens.

## Not in this gate

BIGINT5, inline 96-bit numbers, Graphing and the input reader, shrinking the module, compilation hints (still a proposal).

## Review

The Equation and Integration sessions review the crate and the loader change. **One pull request**, on the owner's word.
