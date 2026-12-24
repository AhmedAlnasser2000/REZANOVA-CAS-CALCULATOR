# CORE-ALLOC1: a small-block allocator, and a warm first solve

Status: complete, merged 2026-12-24 (#161, `ecd21865`). Plan, outside review and evidence: `.memory/sessions/2026-12/2026-12-24/2026-12-24__core-alloc1/`.

## 1. Why

The core benchmark's profile put 15–20% of the time of Equation and Integration into asking for and returning memory. Counted over all page problems:

| | Equation, 319 problems | Integration, 298 problems |
|---|---|---|
| Blocks asked for | 217 million | 37 million |
| Most in one problem | 59.6 million | 2.1 million |
| Up to 16 bytes | 43.7% | 66.3% |
| Up to 128 bytes | 97.3% | 98.1% |
| Up to 512 bytes | 99.5% | 100.0% |
| Asked for zeroed memory | 38% | 14% |

A general allocator (`dlmalloc`, Rust's default in WebAssembly) searches and joins blocks on each of these calls. None of that is needed here: an engine instance runs one problem in one thread and is then discarded.

## 2. The crate

`crates/rezanova-alloc` holds one type, `Pool<S>`, an allocator over another allocator `S`. It has no math, no dependencies and no standard library. It is the fourth thing workspaces share, owned by the bigint session (owner, 2026-12-24). It is on the policy's short list of crates that may use `unsafe`, because an allocator cannot be written without it.

**What it serves itself:** blocks of up to 512 bytes with an alignment of at most 8. Everything else goes to `S` with the caller's own arguments. A block's size and alignment alone decide which side serves it, so it is always returned to the side it came from.

**Sizes:** 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 448, 512.

**How:**
- Each size has a list of freed blocks. A freed block holds the address of the next one. The last block freed is the first one used again.
- With an empty list, the block is cut from the current chunk. Chunks come from `S`: 16, 32 and then always 64 KiB, each less 128 bytes. With `dlmalloc`'s own bytes a full 64 KiB chunk would take two pages of memory.
- The end of a chunk that is too short for the block asked for goes on the lists.
- A chunk is never returned, and a freed block serves its own size only.

**When memory runs out,** null comes back exactly when `S` returned null, and the pool is as it was. The modules' `Watched` allocator sits under the pool, so every failure still sets the flag behind the typed "out of memory" stop.

**One thread.** The pool has no lock. It is a global allocator only for WebAssembly without threads:
- on other targets a static `Pool` does not compile;
- with WebAssembly threads the crate refuses to compile. Stable Rust does not show that setting to the code, but it cannot link a module with shared memory either (checked, 2026-12-24).

## 3. Who uses it

`rezanova-equation-wasm`, `rezanova-integration-wasm` and `rezanova-bench` (the core benchmark's own cases), in WebAssembly only. Native builds, which run tests in threads, keep the system allocator. Both app modules count its sources in their build identity. Graphing and the input reader may follow in their own gates.

## 4. What was not built

- **Slabs that can be emptied and reused for another size** (as `mimalloc` does). Built and raced: the same speed, more memory on average, twice the `unsafe` code. They guard against a program that frees very many blocks of one size and then needs another. On the heaviest problems measured, the simple lists cost at most 3.6 MiB more than `dlmalloc`, of a limit of 1,024. If a problem ever comes near the limit, this is the known next step.
- **Clearing small blocks by whole words:** no gain beyond the noise.

## 5. How it is checked

- `crates/rezanova-alloc/tests/pool.rs` runs random programs against a model (blocks apart, aligned, contents kept, zeros where promised), every size up to 1,100 bytes with alignments from 1 to 64, and a refusal of every single request for memory in turn.
- The modules' own checks (`tools/equation-port/wasm-parity.mjs`, `tools/integration-port/wasm-parity.mjs`) replay all recorded answers and confirm the typed memory stop: for large blocks, for small ones (Equation's), and for a recorded problem that runs out on its way (both).
- Deliberate mistakes and Miri are recorded in the dossier's `verification-summary.md`. Miri runs on a nightly toolchain outside the repository and not in CI. Run it again when the crate changes:

```bash
cd crates && MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-tree-borrows" cargo +nightly miri test -p rezanova-alloc
```

## 6. The warm first solve

A browser compiles each function of a module when it is first called, and a better version later. So the first solve after opening a page is slow whatever the engine does. All workers share one compiled module, so any solve prepares the code for the next.

- **The rehearsal:** after `warm()`, when the ready worker is there, the engine pool (`src/lib/wasm-engine/pool.ts`) solves one small fixed problem in a third worker and drops the answer. It happens once per page and engine.
- **A real run goes first.** It stops a rehearsal that is under way and keeps one from beginning.
- **No run ever hears of it:** a rehearsal that crashes or never loads changes nothing.
- **Every run has a worker of its own,** also when several begin while the engine is still loading. Before this gate they shared one, and the later run never answered.
- **Integration starts its engine when its tab opens,** as Equation does. Before this gate it waited for the first solve.
- The two practice problems are in `src/lib/wasm-engine/rehearsal.ts`. A test solves each with the real engine, so a change of the request format cannot make them useless unnoticed.
- `node tools/first-solve.mjs` measures the first solve without and with it.

**Later visits.** Browsers keep compiled code between visits only for a module compiled straight from its response. The loader (`src/lib/wasm-engine/module.ts`) now does that, and compiles the bytes as before where a browser or server does not allow it. It works through the app's service worker too.

| Equation, 4 typed problems, no rehearsal, Chromium | From bytes (before) | From the response |
|---|---|---|
| First solve on a later visit | 59 ms | 22 ms |
| The same, served by a service worker | 63 ms | 18 ms |
