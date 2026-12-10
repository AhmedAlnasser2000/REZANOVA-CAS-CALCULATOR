# Completion report — GRAPH-KERNEL1 K1 (the kernel's core)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What K1 is

The first part of Graphing's numeric kernel in Rust: `docs/architecture/graphing/k1-core-spec.md`. Built and checked in tests only; the app does not use the kernel before K6. Three pull requests (user, 2026-12-09): K1a (G1, G2), K1b (G3 to G5), K1c (G6, G7, the close).

## K1a

### The colour fix of GRAPH-MOTION1 (first commit, by the user's instruction)

`src/styles/app/graphing.css` had 207 raw colours and 10 gradients, shadows or blurs against the ratchet's 190 and 9, from the Play menu's styles of #91. Ten values that repeat in the file are now variables on `.graph-page`; with the variables put back the file equals the old one byte for byte. The ratchet's entry is lowered to 179 and 8.

### G1: crates and wiring (`backend`)

Built:

- `crates/rezanova-graph`: `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`; `extern crate std;` for five float operations only; modules `base`, `kernel`, `exact`, empty but documented; depends on `rezanova-bigint` only.
- `crates/rezanova-graph-wasm`: one raw export so far, `rg_version`.
- `tools/graph-kernel-rules-core.mjs`: the float rule (the method lists, the check of each crate's `clippy.toml`, no `std::` path in the kernel, the toolchain the lists were derived for) and the module rule (`base` imports neither of the others, `kernel` and `exact` import `base`).
- Wiring: the two crates join the workspace; the shared policy tool calls the float rule and lists the boundary crate; `tools/run-rust-core.mjs` runs the rules' tests and the module rule, tests the two crates with 32-bit digits and builds the boundary module in both WebAssembly builds.

Found while building, beyond the specification's text:

- The method list is derived on the toolchain, not written from memory: 81 documented methods of `f64`, each compiled with and without the standard library; 37 exist only with it.
- `min`, `max` and the five `algebraic_*` methods of the core library are forbidden as well: the documentation leaves their results open.
- The lists are tied to the pinned toolchain. A pull request that raises it fails the policy until the lists are derived again. This reaches other sessions.

Not built in G1: anything that computes.

### G2: exact rationals (`backend`)

Built, in `crates/rezanova-graph/src/base/rational/` (575 lines with comments; tests 971 lines):

- `Rational`: a reduced fraction of two big integers with a positive denominator; zero is 0/1.
- Sum, difference, product, quotient, negation, reciprocal, absolute value, whole powers; order and sign; floor, ceiling, truncation, rounding with halves to even. Nothing rounds, nothing panics: impossible operations give `None`.
- Decimal text read exactly (`0.1` is one tenth) and written back exactly, or not at all when the expansion does not end.
- A double read exactly; a rational written to a double with one rounding, downward, upward, toward zero or to nearest, by a quotient of at least 55 bits and a sticky bit through the big integers' `to_f64_scaled`.

Decided while building, for the user to confirm: decimal text is refused when its leading digit stands beyond 10^±100,000.

Removed after the planted-fault run: two shortcuts (a sum that cancels to zero, a product with a zero factor) whose results the general path gives anyway; the proof is in the code's comments.

Not extended: `rezanova-bigint`. G2 uses only what it already offers.

## K1b

### G3: exact directed rounding (`backend`)

Built, in `crates/rezanova-graph/src/kernel/round/` (five files):

- `format.rs`: a binary format as a parameter (precision, exponent range, values as sign, significand and exponent, operations rounded to nearest), its implementation for doubles, the neighbours of a value, and the rule that turns "the nearest value and the side the exact result lies on" into the two bounds.
- `arith.rs`: sum and difference (Fast2Sum on operands ordered by magnitude), product, quotient and square root (an exact comparison of whole numbers).
- `whole.rs`: floor, ceiling, truncation, rounding to even, the kernel's own exact remainder, and the floored `mod`.
- `power.rs`: whole powers for any 64-bit exponent.
- In `crates/rezanova-graph-wasm`: a fixed replay of every operation (`replay.rs`), exported only by a build with the test-only `harness` feature; `tools/graph-kernel-parity.mjs` compares both WebAssembly builds with the natively pinned digest and checks the product module; six new steps in `tools/run-rust-core.mjs`.

Decided with the user in two planning rounds and after one measurement (2026-12-10; `.memory/decisions.md`): the tightest bound everywhere; whole numbers only for × ÷ √; Fast2Sum for + −; whole powers without a limit on the work; 0⁰ = 1; the kernel's own remainder; every zero bound +0; every input of small formats tried.

Changed from the specification's first version, with the reasons in the specification: no TwoSum, no Dekker product, no bounds of Rump and Zimmermann at the edges; whole powers are enclosed, not formed exactly; `%` is not used.

Corrected: what the five platform operations and `%` compile to natively; what Rump's two papers give.

Not extended: `rezanova-bigint`.

Confirmed by the user with the gate's report (2026-12-10): the kernel's own remainder stays, after one of the reasons given for it proved wrong. Open: a cube of a full double is slow until G7 or K2.

### G4: intervals and decorations (`backend`)

Built, in `crates/rezanova-graph/src/kernel/interval/` (five files):

- `set.rs`: the interval (closed, maybe unbounded, maybe empty; a zero bound is +0).
- `decorated.rs`: the standard's five decorations, the decorated interval with the own flag "differentiable", and the rule of propagation.
- `arith.rs`: opposite, sum, difference, product (by signs), quotient (the standard's, over the divisors that are not zero), square root, whole powers, absolute value, minimum, maximum.
- `steps.rs`: floor, ceiling, truncation, round, sign, and the floored remainder.
- Every operation exists on the bare and on the decorated interval under one name, written once for any binary format.
- Tests: a referee from the definitions in exact rationals (`tests/support/range.rs`); every pair of intervals of small formats; generated boxes on doubles; the working group's 985 cases (`tests/vectors/itf1788/`, Apache-2.0) with a reader for their language.
- A second replay and pinned digest for the interval operations; the parity tool checks both.

Decided with the user (2026-12-10): five decorations plus one own flag; the working group's cases copied into the repository; the standard not bought.

Changed from the specification's first version, with the reasons in the specification: one own flag, not two; `mod` tighter in three situations; the test cases in the repository, not in a mirror.

Found by the exhaustive test and fixed: the whole part of an overflowed quotient in `mod`.

Not extended: `rezanova-bigint`. Not built: the interval interface in `base` (G5).

### G5: the tape, the evaluator, lists and shortening (`backend`)

Built:

- `base/json.rs`: Graphing's own JSON reader (one loop, explicit stack, bounded nesting).
- `base/tape.rs`: the tape in register form, its loader with typed refusals, the merging of repeated parts, and the dropping of what the result does not need.
- `base/interval.rs`: the interval interface, and the decoration type (moved here from the kernel, which re-exports it).
- `base/evaluate.rs`: the evaluator, for any interval type; values, lists, notes and refusals.
- `base/shorten.rs`: per-cell shortening, for any interval type.
- `kernel/interval/enclosure.rs`: the binary64 side of the interface.
- Tests: the reader and the loader; generated tapes against exact rational intervals (the referee, in the tests) and against a point evaluator that shares nothing with the evaluator; lists; shortening; a third replay and digest.

Decided with the user (2026-12-10): register form; the kernel merges repeated parts; a position that is not whole has no value, with its message shown only when the slider is released (K6).

Changed from the specification's first version, with the reasons in the specification: register form instead of postfix; shortening in `base`; the two conditions that make shortening sound in a proof kernel.

Not built: the corpus from the repository's formulas (moved to G7 by the user, with the TypeScript tape writer).

## K1c

### G6: the WebAssembly boundary (`backend`)

Built, in `crates/rezanova-graph-wasm`:

- `src/store.rs`: the tape store and the batch call, as plain code over bytes: load, release, evaluate; statuses and reasons; shortened tapes on request, each remembered with the parameter values and the cell it was made for; the lowest free handle.
- `src/lib.rs`: thirteen raw exports that pass bytes to it.
- Tests: the store natively; a scripted session replayed natively and, by `tools/graph-kernel-parity.mjs`, through the real exports of both WebAssembly builds.

Decided with the user (2026-12-10): shortened tapes only on request; no demonstration page.

Changed from the specification's first version: a shortened tape is refused outside its cell too.
