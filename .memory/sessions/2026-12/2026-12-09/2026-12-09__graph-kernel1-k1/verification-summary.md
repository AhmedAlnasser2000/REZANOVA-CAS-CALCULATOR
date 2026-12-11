# Verification summary — GRAPH-KERNEL1 K1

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

## The colour fix (K1a, first commit)

| Check | Result |
| --- | --- |
| `npm run test:colour-literals` | passes: 741 colours and 74 gradients, shadows or blurs in 29 of 1,205 files |
| The new stylesheet with its ten variables put back | equals the old file byte for byte |
| `npx stylelint src/styles/app/graphing.css`, `npm run lint`, Graphing's UI tests (51) | pass |
| In a browser | not looked at |

## G1 (`backend`): crates and wiring

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | passes |
| clippy on `rezanova-graph` and `rezanova-graph-wasm`: 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, all with `-D warnings` | pass |
| `cargo test` on both crates, 64-bit and 32-bit digits | pass (one test: the boundary reports the kernel's version) |
| Release build of `rezanova_graph_wasm.wasm`, plain and SIMD | both build |
| `node --test tools/graph-kernel-rules.test.mjs` | 12 pass |
| `node --test tools/rust-core-policy.test.mjs`, `node tools/rust-core-policy.mjs` | 7 pass; the policy holds for 13 crates |
| `node tools/graph-kernel-modules.mjs` | passes |
| Planted violations in the real crates, one at a time (`.task_tmp/graph-k1/mutations/g1-planted.py`) | 13 planted, each caught by its check: `sin` as a method and as a path, on the native and the WebAssembly target, and in the boundary crate; `mul_add`; `powi`; `round`; `max`; `algebraic_add`; `f32::sin`; a `std::` path inline and in a `use`; `kernel` importing `exact`. The five allowed operations pass on both targets, and the clean tree passes |
| How the method list was derived | the 81 method names of `f64` from the documentation of Rust 1.100.1; `f64::NAME` and `f32::NAME` compiled on the pinned toolchain with and without the standard library; 37 compile only with it |
| The complete `npm run test:rust-core` | not run locally (it holds the other sessions' suites; about 48 minutes in CI); the pull request's CI runs it |

## G2 (`backend`): exact rationals

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph -p rezanova-graph-wasm`, 64-bit and 32-bit digits | 22 tests pass on each (10 arithmetic, 5 text, 6 doubles, 1 boundary); 3 large sets ignored there |
| `cargo test --release -p rezanova-graph -- --include-ignored`, 64-bit and 32-bit digits | 24 pass on each: 150,000 generated cases for each of the field laws, the order, the whole parts and the powers (5.7 s); 150,000 conversions and 150,000 comparisons with the platform (1.0 s); 30,000 decimal texts (0.1 s) |
| Field laws | commutative, associative, distributive, identities, inverses; every result in lowest terms with a positive denominator; the sum and the product equal their plain definitions |
| Conversion to a double, checked by decoding the result's bits | down ≤ value ≤ up exactly; up is the next double after down unless the value is itself a double; to nearest is the nearer of the two, a tie going to the even one; overflow, the subnormals, values below the smallest subnormal and the sign of a zero result on fixed cases |
| Against the platform (not our code) | the rationals rounded to nearest give the bits of the platform's `a + b`, `a * b` and `a / b` on generated doubles, and of Rust's reading of generated decimal text |
| Decimal text | 29 kinds of text that is not a decimal number are refused with the byte index; the limit is read from the exported constant; the expansion of the double next to 0.1 (55 places) and of the smallest subnormal (1,074 places, checked against 5^1074 computed outside the crate) |
| Planted faults, one at a time (`.task_tmp/graph-k1/mutations/g2-mutations.py`) | 44 planted, each caught; one of them (an endless expansion written) is caught by the test never returning, because the planted line removes a loop's exit |
| The first planted-fault run | hung: a failed comparison printed numbers of 100,000 digits. The test now names the case instead of printing the values. The same run found the two redundant shortcuts, now removed |
| clippy on both crates: 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, all with `-D warnings`; `cargo fmt --all --check` | pass |
| The policy (float rule), the module rule, their 19 tests | pass |
| Identical bits natively and in WebAssembly | not checked in G2: the WebAssembly digit size is tested natively (32-bit digits), as for the other crates; a comparison inside a WebAssembly module starts with G3 |

## G3 (`backend`): exact directed rounding

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph -p rezanova-graph-wasm`, 64-bit and 32-bit digits | 35 tests pass on each: 21 of G2, 7 on doubles, 4 on the small formats (every pair of the 4-bit and of the 5-bit format), 1 boundary, 2 for the replay's digest; 7 large sets ignored there |
| `cargo test --release -p rezanova-graph -- --include-ignored`, 64-bit and 32-bit digits | 39 pass on each: every pair of the 6-bit format (3,936,256 pairs, six operations each) and the powers of the 5-bit and 6-bit formats in 1.3 s; 1,500,000 generated pairs and 75,000 rounds of powers on doubles in 10.5 s (13.0 s with 32-bit digits) |
| The small formats' expected bounds | found from the definition by a search over the format's values, in whole numbers; they share no code with the rounding code |
| On doubles | both bounds equal the exact rational rounded once down and once up by G2's `to_f64`; the square root by squaring both bounds exactly |
| The kinds of result reached by the generated operands | counted, and the test fails if one is missing: exact, inexact, next to zero, subnormal, overflow, for the products and the quotients; exact, inexact, overflow for the sums |
| Six huge powers (exponents up to 2^62) | equal bounds computed apart with Python's 120-digit decimal arithmetic, each result at least 10^-4 of the gap from both bounds |
| The first enclosure's size | the same results from one bit, on the small formats and on doubles |
| The platform | subnormals are on, ties go to even, the square root of 2 has the correctly rounded bits, the four whole-number operations are exact on fixed cases and against the rationals on generated ones |
| Planted faults, one at a time (`.task_tmp/graph-k1/mutations/g3-mutations.py`) | 48 planted, each caught by the short tests. The first run caught 45; one of the three left showed a gap in the tests (closed), and two were not faults (documented in the script) |
| Identical bits | the replay of 200,000 rounds gives `6011a73f6869dad0` natively with 64-bit and 32-bit digits and in the plain and SIMD WebAssembly modules (`tools/graph-kernel-parity.mjs`) |
| The product module | 344 bytes (353 with SIMD), no imports, exports `rg_version` only |
| clippy on both crates with `-D warnings`: 64-bit digits, 32-bit digits, the `harness` feature, `wasm32`, `wasm32` with the feature, `wasm32` with SIMD; `cargo fmt --all --check` | pass |
| The policy (float rule), the module rule, their 19 tests | pass |
| Native machine code of the five float operations and of `%` | read on Rust 1.100.1, Linux x86-64: `sqrtsd` for the root; the others jump to `floor`, `ceil`, `trunc`, `rint` and `fmod` defined inside the binary |
| Speed of the finished code | measured once (`g3-results.md`); not tuned |
| The complete `npm run test:rust-core` | not run locally (it holds the other sessions' suites); the steps that touch Graphing were run one by one, and the pull request's CI runs all of it |

## G4 (`backend`): intervals and decorations

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph -p rezanova-graph-wasm`, 64-bit and 32-bit digits | 43 tests pass on each: 21 of G2, 11 of G3, 7 of G4 (2 on doubles, 2 on the working group's cases, 3 on small formats), 1 boundary, 3 for the two replays' digests; 10 large sets ignored there |
| `cargo test --release -p rezanova-graph -- --include-ignored`, 64-bit and 32-bit digits | 49 pass on each; G4's part: every pair and every interval of the small formats in 29 s (30 s with 32-bit digits), the generated boxes on doubles in 6.6 s (7.9 s) |
| Every pair of intervals of a format with 19 values (ordinary run) and with 47 values (optimized: 1,498,176 pairs, seven operations each) | every result is the tightest interval, with the decoration and the flag the definitions give |
| Every interval of formats with 3 bits (ordinary run) and of a 4-bit format with the full exponent range (optimized, about 493,000 intervals) | the same, for the one-input operations and the whole powers |
| The referee | exact ranges from the definitions in rationals: corners for the monotone operations, the two sides of zero apart for the quotient and the negative powers; squaring for the square root; no sign cases and no rounding until the end |
| Generated boxes on doubles | 500 rounds in the ordinary run, 50,000 optimized (6.5 s), against the same referee |
| The remainder by an interval of divisors | contains the exact remainder at 81 points of each box; stays between zero and the divisor; decoration and flag exact, weaker only where a corner quotient is 2^P or more |
| The working group's cases (ITF1788, Apache-2.0) | 985 of 985 hold, 120 with decorations; counts per operation pinned and counted apart by a text search |
| Planted faults, one at a time (`.task_tmp/graph-k1/mutations/g4-mutations.py`) | 63 planted, each caught by the short tests |
| Identical bits | interval replay, 60,000 rounds: `eb28b4ed2db3de90` natively (both digit sizes) and in both WebAssembly builds; the rounding replay still gives `6011a73f6869dad0` |
| The product module | 344 bytes (353 with SIMD), no imports, exports `rg_version` only |
| clippy on both crates with `-D warnings`: 64-bit digits, 32-bit digits, the `harness` feature, `wasm32`, `wasm32` with the feature, `wasm32` with SIMD; `cargo fmt --all --check` | pass. clippy asked for the four operations of arithmetic and the opposite to be the standard operators, which they now are (`x + y`, `-x`) |
| The policy (it accepts the Apache-2.0 test file), the module rule, their 19 tests | pass |
| G3's planted faults on the code as G4 leaves it | 48 planted, each caught |
| The complete `npm run test:rust-core` | not run locally; its Graphing steps were run one by one, and the pull request's CI runs all of it |

## G5 (`backend`): the tape, the evaluator, lists and shortening

| Check | Result |
| --- | --- |
| The reader | every kind of JSON value; 22 texts that are not JSON, each refused at the right byte; nesting bounded by the exported constant; a million open brackets refused at once |
| The loader | every reason once, limits read from the exported constants; the ring merges from 17 written instructions to 11; a difference is not merged across its order; what the result does not need is dropped |
| Generated tapes against the exact referee | 300 tapes in the ordinary run, 150,000 optimized: every instruction, four boxes each |
| Against the meaning at points | the same tapes at nine points of each box, by code that shares nothing with the evaluator |
| Shortening | same enclosure, decoration and flag on its own cell; same enclosure and a claim never stronger on three cells inside; contains the referee; named cases for every rule |
| Lists | against the referee; exact element counts; the limit at exactly 10,000 |
| Planted faults, one at a time (`.task_tmp/graph-k1/mutations/g5-mutations.py`) | 47 planted, each caught. The first run caught 40 of 48: six showed gaps in the tests (closed), one was not a fault (documented in the script), one did not compile (corrected) |
| Identical bits | tape replay, 20,000 rounds: `d1bbe9d1bba1fbaa` natively (both digit sizes) and in both WebAssembly builds; the other two digests unchanged |
| `cargo test -p rezanova-graph -p rezanova-graph-wasm`, 64-bit and 32-bit digits | 57 tests pass on each (G5 adds 6 for the reader and the loader, 7 for the evaluator, 1 for the tape replay's digest); 11 large sets ignored there |
| `cargo test --release -p rezanova-graph -- --include-ignored`, 64-bit and 32-bit digits | 63 pass on each; G5's large set (150,000 tapes, 600,000 evaluations, 413,863 of them giving a shorter tape) in 16 s (17 s with 32-bit digits) |
| clippy on both crates with `-D warnings` in six configurations; `cargo fmt --all --check`; the policy, the module rule and their 19 tests; every static validator of `ci-linux`; `npm run lint` | pass (lint: no error; one warning in a file this gate does not touch) |
| The corpus from the repository's formulas | not built: it needs the TypeScript tape writer of G7's harness |
| The complete `npm run test:rust-core` | not run locally; its Graphing steps were run one by one, and the pull request's CI runs all of it |

## G6 (`backend`): the WebAssembly boundary

| Check | Result |
| --- | --- |
| Native tests of the store (`tests/boundary.rs`) | 7 pass: a frame's answers; shortened tapes on request and only where valid; every refusal with status and reason, the store unchanged after each; the full store; a long-lived instance against a fresh one; two instances interleaved; lists and notes |
| The scripted session (`tests/session.txt`, 37 calls) | natively: every status and output digest equals the pinned lines |
| The same session through the real exports | plain and SIMD WebAssembly: equal to the same lines (`tools/graph-kernel-parity.mjs --product`) |
| The product module | no imports; exactly 13 exports; 260,448 bytes (263,511 with SIMD) |
| Planted faults, one at a time (`.task_tmp/graph-k1/mutations/g6-mutations.py`) | 24 planted, each caught; the first run caught 22 and showed two gaps in the tests, closed |
| The three digests of G3, G4 and G5 | unchanged, natively and in both WebAssembly builds |
| The complete `npm run test:rust-core` | not run locally; its Graphing steps were run one by one |

## G7a (`backend`, tools): the corpus and parity with today's evaluator

| Check | Result |
| --- | --- |
| `npm run test:graph-kernel-corpus` (the corpus file is what the tool writes) | passes: 623 formulas, 521 evaluated, 102 refusals, 21,112 recorded answers |
| `cargo test -p rezanova-graph --test corpus`, 64-bit and 32-bit digits, unoptimized and optimized | 3 pass: the strict bar on TypeScript's reading; the pinned sorting; the constants of the true reading |
| Containment, every instruction of every tape on every box, both readings | holds (asserted while the corpus runs) |
| Exact point values from the MathJSON itself against the tapes | 3,696 (TypeScript's reading) and 3,039 (true reading) reproduced |
| `cargo test -p rezanova-graph --test evaluator`: the constant rule's named cases | pass (9 tests in the file, one of them ignored unoptimized) |
| `cargo test` on both crates, 64-bit and 32-bit digits | 70 pass, 11 ignored unoptimized, each |
| `cargo test --release -p rezanova-graph -- --include-ignored`, both digit sizes | pass |
| `cargo fmt --all --check`; clippy on both crates for 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, `-D warnings` | pass |
| Product module, plain and SIMD: no imports, 13 exports, the session of 37 calls, **the corpus of 3,987 calls** | identical bytes to the native run |
| Harness module, plain and SIMD: the three replays | rounding `6011a73f6869dad0` and intervals `eb28b4ed2db3de90` unchanged; tapes `2dd3949f41b8e518`, pinned again for the constant rule |
| The scripted session | 2 of its 37 answers changed with the constant rule (a point box where a root is 0), pinned again |
| Planted faults (`.task_tmp/graph-k1/mutations/g7a-mutations.py <repository>`) | 31 of 31 caught on an assertion (first run 26; see `g7a-results.md`) |
| `npx eslint tools/graph-kernel`; a type check of the three new files with the tools' settings | clean |
| Static gates of `ci-linux`: memory protocol, Codex workflow, CI gate alignment (18 static gates), seam selector, printer migration, MathJSON coverage, clipboard contract, app identity, surface protocol, OOE boundaries, compartments, file sizes, colour literals, the corpus, math-field placeholders, canary registry, runtime probes, desktop Rust tests | pass |
| `npm run lint`; `git diff --check` | pass; clean |
| The complete `npm run test:rust-core`, the unit and UI suites, the browser tests | not run locally (the other sessions' suites); the pull request's CI runs them |
| In a browser | nothing to look at: the app does not use the kernel before K6 |

## G8 (`backend`): exact typed numbers inside operations

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph --test exact_forms` (new): operations on a form against the definitions of G4's referee (6,000 forms); the remainder of a number by a form at sampled divisors; operations on exact numbers; the limit at its edge; powers and roots of fractions on the small formats and in binary64; the named cases through whole tapes | 17 pass, 2 large ones ignored unoptimized |
| `cargo test` on both crates, 64-bit and 32-bit digits | 88 pass, 13 ignored unoptimized, each |
| `cargo test --release -p rezanova-graph -- --include-ignored`, both digit sizes (150,000 generated tapes with shortening, 150,000 forms, the 5- and 6-bit formats) | pass. Its first runs failed three times, each a finding: the referee's square root (the kernel was right), the claim of an operation on an overflowed form, and a kept form read through by the shortened tape. All three are fixed and have named cases |
| The corpus (`--test corpus`): containment; the strict bar on TypeScript's reading; **no decision lost on any cell of the true reading** (new assertion); the pinned sorting | 4 pass. True reading: 2 decisions lost at one single point (G7a: 78); wider though TypeScript is right in 39 answers (G7a: 128) |
| Exact point values from the MathJSON itself against the loaded tapes (the check on the loader's rewriting) | 3,696 and 3,039 reproduced, as in G7a |
| `cargo fmt --all --check`; clippy on both crates for 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, `-D warnings` | pass |
| The kernel's rule checks (policy, float methods, modules) | pass |
| Product module, plain and SIMD: no imports, **14 exports**, the session of 37 calls, the corpus of 3,987 calls | identical bytes to the native run; 318,351 bytes (318,716 with SIMD) |
| Harness module, plain and SIMD: the three replays | rounding `6011a73f6869dad0` and intervals `eb28b4ed2db3de90` **unchanged**; tapes `d87847cc5eb04dec`, pinned again |
| The corpus through the boundary | `3987 df8e05bd20ec87d2`, pinned again, natively for both digit sizes and in both WebAssembly builds |
| The scripted session | unchanged: its 37 answers are what G7a pinned |
| Planted faults (`.task_tmp/graph-k1/mutations/g8-mutations.py <repository>`) | 79 of 79 caught on an assertion on the final code (first run: 68 of 72; four gaps in the tests closed; seven faults added for the rules found by the large sets) |
| Static gates of `ci-linux`: memory protocol, Codex workflow, CI gate alignment, seam selector, printer migration, MathJSON coverage, clipboard contract, app identity, surface protocol, OOE boundaries, compartments, file sizes, colour literals, the corpus, math-field placeholders, canary registry, runtime probes, desktop Rust tests | pass |
| `npm run lint`; `git diff --check` | pass (one warning in a file this gate does not touch, there before); clean |
| The complete `npm run test:rust-core`, the unit and UI suites, the browser tests | not run locally (the other sessions' suites); Graphing's steps of `test:rust-core` were run one by one; the pull request's CI runs the rest |
| Speed | not measured: G10 (the benchmark gate, named G7b until 2026-12-10). Every `a·x + b` goes through big-integer fractions until the fast path there |
| In a browser | nothing to look at: the app does not use the kernel before K6 |

## G9 (`backend`): exact on the cell

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph --test exact_cell` (new): each source of an identity, the outside review's three counterexamples, the four rules the large sets found, lists, what must not become exact | 10 pass |
| `cargo test` on both crates, 64-bit and 32-bit digits | 98 pass, 13 ignored unoptimized, each |
| `cargo test --release -p rezanova-graph -- --include-ignored`, both digit sizes (150,000 generated tapes: containment, nine points, **the deciding instructions' claims at those points (new)**, full against shortened; 150,000 forms; the 5- and 6-bit formats) | pass. The ordinary run had passed at once; the large set failed four times before, each a rule the plan did not have (see `g9-results.md`) |
| The corpus (`--test corpus`): containment; the strict bar on TypeScript's reading; no decision lost on a cell; the pinned sorting | 4 pass. True reading: **no decision lost anywhere** (G8: 2); wider though TypeScript is right 23 (G8: 39) |
| Exact point values from the MathJSON itself against the loaded tapes | 3,696 and 3,039 reproduced, as before |
| G8's tests (`--test exact_forms`) | 17 pass, unchanged |
| `cargo fmt --all --check`; clippy on both crates for 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, `-D warnings` | pass |
| The kernel's rule checks (policy, float methods, modules) | pass |
| Product module, plain and SIMD: no imports, 14 exports, the session of 37 calls, the corpus of 3,987 calls | identical bytes to the native run; plain 340,506 bytes, SIMD 338,725 (corrected in G10: first recorded the other way round) |
| Harness module, plain and SIMD: the three replays | rounding `6011a73f6869dad0` and intervals `eb28b4ed2db3de90` **unchanged**; tapes `ca6bf7881aa3bd28`, pinned again |
| The corpus through the boundary | `3987 dd1a3fa1ba122682`, pinned again, natively for both digit sizes and in both WebAssembly builds |
| The scripted session | unchanged |
| Planted faults (`.task_tmp/graph-k1/mutations/g9-mutations.py <repository>`) | 36 of 36 caught on an assertion on the final code (first run: 33; three gaps in the new tests closed) |
| Static gates of `ci-linux` (the eighteen named under G8) | pass |
| `npm run lint`; `git diff --check` | pass (the one warning in a file this gate does not touch, there before); clean |
| The complete `npm run test:rust-core`, the unit and UI suites, the browser tests | not run locally (the other sessions' suites); Graphing's steps of `test:rust-core` were run one by one; the pull request's CI runs the rest |
| Speed | not measured: G10. The boundary's tape replay takes about 6.5 s where it took 3.9 s after G8 |
| In a browser | nothing to look at: the app does not use the kernel before K6 |
## G10 (`backend`): the fast paths and first figures

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph --test fast_paths` (new): the sum of products against the exact rationals on every value of a 4-bit format and on generated doubles, sums of three products, the ends given at once against the exact ends, named cases, the usual cases answered without fractions | 6 pass, 3 large ones ignored unoptimized |
| `cargo test` on both crates, 64-bit and 32-bit digits | 106 pass, 16 ignored unoptimized, each |
| `cargo test --release -p rezanova-graph -- --include-ignored`, both digit sizes (150,000 generated tapes, now also **the fast route against fractions alone at every instruction** and a workspace used again; the 5- and 6-bit formats in a line; 600,000 doubles; 600,000 cells; the powers of every value of the small formats) | pass |
| The corpus (`--test corpus`) with the pinned sorting | 4 pass, the sorting unchanged |
| A replay of three million rounds of each kind on G9's commit and on this code (a scratch program on the boundary crate's replays) | the same three digests |
| `cargo fmt --all --check`; clippy on both crates for 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, `-D warnings` | pass (two remarks on the first run, fixed) |
| The kernel's rule checks (policy, float methods, modules) | pass |
| Product module, plain and SIMD: no imports, 14 exports, the session of 37 calls, the corpus of 3,987 calls | identical bytes to the native run; plain 355,020 bytes, SIMD 353,704 |
| Harness module, plain and SIMD: the three replays | rounding `6011a73f6869dad0`, intervals `eb28b4ed2db3de90`, tapes `ca6bf7881aa3bd28`: **all unchanged** |
| The corpus through the boundary; the scripted session | `3987 dd1a3fa1ba122682` and the 37 answers, unchanged |
| Planted faults (`.task_tmp/graph-k1/mutations/g10-mutations.py <repository>`) | 97 of 99 make a test fail; two change no result (the first round of a whole power); two wrong guesses planted on purpose change nothing. First run 85 of 94; four gaps in the new tests closed; the faults of the three files that changed afterwards planted again |
| The short run (`tools/graph-kernel/short-run.ts`, Node 24, five fresh processes per state) | `docs/architecture/graphing/k1-g10-short-run.md`: as one batch per call 18 of 21 workloads at or below the level before G8, one above (`mod(x, 0.1)` on round edges, 8%) |
| Static gates of `ci-linux` (the eighteen named under G8) | pass |
| `npm run lint`; `git diff --check` | pass (the one warning in a file this gate does not touch, there before); clean |
| The complete `npm run test:rust-core`, the unit and UI suites, the browser tests | not run locally (the other sessions' suites); Graphing's steps of `test:rust-core` were run one by one; the pull request's CI runs the rest |
| In a browser | nothing to look at: the app does not use the kernel before K6; Chromium and WebKit are measured at K6 |
