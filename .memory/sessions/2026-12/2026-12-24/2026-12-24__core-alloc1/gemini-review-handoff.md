# Design review: a small-block allocator for our WebAssembly math engines

Date: 2026-12-24. This asks for a critical review of a design that exists only as a throwaway prototype. Please do not write the final code. Review, correct and strengthen the design.

## 1. What we ask of you

1. **Check every claim** in sections 3–7. Mark any that is wrong, outdated or overstated, with the reason and a reference.
2. **Answer the questions in section 9** one by one: agree or disagree, why, and a source where one exists.
3. **Suggest something better** if you know it: a stronger design, a simpler one, or a cheaper way to get the same gain.
4. **Attack the prototype** in section 6. List every way it could be unsound, waste memory or misbehave.
5. **Say plainly where you are unsure.** A confident wrong answer costs us more than "unknown". Please separate what you measured, what a source says and what you expect.

The decisions in section 8 are settled. You may point out a cost they carry.

## 2. Context

- **The product** is a computer-algebra calculator. Its math engines are our own Rust crates, compiled to WebAssembly (wasm32). The web app and the desktop app both run the WebAssembly build.
- **Two engines matter here:** Equation (solving, factoring, Gröbner bases, cylindrical algebraic decomposition) and Integration.
- **How an engine runs:**
  - Every problem gets a fresh Web Worker with a new module instance. The worker is discarded after that one problem. Stop terminates the worker.
  - One thread per instance. No shared memory, no atomics.
  - The module imports its memory. Equation's maximum is 1 GiB. When an allocation fails, a flag is set and the page shows a typed "out of memory" stop, not a crash.
  - Two builds ship, plain and SIMD, chosen at load time.
- **Constraints:**
  - stable Rust, pinned to 1.100.1;
  - no outside crates, not even in tests, so `talc`, `mimalloc`, `lol_alloc` and similar can give ideas but cannot be used;
  - `unsafe` is forbidden in library crates and allowed only in a short list of boundary crates;
  - no CPU-specific code;
  - every answer must be byte-identical to today's.
- **Allocation today:** Rust's default for wasm32, `std::alloc::System` (dlmalloc), behind a thin wrapper that only records a failed allocation.

## 3. What we did until now

1. **The big-integer crate** (four finished gates): schoolbook, Karatsuba, Toom-3/4 and NTT products; Knuth, Burnikel–Ziegler and Newton division; Lehmer and half-GCD. Numbers that fit 64 bits are stored without an allocation; larger ones use one heap block. Digits are 32 bits in WebAssembly.
2. **We checked two outside reviews of that crate** against the source, papers and live measurements. Two examples:
   - a binary `divsteps` GCD for short numbers ran at 0.67–1.03× of our Lehmer code in Chromium up to 48 digits, so it was rejected;
   - GPU multiplication is left out, because our numbers are too small to gain from it.
3. **We built one speed benchmark:** 630 real problems from Equation, Integration and Graphing.
   - It builds two versions, loads three copies of each into one Chromium page, runs every problem on all copies in turn, and compares each side's fastest run.
   - A problem fails if it is over 2% slower in three separate browsers; a group fails if its mean is over 1% slower. Every answer must match byte for byte.
   - Comparing a build with itself passes. A planted slowdown of 2.9% on one problem is caught.
   - Three copies are needed because one loaded copy can stay up to 25% slower than an identical one. We suspect where its memory lies, but did not prove it.
4. **We planned the next bigint gate** (faster GCD, faster add and subtract loops, half-GCD reusing its results) from micro-benchmarks that showed 1.2–1.9×. On real problems the prototypes gave almost nothing, and typed Equation problems even looked slower, which is not explained yet. In a sample of 110 problems, next to an identical twin of the base as a control:

| Group | Control | Bigint prototypes | Allocator prototype |
|---|---|---|---|
| Equation, typed problems | 0.992× | 0.956× | 1.365× |
| Equation, heavy | 0.998× | 1.039× | 1.051× |
| Integration, typed | 1.011× | 0.982× | 1.244× |
| Integration, heavy | 0.995× | 0.993× | 1.187× |

So the owner put the allocator first. The bigint work is measured again on top of it.

## 4. The profile that led here

Share of time by cause, from V8's sampling profiler in Node 26 over all problems, before the change. Memory work inside a GCD counts as GCD in the upper rows. The last row counts all memory work, wherever it happens.

| | Equation typed | Equation heavy | Integration typed | Integration heavy |
|---|---|---|---|---|
| The engine's own code | 29.6% | 25.8% | 52.1% | 24.6% |
| GCD | 4.9% | 15.7% | 20.8% | 49.5% |
| Division | 19.6% | 9.2% | 8.1% | 12.5% |
| Multiplication | 20.0% | 14.2% | 2.5% | 3.8% |
| Other bigint work | 8.0% | 16.7% | 0.5% | 0.7% |
| **All malloc, free and similar** | **20.2%** | **18.2%** | **14.6%** | **17.8%** |

Smaller causes are left out, so the columns do not add up to 100%.

**What is allocated** (every problem run once in a fresh instance):

| | Equation, 319 problems | Integration, 298 problems |
|---|---|---|
| Allocations in total | 217 million | 37 million |
| Per problem: median / 90% / largest | 26 thousand / 659 thousand / 59.6 million | 35 thousand / 333 thousand / 2.1 million |
| 1–16 bytes | 43.7% | 66.3% |
| 17–32 bytes | 37.1% | 21.2% |
| up to 128 bytes | 97.3% | 98.1% |
| up to 1,024 bytes | 99.7% | 100.0% |
| Reallocations, relative to allocations | 1.8% | 0.2% |
| Peak live bytes: median / largest | 37 KiB / 9.1 MiB | 40 KiB / 0.3 MiB |

## 5. What the prototype gained

**Full benchmark, all 630 problems, Chromium, SIMD build.** Every answer identical, no problem slower.

| Group | Problems | Gain (geometric mean) |
|---|---|---|
| Equation, typed | 295 | **1.43×** |
| Equation, heavy | 33 | **1.20×** |
| Integration, typed | 212 | **1.23×** |
| Integration, heavy | 86 | **1.21×** |

Nine of the 33 heavy Equation cases run in a test-only module that keeps the old allocator, so that group understates the gain.

**The limit of these numbers:** the benchmark measures code the browser has already optimized. We also timed the first solve after opening a page, in a new browser each time (17 typed problems, best of 4):

| | First solve | Second solve, same worker |
|---|---|---|
| Equation, typed | 1.05× (about 44 ms before) | 1.18× |
| Integration, typed | 1.10× (about 29 ms before) | 1.22× |

We read this as compile time dominating the first solve. That was not profiled.

**Memory** (WebAssembly memory size; in this test every instance starts at 16 MiB):

| | Before | With the prototype |
|---|---|---|
| Average growth per Equation problem, fresh instance | 0.33 MiB | 0.43 MiB |
| Largest growth, one Equation problem | 10.4 MiB | 10.9 MiB |
| All 319 Equation problems in one instance (the app never does this) | 26.4 MiB | 34.6 MiB |
| The same, then all again in reverse order | 26.4 MiB | 38.8 MiB |
| Average growth per Integration problem | 0.09 MiB | 0.18 MiB |

The module files grow by 1.3 KB of 6.4 MB (Equation) and 4.8 KB of 1.3 MB (Integration), uncompressed, as cargo builds them.

## 6. The prototype

Segregated free lists over dlmalloc:

- Sizes up to 1,024 bytes with alignment up to 16 are rounded up to a multiple of 16, giving 64 classes. Everything else goes to `System` unchanged.
- Each class has a last-in-first-out list. A freed block holds the pointer to the next free block.
- An empty list is refilled by cutting one block from the current 64 KiB chunk, which comes from `System`. Chunks are never returned, and neighbouring free blocks are never joined.

```rust
struct Small {
    free: UnsafeCell<[*mut u8; 65]>,       // one list head per class; 0 is unused
    next: UnsafeCell<(usize, usize)>,      // the current chunk: next free address, end
}
unsafe impl Sync for Small {}              // wasm32, one thread

fn class(l: &Layout) -> usize {            // 0 means "System handles it"
    if l.size() <= 1024 && l.align() <= 16 { l.size().div_ceil(16) } else { 0 }
}

#[cold]
unsafe fn carve(c: usize) -> *mut u8 {
    let next = &mut *SMALL.next.get();
    if next.1 - next.0 < c * 16 {          // the rest of the old chunk is lost
        let chunk = System.alloc(Layout::from_size_align_unchecked(65536, 16));
        if chunk.is_null() { OUT_OF_MEMORY.store(true, Relaxed); return chunk; }
        *next = (chunk as usize, chunk as usize + 65536);
    }
    let p = next.0;
    next.0 += c * 16;
    p as *mut u8
}

unsafe fn alloc(&self, l: Layout) -> *mut u8 {
    let c = class(&l);
    if c == 0 { return system_alloc_and_watch(l); }
    let head = &mut (*SMALL.free.get())[c];
    let p = *head;
    if p.is_null() { return carve(c); }
    *head = *(p as *mut *mut u8);
    p
}

unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
    let c = class(&l);
    if c == 0 { return System.dealloc(p, l); }
    let head = &mut (*SMALL.free.get())[c];
    *(p as *mut *mut u8) = *head;
    *head = p;
}

// alloc_zeroed: alloc, then write zeros (small); System.alloc_zeroed (large)
// realloc: both large → System.realloc; same class → the same pointer; otherwise allocate, copy, free
```

**Weak points we already see:**

1. The chunk is kept as `usize` and cast back to a pointer. The real version should keep the pointer and its provenance.
2. `&mut` references into a static. Raw reads and writes would be safer.
3. The end of a chunk is lost at every refill, up to 1,008 bytes of 64 KiB.
4. Memory freed in one class cannot serve another class, or a large block.
5. The numbers 16, 1,024 and 64 KiB were guessed. They have not been tuned.

## 7. The plan for the real version (draft)

- **A small crate of its own,** `rezanova-alloc`: no math, no dependencies, about 100 lines plus tests. The Equation and Integration modules use it. Graphing and the input reader may follow.
- **The out-of-memory flag stays** in each module's wrapper, which calls the pool where it calls `System` today.
- **wasm32 without atomics only.** A build with atomics must fail to compile. Native builds keep `System`.
- **The core is generic over its source of memory,** so native tests can run it on one thread, check every address, and make any request fail.
- **Constants are chosen by measurement:** rounding of 8 or 16 bytes, a limit of 128, 256, 512 or 1,024, and chunks of 16 or 64 KiB or growing.
- **Tests:**
  - random sequences of all four operations against a model: no overlap, right alignment, contents kept by `realloc`, zeros from `alloc_zeroed`;
  - a failure injected at every request for memory;
  - the real module at a small memory maximum still gives the typed stop;
  - deliberate mistakes (a wrong class, a skipped zero fill, a lost list head), each of which must fail a test;
  - all 630 answers identical, on both the plain and the SIMD build, and memory growth reported.

## 8. Settled decisions

1. The allocator comes before the bigint speed work.
2. It is one shared crate, owned by the bigint session; the Equation and Integration sessions review it.
3. No outside crates. No CPU-specific code. No threads.
4. Every answer stays byte-identical, and no benchmark problem may get more than 2% slower.

## 9. Questions

1. **The design.** Are plain segregated free lists the right choice for this workload (97% of blocks up to 128 bytes, one thread, an instance that lives for one problem)? Would another design clearly win: pages per size class with their own lists (as in mimalloc), batch refills that keep neighbours together, or bump allocation with limited reuse? Pure bump allocation is out: one problem makes 59.6 million allocations.
2. **Locality.** Last-in-first-out lists scatter neighbouring objects over time. Is that a real risk for problems that run for seconds, and how would we measure it from inside a browser?
3. **Rounding.** On wasm32 a pointer is 4 bytes, and 44–66% of blocks are 1–16 bytes. Would steps of 8 bytes pay for smaller blocks? Which alignment must we promise when SIMD code uses `v128`?
4. **Soundness.** Which rules of Rust's memory model does the prototype break: aliasing, provenance, the `GlobalAlloc` contract, a `static` with `unsafe impl Sync`? Is returning the same pointer from `realloc` within a class always allowed? Can the allocator be re-entered on wasm32?
5. **Running out of memory.** With a 1 GiB maximum, how much sooner could we stop than dlmalloc does? Is there a realistic pattern where separate classes waste a multiple of the live bytes, and a cheap defence against it?
6. **Refilling.** Is a 64 KiB chunk from dlmalloc right, or is it better to call `memory.grow` directly, or to double chunk sizes? What does dlmalloc do with such chunks that we should know?
7. **Verification.** Without outside crates and on stable Rust, what is the strongest realistic check? Is a single recorded Miri run on nightly worth it for this code? Would Kani or Verus prove something useful in about 100 lines, and what exactly?
8. **The first solve.** Only 1.05–1.10× there. Is compile time the right explanation? What would shorten it: warming the waiting worker, compile hints, a smaller module, or code caching? What works in Chrome, Firefox and Safari today?
9. **Fewer allocations.** The better fix may be not to allocate at all. Which should come first after this: numbers of up to 128 bits stored inline, scratch buffers reused inside division and GCD, or arenas in the engines? Every short division makes four heap blocks today where two are enough. In a sample, removing them alone gained nothing we could measure.
10. **The benchmark.** Do you see a flaw in our method (three copies, fastest run, three browsers) that could make an allocator look better than it is? One example: code around an inlined allocator may be laid out differently.
11. **Other browsers.** Everything was measured in Chromium. What do you expect in Firefox and Safari, and why?
12. **What did we miss?**

## 10. How to answer

- Start with your three most important points.
- Then the numbered answers.
- Give a source for each fact about Rust, V8, dlmalloc or another allocator: the documentation page, the source file or the paper.
- Mark each suggestion "do now", "measure first" or "not worth it".
