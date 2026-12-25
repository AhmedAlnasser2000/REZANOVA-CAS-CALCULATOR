# Numerics roadmap (`rezanova-numerics`, the shared certified-numerics crate)

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24, after an outside review.** Gates N0 (#168, `n0-spec.md`) and N1 (#173, `n1-spec.md`) are on `main`. Each gate still gets its own specification for the owner's approval. The numerics session builds and owns the crate (`AGENTS.md`, **Sharing**; owner, 2026-12-23 and 2026-12-24).

Companion documents:
- [N0 specification](n0-spec.md): foundations and the proof tool (approved, 2026-12-24).
- [N1 specification](n1-spec.md): exact numbers (approved, 2026-12-24).
- [N2 specification](n2-spec.md): rounding and balls (approved, 2026-12-24).
- [Findings from the study](../../../.memory/research/architecture/certified-numerics-findings-2026-12.md): measurements, methods, the correctness plan, references.
- The dossier `.memory/sessions/2026-12/2026-12-24/2026-12-24__numerics-plan/`: Graphing's request (`x2-request.md`), the request to bigint (`bigint-request.md`), the radius measurement (`radius-measurement.md`), the outside review and its check (`gemini-review-handoff.md`, `gemini-review-check.md`).
- Graphing's own notes: `x2-numerics-needs.md`, `x2-benchmark-results.md` and `x2-handover-results.md` in `.memory/sessions/2026-12/2026-12-24/2026-12-24__graph-x2/`.

## 1. Decisions

**Decided by the owner before this plan:**
- One shared crate beside `rezanova-bigint`: big binary floats, balls with proved error bounds, π, e, log 2 and the elementary functions.
- Every part, each function's error bound included, has a written proof and is **machine-checked before its gate closes**.
- No outside math library at run time or in automated tests. MPFR and FLINT values enter only as frozen data, generated once. Nothing is copied, translated or linked.
- About 240 KiB of tables, up to about 4,600 bits.
- Switch points are one fixed set, in bits, for every platform. No CPU-specific code.
- **Every operation has a fixed, versioned work cost, charged before it runs** (2026-12-24, from Graphing's request).
- **Graphing reviews the interface of each part it uses** (2026-12-24, from Graphing's request). Integration, the first user, reviews the interface as before.
- Graphing's fixed double-precision functions (its K2) stay its own. So the "binary64 layer for Graphing" in the findings' build order is dropped.

**Decided with this plan** (owner, 2026-12-24):

| Point | Decision | Why |
|---|---|---|
| Radius size | **30 bits**, stored in 32 | §4 |
| Machine check | **Everything in each gate.** A gate closes only when all its code is machine-checked, and its part is released then. There is no separate check gate. This replaces "Build yes, show no" of earlier the same day: nothing unproved leaves a gate. | The owner's choice over checking only the core in each gate, or everything after N4. Cost: X2 starts later, and one hard proof can hold up what follows. |
| Large precision | N8 covers all sizes: tables, prime logarithms and bit-burst | The strongest methods at every size in one step |
| Proof tool | This crate chooses its own, and `rezanova-primes` chooses its own | Each crate gets the tool that fits it. Cost: two tools, and proofs about big integers may be written twice. |
| Order after N2 | X2's parts (N3, N4), then Integration's (N6) | X2 is paused, and its needs are written and measured. Integration's needs are not written yet. |
| Name | `rezanova-numerics` | It is what every record already calls it |

## 2. Rules every part keeps

- **True.** A ball always contains the exact value. Comparisons and signs are three-valued: certain yes, certain no, undecided. The crate never says "exactly zero" about a transcendental number.
- **Identical everywhere.** The same bits natively and in WebAssembly, with 32- or 64-bit digits, in any call order. No hardware floats, no clock, no cache-dependent choice. Every cut and threshold is stated in bits.
- **Rounded once.** + − × ÷ √ give the exact result rounded one time, by one rounding function. Exact numbers never round.
- **Bounded.** Every loop has a stated bound. A refused charge or an exponent out of range is a typed stop, never a panic.
- **Safe Rust,** no outside crates, `no_std`. It depends on `rezanova-bigint` only.

## 3. The work cost

This is what lets Graphing's two methods take equal turns at the same points in every browser (`decisions.md`, 2026-12-24).

- **One figure per public operation,** computed from operand sizes in 64-bit words, the degree and the precision. Never from digit size, digit values or time.
- **Charged before the work starts.** A long step (a Taylor shift, a Graeffe step) charges its whole cost at the start. If the charge is refused, nothing runs.
- **In `rezanova-bigint`'s `Cost` unit** (work and words), so Equation's and Integration's budgets keep one currency.
- **Our own figures for products.** `cost.rs` charges a product as words × words at every size, which overcharges large ones. X2 needs a true picture from 64 bits up to millions of words. So each operation has a fixed part plus a part by size, with a measured table for products.
- **Each whole step has a twin that gives its cost before it runs,** from sizes known beforehand: a Graeffe step, a Taylor shift, the Möbius transform, the multipoint (Graphing's review of N1, 2026-12-24).
- **Set in Chrome** (SIMD build), the deciding engine. N4 includes Graphing's sizes: products up to about 2^20 by 2^20 words, where version 0 is up to 1.62 times too low (`review-request-graphing.md` in the N1 dossier). Target: time per unit stays within a band of 1.5× over all operations and sizes X2 uses. The outside review doubts this is reachable across all sizes; it is measured in N4, and the band is then set with Graphing. Graphing confirms the band in its review. In its prototype, a misfit of 1.3–1.8× moved the turns from about 2× to 2.5–2.9× the faster method.
- **Large steps keep the "twice the faster method" bound without being split.** Rule for the turns, proposed to Graphing: always run the method whose total would be smaller after its next step. Let the faster method need T in total. Before it finishes, its total after its next step is at most T, so the other method runs a step only if its own total stays at most T. Together they never exceed 2T. **This holds in charged work.** In time, if the time per unit of work varies by a factor c between operations, the bound is (1 + c) times the faster method: 2.5 times for a band of 1.5 (proved and simulated, 2026-12-24). This needs each step's cost before it runs, which the crate gives.
- **Versioned.** Version 0 is provisional. Version 1 is fixed at N4. A later speed-up does not change it. Any change raises the version and needs review by Graphing (its turns) and by Equation and Integration (their budgets).
- **Tested.** Golden files hold the work count of every test case, compared exactly on every build.

## 4. Radius size: 30 or 32 bits

Graphing's prototype used 32-bit radii; our notes say 30. Both are stored in the same 4 bytes. Measured on Graphing's heaviest shape (degree 870, 23 Graeffe steps, 64-bit midpoints), with a throwaway program outside the repository:

| | 30 bits | 32 bits |
|---|---|---|
| Radius growth from rounding, after 23 steps | 0.023% | 0.006% |
| Balls proved nonzero (each of 4 tests) | the same | the same |
| Chrome 159: the long sums that dominate X2 | 9.7–10.0 ns per term | 10.7–11.1 ns per term |
| Chrome 159: one product, one addition | the same | the same |

**Decided: 30 bits** (owner, 2026-12-24). It proves the same balls, takes 8–10% less time in the loop that matters, and leaves spare bits in a 64-bit word, so the "no overflow" proofs are shorter. The radius type hides its size, so no user's code depends on it. Limits of the test: random inputs, one machine, one way of writing the loop.

## 5. Gates

Each gate follows the same steps: a specification, the owner's approval, the code with its machine-checked proof, the checks (both WebAssembly builds, both digit sizes, golden work counts, frozen data, planted faults that must be caught), the interface review, a report, then a pull request on the owner's word.

| Gate | What it delivers | For | Done when |
|---|---|---|---|
| **N0** foundations and proof tool | The crate, its test-only WebAssembly check crate, CI wiring, the work meter (version 0) and the frozen-data layout. **The proof-tool study:** Aeneas with Lean 4 first, hax with Rocq second. Each proves the rounding function, one radius product and one series-error lemma, and tries bigint's basic product and Karatsuba. | all | CI runs on all four builds. The owner has chosen the tool, and whether bigint's operations are proved first or named as a stated assumption |
| **N1** exact numbers m·2^e | Exact + − ×, × a machine integer, shifts, comparison, sign, ⌊log₂\|x\|⌋, normalising, (mantissa, exponent), to and from numerator/denominator pairs | X2 §1 | Machine-checked. Exact to 120,000 bits. Products at most 10% slower than the bare integer operation from 1,000 bits; sums at most 25% slower, and at most 2.5 times with equal exponents (changed with the owner's choice of one shortest form, 2026-12-24). **Missed for short sums, accepted for now by the owner (2026-12-24):** up to 4.5 times at 53 bits with equal exponents and up to 1.34 times with different ones; measured again after BIGINT9 part A (`n1-spec.md` §7) |
| **N2** rounding, radii, real balls | One rounding function (to nearest, unless measurement says otherwise), 30-bit radii rounded up with lower bounds too, balls with + − × ÷ (÷ by a ball that contains 0 is an error; √ moved to N6; both owner, 2026-12-24), rounded numbers without an error bound as a separate type (owner, 2026-12-24), three-valued sign and comparison, sums in a window set by the precision, proved bounds of log₂\|x\| to q bits | X2 §3, Integration, Equation | Machine-checked. Exponent gaps of 10^12 bits cost no more than small ones |
| **N3** ball polynomials, fast | Value of a polynomial on an interval (the sign cascade's first filter), products, the Graeffe step as **one** operation by even/odd squaring. Two methods raced: sums in a window, and block multiplication. A path without memory allocation for 64–512 bits. | X2 §3 | Machine-checked. The cover of the degree-870 polynomial is no slower than Graphing's prototype (7.1 s native); aim: twice as fast |
| **N4** fixed-point polynomial steps | Each with **our own exact error bound**, since the papers give only growth rates: P at f bits, Taylor shifts (by a dyadic number, by 1, by a short δ, and partial shifts that give only the first coefficients), scaling by w^i, the Möbius transform to 2^−L, P(x) and P′(x), the node base with its child move, the whole multipoint at once. Shifts are raced: the simple method against splitting in halves, convolution third. **Cost version 1 is fixed here, in Chrome.** | X2 §2, §4 | Machine-checked. No slower than the prototype at degree 900 and at 66,000 and 120,000 bits. **X2 can start.** |
| ~~N5~~ | **Not used.** It was the machine check of N1–N4, now part of each gate. | | |
| **N6** constants and functions, simple form | √ (moved from N2, after bigint's faster square root), π, e, log 2, exp, log, sin, cos, atan and k-th roots at any precision, by one simple method each. log and atan take an untrusted first guess and one proved correction. π gets extra digits for huge angles, and log has its own path near 1. This form stays as the tests' referee. Accuracy near zeros (§7) and cut-offs for huge inputs stated per function. | Integration 9A | Machine-checked. Agrees with frozen MPFR and FLINT data. **Integration can start.** |
| **N7** complex balls | Rectangles with + − × ÷ √ and \|z\|, disk helpers for proving roots | Graphing X3a, Equation W4 | Machine-checked; branch-cut tests |
| **N8** fast functions, all sizes | The table methods up to about 4,600 bits (the 240 KiB, each entry checked from the one before), a path without allocation at the smallest sizes, then prime-logarithm reduction and bit-burst for large sizes. One set of switch points, measured in Chrome. | Graphing X3b, all | Machine-checked. Natively within 4× of FLINT's times in the findings §1, WebAssembly reported beside it |
| **N9** the other functions | tan, asin, acos, the hyperbolic functions and their inverses, atan2, real powers, and the complex functions with their branch cuts | X3b, Equation W4 | Machine-checked |
| ~~N10~~ | **Not used.** It was the machine check of N6–N9, now part of each gate. | | |
| Later | Gamma and similar functions, fast repeated evaluation for Graphing, partition counts for the primes crate | | Each planned with the owner |

**The first release on crates.io comes after N6** (owner, 2026-12-25): then the crate has √, exp, log, sin and cos, Graphing and Integration have used its interface, and the work costs are final. The owner publishes it, as with bigint. Before that: a readme, the licence files, the oldest Rust version it supports, and a published bigint with everything we use (0.1.1 lacks `Fixed::from_abs`). The readme must say what is still assumed about bigint.

N0 is a milestone of its own: the proof tool decides how the code is written, so no code of N1 starts before it is chosen.

**The proof tool is Lean 4 with Aeneas and Mathlib** (owner, 2026-12-24, after the trials; `n0-spec.md` §3).

**When the rest of `rezanova-bigint` is proved** (owner, 2026-12-24: "Prove small, state the rest", with a date for each part). Until a part is proved, it is a written assumption in `proofs/numerics/ASSUMPTIONS.md`, tested on all four builds. Sizes are for the app (WebAssembly, SIMD build).

| Step | What | Used for products of | Before this gate closes |
|---|---|---|---|
| B1 | Basic multiplication (N0), basic squaring, comparison, shifts, sign, bit length, trailing zeros. **Proved, both digit sizes** (2026-12-24) | up to 960 bits | N1 |
| B2 | Add, subtract, basic division. **Adding and subtracting digits is proved, both digit sizes** (2026-12-24). **The five functions under the basic division are proved too** (2026-12-25): the two reciprocals, two digits by one, three by two, and the subtraction of a multiple. The digit loop follows when bigint has given it its new form (BIGINT11). **Also proved** (2026-12-25): everything a long sum uses from `Fixed`, and `BigInt`'s own sum. BIGINT9 is on `main`, so its operators no longer wait; the negative and the difference are proved against three changed lines of bigint that come with BIGINT11, and the division waits for BIGINT11 too | | N2 |
| B3 | Karatsuba; needs about 5 changed lines in bigint (`bigint-request-karatsuba.md` in the N0 dossier) | up to about 12,000 bits | N3 |
| B4 | Toom-3 and Toom-4 | up to about 61,000 bits | N4 |
| B5 | The transform. A study at N4 says whether it is possible | above about 61,000 bits | N8 |

- The tool cannot translate Toom or the transform today: either bigint's code is written in a simpler style, or the tool improves.
- If B4 or B5 fails, the owner chooses: keep the assumption, or let this crate multiply large numbers with Karatsuba only (proved but slower; `tiers::mul_with` lets a caller choose).
- A missed deadline goes to the owner before the gate closes. Changes to bigint's code are made by the bigint session, on a written request.

**Block multiplication (N3).** One scaling cannot serve coefficients whose sizes do not follow a single slope, so the first draft's "one big product" was wrong. The polynomial is cut into blocks of similar size and each pair of blocks is one exact integer product (Johansson 2017). Bui's method (arXiv 2610.00387, a preprint with a proved bound and no timings) is measured beside it. **First counts (2026-12-24, on polynomials of the same kind as Graphing's):** blocks are long in the first 4 to 8 Graeffe steps, which hold most of the work, and short after that, so N3 needs both methods; and a sum that skips terms below its window needs only 8 to 30% of the products on the curve tried, and about half on a dense polynomial (`bigint8-reply.md` in the N0 dossier). **Confirmed the same day on Graphing's own 18 polynomials** (`x2-blocks.md` in the N1 dossier). Graphing also names the heaviest cover: r30-16 at 512 bits, 10.4 s native and 15.3 s in Chrome; N3 is measured on it and on r30-2048.

**Tests added after the review:** polynomials with uneven slopes and tight clusters (Mignotte, Wilkinson); an accuracy ceiling at several precisions; every assumption about bigint checked on all four builds; the budget checked before memory is taken.

## 6. Graphing's request, item by item

| X2 asks for | Gate |
|---|---|
| §1 Exact dyadic numbers, to 120,000 bits | N1 |
| §2 Fixed-point polynomial steps with proved bounds, degree 900 | N4 |
| §3 Balls at 64–512 bits, radii rounded up, sums in a window, bounds of log₂\|x\| | N2 |
| §3 Graeffe steps; the ball value on an isolating interval | N3 |
| §4 A fixed, versioned work cost, charged before | N0 (meter), N4 (version 1) |
| Graphing reviews each part's interface | before N1, N2, N3, N4 and N7 land |

**Needed from Graphing, through the owner, before N3:** the 18 benchmark polynomials (`.bin` files on the owner's machine) and the prototype's times for the cover and for each step of N4.

## 7. What the crate needs from others

- **From `rezanova-bigint`,** asked in writing (`bigint-request.md`); this session does not change that crate. **Only N3's fast path waits for bigint;** everything else can first be built on today's functions.
  - One shared work-meter trait, before N0's meter is final. (Done: BIGINT8, #167.)
  - Numbers of 1 to 8 words without allocation (BIGINT8), before N3.
  - Adding in place, and high, low and middle products, before N4 is tuned.
  - Fast square roots (BIGINT7), before N6. Reused transforms and product trees, before N8.
- **From Integration,** before N6: a short note like X2's, saying which functions and constants, at what precision, and how close to zero. To agree with it: full relative accuracy until \|f(x)\| falls below 2^−p, then an absolute error of about 2^(−2p). That answers the open point on accuracy near zeros.

## 8. Risks

- **The proofs may cost more than the code.** WhyMP, a machine-checked integer library, took four person-years. Every gate waits for its proofs, so N0 measures the cost on real code before N1 is planned.
- **Most of our big-integer multiplication is not machine-checked yet.** The basic product and the basic squaring are proved. Karatsuba, Toom and the transform have deadlines (§5, steps B1 to B5) and are stated assumptions until then. WhyMP proved Karatsuba, so that one can be done.
- **WebAssembly has no fast 64-bit product.** The bigint session measured that 64-bit words still cost almost nothing extra in Chrome if built from 32-bit products, so we do that.
- **The cost figures can drift from real time** as code gets faster. They stay fixed on purpose, and Graphing decides when a new version is worth it.
