<!-- Written by a reader (subagent of the numerics session, claude / claude-opus-5-6 / opus-5.6), 2026-12-24. What the session checked itself: ../gemini-review-check.md. -->
# Cost models for big-integer work, and running two methods in turns

Literature check of the review reply "Gate N1", points 3 (first half), Q6, Q7, Q8 and Q13.4. Date: 2026-12-24.

**How to read it.** "Opened" means I read the relevant pages myself. Repository figures come from the handoff's section 5 (Chromium 159, called **S5** below) and from the SIMD Chromium 158 sweeps in `benchmarks/bigint2/tuning-2c-chromium.json` and `benchmarks/bigint3/tuning-simd-chromium.json` (called **sweeps**). "Band" is the largest over the smallest time per unit of charged work. All costs were computed in integer arithmetic. `w` is a size in 64-bit words, `bl(x)` is the bit length of x. Scripts: `<trials>/lit/cost/analysis/`; papers: `<trials>/lit/cost/pdf/`.

---

## 1. Verdicts on the reply's claims

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 1 | Point 3 and Q7: reuse `rezanova-bigint::cost::mul`, which "models sub-quadratic scaling" | **Wrong, and harmful if followed** | `cost.rs` lines 49–55: the work is `wa.saturating_mul(wb)`, plain words × words at every size. It also has no fixed part. On S5 its band is **170**, against **10** for the handoff's own `16 + wa·wb`. The roadmap, section 3, already says that `cost.rs` "charges a product as words × words at every size". |
| 2 | Q7: `cost::mul` is "already versioned" | **Right** | `MODEL_VERSION = 1`, `cost.rs` line 15. |
| 3 | Point 3: "2.36 ns/unit at 512 bits vs. 0.26 ns/unit at 120,000 bits (an 11× drift)" | **Figures right, factor wrong** | 189/80 = 2.36 and 928,125/3,515,641 = 0.264. Their ratio is **8.95**, not 11. The full band of `16 + wa·wb` on S5 is **10.0** (worst at 1,000 bits, 2.65). 11.2 appears only if the 16 is dropped and sizes below 512 bits are ignored. |
| 4 | Q7: `16 + wa·wb` is not good enough | **Right, but not new** | Band 10 on S5; about 140 on the sweeps up to 1.6 million bits. The roadmap already plans "a measured table for products". |
| 5 | Q7: the two-piece formula (quadratic up to w = 32, then c·(wa+wb)·bit_len(w_min)) is a fix | **Overstated** | As written, with no fixed part, its band on S5 is at least 16 whatever c is. With 16 added: 4.0 if the pieces meet at w = 32; 1.77 with the best c, but the charge then jumps 3.3 to 3.6 times between w = 31 and 32, and the octave medians of the sweeps still span 2.5. It has no piece for the Karatsuba–Toom range. See section 3. |
| 6 | Q7: "Karatsuba crossover w ≤ 32" | **Wrong for the app** | The crossover is 31 digits. In WebAssembly a digit is 32 bits, so it is **about 16 words** (`thresholds.rs`, `MUL_KARATSUBA = 31`). It is 31 words only natively. |
| 7 | Q7: the formula is "equally easy to prove in Lean 4" | **Not verified** | An opinion with no source. |
| 8 | Point 3: the drift "wrecks" the turns | **Direction right, size not derived by the reply** | A band of c gives a proved worst case of 1 + c (section 5). A band of 10 allows up to 11 times the faster method. |
| 9 | Q6: two builds never charge a sum differently, if the span is computed from bit lengths | **Right** | In the shortest form, bits and exponent are functions of the value. The proviso matters: digit counts must never enter. |
| 10 | Q6: identical operations on identical values charge the same; other groupings may differ | **Right** | The formula is symmetric and has no state. **The reply missed a trap in the same place:** see "Zero operands" in section 6. |
| 11 | Q8: free `==` is a "minor hole only if called inside unbounded/metered loops" | **Right in substance; "minor" understates it** | Inside a metered loop the uncharged work has no bound, so no bound on the turns survives. Outside one it is harmless. The proposed fixes (fast rejection, a charged twin, or using `compare`) are sound. The reply missed `clone()`. |
| 12 | Q13.4: golden files check determinism, not accuracy; add a ns-per-unit report in Chrome | **Right, already planned** | Roadmap section 3 sets the figures in Chrome at N4. A better thing to report is in section 8, idea 3. |
| 13 | Q10.4: prove cost > 0 so that finite budgets end | **Right** | Section 7. |

---

## 2. Question 1: does `cost::mul` model sub-quadratic scaling?

**No.** It is `wa·wb`, "also squaring". No function in `cost.rs` is sub-quadratic for products; `pow`, `gcd`, `mod_pow` and the decimal conversions are quadratic too.

---

## 3. Question 2: the drift, recomputed, and fitted formulas

### 3.1 The S5 table with `16 + wa·wb`

| Bits | w | ns | ns per unit |
|---|---|---|---|
| 53 | 1 | 45 | 2.65 |
| 128 | 2 | 49 | 2.45 |
| 512 | 8 | 189 | 2.36 |
| 1,000 | 16 | 720 | 2.65 |
| 8,000 | 125 | 24,609 | 1.57 |
| 66,000 | 1,032 | 565,625 | 0.531 |
| 120,000 | 1,875 | 928,125 | 0.264 |

Over products and sums together, version 0 has a band of 12.4 on S5.

### 3.2 Fitted formulas

The proposal, called **min-of-three**, for wa ≥ wb:

```
cost(wa, wb) = 16 + min( wa·wb ,
                         15·wa·isqrt(256·wb) / 32 ,
                         33·(wa+wb)·bl(wa+wb) / 4 )        (integer divisions, rounded down)
```

The real product runs the cheapest suitable method, so its cost is modelled as the least of three costs: schoolbook (exponent 2), a middle piece for Karatsuba and Toom (exponent 3/2), and the transform (n log n). The middle piece equals `(wa/wb)·M(wb)`, and the last depends on wa + wb only. These are the two bounds that Brent and Zimmermann give for unbalanced products (section 4).

| Formula | S5, 64 to 120,000 bits | Sweeps, all raw points, w = 4 to 24,576 | Sweeps, medians per octave |
|---|---|---|---|
| `wa·wb` (this is `cost::mul`) | 170 | 153 | not computed |
| (a) `16 + wa·wb` | 10.0 | 143 | 72 |
| (b) as the reply states it, no fixed part | 16 at best c | 4.7 at best c | not computed |
| (b) + 16, c = 21/8 (pieces meet at w = 32) | 4.0 | 6.3 | 3.8 |
| (b) + 16, c = 67/8 (best on sweeps) | 1.77 | 4.7 | 2.5 |
| (c) **min-of-three** | **1.17** | **2.6** | **1.23** |
| (c′) table at powers of two, linear in between, fitted to the sweeps | 1.65 | 2.3 | 1.09 |

- **What was held out.** The two constants (15/32 and 33/4) were fitted to the sweeps only and then tested on S5, a different Chromium version. The form itself (three pieces, fixed part 16) was chosen after I had seen both data sets, and S5 has only seven sizes.
- **Shape.** Checked by program: the charge never falls when an operand grows (all pairs to 400 words, balanced to 200,000), and it never rises by more than 12.1% from one word to the next above 16 words. The pieces meet near w = 56 and w = 487.
- **Example charges, balanced:** w = 1: 17; 16: 272; 125: 10,445; 1,875: 371,266; 2^20: 380,633,104.
- **With sums included** (sums as in version 0), the band over products, sums with different exponents and sums with equal exponents is **1.59** on S5, against 12.4 today. The widest gap is between the two kinds of sum (2.04 to 3.25 ns per unit), not in the products.
- **Caveat on sums:** exponents were 0–60 apart, so I took an average gap of 30 bits for the span.

### 3.3 The noise limits what these files can show

The same method at the same size, timed in different sweeps, differs by up to **2.02 times, median 1.29 times** (60 repeats). The files were made to compare two methods side by side, not to give absolute times. So the raw band of 2.6 is mostly noise, and **no formula can be shown to meet a 1.5 band from these files.** N4 needs its own quiet measurement. It should keep the minimum or median of the repeats: Peise's thesis says the typical choices are "the minimum or median since they are insensitive to fluctuations" (section 3.2.5, p. 70).

### 3.4 Unbalanced products

Production method for each shape; bands of raw points, with the noise above.

| Shape | Points | (a) | (b)+16, c = 21/8 | min-of-three | Median ns per unit, min-of-three |
|---|---|---|---|---|---|
| 3 : 2 | 19 | 4.5 | 4.9 | 2.2 | 3.2 |
| 2 : 1 | 17 | 6.7 | 3.4 | 2.0 | 2.6 |
| 8 : 1 | 16 | 2.6 | 6.7 | 2.4 | 3.6 |

Balanced products have octave medians of 2.9 to 3.6, so the same constants serve these shapes. The 8 : 1 data stops at 233 digits (117 words) for the shorter operand. Longer lopsided shapes are **not measured**.

### 3.5 Squares need their own figure

At equal sizes squares take 1.1 to 2.25 times less time than products (octave medians, mostly 1.3 to 2). Brent and Zimmermann: "it is worth tuning a special squaring implementation as much as the implementation of multiplication itself, bearing in mind that the best possible speedup is two" (section 1.3.6, p. 12). **One formula for both cannot meet a band of 1.5.** The N1 design has no squaring operation, while the Graeffe step is built on squares.

### 3.6 Beyond the data, to millions of words

Measured data ends at 24,576 words (1.6 million bits). Above that, this is extrapolation.

- **By operation count.** Our transform handles products up to 2^26 pieces of 32 bits, that is balanced operands to 2^24 words, and splits above that (`ntt.rs`). Assuming time proportional to t·log2 t for t pieces, fitted at w ≥ 4,000:

| Balanced size | (a) ns per unit | (b)+16, c = 21/8 | min-of-three |
|---|---|---|---|
| 2^14 words | 0.047 | 9.7 | 2.9 |
| 2^17 | 0.0069 | 9.6 | 2.9 |
| 2^20 | 0.0010 | 9.5 | 2.9 |
| 2^21 | 0.0005 | 9.5 | 2.9 |

  So `wa·wb` drifts by a factor in the **thousands** at a million words (2.65 against 0.0010). Both n log n forms stay flat under this assumption.
- **Caches are not in that count.** The one measured curve I could open is Lüders' Schönhage–Strassen code: time divided by N·log N·log log N sits near 0.24–0.25 up to about a million input bits and averages 0.316 above 32 million (pp. 31–33, figure 13; the lower level is my reading of the figure). That is a step of about **1.3**, with single points from 0.21 to 0.35. Expect something like it, on other hardware at another size, in our transform. **Not measured in Chrome.**
- **A native figure must not be used here.** The request says each doubling above 2^16 words costs "2.2–2.7 times more (measured natively)". Natively the transform is never chosen (`MUL_NTT = NEVER`), so native products run Toom-4, whose doubling factor tends to 7^(1/2) = 2.65. The SIMD WebAssembly build uses the transform, where doublings measured 1.9 to 2.2 (1,024 to 16,384 words). A native table would overcharge large products in the browser more with every doubling.

---

## 4. Question 3: what the literature says about predicting product times

| Source | Status | Its model |
|---|---|---|
| Brent, Zimmermann, *Modern Computer Arithmetic*, v0.5.1 (arXiv 1004.4710), sections 1.3.5–1.3.6 and the summary of complexities | Book, opened | An abstract M(n) and M(m,n), with no timing formula. For unbalanced operands: "the cost depends mainly on the size of the result, that is m + n, so we have M(m, n) ≤ M((m + n)/2), at least approximately" (p. 9), and "M(m, n) ≤ ⌈m/n⌉M(n)" (p. 12). It says the unbalanced case "is important in practice but is rarely considered in the literature" (p. 9). |
| Lüders, *Fast Multiplication of Large Integers* (arXiv 1503.04955) | Diploma thesis, opened | Fits T(N) ≤ σ·N·log N·log log N and plots σ. Finds "two plateau-like sections" that correspond "quite nicely with the cache sizes" (p. 31). Padded transforms give a "stair-like shape" (p. 21). |
| Harvey, *A cache-friendly truncated FFT* (arXiv 0810.3203) | Preprint version opened | Counts butterflies. Padding causes "a jump in the running time when the lengths cross a power-of-two boundary" (p. 1). With truncation the cost ratio to the padded transform is n/L + O(1/ℓ), "relatively smooth as a function of n" (p. 3). This supports one smooth n log n piece for our truncated transform. |
| Covanov, Thomé, *Fast integer multiplication using generalized Fermat primes* (arXiv 1502.02800), section 7 | Preprint version opened | Number of expensive inner products × measured time of one. They call the result a lower bound and warn that measuring "with all operands in cache memory" is "quite probably optimistic" (p. 23). |
| Harvey, van der Hoeven, Lecerf, *Even faster integer multiplication* (arXiv 1407.3360) | Preprint version opened | Bit cost I(n) on a multitape Turing machine. Asymptotic only; no use for predicting time. |
| Johansson, *Computing elementary functions using multi-prime argument reduction* (arXiv 2207.02501) | Preprint, opened | Counts multiplications in units of M(B), "the complexity of B-bit multiplication" (p. 1). No time-by-size formula. |
| Peise, Bientinesi (arXiv 1209.2364); Peise's thesis (arXiv 1706.01341) | Paper and thesis, opened | Matrix kernels, not integers, but the closest match to our task: **piecewise polynomials in the operand sizes**, fitted by least squares on the *relative* error, splitting the size range until an error bound holds. "[A] single polynomial is often insufficient to accurately represent a kernel's runtime for large ranges of problem sizes" (thesis, section 3.1.5.2, p. 57). |
| Kouya (arXiv 1710.01839) | Preprint, opened | Times a smaller matrix problem at each block size and scales it up. No model in the precision. |

- **No paper I opened gives a formula that predicts big-integer product time from both operand sizes across all methods.** The min-of-three form is my own combination of the two Brent–Zimmermann bounds with the usual exponents. It is not a published model.
- Gaudry, Kruppa and Zimmermann (ISSAC 2007) could **not** be opened, so I say nothing about its model.

---

## 5. Question 4: running two methods in turns

### 5.1 What is published

- **Kao, Ma, Sipser, Yin** (arXiv cs/0101028; J. Algorithms 1998; opened). When every method keeps its own memory (λ = w), "the smallest competitive ratios are w for both deterministic and randomized algorithms" (p. 2, credited to Azar, Broder and Manasse). So 2 is optimal for two methods, and "randomization can help reduce the competitive ratios if and only if λ < w" (p. 2): chance gains us nothing.
- **What it does not cover.** Its ratio is defined by "cost(A) ≤ c·n + o(n)" (p. 2). Work is divisible at will and small terms vanish. **It says nothing about large indivisible steps, nor about a wrong unit of work.** The roadmap's bound needs its own proof, which follows.
- **Streeter, Smith** (arXiv 1206.3286; opened): schedules learned from training instances, with a greedy 4-approximation. "[W]e ignore any overhead associated with context-switching" (p. 2). Not useful for a guaranteed bound on one instance.
- **Demaine, Fekete, Gal**, *Online searching with turn cost* (arXiv cs/0406045; opened): a fixed cost d per turn adds a term in d and leaves the ratio alone (9·OPT + 2d on the line). It is for one searcher who must walk back, so only the idea carries over.
- **Restarts** (Luby, Sinclair, Zuckerman) concern randomized methods. Ours are deterministic and keep their progress. I could not open the paper itself.

### 5.2 The roadmap's rule: the claim is correct

*Rule: run the method whose total would be smaller after its next step.*

**Proof.** Let T be the smaller of the two methods' full totals, and let method A have it. Until A finishes, A's total after its next step is at most T. So B gets a step only if B's own total after that step is at most T. When A finishes, A has used T and B at most T. Together: at most 2T. ∎

- Finishing totals are reached in increasing order, so **the method that is cheaper in charged work always finishes first**. On an exact tie, either choice keeps the bound, but the choice must be fixed.
- The size of a step does not matter. **Plain equal turns** ("run the one with the smaller total so far") have no such bound: with steps A = 1, 1 and B = 10^6 they cost 500,000 times the faster method.
- **It needs:** the exact charge of the next step known before it runs; the charge equal to the forecast; both states kept in memory; no work outside the charges; every charge positive (section 7).
- **Fewer switches.** Staying with one method until its forecast total exceeds the other's by more than Q gives at most 2T + Q. (Same proof.)

### 5.3 A misfit by a factor c

Let the real time per charged unit always lie between m and M, and let **c = M/m**. This is exactly the band.

**Result: the time of the turns is at most (1 + c) times the faster method's time.** The bound is tight.

**Proof.** Let A finish first with charge W_A ≤ W_B. The time spent is t_A, plus t_P for the part P of B that ran, whose charge is at most W_A.
- If A alone would have been fastest: t_P ≤ M·W_A and t_A ≥ m·W_A, so the ratio is at most 1 + c.
- If B alone would have been fastest: t_P ≤ t_B, and t_A ≤ M·W_A ≤ M·W_B ≤ c·t_B, so the ratio is at most 1 + c. ∎

| Band c | 1 | 1.3 | 1.5 | 1.8 | 2 | 3 | 10 |
|---|---|---|---|---|---|---|---|
| Proved worst case | 2 | 2.3 | **2.5** | 2.8 | 3 | 4 | 11 |
| Worst found by simulation | 2.000 | 2.300 | 2.500 | 2.800 | 3.000 | 4.000 | 11.000 |

- **Simulation** (`analysis/turns.py`): 200,000 random pairs with exact charges (small steps, heavy-tailed steps, one step up to 10^6, doubling steps), worst ratio 2.000, and the winner was always the method cheaper in charges. Then 40,000 pairs for each c, with rates fixed per method and with rates varying per step, plus one built worst case. No run passed 1 + c.
- **Meaning for the roadmap.** The target band of 1.5 guarantees 2.5 times, not 2. The sentence "Together they never exceed 2T" is true in charged work, not in time.
- **Against the prototype.** The roadmap reports 2.5–2.9 for a misfit of 1.3–1.8; the bound gives 2.3–2.8. So those cases had a somewhat larger misfit than stated (at least 1.5 and 1.9), or its turns did not follow this rule exactly. Two of the high ratios were cases of 6 and 14 ms, where timer noise counts.
- **What decides is each method's average rate over its run,** not the band of single operations. A wide band on rare operations does little harm.
- **Uncharged work** equal to a share f of the charged time acts like a band of c·(1 + f).

---

## 6. Question 5: uncharged equality

**It is a real hole in the guarantee, and small in practice if one rule is kept.** The bound of section 5.3 assumes that all time is charged. A loop that calls `==` on equal long numbers does unbounded uncharged work. The time of `==` was not measured.

Evidence from metered systems, where a wrong price is a known weakness: Perez and Livshits, *Broken Metre* (NDSS 2020, arXiv 1909.07220v3, opened) built programs with "a throughput on average 100 times slower than typical contracts" (p. 1), and found that even among arithmetic operations "some instructions have a throughput 5 times slower than others". Nobody attacks our meter, but a hostile polynomial has the same effect.

**A sound rule** (my derivation):
1. **A free operation takes constant time.** Sign, exponent, bit length, `floor_log2` and handing out a reference qualify.
2. **An operation that may read all digits is charged from sizes.** For equality: 16 if sign, exponent or bit length differ, else 16 + w. The charge must not depend on where the first different digit is.
3. **`==` stays free for tests and code outside a meter.** Metered code uses `compare` or a charged twin, and a check in CI refuses `==` there.
4. **The other sound choice is to prepay:** if a proof shows that each stored number is read freely at most k times, add k·w to the charge that created it. That needs a counting argument in every algorithm, so I prefer rules 2 and 3.

**The same hole elsewhere:** `clone()` copies all digits **and** takes memory. `BigInt`'s representation derives `Clone`, and the handoff lists no charge for it. The same goes for printing and hashing, if they are added.

**Zero operands: a trap both documents miss.** With the handoff's formulas, adding zero (0·2^0) to 1·2^(10^6) spans a million bits and charges **31,268** units for no work. Adding zero to 1·2^(2^33) is refused with **`Range`**, although the answer is the other operand. The reply asks to handle zeros first, but only for the parity rule. **The range check and the cost need the same early exit.**

---

## 7. Question 6: positive costs, and the constant 16

**Positive costs matter for two reasons:**
- A loop that charges on every pass must end once the budget is spent. With whole-number charges of at least 1, a budget W allows at most W operations (W/16 with the fixed part).
- In the turns, a method with free steps would be chosen forever and the other would never run.

Every version 0 figure is at least 16, so this holds already. It is worth stating as a theorem. Totals must stop at the largest value and never wrap, as `plus` and `Counting` in the numerics crate already do.

**The constant 16 fits.** Bands on S5 up to 1,000 bits, for different fixed parts:

| Fixed part | Products | Sums, exponents apart, no shortening | Sums, equal exponents, shortest | Together |
|---|---|---|---|---|
| 0 | 16.0 | 3.65 | 4.94 | 16.0 |
| 8 | 1.90 | 1.50 | 1.59 | 2.13 |
| 12 | 1.39 | 1.24 | 1.35 | 1.75 |
| **16** | **1.12** | **1.07** | 1.39 | 1.52 |
| 20 | 1.28 | 1.06 | 1.42 | **1.42** |
| 24 | 1.47 | 1.12 | 1.50 | 1.59 |

16 is best for products, and 20 is slightly better over the three kinds together. The difference is within the noise of a table with whole nanoseconds, so I would keep 16 until N4. For products one unit is about 2.4–2.8 ns, so 16 units are about 40 ns, which matches the 45 ns of the smallest product.

---

## 8. Question 7: better ideas

**From published sources (opened)**
1. **Least of the methods' costs, with both unbalanced bounds** (Brent and Zimmermann, book). *Do now, provisionally:* the formula in section 3.2.
2. **Piecewise fit on relative error, refined until a bound holds** (Peise and Bientinesi; Peise's thesis). *At N4:* measure on a quiet machine, keep the minimum or median, split where the error is too large, and freeze the integers. If min-of-three misses the agreed band, a table with straight lines between entries is the next step. It needs no square root, and monotone entries make monotone charges.

**My own derivations, not published as far as I found; simulated only**

3. **Report the rate per method, not only per operation.** Since the bound is 1 + c with each method's average rate, N4 and X2 should report ns per unit for *Dsc as a whole* against *the filter as a whole* on the 18 polynomials. That number bounds the turns directly.
4. **Use proved lower bounds on the work left.** Rule: run the method with the smaller (work so far + proved lower bound on its remaining work), where that bound is at least its next step. The proof of 5.2 carries over unchanged, so the bound stays 2T. The roadmap's rule and the hand-over's "Dsc alone up to the filter's least possible work" are both special cases. In simulation with bounds of random quality the average ratio fell from 1.59 to 1.10; the gain on real inputs depends on how good the bounds are. The filter already has one: its first Graeffe steps depend on the degree only.
5. **Charge squares separately** (section 3.5), and add an exact square to N1's operations.

**Expectation, neither measured nor sourced**
- Charging shapes with a very long and a short operand above a million words will need a cache term or a wider band.
- A band of 1.5 over products alone looks reachable. Over all operations, including squares and equal-exponent sums, it needs a separate figure for each kind.

---

## 9. Not verified

- Absolute product times above 24,576 words in Chrome, and cache effects there.
- Lopsided products whose shorter operand is longer than 117 words (8 : 1) or 1,720 digits (3 : 2 and 2 : 1).
- The time of `==`, `compare`, `clone` and shifts.
- "Equally easy to prove in Lean 4".
- For the papers marked "preprint version opened", I did not compare the text with the published version.

## 10. Papers I could not open

HAL answered document requests with a bot check, ScienceDirect with an error page, and the other sites are outside this session's network settings. Nothing above relies on these papers.

| Paper | Where | What I wanted to check |
|---|---|---|
| P. Gaudry, A. Kruppa, P. Zimmermann, *A GMP-based implementation of Schönhage–Strassen's large integer multiplication algorithm*, ISSAC 2007, pp. 167–174 | https://hal.science/inria-00126462v2/document ; DOI 10.1145/1277548.1277572 | How it tunes the transform length by size; whether its time curve is smooth or stepped; its timings to millions of words and any cache model |
| A. Kruppa, PhD thesis, Nancy, 2010 (on integer multiplication and factorization; exact title not checked) | https://hal.univ-lorraine.fr/tel-01748662v1/document | The same, in more detail |
| Y. Azar, A. Z. Broder, M. S. Manasse, *On-line choice of on-line algorithms*, SODA 1993, pp. 432–440 | ACM/SIAM proceedings | The original proof that w is optimal, and whether it treats indivisible steps |
| D. G. Kirkpatrick, *Hyperbolic dovetailing*, ESA 2009, Springer LNCS 5757 | DOI 10.1007/978-3-642-04128-0_46 | Bounds when both methods succeed; whether step sizes are treated |
| M. Luby, A. Sinclair, D. Zuckerman, *Optimal speedup of Las Vegas algorithms*, Information Processing Letters 47 (1993), pp. 173–180 | DOI 10.1016/0020-0190(93)90029-9 | Exact statement for restarts (low priority, our methods are deterministic) |
| C. P. Gomes, B. Selman, *Algorithm portfolios*, Artificial Intelligence, 2001 | https://www.sciencedirect.com/science/article/pii/S0004370200000813 | Whether any bound is given for one instance |
| J. van der Hoeven, *The truncated Fourier transform and applications*, ISSAC 2004, pp. 290–296 | ACM; author's site texmacs.org | The exact operation count by length, for the n log n piece |
| P. Goyal, H. M. Vin, H. Cheng, *Start-time fair queueing*, IEEE/ACM Transactions on Networking, 1997 | Technical report: https://www.cs.utexas.edu/ftp/techreports/tr96-02.pdf | Network scheduling by "finish tag" resembles our rule with packets as steps; I wanted its bound in terms of the largest packet |
