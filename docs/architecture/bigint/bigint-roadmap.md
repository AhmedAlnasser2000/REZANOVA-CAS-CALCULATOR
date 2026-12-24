# Bigint roadmap

The gates that extend `rezanova-bigint` after W0A-9 BIGINT4, in order. **This file is the one place that says what each gate name means.** Rules for any change to the crate are in `AGENTS.md` (**Changing `rezanova-bigint`**). Number theory is not here: it belongs to the primes crate.

## The gates (owner, 2026-12-24)

| Gate | What it does | Status |
|---|---|---|
| **CORE-BENCH1** | One speed benchmark for Equation, Graphing and Integration. It replaces SPIKE1. How to use it: `benchmarks/core/README.md`. | merged, 2026-12-24 (`66fdb7a5`) |
| **CORE-ALLOC1** | A fast allocator for small memory blocks, in a small shared crate for the Equation and Integration modules. Not bigint code: the core benchmark's profile showed 15–20% of the time in memory work. Typed Equation problems are 1.39× faster, Integration 1.21–1.22×. The same pull request adds a background warm-up, so the first solve after opening a page is about twice as fast (owner, 2026-12-24). | merged, 2026-12-24 (#161, `ecd21865`). `docs/architecture/engine/core-alloc1-spec.md` |
| **BIGINT5** | Faster GCD, faster add and subtract loops, half-GCD that reuses its own results, then every switch point measured again. | approved, after CORE-ALLOC1 (owner, 2026-12-24). Every part is measured again first, and only the parts that pay are kept |
| ~~BIGINT6~~ | **Not used.** The loops and half-GCD had this name for a few hours on 2026-12-24. The owner folded them into BIGINT5, so the switch points are measured once instead of twice. The number is not given to another gate. | folded into BIGINT5 |
| **BIGINT7** | Fast square roots, k-th roots and perfect powers. | proposed |
| **BIGINT8** | Numbers of 1 to 8 words without memory allocation, designed once with the numerics session, from its written request (sent 2026-12-24; needed before its gate N3). Measured first with CORE-ALLOC1's allocator in place. | next after BIGINT5 (owner, 2026-12-24) |
| **BIGINT9** | The standard functions: `lcm`, bit operations, bases 2–36, compound assignment, missing conversions, faster decimal input, seeded random integers. | proposed |
| **BIGINT10** | A faster transform for very large numbers in the browser; reusing a transform across products. | proposed |
| **BIGINT11** | Division without repeated allocation, exact division, modular powers, Montgomery values that stay in form for the primes crate. | proposed |
| **BIGINT12** | Product and remainder trees, after measuring the fixed divisor again with Graphing. | proposed |
| **Later** | A native transform with 62-bit primes and the Newton division rework, when a native desktop build is planned. The app runs only WebAssembly today. | not scheduled |

BIGINT8 comes right after BIGINT5 (owner, 2026-12-24). The order of the others is decided with the owner from what the benchmark shows.

## Earlier numbers in the chat

Before the owner approved this list, the session proposed other numbers. Nothing was committed under them:

| Work | First proposal | Now |
|---|---|---|
| Add and subtract loops, half-GCD | BIGINT5, then BIGINT6 | BIGINT5 |
| GCD | — | BIGINT5 |
| Roots | BIGINT6 | BIGINT7 |
| Small numbers | BIGINT7 | BIGINT8 |
| Standard functions | BIGINT8 | BIGINT9 |
| Browser transform | BIGINT9 | BIGINT10 |
| Division, exact division, modular powers | BIGINT10 | BIGINT11 |
| Product and remainder trees | BIGINT11 | BIGINT12 |

## Why GCD comes first in the bigint work

**Since the core benchmark (2026-12-24)** the picture is smaller than this section says: GCD is 5% of typed Equation problems, 16% of heavy ones, 21% of typed Integration and 50% of heavy Integration, and the faster GCD gained at most a few percent on them. The allocator goes first for that reason.

A profile of real problems (2026-12-24, native test build with 32-bit digits) puts 48–61% of the time in GCD for the Gröbner cases and 51–68% for four heavy Integration problems. Multiplication and memory cost much less there.

## Decided not to build

- **CPU-specific code and per-machine switch points** (owner, 2026-12-24, with the certified-numerics decisions).
- **GPU multiplication** is left out for now (owner, 2026-12-24). Our numbers are too small to gain from it.
- **A binary `divsteps` GCD for short numbers.** Measured in Chromium at 0.67–1.03× of today's speed up to 48 digits.
- **Bernstein's scaled remainder tree.** Graphing measured it slower at every size (`docs/architecture/graphing/x1-exact-spec.md`, measurement 4).
- **Threads** inside the crate: advised against, not decided by the owner.
