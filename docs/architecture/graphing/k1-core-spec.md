# GRAPH-KERNEL1 K1: the kernel's core

Date: 2026-12-04. Owner: Claude (Fable 5.2). Status: **specification, awaiting the user's approval; nothing is built.** One pull request, one commit per gate. Route CRITICAL: code starts only on the user's explicit go, and after the experience investigation E0 (§1).

K1 is the first part of the kernel in the [Graphing roadmap](graphing-roadmap.md) (§2.1, step 1). The techniques are in the [kernel roadmap](graph-kernel-roadmap.md) §3.1–§3.3; the states a result may claim are in the [outcome ladder](graphing-outcome-ladder.md). This document settles what K1 builds, in which gates, and what each gate must show.

## 1. Decisions (user, 2026-12-04, in planning rounds)

- **One library crate.** `rezanova-graph` holds three modules, `base`, `kernel` and `exact`; `rezanova-graph-wasm` is the boundary. A check fails the build when a module imports in a direction that is not allowed (§5). Splitting into several crates would be its own later milestone, once the exact tier's parts show what the modules really share.
- **Delivery:** one pull request with one commit per gate (G1–G7).
- **Wire format:** the tape is a versioned JSON document; boxes and results are arrays of bytes. The compiled tape is never stored in a graph document, so the format can change later without touching saved graphs.
- **Lists are defined and evaluated in K1,** in a core scope: literals, ranges, every K1 operator applied element by element, length and indexing. Slices, filters and comprehensions come later; they need conditions and bound variables.
- **Rounding:** exact directed rounding by error-free transformations, with proved fallbacks at the edges of the range (kernel roadmap §3.1).
- **Literals are exact:** the tape carries a number as its decimal text. The constants π, e and φ are proved enclosures.
- **Parity corpus:** the expressions in Graphing's existing tests and in the examples gallery that use only K1's operators, plus generated expressions with fixed seeds checked against the exact referee.
- **Benchmark:** Graphing's own, not inside the Equation session's spike harness.
- **Sequence:** E0 first, then K1's code, then X1. The batch interface of G6 is completed in this document after E0 reports what a frame needs from the kernel.

Settled before K1: `rezanova-bigint` gained `shr_round`, `to_f64_scaled`, `to_f64_round` and `ext_gcd_until` in W0A-9 BIGINT4 (merged 2026-12-04). K1 uses the conversions.

## 2. What K1 carries

- The crates, their policy entries and CI wiring.
- Graphing's own exact rationals on `rezanova-bigint`.
- Exact directed rounding of + − × ÷ √ in binary64.
- Intervals with decorations.
- The tape contract, version 1, and one evaluator written for any interval type.
- Core lists.
- Per-cell shortening of a tape.
- The WebAssembly boundary, in the plain and SIMD builds.
- The parity harness against today's TypeScript evaluator, the benchmark and the results report.

**Operators K1 evaluates:** addition, subtraction, multiplication, division, negation, square root, integer powers, absolute value, minimum, maximum, floor, ceiling, round, sign, mod, and exact rational literals.

**Refused in K1, with a typed reason naming the part that brings it:** the elementary functions and powers or roots with a non-integer exponent (K2), complex operators (K4), and list forms outside the core scope.

**Not in K1:** any use by the app (K6), the finders (K5), any-precision intervals themselves (X3a). K1 only makes the evaluator ready for a second interval type.

## 3. The gates

Each gate is verified and recorded in the dossier before the next starts. All are `backend`.

### G1: crates and wiring

- `crates/rezanova-graph`: `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`; depends only on `rezanova-bigint`.
- `crates/rezanova-graph-wasm`: raw exports only; joins `UNSAFE_ALLOWED` in `tools/rust-core-policy-core.mjs` and the list in `AGENTS.md`.
- `tools/run-rust-core.mjs`: tests on both digit sizes, clippy for native and both WebAssembly targets, the WebAssembly builds.
- The module check (§5), run by `npm run test:rust-core`.

**Evidence:** `npm run test:rust-core` passes with the empty crates; the module check fails on a planted forbidden import and passes without it.

### G2: exact rationals (`base`)

- A rational is a reduced fraction of two `BigInt`s with a positive denominator.
- Arithmetic, comparison, sign, floor and ceiling.
- From decimal text, exactly. From a double, exactly (every finite double is a fraction with a power-of-two denominator).
- To a double in a stated direction: a quotient of at least 55 bits with `sticky` = "remainder is not zero", through `to_f64_scaled`.

**Evidence:** field laws on generated values; decimal text round trips; conversion to a double checked by decoding the result's bits and comparing exactly (down ≤ value ≤ up, and up is the next double after down unless the value is exact); both digit sizes.

The rationals are the exact referee for G3 to G5, and X1's base later.

### G3: exact directed rounding in binary64 (`kernel`)

For each operation, the bound returned is the tightest double below (or above) the true result.

- **Addition and subtraction:** round to nearest, then the exact error from TwoSum decides whether to step down or up.
- **Multiplication:** the exact error from Dekker's TwoProduct with Veltkamp splitting. No fused multiply-add is used.
- **Division and square root:** the sign of the exact remainder decides the direction.
- **Neighbours:** the next double below and above, from the bit pattern.
- **Edges of the range:** where a splitting would overflow, or an error term falls below the smallest subnormal and is not representable, the proved bounds of Rump and Zimmermann apply, so containment never depends on the fast path.
- **Integer powers:** a square is a product. For a higher power the exact value is formed with big integers (a double is m·2^e, so its n-th power is mⁿ·2^(en)) and rounded once by `to_f64_scaled`; a negative exponent rounds the exact reciprocal the same way. K2's double-word arithmetic later adds a fast path that must return the same bits.
- **What the platform does not give us.** Checked on the pinned toolchain (Rust 1.100.1, `no_std`, `wasm32-unknown-unknown`): `sqrt`, `floor` and `mul_add` are not available without the standard library (`core::f64::math` is unstable). K1 therefore computes the square root, floor, ceiling, round and the remainder of mod itself, from the bit pattern with integer arithmetic. The square root comes from an exact integer square root of the scaled mantissa, which yields both directed results at once.

**Evidence:**
- every operation's two bounds equal the exact directed roundings computed with the rationals, on generated operands that include subnormals, values next to overflow, exact results, ties and signed zeros;
- mutation checks: one wrong direction, one missing edge fallback, one wrong neighbour each make a test fail;
- native and both WebAssembly builds return identical bits.

### G4: intervals and decorations (`kernel`)

- **Intervals** are closed, may be unbounded, and may be empty.
- **Decorations** follow IEEE 1788: `com`, `dac`, `def`, `trv`, `ill`, carried through every operation.
- **Two flags of our own**, because today's engine tracks them and the standard has no counterpart: "continuous wherever defined" and "differentiable wherever defined". (Today's `continuous` and `smooth` hold on the part of the input where the function is defined, which `dac` does not express for a partly defined input.)
- **Mapping from today's flags:** `defined` = 2 corresponds to `def` or better; 1 to `trv` on a non-empty result; 0 to the empty result.
- **Operator notes:**
  - division by an interval containing zero follows the standard: an unbounded result, decorated `trv`;
  - floor, ceiling, round and sign are exact; they are `dac` only when constant on the input;
  - round and mod keep today's meaning so that parity is on the same mathematics: round takes halves upward, and mod is the remainder of truncated division (the sign of the dividend). Desmos's mod takes the sign of the divisor; which one Graphing shows is a question for the input layer (§8);
  - absolute value, minimum and maximum are exact, and clear the "differentiable" flag when a kink lies in the input.

**Evidence:** containment against the rationals on generated boxes; each bound of a basic operation is the tightest double; a decoration is never stronger than the truth (checked on inputs built to straddle each discontinuity); mutation checks on one decoration per operator.

### G5: the tape, the evaluator, lists and shortening (`base`, `kernel`)

**The tape contract, `rezanova-graph/tape` version 1 (JSON):**
- a flat list of instructions in postfix order, as today;
- numbers as decimal text; the constants by name;
- symbols by index, each marked as a box variable (an interval per evaluation) or a parameter (an exact double per evaluation, such as a slider value);
- value kinds: scalar and list;
- list instructions: literal, range, index, length;
- an unknown field or operator is refused, never ignored.

Graphing's own JSON reader lives in `base`. Reading is a loop with an explicit stack, bounded by an exported constant.

**The evaluator** is written once, generic over an interval type. K1 has two such types: the binary64 intervals of G4, and exact rational intervals. The second is the referee, and it proves the evaluator is ready for the any-precision type of X3a. (Square roots in the referee are rational enclosures with a stated width.)

**Lists:**
- a list is a sequence of scalar values with an exactly known length;
- an operator applied to lists works element by element; with unequal lengths the result has the shorter length, as in Desmos;
- a range's ends and step must be exact numbers (literals or parameters); its elements are the exact values a + k·step, each enclosed once, not sums of rounded steps;
- an index must be an exact whole number; out of range gives the empty result;
- a list longer than an exported limit is refused with a typed reason (§8).

**Per-cell shortening:** after an evaluation on a cell, an instruction decided on the whole cell is replaced: an absolute value of a one-signed argument, a minimum or maximum with a clear winner, a floor, ceiling, round or sign that is constant. The shortened tape is valid on that cell and every cell inside it.

**Evidence:**
- every corpus tape and generated tape: the binary64 result contains the rational result on every box;
- a tape using a refused operator is refused with the right reason, and the module stays usable;
- lists: against the referee; ranges with fractional steps (such as 0, 0.1, …, 1) have the exact number of elements;
- shortening: on every sub-cell the shortened tape's result contains the referee's and is never wider than the full tape's.

### G6: the WebAssembly boundary (`rezanova-graph-wasm`)

- Raw exports in the style of `rezanova-input-wasm`: allocate and free a buffer; load a tape (JSON) and get a handle or a refusal; evaluate a batch (bytes in, bytes out); locate the last output; the contract version and the exported limits.
- One call evaluates a tape on a whole batch of boxes.
- **The batch interface is completed here after E0:** what a frame of a moving slider sends and receives, and how shortened tapes are addressed.

**Evidence:** native, plain WebAssembly and SIMD WebAssembly return identical bytes on the corpus; a refused tape leaves the module usable; limits are read from exported constants, never written as literals in tests.

### G7: parity, benchmark and the results report

- **Parity harness** (`tools/`, Node): each corpus tape is evaluated by today's TypeScript evaluator and by the kernel on the same boxes.
- **Generated expressions:** fixed seeds, built from K1's operators, checked against the referee.
- **Benchmark:** the interval-evaluation workload, run by hand on `package.json`'s Node version, never in CI.
- **Report:** tighter enclosures, cases TypeScript leaves undecided that the kernel decides, speed, memory. The Graphing row of the SPIKE1 report is updated together with the Equation session.

**Evidence:** on every corpus box the kernel's enclosure contains the true value and, for the basic operations, is never wider than TypeScript's; no decision (excluded, contains zero, undecided) is worse.

## 4. The corpus

- **From the repository, by script:** every expression in Graphing's tests and in `src/app/graphing/graph-examples.ts` whose operators are all K1's. Expressions with other operators are kept as refusal cases.
- **Boxes:** whole viewports and small cells, fixed in the corpus file.
- **Generated:** expressions over K1's operators with fixed seeds, weighted toward the edges of the range.
- **Lists:** written for K1, since today's engine has none.

## 5. Crate and tooling

- **Modules and allowed imports at K1:**

  | Module | May import |
  | --- | --- |
  | `base` (rationals, the interval interface, the tape, the JSON reader, the evaluator) | nothing of `kernel` or `exact` |
  | `kernel` (binary64 rounding, intervals, decorations, shortening) | `base` |
  | `exact` (empty until X1) | `base` |

  An edge between `kernel` and `exact` is added only by the specification of the part that needs it.
- **The check** is a small tool that reads the `use` paths of the crate's files; it runs in `npm run test:rust-core`.
- **Rules:** no outside crates; ordered maps only; no wall-clock limits; walks of user data by explicit stacks, tested against exported constants; files within 1,300 code lines (1,500 for tests).
- **New TypeScript** is limited to the harness, the tape writer for the harness and the benchmark, all in `tools/`. The TypeScript kernel is not changed.

## 6. Exit criteria

1. G1–G6 pass their evidence natively, on both digit sizes, and in both WebAssembly builds.
2. **Tightness:** every bound of a basic operation equals the exact directed rounding.
3. **Containment:** every enclosure on the corpus and the generated expressions contains the referee's value.
4. **Parity:** never wider than TypeScript for the basic operations, and no worse decision, on the corpus.
5. The benchmark is run and its figures are in the results report, which the user has seen before the commit of G7.
6. The memory records are complete, and a manual verification checklist is written (`.memory/PROTOCOL.md`).

## 7. Risks

- **Speed is unknown until G7.** Exact rounding costs several floating-point operations per basic operation, and K1's own square root and integer powers are slower than a hardware instruction. A slow case is recorded and investigated; it does not block K1, because the app does not use the kernel before K6.
- **The edges of the range** (overflow in splitting, unrepresentable error terms) are where a wrong bound would hide. They carry their own proofs and generated tests.
- **The list design precedes the input layer's list syntax.** A detail may need a version 2 of the tape contract; the tape is never stored, so that costs code only.
- **The batch interface may change after E0.** It is the last gate but one for that reason.
- **Our own JSON reader** is new code in a proof kernel. It accepts only the contract's shape and refuses everything else.

## 8. Open

1. **The batch interface** (G6): after E0.
2. **The list length limit.** A document limit, like today's limits on items and symbols, not a work limit. Desmos's limit is to be confirmed in E0's comparison; the value is the user's.
3. **Which mod Graphing shows** (truncated, as today, or floored, as Desmos): for the input layer's design, with K7.
4. **The bar for parity on generated expressions:** containment is absolute; whether any width comparison applies to them is decided with the report.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live
