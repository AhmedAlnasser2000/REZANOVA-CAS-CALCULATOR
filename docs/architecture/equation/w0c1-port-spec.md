# W0C-1: porting Equation's solver to Rust

Date: 2026-12-07. Status: **approved by the user (2026-12-07); PORT1 merged (#84); PORT2a merged (#86); PORT2b in progress (2026-12-08).** It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It follows W0B-2 CONTRACT1 ([specification](w0b2-contract1-spec.md)), and W0C-2 PARITY1 follows it.

This specification covers the whole port (§1–§7) and each part as it is built (§8 on). Equation's TypeScript solver (`src/lib/symbolic-engine/equation/`) is ported to `crates/rezanova-equation` in four parts. Each part matches TypeScript byte for byte on its share of the corpus. The page keeps the TypeScript solver until W0C-2, which switches the page and deletes the TypeScript engine.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. Decisions (user, 2026-12-07)

| Topic | Decision |
| --- | --- |
| What moves | **All the maths.** Rust takes the request and returns the whole response: reading the solver rows, solving and verifying, the result document and its replay check, and the display rows with their exact decimals. TypeScript keeps the page, the worker shell and the schema-7 validator, which checks every Rust document. |
| The app during the port | **TypeScript until W0C-2.** Each Rust part is checked against TypeScript on the corpus, natively and in both WebAssembly builds. |
| The bar for each part | **Byte for byte.** For every corpus run in a part's share, Rust's document and display rows equal TypeScript's exactly. Where TypeScript stopped on a limit, a verified Rust answer counts as better (Integration's rule). W0C-2's bar is unchanged: the same mathematics, never worse on the ladder, over all 3,080 runs. |
| Parts | **Four, by dependency,** one pull request each (§4). |
| The design | **Inside PORT1:** this file, committed as PORT1's first commit; later parts add their own sections. |
| The loader | **One loader for every workspace,** with no maths in it (§7). Asked whether it changes often, the answer recorded with the decision: once right, it changes only for something outside the maths: a new WebAssembly feature, a browser change, the OOE resource design, or a workspace with a different calling pattern. |
| Bugs found in TypeScript | **Ported faithfully and logged** (§9) for W1 or the wave that owns them. A wrong answer is the exception: it is fixed in both engines in the same part, after asking the user. |
| Float guesses | **Correctly rounded, our own** (user, 2026-12-07, asked during PORT1). TypeScript seeds complex root isolation (`complex-roots.ts`) and certified numerics (`numeric/floats.ts`) with the platform's `Math.sin`, `cos`, `log2`, `pow`, `exp`, `log` and `atan`. The proofs are exact, but the disk or box an answer shows depends on the guess's last bits. Rust computes each of these as the correctly rounded double, with our own code on big integers, so it is the same natively and in WebAssembly. Every input the corpus gives is checked bit for bit against Node (V8); an input where V8 is not correctly rounded is logged in §9 and its answer compared by meaning. |
| INPUT1's group-8 answers | **Parity cases** in PORT4. What TypeScript doesn't answer right today, and "answers in degrees", go to a later wave with an owner. |

## 2. Inventory

Measured on `main` at `7a035dde` by a read-only script (relative imports, excluding tests, `bench/`, `test-support.ts` and `test-helpers.ts`; code lines are non-blank lines that are not comments).

| Measure | Value |
| --- | --- |
| Production files | 142 files, 20,704 code lines |
| Of which complex sampling (`numeric/complex-sampling/`) | 7 files, 1,664 code lines: Graphing's link, dropped at W0C-2, never ported |
| Import cycles | 2: 21 files (2,668 lines: systems 651, CAD 324, parameters 1,571, logic 46, the router 76) and 11 files (2,497 lines: periodic 1,346, composition 451, constraints 148, generators 552) |
| Imports from outside the solver | only `result-contract`, the calculator types, `new-equation/types.ts`, `new-equation/rows.ts`, `new-equation/error.ts`, the display printer and `result-contract/equation-math-latex.ts`. Complex sampling's `algebra/polynomial-core.ts` and `numeric/complex.ts` leave with it |

**Slices by dependency.** Each slice is the closure of its entry points, minus the earlier slices.

| Slice | New files | New code lines | Groups |
| --- | --- | --- | --- |
| execution and algebra | 15 | 1,477 | `execution.ts`, `algebra/` |
| algebraic numbers | 7 | 806 | `algebraic/` |
| representation | 21 | 4,542 | `representation/` 4,077, plus a little of `parameters/` (161) and `cad/` (304) |
| the polynomial decision | 9 | 913 | `decision/` |
| certified numerics | 15 | 1,727 | `numeric/` 1,001, plus parts of `composition/` and `generators/` |
| the rest of the solver | 61 | 8,193 | the two cycles: CAD, parameters, systems, periodic, generators, composition, constraints, logic, the router |
| the answer, display and service | 7 | 1,382 | `result.ts`, `result-read.ts`, `presentation/`, `service/` |

**The display uses the solver's maths.** `presentation/values.ts` computes decimals with `root-of.ts` and `enclosure.ts` and compares values with `solution-set.ts`. `result-read.ts` replays every document with the solver's certificates. So the TypeScript engine can be deleted at W0C-2 only if these move too (decision 1).

**Already in Rust.** W0A-2 SPIKE1 ported, byte-identical to TypeScript, about 3,900 lines:
- integers, rationals and dense polynomials;
- division, gcds, square-free decomposition and factorization (F_p, Hensel lifting, recombination);
- real roots and CAD's exact sign at real algebraic points;
- the recursive polynomials of CAD;
- Gröbner bases.

W0A-6 SIGNREFINE1 added quadratic interval refinement.

## 3. Crates and layers

| Crate | Role | Depends on |
| --- | --- | --- |
| `rezanova-equation` | the solver | `rezanova-bigint`, `rezanova-contract` |
| `rezanova-contract` (new) | result-contract data, no maths: a JSON value, reader and writer whose output equals JavaScript's `JSON.stringify` byte for byte (key order, numbers, escapes, lone surrogates), and the schema-7 document builders | nothing |
| `rezanova-equation-wasm` (new) | the boundary: raw exports with the prefix `req_` (§6) | `rezanova-equation`, `rezanova-contract` |

**The solver reads the bridge's MathJSON rows,** as TypeScript does. Moving onto `rezanova-input`'s tree is Phase 2's.

**House rules** (as every crate in `crates/`):
- no outside crates, even in tests;
- `#![forbid(unsafe_code)]` outside the boundary crate;
- the pinned toolchain;
- files under 1,300 code lines (1,500 for tests);
- ordered maps only;
- no wall-clock limits.

**Layers.** Each Rust module mirrors one TypeScript file at the same path under `src/core/` (`core/algebra/factor.rs` for `core/algebra/factor.ts`), so every review can set the two side by side. Each TypeScript cycle stays one group of modules, ported together. A module imports only its own layer or lower ones, except inside a cycle.

## 4. The parts and their shares

| Part | Contents | Its share of the corpus, byte for byte |
| --- | --- | --- |
| **PORT1** | **The engine host:** the boundary, the loader, Stop, the memory maximum, crashes, work counting. **The base:** execution, algebra, algebraic numbers (2,283 TypeScript lines) | every univariate polynomial in the corpus through the base layers, plus seeded vectors at the integer tiers' crossovers; no end-to-end answers yet |
| **PORT2a** | representation; the one-unknown polynomial decision and its verifier (§11) | the 532 runs the router sends to the polynomial slice: the decided and verified outcome, written in full |
| **PORT2b** | reading the rows with their notes; the router's shell; the answer, its replay and the display; the LaTeX printer in a new crate, `rezanova-display`; the preview | 1,002 runs, as whole responses: the 532 polynomial runs, 247 runs whose rows are refused while reading, and 223 runs the router refuses (an absolute value or radical of the target over ℂ). Every other run answers "not ported yet" and is not compared |
| **PORT3** | certified numerics; the closed-form cycle (exp, log, Lambert W, trig, radicals, absolute values, the complex families); constants | adds every run on those routes |
| **PORT4** | the routing cycle: CAD, systems, parameters, formulas, the real restriction, the full router | all 3,080 runs, and INPUT1's group-8 cases |

## 5. Records and parity

- **The referee:** `tools/equation-port/referee.ts` (vite-node) runs the frozen TypeScript engine and writes TSV records into `crates/rezanova-equation/tests/vectors/`.
  - From PORT2 on, a record holds a request and the expected response: the document and the display rows, without `usage` and `elapsedMs`.
  - Each record also names its route, using `core/decide.ts`'s own exported checks in the router's order.
- **Where records are checked:**
  - natively, with 64-bit and 32-bit digits;
  - in the plain and SIMD WebAssembly builds, through a harness build of the boundary crate (cargo feature `harness`, its own target directory, as Integration's);
  - a digest pins the whole set: every vector's output with this crate's own floats, and its work and allocation (`base-outputs.txt`).
- **Refinement.** Isolating intervals appear in the answer (root definitions carry `lo` and `hi`), and two refinements give different intervals:
  - TypeScript narrows by bisection;
  - SIGNREFINE1's quadratic refinement is the Rust product's method.

  So the Rust context has a referee mode that narrows by bisection, and byte-for-byte parity is checked in that mode. The product's quadratic mode is checked by meaning: every interval isolates the same root, and the decimals are the same.
- **Work counting:**
  - Rust charges integer work from bit lengths in 64-bit words (`rezanova_bigint::cost`), so 32-bit WebAssembly and 64-bit native stop at the same point (tested).
  - It does not imitate TypeScript's counts. Budget tests stay separate from parity runs, as the roadmap says, and `usage` is not compared.
- **The referee is frozen during W0C-1,** apart from the wrong-answer fixes of decision 7. Each fix re-records the vectors.

## 6. The boundary

- **Exports:**
  - `req_alloc(len)` and `req_free(ptr, len)` for the input buffer;
  - `req_solve(ptr, len) → status` solves an `EquationRequest` (UTF-8 JSON) and keeps the `EquationResponse` as the output, without `elapsedMs`, which the worker measures;
  - `req_out_ptr()` and `req_out_len()` locate the last output; `req_version()` gives the boundary's version;
  - `req_build()` keeps the module's build identity as the output;
  - `req_out_of_memory()` returns 1 when an allocation has failed.
- **The preview:** from PORT2, an imported `req_preview(ptr, len)` hands the decided answer to the worker during the solve, before verification, as the TypeScript worker's preview does.
- **Test-only exports** (feature `harness`, never in the module the app loads):
  - `req_vectors(ptr, len) → status` replays a vector set (the output is the tally or the first mismatch);
  - `req_outputs(ptr, len) → status` gives the set's total work and allocation and the FNV-1a 64 digest of every output with its usage, which must equal the native run's;
  - `req_test(ptr, len)`: `memory` allocates until memory runs out, `panic` panics, `spin` never returns (for Stop).
- **Status:** 0 ok, 1 input not UTF-8, 2 refused by the boundary (the reason is the output), 3 a vector mismatch (harness), 4 an unknown kind (harness).
- **Memory.** The module imports its memory, so the loader sets the maximum.
  - A wrapper around the system allocator, the one `unsafe` piece in the boundary crate (as `rezanova-spike`'s counting allocator), records a failed allocation in a flag before the module aborts.
  - After a trap, the worker reads `req_out_of_memory()`: when it is set, the outcome is the typed memory stop; otherwise it is a crash.
  - The worker is discarded after any trap.

## 7. The loader

`src/lib/wasm-engine/`, with no maths, for every workspace.
- **The build:** one `WebAssembly.validate` check of a tiny SIMD module chooses the plain or SIMD build.
- **Compiled once:** each module is compiled once and kept.
- **A spare worker:** one worker is kept ready, with the module instantiated. Stop terminates the busy worker and the spare takes over; a new spare starts at once.
- **The memory maximum,** set per workspace in its loader configuration. Equation's is 1 GiB, a quarter of wasm32's 4 GiB and below every desktop browser's ceiling.
- **Only listed names:** each workspace's configuration lists the exports its pages may call (Equation: `solve`; the tests add `test`). The pool refuses any other name, and the worker builds its call table once from the instance's own exports, so no export is looked up by a name that came in a message (PORT2a, after CodeQL's two alerts on PORT1).
- **Typed outcomes:**
  - an answer;
  - the memory stop;
  - a crash ("Internal error, please report", with the module's build identity and the trap message).

A worker that trapped is never reused.
- **Not wired to the page until W0C-2.**

## 8. PORT1

- **The base layers** (`crates/rezanova-equation/src/core/algebra/`, `core/algebraic/` and `core/execution.rs`):
  - **The spike's modules move into these paths.** Each is checked against today's TypeScript and updated where TypeScript changed after the spike. `rezanova-spike` follows the new paths, and its parity stays byte-identical.
  - **New ports:**
    - `domain.ts` as traits;
    - `linear.ts`;
    - `subresultant.ts`'s resultants;
    - `wire.ts`;
    - `algebraic/complex.ts` (Gaussian and fixed-point arithmetic);
    - `complex-roots.ts` (certified complex disks);
    - `cyclotomic.ts`, `shift.ts`;
    - all of `root-of.ts` (real and complex roots, refinement, decimals, comparison, signs);
    - `arithmetic.ts` (root arithmetic through resultants).
  - **The execution context** gains the referee mode: bisection or quadratic refinement.
- **The referee's PORT1 records:**
  - **The corpus vectors:** every corpus case over ℝ and ℂ is lowered, and each univariate polynomial in it is collected through `decision/rational-form.ts`'s `rationalForm`. For each, TypeScript's results are recorded:
    - integer and rational operations on its coefficients;
    - square-free decomposition, factorization, and the gcd and resultant with its derivative;
    - real roots and complex disks;
    - bisection refinement to 2⁻⁶⁴;
    - decimals at 6 and 12 digits;
    - comparisons between roots;
    - root arithmetic: sum, product, square and inverse of the first roots.
  - **Seeded vectors** at the integer tiers' crossovers.
- **The boundary in PORT1:** `req_solve` reads and checks the request and answers every request with a schema-7 error document, "Not solved by the Rust engine yet." TypeScript's validator checks that document in a test.
- **The loader in PORT1:**
  - unit tests on fake workers;
  - `npm run test:equation-engine` builds the modules, then checks the loader against them:
    - in Node: the build choice, both builds' identity, the schema-7 validator on the Rust document, the memory stop at a small maximum, and a crash;
    - in Chromium (Playwright, a test page with real workers): the same, plus Stop with the spare;
  - the same page by hand in WebKitGTK;
  - work equal to native is checked by `wasm-parity.mjs` in `npm run test:rust-core`, on every vector.

## 9. Found in TypeScript while porting

Ported as they are (decision 7), each with the wave that owns it, unless the row says it was a wrong answer and was fixed in both engines after asking the user.

| Found | What TypeScript does | Owner |
| --- | --- | --- |
| PORT1, root arithmetic (`algebraic/arithmetic.ts`) | Multiplying the real root by a non-real root of the corpus cubic 2⁴⁸x³ + 927390813388800x² + 6671511579721728x − 144215816802121 never settles on one candidate: the work grows linearly (10⁹ units in 26 s) until the work limit stops it. Their sum and difference take milliseconds. The vectors record only the operations TypeScript finishes within 2·10⁷ units, chosen by the referee and written into each vector, so Rust replays exactly them | W1 (housekeeping): find why the candidate pool does not narrow (likely a refinement that stops shrinking a disk) |
| PORT2a, the verifier (`decision/verify.ts`) | The check that every point of a finite set satisfies the leaf's atoms runs only after the claimed set has been compared with the set re-derived from the leaf, so it can fail only if `decideLeaf` itself is wrong. No outcome, however tampered, reaches it with a matching set; a mutation that skips it is not caught by any test. Not a wrong answer: a second line of defence that tests cannot exercise without breaking the decision | W1 (housekeeping): decide whether to keep it, or to test it with a deliberately broken leaf decision |
| PORT2b, the answer document (`result.ts`) | `projectEquationOutcome` turns a document over the size bounds into the typed stop `stopped: result-size`, but it never can: the document builder (`buildCanonicalResultDocument`) checks it with the same default bounds first and throws, so an oversized answer becomes the error "Canonical result rejected: Canonical result exceeds the 10000 node limit." (or the depth or byte limit). Not a wrong answer: an error where a typed stop was meant | W1 (housekeeping): check the size before building, or build without the size check, so the typed stop is reached |
| PORT2b, the printer (`display/printer/equation.ts`, `power`) | **A wrong displayed value, fixed in both engines** (user, 2026-12-08). A negative exponent whose numerator is −1 was shown as 1/base whatever its denominator: x^(−1/2) as 1/x, 2^(−1/2) as 1/2. The document was right; the page was not. One corpus run showed it (L310 over ℝ, tan(√ln(1/x²)) ≤ 1: exp(−t²/2) shown as 1/exp(t²)). Now base^(−p/q) reads 1/base^(p/q), and 1/base only for the exponent −1; TypeScript's printer tests gained three cases | fixed in PORT2b |
| PORT2b, the printer (`display/printer/equation.ts`, `join`) | A display name given for a symbol (a root binder's `r_{1}`) counts as starting with "other", so no space follows a control word before it: π·r₁ prints `\pir_{1}`, which LaTeX reads as an unknown command `\pir`. No corpus run reaches it (checked on all 2,904 runs). Not a wrong value: the row would fail to render | W1 (housekeeping): give named atoms the starting class of their text |

## 10. Results

Each part adds its results here.

### PORT1 (2026-12-07)

- **The base layers:** the spike's modules moved to the TypeScript paths, and every file §8 lists is ported. `rezanova-spike` follows the new paths, and its parity is still byte-identical.
- **The vectors** (`crates/rezanova-equation/tests/vectors/base.tsv`): 16,791 in all, from 171 corpus polynomials (every univariate polynomial in the corpus's rows and answers) and seeded vectors (integers at the tiers' crossovers, linear systems, cyclotomic polynomials, the float functions).
  - **The tally,** pinned in `base-tally.txt`:
    - 16,261 byte for byte;
    - 7 by meaning (the conjugate pairs of a complex-root list in another order, with the correctly rounded floats);
    - 523 float values where V8 is not correctly rounded. Ours are proven nearer the exact value with a 2,400-bit ball, and all 523 were confirmed with 90-digit arithmetic.
  - **Replayed** natively with 64-bit and 32-bit digits, and in the plain and SIMD WebAssembly harness builds.
  - **The same outputs everywhere:** work and allocation (637,784,815 and 150,547,812) and the digest of every output with its usage, pinned in `base-outputs.txt`, are equal in all four.
- **The boundary:**
  - the product module exports 8 functions and imports its memory, with no harness text;
  - its document passes TypeScript's schema-7 validator;
  - the memory stop and a crash are typed in Node, Chromium and WebKitGTK 2.52.6 (by hand).
- **The loader:**
  - Stop answers the next run within 2 s on Chromium, using the ready worker (2 ms in WebKitGTK);
  - the build choice is SIMD on Node 24, Chromium and WebKitGTK.
- **Mutation checks,** 6 of 6 caught:

| Mutation | Caught by |
| --- | --- |
| A coefficient sign flipped in root arithmetic (the sum's shift) | the vectors |
| Bisection replaced by quadratic refinement in the referee mode | the vectors |
| The JSON writer escaping backspace as `\u0008` | the contract's writer test |
| The out-of-memory flag never set | `test:equation-engine` (the memory stop reads as a crash) |
| The ready worker not replaced after a run | the pool test (Stop) |
| One more work unit per charge with 32-bit digits | the vectors' outputs test (work and the digest differ) |

**Speed against TypeScript** (`npm run bench:equation-port`; added in PORT2a):
- The 250 polynomial vectors each run the whole base pipeline in both engines: factoring, real and complex roots, narrowing to 2⁻⁶⁴, decimals and root arithmetic. Both narrow by bisection. Each figure is the best of 3 after a warm-up pass, in Node 24.
- **Totals** (2026-12-08):
  - TypeScript 58.6 s;
  - Rust native 2.7 s;
  - WebAssembly 3.6 s (SIMD 3.7 s).
- **The totals mislead:** one degree-40 polynomial (corpus-170) takes 55.7 s of TypeScript's total and 2.5 s in WebAssembly. Without it, the totals are 2.9 s against 1.1 s.
- **Per polynomial, TypeScript ÷ WebAssembly:**
  - the median is 2.0×, and the top tenth is from 4.1×;
  - 3 of 250 are slower in Rust, the lowest at 0.95×. All are tiny cases (2–4 ms) and are not profiled yet.
  - A first run on 2026-12-07 gave TypeScript 76.1 s against WebAssembly 4.8 s, with the same ratios; the totals vary with the machine's load.
- **No gain from SIMD:** these operations are not dominated by the large multiplications SIMD speeds up.
- **Rust's product mode** narrows roots by quadratic refinement (SIGNREFINE1), which is faster still. It is not timed here.

### PORT2a (2026-12-08)

- **The ports:** every file §11 lists, one Rust module per TypeScript file under `crates/rezanova-equation/src/core/` (`representation/`, `decision/`, `parameters/mpoly.rs`, and `cad/recursive.rs` completed).
  - Three modules longer than the file-size cap are directories, their parts in child files: `expression/` (the function folds), `enclosure/` (the elementary bounds) and `solution_set/` (intervals and periodic sets). The caps are not raised.
  - **JavaScript's order kept:** an insertion-ordered map stands for `Map`, and `js_sort` calls a comparator in V8's order (TimSort's run and binary insertion), checked against Node's own call sequences, because comparing two values can build expression nodes.
  - **Unit tests:** each module, and the decision with the TypeScript suite's own cases and answers (`decision.test.ts`, `verify.test.ts`): the baseline corpus, rational equations, identities, complex root sets, inequalities and conjunctions, algebraic coefficients, routing, the verifier's tampering cases and a typed work stop.
- **The vectors** (`polynomial.tsv`): the 532 runs, written by the referee in 13 s. The referee checks that each of its own outcomes verifies.
  - **The tally,** pinned in `polynomial-tally.txt`:
    - 531 byte for byte;
    - 1 by meaning: L1257/complex, (z² + 1)³ = 1 + i. One of V8's 41 sine, cosine and log₂ values for its complex guesses is not correctly rounded, so with our own floats its disks differ in the last bits.
  - **The product mode:** all 532 equal by meaning. In fact they are equal byte for byte: an answer shows each root through the catalog's own isolating region, which does not depend on how a root was narrowed. Only the work differs.
  - **Replayed** natively with 64-bit and 32-bit digits, and in the plain and SIMD WebAssembly harness builds. No run stops on a limit.
  - **The same outputs everywhere:** work and allocation (44,005,939 and 29,228,473) and the digest, pinned in `polynomial-outputs.txt`, are equal in all four.
- **Mutation checks,** 6 of 6 caught:

| Mutation | Caught by |
| --- | --- |
| An interval end's closedness flipped in the sign decomposition | the vectors (37 runs differ) |
| A proof record not logged (`to-polynomial`) | the vectors (163 runs differ) |
| The SHA-256 digest changed by one round constant | the digest's standard vectors |
| The verifier skipping each point's radical-form check | the decision's tampering test (a forged form) |
| Quadratic refinement in the referee mode of the decision vectors | the outputs test (the work differs; the answers do not, as above) |
| The pool passing a name outside the allowed list | the pool test |

The verifier's other per-point check (each point satisfies the leaf) cannot be reached by a test, as §9 records.

**Speed against TypeScript** (`npm run bench:equation-port`, 2026-12-08): whole decisions, decide and verify, of the 532 runs, both engines bisecting, best of 3 after a warm-up pass.
- **Totals:** TypeScript 1,315 ms; Rust native 551 ms; WebAssembly 941 ms (SIMD 948 ms).
- **Per run, TypeScript ÷ WebAssembly:** median 2.4×, top tenth from 2.9×.
- **23 runs are slower in Rust** (the lowest 0.64×, x² + 2x + 5 = 0 over ℂ), all over ℂ. Complex root isolation calls the float guesses, and Rust computes each one itself, correctly rounded on big integers (decision 1), where TypeScript calls V8's `Math.sin` and `Math.cos`. Native Rust is still faster on most of them.
- The base pipeline's figures were measured again: TypeScript 57.4 s, native 2.7 s, WebAssembly 3.6 s, the same ratios as before.

## 11. PORT2a

PORT2 is split in two (user, 2026-12-08): PORT2a ports the maths of the polynomial route, and PORT2b ports the response.

**What PORT2a ports** (28 TypeScript files, 4,958 code lines, measured on `main` at `fe0f4034`):
- `representation/`: 17 files, 3,580 lines.
  - the expression store and its SHA-256 digest;
  - relations, MathJSON reading and writing;
  - transforms and proof logs, solution sets;
  - exact evaluation, enclosures, real order, angles, the unit circle, kernel identity, log zero, defined folds, root identity.
- `decision/`: 9 files, 913 lines.
- `parameters/mpoly.ts` and the rest of `cad/recursive.ts`.

**Its share: the 532 polynomial runs.** In TypeScript they give:
- 306 finite sets, 132 interval sets, 43 cofinite sets, 41 empty sets and 10 refusals;
- every one verifies, and none stops on a limit;
- they take 1.9 s in all (median 1.5 ms, longest 35 ms).

**The vectors** (`crates/rezanova-equation/tests/vectors/polynomial.tsv`, written by `tools/equation-port/outcomes.ts`). There is one line per run:
- **the name:** the case and the domain;
- **the input:** the bridge's rows as MathJSON, the targets, the domain, and V8's float values;
- **the expected outcome:** what `decidePolynomialProblem` gives, after `verifyOutcome` accepts it. It is written in full:
  - the kind, the reason and the set, recursively;
  - rationals as `n/d`, roots as in PORT1's vectors, and closed forms and expressions as MathJSON;
  - the proof log: its root, every record, and every state as a written relation problem.

Rust reads the rows as `lowerEquation` does for these runs (`readRelations`, then `relationProblem`). PORT2b adds the full reading with the rows' notes.

**The checks:**
- **Referee mode (bisection):**
  - byte for byte with V8's floats;
  - with this crate's own floats, byte for byte or by meaning, as in PORT1.
- **Product mode (quadratic refinement):** by meaning. The outcome is equal except for its roots' intervals, and each Rust root is the same algebraic number as TypeScript's (the root catalog's identity).
- **Limits:** the app's default limits on both sides. A run Rust stops where TypeScript answered is a failure.
- **Where:**
  - natively with 64-bit and 32-bit digits, and in both WebAssembly harness builds;
  - the tally and the digest of every output with its work and allocation (`polynomial-outputs.txt`) are equal everywhere.
- **The product module does not change:** it still answers "Not solved by the Rust engine yet." until PORT2b.

## 12. PORT2b

PORT2b ports the response around PORT2a's decision: reading the rows with their notes, the router's shell, the answer document and its replay, the LaTeX printer, the display rows and the preview. After it, `req_solve` answers real requests; the page keeps TypeScript until W0C-2.

**Decided (user, 2026-12-08):**
- **Rust checks the whole request:** all of `validEquationRequest`, the stored problem's shape included (the problem schema, the input language's row, kind and origin rules and the binder-text rule). TypeScript's schema-7 validator still checks every Rust document (§1).
- **One pull request**, on its own branch from `main`.

**What PORT2b ports** (2,714 TypeScript code lines, measured on `main` at `60c122d3`):

| Part | TypeScript | Rust | Lines |
| --- | --- | --- | --- |
| the size bounds and the document builder | `result-contract/limits.ts`, `structured-value.ts` (the size check), `current/index.ts` (the builder) | `rezanova-contract`: `limits`, `structured_value`, `document` | 120 |
| the stored problem | `current/equation-problem-schema.ts`, the rules it uses from `input-language/contract.ts`, `binderTextProblem` (`input-language/text.ts`) | `rezanova-contract`: `equation_problem_schema`, `input_language`, `binder_text` | 300 |
| the LaTeX printer | `display/printer/equation.ts` and its adapter, `result-contract/equation-math-latex.ts`, `exact-arithmetic-latex.ts` | the new crate `rezanova-display` | 448 |
| the request and the rows | `new-equation/types.ts`, `rows.ts`, `problem-record.ts`, `error.ts` | `rezanova-equation`: `new_equation/` | 246 |
| reading the rows | `service/input.ts`, `representation/formula.ts`, `readFormula` | `service/input`, `core/representation/formula`, `mathjson` | 173 |
| the router's shell | `core/decide.ts` | `core/decide` | 70 |
| the document and its replay | `result.ts`, `result-read.ts` | `result`, `result_read` | 414 |
| the display | `presentation/layout.ts`, `values.ts`, and `periodic/rectangular.ts` for `complexIsZero` | `presentation/`, `core/periodic/rectangular` | 1,080 |
| the service | `service/service.ts` | `service/service` | 73 |

The size check keeps TypeScript's bounds (10,000 values, depth 64, 640,000 bytes), order and messages. The shape is not re-checked in Rust: Rust builds documents of the right shape, and TypeScript's validator checks them.

**Partial modules.** Three files outside the share are ported only as far as PORT2b's runs reach them; each module says so at its top, and the rest comes with the part that owns it:
- `parameters/assume.ts`: `assumptionsSatisfiable` with no assumptions (its empty path, the same store nodes). None of the share's runs has an assumption row; with assumptions, the run is not ported yet (PORT4).
- `parameters/constants.ts`: `hasTranscendentalConstants`, which the router asks (PORT3 owns the rest).
- `cad/solve.ts`: `routesToCad`'s first guard (real domain; several unknowns, a quantifier or a parameter; no generators or constraints). Where it passes, the answer needs `cadProblem` and `treeRefuses` (PORT4), and the run is not ported yet.

In replay, the isolated binders (`certifyIsolated`, `certifyPoint`, PORT3) and `sameSet` (PORT4, reached only when the set keys differ) are not ported yet.

**The router's shell** follows `decide.ts`'s order: the real restriction, the CAD route, formulas, the complex refusal of an absolute value or radical of the target, systems, parameters, closed forms, constants and the polynomial route. Every route but the last two answered ones is the typed "not ported yet", which the service answers with PORT1's response ("Not solved by the Rust engine yet.").

**The preview.** `execute_equation` hands the decided answer, laid out but not checked, to a callback before verification, as `executeEquation`'s `onPreview` does. In the module it is the imported `req_preview(ptr, len)` (§6); the loader passes the text to the worker, which posts it before the final answer.

**The vectors** (`crates/rezanova-equation/tests/vectors/`, written by `tools/equation-port/responses.ts`):
- `responses.tsv`, one line per vector: the name (`case/domain`), the route, the request with V8's float values, the expected response without `usage` and `elapsedMs`, and the expected preview or `-`. It holds the 1,002 share runs and request-check vectors (invalid requests; stored problems that are valid, of the wrong shape, or too large to store).
- `routes.tsv`: every corpus run that reaches the solver, with the route TypeScript takes. Rust names the same route, or "needs the CAD check" where TypeScript's route is CAD, systems, parameters or formulas.

**The checks:**
- **Referee mode (bisection):** byte for byte, natively with 64-bit and 32-bit digits and in both WebAssembly harness builds.
- **Product mode (quadratic refinement):** by meaning. The documents are equal except root binders' intervals, each isolating the same root, and the display rows are equal.
- The tally and the digest (`responses-outputs.txt`) are equal everywhere.
- **The engine tests (Node and Chromium):** the product module answers every share run; each document passes TypeScript's schema-7 validator; the preview arrives before the final answer where TypeScript gives one; a run outside the share answers "Not solved by the Rust engine yet.".

