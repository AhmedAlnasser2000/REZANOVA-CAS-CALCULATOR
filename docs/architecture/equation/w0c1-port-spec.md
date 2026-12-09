# W0C-1: porting Equation's solver to Rust

Date: 2026-12-07. Status: **approved by the user (2026-12-07); PORT1 merged (#84); PORT2a merged (#86); PORT2b merged (#87); PORT3 merged (#89); PORT4 merged (#93).** It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It follows W0B-2 CONTRACT1 ([specification](w0b2-contract1-spec.md)), and W0C-2 PARITY1 follows it.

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
| **PORT3** | certified numerics (isolated real zeros and their cover); the closed-form cycle (exp, log, Lambert W, trig, radicals, absolute values, the complex families); constants (§13) | adds 699 runs: the 666 closed-form runs and the 33 constants runs |
| **PORT4** | the routing cycle: CAD, systems (with their certified points: the Krawczyk test), parameters, formulas, the real restriction, the full router (§14) | adds the other 1,203 runs (1,048 parametric, 61 CAD, 50 systems, 43 real restriction, 1 formulas), so every run that reaches the solver; INPUT1's group-8 problems, read through the binder and the bridge; and the square systems of TypeScript's own suites, the only certified system points |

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
  - `req_solve(ptr, len) → status` solves an `EquationRequest` (UTF-8 JSON) and keeps the `EquationResponse` as the output, without `elapsedMs`, which the worker measures. From PORT2b the engine answers it (`execute_equation`); a route not ported yet answers PORT1's "Not solved by the Rust engine yet.";
  - `req_out_ptr()` and `req_out_len()` locate the last output; `req_version()` gives the boundary's version;
  - `req_build()` keeps the module's build identity as the output;
  - `req_out_of_memory()` returns 1 when an allocation has failed.
- **The preview** (PORT2b): the module imports `env.req_preview(ptr, len)`. During `req_solve`, a decided answer's preview (`{ request, presentations, rowNotes, assumptionsComplete }`, laid out but not verified) is handed over through it as UTF-8 JSON, before verification, as the TypeScript worker's preview is. The bytes are valid only during the import call. A non-answer, an invalid request and a route not ported yet hand over nothing.
- **Test-only exports** (feature `harness`, never in the module the app loads):
  - `req_vectors(ptr, len) → status` replays a vector set (the output is the tally or the first mismatch);
  - `req_outputs(ptr, len) → status` gives the set's total work and allocation and the FNV-1a 64 digest of every output with its usage, which must equal the native run's;
  - `req_test(ptr, len)`: `memory` allocates until memory runs out, `panic` panics, `spin` never returns (for Stop).
- **Status:** 0 ok, 1 input not UTF-8, 2 refused by the boundary (the reason is the output), 3 a vector mismatch (harness), 4 an unknown kind (harness).
- **Memory.** The module imports its memory, so the loader sets the maximum. Its only other import is `req_preview`.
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
- **The preview** (PORT2b): the host gives `env.<prefix>_preview` to a module that imports it, and nothing to one that does not. During a call it decodes the text at once and passes it to that call's listener. The worker posts it as a `preview` message before the call's `done`; the pool hands it to the run's `onPreview`, and drops any preview that arrives after the run has settled (Stop). The text is passed on as it is: no maths here either.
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
| PORT2b, the request check (`service/service.ts`) | A request object whose `rows` is not an array makes `executeEquation` throw instead of answering: `failed` maps `request.rows` to empty notes before the request check's answer is built. Rust answers it with the "Invalid request" response. Not a wrong answer, and the page never sends one; the vectors hold only requests whose rows are an array | closed at W0C-2 PARITY1: the page checks every request first, and Rust answers it ([PARITY1 spec](w0c2-parity1-spec.md) §5) |
| PORT2b, reading a document (`result-read.ts`, `readRootBinders`) | A complex root binder is read back by its exact disk, which must equal the reading engine's own canonical disk for that root. The disk follows the float guesses (§1), so a document written with V8's floats cannot be read where Rust's correctly rounded floats give another disk: replay refuses it ("a root binder does not isolate exactly one root"). One corpus run has such a root (L1257/complex, (z² + 1)³ = 1 + i, §10). Not a wrong answer: the document is refused, never misread | closed at W0C-2 PARITY1: no TypeScript-written Equation document is stored anywhere (drafts keep rows and limits; History holds no Equation answers) ([PARITY1 spec](w0c2-parity1-spec.md) §5) |
| PORT2b, the printer (`display/printer/equation.ts`, `join`) | A display name given for a symbol (a root binder's `r_{1}`) counts as starting with "other", so no space follows a control word before it: π·r₁ prints `\pir_{1}`, which LaTeX reads as an unknown command `\pir`. No corpus run reaches it (checked on all 2,904 runs). Not a wrong value: the row would fail to render | W1 (housekeeping): give named atoms the starting class of their text |
| PORT3, the closed-form verifier (`generators/verify.ts`, `evidence` and the leaf check) | The guard meant to skip a single-point interval, `i.lo !== i.hi`, compares the endpoint objects, not their values, so it never skips: an interval [a, a] would be sampled with `sampleBetween(a, a)`, which asks for a rational strictly between equal values. Normalized interval sets never hold such an interval (a single point is a finite point), so no answer reaches it; Rust samples every interval, as TypeScript does. Not a wrong answer | W1 (housekeeping): compare the ends' values |
| PORT3, the closed-form verifier (`generators/verify.ts`, the leaf check) | As in PORT2a's verifier: the checks that each point and each interval's sample satisfy the leaf's atoms run only after the claimed set has been compared with the set re-derived from the leaf, so they can fail only if `decideClosedForm` itself is wrong. A mutation that skips the interval samples there is caught by no test. The evidence step that runs first (each point, closed end and interval sample against the original relations) is reachable, and a new Rust case pins its interval sample (eˣ > 2 claimed on (−∞, ln 2)). Not a wrong answer | W1 (housekeeping): with PORT2a's row, decide whether to keep these second-line checks or test them with a broken decision |
| PORT4, the systems solver's guesses (`numeric/floats.ts`, V8's `Math`) | V8's `Math.log(3)` and `Math.tan(1e22)` are one unit off the correctly rounded value (checked at 60 and 150 digits). Only Newton guesses use them; proofs stay exact. The parity harness replays V8's values; Rust's product mode uses correctly rounded ones (decision 1), so a certified point's box may differ there and is compared by meaning (§14) | — (V8's rounding, not ours) |
| PORT4, parameter cells (`parameters/cells.ts`) | **A wrong response, fixed in both engines** (user, 2026-12-09). A cell with one root set wrapped it in a one-member union, which the answer document refuses ("Invalid union set"): L859–L861 over ℂ, (xⁿ + x + 1)/(x − m) = 0, ended in that error. A single set is now returned as itself; TypeScript's parameters suite gained a case. The referee re-recorded; PORT1–PORT3's recorded lines are unchanged | fixed in PORT4 |
| PORT4, the systems verifier (`systems/verify-nonlinear.ts`, `holdsAt`) | An exact non-rational value over ℂ takes its sign from `complexIsZero(…) ? 0 : 1`. `complexIsZero` answers `true`, `false`, `'undefined'` or `'unknown'`, and the two strings are truthy, so they would read as zero. They cannot arise there: the exact evaluation that reached this branch makes `complexIsZero` answer `true` or `false`. Rust reads anything but "non-zero" as zero, as TypeScript does. Not a wrong answer | W1 (housekeeping): compare with `true`, as the function's later branch does |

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

### PORT2b (2026-12-08)

- **The ports:** every file §12 lists. `rezanova-contract` gained the size bounds, the document builder and the stored problem's check; the new crate `rezanova-display` holds the LaTeX printer (it uses `rezanova-bigint` for JavaScript's `BigInt` and `Number` on exponents, besides `rezanova-contract`); `rezanova-equation` gained reading the rows, the router's shell, the document and its replay, the display and the service. The boundary answers with the engine; the loader passes the preview on.
- **The vectors** (`responses.tsv`, written by the referee in about 20 s): 1,040 responses, the 1,002 share runs and 38 request checks.
  - **The tally,** pinned in `responses-tally.txt`:
    - 1,039 byte for byte, preview included;
    - 1 by meaning: L1257/complex again (§10, PORT2a). With the referee's floats it is byte for byte; with our own, one disk differs in the last bits.
  - **The product mode:** all 1,040 equal by meaning. The screen rows are all equal. Only L1257/complex differs at all: its copy text prints a complex root's disk, which follows the floats (§9).
  - **Replayed** natively with 64-bit and 32-bit digits, and in the plain and SIMD WebAssembly harness builds. No run stops on a limit.
  - **The same outputs everywhere:** work and allocation (390,004,162 and 178,451,247) and the digest, pinned in `responses-outputs.txt`, are equal in all four.
- **The routes** (`routes.tsv`, all 2,904 runs that reach the solver): 2,261 name TypeScript's route; the other 643 need the CAD check first, where TypeScript took a parametric problem (553), CAD (61), a system (28) or formulas (1). Nine more runs pass the CAD guard but are routed earlier, to the real restriction, as in TypeScript. The tally is pinned in `routes-tally.txt`.
- **The engine checks** (`npm run test:equation-engine`):
  - Node, the plain and SIMD product modules: all 1,040 responses, each document approved by TypeScript's schema-7 validator, each preview handed over during the call exactly where the referee gave one (532), the response equal by meaning; one run on each of the seven routes outside the share answers "Not solved by the Rust engine yet." with no preview.
  - Chromium, through the pool and real workers, a fresh worker for each run: the same 1,040 in about 13 s, every preview posted before its answer.
  - The loader's own tests: the host hands a preview over during the call and gives the import only to a module that declares it (two modules built byte by byte in the test); the pool drops a preview that arrives after Stop.
- **Two new unit tests** for what the vectors cannot reach: a document does not replay against another answer (projection replays only its own document), and the preview is handed over before verification (at the first work limit that yields a preview, the answer is a typed stop).
- **Mutation checks,** 8 of 8 caught. Two first survived, and the cases that catch them were added: no answer's decimal tied at 6 places (now x = ±1/128), and replay and the preview's timing are unobservable in a response (the two unit tests above).

| Mutation | Caught by |
| --- | --- |
| The node limit at 10,001 | the document builder's test (9,998 values plus the version) |
| Replay skipping the set comparison | the replay test (x² = 2's document against x² = 3's answer) |
| Negative bases printed without brackets | the printer's TypeScript cases ((−2)^x). Dropping only the `signed(…).negative` clause changes nothing: every negative base already prints below atom precedence, in both engines |
| A decimal rounded half-down | the response vectors (x = ±1/128 at 6 places) |
| The router's constraint check ignoring `abs` | the route and response vectors |
| The preview sent after verification | the preview test |
| The request check accepting 51 digits | the request-check test and the response vectors |
| A row note given to the next row | the rows test and the response vectors (the `rows/…` checks) |

**Speed against TypeScript** (`npm run bench:equation-port`, 2026-12-08): whole responses with their previews, the 1,040 requests, both engines bisecting, best of 3 after a warm-up pass, in Node 24.
- **Totals:** TypeScript 7.0 s; Rust native 2.6 s; WebAssembly 4.0 s (SIMD 4.0 s). The 532 polynomial runs are 6.9 s of TypeScript's total and 3.9 s in WebAssembly.
- **Per request, TypeScript ÷ WebAssembly:** median 2.95×, top tenth from 4.1×.
- **79 are slower in Rust.** 70 are refusals and invalid requests that take under 6 ms either way, where reading and copying the JSON across the boundary is most of the call (the lowest is 0.30×, a request refused in 0.02 ms). The other 9 are polynomial runs at 0.77–0.98×, 7 of them over ℂ (L896, L898, P6, L583, L153, L201, L900); they are not profiled yet.
- The earlier sets, measured again: the base pipeline TypeScript 69.5 s, WebAssembly 3.7 s (the machine was slower this time; the ratios are as before); whole decisions TypeScript 1,424 ms, WebAssembly 926 ms.

### PORT3 (2026-12-08)

- **The ports:** every file §13 lists except the Krawczyk test (moved to PORT4). The closed-form and constants routes are answered with their verifiers in TypeScript's order; isolated real roots go into the document and are read back through their certificate (`certifyIsolated`).
- **The vectors** (`responses.tsv` and `responses-slow.tsv`, written by the referee): the 699 runs of PORT3's share join PORT2b's 1,040 responses.
  - **The tally,** pinned in `responses-tally.txt` and `responses-slow-tally.txt`:
    - ordinary file: 1,726 responses, 1,725 byte for byte and 1 by meaning (L1257/complex, PORT2b's);
    - slow file: 13 responses, all byte for byte.
  - **Every PORT3 run matches TypeScript byte for byte,** the 16 answers with isolated roots included. The 5 runs TypeScript stopped on its work limit stop in Rust with the same document, so the "better" tally is 0.
  - **The product mode:** all 1,739 equal by meaning. Isolated binders are equal byte for byte in both modes (§13).
  - **Replayed** natively with 64-bit and 32-bit digits and in the plain and SIMD WebAssembly harness builds; the slow file once, in release, on 2026-12-08. No run stops where TypeScript answered.
  - **The same outputs everywhere:** work and allocation (ordinary 15,352,840,563 and 400,671,524; slow 80,105,836,134 and 1,633,982,919) and the digests, pinned in `responses-outputs.txt` and `responses-slow-outputs.txt`, are equal in all four. PORT1's, PORT2a's and PORT2b's vectors and digests are unchanged.
  - **From 2026-12-09 the slow file runs nowhere until its gate** (§13). The referee keeps its recorded lines; every other check above runs on the ordinary file.
- **The routes:** unchanged (2,261 name TypeScript's route; 643 need the CAD check first).
- **The engine checks** (`npm run test:equation-engine`):
  - Node, the plain and SIMD product modules: all 1,739 responses on 2026-12-08 (1,090 previews), and the ordinary file's 1,726 since (1,081 previews). Each document is approved by the schema-7 validator, a preview arrives exactly where the referee gave one, and the response is equal by meaning; one run on each of the five routes outside the share answers "Not solved by the Rust engine yet.".
  - Chromium, through the pool and real workers: the ordinary file's 1,726 in about 28 s, 1,081 previews, each before its answer.
- **TypeScript's own suites,** ported with their cases and expected answers: 103 tests, about 220 decided problems among them (generators, periodic, complex, composition, constraints, depth and constants, their verifiers, and the two substrate suites). Not ported: wire round trips, cancellation, and the parametric cases (§13).
- **Fixed while porting (Rust only), each a stop or crash where TypeScript answers:** `iroot` builds no 2^k for a huge k; `ipow` charges 0, 1 and −1 as one word; a depth-25 resource case reads its rows before the tiny budget (§13).
- **Mutation checks,** 8 of 8 caught. The verifier's leaf-level sample check first survived: it cannot fail once the set comparison passes (§9). The mutation was moved to the evidence step's interval sample, which a new case pins.

| Mutation | Caught by |
| --- | --- |
| An isolated zero certified without a sign change (`numeric/isolated`; it replaces the planned Krawczyk mutation, moved to PORT4) | the isolated-zero cases and the read-back case |
| A complex lattice's period with its sign flipped | the complex suite (three groups) |
| Lambert W on the principal branch where W₋₁ is due | the generators suite (Lambert W) and the leaf cases |
| A range end's closedness flipped (`composition/range`) | the range cases (strict kernel bounds) |
| The radical chain dropping its squared-side condition | the leaf cases |
| The closed-form verifier skipping its evidence's interval sample | the new case (eˣ > 2 claimed on (−∞, ln 2)) |
| The constants route ignoring e | the constants suite (three cases) |
| An isolated binder read back without its certificate | the new read-back case |

**Speed against TypeScript** (`npm run bench:equation-port`, 2026-12-08): whole responses with their previews on PORT3's 699 runs, both engines bisecting, best of 3 after a warm-up pass, in Node 24. The 13 slow runs were timed this once; the benchmark leaves them out from now on (§13).
- **The 686 ordinary runs:** TypeScript 16.9 s; Rust native 5.1 s (3.3×); WebAssembly 7.9 s (2.1×; SIMD 8.2 s).
  - Per run, TypeScript ÷ WebAssembly: median 2.88×, top tenth from 3.95×.
  - **6 are slower in WebAssembly** (the lowest 0.65×): T2 over ℝ, L1192 over ℝ, and L1335 and L1336 over ℝ and ℂ, each 26–112 ms in TypeScript. Natively only L1192 over ℝ is slower (0.81×). Not profiled yet.
- **The 13 slow runs, recorded:** TypeScript 44.6 s; native 25.8 s; WebAssembly 65.0 s (SIMD 65.2 s). Per run, TypeScript ÷ WebAssembly: median 1.73×. The list was fixed on the first measurement, and on this pass 9 of the 13 took under 1 s in TypeScript.

| Run | TypeScript | Native | WebAssembly | SIMD |
| --- | --- | --- | --- | --- |
| L430 over ℂ, sin 4x + sin 6x = 1 | 29.52 s | 20.91 s | 56.10 s | 56.45 s |
| L1472 over ℝ | 4.81 s | 1.72 s | 3.42 s | 3.50 s |
| L430 over ℝ | 1.76 s | 1.08 s | 1.75 s | 1.70 s |
| E7 over ℂ | 1.15 s | 0.56 s | 0.93 s | 0.98 s |
| L1467 over ℝ | 1.06 s | 0.11 s | 0.18 s | 0.18 s |
| L76 over ℝ | 0.98 s | 0.14 s | 0.23 s | 0.23 s |
| L474 over ℝ | 0.87 s | 0.18 s | 0.41 s | 0.32 s |
| L1008 over ℝ | 0.85 s | 0.18 s | 0.41 s | 0.33 s |
| L1122 over ℝ | 0.82 s | 0.11 s | 0.17 s | 0.19 s |
| L1313 over ℝ | 0.77 s | 0.11 s | 0.17 s | 0.18 s |
| L473 over ℝ | 0.76 s | 0.23 s | 0.51 s | 0.37 s |
| L966 over ℂ | 0.65 s | 0.23 s | 0.38 s | 0.39 s |
| L927 over ℂ | 0.61 s | 0.23 s | 0.37 s | 0.38 s |

- **L430 over ℂ is the one slow run slower in WebAssembly:** 1.9× TypeScript's time, and 2.7× native's, where the other runs take 1.5–2.3× native's. Both engines stop on the work limit with the same document. It goes to the slow runs' gate with the others.
- **All 699 together:** TypeScript 61.5 s, native 30.9 s, WebAssembly 72.9 s; L430 over ℂ alone is 56.1 s of WebAssembly's total.
- **The earlier sets, measured again:** the base pipeline TypeScript 52.1 s, WebAssembly 3.5 s (15.0×); whole decisions TypeScript 1,177 ms, WebAssembly 884 ms; the response file's 1,726 requests (PORT2b's and PORT3's ordinary runs) TypeScript 22.4 s, native 7.2 s, WebAssembly 11.7 s, median 2.61×. 75 are slower in WebAssembly: 55 take under 6 ms either way (mostly refusals and request checks), 10 are polynomial runs over ℂ as in PORT2b, and 10 are closed-form runs at 0.65× or above, the 6 above among them.

### PORT4 (2026-12-09)

- **The ports:** every file §14 lists. The router answers every route with its verifier in TypeScript's order; "not ported yet" and the harness's "needs the CAD check" category are gone. Certified system points go into the document and are read back through their certificate (`certifyPoint`); the display shows them; `specialize` calls the systems solver.
- **The vectors** (`responses.tsv` and `responses-slow.tsv`, written by the referee): 1,248 new lines join PORT2b's and PORT3's 1,739.
  - **The ordinary file** gains 1,195: the 1,150 corpus runs under 1 s, group 8's 36 requests (18 problems over ℝ and ℂ; x²° = 1 is blocked by the binder) and the 9 seeded certified systems (`seeded/…`). **The slow file** gains PORT4's 53 runs over 1 s.
  - **The tally,** pinned in `responses-tally.txt` and `responses-slow-tally.txt`:
    - ordinary file: 2,921 responses, 2,920 byte for byte and 1 by meaning (L1257/complex, PORT2b's);
    - slow file: 66 responses, all byte for byte in the referee mode; in the product mode 62 equal by meaning and 4 refused where TypeScript stopped, counted equal (§14): L623, L663, L805 and L851 over ℝ, CAD runs where the product mode gives a typed refusal instead of a stop (L623's is "incomplete").
  - **Every PORT4 line matches TypeScript byte for byte** in the referee mode, the 7 CAD runs TypeScript stopped on its work limit included (all in the slow file), so the "better" tally is 0. In the product mode every ordinary line is equal by meaning.
  - **Group 8** answers as the plan listed (the gaps go to W3, W4, W5 and U1, §14); the seeded systems carry certified points through the document, replay and display, which no corpus answer reaches.
  - **The routes:** all 2,904 runs take TypeScript's route (`routes-tally.txt`).
  - **Replayed** natively with 64-bit and 32-bit digits (the `vectors` profile) and in the plain and SIMD WebAssembly harness builds. No run stops where TypeScript answered.
  - **The same outputs everywhere:** work and allocation (ordinary 16,881,290,618 and 1,290,366,633; slow 238,561,593,512 and 13,524,932,702) and the digests, pinned in `responses-outputs.txt` and `responses-slow-outputs.txt`, are equal in all four. PORT1–PORT3's recorded lines are unchanged byte for byte; PORT1's and PORT2a's digests are unchanged.
- **The slow file, checked once and parked** (§13): every line in both modes, natively with 64-bit digits (2,049 s; it wrote the pins) and 32-bit digits (2,593 s), and in the plain (2,515 s) and SIMD (2,541 s) WebAssembly builds, all equal. These are whole passes, not per-run times. Taken together they suggest Rust is **slower than TypeScript on these runs:** about 1,000 s a mode natively for PORT4's 53 (PORT3's 13 take 26 s), against 334 s in TypeScript's one pass of the share. Which runs carry it is not measured; per-run times wait for the slow runs' re-keying (open questions).
- **The engine checks** (`npm run test:equation-engine`):
  - Node, the plain and SIMD product modules: all 2,921 ordinary responses by meaning, 0 better, 1,753 previews where the referee gave them, each document approved by the schema-7 validator (45 s each).
  - Chromium, through the pool and real workers: the 2,921 in 66.9 s.
- **TypeScript's own suites,** ported with their cases and expected answers: about 120 tests (`cad/` five suites, `parameters/` assume, kernels, parameters, shift and tidy, `systems/` linear, nonlinear and verify-zero-dim, `numeric/` contract, systems and systems-mixed, and `logic/`); the LaTeX-row requests of `equationRows` and `autoTargets` are in `core/suite_rows.tsv`. The leaf modules match TypeScript on 55 calls with node counts (`core/leaf_cases4.rs`). The zero product of 13 factors runs only in the optimised lane (§14).
- **Fixed while porting (Rust only):** the stop is sticky, as TypeScript's is (§14). Before it, 4 slow runs differed in the referee mode, all through `domainConditions`; all match since.
- **Mutation checks,** 8 of 8 caught. Two first survived and gained a test: the Krawczyk test accepting a box its image only touches (x² − 1 on [0, 2], where TypeScript also answers "unknown") and a certified point read back without its certificate.

| Mutation | Caught by |
| --- | --- |
| The Krawczyk test accepting a box its image only touches (`numeric/interval`) | the new touching-box case |
| CAD's projection dropping a discriminant | 9 tests: the CAD leaf and suite tests, the leaf cases, the parameters and shift suites |
| A CAD sample taken on a section instead of a sector | 14 CAD tests and more |
| A parameter case's condition loosened from > to ≥ (`parameters/cells`) | 6 parameters suite tests |
| The real restriction keeping a non-real point | the leaf cases |
| The zero-dimensional verifier skipping a point's check | the nonlinear verifier's tampering test and the number-field check |
| Formulas deciding ∨ as ∧ | 3 logic tests |
| A certified point read back without its certificate | the new read-back case (a box around (1, 1) reads back; one around no solution is refused) |

**Speed against TypeScript** (`npm run bench:equation-port`, 2026-12-09): whole responses with their previews, both engines bisecting, best of 3 after a warm-up pass, in Node 24. The slow file is left out (§13).
- **PORT4's 1,195 ordinary runs:** TypeScript 46.3 s; Rust native 17.1 s (2.7×); WebAssembly 26.6 s (1.7×; SIMD 27.7 s).
  - Per run, TypeScript ÷ WebAssembly: median 2.75×, top tenth from 3.64×. The slowest in TypeScript is group 8's diode row solved for V over ℝ (`input1/3/real`): 2,082 ms, WebAssembly 936 ms.
  - **22 are slower in WebAssembly** (the lowest 0.67×): L65, L947, L861, L779, L59, L1255, L957, L579, L858, L860, L518, L959, L903, L142, L897, L841, L107 and L958 over ℂ; L1180, L948, L156 and L154 over ℝ. Natively only L65 over ℂ (0.99×) and L947 over ℂ (0.95×). Not profiled yet.
- **The earlier sets, measured again:** the base pipeline TypeScript 60.7 s, WebAssembly 3.9 s (15.8×); whole decisions 1,259 ms against 921 ms; PORT2b's 1,040 requests 6.5 s against 3.8 s (median 2.80×, 97 slower, mostly refusals and request checks under 6 ms); PORT3's 686 runs 19.1 s against 8.6 s (median 2.90×, 6 slower, as before).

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
- `responses.tsv`, one line per vector: the name (`case/domain`, or `request/…`, `stored/…` and `rows/…` for the request checks), `respond`, the input (`{ route, request, v8 }`: the route, the request and V8's float values) and the expected `{ response, preview }`: the response without `usage` and `elapsedMs` (the engine's own), and the preview, or `null` where none is handed over. It holds the 1,002 share runs and the request checks: invalid requests, each bound of `validEquationRequest`, stored problems that are valid, of the wrong shape or too large to store, and requests with several rows. The referee refuses a valid request check whose route is outside the share.
- `routes.tsv`: every corpus run that reaches the solver (2,904), `route`, the request and the route TypeScript takes (or `input-refused`). Rust names the same route, or "needs the CAD check" where TypeScript's route is CAD, a system, a parametric problem or formulas.

**The checks:**
- **Referee mode (bisection):** byte for byte, natively with 64-bit and 32-bit digits and in both WebAssembly harness builds.
- **Product mode (quadratic refinement, this crate's own floats):** by meaning. The responses and previews are equal except the root binders' regions, each pair the same algebraic number, and the copy text where it prints a region (a complex root's disk, a real root's interval). Each document is read back in the mode that wrote it (§9: a complex binder is read by its exact disk).
- The tally and the digest (`responses-outputs.txt`) are equal everywhere.
- **The engine tests (Node and Chromium):** the product module answers every share run; each document passes TypeScript's schema-7 validator; the preview arrives before the final answer where TypeScript gives one; a run outside the share answers "Not solved by the Rust engine yet.".

## 13. PORT3

PORT3 ports the closed-form routes and the constants route, with the certified numerics they use. After it, the router answers those routes; the page keeps TypeScript until W0C-2.

**Decided (user, 2026-12-08):**
- **One pull request,** on its own branch from `main` after PORT2b (#87) merged.
- **The runs that take over 1 s in TypeScript go to a file of their own:** 13 runs, a fixed list in the referee, written to `responses-slow.tsv`. The plan checked them in a release-only lane; that lane was replaced the next day (below).
- **The real restriction stays in PORT4:** it calls the router on an inner problem.

**The share,** measured on the frozen TypeScript engine (2026-12-08): 699 runs.
- 666 closed-form runs (403 over ℝ, 263 over ℂ) and 33 constants runs.
- 513 solved, 45 empty, 136 incomplete, and 5 stopped on TypeScript's work limit.
- 16 answers carry isolated roots.
- None reaches PORT4's solvers or calls the router again.

**What PORT3 ports** (about 4,900 TypeScript code lines, one Rust module per file under `core/`):

| Part | TypeScript (`core/`) |
| --- | --- |
| certified numerics | `numeric/isolated`, `cover` |
| composition | `composition/derivative`, `range`, `families`, `injective`, `limits`, `zeros` |
| constraints | `constraints/elimination`, `normal-form`, `piecewise`, `radical-chain`, `radicals`, `tower` |
| generators | `generators/closed-form-set`, `constants`, `inversion`, `lambert`, `lattice`, `normal-form`, `samples`, `solve`, `verify` |
| periodic | `periodic/complex`, `complex-rules`, `complex-verify`, `complex-zeros`, `decide`, `families`, `inversion`, `normal-form` |
| constants and specialisation | the rest of `parameters/constants`, and `parameters/specialize` (its call into the systems solver, reached by no PORT3 run, is "not ported yet") |

Plus what PORT2b left as "not ported yet" on these routes: the router's closed-form and constants routes and their verifiers, isolated real roots in the document, and an `isolated-real-root` binder read back through `certifyIsolated`. Certified system points (`isolated-real-point`, `certifyPoint`) stay with PORT4.

**Moved to PORT4 while porting:** the plan listed the Krawczyk test (`numeric/krawczyk`, `interval`). Only certified system points use it, so it belongs with the systems solver. No PORT3 run reaches it.

**Floats:** certified numerics is exact, on rational intervals. No new float table is needed. The float evaluator with `Math.exp`, `sin` and the like (`numeric/floats`) belongs to the systems solver.

**The leaf modules** (those outside the closed-form cycle) are checked against the TypeScript modules on the same calls: each result as MathJSON and the store's node count afterwards, which pins the order nodes are created in (`core/leaf_cases.rs`, 47 cases). The other eleven files (`composition/families`, `zeros`, `constraints/piecewise`, `generators/closed-form-set`, `inversion`, `solve`, and `periodic/complex`, `complex-zeros`, `decide`, `families`, `inversion`) call one another, so they land together with the routes.

**The routes, and TypeScript's suites:** the closed-form and constants routes are answered with their verifiers, in TypeScript's order. TypeScript's own suites for these modules are ported with their cases and expected answers: the generators, periodic, complex, composition, constraints, depth and constants suites, their verifier suites and the two substrate suites (`core/test_support.rs` is TypeScript's `describe`). Not ported: the wire round trips (Rust replays through the document, which the response vectors check), the cancellation stops (the Rust context has none; W0C stops a worker instead), and the cases that take the parametric route (PORT4). A resource case's tiny budget is in Rust's own units.

**Two integer fixes,** found by the suites and the slow runs, both where Rust's cost model asked for more than TypeScript computes:
- `iroot` returns n for k = 1 or n < 2, and 1 when k is at least n's bit length, as TypeScript does, without verifying through 2^k (which for a huge k does not fit in memory).
- `ipow` of 0, 1 or −1 is one word whatever the exponent. Charging the size bound e·bits(base) stopped `2ˣ + 3ˣ = 6` and run L76 on a huge exponent that TypeScript squares in constant size. They are charged as e = 1, so the work counts of every earlier vector stay as pinned.

**Checked ahead of the vectors** (debug build, before commit 4): of the 699 runs, 683 match TypeScript byte for byte (674 of the 686 ordinary ones and 9 of the 13 slow ones). The other 16 are the isolated roots, answered "not ported yet" until the document projects them.

**The slow runs run nowhere until their gate** (user, 2026-12-09: never run the slow cases until a gate fixes them, and reuse their recorded measurements, as for Integration's).
- **Checked and timed once,** on 2026-12-08: all 13 byte for byte, in release natively with both digit sizes and in both WebAssembly harness builds, their tally and outputs pinned in `responses-slow-tally.txt` and `responses-slow-outputs.txt`; their times are in §10.
- **From 2026-12-09, no lane runs them.** The referee keeps their recorded lines instead of answering them again, and fails if a line is missing or its request or route changed. The two Rust tests stay, ignored, for the gate. The WebAssembly parity, the engine checks and the benchmark leave the file out.
- **The gate is to be discussed after PORT3** (user): it is not only about speed. A run may be slow from a poor optimisation, from missing machinery that would handle the problem more efficiently, or from broken logic.
- **The plan** (user, 2026-12-09, after Gemini's review and the literature; [evaluation and plan](../../../.memory/sessions/2026-12/2026-12-09/2026-12-09__w0c1-port4/slow-runs-evaluation.md)): no gate now. The runs stay parked through PARITY1, then only those over 1 s in WebAssembly stay parked. W2–W5 each claim and profile their runs. A dedicated gate, SLOWRUNS1, comes after W5, before U1 (the [roadmap](equation-phase2-roadmap.md)'s rows).

**Stopped runs:** where TypeScript stopped on its work limit, a Rust stop with the same document is exact, and a verified Rust answer is "better" (decision of 2026-12-07). A Rust stop where TypeScript answered fails, and is brought to the user rather than hidden by raising a limit.

**The product mode:** the plan allowed an isolated root's interval to differ between the modes, compared through a certified intersection. It cannot differ: an isolated zero is narrowed by its own bisection (`numeric/isolated`), which never consults the refinement mode, so both modes write the same binder and no such comparison is needed. A binder read back is re-certified (`certifyIsolated`), as in TypeScript.

**The harness's tally** gains "better": TypeScript stopped on its work limit and Rust answered in both modes. The service answers only after independent verification, and the engine checks also require the schema-7 validator's approval (`tools/equation-port/response-meaning.ts`).

## 14. PORT4

PORT4 ports the routing cycle. After it, Rust answers every run that reaches the solver, byte for byte with TypeScript; the page keeps TypeScript until W0C-2.

**Decided (user, 2026-12-09):**
- **One pull request,** on its own branch from `main` after PORT3 (#89) merged.
- **The vector tests run in an optimised test build** with overflow checks and debug assertions on (the `vectors` profile), PORT1–PORT3's with PORT4's; the unoptimised lanes keep the unit tests. PORT4's runs under 1 s take 57.5 s in TypeScript, 2.6 times all earlier parts together, about 20 more minutes of unoptimised lanes per CI run.
- **INPUT1's group 8 are parity cases;** what TypeScript gets wrong or leaves undone today goes to a wave: constants together with parameters (the Coulomb row, 30°15′ = a) to W3, a check with no unknown (sin 30° + cos(π/3) = 1) to W5, answers in degrees to U1, "x = 0/k" to W5's simplifier, arcsin of the unknown over ℂ to W4.
- **The one-member union is fixed in both engines** (§9).
- **PORT4's runs over 1 s in TypeScript** (53, a list fixed by name in the referee) are checked and timed once, then parked with PORT3's 13 (§13).

**The share,** measured on the frozen TypeScript engine (2026-12-09, one pass): 1,203 runs.
- 1,048 parametric (553 over ℝ, 495 over ℂ), 61 CAD, 50 systems (28 over ℝ, 22 over ℂ), 43 real restriction, 1 formulas run.
- 657 solved, 502 incomplete, 23 empty, 11 unsupported, 7 stopped on the work limit (all CAD), and 3 errors (the union bug).
- 391.5 s in all: 1,150 runs take 57.5 s; 53 take over 1 s (36 parametric, 17 CAD), 334 s together, the slowest L60 over ℝ at 39.6 s.
- No answer carries a certified system point: only TypeScript's suites reach that path.

**What PORT4 ports** (about 4,400 TypeScript code lines, one Rust module per file under `core/`):

| Part | TypeScript (`core/`) |
| --- | --- |
| certified system points | `numeric/interval`, `floats`, `krawczyk`, `identity`, `contract`, `systems`, `cover-box` |
| CAD | `cad/projection`, `fiber`, `decompose`, `region`, `locate`, `feasible`, `atoms`, `cases`, `verify`, the rest of `solve` |
| parameters | `parameters/bivariate`, `shift`, `tidy`, `cells`, `tree`, `exclusions`, `kernels`, `outer-power`, `product`, `solve`, `verify`, the rest of `assume` |
| systems | `systems/linear`, `polynomial`, `zero-dim`, `verify-zero-dim`, `eliminate`, `solve`, `verify`, `verify-nonlinear` |
| formulas, the real restriction, the router | `logic/decide`, `real-restriction`, the rest of `decide.ts` |

- **The cycle:** 18 of these files import one another, with `decide.ts` and PORT3's `parameters/constants` and `specialize`; they land together.
- **Finished on the Rust side:** the full router and every verifier in TypeScript's order; certified points and assumptions in the document; an `isolated-real-point` read back through `certifyPoint`; the display's certified system solutions; `specialize`'s call into the systems solver.
- **Floats:** the systems solver's guesses (`numeric/floats`) call `Math.exp`, `log`, `tan`, `pow`, `asin`, `acos` and `atan`. `core/float.rs` computes each correctly rounded in our own code (decision 1); the referee records V8's values for the parity harness, as for `sin`, `cos` and `log2`. Only guesses use them; proofs stay exact.
- **Not ported:** `algebra/wire`, `representation/wire` and `representation/search` (only tests import them); `service/equation.worker` (Rust has its own boundary); `closeout/slow-cases.test.ts` (its cases are corpus runs).

**The vectors:**
- The share becomes every route, and the router check (`routes.tsv`) asks Rust for TypeScript's route on every run.
- **Group 8** (`input1/…`): the 19 problems over ℝ and ℂ, read as the page reads them (`nodeBinder`, the bridge's `lowerProblem`, `problemRecord`). Solve for is INPUT1's where its answers name one: V for both diode rows, x for ½kx² = ½k_BT, m for E = mc²; automatic otherwise. Requests refused over ℂ are vectors too; x²° = 1 is blocked by the binder and makes no request.
- **Seeded certified systems** (`seeded/…`): the square systems of TypeScript's `numeric/systems` and `systems-mixed` suites, the only answers with certified points, checked through the document, its replay and the display.
- **The product mode:** a certified point's box may differ only where Rust's correctly rounded guess differs from V8's; then the two answers are the same when both boxes are proven by Krawczyk to hold one solution and their intersection is proven too.

**Decided while building (user, 2026-12-09):**
- **The zero product of 13 factors** (`parameters/shift_tidy_tests.rs`, TypeScript's heaviest suite case) runs only in the optimised lane: it is ignored in the unoptimised lanes, and `tools/run-rust-core.mjs` runs it with the vectors.
- **The slow file's one-time check runs as planned:** the whole file, natively with both digit sizes and in both WebAssembly builds, then parked (§10, §13).
- **A refusal where TypeScript stopped counts as equal.** When TypeScript stopped on its work limit, Rust's referee mode matches it byte for byte, and Rust's product mode answers with a typed refusal (incomplete, undecided or unsupported), the run counts as equal, in the product mode only. The harness and the engine checks count these separately ("refused in the product mode where TypeScript stopped"). This extends 2026-12-07's rule that a Rust stop where TypeScript stopped is equal.

**Port notes:**
- **The stop is sticky.** Once TypeScript's `ExecutionContext` stops, every later check throws the same stop again (`#stopped`). So after a stopped solve, the service's domain conditions stop too, and the service catches that and shows none. The Rust context now keeps its stop in the same way (`Ctx::stopped`). Before that, 4 slow runs showed domain conditions where TypeScript showed none (§10).
- **Verifier failure texts:** seven verifier failures that TypeScript builds with a detail keep only their fixed text in Rust:
  - `cad/verify`: "… at a sample (detail)" and "a decomposition answer is never <kind>";
  - `parameters/verify` and `systems/verify-nonlinear`: "a sample is not decidable: <reason>";
  - `systems/verify` and `verify-nonlinear`: "unexpected <kind> set …" and "expected a finite set, got <kind>".

  A verifier fails only on a wrong answer, so no vector reaches these texts.
- **Coulomb's row** (group 8) is solved with automatic targets, like every group-8 row INPUT1 names no target for.
