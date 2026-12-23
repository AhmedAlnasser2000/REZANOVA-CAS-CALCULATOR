# Proving closed forms and repeating answers: what we built since your review, our next method, and nine questions

Date: 2026-12-23. For an outside reviewer. This follows your review of the same day, "REZANOVA Equation Verifier Design: Core Corrections, Mid-Solve Factorization, and Answers to §7".

**You do not have our code, and you do not need it.** Everything relevant is described here in mathematics. If an answer depends on a detail that is missing, state your assumption or ask us. Please do not guess how our code works or describe files you have not seen.

**What we ask for:**
- holes in the proofs we have already built (§2);
- mistakes in the method we are about to build (§4), above all a wrong answer that it would accept;
- answers to the questions in §5.

## 1. Background in five lines

REZANOVA solves equations, inequalities and systems exactly, over ℝ or ℂ, with letters, assumptions and quantifiers. A separate step then checks each answer. An answer gets one of four statuses:

- **Verified exactly:** two things are proven. Every claimed solution is one, and none is missing.
- **Tested, not proven:** every part passed an exact test at some point inside it, but at least one part has no proof.
- **Not checked:** no method applies, or the check reached its work limit. The exact reason is shown.
- **Verification failed:** there are exact values at which the answer and the problem disagree. They are shown.

## 2. What we built since your review

### 2.1 Your points

| Your point | What happened |
|---|---|
| A case can be shown as verified without a test | Right, and wider than you said. The grid of sample values is gone; lists of cases are now proven (§2.2) |
| The 46-second system | Your answer to it was right, but its cause was a discarded first attempt. That attempt now refuses before its work, for every order of the letters |
| Fast exact steps before CAD | Built: signs of irreducible factors, then an exact example, then CAD under a work limit |
| No real solution beside infinitely many complex ones | Built, with the proof of §2.3 instead of a separate statement |
| Pieces that hold only under their own condition | Built: a piece must satisfy each equation where its conditions hold |
| "Wrong" kept apart from "this method does not apply" | Built, as the four statuses above |

### 2.2 A list of cases, for one unknown with letters

1. **The cases cover every value of the letters exactly once.** All conditions are written as sign conditions on irreducible polynomials f₁ … f_k in the letters. Every combination of signs is visited. One that satisfies no case, or two cases with different answers, needs a proof that it cannot occur. The proof is a sign argument, then a search for an exact example, then CAD.
2. **Each case is right.** For degree 2 with leading coefficient a and discriminant D, we use 4a·p = (2ax + b)² − D. Every claimed end must be a root of p as an identity in the letters, and the signs of a and D follow from the case. One exponential or logarithm of the unknown is reduced to the same shape.

### 2.3 Regions, systems and higher degrees, over ℝ

The claimed answer is made of ends, coordinates and conditions. These are algebraic functions of the earlier variables, such as x = −√(1 − y²).

1. For each of them we compute a polynomial that has it as a root, by eliminating its radicals.
2. We decompose the space for the problem's own polynomials, with Lazard's projection, in the variable order of the answer. At the sample point of every cell, we compare exactly what the problem says with what the answer says. A difference is a contradiction with exact values.
3. If the projection already contains every irreducible factor of the answer's polynomials, then nothing about the answer changes inside a cell, so one test per cell is a proof. This is the usual case.
4. Otherwise we decompose again with the answer's polynomials added, and test again.
5. **Single points.** If a piece of the answer is one point, we leave its polynomials out of steps 3 and 4. Instead we check that each coordinate is one of the section values over the coordinates before it. The answer then changes at that one cell only, and the cell is tested.
6. **Equational constraint.** When an equation f = 0 is part of every branch of the problem, we use the reduced projection for it at the last variable. Then the answer's polynomials in the last variable must be factors of f, or step 4 applies.
7. If one of the answer's polynomials vanishes identically over a cell where it is used, we do not claim a proof.

### 2.4 Results

- We changed 356 right answers in 4,000 ways: an end, point or condition moved by 1/1000, a case or point removed, a bracket flipped, two cases exchanged. **None of the wrong answers came back as proven.** The checker refused 3,868 of the changed answers. 104 were still right, for example when the removed condition followed from the others. 20 reached the work limit, and 8 came back as "Tested".
- The diode equation of your last review, I = J(e^(qV/(kT)) − 1) + g(cv + b²) solved for V with J, q, k, T > 0 (nine letters), is now solved and proven in 0.6 s with under 2 MB. The old check ran out of memory at 4 GB.
- x² + y² = −1 and y² = x²(x − 1) are proven. The second one without its single point (0, 0) is refused, and the point is named.

## 3. The decision that leads to this handoff

Our recorded set has 1,777 different answered problems. With the honest statuses, 427 of them say "Tested, not proven", and many are basic:

| Kind | Problems | Example | What is missing |
|---|---|---|---|
| Repeating answers over ℝ | 86 | sin x = 1/2 | only a few periods are tested |
| Families over ℂ | 119 | eˣ = −3, so x = ln 3 + iπ + 2πki | only a few k are tested |
| All roots of a polynomial with letters, over ℂ | 72 | x⁵ + ax + 1 = 0: "every root of this polynomial" | only a few values of a are tested |
| Closed forms over ℝ | 42 | ln(x − 1) = 4, so x = e⁴ + 1; xeˣ = 1, so x = W(1) | put back, the difference is shown to be below 10⁻⁵⁰, not zero |
| Constants over ℂ | 16 | x = √13(cos arctan(3/2) + i sin arctan(3/2)) | the same |
| Harder ones | 92 | sin(cos eˣ) = 1/2; sin(Az + B) = c; g + v ≠ 0 over ℂ | several of the above |

The project's owner decided to prove the common kinds before this version is finished.

## 4. The method we plan to build

### 4.1 One-sided zero test for closed forms

**Goal:** show that an expression is exactly zero, for every integer value of k and every allowed value of the letters. The test may answer "zero" or "don't know". It never answers "not zero".

Rewrite from the inside out, with these rules only:

| Rule | Where we would use it |
|---|---|
| e^(a+b) = eᵃeᵇ | always |
| e^(ln u) = u | where ln u is defined |
| e^(r·ln u) = uʳ, r rational | principal power, where ln u is defined |
| e^(2πi·m) = 1 | m a polynomial in k with integer coefficients |
| e^(W(u)) = u/W(u) | u ≠ 0, on any branch of W |
| sin(a + 2πm) = sin a, the same for cos; tan(a + πm) = tan a | m as above |
| sin(arcsin u) = u, cos(arccos u) = u, tan(arctan u) = u | where the inverse is defined |
| cos(arcsin u) = √(1 − u²), sin(arccos u) = √(1 − u²) | principal branches, over ℝ and ℂ |
| cos(arctan u) = 1/√(1 + u²), sin(arctan u) = u/√(1 + u²) | u ≠ ±i |
| the addition theorems of sin, cos and tan | when one part of a sum is an inverse function |
| ln(eᵘ) = u | only when u is known to be real |
| (u^(1/q))^q = u | principal root |

What remains is a quotient of polynomials in quantities such as e, π, k, the letters and unresolved functions, with algebraic numbers as coefficients. If every coefficient of the numerator is exactly zero, the expression is zero. Nothing is assumed about those quantities being independent. If they are not independent, we only lose some proofs.

**Defined everywhere.** The substituted problem must also be defined for every k: denominators not zero, radicands and arguments of ln allowed, tan away from its poles. If such a part no longer contains k after rewriting, one certified enclosure at one k settles it for all k. If it is a + bk with b > 0 and k ≥ k₀, its value at k₀ settles its sign. Otherwise we do not claim a proof.

### 4.2 Repeating answers over ℝ

The answer is {r + nP : r ∈ R, n ∈ ℤ}. R can hold points or intervals.

1. Find a common period Q of every row, read from the arguments of sin, cos and tan (all of the form ax + b, and x appears nowhere else). Q must be m·P for an integer m.
2. Put back r + jP for each r ∈ R and j = 0, …, m − 1, exactly, with §4.1 where needed. Since every row repeats with Q, that covers all n.
3. For intervals, put back the ends, and one value inside.
4. **None is missing:** the exact method that decides one period runs again. We use this standard today for one unknown without letters.

### 4.3 Families over ℂ, and nested functions

Substitute the family with a symbolic integer k into each row, and show with §4.1 that the row holds. When the step of the family is only a fraction 1/m of the period of the row, write k = m·j + s and treat s = 0, …, m − 1 separately. For example, sin²x = 1/4 has solutions ±π/6 + kπ, and sin itself repeats only with 2π.

The same substitution should handle nested functions: for sin(cos eˣ) = 1/2 the value is x = ln(±arccos(π/6) + 2πk).

### 4.4 All roots of a polynomial with letters, over ℂ

In each case of the answer, clear the denominators of the problem: N(x) = 0 and D(x) ≠ 0, with letters in the coefficients. The answer is a set of polynomials pᵢ ("every root of pᵢ") and single values vⱼ. We show, as polynomial identities:

- N = c · ∏ pᵢ^(mᵢ) · ∏ (x − vⱼ)^(nⱼ) with every exponent at least 1, where c does not contain x and is not zero under the case's conditions;
- D shares no root with N under those conditions (the resultant is not zero), or the shared roots are excluded by name.

That the cases cover all letter values is proven as in §2.2.

## 5. Questions

**On what is built**

1. **Is §2.3 sound?** Please try to break three steps: step 3 (no second decomposition when the factors are already there), step 5 (single points without their polynomials), and step 6 (the equational constraint). A concrete problem with a wrong answer that passes would be the most useful reply of all.

**On the zero test**

2. **Are the rules and their conditions in §4.1 correct on the principal branches over ℂ,** including on the branch cuts and at the branch points? Please name every rule that fails somewhere, with the values.
3. **Which rules are missing** that a student's everyday problems need, and which of ours would you drop as risky?
4. **"Defined everywhere":** is there a better general way to show that a denominator or an argument of ln is allowed for every integer k, for example for 1 − 2πik?

**On completeness**

5. **Can completeness be certified instead of running the same method again?** Our idea is a chain certificate. For sin(cos eˣ) = 1/2, each step is one line of a fixed table of theorems: "sin u = c exactly when u = arcsin c + 2πk or u = π − arcsin c + 2πk", then the same for cos, then for eˣ. The checker would only match lines and conditions. Is that sound over ℝ and over ℂ? What does it need for rows that are polynomials in one such function, for example e^(2x) − 5eˣ + 6 = 0, and for sums such as sin x + cos x = 1?
6. **Letters inside:** for sin(Az + B) = c and eᵃˣ = b, which cases must the table have over ℝ and over ℂ? We think of A = 0, |c| > 1, c = ±1 (where the two families meet) and b ≤ 0.

**On polynomials with letters over ℂ**

7. **Is §4.4 enough?** Please look at a leading coefficient that vanishes, repeated factors, pᵢ with common roots at special letter values, and a D that is zero for some letter values.

**On the whole**

8. **Which wrong answers would §4 accept?** Think of families with a wrong step (πk instead of 2πk), a missing second family, a k that must be excluded, and a value outside the range of the principal branch.
9. **Test problems:** please give 10 to 15, over ℝ and ℂ, with the exact expected answer of each and the trap it contains.

## 6. How to answer

- Start with the most important correction, then go by question number.
- For each method, say whether it is **sound** (it never accepts a wrong answer), for which class it is **complete**, and how its cost grows.
- For each citation, say whether you checked it or recall it from memory. A missing citation is better than a doubtful one.
- If you computed something, give the input and the tool, so that we can repeat it. If you did not run it, please say so.
- Say which of our proposals you would drop.

We will check every point against the literature and by our own computation before using it.

## 7. Literature we have in mind

**From memory; not checked for this handoff.** Please tell us which of these your answers depend on, and what we should read instead or as well. The project's owner can bring papers that we cannot open.

- R. M. Corless, D. J. Jeffrey, "The unwinding number", SIGSAM Bulletin, 1996.
- R. M. Corless, J. H. Davenport, D. J. Jeffrey, S. M. Watt, "According to Abramowitz and Stegun", or: arccoth needn't be uncouth, SIGSAM Bulletin, 2000.
- R. M. Corless, G. H. Gonnet, D. E. G. Hare, D. J. Jeffrey, D. E. Knuth, "On the Lambert W function", Advances in Computational Mathematics, 1996.
- D. Richardson, "How to recognize zero", Journal of Symbolic Computation, 1997. We need only the easy direction.
- NIST Digital Library of Mathematical Functions, chapter 4 (elementary functions and Lambert W).
- S. McCallum, A. Parusiński, L. Paunescu, "Validity proof of Lazard's method for CAD construction", Journal of Symbolic Computation 92, 2019 (for §2.3).
- A. S. Nair, J. H. Davenport, G. K. Sankaran, on Lazard's projection with an equational constraint, 2019 (for step 6).
