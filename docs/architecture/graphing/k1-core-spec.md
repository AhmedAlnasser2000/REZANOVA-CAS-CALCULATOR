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

- **Float operations come from the platform.** Square root, floor, ceiling, truncation and round-to-even are the standard library's, each a single instruction in WebAssembly (natively only the square root is one; corrected on 2026-12-10, see G3). The kernel links the standard library for these only, and a check forbids every other float method of it (G1, G3). This replaces the first version of this document, which built them from integer arithmetic. Measured on 20 million inputs, natively and in both WebAssembly builds: identical bits from both routes, and the platform's square root about a hundred times faster than a straightforward integer one.
- **`mod` is the floored remainder,** x − y·⌊x/y⌋, with the sign of the divisor. This is the rule of Desmos (checked by the user), Graphest, libfive, Wolfram, MATLAB, Maxima and TI-Nspire. Today's engine used the truncated remainder, which none of them calls `mod`.
- **`round` takes halves to the even integer** (the IEEE 754 default; Wolfram's and Maxima's rule).
- **Today's TypeScript engine is changed to both rules first,** in its own gate (GRAPH-MODROUND1), so the app shows them before the switch and K1's parity tests compare the same mathematics.

Of 2026-12-09, in the planning round before the code:

- **Three pull requests,** one commit per gate as before: K1a holds G1 and G2 (and, first, the colour fix left over from GRAPH-MOTION1, so that `main`'s colour check does not stay red for all of K1); K1b holds G3 to G5; K1c holds G6, G7 and the close.
- **The list length limit is 10,000 for now** (Desmos's limit, as its community documents it), an exported constant. The final value is the user's after G7 reports the cost per list element.
- **Decorations are grounded on the free papers of the standard's authors and on the published test cases** for IEEE 1788 compliance (Benet, Ferranti and Revol, arXiv 2307.06953), which become an outside check of K1's operators, registered as a research mirror once their licence is checked (2026-12-10: the licence is Apache 2.0 and the user had the cases copied into the repository instead; see below and G4). Paid sources are the user's to buy or not; a paper behind a bot check is supplied by the user.
- **The frame interface refuses in both cases** (G6): a shortened tape called with other parameter values, and a full tape store. Both were the agent's proposal on 2026-12-09 and are now the user's decision.
- **K1's own sources are read in full before the gate that uses each** (G3: Rump and Zimmermann 2007; Rump, Ogita, Morikura and Oishi 2016; Boldo, Jeannerod, Melquiond and Muller 2023; Park, Lim and Nagarakatte 2026. G4: Revol 2017; arXiv 2307.06953, 2205.11837 and 2308.10693. G5: Keeter 2020, the Fidget talk of 2024, and Keeter's 2025 note on pseudo-intervals, which are not proofs and are not used). A live search on 2026-12-09 found nothing newer that replaces the methods of this specification; the search is repeated when each gate starts.

Of 2026-12-10, in G3's two planning rounds and after one measurement (the details are in G3):

- **The tightest bound everywhere,** at overflow, at underflow and on subnormals too. The bounds of Rump and Zimmermann, which are proved but two places wide, are not used as results.
- **Multiplication, division and square root decide their direction in whole numbers only.** Dekker's product was measured against the whole-number comparison first; the two are equally fast, and the whole-number one needs no conditions on the operands.
- **Addition and subtraction use Fast2Sum** after ordering the operands by magnitude, which cannot overflow unless the sum does.
- **Whole powers:** exact where the power is short; otherwise an enclosure made narrower until both bounds are decided, with no limit on the work. The first enclosure's size is a speed setting only.
- **0⁰ = 1,** and zero to a negative power is not defined. Whole powers are kept apart from powers with a real exponent.
- **The remainder is the kernel's own,** in whole numbers; the operator `%` is not used.
- **Every zero bound is +0,** and −0 as an operand is read as zero. G4 may give a zero bound a sign after its reading of the interval standard.
- **The rounding code is tried on every input of small number formats** (5 and 6 significand bits, exponents from −14 to 15), beside the generated operands on doubles.
- **Suggestions from another model are leads only.** Each is checked against the literature and against what is built; one that is off, outdated, wrong or misattributed is dropped.

Of 2026-12-10, in G4's two planning rounds after its reading (the details are in G4):

- **Every interval carries the standard's five decorations and one flag of our own, "differentiable".** The second own flag of this document's first version, "continuous wherever defined", is dropped: every place of today's engine that reads its continuity flag reads it only where the function is defined on the whole box, and there it says what the standard's "defined and continuous" says.
- **The working group's test cases for K1's operators are copied into the repository** (ITF1788, Apache License 2.0), with their copyright header, the licence text and a note of what was removed, so that CI runs them. This replaces "registered as a research mirror" of 2026-12-09. Apache 2.0 is a permissive licence: it applies to that file and does not change the licence of the rest of the repository.
- **The standard's text is not bought.** G4 is grounded on the definitions quoted by the working group's chair, on the technical editor's overview and on the group's own test cases. IEEE lists IEEE 1788-2015 as inactive since 2026-03-26 (not revised within ten years); IEEE 1788.1-2017, a simplified subset, is active; no newer text exists.

Of 2026-12-10, in G5's two planning rounds after its reading (the details are in G5):

- **The tape is in register form,** not postfix as today's: every instruction's result is a numbered value that later instructions read, so a part of a formula that appears twice is computed once. This is the form of the literature (Keeter 2020; Fidget). It does not change what a user types: the tape is made from the typed formula behind the scenes.
- **The kernel merges repeated parts when it loads a tape,** so sharing does not depend on who wrote the tape.
- **A position in a list that is not a whole number has no value** (`L[2.5]` is undefined, as a position past the end is), and the kernel says why. **The message is shown only once the slider is released,** never while it moves (the user's proposal: "the error message will never flicker"). The kernel's part is in G5; showing the message at rest is the app's, at K6.

Of 2026-12-10, in G6's planning round:

- **A call makes shortened tapes only when it asks for them** (one flag of the batch). A first pass over large cells asks; a last pass over pixel-size cells does not, because nothing lies inside those.
- **No demonstration page:** the first picture drawn by the kernel is the app's own, at K6.
- **K1b's pull request was opened before G6** (#96), with main merged into the branch first on the user's instruction.

Of 2026-12-10, in G7's planning rounds:

- **Parity is held in two readings of every formula.** TypeScript takes π, e and a typed decimal as the nearest double; the kernel encloses the number itself. On *TypeScript's reading* (each number written as the double TypeScript computes with) both evaluate one function and the bar is strict: the kernel is never wider. On the *true reading* (what the kernel is given from K6 on) every difference is sorted by the exact referee and the losses are listed case by case.
- **Speed is measured on Node, Chromium and WebKit,** not on Node alone as this specification first said: the desktop app runs WebKit's engine on Linux and macOS and V8 on Windows.
- **Small whole powers are made fast inside G7, with the same bits,** if the benchmark confirms the slow spot (§7).
- **G7 is two gates:** G7a (the tape writer, the corpus, parity, generated expressions) and G7b (the benchmark, the small powers, the limits' figures, the results report), each with its own report and commit. (The second was renamed G10 on 2026-12-10, below.)
- **A run's steady state is decided by the method of Barrett et al. (2017), unchanged:** the series of one process is cut into stretches of equal behaviour (PELT, changes of mean and variance, penalty 15·log n; outliers by Tukey's rule in a window of 200), two stretches are equal within max(variance, 1 ms), a run is steady when the last 500 repetitions are one behaviour, and it is classed flat, warm-up, slowdown or never steady. Every run's plot is kept; a label that looks wrong is said in the report, no number is changed.
- **The machine is not reconfigured for the benchmark.** The processes are bound to the fast cores, the two evaluators' runs alternate, and the governor, the turbo state and the load are recorded. The run's duration is told to the user before the long run starts.
- **The constant rule** (found by G7a's parity, added in G7a): a value that is defined on the whole cell and whose enclosure is one number is the value of a function that is constant on the cell, so it is continuous and differentiable there (G5).
- **Exact typed numbers inside operations get a gate of their own inside K1,** planned with the user after G7a and before G7b (§8): the losses on the true reading all come from a typed number that is not a double.

Of 2026-12-10, in G8's three planning rounds (the details are in G8). Between the second and the third the plan was reviewed by another model; each of its points was checked against the literature and against what is built, and four choices came back to the user:

- **Exact numbers** are typed numbers, sliders' values, and what these make of them: sum, difference, product, quotient, negation, absolute value, minimum, maximum, floor, ceiling, rounding half to even, sign, floored remainder, whole powers, and square roots that come out as fractions (√(1/9) = 1/3). What has no slider in it is computed once, when the tape is loaded; what has one, once per call, not once per cell.
- **An exact number is at most 65,536 bits long** (numerator and denominator together; an exported constant, final after G10 like the list limit). A longer result is still returned, as its tightest enclosure; only exactness after it is lost. Nothing is refused and no work is cut short. (The second round had said "no limit": the review showed that a tape that reads one value twice can square a number again and again, doubling its length each time.)
- **A power of an exact number is exact within that limit;** beyond it, the tightest enclosure, rounded correctly without forming the power.
- **`p·x + q` with exact p and q is one operation,** rounded once at each end of the cell. The loader combines chains into it. A floor, a ceiling, a rounding, a sign, an absolute value and a remainder of such a form, and its comparison with an exact number in a minimum or maximum, are decided from the exact values at the cell's ends.
- **Variables stay intervals,** also on a cell that is a single point (exact arithmetic at points is X3a's). **π and e wait for K2.**
- **The flag "differentiable" keeps the meaning it has had since G4,** now written down (G4): it speaks of the function restricted to the cell. Nothing changes in the code.
- **Nothing changes in what is typed or in the tape's contract** (version 1): the forms are made by the loader.

Of 2026-12-10, in the planning rounds after G8 (two more gates before K1's pull request):

- **Gate numbers follow the order of work from now on.** The benchmark gate, named G7b until now, is **G10**; the new gate before it is **G9**. The user accepts the one trace that stays in committed text (G7b) as an exception, and no numbering out of order after it.
- **G9, exact on the cell: numbers and lines.** A value that the kernel has decided on a cell stays what it is for the operations after it: a decided minimum, maximum or absolute value is its winning side, as a typed number or as a line `p·x + q`; a step that takes one value is that whole number. G8 found the need (its section, "not exact, on purpose"): the corpus's last two lost decisions and 16 of its wider answers are of the first kind. The method is planned after its reading.
- **G10 measures in this order:** a short run of the state before the fast paths, then the fast paths, then the one long run on the three engines.
- **G9 covers lists** (second round): a typed number inside a list and the elements of a range are exact numbers too, element by element, so a formula behaves the same inside a list as outside.
- **Both plans are reviewed by another model before G9 is built** (second round), in one handoff; each point of the reply is checked before it is used, as for G8.
- **Lines in two variables (`p·x + q·y + r`) are K3's,** with the forms (third round, after the review): G9 keeps numbers and lines of one value.

Of 2026-12-10, after G9's commit:

- **The long benchmark run moves to K6.** It makes no picture different; it certifies speed figures, and K2 to K5 change the kernel before any user meets its speed, so K1's long-run figures would be out of date by the switch. G10 keeps the harness, the method and short runs (the user's rule: short runs while building, the full run once at the end). What else G10 holds was then planned with the user in two rounds:
- **The fast paths are built in G10,** with the same bits: the ends of `a·x + b`, the decisions, small whole powers.
- **Short runs in Node only;** Chromium and WebKit join at K6 with the long run.
- **The three limits stay provisional until K6** and are set there from the long run.
- **The bar:** on every workload of the short run the kernel with the fast paths is not slower than the kernel was before G8. Today's TypeScript evaluator is timed beside it and reported, not required. A missed bar is reported with its figures and decided by the user.

Settled before K1: `rezanova-bigint` gained `shr_round`, `to_f64_scaled`, `to_f64_round` and `ext_gcd_until` in W0A-9 BIGINT4 (merged 2026-12-04). K1 uses the conversions.

## 2. What K1 carries

- The crates, their policy entries and CI wiring.
- Graphing's own exact rationals on `rezanova-bigint`.
- Exact directed rounding of + − × ÷ √ in binary64.
- Intervals with decorations.
- The tape contract, version 1, and one evaluator written for any interval type.
- Core lists.
- Per-cell shortening of a tape.
- Exact typed numbers inside operations (G8).
- The WebAssembly boundary, in the plain and SIMD builds.
- Exact values on a cell (G9).
- The parity harness against today's TypeScript evaluator.
- The fast paths, with a short run in Node and its report (G10). The benchmark by the published method is K6's.

**Operators K1 evaluates:** addition, subtraction, multiplication, division, negation, square root, integer powers, absolute value, minimum, maximum, floor, ceiling, round, sign, mod, and exact rational literals.

**Refused in K1, with a typed reason naming the part that brings it:** the elementary functions and powers or roots with a non-integer exponent (K2), complex operators (K4), and list forms outside the core scope.

**Not in K1:** any use by the app (K6), the finders (K5), any-precision intervals themselves (X3a). K1 only makes the evaluator ready for a second interval type.

## 3. The gates

Each gate is verified and recorded in the dossier before the next starts. All are `backend`.

**The order of work is G1, G2, G3, G4, G5, G6, G7a, G8, G9, G10,** and from G9 on a gate's number is given in that order (user, 2026-12-10, §1). One trace of the earlier numbering remains: G7 was split into G7a and G7b first; G7a's finding then brought a new gate, which the user placed before the benchmark and which took the number 8, so for one day the order of work was "G7a, G8, then G7b". On 2026-12-10 the user renamed the benchmark gate: **G7b is G10.** Where older text of this document, a commit message or a record says G7b, or G7 for the benchmark and its measurements, it means G10. The sections below stand in the order of work.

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

For each operation, the bound returned is the tightest double below (or above) the true result, everywhere: at overflow, at underflow and on subnormals too.

**As built (G3, 2026-12-10).** This section replaces its first version, which planned TwoSum, Dekker's product with Veltkamp's splitting, and the bounds of Rump and Zimmermann at the edges of the range. The reading and one measurement changed that (the decisions of 2026-12-10 in §1).

- **The rule.** WebAssembly rounds to nearest only. Each operation takes the platform's result `c`, which IEEE 754 makes a double nearest to the exact result, and learns the exact sign of (exact result − `c`). No double lies strictly between an exact result and a double nearest to it. So the two bounds are `c` and `c` when the sign is zero, `c` and the next double above it when the sign is positive, and the next double below it and `c` when the sign is negative. This holds for a normal, a subnormal and a zero `c`, and for an infinite one: an overflowed result lies between the largest double and the infinity.
  - **Where the rule comes from** (corrected on 2026-12-10, during G4's reading). The rule is Kashiwagi's: "Emulation of directed rounding using round-to-nearest only" (2014, in Japanese; the `-DKV_NOHWROUND` mode of his kv library), §3: add upward is the rounded sum, moved to the next double when TwoSum's error is positive; the same with TwoProduct for the product, and for a quotient or a root by comparing the result times the divisor (or squared) with the operand. RoundingEmulator.jl (2020) is that method in Julia and is the default of IntervalArithmetic.jl. Kashiwagi checked it against hardware directed rounding on 10^10 random operands. G3's own reading had not found this work, and the first version of this section called the rule "the kernel's own combination"; that was wrong, and G3's commit was amended before it left the agent's machine (user, 2026-12-10).
  - **What is the kernel's own:** the sign for × ÷ √ comes from an exact whole-number comparison, where Kashiwagi uses Dekker's product with the operands scaled at five thresholds (2^-969, 2^996, 2^1023, and scalings by 2^537, 2^105, 2^106); one code for any binary format, tried on every input of small formats; whole powers; the remainder.
  - **What round to nearest alone gives.** Rump and Zimmermann (2007) and Rump, Ogita, Morikura and Oishi (2016) give the enclosure from the double below `c` to the double above it, two places wide, and say that nothing better follows from `c` alone. The rule uses more than `c`. Related: the corrections of a quotient or a root by its exact remainder (Markstein 1990, and Cornea-Hasegan, Golliver and Markstein 1999, as cited by Boldo, Jeannerod, Melquiond and Muller 2023, pp. 225 and 233; Dutton, Anand, Enenkel and Müller 2024, a preprint that is not reviewed), which use a fused multiply-add and serve round to nearest.
- **Addition and subtraction.** The sign is the sign of the sum's error, from Fast2Sum (Dekker 1971) after ordering the operands by magnitude: with `s` the rounded sum, `t = small − (s − big)` is the error exactly.
  - No step of it overflows unless the sum itself does (Boldo, Graillat and Muller 2017, Theorem 5.1; Kashiwagi 2014, §4.1, chose the same remedy). TwoSum does not have that property: for the largest double plus −3·2^970 it returns a wrong error (their counterexample, reproduced here).
  - The error of a sum of two doubles is always a double, subnormals included (Boldo et al. 2023, §2.8).
  - An overflowed sum is answered without it.
- **Multiplication, division and square root: whole numbers only.** A double is m·2^q with a whole m below 2^53. The exact product of two significands has at most 106 bits. It is formed by four 64-bit multiplications (WebAssembly has no instruction for a 128-bit product) and compared with the significand of the platform's result. For a quotient `c` the comparison is |a| against |c|·|b|, and for a root it is a against c². The comparison is exact for every input, so there is no separate path at the edges of the range and no condition to state. No fused multiply-add is used, and no floating-point splitting.
  - **Why not Dekker's product.** It is exact only under conditions on the operands (Boldo 2009, and Boldo's habilitation 2014, §3.3: |x| and |y| at most 2^995, |xy| at most 2^1021, and xy zero or at least 2^-969 in size). It would need the whole-number comparison beside it anyway.
  - **Measured on 2026-12-10** (20 million pairs, best of three, nanoseconds per operation with the generation of the operands; native / WebAssembly / WebAssembly SIMD): the product by Dekker 10.48 / 9.73 / 9.83, by whole numbers 10.21 / 9.91 / 9.98; the quotient by Dekker 11.41 / 10.78 / 10.83, by whole numbers 11.69 / 11.72 / 11.73. All results were identical. The two are equally fast, so the one that needs no conditions is the only one (user, 2026-12-10). The measurement covers one machine, one engine (Node) and operands in the middle of the range. A floating-point path may be added only if G7 shows a need, and it must return the same bits.
- **Neighbours:** the next double below and above, from the significand and the exponent. The next double above zero is the smallest subnormal, and the next below zero is its opposite.
- **Whole powers** x^n, for any 64-bit n. Write |x| = m·2^e with m odd.
  - m = 1: the result is a power of two, answered at once. n = 2 is a product.
  - n > 0 and n·(bitlen(m) − 1) < 53: m^n has fewer than 106 bits and is formed exactly.
  - Every other case has a result that is not a double: for n > 0, m^n is odd and has more than 53 bits; for n < 0 and m ≥ 3, 1/m^|n| is not a whole number over a power of two. Its two bounds are therefore neighbours. Certain overflow and certain underflow are answered from the exponents alone. Otherwise the result is enclosed between two whole numbers over powers of two: every multiplication keeps a fixed number of leading bits and rounds outward (big integers; for n < 0, one reciprocal at the end). The enclosure is made again with twice the bits until its two ends round to neighbours.
  - The first enclosure keeps 53 + bitlen(|n|) + 32 bits, which puts each of its ends within about 2^-83 of the result. That number is a speed setting only: the tests show the same results from one bit.
  - **No limit on the work** (standing rule). The loop ends, because the result is not a double and so has a positive distance to the nearest one. How narrow the enclosure must become is not bounded by a proof (§7).
  - x^0 = 1 for every x, zero included (user, 2026-12-10); zero to a negative power is not defined. Whole powers are kept apart from powers with a real exponent (K2).
  - This replaces the first version's "the exact value is formed with big integers": the exact value of 1.5^(10^9) has more than a billion bits.
- **The remainder is the kernel's own.** x − y·trunc(x/y) is always a double. It is computed in whole numbers by long division on the significands, a few bits at a time (r ← r·2^s mod m_y with s at most 11, so every step fits 64 bits). It is the same code for every format, so every input of the small formats checks it. The operator `%` is not used (user, 2026-12-10).
- **`mod`** is the floored remainder x − y·⌊x/y⌋: the truncated remainder r when r is zero or has the sign of y, and r + y otherwise, by one rounded addition (that sum is not always a double: `mod(−10⁻³⁰⁰, 1)` lies just below 1). It is not defined for y = 0.
- **`round`** is `round_ties_even`; `floor`, `ceil` and `trunc` are the platform's.
- **Zero.** Every zero bound is +0, and −0 as an operand is read as zero (user, 2026-12-10). G4 may give a zero bound a sign after its reading of the interval standard; G3's results do not change by that.
- **Operands are finite.** An infinity as an operand is G4's to handle before it calls this layer, and NaN never enters the kernel.
- **Written once for any binary format.** The code takes the format as a parameter: its precision and exponent range, its values as sign, significand and exponent, and its operations rounded to nearest. The kernel uses it with doubles. The tests also use it with formats of 4, 5 and 6 significand bits, where every input can be tried.
- **What the platform gives, and what it does not.** Checked on the pinned toolchain (Rust 1.100.1; natively on Linux x86-64):
  - in WebAssembly, `sqrt`, `floor`, `ceil`, `trunc` and `round_ties_even` compile to the single instructions `f64.sqrt`, `f64.floor`, `f64.ceil`, `f64.trunc` and `f64.nearest`, at no cost in size, and the module imports nothing;
  - natively the square root is the instruction `sqrtsd`. The other four are calls of routines that the Rust toolchain links into the binary itself (`floor`, `ceil`, `trunc`, `rint`: the symbols are defined in the binary, and none is taken from the system's C library). The first version of this document called all five single instructions; corrected on 2026-12-10. Each result is exact by IEEE 754, and the tests check each against the rationals on the machine they run on;
  - without the standard library they do not compile, and the two ways around it (`core::f64::math`, `core::arch::wasm32`) are unstable;
  - `mul_add` compiles to a call of a software routine in WebAssembly, so it stays forbidden;
  - the remainder operator `%` on doubles compiles without the standard library, to a call of the toolchain's own `fmod` routine, natively and in WebAssembly. The kernel does not use it (above).
- **The reading, as done** (in full unless said; notes with page numbers in the session's research notes): Rump and Zimmermann 2007 (6 pp.); Rump, Ogita, Morikura and Oishi 2016 (12 pp.); Boldo, Jeannerod, Melquiond and Muller, Acta Numerica 2023 (all but the reference list, which was searched); Boldo's habilitation 2014 (§3.3) and Boldo 2009 on Dekker's product; Boldo, Graillat and Muller 2017; Dutton, Anand, Enenkel and Müller 2024; Park, Lim and Nagarakatte 2026 (non-nearest rounding modes only: not needed); Chang, Park, Lim and Nagarakatte 2026, "FLoPS" (confirms Fast2Sum for every precision). Read after G3's commit: Kashiwagi 2014 (19 pp.) and the source of RoundingEmulator.jl. Not obtained: Boldo's "Pitfalls of a full floating-point proof" (IJCAR 2006); its results on Dekker's product are in the two Boldo sources above, and G3 no longer uses that product.

**Evidence:**
- **every input of small formats:** for formats of 4, 5 and 6 significand bits with exponents from −14 to 15, every pair of values for + − × ÷, the remainder and `mod` (984,064 pairs with 5 bits, 3,936,256 with 6), and every value for √, the whole-number operations, the neighbours and the whole powers, against bounds found from the definition by a search over the format's values;
- **on doubles,** every operation's two bounds equal the exact result rounded once down and once up by the rationals of G2, on generated operands with fixed seeds that include subnormals, both ends of the range, exact results, ties, both zeros, and products, quotients and sums placed at the thresholds of overflow and underflow; the tests count the kinds of result reached and fail if one is missing;
- **whole powers** on both sides of the point where the code stops forming the power exactly, for every length of m; powers too large for the rationals (up to 2^63) against bounds computed apart with 120-digit decimal arithmetic; and the same results from a first enclosure of one bit;
- **the platform's operations** (`sqrt`, `floor`, `ceil`, `trunc`, `round_ties_even`, and rounding of subnormals and ties) are checked against the rationals and against known bits, so a platform that broke its standard would fail the tests;
- **planted faults:** 48 single faults in the code (a wrong direction, a wrong neighbour, a threshold off by one, a dropped part of a product, a wrong sign, and so on, at least one for every operation) each make a test fail;
- **identical bits:** a fixed replay of every operation on 200,000 rounds of generated operands gives one pinned digest natively for both digit sizes and in both WebAssembly builds (`tools/graph-kernel-parity.mjs`). The replay is exported only by a test build of the boundary crate; the product module is checked to import nothing and to export only its product functions.

### G4: intervals and decorations (`kernel`)

**As built (G4, 2026-12-10).** This section replaces its first version; what changed is said in each point.

- **Intervals** are closed, may be unbounded, and may be empty (IEEE 1788's set-based flavor: an interval is a closed, connected set of real numbers; an infinity is never a member). An operation gives the tightest interval of doubles that contains the range of the operation over its inputs, taken where the operation is defined: `√[−1, 4]` is `[0, 2]`, and `√[−2, −1]` is empty. Each bound is one exactly rounded operation of G3. An empty input gives an empty result. A zero bound is `+0`.
- **Decorations** are the standard's five, in its order: `ill` (not an interval), `trv` (nothing is claimed), `def` (defined at every point of the input box), `dac` (defined, and the restriction to the box is continuous), `com` (the box is bounded, the function is defined and continuous at each point of it, and the computed result is bounded). The definitions are the standard's, as quoted by Revol (2017).
  - **Propagation** is the standard's rule: the result carries the weakest of the inputs' decorations and the operation's own on that box. An empty result is `trv`. A result that became unbounded (an overflow) is at most `dac`.
  - **`dac` against `com` at a jump.** `floor` on `[1, 1.75]` takes one value, so its restriction to the box is continuous: `dac`. It is not `com`, because `floor` itself is not continuous at the point 1 of the box. On `[1.5, 1.75]` it is `com`; on `[1.5, 2]` it is `def`.
- **One flag of our own: "differentiable"** (user, 2026-12-10): the box is not empty, the function is defined on all of it, and its restriction to the box is continuously differentiable. It holds only together with `dac` or `com`, and a result has it only when every input has it and the operation has it on that box. The standard has no counterpart. It is today's `smooth`.
  - **What the flag says, exactly** (written down in G8 on the user's decision of 2026-12-10; the rule is G4's and no code changed). It speaks of the function **restricted to the cell**: differentiable in the directions in which the cell has width, and one-sided at the cell's edge. It claims nothing across the edge. `|x|` on `[0, 1]` has the flag (there it is x), and on `[−1, 1]` it does not; `floor(x)` on `[1, 1.5]` has it (there it is 1), with `dac` and not `com` because the floor jumps at the edge. On a cell that is a single point the flag carries no information and must not be read: every function is constant there. A reader that needs differentiability on a neighbourhood must ask on a cell that contains the neighbourhood.
  - **Dropped: "continuous wherever defined"** (the first version's second flag; user, 2026-12-10). Today's engine reads its `continuous` flag only together with `defined = 2`, in every place that reads it; there it equals `dac`. Its meaning on a partly defined box was also not the mathematical one (1/x across 0 was marked not continuous). If a later part needs it, the tape is never stored, so adding it costs code only.
- **Mapping from today's flags:** `defined` = 2 is `def` or better; 1 is `trv` with a result that is not empty; 0 is the empty result. `continuous` (read with `defined` = 2) is `dac` or better. `smooth` is "differentiable".
- **Operator notes:**
  - **multiplication** goes by the signs of the two intervals (nine cases; four products only when both contain zero inside); zero times an infinite bound is zero, because the infinity is never reached;
  - **division** by an interval containing zero follows the standard: the result is taken over the divisors that are not zero, it is unbounded (or empty for the divisor `[0, 0]`), and it is `trv`. `[1, 2] / [0, 4]` is `[0.25, +∞]`; `[1, 2] / [−1, 1]` is the whole line. It stays one interval; results in two pieces are not part of K1;
  - **the square root** is `com` on a box from zero upward, and differentiable only where the box stays above zero;
  - **whole powers:** `x^0` is `[1, 1]` for every box, zero included (the working group's cases say the same: `pown [−5, 10] 0 = [1, 1]`); an even power of a box with zero inside starts at zero; a negative power is taken where the base is not zero and is `trv` when zero is in the base;
  - **floor, ceiling, truncation, round and sign** are exact; they are `def` across a jump, `dac` on a box of one value that holds a jump point, `com` on a box of one value that holds none. Truncation has no jump at zero. Round takes halves to the even whole number, so `round(2.5)` is 2 and `round(3.5)` is 4, and a box of one value may end at a half;
  - **mod** is the floored remainder, which the standard does not have, so its rules are ours. It is not defined for a zero divisor: with zero in the divisor's interval the result is `trv` and lies between the divisor's bounds (today's engine returns the whole line there). Otherwise it is defined everywhere and jumps where x/y is a whole number;
    - where one whole quotient q covers the box, it is x − q·y: `com` (or `dac` when x/y is a whole number at a point of the box) and differentiable. For a divisor of one value the bounds are exact (`mod([5, 5.5], 2)` is `[1, 1.5]`; a single value is exact however far apart the operands are). For an interval of divisors the enclosure may be one place wider than the tightest at each end (two rounded operations); today's engine returns all of `[0, y)` there;
    - elsewhere it is `def` and its range is all of `[0, y)`; for a dividend that is not negative it is also not above the dividend;
    - "one whole quotient" is decided from the rounded quotients at two corners of the box, while they are below 2^53 in size. For a divisor of one value nothing is lost by that; for an interval of divisors a box with a larger quotient is reported as jumping, which claims less than may be true, never more;
  - **absolute value, minimum and maximum** are exact and continuous everywhere, and lose "differentiable" when a kink lies inside the box (zero strictly inside for the absolute value; the two inputs overlapping for the others).
- **Written once for any binary format,** as G3 is, so every interval of small formats can be tried.
- **Not in G4:** the interval interface in `base` and the evaluator that uses it (G5); results in two pieces for a division across zero (a lead for the kernel's roadmap: Tupper's and Graphest's interval sets); a tight interval of divisors for `mod` (it needs an exactly rounded a − q·b, which G3 does not have).
- **The reading, as done** (each in full, notes with page numbers in the session's research notes): Revol, Benet, Ferranti and Zhilin 2022 (12 pp.); Revol 2023 on the accurate mode (10 pp.); Benet, Ferranti and Revol 2023 (23 pp.); Pryce's overview of the standard (16 pp.); Revol 2017 (8 pp.); the decorated cases of the working group's test file for K1's operators. IEEE's pages for the standard's status. The standard's own text is paid and was not read (user, 2026-12-10).

**Evidence:**
- **every pair of intervals of a small format:** a format with 47 values has 1,224 intervals, the empty one and the unbounded ones included; all 1,498,176 pairs go through sum, difference, product, quotient, minimum, maximum and remainder. Each result must be the tightest interval that contains the exact range, and its decoration and flag must be what the definitions give. The referee is written from the definitions in exact rationals and shares nothing with the interval code (no case analysis by signs, no rounding until the end);
- **every interval of a 4-bit format** with the full exponent range (about 493,000) through the one-input operations and the powers from −4 to 4;
- **on doubles:** generated boxes with fixed seeds against the same referee, placed where the operations change behaviour (zero inside and at a bound, infinite bounds, single values, whole numbers and halves, multiples of the divisor, the ends of the range): 500 rounds in the ordinary run and 50,000 optimized;
- **the remainder by an interval of divisors** is checked to contain the exact remainder at 81 points of each box and to stay between zero and the divisor; its decoration and flag are checked exactly;
- **the working group's cases:** all 985 cases of ITF1788 for K1's operators hold, 120 of them with decorations (`crates/rezanova-graph/tests/vectors/itf1788/`, Apache License 2.0). The count per operation is pinned, so a case that is skipped fails the test;
- **propagation:** every pair of input decorations, the overflow that turns `com` into `dac`, and what is not an interval;
- **planted faults:** 63 single faults in the interval code, at least one for every operation and for every rule of the decorations, each make a test fail;
- **identical bits:** a second replay, of every interval operation with its decoration and flag on 60,000 rounds, gives one pinned digest natively for both digit sizes and in both WebAssembly builds. G3's digest is unchanged.

### G5: the tape, the evaluator, lists and shortening (`base`, `kernel`)

**As built (G5, 2026-12-10).** This section replaces its first version; what changed is said in each point.

**The tape contract, `rezanova-graph/tape` version 1 (JSON), in register form** (user, 2026-12-10; the first version said "postfix, as today"):

```json
{ "contract": "rezanova-graph/tape", "version": 1,
  "symbols": [{ "name": "x", "kind": "box" }, { "name": "a", "kind": "parameter" }],
  "code": [["symbol", 0], ["symbol", 1], ["mul", 0, 1], ["number", "0.1"], ["add", 2, 3]],
  "result": 4 }
```

- **Every instruction produces one value,** numbered by its place in `code`, and reads earlier values by their numbers. A value may be read any number of times (Keeter 2020, §2; Fidget's tapes).
- **Symbols** are a variable of the box (an interval per evaluation) or a parameter (an exact double per evaluation, such as a slider's value).
- **Instructions:** `symbol`; `number` (decimal text, read exactly); `constant` (`pi`, `e`); `neg`, `sqrt`, `abs`, `floor`, `ceil`, `round`, `sign`; `add`, `sub`, `mul`, `div`, `min`, `max`, `mod`; `pown` (a value and a whole exponent); and for lists `list` (of single values), `numbers` (of exact numbers), `range`, `index`, `length`.
- **Refused, never ignored:** an unknown member, an instruction of the wrong shape, an operand that is not an earlier value, a list where one number is needed (or the reverse), a list inside a list. An operator of a later part is refused with the part's name (the elementary functions and `pow`: K2; complex operators: K4); any other unknown operator is refused as unknown. Each refusal is a typed reason that names the instruction.
- **Limits, as exported constants:** 512 instructions and 64 symbols per tape (today's engine's limit of instructions), 10,000 elements per list (§1, 2026-12-09; §8), 16 levels of JSON nesting.

**Graphing's own JSON reader** lives in `base`: standard JSON, read in one loop with an explicit stack, so no input can exhaust the call stack. Numbers are kept as their text; a repeated key is refused; each refusal gives the byte where reading stopped.

**Loading merges repeated parts** (user, 2026-12-10): an instruction that computes the same thing from the same values as an earlier one becomes that earlier one (Keeter's merging of equal nodes, done by the kernel). A sum, a product, a minimum and a maximum are the same in either order of their operands and are merged across it; a difference and a quotient are not. What the result does not need is dropped. A ring, max(√(x²+y²) − 1, 0.5 − √(x²+y²)), written as a tree has 17 instructions and loads as 11, with one square root. (Since G8 it loads as 12: each side is a form of the root, 1·r − 1 and −1·r + 0.5, with the numbers 1, −1 and 0.5.)

**The evaluator** is written once, generic over an interval type, against the interval interface in `base` (the operations, the decoration and the flag, and four questions that the shortening asks). K1 has two such types: the binary64 decorated intervals of G4, and exact rational intervals. The second is the referee; it lives in the tests, gives the exact range of every operation from the definitions, and proves the evaluator is ready for the any-precision type of X3a. (Square roots in the referee are rational enclosures within one part in 2^300; π and e within 10^-50.)

- **Numbers are enclosed once:** `0.1` is the two doubles around one tenth, not the double next to it; a parameter is its exact double; π and e are the two doubles around them.
- **An evaluation keeps the value of every instruction:** the result, and the trace that the shortening reads.
- **The constant rule** (user, 2026-12-10, added in G7a): a value that is defined on the whole cell (decoration `def` or better) and whose enclosure is one number gets the claim of a constant: `dac`, or its own decoration if that is stronger, and differentiable. *Proof.* The enclosure holds every value that the function takes on the cell; it is one number v; the function has a value at every point of the cell; so it equals v at every point, and a constant is continuous and differentiable on the cell. The rule belongs to the evaluator, which knows that a value is a function on a cell; the interval operations stay as IEEE 1788 describes them, where the floor of the one number 1 is `dac` because the floor jumps there. The decoration is not raised to `com`, which the standard keeps for continuity at each point without the restriction to the cell. On a cell that is a single point the claim says nothing: every function is constant there.
  - What it changes: `√a·x` with the slider a at 0 (the root is not differentiable at 0 as a function of a, but a does not move on the cell); `floor(√x)` on a cell that starts at 0 (the root is not differentiable at 0, its floor is 0 on the whole cell); `0·floor(x)` across a jump of the floor (`def` becomes `dac`).
  - What it must not change: `0·√x` on a cell that reaches below zero is one number, 0, but only where the root exists (`trv`): no claim.
- **Refused at evaluation, with a typed reason:** the wrong number of inputs, a parameter that is not finite, a range with a zero step, a range of more than 10,000 elements. The tape stays usable.

**Lists:**
- a list is a sequence of single values with an exactly known length;
- an operator applied to lists works element by element; with unequal lengths the result has the shorter length, as in Desmos; a single number goes with every element (2 · [1, 2, 3] is [2, 4, 6]);
- a range's start, step and end must be exact numbers (numbers or parameters); its elements are the exact values start + k·step, each enclosed once, not sums of rounded steps; a range whose end lies the other way is empty;
- a position must be an exact number and counts from 1; **a position that is not a whole number, or that is outside the list, has no value** (the empty result), and the evaluation notes which of the two it was (user, 2026-12-10). The note is for the app: the message for a position that is not whole is shown only when the slider is released (K6);
- lists are not shortened.

**Per-cell shortening** is written once for any interval type and lives in `base` (the first version placed it in `kernel`; it asks nothing that is particular to doubles). After an evaluation on a cell, an instruction that the evaluation has decided for the whole cell is replaced, and everything that only it needed is dropped: Keeter's method (2020, Algorithms 1 and 2), which records the decided minima and maxima and walks the tape once backwards over what is still needed. The shortened tape is valid on that cell, on every cell inside it, and for the parameter values it was made for (G6).

- **What is replaced:** a minimum or maximum with a side that wins on the whole cell becomes that side; an absolute value of an operand that is one-signed on the cell becomes the operand or its opposite; a floor, ceiling, rounding or sign that takes one value on the cell becomes that number.
- **What a proof kernel adds to the published method:**
  - **the dropped side must be defined on the whole cell** (`def` or better). min(x, 10 + √(x − 3)) on [2, 4]: x is the smaller wherever the root exists, but the root is missing on part of the cell, where the minimum has no value either; the tape is kept whole. On [4, 5] it becomes x;
  - **the claim of what was dropped is kept:** the kept value carries the dropped side's decoration and flag as a cap, and a decided number carries the decoration recorded on the cell, so the shortened tape never claims more than the full one did there. On a cell inside, it may claim less than the full tape would (the full tape can see that the smaller cell no longer touches a jump); it never claims more;
  - **a step is replaced only where it is defined on the whole cell,** for the same reason.
- **Not replaced:** the floored remainder (x − q·y in two rounded operations can be one place wider than the remainder's own bounds), and anything in a list.

**Evidence:**
- **generated tapes against the exact referee:** 150,000 tapes over K1's operators, each on four boxes with a parameter value (300 tapes in the ordinary run). For every instruction the binary64 enclosure contains the exact one and claims no more;
- **against the instructions' meaning at points:** the same tapes are also evaluated at nine points of each box by code in the test that shares nothing with the evaluator, not even the choice of operation for an instruction. Every enclosure holds the value at every point, and a value claimed defined on the box is defined at each. (The first planted-fault run showed the need: an operator exchanged in the evaluator deceives both interval evaluations alike.)
- **every operator once by name,** on values where exchanging any two operators changes a result;
- **shortening:** on its own cell the shortened tape gives the full tape's enclosure with the same decoration and flag; on three cells inside it, the same enclosure with a claim that is never stronger, and it contains the exact referee's. Named cases for each rule above;
- **lists:** against the referee; a range from 0 to 1 in steps of 0.1 has exactly 11 elements, each the enclosure of k/10; the limit is met at exactly 10,000 elements and refused at 10,001;
- **refusals:** every reason of the loader and of the evaluator once, limits read from the exported constants; a million open brackets are refused at once; the tape is usable after a refused evaluation;
- **planted faults:** 47 single faults in the reader, the loader, the evaluator, the shortening and the kernel's side of the interface each make a test fail;
- **identical bits:** a third replay (five tapes, with lists and shortening, on 20,000 rounds of cells) gives one pinned digest natively for both digit sizes and in both WebAssembly builds. The digests of G3 and G4 are unchanged.

**Moved to G7 (user, 2026-12-10):** the corpus tapes from the repository's own formulas (§4). Those formulas are LaTeX that only the app's parser reads, so their tapes need the TypeScript tape writer that G7's harness builds. G5's evidence stands on generated and named tapes.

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

**As built (G6, 2026-12-10):**

- **The exports:** `rg_alloc`, `rg_free`; `rg_load` (a tape's JSON text; the output is its handle or the reason); `rg_release`; `rg_evaluate` (a handle and one batch; the output is the answer or the reason); `rg_out_ptr`, `rg_out_len`; `rg_version`; and the limits `rg_max_tapes`, `rg_max_instructions`, `rg_max_symbols`, `rg_max_list_length`, `rg_max_depth`, and since G8 `rg_max_exact_bits`: fourteen exports. The module imports nothing.
- **Status of a call:** 0 done; 1 the tape's text is not UTF-8; 2 the tape is refused; 3 no tape has this handle; 4 the bytes are not a batch for this tape; 5 the evaluation is refused; 6 the store is full; 7 a shortened tape was called for what it was not made for. Every refusal's output is a small JSON document with the reason (for a tape: which instruction, and for an operator of a later part, which part). A refusal changes nothing in the store.
- **A batch** (little-endian): flags (bit 0: make shortened tapes), the number of boxes, one double per parameter, then for each box one pair of bounds per box symbol. A batch whose length does not fit exactly, an unknown flag, or a box that is not an interval is refused.
- **The answer** (little-endian): the number of boxes and the kind (one number per box, or a list per box); then for each box the number of elements, the handle of its shortened tape (0 for none), a note (0 none, 1 a list position that is not whole, 2 a position outside the list), and for each element both bounds, the decoration and the "differentiable" flag. An element with no value has the bounds +∞ and −∞.
- **Shortened tapes only on request** (user, 2026-12-10), and a handle is given only when the shortened tape is really shorter.
- **A shortened tape is refused for anything it was not made for:** other parameter values (compared bit by bit, so −0 is not +0), **and a cell that is not inside the cell it was made on.** The second is stricter than the first version of this section, which named only the parameters: without it a caller's mistake would be answered with a wrong enclosure, silently.
- **The store** holds loaded and shortened tapes together, 16,384 at most for now (an exported constant; the final value after the benchmark's measurements, G10). A load or a batch that does not fit is refused whole; nothing is evicted. Releasing a tape does not release the shortened tapes made from it.
- **A new handle is the lowest free one,** so an instance that has released what it made answers a call with the same bytes as a fresh instance.
- **Everything the boundary does is plain code over bytes** (`store.rs`), tested natively; the exports only pass bytes through.

**Evidence** (as run in G6; the corpus is G7's, so the identical-bytes check runs on a scripted session): native, plain WebAssembly and SIMD WebAssembly return identical bytes for a scripted session of 37 calls (loads, batches with and without shortening, lists, every refusal, releases), replayed natively and through the module's real exports against the same pinned lines; a refused tape leaves the module usable; limits are read from exported constants, never written as literals in tests; a full store refuses and evicts nothing; 24 planted faults in the store each make a test fail. For the frame interface: a sequence of calls that changes only the parameter values returns, call by call, the bytes of a fresh instance given the same call; the same for a sequence that changes only the boxes; a shortened handle called with other parameter values is refused and the instance stays usable; two instances of one module return identical bytes for an interleaved sequence of calls.

### G7a: the corpus and parity with today's evaluator

**As built (G7a, 2026-12-10).** G7 is two gates (§1). This one replaces the first two lines of the old G7 section.

- **The tape writer** (`tools/graph-kernel/tape-writer.ts`, TypeScript, never part of the app) turns the postfix plan that today's evaluator runs into the kernel's tape, in both readings (§1). It keeps TypeScript's own choices: a sum or a product of several operands is taken from the left, and a power is a whole power exactly where TypeScript's evaluator sees one whole number for the exponent (a number, or what negation, absolute value, the steps, the sign, the minimum and the maximum make of numbers). An operator of a later part is written under the name by which the loader refuses it.
- **The corpus** (§4) is one JSON file in the repository, `crates/rezanova-graph/tests/vectors/corpus/k1-corpus.json`, written by `tools/graph-kernel/corpus.ts` and checked by `npm run test:graph-kernel-corpus` (a static gate of `ci-linux` and of the release workflow): the file must be what the tool writes from today's formulas, evaluator and writer. TypeScript's kernel is frozen, so its answers are recorded in the file.
- **The comparison is done in Rust** (`crates/rezanova-graph/tests/corpus.rs`), where the exact referee lives. Three evaluations meet on every box: the kernel's binary64 intervals, TypeScript's recorded answer, and the exact rational referee.
- **The tape is its formula:** at every point box the corpus also records the formula's exact value, computed from the MathJSON itself by `tools/graph-kernel/exact-point.ts`, which shares nothing with the writer (not the plan, not the tape). The referee's result on the written tape at that point must be this number, or nothing where the formula has no value.
- **The decisions compared** are the three that Graphing's samplers and provers take from an enclosure: a cell is *excluded* (defined nowhere, or defined everywhere and of one sign); an enclosure is *usable in a proof* (defined and continuous on the cell, finite bounds); it is *usable with the slope* (also differentiable).
- **"TypeScript does not enclose the exact result"** is decided on the exact interval evaluation of the same expression. At a point box that result is the value itself, so TypeScript's answer is wrong there; on a wider box it shows that one of TypeScript's operations returned less than the operation's range.

**Evidence (as run in G7a):**
- **the corpus:** 623 formulas (47 from the gallery, 33 from the baseline documents, 249 from Graphing's tests, 328 generated, 32 named; some from several sources); 521 are evaluated on 21,112 boxes, 102 are refused with the part that brings them (77 for K2, 25 for K4);
- **containment** (both readings, every instruction of every tape on every box): the kernel's enclosure contains the exact one and claims no more;
- **the tape is its formula:** 3,696 exact point values on TypeScript's reading and 3,039 on the true reading are reproduced by the written tapes;
- **TypeScript's reading, width:** the kernel is tighter in 15,937 answers, the same in 5,169, and wider in 6; in those 6 (one generated formula) TypeScript answers "no value on this cell" where a value exists. Where TypeScript's answer encloses the exact result the kernel is never wider (asserted);
- **TypeScript's reading, decisions:** the kernel takes every decision that TypeScript takes rightly (asserted), and takes 1,574 exclusions, 2,036 "usable in a proof" and 2,189 "usable with the slope" that TypeScript does not. TypeScript alone decides in 30 answers, wrongly each time: the 6 above (cells excluded that hold values) and 24 claims of smoothness for a square root on a cell that touches 0;
- **the true reading:** tighter 15,688, same 5,161; TypeScript's answer does not enclose the exact result in 135 answers (most are a typed number alone, which is not TypeScript's double); the kernel is wider although TypeScript encloses the exact result in 128 answers of 30 formulas, nearly all by one last digit; it loses a decision in 7 formulas (1 exclusion, 37 "usable in a proof", 40 "usable with the slope"). **Every one of these losses is in a formula with a typed number that is not a double:** a formula without one has the same tape in both readings, and on TypeScript's reading there is no loss. The formulas are `mod(x, 0.1)` and others with a remainder by a decimal, a step on a typed whole number beyond 2^53, and a minimum or maximum that a typed decimal brings within one last digit of a tie (§8);
- **the pinned sorting:** every count above and every listed case is in `tests/vectors/corpus/expected.txt`; a change of any bound of any answer shows as a difference of that file;
- **identical bytes:** the whole corpus through the boundary (both readings of every tape, every box: 3,987 calls) gives one pinned digest natively for both digit sizes and through the real exports of both WebAssembly builds;
- **the constant rule** (G5): named cases for what it changes and for what it must not, in the kernel and in the referee alike; it changes the pinned tape replay and two answers of the scripted session, pinned again; the replays of the rounding and of the intervals are unchanged;
- **planted faults:** 31 single faults (9 in the rule, 19 in the tape writer, 3 in the corpus tool) each make a test or the tool fail on an assertion, not only on the pinned file.

**The first numbers given to the user in G7a's rounds were of an earlier corpus** (617 formulas): one edge number of the generator was meant to be a typed whole number that is not a double and was not; with it corrected the true reading's counts are the ones above.

### G8: exact typed numbers inside operations (`base`, `kernel`)

**As built (G8, 2026-12-10),** after G7a and before the benchmark (§1). The cause it removes: a typed number that is not a double (0.1, 10^23, −0.7) was two neighbouring doubles to every operation, so a step, a remainder or a comparison next to it could not be decided (G7a).

**Exact numbers** (`base/exact.rs`, written once for any interval type). A typed number, a parameter's value, and what the operations of §1 make of them are fractions, computed without rounding. An instruction whose operands are all exact numbers is an *exact part*.

- **Computed once.** An exact part without a parameter is computed when the tape is loaded and becomes a number of the tape: `floor(10^23) − 10^23` loads as 0. An exact part with a parameter is computed once per call, before the first cell (`prepare`), and every cell reads it.
- **No value, never a number:** a division or a remainder by an exact zero, the square root of a negative number, zero to a negative power. `x/a` with the slider at 0 has no value on any cell.
- **The length limit** (user, §1): an exact number has at most 65,536 bits, numerator and denominator together (`MAX_EXACT_BITS`, exported as `rg_max_exact_bits`). It holds for every exact number, a typed one too: `1e19000` is exact, `1e19999` is its enclosure. A sum, a product or a quotient of two exact numbers that comes out longer is formed once (it has at most twice the limit's bits), enclosed once, and is from then on an enclosure like any other value. Nothing is refused.
- **Powers and roots that are not kept:**
  - a power whose shortest possible length is within the limit is formed and measured, so a power is exact exactly when it fits (2^65534 is exact, 2^65535 is not);
  - a longer one is enclosed without being formed (`pown_rational`): the powers of two are taken out of the numerator and the denominator, a power far outside the range is answered from the lengths alone, and otherwise outward bounds of both powers are made narrower until the two ends round to neighbouring doubles. The result is never a double in that case, so the loop ends; a precision of about |n|·log2(b) + 1,027 bits always decides, where b is the larger of the odd parts of the base's numerator and denominator (the bound of the plan's first version was wrong, and the review found it), and in practice the first round does. `1.0000001^(10^9)` is the two doubles around e^99.999995…, without a number of 46 thousand million bits;
  - a square root that is not a fraction is enclosed from a whole square root of the scaled fraction (`sqrt_rational`).

**The form `p·x + q`** (`Instruction::Affine`, internal: the loader makes it, the contract does not have it). `x` is any value of the tape, `p` and `q` are exact parts.

- **What the loader combines** (`base/tape.rs`, a second pass after the merging): a sum, a difference, a product or a quotient of a value with an exact part, and the opposite of a form. A form of a form is one form (`(x + 0.1) + 0.2` is `x + 0.3`; `x/3 − 1` is `(1/3)·x − 1`), and a sum or a difference of two forms of the same value is one form (`0.1·x + 0.3·x` is `0.4·x`; `x − x` is `0·x`). `c / x` is not a form of `x` and stays a quotient. Each rewrite is an identity of real arithmetic; the arithmetic on `p` and `q` is itself made of exact parts, so with a slider in them it is done once per call.
- **Identities of exact parts:** `c + 0`, `c − 0`, `1·c` and `c/1` are `c`, also where `c` has no value. `0·c` is 0 **only for a `c` that has a value whatever the sliders are** (no quotient, remainder, square root or negative power inside): `0·(1/a)` is not 0 at a = 0.
- **Loaded shapes:** `x·a + 0.1` is four instructions (x, a, 0.1 and the form); the ring of G5 loads as 12.
- **One rounding per end.** On a cell `[a, b]` the form's ends are the exact numbers `p·a + q` and `p·b + q` (exchanged for a negative `p`; `0·x` is `q` wherever `x` has a value, also on an unbounded cell), and the enclosure is the lower one rounded down and the upper one rounded up. The form keeps the claim of `x`. Where `p` or `q` is not kept exactly (beyond the limit, or an inexact root), the form is computed as before, by a product and a sum of enclosures.

**Operations that read a form** (a plain value counts as the form `1·x + 0`), each decided from the form's exact ends `lo` and `hi`.

- **Ends from the base, claim from the form** (found by the large generated sets, below). The ends come from the base `x` with `p` and `q`. What is true of the form as a function comes from the form's own value, as the evaluator holds it: a form whose enclosure has overflowed is at most `dac` although its base is `com` (`min(a, e·a)` with the slider at the largest double is `a`, `dac`), and `0·|x|` is a constant, differentiable although `|x|` is not. An exact number whose enclosure is unbounded (a typed 10^400) lowers the claim in the same way. So the exact paths follow G4's one rule of propagation, the weakest of the operands' claims and the operation's own, and a shortened tape claims what the full tape claims.

In the table, "as the form's" means the claim of the form's own value:

| Operation | Result | Claim |
| --- | --- | --- |
| floor, ceiling, rounding, sign | the steps of `lo` and of `hi`, exactly | one value: `com`, or `dac` when a jump of the step is at the cell's edge (a whole `lo` for the floor, a whole `hi` for the ceiling, a half at either end for the rounding, a form that is 0 for the sign), and differentiable; two values: `def` |
| absolute value | the form or its opposite where it has one sign; otherwise the interval operation | as the form's; a change of sign loses "differentiable" |
| remainder of the form by an exact `c` | equal quotients ⌊lo/c⌋ = ⌊hi/c⌋ = k: from `lo − k·c` to `hi − k·c`; otherwise the whole tooth, 0 to `c` | one quotient: `com`, or `dac` when an end is a multiple of `c`, and differentiable; otherwise `def` |
| remainder of an exact `c` by the form | where the form has one sign and bounded ends: equal quotients k: between `c − k·lo` and `c − k·hi`; otherwise from 0 to the exact supremum (below) | as above |
| quotient of an exact `c` by the form | where the form has one sign: between `c/lo` and `c/hi` (0 at an unbounded end) | as the form's |
| minimum, maximum with an exact `c` | the form where it wins on the whole cell, `c` where `c` wins, otherwise their hull | as the form's; "differentiable" only where one side wins on the whole cell (a tie at an end counts as winning) |

- **The remainder of `c` by a variable has its true range,** which is tighter than the plan's "not above the divisor's upper end, nor above `c`". A negative divisor is answered as a positive one (`c mod y = −((−c) mod (−y))`). For a divisor in `[lo, hi]` above zero with different quotients at the ends: the remainder is 0 at a jump inside the cell; for `c > 0` it falls between jumps and starts from `c/k` to the right of the jump at `c/k`, so its supremum is the largest jump below `hi`, `c/(⌊c/hi⌋ + 1)`; for `c < 0` it rises between jumps, and with `j = −⌊c/hi⌋` its supremum is the larger of its value at `hi`, `j·hi − |c|`, and the jump `|c|/j`. `mod(10, x)` on `[3.2, 4.9]` is `[0, 10/3]`, not `[0, 4.9]`.
- **Where the exact path does not apply** (an unbounded form under a step, a divisor that reaches zero, an operand that is not kept exactly) the interval operation of G4 answers, as before G8.

**What is not exact, on purpose:**
- **variables** (user, §1): a cell that is a single point is still an interval, and its arithmetic is rounded;
- **π and e** (K2), and the elements of a list of numbers;
- **a value that a decided minimum or maximum makes equal to a typed number on a cell.** `max(x, 0.1) − 0.1` on a cell left of 0.1 is exactly 0; the kernel returns the few doubles around 0, because the maximum's value there is an enclosure of 0.1. Keeping such a value exact would be arithmetic with fractions per cell, which the plan did not have (its exact parts are computed per call). On the corpus this is what remained of G7a's losses (the evidence below). **Built as G9;**
- **two forms compared with each other** (the two sides of the ring are forms of one root). **Built in G9** for two lines of the same value.

**Shortening** (`base/shorten.rs`): an exact part stays as it is, because other instructions read its number. A minimum, a maximum or an absolute value that is decided for a side that is **an exact number or a form keeps that side behind a cap, always** (before G8 a cap stood only where the dropped side claimed less). The instructions after an exact number or a form read through it, to the number or to the form's exact ends; after a minimum they read an enclosure. Without the cap the shortened tape would compute a last digit more tightly than the full one: `0.1 / min(y, 0.1)` above 0.1 would be exactly 1 in the shortened tape and two doubles in the full one. G5's contract holds unchanged: the same enclosure as the full tape, with the same claim on the cell itself. The price: such a shortened tape is not shorter by that instruction (the ring's shortened tape has 10 instructions where the full one has 12). **Replaced in G9:** the full tape now reads a decided value as what it is, so this extra cap is gone and the shortened ring has 9 instructions; the claim caps of G5 stay.

**The boundary** (`rezanova-graph-wasm`): a batch prepares its tape once, at its first box, so the order of refusals is what it was; the limit is the fourteenth export.

**The review by another model** (2026-12-10; rule of §1: leads only). Adopted after checking: the corrected precision bound; the remainder's cases for a negative divisor and for an exact dividend; exact square roots of square fractions; no value for an undefined exact part; the length limit (its example of repeated squaring through a shared value was right, and the plan's "bounded by the text" was wrong); the form as one operation. Dropped or corrected: "the flag is unsound on point cells" (G4 has claimed those since it was built, and the claim is true of the restriction; the meaning is now written down); an example that was a double; two citations that did not say what was claimed. Taken into G10: the benchmark's guards (below).

**Evidence (as run in G8):**
- **operations on a form against the definitions:** 6,000 generated forms in the ordinary run and 150,000 optimized (cells placed where the operations change behaviour, as in G4; exact numbers that are typed decimals, small fractions, long fractions, values a hair from a double). For the form itself, the four steps, the absolute value, the remainder by an exact number, the quotient and the two comparisons, the binary64 result must be the operation's exact range over the form's exact range, rounded once outward, with exactly the claim that is true of it. The range and the claim come from G4's referee, which is written from the definitions and knows nothing of forms;
- **the remainder of an exact number by a form,** whose exact range that referee does not give: every value at sampled divisors (the ends, the jumps, and points next to each jump on both sides) lies in the result, and both ends of the result are reached, by a value or within one part in 2^190; its claim is the referee's;
- **operations on exact numbers alone:** 3,000 pairs against the operations written from their definitions; the limit at its edge (a number of exactly 65,536 bits is kept, one bit more is not; a power is exact exactly when it fits);
- **powers and roots of fractions that are not kept:** on every value of the small formats and on 3,456 fractions that are values of no binary format, against the power formed exactly and placed by a search over the format's values (4 bits and exponents to ±9 in the ordinary run; 5 and 6 bits and exponents to ±40 optimized); powers far outside the range in both directions; roots of every value and fraction, and of a number a hair above a square; in binary64, 1,500 generated powers against the power itself and roots against the referee's own enclosure;
- **named cases through whole tapes:** `mod(x, 0.1)` on both sides of 0.3 and across it; `mod(−0.7, x)` and `mod(10, x)` with their true ranges; `floor(0.1·x + 0.3)` up to 7, just before 7 and from 7; `sign(x − 10^-400)` at 0 and beside it; `max(0.1·x, 0.1)` at the tie; `(x + 0.1) + 0.2`; a difference and a sum of two forms; two sliders; division by an exact zero and every other undefined exact part; `0·(1/a)`, `0·√a`, `0·a^-1`; a value squared 25 times through one register; numbers on both sides of the limit, typed, made at loading and made in a call; the flag's examples of G4;
- **the independent checks of G5 and G7a still decide:** the generated tapes at nine points of each box by the test's own point evaluator (which reads a form as scale · value + shift from the three values), and the corpus's exact point values computed from the MathJSON (3,696 and 3,039, unchanged) against every loaded tape. They are what checks the loader's rewriting;
- **shortening:** the generated tapes of G5 hold the contract as before (the same bits on the cell and inside it; 300 tapes in the ordinary run, 150,000 optimized). They are what found the three rules that the plan did not have: the cap on a kept exact number (ordinary run), and from the large set the cap on a kept form and the claim taken from the form's own value. Each has named cases now;
- **the referee's square root** was put on a grid that holds every double (it was a grid of the fraction's own denominator): the large set met a remainder's supremum within 10^-308 of 8.265625, whose root lies that close below 2.875, and the referee's upper bound had landed a hair above the kernel's correct 2.875. The kernel was right; the test's referee is now exact against any correctly rounded binary64 root;
- **the corpus, TypeScript's reading:** tighter in 15,985 answers (G7a: 15,937), the same in 5,121, wider in the same 6 where TypeScript is wrong; never wider and no decision worse where TypeScript is right (asserted); the kernel alone takes 1,615 exclusions, 2,110 "usable in a proof" and 2,262 "usable with the slope" (G7a: 1,574, 2,036, 2,189);
- **the corpus, the true reading:** tighter 15,879, same 5,059; the kernel is wider although TypeScript encloses the exact result in 39 answers of 9 formulas (G7a: 128 of 30); **it loses no decision on any cell** (asserted; G7a: 78 lost in 7 formulas). One formula loses two decisions at a single point, `mod(max(6.8, x), …)` at x = 0.1: the maximum is the typed 6.8 there, which the kernel carries as two doubles (the lead above). The 39 are π, e and φ (K2), a variable at a single point (X3a), and that same lead (15 answers of one formula, `x / min(0.3, x)^-3`);
- **planted faults:** 79 single faults (34 in the exact operations, 19 in the loader's pass, 10 in the evaluator, 5 in the shortening, 3 in the kernel's primitives, 8 in the powers and roots) each make a test fail on an assertion. The first run, of 72, caught 68; the four survivors showed gaps that are closed (no test subtracted two forms with addends, read two sliders, looked at the claim of an exact part whose enclosure cannot tell whether it has a value, or took the root of a number a hair above a square). Seven were added for the three rules that the large sets found, and all 79 were run again on the final code. One fault, the limit removed inside a call, shows only as a test that does not end;
- **identical bits:** the tape replay and the corpus through the boundary have new digests, pinned natively for both digit sizes and in both WebAssembly builds; **the replays of the rounding and of the intervals are unchanged,** and so are the scripted session's 37 answers (the plan expected the session to change; the ring's forms round to the same doubles).

### G9: exact on the cell (`base`)

**As built (G9, 2026-12-10).** Planned with the user in three rounds on 2026-12-10 (§1); the plan was reviewed by another model and each point checked.

**The cause it removes** (found by G8): the evaluator decided what a value is on a cell and then forgot it. `mod(max(6.8, x), y)` where `x < 6.8`: the maximum is the typed 6.8, but it was carried as two doubles, so the remainder could not tell its tooth. `1 / max(y, 0.001 − y)` where `y < 0`: the maximum is the line `0.001 − y`, but the division read the line's rounded enclosure.

**The published method.** Miné (2006), "Symbolic methods to enhance the precision of numerical abstract domains": expressions are simplified on the fly, with what the analysis has learnt, into affine forms over the program's variables, in a product with the interval domain; sums and differences of forms and products and quotients by a constant are exact (its Theorem 2). G9 is the special case with one variable per form and single exact fractions as coefficients, where "what the analysis has learnt" is what the cell's evaluation has decided. Read in full, with Pion and Fabri (2006/2011) on lazy exact evaluation.

**Identity** (`base/cell.rs`, written once for any interval type). On a cell every single value, a list's element too, carries beside its enclosure and its claim what it is there:

| Identity | Meaning |
| --- | --- |
| a number `c` | the value equals the fraction `c` at every point of the cell |
| a line `p·v + q` | the value equals that, for an earlier value `v` and fractions `p`, `q` |
| a constant | made of numbers alone, so the same at every point, but not kept exactly (an inexact root, a result beyond the length limit) |
| plain | nothing beyond its enclosure |

**Where an identity comes from:**
- from the tape: typed numbers, sliders, exact parts and the loader's forms (G8); the typed numbers of a list and the elements of a range (user: lists too);
- from a decision on the cell, **under the condition that shortening has** (the side that is dropped, or the step itself, is defined on the whole cell):
  - a minimum or maximum one of whose sides wins on the whole cell is that side, as what that side is; where both win, the first operand, as shortening takes it;
  - an absolute value of a value with one sign is the value's line or its opposite;
  - a floor, ceiling, rounding or sign that takes one value is that whole number, also beyond 2^53;
  - a remainder by an exact number on one tooth is the line less `k·c`;
  - `0·v` is the number it is.

**What reads an identity:** every operation of G8, by what the operand is on the cell and not only by what the tape says.
- A line with a number under + − × ÷, and **two lines of the same value under + and −,** give a line; `x − x`, and `|x| + x` left of zero, are the number 0.
- A number with a number gives G8's exact result (powers, roots, remainder and quotient included).
- A step, a sign, an absolute value, a remainder, a quotient and a comparison with a number take exact ends. **A minimum or maximum of two lines of the same value is decided from the exact ends of their difference:** `min(x, 2x)` on `[1, 2]` is `x`, though the enclosures `[1, 2]` and `[2, 4]` touch.
- A product or quotient of two lines of one value is an interval operation, on every path.
- A fraction that would pass the length limit is not made into an identity: the operation falls back to the enclosures.

**Rules that keep every path to the same bits and claims.** The first three were in the plan after the review; the last four were found by the large generated sets, which the ordinary run had passed.

1. **A line's base is never itself a line,** and a plain value `v` counts as the line `1·v + 0`, so two lines of one value are always recognised (Miné §5.3). A decided maximum with a plain winner `w` is the line `1·w + 0`.
2. **Ends from the identity, claim from the values:** the decoration and the flag are the weakest of the operands' claims and the operation's own (G4), so an enclosure that has overflowed still lowers what follows it.
3. **One code for a value made of numbers alone,** whether the loader saw it (an exact part, computed once per call) or a decision made it so on a cell: `prepare` and the walk call the same functions.
4. **A constant whose enclosure is one number is that number.** `sign(√5/√5)` is 1; a shortened tape writes it as the number 1.
5. **Every one-valued step that is defined on the whole cell is its number,** from the exact ends, and where they cannot say (a form without a bound) from the enclosure when it is one number. This is exactly the condition under which shortening writes the step as a number.
6. **A minimum or maximum is decided before anything else,** also among numbers: `max(1/500, min(√(1/500), …))` keeps the 1/500 that wins.
7. **A value known to be a constant has the constant's claim wherever it is kept** (`dac` at least, and differentiable, where it is defined on the whole cell): the constant rule of G5 with the identity as the evidence, applied in `prepare` and in the walk alike.

**Not promoted, on purpose:** a plain value or a line whose enclosure happens to be one number is not made a number. A variable on a single-point cell therefore stays an interval (user, G8); only what is made of numbers alone, and a step, become numbers.

**Shortening** (`base/shorten.rs`). The claim caps of G5 stay: a kept side carries the dropped side's claim, and a decided number the claim recorded on the cell. An identity passes through a cap. G8's extra rule (a kept exact number or form hidden behind a cap also where nothing has to be capped) is gone; the shortened ring has 9 instructions (12 loaded). **The invariant, checked on 150,000 generated tapes:** on its cell a shortened tape gives the full tape's bits and the full tape's claim; on a cell inside, the same bits and a claim that is never stronger.

**Not in G9:** a variable on a single-point cell (X3a); π and e (K2; `π − π` is 0 all the same, as any value less itself); lines in two variables (K3; user); reductions over lists (none in K1).

**The review by another model** (2026-12-10). Adopted after checking: the claim caps must stay (the handoff had described G8's cap wrongly; the mechanism was G5's and stays); an identity born from a decision needs the same condition as shortening; a plain winner is a line of itself, and two lines of one value add and subtract on the cell; its literature pointer (Miné 2006, read in full). Its remaining points concern G10.

**Evidence (as run in G9):**
- **the corpus, the true reading: no decision is lost anywhere** (G8: two, at one point; G7a: 78). The kernel is wider although TypeScript encloses the exact result in 23 answers of 7 formulas (G8: 39 of 9): 21 are π, e and φ (K2) and 2 are a variable at a single point (X3a). The 16 answers of G8's lead are gone. Tighter 15,900, the same 5,054;
- **the corpus, TypeScript's reading:** never wider and no decision worse where TypeScript is right (asserted); tighter 15,988, the same 5,118, wider in the same 6 where TypeScript is wrong; the kernel alone takes 1,628 exclusions, 2,126 "usable in a proof" and 2,616 "usable with the slope" (G8: 1,615, 2,110, 2,262). Of the 354 new slope proofs about 338 come from comparing two lines of one value exactly, measured by switching that rule off;
- **generated tapes** (300 in the ordinary run, 150,000 optimized, both digit sizes): every enclosure contains the exact referee's and claims no more; every enclosure holds the value at nine points, computed by the test's own point evaluator; **new: the claims of the deciding instructions are checked at those points from the definitions** (a minimum, maximum or absolute value claimed differentiable never has its sides change places; a step claimed continuous takes one value); a shortened tape gives the full tape's bits and claim on its cell, and the same bits with a claim never stronger on cells inside;
- **named cases through whole tapes** (`tests/exact_cell.rs`): each source of an identity; the review's three counterexamples; the four rules the large sets found; lists (typed numbers, ranges, a list built from values, an indexed element); what must not become exact (a variable at a point, `x/x`, π);
- **G8's tests** hold unchanged (operations on a form against the definitions, powers and roots, the limit);
- **planted faults:** 36 single faults (27 in the identities and their operations, 7 in the walk, 2 in the exact helpers) each make a test fail on an assertion. The first run caught 33; the three survivors showed gaps in the new tests, now closed (a number born on the cell less a line; a difference of two lines born on the cell, each with an addend; a list whose element was decided). **One guard has no fault because none can show:** the condition "defined on the whole cell" on an identity born from a decision changes no bit and no claim (a partly defined value is `trv` whatever it is); it is kept because it makes the identity's meaning literal;
- **identical bits:** the tape replay and the corpus through the boundary have new digests, pinned natively for both digit sizes and in both WebAssembly builds; **the replays of the rounding and of the intervals are unchanged,** and so are the scripted session's 37 answers. The product module has 14 exports; its plain build is 340,506 bytes and its SIMD build 338,725 (corrected in G10: the two figures were recorded the other way round; G8's figures, 318,351 and 318,716, were recorded the same way and are not checked again).

**Speed is not measured here** (G10). The walk now keeps an identity per value and clones a fraction where it reads one; the tape replay of the boundary's tests takes about 6.5 s where it took 3.9 s.

### G10: the fast paths and first figures (named G7b, "the benchmark", until 2026-12-10)

**As built (G10, 2026-12-11).** Planned with the user in two rounds on 2026-12-10 and 2026-12-11 (§1). The long run, the browsers and the limits' final values are K6's. **G10 changes no result:** every pinned digest is the one G9 pinned.

**Why:** G8 and G9 made the kernel exact and slower. Every `a·x + b` was computed with big-integer fractions at each end of each cell, also for doubles like `0.5·x + 2`; the walk copied a fraction wherever it read one and asked the allocator for memory at every instruction; whole powers beyond the short ones went through big integers. After G9 the kernel took 2 to 6 times the time it took before G8 on everything but the powers.

**The principle of every fast path:** it answers exactly or not at all. Where it does not answer, the code of G8 and G9 answers, with fractions of any length. So both ways give the same bits, and a fast path is where time is saved, never where a result is decided differently.

**1. An exact sum of products, rounded once** (`kernel/round/sum.rs`, written once for any format). `r₁·a₁ + … + rₙ·aₙ` for short fractions `rᵢ` (numerator and denominator within 64 bits each) and values `aᵢ` of the format is written exactly as one whole number of at most 128 bits times a power of two over one whole number of at most 64 bits, and rounded down and up by one division and the remainder's being zero or not. The line `p·a + q` at an end of a cell is the case of two products; a form in several variables (K3) is the same code with more of them (up to four). A fraction divided by such a sum is rounded the same way, for a number divided by a line. The division is the schoolbook one on 32-bit digits (Knuth's Algorithm D for a divisor of two digits), which needs only the 64-bit division that WebAssembly has. What does not fit (a part of a fraction above 64 bits, magnitudes too far apart to align in 128 bits, a value that is not finite) is not answered.

**2. The tightest enclosures of a form's two ends** (`Enclosure::tight_ends`, `base/interval.rs`). The interval interface gains one question: for the form `p·x + q` over an enclosure `x`, the tightest enclosure of the form's exact lower end and of its exact upper end, each as an enclosure of that one number. The interface answers it by default from the exact ends (fractions); the binary64 intervals answer it by piece 1. A line's value is then the span of the two.

**3. Decisions from enclosures first, from fractions where those do not tell** (`base/exact.rs`, written once for any interval type). Each conclusion follows from containment and from the enclosure's being the tightest (a number that is a value of the type is enclosed by itself alone; zero and the whole numbers that enclosures show are such values):
- **a step** (floor, ceiling, rounding, sign): the step of an end's enclosure that is one whole number is the step of the end; the end is a whole number exactly when its enclosure is that one number, and it can be a half only when its enclosure is one number;
- **a comparison** of an end with a typed number `c`: two enclosures that lie apart order the numbers. Where they do not (the end is `c` itself, or next to it, and `c` is no double), the same end of the form less `c` is asked against zero;
- **a number divided by a form:** the form's sign from its ends against zero, then the two quotients from piece 1, ordered by the sign of the number;
- **a remainder by a typed number:** the interval type proposes the tooth from its ordinary arithmetic (for binary64, the quotient of two doubles rounded down). The line on that tooth, `p·x + q − k·c`, is the remainder there, and the enclosures of its two ends say whether the guess holds, whether the cell lies on one tooth, and what the remainder's ends are: one exact rounding gives all three. A guess one tooth off is seen by the same check and corrected; an end exactly on a tooth's edge is decided by the next tooth's line against zero. **Nothing is taken from the guess itself:** two planted faults that make every guess wrong change no result.

Where an enclosure does not decide (it holds a whole number without being one), or is not to be had, the question goes to the fractions as in G8 and G9.

**4. What a value already says** (`base/cell.rs`). The value of a line is the tightest enclosure of the line's exact ends, and the value of a number the tightest enclosure of the number: every operation makes them so, and this is now a stated rule of the module. So the opposite of a line is the opposite of its value, and the sign of a line on the cell (for an absolute value) is read from its value; neither computes the ends again. A remainder and a comparison take the enclosure of the number they are given, not a new rounding of it.

**5. Whole powers** (`kernel/round/power.rs`). For a power that is not a value of the format, the first round keeps both ends of the enclosure in one machine word (64 bits); where the two ends round to neighbours, those are the bounds. Otherwise the rounds with big integers go on as before, so every input is answered as before. For a negative power the reciprocal is taken in the same words.

**6. The walk and the call** (`base/evaluate.rs`, `rezanova-graph-wasm/src/store.rs`):
- **Fixed once per call, not once per cell:** lists of typed numbers, ranges, a list's length, a position in a list and the numbers that shortening wrote, beside G8's exact parts. A list's length depends on no cell.
- **Kept from call to call:** what the parameter values fix of a tape stays with the tape and serves the next call with the same values (a view that moves under still sliders; the calls on the cells of one frame). It is dropped with the tape or replaced when the values change.
- **Memory used again:** one working memory per instance serves every cell of a call and every call; the walk borrows the numbers it reads and asks the allocator for nothing per instruction. Between calls it holds no value (a list's elements are dropped when the call ends).

**7. Short fractions in machine arithmetic** (`base/rational/`). The sum and the product of two fractions whose parts fit 63 bits are computed with machine numbers by the same steps as for long ones (Knuth 4.5.1, with the greatest common divisor by Stein's binary algorithm), and a double is read into a short fraction at once. A result that does not fit goes the long way.

**Departures from the plan** (reported to the user with the results):
- **The division by a reciprocal computed once per call (Möller and Granlund 2011) is not built.** Measured natively, the two divisions of a line's ends are about 14 ns of the line's 50 ns; a reciprocal kept per call would need a plan per instruction in the prepared tape and could save at most that, and lines already take about half the time they took before G8. The multiply-only quotient of Granlund and Montgomery (1994) is therefore not used either, and was not read.
- **The cascade has two stages and a checked guess, not three stages.** The plan's middle stage (fixed-size exact arithmetic comparing `N` with `k·D` without dividing) is not a stage of its own: the fixed-size exact arithmetic is inside the enclosures of the first stage, and on the short run's workloads no line and no decision went to the fractions at all (the [report](k1-g10-short-run.md), §6).
- **The float-only route for doubles is not built:** the whole-number route is not the slower one.
- **Added beyond the plan:** pieces 4, 6 (kept from call to call) and 7, each found by measuring where the time went.

**Not on a fast path, by fractions as before:** a remainder of a number by a form (`mod(3, x)`); the difference of two lines of one value, which is formed with fractions before the enclosures decide; a fraction with a part above 64 bits; a cell with an unbounded end. Each is the same result, slower.

**Evidence (as run in G10):**
- **no result changed:** the pinned digests of the rounding, the intervals, the tapes and the corpus, and the session's 37 answers, hold natively for both digit sizes and in both WebAssembly builds; a replay of three million rounds of each kind gives the same three digests on G9's commit and on this code (and takes 50 s where it took 138 s);
- **the fast route against fractions alone:** an interval type without the fast paths (`tests/support/by_fractions.rs`) evaluates every generated tape beside the kernel's: the same bits and the same claims at every instruction, the same notes (300 tapes in the ordinary run, 150,000 optimized, both digit sizes);
- **the sum of products against the exact rationals** (`tests/fast_paths.rs`): every value of the formats with 4, 5 and 6 significand bits in a line with every pair of 30 fractions, alone and under a fraction (about 35 million comparisons with the kinds exact, inexact, next to zero, overflow and "does not fit" all met); 600,000 generated doubles with generated fractions; sums of three products; the ends that the binary64 intervals give at once against the exact ends rounded, on 600,000 cells; named cases at the edges of the fixed size and of the format;
- **whole powers:** every value of the small formats to whole powers, and the generated powers of doubles against the exact rationals, as in G3;
- **the usual cases stay on the fast paths** (`the_usual_cases_are_answered_without_fractions`): 14 formulas on 512 cells each read no exact end. No result shows a fast path that has stopped answering; this count does. It found two usual cases that still went to the fractions (a cell's edge exactly on a tooth of `mod(x, 0.1)`; `0.1·x` against 0.3 at `x = 3`), both now decided by enclosures;
- **a workspace used again** gives what a new one gives, on every generated tape and on a tape with notes;
- **planted faults:** 99 single faults in the new code (rounding 27, the interval side 6, decisions 33, the cell 10, the walk 11, fractions 9, the store 3). **97 make a test fail on an assertion.** The first run caught 85 of the 94 then planted; four survivors showed gaps in the tests, now closed (a product too long for the fixed size; two numbers between the same two doubles; the length of the sum of two lists; notes left in memory that is used again), two became visible through the counting test, and the logic of two files changed afterwards and their faults were planted again. **Two change no result and no test can see them:** both are in the first round of a whole power (a lower end that is too low; the ends of a reciprocal not exchanged), and in both the round then fails to find neighbours, or finds the right ones, and the long rounds answer. Two more are wrong guesses of a remainder's tooth, planted to show that the tests still pass;
- **the product module** has 14 exports; the plain build is 355,020 bytes and the SIMD build 353,704 (after G9: 340,506 and 338,725).

**The short run** (the [report](k1-g10-short-run.md); Node 24, the plain build, five fresh processes per state, nanoseconds per cell):
- **as one batch per call,** which is how the app will call the kernel, 18 of 21 workloads are at or below the level before G8: the implicit curves take 299 ns on the round view (313 before G8, 834 after G9) and 350 on the panned view (693, 1,437); a line with typed decimals 177 to 180 (305, 756 to 967); `x^7` on edges that are not round 193 (1,029, 1,097);
- **the user's bar is missed on one of them:** `mod(x, 0.1)` on round edges takes 254 ns against 236 before G8 (8%; 1,166 after G9), and the ranges of the two do not meet. On edges that are not round (246 against 234) and on the explicit curves at points (175 against 166) the kernel is 5% above with ranges that overlap;
- **as one call per cell,** the worst case for what a call costs, 10 of 17 rows are at or below the level before G8, four are 2% to 8% above with ranges that do not meet, and three are above with ranges that overlap;
- **beside today's TypeScript evaluator,** which is not a bar: less time per cell on the implicit curves (about a third), the explicit curves, the sliders, the lines and the powers; more on `mod(x, 0.1)` and on `floor(0.1·x + 0.3)`.

**Moved to K6:** the long run by the method of Barrett et al. (2017) with its guards (the top compiler tier shown per engine; a pool of fast cores; a cross-origin isolated page; a visible window; marshaling timed apart), Chromium and WebKit, the final values of the three limits, the SPIKE1 row's text. **Leads for K6 from this gate:** a reciprocal kept per call for the division by a line's denominator; the memory that a tape keeps between calls (what the parameter values fixed of it), which for a range of the largest length is about 2 MB and belongs to the decision on the limits.

## 4. The corpus

As built in G7a (`tools/graph-kernel/corpus.ts`):

- **From the repository, by script:** each row of the examples gallery (`src/app/graphing/graph-examples.ts`) through the app's own classifier; the baseline workload documents; and in Graphing's tests every string that has a relation sign, a LaTeX command or a power, is not a sentence, and that the classifier accepts, and every MathJSON literal written as an array. For a relation with two sides the difference is added, as the implicit sampler forms it. A formula with an operator of a later part is kept as a refusal case. A formula that TypeScript compiles and the writer cannot write stops the tool: nothing is set aside quietly.
- **Generated:** 400 expressions over K1's operators from one seed, with numbers weighted toward the edges of the range (the largest and the smallest doubles, 10^±300, a whole number beyond 2^53 that is not a double) and π and e.
- **Named:** every operator of K1 at least once, each kind of exponent, and the formulas that the results report explains.
- **Lists:** five tapes written for K1, since today's engine has none; they have no TypeScript side (containment in G5's tests, identical bytes here).
- **Boxes, fixed in the file:** the standard view and a panned view with edges that are not round, each whole and as four cells at three depths (at the middle, beside it, inside, at a corner); six point boxes; and for a gallery example its own view in the same way. A formula without a variable has one box. A formula with parameters is evaluated for three values of them (1, 0.3, −2.5).

## 5. Crate and tooling

- **Modules and allowed imports at K1:**

  | Module | May import |
  | --- | --- |
  | `base` (rationals, the interval interface, the tape, the JSON reader, the evaluator, shortening, exact numbers inside operations) | nothing of `kernel` or `exact` |
  | `kernel` (binary64 rounding, intervals, decorations, the interface's binary64 side) | `base` |
  | `exact` (empty until X1) | `base` |

  An edge between `kernel` and `exact` is added only by the specification of the part that needs it. (`base/exact.rs` of G8 is a file of `base`; the module `exact` is the algebraic tier's and is still empty.)
- **The check** is a small tool that reads the `use` paths of the crate's files; it runs in `npm run test:rust-core`.
- **Rules:** no outside crates; ordered maps only; no wall-clock limits; walks of user data by explicit stacks, tested against exported constants; files within 1,300 code lines (1,500 for tests).
- **New TypeScript** is limited to the harness, the tape writer for the harness and the benchmark, all in `tools/` (G7a: `tools/graph-kernel/`). The TypeScript kernel is not changed. The `rust-core` CI job installs no npm packages, so the check that runs TypeScript (`npm run test:graph-kernel-corpus`) is a gate of `ci-linux`; everything in Rust and the WebAssembly replays stay in `rust-core`.

## 6. Exit criteria

1. G1–G6 pass their evidence natively, on both digit sizes, and in both WebAssembly builds.
2. **Tightness:** every bound of a basic operation equals the exact directed rounding.
3. **Containment:** every enclosure on the corpus and the generated expressions contains the referee's value.
4. **Parity:** on TypeScript's reading of the corpus, never wider than TypeScript and no decision worse, wherever TypeScript's answer encloses the exact result (G7a: holds, asserted). On the true reading every difference is sorted by the referee and listed; since G8 no decision is lost there on any cell (asserted), and since G9 none at all.
5. The fast paths of G10 meet the user's bar on the short run (not slower than before G8 on any workload), and the short run's figures are in a report that the user has seen before G10's commit. As measured: met as one batch per call on 18 of 21 workloads and missed on one (`mod(x, 0.1)` on round edges, 8%), with two more 5% above inside the spread; as one call per cell four rows are 2% to 8% above. **The user accepted the miss on 2026-12-11.** The long run by the published method is K6's (user, 2026-12-10).
6. The memory records are complete, and a manual verification checklist is written (`.memory/PROTOCOL.md`).

## 7. Risks

- **Speed is known from a short run only** (G10, one machine, Node; the [report](k1-g10-short-run.md)). Exact rounding costs several operations per basic operation (G3's measurement: about 7 to 9 nanoseconds more per product or quotient). Since G10 a whole power beyond the short ones is found in machine words in nearly every case and goes through big integers only where its first enclosure does not decide. A slow case is recorded and investigated; it does not block K1, because the app does not use the kernel before K6, whose long run is the measurement that counts.
- **The edges of the range** are where a wrong bound would hide. G3 has no separate path there: the whole-number comparison is the same for every input, and every input of the small formats is tried, overflow, underflow and subnormals included.
- **Speed of the intervals, measured once in G4** (not tuned; with the making of the boxes, about 6 to 8 ns): a sum about 22 ns natively and 26 ns in WebAssembly, a product 30 and 35 (49 and 64 when both intervals contain zero), a quotient 31 and 36, a square root 29 and 34, a remainder 47 and 54, a cube of a full double 375 and 553 (two big-integer powers). G10 is the gate for speed.
- **A whole power's enclosure has no proved size.** The loop of G3 ends for every input, but how many bits it needs for a result very close to a double is not bounded by a proof, and there is no limit on its work (standing rule). The first enclosure fails only for a result within about 2^-83 of a double.
- **The list design precedes the input layer's list syntax.** A detail may need a version 2 of the tape contract; the tape is never stored, so that costs code only.
- **The batch interface may change after E0.** It is the last gate but one for that reason.
- **Our own JSON reader** is new code in a proof kernel. It accepts only the contract's shape and refuses everything else.
- **A typed number that is not a double cost decisions near a jump** (G7a's finding on the true reading): `mod(x, 0.1)` on a cell whose edge lies within one last digit of a multiple of 0.1, and a step on a typed whole number beyond 2^53. G8 removed the cause for numbers and sliders. What stays is listed in G8 ("not exact, on purpose"): π and e until K2, variables at a single point until X3a.
- **Every `a·x + b` was slower from G8 until G10.** A form was computed with big-integer fractions at each end of each cell, also when its numbers are doubles such as 0.5 and 2. G10 built the fast path with the same bits; a line now takes about half the time it took before G8.
- **A fast path that stops answering changes no result** (G10): the fractions answer in its place, only slower. The pinned digests cannot show it. One test counts how often the usual cases go to the fractions, and K6's long run measures the rest.
- **A tape keeps what the last call's parameter values fixed of it** (G10), until they change or the tape is released: for a range of the largest length about 2 MB. The instance's limits are set at K6 with this in view.
- **The exact-number limit is chosen, not derived** (65,536 bits). It decides only where exactness stops, never whether an answer is given. G10 reports the cost per bit; the final value is the user's.
- **The loader rewrites the tape** (G8's forms). That is new logic in a proof kernel. Each rewrite is an identity of real arithmetic, and every written tape of the corpus is checked against exact point values computed from the formula's MathJSON by code that knows nothing of the loader (G7a).
- **The corpus's TypeScript side is a recording.** It is checked against today's evaluator on every run of `ci-linux`; when K6 takes TypeScript's kernel out of production, the recording stays as the referee's file and the check goes with the code it runs.
- **The strings taken from tests are chosen by a filter** (a relation sign, a LaTeX command or a power; not a sentence), then by the app's classifier. A formula the filter misses is missing from the corpus, not wrong in it; the gallery, the baseline documents and the named cases do not pass through the filter.
- **Linking the standard library** would let a platform function such as `sin` compile, and those differ between machines. The float-method check of G1 is what prevents it, so it is tested with planted violations.

## 8. Open

1. **The batch interface** (G6): completed on 2026-12-09 (the frame interface above). Still open within it, for K6: whether one shortening can serve a range of a parameter's values. G10's short run shows what it costs today: in a sweep of a slider, making a shortened tape for every cell at every value takes 497 ns per cell against 198 without.
2. **The list length limit.** A document limit, like today's limits on items and symbols, not a work limit. 10,000 for now (the user, 2026-12-09; Desmos's limit by its community wiki, not by an official page). The final value is the user's after K6's long run (user, 2026-12-11).
3. **The bar for parity on generated expressions:** settled in G7a. They are part of the corpus and held to the same bar as every other formula, in both readings.
4. **Exact typed numbers inside operations:** settled and built in G8. Open after it: the final value of the length limit (the user's, after K6's long run), and the lead of G8 on values that a decided minimum or maximum makes equal to a typed number.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live
