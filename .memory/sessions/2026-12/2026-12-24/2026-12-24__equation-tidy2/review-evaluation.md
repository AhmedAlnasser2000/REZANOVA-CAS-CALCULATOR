# Evaluation of Gemini's review: unfolding and tidying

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

Date: 2026-12-24. The review is in `gemini-review.md`, its handoff in `gemini-handoff.md`. Every problem it names was run on the real engine. Its wrong answers and wrong tidied lists were given to the real checker. Its formulas were computed. The probes were temporary; their cases become tests in the build.

## 1. Summary

- **No line of the tables is wrong at its own conditions.** The five "failures" are places where the handoff's text left a condition out. The design now writes them.
- **One real gap in the planned comparison of two lists of cases.** If the first list does not cover some values of the letters, a tidied list could claim a solution there and pass. Reproduced on the real code. Nothing shown today is affected: this is about new code.
- **Two parts of the method change:** how repeating answers are compared, and the count behind "shorter".
- **The engine is right on all its test problems** that it solves. Four of the 18 are not solved yet, and it says so.
- **Eight of its wrong answers were given to today's checker. All are refused.** Four of them are refused only because the solver runs again. The new table replaces that for many problems, so it must refuse them by itself, and they become tests.

## 2. The four "most critical flaws"

| Claim | Verdict | Evidence |
|---|---|---|
| Over ℂ, comparing x² − w alone accepts x = +√(ln 5 + 2πki) without its partner | **Right about the method, not about today's code** | Refused today, for e^(x²) = 5 and e^(e^(x²)) = 1. The method now demands all n roots |
| The comparison of two lists is one-sided | **Half right** | The code already asks that each new case leads to an old one, or cannot hold beside an old case with other solutions; the handoff did not say so. The gap that stays: values that no old case covers. With I = J + q/k, k ≠ 0 dropped and no case for k = 0, the real code says "proven" |
| Cancelling m where only m ≠ 0 is known turns m(E − ghm) > 0 around | **Right as a rule, caught by the comparison** | Refused at E = −1, g = −1, h = −1, m = −1. With m > 0 it is proven |
| k ≠ 0 is lost when q = 0 is put into q/k or e^(qV/(kT)) | **Right as a trap, caught** | Refused at k = 0 when the old list has a case for k = 0. The engine always writes that case: "If kT = 0: No solution" |
| Repeating answers cannot be matched with σ = ±1 only | **Right** | §5 |

**How often the gap can matter:** 345 of 370 recorded lists of cases are proven to cover every value of the letters exactly once. For the other 25, whose conditions hold roots such as √5, each new case must lead to a single old case.

## 3. The tables (its questions 1, 2 and 3)

| Claim | Verdict | Evidence |
|---|---|---|
| uⁿ = c fails at n = 0 and n = −2 | **Text only** | The table meant n ≥ 1, and u^(−r) had its own line. The engine: x⁰ = 1 gives x ≠ 0, x⁻² = 0 none, x⁻² > 1 gives (−1, 0) ∪ (0, 1) |
| a·u + b = c fails when b holds the unknown | **Text only** | b must be free of it too. The engine refuses such problems today |
| P(g) = 0 needs the case P = 0 | **Right, to be written** | For degree 1 and 2 it follows from the cases a = 0, b = c. Now said |
| An end of I outside the range of f has no image | **Text only** | arctan x ≤ π/2 and eˣ ≥ 0 give all real numbers on the engine; my number test used the right rule |
| P(g) ≥ 0 can hold at single points only | **Right, to be written** | −(sin x − 1)² ≥ 0 gives x = π/2 + 2πk on the engine; the claim "no solution" is refused |
| Pieces join across the end of a period | **Right, to be written** | sin x < 1/2 gives (5π/6 + 2πk, 13π/6 + 2πk) on the engine, the same set as in the review |
| Missing conditions: negative powers, a^b, cot, sec, ln of a letter | **Text only** | The engine collects them: x·x^(−1/2) = 0 needs x > 0, and ax = ln b needs b > 0 |
| Never simplify before collecting the conditions | **Right, and so here** | Fourteen traps such as 0/x = 0, 0·ln x = 0, ln x − ln x = 0, 0·tan x = 0 and (a/a)x = 1 keep their conditions |
| Its extra lines (sinh, cosh, tanh, cot, sec, csc, log, ∣u∣ = v, √u = v, a·sin u + b·cos u) | **All right** | The lines over ℂ and the one for a·sin u + b·cos u were computed at 2,000 to 4,000 random values each. The engine solved an example of every line I tried, 15 in all; it cannot read ⌊u⌋ |

## 4. The integers k (its question 4)

| Claim | Verdict | What we do |
|---|---|---|
| Two integers can depend on each other: sin(tan(x²)) = 1/2 | **Right.** Its index set is correct at 29,282 pairs | The solver does not answer such problems, and none of the 82 "Tested" ones has two integers. A condition that ties two integers together stays "Tested" |
| Use Cooper's method for them | **Not needed now** | No problem of ours would use it. A candidate for W3 |
| A letter without bounds: sin(x² − b) = a | **Right** | Not solved by the engine. Stays "Tested" |
| Conditions of higher degree in k, with a bound for the roots | **Right** | No problem of ours needs it now: the engine does not solve its example. Stays "Tested" |
| Near x = 0, digits can underflow | **Right** | Digits are used only to find a match, and now only at small k |

## 5. Comparing repeating answers (its question 5)

- **Right:** one family with step π/2 and four families with step 2π are the same set, and the handoff's step 1 finds the match in one direction only.
- **Adopted:** bring both sides to a common period, sort them by their start within one period, and compare the allowed k.
  - Tried on 3,000 random pairs, with limits on k, against a direct list of all members: no wrong decision, and 1,302 of the pairs were equal.
- **One change:** Gemini moves every start into [0, Q). With letters, as in (arcsin c − b)/a, nobody can say in which interval it lies. We ask instead whether two starts differ by a whole number of periods, which the zero test can prove.
- **Also adopted:** compare functions inside functions from the inside out.

## 6. Tidying (its questions 7 and 8)

| Claim | Verdict | Evidence |
|---|---|---|
| a ≠ 0 and 0/a = 0 can both disappear | **Right as a trap, caught** | Refused at a = 0. "b/a > 0, so a ≠ 0" is a correct step, and is proven |
| E = ghm must not be turned into m = E/(gh) | **Right, caught** | Refused at g = h = 0. The rule: a case's equation is never solved by a new division |
| √(−u) is not i√u | **Right** | Only negative numbers. √(−4) = 2i holds, √(−u) = i√u was wrong for 19,964 of 39,719 values |
| "Fewer printed symbols" depends on the names | **Only if a name counts by its letters** | A name counts as one. Counted by letters, 1 of 35 conditions would change its form |
| Count each letter twice, each number and sign once | **Adopted, by the owner's choice** | On 35 different conditions with two forms, the two counts disagree on 14: gm − am becomes m(g − a). r² − b² stays |

## 7. Other points

- **One definition of arctan:** over ℂ the engine writes logarithms, never the arctan of a complex number. tan x = 2i and tan x = −2i come out right.
- **Its correction of its own claim** about cos(arctan u) agrees with our computation at ±2i.
- **A RUR for each component** (its note on §5): our measurement stands, 5 of 6 systems were larger. Nothing changes in Part 5.

## 8. Its test problems

| Result | Problems |
|---|---|
| Solved, and equal to its exact answers | 1, 3–11, 15–18 |
| Not solved yet, and the engine says so | 2, 12, 13, 14 |

## 9. Literature

Gemini quoted everything from memory. The first two papers were blocked here, and the owner brought them on 2026-12-24. Both were read in full.

### 9.1 Dolzmann and Sturm, "Simplification of quantifier-free formulae over ordered fields", Journal of Symbolic Computation 24, 1997, 209–231

It is about conditions on polynomials over ℝ, as in our lists of cases. It says nothing about ℂ, about divisions, or about expressions without a value: its conditions hold polynomials only.

| What it says | For us |
|---|---|
| p·q² > 0 exactly when p > 0 and q ≠ 0, and the five like it (Proposition 3.1) | Confirms Gemini's rules for squares |
| Other conditions may be reduced by the case's equations (Proposition 4.1) | Confirms Part 2. The reduction only adds multiples of the equation, so it never divides |
| "A reduced term can be less simple than the original one" (§4.3) | **New rule:** an equation goes into another condition only when that gets shorter |
| Assumptions simplify a condition and are not shown again (the "theory", §2) | What the engine does already |
| Simplifying twice must change nothing more (§2, §5.1) | **New test** |
| Contracting conditions on the same expression does not depend on the order (§4.2). With products it does, and this is left open (§4.5) | **Gemini's claim is too strong.** Dropping what follows from the rest depends on the order in our lists too, see below |
| x ≥ 0 and x ≠ 0 become x > 0 (Table 1). a² + b² = 0 becomes a = 0 and b = 0 (§3.3) | Right, but none of our 1,218 cases has either. Not built |
| Joining (ϕ and t = 0) or (ϕ and t < 0) or (ϕ and t > 0) into ϕ (§7.2) | For W5, where cases are joined |

**The order matters on our own lists.** Dropping from the first condition or from the last gives different lists in 33 of 1,218 cases, of 15 kinds. For (z − a)/(z + b) = c it leaves "c = 1 and a + b ≠ 0" or "c = 1 and a + bc ≠ 0". **New rule:** the longest condition is tried first.

### 9.2 Carette, "Understanding expression simplification", ISSAC 2004

It defines "simpler": the same meaning in every place, and a shorter description. The description also counts the theory that is needed to read the expression.

| What it says | For us |
|---|---|
| Any length may be used if a part is always shorter than the whole (§4) | Both counts we compared are allowed |
| Gemini's formula, letters twice and numbers and signs once | **Not in the paper.** The formula is Gemini's own |
| For short expressions "simpler" is not stable: small differences in length mean nothing (§4) | The paper cannot choose between gm − am and m(g − a). That is a matter of taste, and the owner chose |
| "The same meaning in every context" (Definition 1) | Fits the proof in the design's §4 |

### 9.3 Not needed for this gate

Corless, Davenport, Jeffrey and Watt 2000; Kahan 1987; Cooper 1972.
