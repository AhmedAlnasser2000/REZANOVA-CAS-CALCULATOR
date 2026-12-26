<!-- Written by a reader (subagent of the numerics session, claude / claude-sonnet-5-6 / sonnet-5.6), 2026-12-24. What the session checked itself: ../gemini-review-check.md. -->
# Sign of a polynomial at a dyadic point, and root refinement: check of the outside reviewer's advice

2026-12-24. Covers the reply's important point 2, Q11, Q12 and "Better Machinery" items 2, 3, 5.
Labels: **[paper]** = read in a document I opened, **[derived]** = my own algebra, **[tested]** = small experiment,
**[expect]** = my expectation, unproved. PDFs are in `<trials>/lit/sign2/pdf/`.
Page numbers are PDF page numbers of the arXiv / Dagstuhl versions, not of the journal versions.

## 0. Bottom line

- "Do not run exact Horner to get a sign; evaluate approximately with growing precision" is **right** and is what the
  published certified methods do.
- "First prove P(x) != 0 by the rational root test, then double the precision" is **mathematically right**.
- But the precision bound is **wrong as stated**, "never 108 million bits" is **overstated**, ">99.999 %" is
  **unsupported**, the cited theorem number is **wrong**, the "simplest dyadic" rule is **wrong**, and the claim for
  Imbach-Moroz is **not supported** by the paper.
- The reply misses the main published device: the isolation and refinement algorithms **move the evaluation point**
  (admissible points; "at most one of the signs may stay unknown"), so they never have to prove that a value is zero.

## 1. Claims

| # | Claim of the reply | Verdict | Evidence |
|---|---|---|---|
| 1 | Exact Horner at x = m*2^-66000 gives 900 x 120,000 = 108 million bits | **Wrong as written** (mixes two numbers); order of magnitude right | Q1. k = 66,000 gives about 59.4 M bits. 108 M needs k (or mantissa length) = 120,000. |
| 2 | "~13.5 MiB per step" | **Wrong in detail** | 108e6 bits = 13.5 MB = 12.9 MiB, and it is the *final* size; step i has about i/900 of it. |
| 3 | O(d^2 * tau_x) work | Right only as soft-O with quasi-linear multiplication | With schoolbook products Theta(d^2 * tau_x^2) bit operations. Q1. |
| 4 | e = -k < 0, P(m/2^k)=0 => v2(a_d) >= k and \|m\| <= \|a_0\| (a_0, a_d != 0) | **Right** | Rational root theorem; even m divides a_0. [derived][tested] |
| 5 | e >= 0: P(m*2^e)=0 => v2(a_0) >= e and \|m\|*2^e <= \|a_0\| | **Right** (x = 0 handled apart, as the reply says) | [derived][tested] |
| 6 | The test costs O(1) | Right in the degree and in the length of x | v2(a_d) once per polynomial and one size comparison. |
| 7 | "certifies P(x)!=0 ... for >99.999 % of deep points" | **Unsupported** | No data, source or distribution of points. What is true is stronger and not a percentage: **every** point with k > v2(a_d) is certified nonzero; with coefficients of <= t bits, every point with k > t. If a_d carries a large power of 2 (e.g. after x -> x/2^j) the test says nothing for k <= v2(a_d). [derived] |
| 8 | Once P(x)!=0, doubling the precision ends with the sign | **Right** | SM Theorem 5(b), p.8-9. Q3. |
| 9 | "exact sign at precision O(log2(1/\|P(x)\|))" | **Wrong** (terms dropped) | SM: "a precision of O(tau_P + n log M(x0) + M(y0^-1) + log n) bits", M(z)=max(1,\|z\|). Q3. |
| 10 | "never 108 million bits" | **Overstated** | True for typical points. Worst case is of order (cluster multiplicity) x (depth), up to order n*k. Q3. |
| 11 | Sagraloff-Mehlhorn, JSC 73, "Thm. 2(b)" | **Wrong number** | In arXiv v2 it is **Theorem 5(b)**; Theorem 2 is the complexity of isolation and has no part (b). KRS p.5 footnote 6 cites the journal version as "[19, Thm. 5 (b)]". |
| 12 | KRS, ISSAC 2016, arXiv 1605.00410 as source | Citation exists; **weak support** | KRS states a bound on the *output* accuracy rho (p.5) and leaves working precision to SM; its implementation picks points at random. |
| 13 | Division test: q_{d-1}=a_d/2^k, q_{i-1}=(a_i+m*q_i)/2^k, root iff all exact and a_0+m*q_0=0 | **Right** | Q4. [derived][tested, 198,811 cases] |
| 14 | "first non-divisible step proves P(x)!=0" | **Right** | Q4. |
| 15 | "quotients bounded by Mignotte's factor bound (about size(P))" | Holds only when x is a root, and is weaker than the truth | For a root: \|q_i\| <= d*max\|a\| / max(2^k,\|m\|). For a non-root, q_i can grow like \|x\|^d before the failure. Q4. |
| 16 | Binary splitting gives the exact value in soft-O(d*tau_x) | **Right** given quasi-linear multiplication [expect for constants]; not needed for signs | The output already has about d*tau_x bits. |
| 17 | midpoint, neg, abs, floor_log2_abs wanted; fused a*b+c not needed | Midpoint **confirmed** as used; the rest is design opinion | Q5. |
| 18 | simplest_in_open_interval: the dyadic with maximal e (smallest \|m\|) is unique | Unique **if 0 is not inside** [derived] | Two odd m with the same maximal e would have an even one between. With 0 inside, "maximal e" is not defined for zero stored as 0*2^0. |
| 19 | ... and this is "Conway's Simplicity Rule" | **Wrong** | With integers in the interval Conway takes the integer of smallest absolute value. W. Johnson, arXiv 1107.5092, Def. 4.2.8, Thm. 4.2.9, p.77: "{10\|20} is 11 (rather than 15 as one might expect), because 11 is the simplest number between 10 and 20." Maximal e gives 16 in (10,20), and 8 in (2,10) where Conway gives 3. |
| 20 | "keeps ANewDsc/Dsc endpoints dramatically shorter" | **Unsupported**, and risky | No paper I opened uses this operation. ANewDsc chooses points where \|P\| is large, not where the number is short; replacing them loses the guarantee. |
| 21 | Item 5: Imbach-Moroz pwpoly "dramatically lower[s] the bit-lengths of dyadic evaluations needed in deep clusters" | **Not supported; [derived] no gain there** | It approximates with \|f - f_pw\| <= 2^-m * f~ (Thm 1.1, p.2), one point in soft-O(m(m+log tau)). It does not lower the precision m a given point needs, and its pieces have degree O(m): no degree reduction once m >= n = 900. |
| 22 | pwpoly venue "ISSAC 2023 / JSC 127, 2025" | ISSAC 2023 per HAL-derived records; JSC **not verified** | Only a catalogue record seen by web search. I opened arXiv 2302.06244v1. |
| 23 | Item 3: simplest dyadic "do now in N1" | No published need found | Rows 18-20. |
| 24 | Item 2: RRT + division + ball sign, "do now" | Sound, with four corrections | (a) multiply by sign(x)^r after stripping x^r, omitted in the reply; (b) precision formula, row 9; (c) isolation and refinement can avoid the zero test, Q6; (d) SM assumes square-free P. |

## Q1. Size of numbers in exact Horner [derived][tested]

P = sum a_i x^i, degree n, |a_i| < 2^t, x = m/2^k with m odd of s bits, so |x| < 2^(s-k).
Scaled Horner: R_n = a_n, R_j = R_{j+1}*m + a_j*2^(k(n-j)); r_j = R_j / 2^(k(n-j)).
|R_j| <= sum_{i>=j} |a_i| |m|^(i-j) 2^(k(n-i)) <= (n-j+1) * 2^t * 2^((n-j)*max(k,s)).
So **bits(R_j) <= t + ceil(log2(n-j+1)) + (n-j)*max(k,s)**; the final value is **n*max(k,s) + t + O(log n)**.
Random tests (n=900, t=100, k=s=6,600): excess over n*max(k,s) = 100 bits, so the bound is essentially attained.

| n = 900 | bits | MiB |
|---|---|---|
| k = 66,000, \|x\| <= 1 | 59.4 M + t | 7.1 |
| k = 120,000, \|x\| <= 1 | 108 M + t | 12.9 |

For |x| > 1, s = k + log2|x|, and the root bound gives |x| <= about 2^(t+1).

Cost with 64-bit words: step i multiplies about (i*k/64) by (k/64) words. Sum about n^2/2 * (k/64)^2: **4.3e11** word
products at k = 66,000 and 1.4e12 at k = 120,000 under the design's w(a)*w(b) charge. So "don't use exact Horner at
deep points" is correct. Papers agree: Kerber-Sagraloff (KS) p.3: "the function values can consist of up to d(tau + l)
bits"; Abbott p.4: f(x) "is likely to have an enormous denominator: more or less the n-th power of the denominator of x".

## Q2. Rational root theorem as a zero test

Right for k > 0 and for k <= 0 (rows 4-6). For k>0: 0 = 2^(kn)P = sum a_i m^i 2^(k(n-i)); mod m only a_0*2^(kn)
survives, so m | a_0; mod 2^k only a_n m^n survives, so 2^k | a_n. For an integer root z: z | a_0.

">99.999 %": nothing supports it (row 7).
[expect] A useful extra one-sided test: evaluate 2^(kn)P(m/2^k) modulo a few *fixed* machine primes. A nonzero residue
proves P(x)!=0 for any k, including k <= v2(a_d); a zero residue proves nothing. Fixed primes keep work counts
deterministic. Also [expect]: run the zero test only after the first low-precision evaluations fail.

## Q3. What is proved about precision

**[paper] Sagraloff-Mehlhorn (SM), arXiv 1308.4088v2, Theorem 5, p.8** (polynomial "as defined in (2)": real,
square-free, n >= 2, 1/4 <= P_n <= 1; tau_P = max(1, log max|P_i|); M(z) = max(1,|z|)). Symbols transliterated:

> "(b) Suppose y0 != 0. The algorithm stated in the proof of part (b) computes an integer t with 2^(t-1) <= |y0| <= 2^(t+1)
> with O~(n(tau_P + n log M(x0) + log M(y0^-1))) bit operations. The computation uses fixed-precision arithmetic with a
> precision of O(tau_P + n log M(x0) + M(y0^-1) + log n) bits."

(y0 = P(x0).) The "M(y0^-1)" in the precision is, going by the line above it and the proof, a misprint for
log M(y0^-1) (literally it would be 1/|y0|). Part (a): absolute error 2^-L needs input quality
O(tau_P + n log M(x0) + L + log n). The proof doubles the output accuracy L = 1,2,4,... until |y~0| >= 2^(2-L).
An integer polynomial must be divided by a power of two to meet the normalisation.

So the dropped terms are **tau_P + n*log max(1,|x|) + log n**. With n = 900 and |x| = 2^10 the middle term alone is 9,000 bits.

Floating (relative) precision form **[derived, standard]**: Horner or ball arithmetic with p bits errs by about
c*n*2^-p * sum|a_i||x|^i, so the sign is decided once p >= log2(sum|a_i||x|^i / |P(x)|) + log2 n + c.

**"Never 108 million bits".** For x = m/2^k with P(x)!=0 only |P(x)| >= 2^(-kn) is guaranteed, the same order as the
exact size. It is reached in order of magnitude: for (3x-1)^30 at x = (floor(2^1000/3) | 1)/2^1000,
log2|P(x)| = -30,000 [tested]. That example is not square-free, but near s close roots |P(x)| is about 2^(-s*k).
For a simple, well separated root p is about k (still >= 66,000 bits at k = 66,000), and ball arithmetic then saves a
factor of the order n/s over exact Horner. [derived]

**[paper] KRS** p.5, choosing a point: the loop "terminates with a precision rho that is bounded by
2 · (1 + log max(1, (max_i |P(m_i)|)^-1))"; rho is the accuracy of the values (|v~_i - v_i| < 2^-rho), not the working
precision. p.5 gives the whole predicate's demand: "O~(n + n log|a| + n log|b| + log|P(a)|^-1 + log|P(b)|^-1 + log||P||_inf)".
**Implementation trap [paper]:** KRS footnote 6: "Note that in [19, p. 54], there is a typo in the Admissible Point
algorithm: repeat ...until (loop (2)) should read repeat ...while." arXiv v2 of SM has the same "until" (p.9).

**[paper] KS** (arXiv 1104.1362v3): Lemma 3 (p.11) is an explicit bound for fixed-point interval Horner: for
|c| <= 2^(Gamma+2) the width is at most 2^(-rho+2)(d+1)^2 2^(tau+d(Gamma+2)). Lemma 5 (p.12): approximate bisection needs
precision at most 2 log(b-a)^-1 + 4 log(d+1) + 8d + 10 + 2(d+1)Gamma + tau + 2 Sigma_f. p.3: working precision O(d*tau + l)
instead of d(tau+l) bits for an interval of size 2^-l, which "certainly only applies to points whose distance to a root
is not much smaller than 2^-l". Lemma 3 is directly usable as a proof template for our fixed-point filter.

## Q4. The division test [derived][tested]

Assume d >= 1, a_0, a_d != 0, m odd, k >= 1 (so gcd(m,2^k)=1 and 2^k x - m is primitive).
- P(m/2^k)=0 <=> (x - m/2^k) | P over Q <=> (2^k x - m) | P over Z (Gauss's lemma). OK
- P = (2^k x - m)Q gives a_d = 2^k q_{d-1}; a_i = 2^k q_{i-1} - m q_i (1<=i<d); a_0 = -m q_0. The reply's recurrence
  and final check are right.
- The q_i are forced from the top, so one non-exact division means no integer Q exists, hence P(x)!=0.
- All divisions exact but a_0 + m q_0 != 0: also P(x)!=0 (the reply only implies this).
- k <= 0: divide by x - z, z = m*2^(-k): monic, ordinary Horner.
- After stripping x^r: sign P(x) = sign(x)^r * sign P~(x). **Missing in the reply.**
- Size when x is a root: q_i = sum_{j>i} a_j x^(j-i-1)/2^k = -sum_{j<=i} a_j x^(j-i-1)/2^k. Use the first form if
  |x| <= 1, the second if |x| > 1: **|q_i| <= d*max|a_j| / max(2^k,|m|)**. So one may stop with "not a root" as soon as
  |q_i| > d*max|a|. With that stop, after the filter (|m| <= |a_0|, k <= v2(a_d) <= t) every operand has about
  t + log d bits: about d small multiplications, whatever the depth of refinement.

## Q5. Exact operations on dyadic numbers in the papers [paper]

| Paper (opened) | Midpoint | Simplest dyadic in an interval | Admissible / random points | Other operations on points |
|---|---|---|---|---|
| Eigenwillig et al., bit-stream Descartes (Dagstuhl 06021 version) | only as an option: "Any α ∈ (0, 1) would work, but a choice near the middle guarantees linear convergence" (p.3) | no | random split m = αc+(1-α)d, α = u/K, K = 2^ceil(5+log n), u random in {K/4..3K/4} (p.8); global random translate (p.8) | averages of coefficients (de Casteljau); endpoints stay dyadic |
| Sagraloff, NewDsc (arXiv 1109.6279v1) | yes, m(I), with test f(m(I)) = 0 (p.8) | no | no (exact arithmetic) | Newton candidate snapped to a dyadic subdivision; dyadic endpoints (p.15, p.17) |
| SM (1308.4088v2) | yes (p.7; 0-Test p.13-14) | no | yes: Def. 7, multipoint m[eps] = {m+(i-ceil(n/2))eps} (p.9-10), 1-Test p.15, Newton-Test p.21 | grid m + i*eps, eps a power of 2 times w(I); approximate quotient P/P'; floor((lambda~ - a)*4N/w) |
| KRS (1605.00410) | centre of the multipoint | no | yes; implementation takes a *random* point of a finer grid, "pseudo-admissible" (p.8-9) | same Newton-Test (p.6) |
| Abbott, QIR (1203.1227) | bisection (a+b)/2 (p.1; N=4 step p.3) | no; only mentions replacing Newton iterates by values "having a simpler denominator of about the right size" (p.2) | no | grid x_lo + j*w, w = width/N; round(N f(lo)/(f(lo)-f(hi))); N <- N^2 or sqrt N; rational arithmetic |
| Kerber-Sagraloff, AQIR (1104.1362v3) | yes, 3 quarter points at once | no | not by that name: "at least 2" of 3 signs (p.7-8); 7 points around m* at +-w, +-7w/8, +-w/2, all but one (p.8-9) | rounding of an *interval* quotient N f(a)/(f(a)-f(b)); N squared / square-rooted |

Needed, then: midpoint, a + j*(b-a)/2^l, multiplication by small integers and powers of two, comparison, and
**approximate (rounded) division and floor to a grid** for QIR and Newton steps. The last is missing from the reply's
list. **No paper I opened uses a "simplest dyadic in an interval".** (Kobel-Sagraloff 1304.8069 p.15 also recalls QIR
and AQIR with the same operations.)

## Q6. Better published methods, 2016-2026

**Peer-reviewed**
- KRS, ISSAC 2016: ANewDsc inside a real solver; pseudo-admissible points (random), partial Taylor shifts for clusters
  (p.11), interval arithmetic with precision doubling. p.8: in the older solver it extends, "a heuristic can trigger exact
  computation". [expect] Randomness conflicts with "same work counts in any call order" unless the generator is fixed.
- Jindal-Sagraloff, ISSAC 2017 (opened arXiv 1704.06979): sparse polynomials only; not for dense degree 900.
- Imbach-Moroz (ISSAC 2023 per catalogue records): fast approximate evaluation at modest precision; no help in deep
  clusters (row 21).
- Moroz, arXiv 2102.04180 (venue not checked): for polynomials of bounded condition number. Deep clusters are the
  opposite case. Abstract and introduction only.

**Preprints**
- arXiv 2506.04436 (Ergur, Tonelli-Cueto, Tsigaridas; extends an ISSAC 2022 paper): average/smoothed analysis, no new
  sign method. Abstract only.
- arXiv 2206.08622 (Imbach-Pan): complex root clustering with evaluation oracles. Abstract only.
- arXiv 2611.15258, 2611.15307 (Nov 2026): control-theory papers; nothing new for this question. Skimmed.

I found **no** 2016-2026 work that improves certified sign evaluation of a dense integer polynomial near a cluster beyond
"interval Horner with precision doubling, points chosen away from roots". A few web searches only: not exhaustive.

**Expectations (unproved)**
1. Follow KS/SM and do not ask for the sign at one chosen point: evaluate several nearby points and allow one to stay
   unknown. Then isolation and refinement of square-free P need no zero test.
2. Keep the exact zero test (Q2 + Q4) for reporting exact dyadic roots.
3. In deep clusters evaluate a truncated local Taylor polynomial (degree about the cluster size), as KRS p.11 does.
   This should help more than any faster Horner.
4. Refinement cost at depth is about n multiplications of p-bit numbers. At p = 66,000 bits, n*w^2 with w = 1,032 words
   is about 9.6e8 charge units, against 4.3e11 for exact Horner.

## Papers not opened

| Paper | Link | Wanted to check |
|---|---|---|
| Sagraloff, Mehlhorn, Computing real roots of real polynomials, J. Symb. Comp. 73 (2016) 46-86, journal version | https://doi.org/10.1016/j.jsc.2015.03.004 ; https://pure.mpg.de/pubman/item/item_2076012 | theorem numbers, pages (blocked) |
| Eigenwillig, Real root isolation for exact and approximate polynomials using Descartes' rule of signs, thesis, Saarbrücken 2008 | https://publikationen.sulb.uni-saarland.de/handle/20.500.11880/26046 | split point choice (blocked) |
| Eigenwillig, Kettner, Krandick, Mehlhorn, Schmitt, Wolpert, A Descartes algorithm for polynomials with bit-stream coefficients, CASC 2005, LNCS 3718 | publisher version | journal text (I used the Dagstuhl version) |
| Mehlhorn, Sagraloff, A deterministic algorithm for isolating real roots of a real polynomial, J. Symb. Comp. 46 (2011) | https://people.mpi-inf.mpg.de/%7Emehlhorn/ftp/DeterministicBitstreamDescartes.pdf | deterministic split points, relevant to determinism (blocked) |
| Rouillier, Zimmermann, Efficient isolation of polynomial's real roots, J. Comput. Appl. Math. 162 (2004) | https://hal.science/inria-00071990 | dyadic operations (bot check) |
| Imbach, Moroz, journal version (JSC 127?) | not found | venue, changed results |
| Kerber, On the complexity of reliable root approximation, CASC 2009 | https://www.geometrie.tugraz.at/kerber/kerber_papers/k-otcorra-09-authprep.pdf | exact QIR analysis (not tried) |
| Sagraloff, root refinement using quadratic interval refinement, J. Comput. Appl. Math. | https://www.sciencedirect.com/science/article/pii/S037704271400510X | not tried (KS opened instead) |

Refused by this session's network settings: pure.mpg.de, people.mpi-inf.mpg.de, publikationen.sulb.uni-saarland.de,
inria.hal.science, cs.nyu.edu.
