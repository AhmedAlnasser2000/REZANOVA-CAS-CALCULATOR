# NUMERICS N2: the outside review, checked

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

The reply: `gemini-review-reply.md`, brought by the owner on 2026-12-24. Every claim below was checked by calculation, by our own test (`check1.py.txt`, `check2.py.txt`, the Chrome trial) or in the paper itself. **No ball of the draft missed its exact value;** the review found bounds that are wider than promised, not wrong ones.

## Right, and adopted

| Point | How it was checked |
|---|---|
| **The grid of the radii in long sums** is too coarse. The excess can reach (3n − 1)·2^−29: 5.1 times 2^−20 at n = 870. With the grid 2^(F − 35) it is 0.32 times | Test and calculation. The sums still fit in 64 bits, for up to 2^26 products instead of 2^30 |
| **Division:** Q = up30(up30(\|a\|) ÷ dn30(\|b\|)) instead of the rounded quotient. The draft exceeds 2^−20 below about 21 bits; the new one stays under 0.012 times 2^−20 at every precision tried, 2 to 128 bits | 2,500 divisions for each of ten precisions; no miss in either version |
| **Two tops near 2^62 overflow an `i64`** when added | Calculation: 2·(2^62 + 2^28) > 2^63. As in N1's product, the exponents are checked against the range first; then the sum fits, without `i128` |
| **Near the lowest exponent** the far-apart rule must not build a number 2^(K − 1) of its own | Calculation. The rounding function takes the tiny part as a flag |
| **A tiny radius part counts at least 1 unit,** also when its shift is 64 or more | Test; for the Rust code |
| **Comparison needs the "inexact" flag** at the edge | Test: decided for \|b − a\| = bound + 2^−1000, undecided at the bound |
| **a = 0 in a quotient, all products 0, all radii 0** come first | Test |
| **q + 6 bits are enough for log₂ for every q** | His sum recalculated: at most 0.59·2^−q. q + 4 would do (0.86) |
| **Theorems to add:** sign and comparison are decided whenever they can be; the accuracy of log₂; the bound of `Rounded`'s long sums; success whenever the stated conditions hold | Read against the draft's §8 |
| **Tests to add:** exponents near ±2^62, bigint's functions at the digit and method limits, \|a\| = r, sums that cancel to 0 | Read against the draft's §9 |
| **For the proofs:** both windows are proved equal to one abstract sum, not to each other; log₂ first with powers of rational numbers | Our Python check of log₂ already works that way |

## Not adopted

| Point | Why |
|---|---|
| **Cutting off instead of rounding to nearest for balls** | The "20 to 60%" is one rounding alone. Over a whole ball product it is 4 to 17% (Chrome, SIMD), and a long sum rounds once. One rule for balls and rounded numbers is one proof |
| **Middles that are not in the shortest form** | Against cutting off in the shortest form it saves 7 to 22% of a single product (Chrome, SIMD). It would also give up the rule that equal numbers have equal fields, which the owner decided for N1, and need a second number type |
| **"The log₂ bound is wrong just below a power of two"** | Not in our rule: the power of two is split off after rounding. Tested |
| **The price of a long sum in two charges** | One charge stays, with a part for reading the sizes. The list is in memory already, and reading its sizes costs a small part of the products. A second charge would change N1's rule that a refused operation has cost nothing |
| **A centred quotient, a second pass after cancellation** | The review advises against both, and we agree |
| **Shorter middles for wide balls** | Later (N3), as the review says too |

## Its suggested functions

All formulas hold (6,000 to 24,000 cases each). What N2 takes is settled with Graphing and Integration:
- **In N2:** a ball from two end points, "contains a number", "may be 0", −x, the size of a ball from below and above (30 bits), the nearest integer.
- **With N3:** x². It is narrower than x·x only for wide balls: at most 1.5 times when 0 is outside, 2 times when it is inside.
- **On request:** overlap, "contains a ball", |x|.

## Its sources

| Source | Finding |
|---|---|
| Nguyen and Stehlé 2009 | We have the paper. The rounding model and the error bound are there, but in Theorem 3 and its proof, not in "Lemma 2 & Theorem 2" |
| Van der Hoeven 2009, "§3.2, Remark 3" | We have the paper. **It has no Remark 3,** and we did not find the statement about short middles in it |
| Bui, arXiv 2610.00387, Theorem 1 | Exists; a preprint. Already in the roadmap for N3 |
| Van der Hoeven, Lecerf, Minondo 2025 | Exists (hal-05105518). HAL calls it a preprint |
| Rump, *Fast and Parallel Interval Arithmetic*, 1999 | Exists; the abstract states the factor 1.5. Not needed, because the centred quotient is not used |
| Majithia and Levan 1973 | Exists. Text not seen |
| Rump, *Verification of positive definiteness*, 2006 | Exists as cited; the author's site has a free PDF |
| Chang and Stehlé, *Rigorous perturbation bounds of some matrix factorizations*, 2010 | Exists as cited; theorem numbers not checked (he says so himself) |
| Roux, *Formal Proofs of Rounding Error Bounds*, J. Autom. Reasoning 57, 2016 | Exists, free on HAL (hal-01091189); it treats an automatic check of positive definiteness. "(Cholesky)" is not in its title |
| *H-LLL* | **Cited wrongly:** the authors are Morel, Stehlé and Villard, ISSAC 2009, pp. 271–278 |

## Its advice for Integration

Factor the matrix in `Rounded`, and certify the result afterwards, instead of doing the whole factorization in balls. We did not test his claim that radii grow badly in balls; he marks it as expected, not proved. **It is Integration's method, so the advice goes to Integration** with the sources above (`to-graphing-and-integration.md`). N2 serves both ways: long sums exist for balls and for `Rounded`.

## The rules after the changes

397,634 checks against exact fractions without a miss. The excess of every radius stays under 1.5·10⁻⁸, division included, at all precisions from 2 bits. Five of six planted mistakes were caught by random checks; the sixth, a divisor rounded up instead of down, needs the chosen cases of `divup.py.txt` (161 of 75,728 show it; the right rule misses none).

## Found on the way

**A single ball product takes 5 to 7 times as long as its bare product at 64 bits** (Chrome, trial code). Most of it is reading the top 30 bits of a middle, which today needs a whole shift and new memory. A function of bigint that reads the top bits without memory would help every single ball operation. Long sums in `Fixed` do not have this problem.
