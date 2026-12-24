# Proving that no solution is missing, and tidying answers safely: our next method, and ten questions

Date: 2026-12-24. For an outside reviewer. This follows your second review, of 2026-12-23, on closed forms and repeating answers.

**You do not have our code, and you do not need it.** Everything relevant is described here in mathematics. If an answer depends on a detail that is missing, state your assumption or ask us. Please do not guess how our code works.

**Nothing in §3, §4 and §5 is built yet.** Your review decides whether it is built this way.

**What we ask for, most important first:**
1. a line of the tables in §3 that is wrong, with a value at which it fails;
2. a wrong or incomplete answer that the method of §3 would accept as proven;
3. a tidying rule of §4 that changes the meaning of an answer;
4. answers to the questions in §6.

## 1. Background

REZANOVA solves equations, inequalities and systems exactly, over ℝ or ℂ, with letters and assumptions about them. A separate step, the **checker**, then checks each answer. An answer gets one of four statuses:

- **Verified exactly:** two things are proven. Every claimed solution is one, and none is missing.
- **Tested, not proven:** every part passed an exact test at some point inside it, but at least one part has no proof.
- **Not checked:** no method applies, or the work limit was reached. The exact reason is shown.
- **Verification failed:** there are exact values at which the answer and the problem disagree. They are shown.

An answer with letters is a **list of cases**. Each case has conditions on the letters and its own solutions. The last case may be "Otherwise".

## 2. What came of your second review

- **You found one real bug.** For roots inside roots, the checker eliminated the wrong variable. Your example y = √(1 + √(1 − x²))·√(1 − √(1 − x²)) made it crash. It is fixed, and that answer is now refused at x = −2.
- **Your other wrong answers are all refused.** Several were aimed at steps that our text described too briefly. This time every condition is written out.
- **One claim did not hold.** cos(arctan u) = 1/√(1 + u²) is right on the cuts when arctan z = (i/2)(ln(1 − iz) − ln(1 + iz)). We computed both sides at u = ±2i.
- **Built since then:** your zero test (one-sided, by rewriting) and the identities for polynomials with letters over ℂ. Of 1,777 recorded problems, 427 said "Tested, not proven" before. Now 82 do.
- **Your best idea is what this handoff is about:** a chain of exact steps that shows nothing is missing, without running the solver again.

What the 82 look like:

| Kind | Problems | Example |
|---|---|---|
| Functions inside functions, or letters under a root or a sine | 63 | sin(x²) = 1/2; sin(ax) = b |
| Repeating answers with a value left out | 6 | (sin x)/x = 0 |
| Others: roots known only by digits, some of degree 3 and 4 with letters, a few over ℂ | 13 | |

We aim at the first two rows.

## 3. The method: the checker unfolds the problem itself

### 3.1 The idea

The checker takes the original problem, never the solver's steps. It applies steps from a fixed table until the unknown stands alone or only a polynomial in it is left. Every step is an "exactly when", so the solution set never changes. The result is then compared with the answer that is shown (§3.7).

**Before the first step,** the checker collects every condition that the original problem needs to have a value:
- every denominator is not zero;
- every argument of ln is positive (over ℂ: not zero);
- every radicand of an even root is ≥ 0 (over ℝ);
- cos u ≠ 0 for every tan u;
- −1 ≤ u ≤ 1 for every arcsin u and arccos u (over ℝ).

These stay as extra conditions to the end. One is dropped only when it is proven to follow from the unfolded result.

### 3.2 The table over ℝ, for equations

u is any expression with the unknown. c is a value without the unknown; it may hold letters and earlier integers k. In every line k runs over all of ℤ.

| Problem | Exactly when |
|---|---|
| eᵘ = c | c > 0 and u = ln c |
| aᵘ = c, a a positive number, a ≠ 1 | c > 0 and u = ln c / ln a |
| ln u = c | u = eᶜ |
| √u = c | c ≥ 0 and u = c² |
| ∣u∣ = c | c ≥ 0, and u = c or u = −c |
| uⁿ = c, n odd | u = the real n-th root of c |
| uⁿ = c, n even | c ≥ 0, and u = ⁿ√c or u = −ⁿ√c |
| u^(p/q) = c, lowest terms, p, q > 0, both odd | u = c^(q/p), the real value |
| the same, q odd, p even | c ≥ 0, and u = c^(q/p) or u = −c^(q/p) |
| the same, q even | c ≥ 0 and u = c^(q/p) |
| u^(−r) = c, r > 0 | c ≠ 0 and uʳ = 1/c |
| sin u = c | −1 ≤ c ≤ 1, and u = arcsin c + 2πk or u = π − arcsin c + 2πk |
| cos u = c | −1 ≤ c ≤ 1, and u = arccos c + 2πk or u = −arccos c + 2πk |
| tan u = c | u = arctan c + πk |
| arcsin u = c | −π/2 ≤ c ≤ π/2 and u = sin c |
| arccos u = c | 0 ≤ c ≤ π and u = cos c |
| arctan u = c | −π/2 < c < π/2 and u = tan c |

**Conventions over ℝ:** a power with an odd denominator is the real root, so x^(1/3) = −2 has the solution −8. arcsin has values in [−π/2, π/2], arccos in [0, π], arctan in (−π/2, π/2).

Four lines hold for any shape:

| Problem | Exactly when |
|---|---|
| A·B = 0 | A = 0 or B = 0, and both have a value |
| N/D = c | N − c·D = 0 and D ≠ 0 |
| P(g) = 0, P a polynomial, g one expression such as sin x or eˣ | g = r for one of P's real roots r |
| a·u + b = c, a without the unknown | a ≠ 0 and u = (c − b)/a, or a = 0 and b = c (then every x at which u has a value) |

- When P has letters in its coefficients, we use it only for degree 1 and 2, with cases for the leading coefficient and the discriminant.
- When the coefficient of the unknown inside a function can be zero, we split first. For sin(ax) = b, the case a = 0 becomes 0 = b before any step with sin.

**Not in the table:** the unknown in two different functions that do not combine, such as x + sin x = 1; |u| = c where c holds the unknown; exponents that hold a letter next to the unknown as base, such as xᵃ = b. Such problems keep the status they have today.

### 3.3 The table over ℝ, for inequalities

An inequality f(u) < c, or a condition such as f(u) in an interval I, uses the monotone pieces of f:

> The set of u with f(u) in I is the union, over the pieces of f, of the image of I ∩ range(f) under the inverse of that piece, repeated with the period.

| f | range(f) | inverse pieces | period |
|---|---|---|---|
| eᵘ | (0, ∞) | ln | none |
| ln u | ℝ | exp | none |
| √u | [0, ∞) | square | none |
| ∣u∣ | [0, ∞) | c and −c | none |
| uⁿ, n odd | ℝ | the real root | none |
| uⁿ, n even | [0, ∞) | ⁿ√c and −ⁿ√c | none |
| sin u | [−1, 1] | arcsin c and π − arcsin c | 2π |
| cos u | [−1, 1] | arccos c and −arccos c | 2π |
| tan u | ℝ | arctan, onto the open interval (−π/2, π/2) | π |
| arcsin, arccos, arctan | their ranges | sin, cos, tan | none |

- An end that belongs to I belongs to its image. Pieces that share an end are joined there: sin u > 1/2 gives (π/6, π/2] and [π/2, 5π/6), so (π/6, 5π/6).
- P(g) > 0 becomes "g is in one of finitely many intervals between P's real roots".
- N/D < c becomes the sign of (N − cD)·D, with D ≠ 0.

### 3.4 The table over ℂ

**Conventions:** ln is the principal logarithm, with −π < Im ln c ≤ π. Every root sign is the principal root. a^b = e^(b ln a).

| Problem | Exactly when |
|---|---|
| eᵘ = c | c ≠ 0 and u = ln c + 2πki |
| ln u = c | −π < Im c ≤ π and u = eᶜ |
| sin u = c | u = −i·ln(ic + √(1 − c²)) + 2πk or u = −i·ln(ic − √(1 − c²)) + 2πk |
| cos u = c | u = −i·ln(c + √(c² − 1)) + 2πk or u = −i·ln(c − √(c² − 1)) + 2πk |
| tan u = c | c ≠ i, c ≠ −i, and u = (1/(2i))·ln((1 + ic)/(1 − ic)) + πk |
| uⁿ = c, n a positive integer | c = 0 and u = 0, or c ≠ 0 and u = ζʲ·e^((ln c)/n) with ζ = e^(2πi/n), j = 0 … n − 1 |
| A·B = 0, N/D = c, P(g) = 0, a·u + b = c | as over ℝ, with all complex roots of P |

- The logarithms in the lines for sin and cos are always defined: (ic + √(1 − c²))·(ic − √(1 − c²)) = −1, and (c + √(c² − 1))·(c − √(c² − 1)) = 1.
- **Not in the table over ℂ,** because the solver does not answer them yet: roots, |u|, arcsin, arccos or arctan of the unknown, and letters inside these functions.

### 3.5 The end of an unfolding

What is left is a polynomial in x. Its coefficients may hold letters, integers k and constants such as π, e and ln 2.

- **Degree 1 and 2:** solved with cases for the leading coefficient and the discriminant. The leading coefficient can hold k: sin(1/x) = 0 gives 1/x = πk, so πk·x = 1 and x ≠ 0. The case k = 0 has no solution.
- **Higher degree:** only xⁿ = c, and polynomials with rational coefficients. Anything else stays "Tested".

### 3.6 Which k are allowed

A side condition that holds k becomes an exact inequality in k:

- **Without letters.** The condition is linear in k in most cases, such as π/6 + 2πk ≥ 0. We compute its boundary, here −1/12, with proven error bounds, and take the integers on the right side. If the boundary cannot be told from an integer, we need a proof that it is exactly that integer (for cos(x²) = 1, the condition 2πk ≥ 0 has the boundary 0). Without that proof, the status stays "Tested".
- **Two-sided conditions** give finitely many k. cos v = π/6 + 2πk needs −1 ≤ π/6 + 2πk ≤ 1, so only k = 0.
- **With letters** we use the ranges of the inverse functions. sin(x²) = a needs arcsin a + 2πk ≥ 0. Since −π/2 ≤ arcsin a ≤ π/2, this holds for every k ≥ 1, for no k ≤ −1, and for k = 0 exactly when a ≥ 0.
- **Intervals.** For cos(x²) > 0, the interval (−π/2 + 2πk, π/2 + 2πk) is cut with x² ≥ 0. For k ≥ 1 it is wholly positive and gives two intervals of x. For k = 0 it contains 0 and gives one: (−√(π/2), √(π/2)).
- **Several integers.** A nested problem can leave two independent integers, for example sin(tan x) = 1/2. Both are kept.

### 3.7 Comparing with the answer that is shown

The unfolding gives a union of families fᵢ(k), k in Kᵢ. The answer shown is a union of families gⱼ(k), k in Lⱼ, perhaps with a range for x.

1. For each fᵢ, look for a gⱼ, a sign σ = ±1 and an integer s with fᵢ(k) = gⱼ(σk + s). If no single gⱼ fits, write k = mk′ + r and treat r = 0 … m − 1 separately. Digits are used only to **find** σ, s and m.
2. The equality is then **proven** for a symbolic k. Over ℝ we use the zero test you reviewed. Over ℂ, where x = ±√w is the usual form, we compare the polynomials x² − w. Then no branch can be confused.
3. The sets Kᵢ and Lⱼ must match exactly: every allowed k of each fᵢ is covered by the shown answer, and every allowed k of each gⱼ is covered by the unfolding.
4. With letters, this is done for every case of the answer together with every case of the unfolding. Pairs whose conditions cannot hold together are dropped, and that needs a proof.

**What the checker then says:**
- Both directions proven: "Verified exactly".
- An exact value is in one set and not in the other: "Verification failed", with that value.
- Anything undecided: "Tested, not proven". An undecided comparison never becomes a refusal.

### 3.8 Two complete examples

**sin(cos eˣ) = 1/2 over ℝ**
1. cos eˣ = π/6 + 2πk or cos eˣ = 5π/6 + 2πk.
2. The value must be in [−1, 1]. The first allows only k = 0. The second allows none, since 5π/6 ≈ 2.618.
3. eˣ = arccos(π/6) + 2πn or eˣ = −arccos(π/6) + 2πn.
4. Both must be positive, and arccos(π/6) ≈ 1.0197. The first needs n ≥ 0, the second n ≥ 1.
5. So x = ln(2πn + arccos(π/6)), n ≥ 0, or x = ln(2πn − arccos(π/6)), n ≥ 1. The answer shown is the same.

**(sin x)/x = 0 over ℝ**
1. Collected condition: x ≠ 0. Then sin x = 0, so x = 2πk or x = π + 2πk.
2. x ≠ 0 removes k = 0 from the first family.
3. The answer shown is "x = πk, with x in (−∞, −π] or [π, ∞)". With k = 2k′ and k = 2k′ + 1 both sets are equal.

### 3.9 What we tested

We checked the tables numerically, in both directions, with ordinary floating-point numbers:

| Part | Values tried | Wrong |
|---|---|---|
| The lines over ℝ for one function | about 45,000 | 0 |
| The lines for powers u^(p/q) with 16 exponents, and aᵘ = c | about 125,000 | 0 |
| The line for inequalities, 15 functions, random intervals with open and closed ends | 123,515 | 0 |
| The usual forms of single inequalities, such as sin u > c | about 600,000 | 0 |
| The lines over ℂ, with many values on the real and imaginary axes | about 230,000 | 0 |

We also unfolded 397 random nested problems over ℝ, up to three functions deep, and compared them with the roots found by scanning a range of x. The scan found 1,099 roots. Six problems differed. In one, our test used too few values of k. In the other five, rounding moved solutions onto the edge of the domain, where infinitely many of them pile up. So no difference came from the tables. **These tests can miss a single bad point,** such as an end, a branch point or an equality. That is what we hope you look for.

## 4. Tidying the answers

### 4.1 Why it cannot break an answer

1. The solver answers. The checker checks that answer.
2. The answer is tidied.
3. The checker proves that the tidied list of cases says the same as the first one: every old case either cannot hold, or it leads to new cases with the same solutions, and no two new cases with different solutions hold together. Two values count as equal when they are proven equal **under the conditions of their case**. For example, 0/m equals 0 where m ≠ 0.
4. If that proof fails, the first answer is shown.

The checker never calls the tidying code.

### 4.2 The rules

| Rule | Example |
|---|---|
| Common numbers come out of conditions and fractions | 4r² − 4b² > 0 becomes r² − b² > 0 |
| A condition between numbers is decided | 2 = 0 never holds, 2 ≠ 0 always |
| Square numbers come out of roots | √(4u) = 2√u |
| Over ℂ, the root of a negative number | √(−4) = 2i |
| Zero divided by something | 0/m = 0, where the case shows m ≠ 0 |
| A common factor is cancelled only where the case shows it is not zero | 2Em − 2ghm² = 0 becomes E − ghm = 0 where m ≠ 0 |
| A case's own equation is used in its other conditions and values, when it gives a letter a number or a simpler expression | with q = 0, e^(qV/(kT)) becomes 1 |
| A case that cannot hold is removed | "F ≠ 0 and Gmn ≠ 0 and 4FGmn = 0" |
| A condition that follows from the others is removed | r ≠ 0 beside r > 0 |
| The shorter form is shown | see §4.3 |

Letters are never taken out of a root: √(a²u) stays, because it is |a|√u over ℝ.

In 370 lists of cases, 113 of 1,218 cases can never hold, and 194 of 1,706 conditions follow from the others. Our prover found them in under one second in total. It uses signs of irreducible factors, then an exact example, then CAD.

### 4.3 The shorter form

A condition p > 0, p = 0 or p ≠ 0 is written multiplied out and as a product of irreducible factors. The one with fewer printed symbols is shown. On a tie, the multiplied-out form is shown. So 4ac + 4ab > 0 with a > 0 becomes b + c > 0, and r² − b² > 0 stays as it is, because (r − b)(r + b) > 0 is longer.

The same problem must always give the same text. With its letters renamed, it must give the same form.

## 5. Large answers

Some right answers are thrown away today only because of their size. S₆(x) = 0, for the Swinnerton-Dyer polynomial with the 64 roots ±√2 ± √3 ± √5 ± √7 ± √11 ± √13, is one. Each root is stored as an interval that contains only that root, **with its own full copy of the polynomial**.

We plan to write each polynomial once. A root then names its polynomial and its interval. On answers that fit today, this makes them 1.1 to 5.9 times smaller. We also measured one rational univariate representation per system: it was larger in 5 of 6 systems.

## 6. Questions

**The tables**

1. **Which line of §3.2, §3.3 or §3.4 is wrong,** and at which value? Please check the ends especially: c = ±1 for sin and cos, c = 0 for even powers and roots, ends of the ranges of arcsin, arccos and arctan, Im c = ±π, c = ±1 for sin over ℂ, and c = ±i for tan.
2. **Which common line is missing?** We think of problems in school and first-year university. Please give each as an "exactly when", with its conditions.
3. **Conditions of the original problem (§3.1).** Is it enough to collect them at the start and keep them? Can a step of the table lose a solution or add one because a part of the problem has no value there? Examples such as x·ln x = 0, √x·√(x − 1) = 0 or tan x·cos x = 0 are what we mean.

**The end and the comparison**

4. **Integers k (§3.6).** Is the treatment sound for conditions with letters, for two independent integers, and for a condition that is not linear in k? When the unfolding of a nested problem has infinitely many values that approach a finite point, as for cos(ln x) = 1/2 near x = 0, does anything in §3.6 or §3.7 break?
5. **Comparison of families (§3.7).** Is it complete enough when the shown answer merges or splits families in another way? Think of π/4 + πk/2 against four families with period 2π. Is there a normal form for such unions that makes the comparison direct?
6. **ℂ.** After eᵘ = c with u a polynomial in x, we get x² = ln 5 + 2πki, or with nesting x² = ln(ln 2 + 2πki) + 2πni. Is comparing polynomials in x enough, or can the inner ln still hide a branch error?

**Tidying**

7. **Which rule of §4.2 can change the meaning of an answer in a way that step 3 of §4.1 would not see?** We think of two traps. A condition can follow from another one only because that other one has no value without it: "a ≠ 0 and b/a > 0". And putting an equation such as E = ghm into other conditions could bring in a division that was not there.
8. **Is "fewer printed symbols" a good rule (§4.3)?** Is there a simple rule that is known to work better, and does not depend on the names of the letters?

**The whole**

9. **Which wrong answers would §3 accept as proven?** A concrete problem with a wrong or incomplete answer that passes every step would be the most useful reply of all.
10. **Test problems:** please give 15 to 20, over ℝ and ℂ, with the exact expected answer of each and the trap it contains. We would like some with letters, some inequalities, some with a value that must be left out, and some where c is exactly at an end of the range.

## 7. How to answer

- Start with the most important correction, then go by question number.
- For each claim that something is wrong, give a concrete value at which it fails. If you have no such value, say that it is a doubt and not an error.
- For each method, say whether it is **sound** (it never accepts a wrong answer) and for which class it is **complete**.
- For each citation, say whether you checked it or recall it from memory. A missing citation is better than a doubtful one.
- If you computed something, give the input and the tool. If you did not run it, please say so.
- Say which of our proposals you would drop.

We will check every point against the literature and by our own computation before using it.

## 8. Literature we have in mind

**From memory; not checked for this handoff.** Please tell us which of these your answers depend on, and what we should read instead or as well. The project's owner can bring papers that we cannot open.

- R. M. Corless, D. J. Jeffrey, "The unwinding number", SIGSAM Bulletin, 1996 (branches of ln).
- R. M. Corless, J. H. Davenport, D. J. Jeffrey, S. M. Watt, "According to Abramowitz and Stegun", or: arccoth needn't be uncouth, SIGSAM Bulletin, 2000 (definitions of the inverse functions).
- NIST Digital Library of Mathematical Functions, chapter 4 (elementary functions).
- D. Richardson, "How to recognize zero", Journal of Symbolic Computation, 1997. We need only the easy direction.
- J. Carette, "Understanding expression simplification", ISSAC 2004 (what "shorter" can mean).
- A. Dolzmann, T. Sturm, "Simplification of quantifier-free formulae over ordered fields", Journal of Symbolic Computation, 1997 (conditions that follow from others).
