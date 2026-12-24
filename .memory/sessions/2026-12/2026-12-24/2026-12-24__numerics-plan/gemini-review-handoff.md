# Design review: a certified arbitrary-precision numerics crate in Rust

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

**What was sent to the outside reviewer (Gemini), unchanged.** It shows the first draft of the plan. The approved plan is `docs/architecture/numerics/numerics-roadmap.md`; the check of the reply is `gemini-review-check.md`.

Date: 2026-12-24. This asks for a critical review of a plan. Nothing of it is built yet. Please do not write the code. Review, correct and strengthen the plan. You need no access to our repository: everything you need is here.

## 1. What we ask of you

1. **Check every claim** in sections 3 to 8. Mark any that is wrong, outdated or overstated, with the reason and a reference.
2. **Answer the questions in section 10** one by one: agree or disagree, why, and a source.
3. **Show us superior machinery** (section 9). This matters most to us. We want the strongest known methods for each part, the newest work included (2023–2026), even if they are harder to build.
4. **Attack the plan.** Which gate will fail, and why? What is missing? What is not worth building?
5. **Say plainly where you are unsure.** A confident wrong answer costs us more than "unknown". Keep apart what is published and reviewed, what is a preprint, and what you expect.

The decisions in section 4 are settled. You may point out a cost they carry.

## 2. Context

- **The product** is a computer-algebra calculator. Its math engines are our own Rust crates, compiled to WebAssembly (wasm32). The web app and the desktop app both run the WebAssembly build. Native builds are used for tests, and later for the desktop.
- **The new crate,** `rezanova-numerics`, holds:
  - exact numbers m·2^e;
  - balls (a midpoint and a radius) that always contain the exact value;
  - polynomial steps on balls and on fixed-point numbers, with proved error bounds;
  - π, e, log 2 and the elementary functions, at any precision.
- **It stands on our own big-integer crate:** schoolbook, Karatsuba, Toom-3/4 and transform products; Burnikel–Ziegler division; integer roots. Digits are 64 bits natively and 32 bits in WebAssembly. Another session owns that crate, and we ask it in writing for what we need.
- **Constraints:**
  - stable Rust, pinned to 1.100.1, with `unsafe` forbidden and `no_std`;
  - no outside crates, not even in tests;
  - no CPU-specific code, no per-machine tuning, no threads inside the crate;
  - **the same bits everywhere:** natively and in WebAssembly, with 32- or 64-bit digits, in any call order. No hardware floats and no clock.
- **WebAssembly has no 64×64→128 product** in shipping Chrome or Safari. The wide-arithmetic proposal is at phase 4, and Firefox 155 ships it.

## 3. Who uses it, and at what sizes

| User | Needs | Sizes |
|---|---|---|
| **Graphing, X2** (first) | Every real root of an integer polynomial, proved | below |
| **Integration** (second) | Proving that constants are nonzero; logarithms for finding relations | about 64 to 4,096 bits; its written needs are still to come |
| Graphing, later | Complex balls for certified complex roots; elementary functions for deep zoom | any precision |
| Equation, later | Complex balls, certified numerics | any precision |

**X2 in detail.** For normal typed input, exact Descartes isolation (Dsc) finishes alone, on integers. Past a limit, Dsc and a second route take **equal turns**, and the first to finish answers. The second route is a root-radius filter (Imbach–Pan, arXiv 2102.10821v2) feeding ANewDsc (Sagraloff–Mehlhorn, JSC 2016). It runs entirely on our crate and needs:
- **Exact numbers m·2^e:** mantissas up to about 120,000 bits, and about 66,000 fractional bits deep in a cluster.
- **Balls:**
  - midpoints of 64 to 512 bits, doubled until the result is certified;
  - up to 23 Graeffe steps P₁(x²) = P(x)·P(−x) at degree 870, about 190,000 different products per step;
  - exponent gaps of about 10^12 bits between coefficients;
  - proved lower and upper bounds of log₂|x| to q bits, for the upper convex hull;
  - the value of a polynomial on an interval, with a three-valued sign.
- **Fixed-point polynomial steps with proved errors,** at degree up to about 900 and widths up to about 120,000 bits:
  - Taylor shifts by a dyadic number, by 1 and by a short δ;
  - scaling by w^i, and the Möbius transform P_I = (x + 1)^n·P((ax + b)/(x + 1)) to absolute precision 2^−L;
  - P(x) and P′(x) at a dyadic x;
  - a stored base P(a + x) at f bits, moved to a child node by a short shift, with error at most 2^{amp(δ) + max(err, 2⌈log₂(n + 1)⌉) + 1} units;
  - all values Q(i/2^s) of a node at once.

## 4. Settled decisions

1. One shared crate, our own code. FLINT, Arb and MPFR are studied and run for notes only. Nothing is copied, translated or linked.
2. Every part has a written proof. Every part, each function's error bound included, is **machine-checked before its first release**. Other engines may build on a finished part before that, but the app shows no answer that rests on it.
3. MPFR and FLINT values enter tests only as frozen data, generated once.
4. Every operation has a **fixed, versioned work cost, charged before it runs** (section 7).
5. Switch points are one fixed set, stated in bits, for every platform.
6. About 240 KiB of ready-made tables, up to about 4,600 bits.
7. Radii have 30-bit mantissas, always rounded up (measured, section 5).
8. Order: Graphing's X2 first, then Integration's functions.
9. X2's root-finding methods belong to Graphing and were chosen from a benchmark. If you know something clearly better, put it in section 9's answer, not as an argument against the plan.

## 5. What we found

**FLINT 3.7-dev, measured by us** (Core Ultra 7 265K, one thread; the reference we compare with):

| bits | exp µs | log µs | sin µs | atan µs |
|---|---|---|---|---|
| 64 | 0.04 | 0.03 | 0.04 | 0.04 |
| 1,024 | 0.37 | 0.56 | 0.95 | 0.58 |
| 4,096 | 4.6 | 5.3 | 9.2 | 6.2 |
| 16,384 | 45 | 53 | 93 | 59 |
| 65,536 | 1,085 | 1,228 | 1,084 | 1,303 |
| 262,144 | 7,351 | 8,225 | 7,290 | 8,641 |

80,000 random inputs agreed with MPFR's brackets. FLINT promises valid enclosures, not the same bits on every platform: its results can vary with the word size, and some radius bounds use hardware `double`.

**30-bit or 32-bit radii** (a throwaway test: random balls, degree 870, 23 Graeffe steps, 64-bit midpoints):
- both sizes proved exactly the same coefficients nonzero, in all four tests;
- the radii grew 0.023% beyond near-exact ones with 30 bits, 0.006% with 32;
- in Chrome 159, long sums took 9.7–10.0 ns per term with 30 bits, 10.7–11.1 with 32. Single products and additions were equal.

**Graphing's X2 prototype:**
- On its largest polynomial (degree 870), the Graeffe cover took 7.1 of 10.2 s natively. The whole run took 19.1 s in Chrome.
- A work meter that undercharged one method by 1.3–1.8× in a browser moved the turns from about 2× to 2.5–2.9× the faster method.
- Natively, each doubling of a product above 2^16 words costs 2.2–2.7× more.

**Our big-integer crate** (measured by its own session):
- GMP is 2.2× faster at 256 words, 2.5× at 1,024 and 2.8× at 4,096; its integer square root is 18–71× faster.
- In Chrome, products of 64-bit words built from four 32×32 products take 9, 44 and 176 ns at 2, 4 and 8 words. Rust's `u128` takes 18, 80 and 320 ns.
- Each number above 64 bits costs a memory allocation. A faster small-block allocator is being built, so that cost will fall.
- **Nobody has machine-checked its multiplication.** In WebAssembly it uses Karatsuba from about 1,000 bits, inside our range.

**Already adopted from an earlier outside review:** fixed 64-bit logical words; no retry loop for correctly rounded functions; evaluation at end points only where the function is monotone; tests near rounding points, branch cuts, extrema, poles, zeros and exponent extremes. Please don't repeat these.

## 6. The plan

| Gate | What it delivers | Done when |
|---|---|---|
| **N0** | The crate, its checks on all four builds, the work meter. **The proof-tool study:** the rounding function and radius arithmetic proved in two or three tools | the tool is chosen |
| **N1** | Exact numbers m·2^e | at most 10% slower than the bare integer operation from 1,000 bits |
| **N2** | One rounding function, radii, real balls with + − × ÷ √, three-valued signs, sums in a window, bounds of log₂\|x\| | gaps of 10^12 bits cost no more than small ones |
| **N3** | Ball polynomials: products, the Graeffe step as one operation, values on an interval; a path without allocation for 64–512 bits | no slower than Graphing's prototype; aim: twice as fast |
| **N4** | The fixed-point polynomial steps; work costs fixed in Chrome | no slower than the prototype. X2 can start |
| **N5** | Machine check of N1–N4 | **first release** |
| **N6** | π, e, log 2, exp, log, sin, cos, atan, k-th roots: one simple proved method each, kept as the tests' referee | Integration can start |
| **N7** | Complex balls (rectangles) and disk helpers for root proofs | |
| **N8** | Fast functions: tables, a path without allocation, methods for large precision | natively within 4× of FLINT |
| **N9** | tan, inverse and hyperbolic functions, powers, complex functions | |
| **N10** | Machine check of N6–N9 | **second release** |

## 7. The draft design, and its weak points

**Numbers and rounding.** A number is m·2^e with a big-integer m and a 64-bit e. A ball is such a midpoint with a radius (30-bit mantissa, 64-bit exponent). + − × ÷ √ give the exact result rounded once. To nearest or toward zero is still open.

**Sums with huge exponent gaps.** A sum keeps a window of precision + guard bits below its largest term. A term below the window adds at most one unit of the window to the radius.

**The Graeffe step.** Two methods will be raced:
- **A:** each output coefficient as one windowed sum, rounded once;
- **B:** scale the polynomial along its Newton polygon and do **one** big-integer product (Kronecker substitution). Coefficients far below the hull then lose relative accuracy. We think the root radii depend only on the hull, so upper bounds would be enough there. **This is not proved or measured.**

**Taylor shifts.** The classical method with truncated words for short shifts, convolution for long ones. Errors are counted in last-place units and proved per step.

**Simple functions (N6).** exp by argument reduction and a Taylor series in fixed point. For log and atan, compute any approximation y first, **without trusting it**, then correct it with a proved step: log x = y + log(1 + t) with t = x·e^(−y) − 1 enclosed by the proved exp. Then only exp and sin/cos need a long proof.

**Accuracy we would promise for an exact input:** error at most c·2^(−p)·max(|f(x)|, 2^(−p)). That is full relative accuracy until |f(x)| falls below 2^(−p), then an absolute error of about 2^(−2p).

**Fast functions (N8).**
- **Up to about 4,600 bits:** tables and short series.
- **Above that:** bit-by-bit reduction, then sums of logarithms of small primes (Johansson 2022).
- **At the top:** bit-burst.

**The work cost.** One figure per operation, from operand sizes in 64-bit words, degree and precision only. A long step charges everything before it starts. Aim: time per unit stays within a band of 1.5× over all sizes, in Chrome. A later speed-up does not change the figures; a new version does.

**What we ask of the big-integer crate:**
- numbers of 1 to 8 words without allocation, with multiply-and-add into a wide accumulator;
- addition in place;
- high, low and middle products **defined exactly** (⌊ab/2^k⌋, ab mod 2^k, ⌊ab/2^j⌋ mod 2^k), so a truncated method may be used inside only with an exact fallback;
- a fast square root with remainder;
- transform reuse and product trees, later.

**Weak points we already see:**
1. **Turns come in large steps.** "At most twice the faster method" holds when turns are small. One Taylor shift at degree 900 and 120,000 bits is a single charge, so a turn can overshoot by a whole step.
2. **Fixed costs drift** from real time as code gets faster, and they are fitted to Chrome only.
3. **One set of switch points** for native and WebAssembly must be wrong for one of them.
4. **The machine check comes after N4.** If a proof fails there, Graphing has already built on the interface.
5. **The proofs rest on an unchecked multiplication.**
6. **240 KiB of tables must be trusted.** We have no method chosen for checking them.

## 8. The correctness plan

- **Proof tool, not chosen.** Leads: Verus, Creusot with Why3, Aeneas with Lean 4, hax, Kani for small kernels, and Rocq with Flocq, Gappa and CoqInterval. We have not checked their state today.
- **Runtime checks** for big integer results: q·d + r = n, and s² ≤ n < (s + 1)².
- **Tests on every change:** containment against a second evaluation path at higher precision; identities; agreement across precisions; a ceiling on radii; exact cases with radius 0; every result and work count identical on all four builds; planted faults that must be caught.

## 9. Superior machinery: what is stronger than our plan?

For each area, name the strongest method you know, what it gains at **our** sizes, what it needs, and whether its error bound is proved in print. Say if we should build it now, later or never.

1. **Ball and interval arithmetic:** better representations than midpoint and radius for long sums and polynomials (shared exponents per vector, static error bounds, Taylor models, affine forms).
2. **Numerically stable polynomial products** when coefficients differ by huge exponents.
3. **Graeffe iterations and root radii:** newer or faster certified ways to get all root radii at degree 1,000.
4. **Real root isolation:** anything since ANewDsc that is faster in practice and complete.
5. **Taylor shifts and multipoint evaluation** with proved errors at degree 1,000 and 100,000 bits.
6. **Elementary functions** at 64–512, 512–5,000 and above 5,000 bits: better than Johansson's 2022–2026 methods?
7. **Constants:** the fastest series with a published proof.
8. **Certified complex roots and complex balls:** what should N7 prepare for?
9. **Proving a constant nonzero,** or finding relations between logarithms, without unproved conjectures.
10. **Machine-checked numerics:** the strongest existing proofs we could learn from, down to the big-integer layer.
11. **Fast arithmetic in WebAssembly** without a wide product: SIMD layouts, redundant digits, floating-point tricks that are still exact and identical everywhere.
12. **Anything we did not think to ask about.**

## 10. Questions

1. **"No information".** When a result has no bound (division by a ball that contains 0), is an infinite radius or a typed refusal the better design? What goes wrong with each?
2. **Rounding midpoints** to nearest or toward zero: which gives better radii per unit of time, and which is easier to prove?
3. **Method B for Graeffe:** is our claim about the hull right? State the exact condition on the coefficients below the hull, with a proof or a reference. What error bound does the scaled product have?
4. **Window sums:** is one unit per dropped term the best simple bound? How many guard bits do you recommend at degree 1,000?
5. **Taylor shifts:** at what degree and width does convolution beat the classical method in practice? Is there a published error analysis we can prove against?
6. **Turns with large steps:** how should the theorem and the design change when single steps are big? Should long steps be split into resumable pieces?
7. **Cost figures:** is a band of 1.5× in Chrome realistic from 64-bit balls to products of millions of words? How would you fit and test such a model?
8. **The accuracy promise** in section 7: is it achievable for exp, log, sin, cos and atan with at most one repeated evaluation? Which inputs break it?
9. **Untrusted approximation with a proved correction:** is it sound and fast enough for the referee, and for the fast versions too?
10. **Huge arguments:** where should exp, sin and cos refuse, and by what rule?
11. **The proof tool:** which one can prove both Rust integer code and real-analysis error bounds today? What did comparable projects cost? What must we avoid in our Rust so that the tool accepts it?
12. **The unchecked multiplication:** prove schoolbook and Karatsuba ourselves, check products at run time (how, without trusting a product?), or state it as an assumption?
13. **Tables:** how do we make 240 KiB of stored values trustworthy at low cost?
14. **Tests:** which bug classes would our correctness plan still miss?
15. **Requests to the big-integer crate:** is anything missing, or asked for in the wrong shape?
16. **The gates:** would you change the order, merge or cut any? Is the machine check in the right place?
17. **One set of switch points:** what does it cost natively if they are fitted to Chrome?

## 11. How to answer

- Start with your three most important points.
- Then the superior machinery (section 9), then the numbered answers (section 10).
- Give a source for each fact: authors, title, venue, year, and a link where you can.
- Mark each suggestion "do now", "measure first", "later" or "not worth it".

## 12. Main references we used

- F. Johansson, "Arb: efficient arbitrary-precision midpoint-radius interval arithmetic", IEEE Trans. Computers, 2017 (arXiv 1611.02831).
- F. Johansson, "Computing elementary functions using multi-prime argument reduction", 2022 (arXiv 2207.02501).
- F. Johansson, "Arbitrary-precision elementary functions in FLINT 3.7", 2026 (arXiv 2612.26963).
- F. Johansson, "Faster arbitrary-precision dot product and matrix multiplication", ARITH 2019.
- J. van der Hoeven, G. Lecerf, A. Minondo, "Static bounds for straight-line programs", 2025.
- R. Imbach, V. Pan, the root-radius filter for real roots (arXiv 2102.10821v2).
- M. Sagraloff, K. Mehlhorn, "Computing real roots of real polynomials", J. Symbolic Computation, 2016.
- M.-Y. Kao, Y. Ma, M. Sipser, Y. Yin, "Optimal constructions of hybrid algorithms", J. Algorithms, 1998 (arXiv cs/0101028).
- R. Brent, P. Zimmermann, *Modern Computer Arithmetic*, 2010 (arXiv 1004.4710).
- G. Melquiond, R. Rieu-Helft, "WhyMP, a formally verified arbitrary-precision integer library", J. Symbolic Computation, 2023.
