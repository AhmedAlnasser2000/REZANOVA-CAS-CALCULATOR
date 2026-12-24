# Evaluation of Gemini's fourth review: large answers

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


Date: 2026-12-24. The review is in `gemini-review-2.md`, its handoff in `gemini-handoff-2.md`. Gemini ran no code and says so. Its examples were run on the real engine, its tampered answers were given to the real checker, and its best idea was tried on a scratch copy.

## 1. Summary

- **No wrong answer is accepted today, and none is shown with a wrong rank.** Its two "soundness flaws" describe programs that ours is not.
- **Its question "has the checker already proven this?" is the most useful line.** The answer is yes. Remembering what a run has proven makes reading an answer back almost free, with no certificate at all.
- **Adopted:** strict rules for the list of polynomials, more tampering tests, and a neutral letter where several unknowns share a polynomial.
- **Not needed:** its certificates, the resultant identity, square-free reading, and the ball test for roots. All of them replace a proof that no longer has to be repeated.

## 2. The three "defects"

| Claim | Verdict | Evidence |
|---|---|---|
| The rank of a root is found among the roots in the answer, so x⁴ − 4x² + 2 = 0, y² = x would say "1st" and "2nd" | **Wrong about our engine, right as a trap** | The engine says "the 3rd smallest" and "the largest". It counts all real roots of the polynomial. Three more problems with left-out roots are right too. The example becomes a test |
| My question 7 took for granted that all roots of a polynomial are in the document | **Right** | They are not, when the problem leaves some out |
| A polynomial written twice in the list could make one root look like two | **Doubt, as it says itself** | Roots are compared by coefficients and region, never by a number in a list. Forbidden anyway: cheap, and it closes the whole class |
| Irreducibility is proven twice | **Right, and the main result** | §3 |

## 3. What a run has already proven

Every polynomial in an answer is a factor that our own factoring returned, and it is proven irreducible there. The reader then factored it again **with the same code**, so nothing independent was gained. The display also isolated all roots again, although the run had them.

Tried on a scratch copy: each factor found is remembered as irreducible, and the display gets the roots that the run has found. A polynomial that this run has not proven, as in a tampered document, still gets the full proof.

| Problem | Today | With the first savings | With remembered facts |
|---|---|---|---|
| Bacillus | 11.9 | 3.2 | 2.0 |
| Katsura-6 | 2.24 | 0.81 | 0.53 |
| Katsura-7 | stops at 20 | 19.5 | 13.4 |
| Chandrasekhar-7 | 9.2 | 6.4 | 3.7 |
| d1 | 10.6 | 6.8 | 5.2 |
| S₆ | 0.43 | 0.40 | 0.20 |

Billion units. The documents and the rows are identical in all ten problems tried (these six, Katsura-4 over ℝ and ℂ, Eco-6 and Cyclic-5 over ℂ). For Katsura-7 the comparison is with the trial that first finished it.

## 4. Its tampered answers, on today's checker

| Tampering | Result |
|---|---|
| y of two points exchanged (its "tuple pairing") | refused |
| one point twice, another lost | refused |
| the interval of one root given to another | refused |
| the ends of an interval exchanged | refused |
| an interval over two roots | refused |
| a negative radius; a disk moved to the conjugate root | refused |
| the intervals of two roots exchanged | accepted, and rightly: it is the same set of solutions |

- **Overlapping intervals of different roots:** two roots are compared by a change of sign on the common part, never by overlap.
- **A disk that touches the real line:** a complex region must be exactly the one our isolation gives, so such a disk is refused.
- **Its new cases for the list** (a polynomial twice, one that no root uses, degree 0, a leading zero, a number written as "+2" or "02", a number outside the list) become tests.
- **Two readers that disagree about a text** (doubled keys): no answer is read from a text today. A point for the gate that saves answers (History).

## 5. Its other answers

| Claim | Verdict | What we do |
|---|---|---|
| One proof per field: the characteristic polynomial modulo one prime must be square-free, not only q | **Right,** and its counterexample is right (t⁴ − 2, α = √2, q = (x² − 2)(x² − 3); computed) | Not needed now |
| Descartes' rule gives only an upper bound: x⁴ − 2x³ + 4x − 3 | **Right.** The engine finds its two real roots, 1 and −1.359304 | Our isolation does not rest on the bound alone |
| When all d roots are real, d changes of sign are enough | **Right,** and short | Not needed: nothing is isolated twice now |
| A certificate for every irreducible polynomial from van Hoeij's lattice | Plausible, not checked | Not needed. It would matter for answers from outside |
| A fixed number of 30 primes is not sound economics; stop when nothing shrinks, or at a share of the fallback's cost | **Right** | Kept for a later gate on factoring |
| 52 million units per prime is too much: small primes and the Frobenius matrix | Plausible, not checked. Our primes have the size of a machine word | Kept for a later gate on factoring |
| Print shared polynomials as p₁(t) | **Right where several unknowns share one.** With one unknown, p₁(x) reads better | Adopted for that case |
| Keep today's limits; one list for every root's polynomial, also when used once | **Agrees with the design** | – |

## 6. Literature

Nothing in part 5 rests on its references now, so none was looked up. Its marks "checked" are its own.
