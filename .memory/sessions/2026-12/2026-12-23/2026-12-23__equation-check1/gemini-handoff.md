> As sent to Gemini on 2026-12-23, kept unchanged. One correction: the coverings paper is arXiv:2003.05633; arXiv:2004.04034 is another paper by the same group.

# Checking the answers of an exact equation solver: four faults, our draft fixes, and ten questions

Date: 2026-12-23. For an outside reviewer. **Nothing below is built yet; we want your review before we write code.**

**You do not have our code, and you do not need it.** Everything relevant is described here in mathematics and pseudocode. If an answer depends on a detail that is missing, state your assumption or ask us. Please do not guess how our code works or describe files you have not seen.

**What we ask for:**
- mistakes in our diagnosis (§3) or in our draft fixes (§5);
- better general methods, if they exist;
- answers to the questions in §7.

## 1. The setting

REZANOVA is an open-source mathematics app. Its equation solver is exact: it solves equations, inequalities and systems over ℝ and ℂ, with parameters, assumptions and quantifiers. The engine is our own code, compiled to WebAssembly, and runs inside a browser tab or a desktop window.

**One run has three steps,** all in the same memory, which is capped at 1 GiB:
1. **Solve.** The solver finds the complete answer. The page shows it at once, marked "Not checked yet".
2. **Check.** A separate part, the *checker*, tests that answer against the original problem.
3. **Write the result.** The answer becomes a JSON document, used for display, copying and saving. The page then says "Verified".

**Words used below:**
- **Unknown:** a variable we solve for. **Parameter:** any other letter. In a·x² = b, x is the unknown; a and b are parameters.
- **Assumption:** a condition on the parameters given by the user, such as a > 0.
- **Case:** a list of conditions on the parameters, joined by "and", with the solution set that holds there.
- **Piece:** one part of an infinite solution set, given by formulas in free unknowns. It may carry its own **constraints**, such as "y = 0, where x = 0".

**Conditions** have the forms e = 0, e ≠ 0, e > 0, e ≥ 0, or "e is defined". Most are rational functions of the parameters. Some contain logarithms, exponentials or roots.

### Ground rules (fixed by the project owner)

1. **Exact only.** An answer is called verified only after an exact check.
2. **No heuristic decides an answer.** Heuristics may choose only speed: which complete method runs, or in which order.
3. **Deterministic.** The same output and the same count of work on every machine. Floating-point results may never influence an answer.
4. **Our own code only.** No outside solver, prover or library. A method must be something we can implement ourselves.
5. **A budget of work, not of time.** A run that uses it up stops and says so.
6. **Complete answers only.** A partial solution set is never shown. If the solver does not finish, the page says "Stopped" and gives the exact reason.
7. **A shown answer stays visible** if its check is interrupted or fails, with the reason beside it.
8. **General fixes only.** Nothing special to one equation or family.

### Exact tools we already have

- Arithmetic with big integers, rationals and real or complex algebraic numbers.
- Factoring of polynomials in one or several variables over ℤ, and over number fields.
- Isolation of the real roots of a rational polynomial, with a Sturm count as a check, and certified disks for complex roots.
- Gröbner bases with a checkable certificate; rational univariate representations of systems with finitely many solutions; counting real solutions by the signature of Hermite's form.
- Cylindrical algebraic decomposition (CAD), including quantified statements over ℝ.
- A sign argument for products of powers of parameters.

**Not available today:** Fourier–Motzkin elimination, Farkas certificates or linear programming, virtual substitution (planned), sums of squares, Positivstellensatz certificates, SAT or SMT machinery.

## 2. The four faults in short

In all four, the solver's own result was mathematically right. The steps after it, or the way the result was written, failed.

| | Fault | Where it appears |
|---|---|---|
| **A** | The check of an answer with assumptions grows exponentially with the number of parameters and runs out of memory | About 7 or more parameters and one assumption, even for a linear equation |
| **B** | The checker calls a correct answer wrong when its method does not apply | Systems with no real solution but infinitely many complex ones; pieces that are valid only under their own constraint |
| **C** | A solved and checked answer is thrown away because its document is too large | Answers with many algebraic roots |
| **D** | Impossible pieces are shown as solutions | Real systems with several free unknowns |

## 3. The faults in detail

All measurements are single runs of the real engine with the app's default limits. "Peak" is the highest memory of the whole run.

### 3.1 Fault A: the check with assumptions explodes

**How an answer with assumptions is made.** The solver first solves without the assumptions and gets the *full answer*: a list of cases that should tile the parameter space. It then applies the assumptions: it drops impossible cases, removes conditions that now always hold, and merges neighbouring cases.

**Example: a·x² = b.** The full answer has five cases:

| Case | Conditions | Solutions for x |
|---|---|---|
| C₁ | a = 0, b = 0 | every real number |
| C₂ | a = 0, b ≠ 0 | none |
| C₃ | a ≠ 0, ab = 0 | 0 |
| C₄ | a ≠ 0, ab > 0 | ±√(ab)/a |
| C₅ | a ≠ 0, ab < 0 | none |

Assuming a > 0, three cases remain:

| Case | Conditions | Solutions for x |
|---|---|---|
| K₁ | ab = 0 | 0 |
| K₂ | b < 0 | none |
| K₃ | b > 0 | ±√(ab)/a |

**How the checker tests this second step today:**
1. Each remaining case must have the same solution set as some full case, and each of its conditions must come from that case or be proven equivalent to one there.
2. **Both answers are compared on a grid of parameter values.**
3. The assumptions are applied again by the same code, and the results are compared.

**Step 2 is the fault:**

```
grid = [ {} ]
for each parameter p:
    values = { -2, -1, 0, 1, 2, 1/2 } plus a few taken from p's own conditions
    grid = every combination of a point in grid with a value for p     # all kept in memory
for each point in grid:
    skip it if the assumptions fail there
    compare the full answer with the shortened answer at that point
```

With 9 parameters we estimate about 40 million points. The grid is also **not a proof**. Yet it is the only independent test that a dropped case is really impossible and that a removed condition really always holds.

**The problem that exposed it** is a diode equation, solved for V:

> I = J·(e^{qV/(kT)} − 1) + g·(c·v + b²), assuming J, q, k, T > 0

It has 9 parameters: I, J, q, k, T, g, c, v, b. The solver finishes in under 0.6 s with 4 MB. The checker then fills 1 GiB in about a second and dies. **With 4 GiB it still dies.**

**It is general.** In this table x is the unknown and n is the number of parameters:

| n | a·x = b + c + …, a > 0 | a·x² = b + c + …, a > 0 | e^{ax} = b + c + …, all > 0 |
|---|---|---|---|
| 5 | 8 MB, 0.2 s | 8 MB, 1.0 s | 19 MB, 0.25 s |
| 6 | 50 MB, 1.2 s | 50 MB, 5.9 s | 169 MB, 1.0 s |
| 7 | 364 MB, 7.6 s | stopped by us at 12 s | over 1 GiB, dies |
| 8 | over 1 GiB, dies | over 1 GiB, dies | over 1 GiB, dies |

Where we have figures, the solver itself never needed more than 6 MB or 2.4 s. Each extra parameter multiplies the checker's memory by about 6 to 9.

### 3.2 Fault B: correct answers called wrong

We tried 25 small systems over ℝ. The checker rejected **9 correct answers**.

**B1: no real solution, but infinitely many complex ones (8 of the 9).** The solver correctly answers "No solution". The checker replies "a finite answer for an infinite system".
- x² + y² = −1 (entered in two forms)
- x⁴ + y⁴ = −1
- (x + y)² = −1
- x² + xy + y² = −3
- x² + y² + z² = −1 and x = y
- x² + y² + z² = 1 and x + y + z = 5
- x² + y² + z² = 0 and x + y + z = 1

*Cause.* The checker treats "No solution" as a finite set with 0 points. To confirm it, it counts the real solutions with Hermite's form, which needs finitely many complex solutions. Here there are infinitely many, so the count is unavailable. That says nothing about real solutions, but the code reports it as a contradiction.

*Encouraging.* Our CAD, asked the closed statement "there exist real x, y (, z) with …", answers False for every one of these in at most 0.04 s, and True for a control case that has solutions. The solver does not use that route for these systems, so it would be an independent check.

**B2: a piece valid only under its own constraint (1 of the 9).** For y² = x²(x − 1), with x free, the solver correctly answers:
- y = ±√(x³ − x²), where x ≥ 1;
- y = 0, where x = 0 (an isolated point of the curve).

*Cause.* The checker puts each piece into the equation and requires the result to vanish for **every** x. It ignores the constraint x = 0. For the second piece it gets x³ − x², which is not identically zero, and rejects the answer.

### 3.3 Fault C: large answers thrown away

The JSON document is limited to 10,000 values, 64 levels of nesting and 640,000 bytes. The answer is checked first and written second. If it does not fit, the user sees "Equation could not be solved", which is false. The early "Not checked yet" display has the same limit, so nothing is shown at all.

This hit 8 of our 324 benchmark problems, all solved and checked: seven polynomial systems with 5 to 12 unknowns (standard families such as Katsura and Chandrasekhar, and two application systems), and one polynomial of degree 64 with 64 real roots.

**Why documents are large.** Each algebraic root is stored as an isolating interval with its own full copy of its polynomial, written in its own variable:

```
{ symbol: r_1, polynomial: -27 + 972·r_1² − 4176·r_1³ + … + 5120000·r_1¹⁸, low: …, high: … }
{ symbol: r_2, polynomial: (the same polynomial, written in r_2),           low: …, high: … }
```

We counted what storing each different polynomial only once would save, using answers that fit today:

| Problem | Roots | Different polynomials | Values today | Stored once |
|---|---|---|---|---|
| One polynomial of degree 40 | 40 | 2 | 4,724 | 794 |
| Katsura-4 over ℂ | 66 | 8 | 6,889 | 2,111 |
| Katsura-4 over ℝ | 46 | 8 | 4,638 | 1,580 |
| Eco-8 over ℝ | 48 | 16 | 6,090 | 2,676 |
| Eco-6 over ℂ | 84 | 18 | 5,176 | 2,809 |
| Cyclic-5 over ℂ | 14 | 4 | 1,894 | 1,683 |

Sharing helps, by 1.1 to 5.9 times, but it does not put a bound on the size.

### 3.4 Fault D: impossible pieces shown

For x² + y² + z² = −1 the page shows this, marked as verified:
- x = 0, where 4 + 4y² + 4z² = 0;
- x = ±½·√(−4 − 4y² − 4z²), where 4 + 4y² + 4z² < 0.

No real y and z satisfy these constraints, so the set is empty and the statement is technically true. The user needs to read "No solution".

### 3.5 A related weakness

The *full* answer, before assumptions, is also checked by samples when there are several parameters: at most 512 points of a small grid, one extra point for each case the grid missed, and then solving again with the same code. This does not explode, because it is capped. But it is evidence, not a proof that the cases tile the parameter space, or that each solution set is right on its whole region.

## 4. The exact prover we have for conditions

`possible(conditions)` answers whether some parameter values satisfy all the conditions together. It returns **yes**, **no** or **cannot decide**:
- **One parameter:** exact. It tests every zero and one rational point in every gap between zeros.
- **Several parameters over ℝ:** a partial CAD, if every condition is a rational function of the parameters. Otherwise "cannot decide".
- **Several parameters over ℂ:** "cannot decide".

The solver already uses this, after the cheaper sign argument, when it applies assumptions. When the prover cannot decide, the solver keeps the case, and the page says that some cases could not be checked against the assumptions.

## 5. Our draft fixes

### 5.1 Fault A: proofs instead of a grid

Let G be the assumptions. Let the full answer have cases Cᵢ with solution sets Sᵢ, where exactly one Cᵢ holds at each parameter point. Let the shortened answer have cases Kⱼ with solution sets Tⱼ.

**The checker would prove two things:**
- **Coverage.** For every i, one of these holds:
  - G and Cᵢ cannot hold together;
  - some Kⱼ has the same solution set as Cᵢ and follows from G and Cᵢ. That is, for each condition κ in Kⱼ, the conditions G, Cᵢ and not-κ cannot hold together.
- **Agreement.** For every i and j whose solution sets differ, G, Cᵢ and Kⱼ cannot hold together.

**Why this is enough.** Take any parameter point where G holds. Exactly one Cᵢ holds there. By coverage, some Kⱼ holds there. By agreement, every Kⱼ that holds there has the solution set Sᵢ. So the shortened answer is right at that point, even if two of the Kⱼ overlap.

**To prove a contradiction, any subset of the conditions is enough.** So a condition the prover cannot handle may be left out.

**The diode problem, worked by hand.** Write E = I − g·(c·v + b²) + J. The full answer has seven cases:

| Case | Conditions | Solutions for V |
|---|---|---|
| C₁, C₂ | q = 0, kT ≠ 0, with E = J or E ≠ J | every real number, or none |
| C₃ | kT = 0 | none |
| C₄, C₅ | J = 0, q ≠ 0, kT ≠ 0, with E = 0 or E ≠ 0 | every real number, or none |
| C₆ | J ≠ 0, q ≠ 0, kT ≠ 0, J·E ≤ 0 | none |
| C₇ | J ≠ 0, q ≠ 0, kT ≠ 0, J·E > 0 | V = (kT/q)·ln(E/J) |

With J, q, k, T > 0, two cases remain: K₁ (E ≤ 0, none) and K₂ (E > 0, the logarithm). The proof is short:
- C₁ to C₅ each contradict one or two of the assumptions directly.
- C₆ gives K₁: J > 0, J·E ≤ 0 and E > 0 cannot hold together. C₇ gives K₂ in the same way.
- C₆ with K₂, and C₇ with K₁, are the same two contradictions.

So 9 parameters reduce to the signs of two quantities, J and E, **if the prover notices the factorization J·E and treats E as one quantity.** In our output, J·E appears expanded, as IJ − cgJv + J² − b²gJ. A plain CAD would instead face I, J, g, c, v and b as six separate variables.

**The cost** is about (number of cases)² + (cases × conditions) calls to the prover. It no longer depends directly on the number of parameters.

**What worries us:**
- CAD can take doubly exponential time in the number of variables, so the explosion could come back through the prover.
- The solver and the checker would share one prover, so one bug could mislead both. Our ideas: the solver names the conditions each step used, and the checker uses only those; the checker uses another variable order; a small, fixed number of sample points stays as a second test.
- Solution sets are compared by a canonical written form. Sets equal only under the assumptions, such as √(a²) and a for a > 0, would look different. Today, applying assumptions never rewrites a solution set, so this does not happen yet.

### 5.2 Fault B: three verdicts instead of two

| Verdict | What it needs |
|---|---|
| **Verified** | a proof |
| **Wrong** | a concrete counterexample: exact values where the answer and the problem disagree |
| **Not checked** | the reason why no method applied |

The project owner has not yet decided on the third verdict; we would like your opinion. We would then go through every rejection message in the checker and sort it into "real contradiction" or "method does not apply".

**The two gaps themselves:**
- **B1:** when "No solution" over ℝ is claimed and there are infinitely many complex solutions, prove with CAD that no real solution exists.
- **B2:** require a piece to satisfy the equation only where its constraints hold. That is, prove that "constraints hold, and the substituted equation is not zero" is impossible.

### 5.3 Fault C: size must never decide whether an answer is right

- Store each polynomial once, and let each root refer to it.
- Use three separate limits: for showing an answer, for saving it, and for reading a file from outside. Only the last one protects against hostile input, and it stays strict.
- An answer too large to save is still shown in full, as "Verified, too large to save".

### 5.4 Fault D: remove impossible pieces

Remove a piece when its constraints are proven impossible. If no piece is left, the answer is "No solution".

### 5.5 Tests that keep it fixed

- **Growth:** every kind of check runs with 1 to 10 parameters under a fixed limit of memory and work.
- **Correct answers** the checker must never call wrong, including the systems in §3.2.
- **Wrong answers,** made by changing one case, condition, point or sign in a correct answer. None may be called verified.

### 5.6 The longer direction

We are considering a *certifying* design: the solver gives a proof with each answer, and a small checker confirms it. For polynomial systems we already do part of this, with certificates for the Gröbner basis and for the univariate representation. Answers with parameters and cases have nothing like it (§3.5).

## 6. Ideas we rejected

- **More memory.** The diode problem still dies at 4 GiB, and one more parameter multiplies the need by 6 to 9.
- **A separate memory for the checker.** The solver holds only a few MB in these cases.
- **Generating the grid one point at a time.** It saves memory, but the number of points stays exponential.
- **Keeping only part of the grid, or random points, as the only check.** It would hide the crash and prove nothing.

## 7. Questions

**On fault A**
1. **Is the argument in §5.1 correct and complete?** Consider points where a condition is undefined, such as a zero denominator. Consider also that the starting point, "exactly one Cᵢ holds", is itself only sampled today (§3.5).
2. **Which complete methods should the prover try before CAD, and in what order?** The typical task has many letters but a simple structure: positive letters, sums, products, and one or two larger expressions, as in the diode example. Which methods stay practical with 8 to 15 letters? How should the prover find useful quantities such as E above, without losing exactness?
3. **Is there a small certificate for "these conditions cannot hold together"** that a tiny checker can confirm with polynomial arithmetic alone? For example Farkas multipliers, or a Positivstellensatz identity with rational coefficients. When can one be found exactly, without floating-point optimization?
4. **How can the checker avoid trusting the same prover as the solver,** without our writing a second CAD?

**On fault B**

5. **With infinitely many complex solutions, what is the best exact way to certify that there is no real one?** We know of CAD, sums of squares, and methods that find a point in every connected component. Which gives a certificate that is cheap to check?
6. **For pieces with constraints,** is it enough to reduce the substituted equation modulo the equality constraints, or should every case go through the proof of impossibility in §5.2?
7. **Do other certifying systems separate "wrong" from "this method does not apply"?** Is there a good precedent for the rules and the wording?

**On faults C and D**

8. **Is there a better exact, compact form for many algebraic solutions** than one shared polynomial with an isolating interval per root? For a system, would it be better to store one rational univariate representation and give each solution as one of its roots?

**On the design as a whole**

9. **How would you prove a full list of cases (§3.5)?** We need two facts: the cases tile the parameter space, and each solution set is right on its whole region. Is there published work on checkable certificates for such answers, for example for comprehensive triangular decompositions, comprehensive Gröbner systems or quantifier elimination? We found none ready to use.
10. **What are we missing?** Which other failures of this kind would you look for in an exact solver with a separate checker? Please suggest test problems with their exact expected answers.

## 8. How to answer

- Start with the most important correction, then go by question number.
- For each method you suggest, please say:
  - whether it is **sound** (it never accepts a wrong answer);
  - whether it is **complete**, and for which class of conditions;
  - how its cost grows with the number of parameters;
  - roughly how much work it is to implement from scratch.
- For each citation, say whether you checked it or recall it from memory. A missing citation is better than a doubtful one.
- If you computed something, give the input and the tool, so that we can repeat it. If you did not run it, please say so.
- Say which of our proposals you would drop.

We will check every point against the literature and by our own computation before using it.

## 9. Related work

**We have read only abstracts or summaries of these so far, not the papers.** Please say which of them your answers depend on, and we will read those first.
- R. McConnell, K. Mehlhorn, S. Näher, P. Schweitzer, "Certifying algorithms", Computer Science Review 5(2), 2011.
- L. Cruz-Filipe, M. Heule, W. Hunt, M. Kaufmann, P. Schneider-Kamp, "Efficient certified RAT verification", CADE 2017. Its proof format, LRAT, gives the checker hints so that it does not have to search.
- E. Ábrahám, J. Davenport, M. England, G. Kremer, "Deciding the consistency of non-linear real arithmetic constraints with a conflict driven search using cylindrical algebraic coverings", arXiv:2004.04034.
- J. Nalbach, G. Kremer, an extension of coverings to quantifiers and Boolean structure, arXiv:2411.03070.
- B. Parisse, "Certifying a probabilistic parallel modular algorithm for rational univariate representation", arXiv:2106.10912.
