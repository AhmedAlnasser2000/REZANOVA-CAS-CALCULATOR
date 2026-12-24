# Large answers with many algebraic roots: our design, our measurements, and eight questions

Date: 2026-12-24. For an outside reviewer. This follows your third review, on unfolding problems and tidying answers.

**You do not have our code, and you do not need it.** Everything relevant is described here. If an answer depends on a detail that is missing, state your assumption or ask us. Please do not guess how our code works.

**Nothing in §3 and §4 is built in the product yet.** The numbers come from trials on a scratch copy of the real engine. Your review decides whether it is built this way.

**What we ask for, most important first:**
1. a way in which the design of §3 could accept a wrong answer as proven;
2. a sound and cheaper way to do what §4 describes;
3. answers to the questions in §6.

## 1. Background

REZANOVA solves equations, inequalities and systems exactly, over ℝ or ℂ, in the user's browser. The engine is our own Rust code, compiled to WebAssembly. We use no outside mathematics libraries, and only exact arithmetic or intervals with proven bounds decide anything.

A separate step, the **checker**, checks each answer. An answer gets one of four statuses: verified exactly (proven, and nothing missing), tested but not proven, not checked, or failed.

An answer is written as a structured **document**. The document is then read back and compared with the solver's result, so a mistake in writing is caught. The rows on the screen are made from the document.

**How an algebraic number is stored today:** its minimal polynomial with integer coefficients, and a region that holds exactly one of its roots. For a real root the region is an interval with rational ends, for a complex root a disk.

**Limits.** A document may hold 10,000 values (numbers, texts, lists and objects, all counted) and 640,000 bytes. A run may use 20 billion units of work. A unit is roughly one operation on a machine word, counted by the engine itself, so results do not depend on the computer. A billion units take about 3 to 6 seconds on our test computer, compiled for it directly; in the browser it is slower.

## 2. What was done since your third review

It is all built, merged, and in use:

- **The checker unfolds a problem itself,** with the tables you reviewed. Of the 82 recorded answers that were only "tested", 69 are now proven. The 13 others stay "tested".
- **Your missing conditions are in the tables,** and your demand for all n roots over ℂ is in the method.
- **The gap you found** in comparing two lists of cases was real: a new case could claim values that no old case covered. It is closed.
- **Repeating answers** are compared by links between families that are found with digits and then proven for every k.
- **Tidying:** values, conditions and lists of cases are shorter. "Letters count double" is the measure, as you proposed. Each tidied answer is proven to say the same as the first one, or it is not used.
- **Your test problems and wrong answers** are tests now. Of 5,437 deliberately wrong answers, none is accepted as proven.
- **The terms of a sum** always stand in one order.

This handoff is about the last part: **large answers**.

## 3. The problem and the design

### 3.1 The problem

Eight problems of our benchmark are solved and checked, and then refused, because the document is larger than 10,000 values. Over 90 % of such a document is the same polynomial, written again for every root.

We measured with the limit off. "Once" means that each different polynomial is stored once, as a list of coefficients.

| Problem | Roots written | Different polynomials | Largest degree | Values now | Once | Bytes once |
|---|---|---|---|---|---|---|
| S₆(x) = 0 (minimal polynomial of √2 + √3 + √5 + √7 + √11 + √13) | 64 | 1 | 64 | 17,246 | 1,249 | 17,341 |
| Katsura-5 | 84 | 6 | 30 | 21,515 | 1,996 | 28,248 |
| Katsura-6 | 190 | 14 | 54 | 77,622 | 4,465 | 74,511 |
| Katsura-7 | 336 | 8 | 126 | 346,088 | 7,753 | 240,627 |
| Chandrasekhar-5 | 80 | 5 | 16 | 11,634 | 1,325 | 23,915 |
| Chandrasekhar-6 | 192 | 6 | 32 | 52,336 | 3,005 | 66,913 |
| Chandrasekhar-7 | 448 | 7 | 64 | 236,654 | 6,845 | 218,494 |
| Bacillus subtilis (10 unknowns) | 120 | 10 | 44 | 44,893 | 2,874 | 141,173 |

All eight then fit today's limits. So the limits stay as they are.

### 3.2 Storage

- The document gets a list of polynomials, each as its integer coefficients. A root names its polynomial by its number in the list, and keeps its own region.
- The reader rebuilds each polynomial once. For each polynomial it proves that it is primitive, has a positive leading coefficient and is irreducible over ℚ. For each root it proves that the region holds exactly one root of its polynomial.
- Then the whole answer is compared with the solver's result, as today.
- We will test documents that were tampered with: another number, a changed coefficient, a polynomial left out, two numbers exchanged.

### 3.3 What the user sees

- A polynomial that two or more roots share, and whose text is longer than 40 characters, gets a name. Each root says "the 2nd smallest real root of p₁", and p₁(x) = … stands once at the end.
- A polynomial longer than 300 characters is folded: "p₁: a polynomial of degree 64", with a button to show it.
- The page draws rows and long polynomials in small steps, so that it never freezes. Today it freezes for 4.4 s on the 64 roots of S₆; with the names it needs 0.6 s.

The owner of the project has decided this part. We list it so that you know the whole.

## 4. The cost of reading an answer back

While measuring we found waste, not a wrong result. For each root, the reader isolated all roots of its polynomial again, the complex ones too, and each root's digits were found six times. Without that, eight problems give exactly the same documents and rows with less work: Bacillus 11.9 → 3.2 billion units, Katsura-6 2.2 → 0.8, Chandrasekhar-7 9.2 → 6.4. Katsura-7 used to reach the work limit. Now it finishes with 19.5 of 20 billion units, which is too close.

**What remains is mostly the proof that each polynomial is irreducible.** Work in millions of units, for one polynomial:

| Problem | Degree | Digits of the largest coefficient | Irreducible, today's way | Isolating the real roots | Real roots |
|---|---|---|---|---|---|
| Katsura-6 | 54 | 67 to 76 | 27 | 5 to 8 | 24 |
| Katsura-7 | 126 | 176 to 201 | 482 | 105 to 193 | 42 |
| Bacillus | 44 | 150 to 347 | 42 to 150 | 6 to 24 | 12 |
| S₆ | 64 | 41 | 165 | 17 | 64 |
| Chandrasekhar-7, six polynomials | 64 | 245 to 294 | 106 to 109 | 41 to 73 | 64 |
| Chandrasekhar-7, the seventh | 64 | 565 | 1,334 | 74 | 64 |
| Application d1 | 48 | 631 | 740 | 24 | 16 |

**Today's way:**
- Three primes are tried. When the best one gives few modular factors, the polynomial is factored modulo that prime, lifted by Hensel's method to a coefficient bound, and the factors are recombined (Zassenhaus).
- When there are many modular factors: deflation, up to ten primes with Musser's sets of possible degrees, then van Hoeij's method with LLL.
- So the cheap test with sets of possible degrees runs only in the second case.

**A trial: the sets of possible degrees first,** with up to 30 primes. For each prime, the degrees of the modular factors give all degrees that a true factor could have. When only 0 and n are left in the intersection, the polynomial is irreducible.

| Polynomials | Result | Work of the test, million units |
|---|---|---|
| Katsura-6, degree 54 | proven after 3 primes | 11 (27 before) |
| Katsura-7, degree 126 | proven after 4 primes | 207 (482 before) |
| Bacillus, degree 44 | proven after 7 primes | 13 (42 to 150 before) |
| d1, degrees 12 and 24 | proven after 4 and 9 primes | 0.2 and 2.3 (0.6 to 1.6 and 9 to 32 before) |
| d1, degree 48 | **not proven:** 0, 24, 48 stay possible | 60 |
| Chandrasekhar-7, all seven, degree 64 | **not proven:** 0, 24, 40, 64 stay possible | 71 |
| S₆, degree 64 | **not proven:** every even degree stays possible, as expected | 20 |

With this test first, Katsura-7 would need about 17 of its 20 billion units.

**An observation we have not used yet.** The polynomials of one system belong together. In Chandrasekhar-7, all seven coordinates of a solution have degree 64, and all lie in the same field ℚ(θ) of degree 64. So one hard proof of irreducibility might carry the six others.

## 5. Ideas we see ourselves

Please correct them.

1. **One proof per field.** Let P be proven irreducible of degree D, with a root θ. Let q have degree D, and let α = h(θ) be a root of q, with h over ℚ. If θ is also a polynomial in α, then ℚ(α) = ℚ(θ), so α has degree D and q is irreducible up to a constant. To check this we need h and its inverse, or another cheap proof that α generates the field.
2. **Weaker demand.** For the statement "x is the 2nd smallest real root of p" to be true, p need not be irreducible. It is enough that p is square-free and that the region holds exactly one root. Irreducibility is used where two algebraic numbers are compared: the same minimal polynomial and the same root mean the same number. Perhaps the reader could demand less and compare in another way.
3. **A certificate from the solver.** The solver has proven irreducibility once already. It could hand over the primes it used, and the checker would only repeat the last step. For polynomials like S₆ no such short certificate is known to us.

## 6. Questions

1. **Sharing (§3.2).** Can a document with shared polynomials be accepted although an unshared one would be refused? Is there a tampering that our tests in §3.2 miss?
2. **Idea 1.** Is it sound as written? What is the cheapest exact proof that α = h(θ) generates ℚ(θ), when h is known? We think of: the characteristic polynomial of multiplication by α modulo one prime being square-free. Is that enough, and what exactly must hold for the prime?
3. **Idea 2.** Where would dropping irreducibility make something false: the rank of a root, comparing two numbers, a closed form such as (1 − 2√2)/14 beside the polynomial, or the count of solutions?
4. **Idea 3.** Which short certificates of irreducibility over ℚ exist that can be checked much faster than factoring, and for which polynomials do they not exist? We know Eisenstein's criterion, sets of possible degrees, a prime modulo which the polynomial stays irreducible, and Pratt-like certificates from values f(m) that are prime or nearly prime. Please say for each whether it helps when the Galois group is imprimitive.
5. **The leftover degrees.** For d1 (0, 24, 48) and Chandrasekhar-7 (0, 24, 40, 64), can the possible factorizations be excluded more cheaply than by full lifting? For example by combining degrees with other invariants modulo p, or by lifting to a much smaller bound when only one split is possible.
6. **How many primes** are worth trying before the expensive way, and is there a sound reason for a fixed number, not a measured guess?
7. **Isolation.** Each region is proven to hold exactly one root by isolating all real roots of the polynomial again. The regions of all its roots are in the document. Is it enough to count the real roots once, for example by Descartes' rule with the known regions, and to check one change of sign per region?
8. **What would you drop** from §3, or do in another way?

## 7. How to answer

- Start with the most important correction, then go by question number.
- For each claim that something is wrong, give a concrete example. If you have none, say that it is a doubt and not an error.
- For each method, say whether it is **sound** (it never accepts a wrong answer), and for which class it is **complete**.
- For each citation, say whether you checked it or recall it from memory. A missing citation is better than a doubtful one.
- If you computed something, give the input and the tool. If you did not run it, please say so.
- Give costs as a count of operations in the degree and the size of the coefficients, not as "fast" or "10 times".

We will check every point against the literature and by our own computation before using it.

## 8. Literature we have in mind

**From memory; not checked for this handoff.** Please tell us which of these your answers depend on, and what we should read instead or as well. The project's owner can bring papers that we cannot open.

- D. R. Musser, "On the efficiency of a polynomial irreducibility test", Journal of the ACM, 1978 (sets of possible degrees).
- M. van Hoeij, "Factoring polynomials and the knapsack problem", Journal of Number Theory, 2002.
- H. Cohen, "A Course in Computational Algebraic Number Theory", Springer, 1993 (minimal and characteristic polynomials, subfields).
- J. von zur Gathen, J. Gerhard, "Modern Computer Algebra", Cambridge (factoring over ℤ, and its cost).
- F. Rouillier, P. Zimmermann, "Efficient isolation of polynomial's real roots", Journal of Computational and Applied Mathematics, 2004 (Descartes' rule).
