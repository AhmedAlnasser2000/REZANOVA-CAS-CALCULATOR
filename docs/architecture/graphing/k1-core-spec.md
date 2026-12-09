# GRAPH-KERNEL1 K1: the kernel's core

Date: 2026-12-04, amended 2026-12-05 and 2026-12-09. Owner: Claude (Fable 5.2). Status: **specification, approved by the user on 2026-12-05 with the amendments of §1; the code was started on 2026-12-09 on the user's go** (route CRITICAL), after a planning round whose decisions are in §1. Built so far: G1 and G2. Three pull requests, one commit per gate. It follows GRAPH-MOTION1 directly: on 2026-12-09 the user put K1's code before the remaining stages of the experience investigation E0 (§1).

K1 is the first part of the kernel in the [Graphing roadmap](graphing-roadmap.md) (§2.1, step 1). The techniques are in the [kernel roadmap](graph-kernel-roadmap.md) §3.1–§3.3; the states a result may claim are in the [outcome ladder](graphing-outcome-ladder.md). This document settles what K1 builds, in which gates, and what each gate must show.

## 1. Decisions (user, in planning rounds)

Of 2026-12-04:

- **One library crate.** `rezanova-graph` holds three modules, `base`, `kernel` and `exact`; `rezanova-graph-wasm` is the boundary. A check fails the build when a module imports in a direction that is not allowed (§5). Splitting into several crates would be its own later milestone, once the exact tier's parts show what the modules really share.
- **Delivery:** one pull request with one commit per gate (G1–G7). Replaced on 2026-12-09 by three pull requests (below).
- **Wire format:** the tape is a versioned JSON document; boxes and results are arrays of bytes. The compiled tape is never stored in a graph document, so the format can change later without touching saved graphs.
- **Lists are defined and evaluated in K1,** in a core scope: literals, ranges, every K1 operator applied element by element, length and indexing. Slices, filters and comprehensions come later; they need conditions and bound variables.
- **Rounding:** exact directed rounding by error-free transformations, with proved fallbacks at the edges of the range (kernel roadmap §3.1).
- **Literals are exact:** the tape carries a number as its decimal text. The constants π, e and φ are proved enclosures.
- **Parity corpus:** the expressions in Graphing's existing tests and in the examples gallery that use only K1's operators, plus generated expressions with fixed seeds checked against the exact referee.
- **Benchmark:** Graphing's own, not inside the Equation session's spike harness.
- **Sequence:** E0 first, then K1's code, then X1. The batch interface of G6 was to be completed after E0 reported what a frame needs from the kernel. It is completed below (2026-12-09) from GRAPH-MOTION1, which built the moving frame on today's engine after E0's stages 1 and 2 ([motion rules](graphing-motion-rules.md)). On 2026-12-09 the user put K1's code before E0's remaining stages.

Of 2026-12-05, after the user asked for the grounding findings to be checked:

- **Float operations come from the platform.** Square root, floor, ceiling, truncation and round-to-even are the standard library's, each a single instruction. The kernel links the standard library for these only, and a check forbids every other float method of it (G1, G3). This replaces the first version of this document, which built them from integer arithmetic. Measured on 20 million inputs, natively and in both WebAssembly builds: identical bits from both routes, and the platform's square root about a hundred times faster than a straightforward integer one.
- **`mod` is the floored remainder,** x − y·⌊x/y⌋, with the sign of the divisor. This is the rule of Desmos (checked by the user), Graphest, libfive, Wolfram, MATLAB, Maxima and TI-Nspire. Today's engine used the truncated remainder, which none of them calls `mod`.
- **`round` takes halves to the even integer** (the IEEE 754 default; Wolfram's and Maxima's rule).
- **Today's TypeScript engine is changed to both rules first,** in its own gate (GRAPH-MODROUND1), so the app shows them before the switch and K1's parity tests compare the same mathematics.

Of 2026-12-09, in the planning round before the code:

- **Three pull requests,** one commit per gate as before: K1a holds G1 and G2 (and, first, the colour fix left over from GRAPH-MOTION1, so that `main`'s colour check does not stay red for all of K1); K1b holds G3 to G5; K1c holds G6, G7 and the close.
- **The list length limit is 10,000 for now** (Desmos's limit, as its community documents it), an exported constant. The final value is the user's after G7 reports the cost per list element.
- **Decorations are grounded on the free papers of the standard's authors and on the published test cases** for IEEE 1788 compliance (Benet, Ferranti and Revol, arXiv 2307.06953), which become an outside check of K1's operators, registered as a research mirror once their licence is checked. Paid sources are the user's to buy or not; a paper behind a bot check is supplied by the user.
- **The frame interface refuses in both cases** (G6): a shortened tape called with other parameter values, and a full tape store. Both were the agent's proposal on 2026-12-09 and are now the user's decision.
- **K1's own sources are read in full before the gate that uses each** (G3: Rump and Zimmermann 2007; Rump, Ogita, Morikura and Oishi 2016; Boldo, Jeannerod, Melquiond and Muller 2023; Park, Lim and Nagarakatte 2026. G4: Revol 2017; arXiv 2307.06953, 2205.11837 and 2308.10693. G5: Keeter 2020, the Fidget talk of 2024, and Keeter's 2025 note on pseudo-intervals, which are not proofs and are not used). A live search on 2026-12-09 found nothing newer that replaces the methods of this specification; the search is repeated when each gate starts.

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

- `crates/rezanova-graph`: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`; depends only on `rezanova-bigint`.
- **The standard library is linked for float operations only.** The crate keeps the core prelude (`#![no_std]` with `alloc`, plus `extern crate std;`), so the float methods are available and nothing else of the standard library is in scope by default.
- **The float-method check.** Allowed on doubles: `sqrt`, `floor`, `ceil`, `trunc`, `round_ties_even`. Forbidden: every other float method of the standard library (the elementary functions, `powf`, `powi`, `mul_add`, `round`, and the rest), because they are not correctly rounded on every target or are not one instruction in WebAssembly; and every `std::` path. The method list is enforced by clippy's `disallowed_methods` in the crate's own `clippy.toml` (checked on the pinned toolchain: it flags `x.sin()` and `f64::sin(x)` and passes `x.sqrt()`); the `std::` paths by the policy tool.
  - **As built (G1, 2026-12-09).** The list was derived on the pinned toolchain, not written from memory: the documentation of Rust 1.100.1 names 81 methods of `f64`; each was compiled with and without the standard library, and 37 exist only with it. Five are the allowed ones; the other 32 and the four unstable ones (`erf`, `erfc`, `gamma`, `ln_gamma`) are forbidden, for `f64` and `f32`.
  - **Added to the specification's list:** the core library's `min` and `max` ("if the inputs compare equal (such as for the case of `+0.0` and `-0.0`), either input may be returned non-deterministically", Rust 1.100.1 documentation) and its `algebraic_add`, `_sub`, `_mul`, `_div` and `_rem` ("allows optimizations based on algebraic rules"). Either would let native and WebAssembly results differ. The kernel writes its own minimum and maximum with the zeros ordered.
  - **The lists live in one place,** `tools/graph-kernel-rules-core.mjs`. The policy fails when a crate's `clippy.toml` differs from them, when the kernel's sources hold a `std::` path or link the standard library other than once and plainly, and **when the pinned toolchain is not the one the lists were derived for**: raising the toolchain means deriving the lists again from the new version's float methods. The boundary crate carries the same method list; it may use the standard library otherwise.
- `crates/rezanova-graph-wasm`: raw exports only; joins `UNSAFE_ALLOWED` in `tools/rust-core-policy-core.mjs` and the list in `AGENTS.md`.
- `tools/run-rust-core.mjs`: tests on both digit sizes, clippy for native and both WebAssembly targets, the WebAssembly builds.
- The module check (§5), run by `npm run test:rust-core` (`tools/graph-kernel-modules.mjs`). It follows `crate::`, the crate's own name and `super::` chains, in `use` lines and in inline paths, through grouped imports and inline modules; an import of everything from the crate's root, and a fourth top-level module, are errors too.

**Evidence:** `npm run test:rust-core` passes with the empty crates; the module check fails on a planted forbidden import and passes without it; the float-method check fails on a planted `sin` call, a planted `mul_add` call and a planted `std::` path, and passes without them. As run on 2026-12-09: thirteen planted violations in the real crates, each caught by its check (`sin` as a method and as a path, on the native and the WebAssembly target, and in the boundary crate; `mul_add`; `powi`; `round`; `max`; `algebraic_add`; `f32::sin`; a `std::` path inline and in a `use`; `kernel` importing `exact`), the five allowed operations passing, and the clean tree passing.

### G2: exact rationals (`base`)

- A rational is a reduced fraction of two `BigInt`s with a positive denominator.
- Arithmetic, comparison, sign, floor and ceiling.
- From decimal text, exactly. From a double, exactly (every finite double is a fraction with a power-of-two denominator).
- To a double in a stated direction: a quotient of at least 55 bits with `sticky` = "remainder is not zero", through `to_f64_scaled`.

**Evidence:** field laws on generated values; decimal text round trips; conversion to a double checked by decoding the result's bits and comparing exactly (down ≤ value ≤ up, and up is the next double after down unless the value is exact); both digit sizes.

The rationals are the exact referee for G3 to G5, and X1's base later.

**As built (G2, 2026-12-09), `crates/rezanova-graph/src/base/rational/`:**

- Nothing rounds and nothing panics: a zero denominator, a division by zero and zero to a negative power give `None`.
- The sum and the product cancel by the greatest common divisors of their operands' parts (Knuth, vol. 2, §4.5.1), so no intermediate value is larger than it must be. Each is tested against its plain definition.
- Beyond the list above, because G3's referee needs them: truncation, rounding with halves to the even whole number, whole powers (negative ones too), the reciprocal, and exact decimal text written back (`None` when the expansion does not end).
- **Decimal text** is `[+|-] digits [. digits] [e|E [+|-] digits]`; anything else is refused with the byte index. **A value whose leading digit stands beyond 10^±100,000 is refused** (`MAX_DECIMAL_EXPONENT`, an exported constant): a limit on the document, the agent's choice, the user's to change. Zero is read whatever its exponent.
- **Evidence as run:** 21 tests natively on both digit sizes. Generated sets with fixed seeds: 1,500 cases per property in the ordinary run, 150,000 optimized (`npm run test:rust-core`). Two checks do not depend on our own code: the rationals rounded to nearest equal the platform's own sum, product and quotient of two doubles, and equal the platform's reading of decimal text. 44 planted faults, each caught.

### G3: exact directed rounding in binary64 (`kernel`)

For each operation, the bound returned is the tightest double below (or above) the true result.

- **Addition and subtraction:** round to nearest, then the exact error from TwoSum decides whether to step down or up.
- **Multiplication:** the exact error from Dekker's TwoProduct with Veltkamp splitting. No fused multiply-add is used.
- **Division and square root:** the platform's result is the correctly rounded nearest double (IEEE 754; the WebAssembly specification requires the same of `f64.sqrt`). The sign of the exact remainder, from the error-free product, decides the direction.
- **Neighbours:** the next double below and above, from the bit pattern.
- **Edges of the range:** where a splitting would overflow, or an error term falls below the smallest subnormal and is not representable, the proved bounds of Rump and Zimmermann apply, so containment never depends on the fast path.
- **Integer powers:** a square is a product. For a higher power the exact value is formed with big integers (a double is m·2^e, so its n-th power is mⁿ·2^(en)) and rounded once by `to_f64_scaled`; a negative exponent rounds the exact reciprocal the same way. K2's double-word arithmetic later adds a fast path that must return the same bits.
- **What the platform gives, and what it does not.** Checked on the pinned toolchain (Rust 1.100.1, `wasm32-unknown-unknown`):
  - with the standard library linked, `sqrt`, `floor`, `ceil`, `trunc` and `round_ties_even` compile to the single instructions `f64.sqrt`, `f64.floor`, `f64.ceil`, `f64.trunc` and `f64.nearest` (natively the square root is `sqrtsd`), at no cost in size;
  - without it they do not compile, and the two ways around it (`core::f64::math`, `core::arch::wasm32`) are unstable;
  - `mul_add` compiles to a call of a software routine in WebAssembly, so it stays forbidden and the products use Dekker's form;
  - the remainder operator `%` on doubles compiles without the standard library; its result is always a double, and it is used for `mod`.
- **`mod`** is the floored remainder x − y·⌊x/y⌋. On two doubles it is the exact remainder of `%`, plus one directed addition of y where the signs differ (that sum is not always a double: `mod(−10⁻³⁰⁰, 3)` lies just below 3).
- **`round`** is `round_ties_even`.

**Evidence:**
- every operation's two bounds equal the exact directed roundings computed with the rationals, on generated operands that include subnormals, values next to overflow, exact results, ties and signed zeros;
- the platform's operations (`sqrt`, `floor`, `ceil`, `trunc`, `round_ties_even`, `%`) are checked against the rationals in the same way, so a platform that broke its standard would fail the tests;
- mutation checks: one wrong direction, one missing edge fallback, one wrong neighbour each make a test fail;
- native and both WebAssembly builds return identical bits.

### G4: intervals and decorations (`kernel`)

- **Intervals** are closed, may be unbounded, and may be empty.
- **Decorations** follow IEEE 1788: `com`, `dac`, `def`, `trv`, `ill`, carried through every operation. The published compliance test cases for K1's operators are an outside check (§1, 2026-12-09).
- **Two flags of our own**, because today's engine tracks them and the standard has no counterpart: "continuous wherever defined" and "differentiable wherever defined". (Today's `continuous` and `smooth` hold on the part of the input where the function is defined, which `dac` does not express for a partly defined input.)
- **Mapping from today's flags:** `defined` = 2 corresponds to `def` or better; 1 to `trv` on a non-empty result; 0 to the empty result.
- **Operator notes:**
  - division by an interval containing zero follows the standard: an unbounded result, decorated `trv`;
  - floor, ceiling, round and sign are exact; they are `dac` only when constant on the input;
  - round takes halves to the even integer, so `round(2.5)` is 2 and `round(3.5)` is 4;
  - mod is the floored remainder: for a fixed y its range is [0, y) when y > 0 and (y, 0] when y < 0, and it is undefined at y = 0, as in today's engine. It jumps where x/y crosses a whole number;
  - both match today's engine after GRAPH-MODROUND1, so parity is on the same mathematics;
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
- a list longer than an exported limit is refused with a typed reason. The limit is 10,000 for now (§1, 2026-12-09; §8).

**Per-cell shortening:** after an evaluation on a cell, an instruction decided on the whole cell is replaced: an absolute value of a one-signed argument, a minimum or maximum with a clear winner, a floor, ceiling, round or sign that is constant. The shortened tape is valid on that cell and every cell inside it.

**Evidence:**
- every corpus tape and generated tape: the binary64 result contains the rational result on every box;
- a tape using a refused operator is refused with the right reason, and the module stays usable;
- lists: against the referee; ranges with fractional steps (such as 0, 0.1, …, 1) have the exact number of elements;
- shortening: on every sub-cell the shortened tape's result contains the referee's and is never wider than the full tape's.

### G6: the WebAssembly boundary (`rezanova-graph-wasm`)

- Raw exports in the style of `rezanova-input-wasm`: allocate and free a buffer; load a tape (JSON) and get a handle or a refusal; evaluate a batch (bytes in, bytes out); locate the last output; the contract version and the exported limits.
- One call evaluates a tape on a whole batch of boxes.

**The frame interface** (completed 2026-12-09 from the live lane of GRAPH-MOTION1; what a frame of a moving slider or a moving view sends and receives):

- **What a frame sends:** the handle of a loaded tape; the values of its parameters for this frame, as exact doubles (a moving slider changes these and nothing else: the tape is not loaded again); and a batch of boxes, which the caller derives from the view. A moving view changes only the boxes.
- **What it receives:** for each box, in the batch's order, the enclosure and its decoration, and for a box on which shortening applies the handle of the shortened tape.
- **One call does one batch and nothing more.** The kernel holds no clock, no time limit and no state between calls beyond the loaded tapes. The caller chooses the batch's size, so the caller decides how much work one call is. This is the property that lets a moving picture be answered inside a display frame: the user's decision of 2026-12-08 kept today's sampling worker, whose answer arrives after the frame of its value has begun painting, and required that the kernel be able to answer inside the frame. G7 reports the cost per box, from which a caller sizes a batch that fits a frame.
- **Newest-only, stopping older work, and the order "first picture, then polish"** are the caller's (the [motion rules](graphing-motion-rules.md), §2 to §4). The kernel is not told that a frame is moving.
- **Where it runs is the caller's choice too.** The same module can be instantiated on the page's thread and in a worker; both instances return identical bytes for the same call. Which pictures are computed where is decided at K6, with measurements.
- **Shortened tapes are addressed by handle.** A shortened tape is valid for the cell it was made on, every cell inside it, **and the parameter values it was made for**: a decision such as "this absolute value's argument is positive on the whole cell" depends on the slider's value. A call with other parameter values on a shortened handle is refused with a typed reason; the caller goes back to the full tape. Handles are released by the caller; an exported constant bounds how many tapes one instance holds, and reaching it is a typed refusal, not a silent eviction.
- **A lead, not specified:** shortening once for a range of a parameter's values (the slider's range, or a window around its value), by evaluating that parameter as a box during the shortening pass, so that frames of a moving slider reuse one shortened tape. To be measured at G7 before it is designed.

**Evidence:** native, plain WebAssembly and SIMD WebAssembly return identical bytes on the corpus; a refused tape leaves the module usable; limits are read from exported constants, never written as literals in tests. For the frame interface: a sequence of calls that changes only the parameter values returns, call by call, the bytes of a fresh instance given the same call; the same for a sequence that changes only the boxes; a shortened handle called with other parameter values is refused and the instance stays usable; two instances of one module return identical bytes for an interleaved sequence of calls.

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

- **Speed is unknown until G7.** Exact rounding costs several floating-point operations per basic operation, and K1's integer powers above the square go through big integers until K2. A slow case is recorded and investigated; it does not block K1, because the app does not use the kernel before K6.
- **The edges of the range** (overflow in splitting, unrepresentable error terms) are where a wrong bound would hide. They carry their own proofs and generated tests.
- **The list design precedes the input layer's list syntax.** A detail may need a version 2 of the tape contract; the tape is never stored, so that costs code only.
- **The batch interface may change after E0.** It is the last gate but one for that reason.
- **Our own JSON reader** is new code in a proof kernel. It accepts only the contract's shape and refuses everything else.
- **Linking the standard library** would let a platform function such as `sin` compile, and those differ between machines. The float-method check of G1 is what prevents it, so it is tested with planted violations.

## 8. Open

1. **The batch interface** (G6): completed on 2026-12-09 (the frame interface above). Still open within it: whether one shortening can serve a range of a parameter's values, to be measured at G7.
2. **The list length limit.** A document limit, like today's limits on items and symbols, not a work limit. 10,000 for now (the user, 2026-12-09; Desmos's limit by its community wiki, not by an official page). The final value is the user's after G7 reports the cost per list element.
3. **The bar for parity on generated expressions:** containment is absolute; whether any width comparison applies to them is decided with the report.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live
