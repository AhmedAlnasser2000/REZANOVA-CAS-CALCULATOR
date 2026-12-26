# Bigint roadmap

The gates that extend `rezanova-bigint` after W0A-9 BIGINT4. **This file is the one place that says what each gate name means, in which order they are built, and why the order changed.** Rules for any change to the crate are in `AGENTS.md` (**Changing `rezanova-bigint`**). Number theory is not here: it belongs to the primes crate.

**A gate's number is its name, not its place.** The order is the **Step** column. Numbers are never given to other work, because approved documents of other sessions name them (`docs/architecture/numerics/`: BIGINT7, 8, 10, 11 and 12).

## 1. The order

| Step | Gate | What it does | Status |
|---|---|---|---|
| 1 | **CORE-BENCH1** | One speed benchmark for Equation, Graphing and Integration, in place of SPIKE1. How to use it: `benchmarks/core/README.md`. | merged, 2026-12-24 (#159, `66fdb7a5`) |
| 2 | **CORE-ALLOC1** | A fast allocator for small memory blocks, and a warm first solve. Typed Equation problems are 1.39× faster, Integration 1.21–1.22×. Not bigint code. `docs/architecture/engine/core-alloc1-spec.md` | merged, 2026-12-24 (#161, `ecd21865`; tests #162) |
| 3 | **BIGINT5** | Faster GCD, faster add and subtract loops, half-GCD that reuses its own results. | **closed, 2026-12-24: measured, not built.** See §3 |
| 4 | **BIGINT8** | Numbers of 1 to 8 words without memory allocation, designed once with the numerics session, from its written request. Measured first, with CORE-ALLOC1's allocator in place. | merged, 2026-12-24 (#167, `4d3fd6c2`). Its part B brings back BIGINT5's add and subtract loops (§2). Spec: `bigint8-spec.md`; plan and measurements: dossier `2026-12-24__bigint8` |
| 5 | **BIGINT9** | Part A, speed: short cuts for trivial numbers, and a short path for whole numbers in the engines' fractions (Integration 2.83× faster on typed problems, 1.77× on heavy ones; Equation 1.13× and 1.06×). Part B, the standard functions: `lcm`, compound assignment with adding in place, sums and products, conversions, bit operations, bases 2–36, hashing, seeded random integers. Numerics waits for adding in place, before its N4 is tuned. | merged: part A 2026-12-24 (#174, `e12b941d`), part B 2026-12-25 (#175, `a2a8d1b8`), as crate version 0.1.1. Dossier `2026-12-24__bigint9` |

**After BIGINT9 the order is open.** The owner decides it from what the benchmark shows and from what the other sessions wait for:

| Gate | What it does | Who waits for it |
|---|---|---|
| **BIGINT7** | Fast square roots, k-th roots and perfect powers. | numerics, before its N6 |
| **BIGINT10** | A faster transform for very large numbers in the browser; reusing a transform across products. | numerics, before its N8 |
| **BIGINT11** | **Merged** (2026-12-25). Part A: products that stay in Montgomery form (#180, `127e1612`). Part B: division in a form the numerics session proved exact, and a quotient without its remainder (#184, `374427db`; the proof is #185). Dossier `2026-12-25__bigint11`. | part A the primes crate, now; part B numerics, before its N4 |
| **BIGINT12** | Product and remainder trees, after measuring the fixed divisor again with Graphing. | numerics, before its N8 |
| not named yet | High, low and middle products whose results are exact by definition. | numerics, before its N4 is tuned |
| later, **decided** | **A native transform with 62-bit primes** (owner, 2026-12-25: it will be built, later in the roadmap; no date yet). Native multiplication of large numbers, portable Rust without processor-specific code. | — |
| later | The Newton division rework, when a native desktop build is planned. The app runs only WebAssembly today. | — |
| later, **approved** | **Processor-tuned loops for Intel and AMD** (x86-64; owner, 2026-12-25; no date, nothing is built yet). Native builds only; the browser gains nothing. They live in a small crate of their own, because x86 instructions need `unsafe` (tested 2026-12-24); `rezanova-bigint` stays free of it. ARM comes later, when the owner sees ARM devices; no other or old processors. The ordinary Rust version stays for everything else, with identical results and work counts. To settle when it is planned: which loops, how the choice is made at run time, and how the numerics session's proofs, which cover the ordinary loops, treat them. | — |
| later, a measurement | **How we compare with other libraries** (owner, 2026-12-25, for later): `rezanova-bigint` against JavaScript's BigInt and a WebAssembly build of GMP, in Chromium, where the app runs; natively against GMP too once the 62-bit transform exists. Products, divisions, GCD, roots and text conversion from 64 bits to the largest sizes the engines meet. Measured so far: natively against GMP 6.3 (2026-12-24, before BIGINT8, 9 and 11; `bigint-handoff.md` §5 in the dossier `2026-12-24__shared-primes-exception`), products take 1.8–2.6× GMP's time up to 8,000 64-bit words, small divisions 2.0–4.1×, GCD 1.6–4.8×, square roots 17.5–72×; the prototype of the 62-bit transform, portable Rust, 1.09–1.15× from 6,400 words up. Against JavaScript's BigInt: BIGINT2 (`w0a3-bigint2-spec.md`). Never measured: GMP in WebAssembly. | — |

**BIGINT6 is not used.** The loops and half-GCD had this name for a few hours on 2026-12-24, until they were folded into BIGINT5.

### Which sizes of numbers matter (owner, 2026-12-25)

REZANOVA's long-term goal, over years, is a workstation for engineering, industry and academia; it is not one yet (`.memory/decisions.md`). The open gates are weighed against that goal. Sizes are decimal digits of the numbers inside a calculation, not of what is shown. The uses are the bigint session's assessment; how often each size occurs was not measured, except that most numbers in Equation's and Integration's problems are small.

| Size | Real use | Weight |
|---|---|---|
| Small, up to about 20 digits | Most steps of every calculation | The bulk of the work: must be fastest |
| Mid, hundreds to a few thousand | Extra precision for badly conditioned problems, exact geometry, cryptography, primes, growing coefficients in exact algebra | The core of the workstation: worth tuning further |
| Large, up to about 100,000 | Academia: hard Gröbner bases, exact determinants, constants to many digits, computational number theory. Rare in engineering and industry | **Raised:** needs good speed, not only right answers |
| Gigantic, millions and more | Records and research on huge primes | Must work; not tuned for |

What this changes:

- **BIGINT10 weighs more than before,** because it serves the large sizes.
- **BIGINT12 serves exact algebra too,** not only the numerics crate.
- **The native transform with 62-bit primes** fits a workstation, which is likely to get a native desktop build.
- **The comparison with GMP matters more,** because academic users will make it themselves.
- **Unchanged:** no work aimed at gigantic numbers.

This is a weighting, not an order: the owner still chooses the next gate.

## 2. Why the order changed

Every change was decided by the owner on 2026-12-24, for the reason given:

| Change | Why |
|---|---|
| BIGINT6 folded into BIGINT5 | The switch points would have been measured twice. |
| CORE-ALLOC1 put before BIGINT5 | The new benchmark showed 15–20% of the time in memory work. The allocator promised 1.2–1.4×, BIGINT5's prototypes almost nothing on typed problems. |
| BIGINT8 put before BIGINT7 | The numerics session needs it before its gate N3, and BIGINT7 only before N6. |
| BIGINT5 closed without building it | Measured again on top of the allocator, it gives at most 1.06× and slows two problems (§3). |
| BIGINT5's add and subtract loops taken into BIGINT8 as part B, under a condition | An outside review pointed out, and a measurement confirmed, that they make packed polynomials up to 1.3× faster, which numerics needs. That session proves these loops soon, so a later change would mean proving them twice. |
| Two things added to BIGINT8 while it was built: small functions reworded, and a defect in very long shifts fixed | The numerics session's proof tool could not read the functions, and it found the defect on the way. |
| BIGINT9 put before BIGINT7, with short cuts for trivial numbers added and faster decimal reading dropped | Numerics needs adding in place first. Counting found that most gcds and divisions are on 0 and 1. Reading text is at most 0.2% of the work. |
| Integration's fraction fix added, in the same pull request as this change | It is 1.20× on heavy Integration problems. The GCD work of BIGINT5 was meant for the same problems and gave 1.02×. |

Before the owner approved the first list, the session had proposed other numbers in the chat. Nothing was committed under them:

| Work | First proposal | Now |
|---|---|---|
| Add and subtract loops, half-GCD | BIGINT5, then BIGINT6 | BIGINT5, closed; the loops return with BIGINT8 |
| GCD | — | BIGINT5, closed |
| Roots | BIGINT6 | BIGINT7 |
| Small numbers | BIGINT7 | BIGINT8 |
| Standard functions | BIGINT8 | BIGINT9 |
| Browser transform | BIGINT9 | BIGINT10 |
| Division, exact division, modular powers | BIGINT10 | BIGINT11 |
| Product and remainder trees | BIGINT11 | BIGINT12 |

## 3. BIGINT5: measured, not built

The plan came from micro-benchmarks (GCD 1.3–1.9×, products 1.18–1.30×) and from a profile with much GCD in it. On real problems little of that arrives, because their numbers are small. The core benchmark, all 630 problems, every answer identical, against `main` with the allocator:

| Group | All three parts | GCD only | Loops and half-GCD only |
|---|---|---|---|
| Equation, typed | 1.020× | — | — |
| Equation, heavy | 1.064× | 1.016× | 1.027× |
| Integration, typed | 1.005× | — | — |
| Integration, heavy | 1.024× | 0.992× | 1.001× |
| Graphing | 1.047× | 1.003× | 1.057× |

- **It fails our own rule:** `w5-cubic-001` gets 7% slower and one Integration problem 3%.
- An unchanged copy reads 1.003 to 1.013× in this benchmark, so differences of 1% mean nothing.
- **What is kept:** the prototypes (`prototypes.md` in the BIGINT5 dossier). The loops help large numbers, which numerics (to 120,000 bits) and Graphing's X2 will use. They return as part B of BIGINT8.
- **What is dropped:** the GCD and division parts. Heavy Integration problems still spend 46% of their time in GCD; the way to less is to ask for fewer GCDs, as the fraction fix does.

## Decided not to build

- **Per-machine switch points** (owner, 2026-12-24, with the certified-numerics decisions). The same decision ruled out processor-tuned code; the owner approved that for later on 2026-12-25 (§1).
- **GPU multiplication** is left out for now (owner, 2026-12-24). Our numbers are too small to gain from it.
- **A binary `divsteps` GCD for short numbers.** Measured in Chromium at 0.67–1.03× of today's speed up to 48 digits.
- **Bernstein's scaled remainder tree.** Graphing measured it slower at every size (`docs/architecture/graphing/x1-exact-spec.md`, measurement 4).
- **Threads** inside the crate: advised against, not decided by the owner.
