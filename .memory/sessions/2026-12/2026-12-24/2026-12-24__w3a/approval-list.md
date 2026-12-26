# W3a: list for your approval

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live

2026-12-25. Everything below was measured on the finished code. Nothing is recorded as the new correct answer until you approve this list.

## What you decide

**Your answers (2026-12-25):** approved, with a hold on L879 until you have read its complete answer, `l879.md` (1); W3b (2); W5 (3). The response is `approval-response.md`. L879 is signed off, with the checker fixed for it (decision 37).

**1. The list itself.** Do you approve Parts 1 to 4?
- 10 answers change, all proven before and after (Part 1).
- 17 problems that were refused have a result now: 16 proven, 1 not checked (Part 2).
- 26 new benchmark problems, and 3 older ones that were gaps (Part 3).

**2. One problem depends on what its unknowns are called.** You asked for such a case to come to you (decision 19).
- The problem: vxy + ux² + x = 0 with uy² + x² = 0.
- As typed, for x and y, it is proven. When the unknown that stands for y comes first in the alphabet, the answer is still right, but only "tested", and its formulas are longer.
- Reason: the letters are ordered by their polynomials since decision 17, but the unknowns still by name. It is the only one among more than 370 renamed problems.
- I recommend leaving it for W3b. The answer is right either way, and the change would touch how every system with letters is solved, so all of W3a's answers would have to be replayed and read again (one to two hours). Until then the test lists this one problem by name, and fails if it gets better or worse.

**3. Where two solutions meet.** The design says a boundary where two solutions become one is a case of its own.
- For x + y = 1, x² + y² = a the solver says "If a ≥ 1/2" and lists two points. At a = 1/2 they are the same point, so the answer is right, but it does not say that they meet.
- x² = a has been answered this way since phase 1 ("If a ≥ 0: x = √a, x = −√a").
- I recommend keeping it now and changing all of them together in W5, where cases are reshaped. Changing it in W3a would change many answers you already approved.

## What I noticed and left alone

All of these are right answers. They are written longer than they should be, and W5 (simplification) is the place for them:
- 9 of the 29 benchmark answers are marked "longer" in Part 3, each with its reason.
- x⁴ − bx² + a² = 0 with a = 0 still says "the smallest real root" where it is 0. It was so before W3a.
- log(z + a) = b gives z = e^(b·ln 10) − a where 10ᵇ − a is shorter.
- 1/e is written e^(−1), as in x = −e^(−1).
- When an unknown can take any value, some answers leave it out: "u = 0" for u and t, without "t is any number". The Guide now explains this.

Not in the benchmark: Gemini's system with four unknowns, because it takes 29 seconds.

## Part 1: answers that change

10 problems. Each was proven before and is proven now. The cases are fewer or the conditions are signs instead of long roots.

### `a(x+b)^4+c=d`, for x

Before (L57/real):

```
If a = 0 and d = c:
  All real numbers
If a = 0 and d ≠ c:
  No solution
If a ≠ 0 and d = c:
  x = r₁
If a > 0 and d > c:
  x = r₁
  x = r₂
If a > 0 and d < c:
  No solution
If a < 0 and d > c:
  No solution
If a < 0 and d < c:
  x = r₁
  x = r₂
  r₁: the smallest real root of ar₁^4 + 4abr₁^3 + 6ab^2r₁^2 + 4ab^3r₁ + ab^4 + c - d = 0
  r₂: the 2nd smallest real root of ar₂^4 + 4abr₂^3 + 6ab^2r₂^2 + 4ab^3r₂ + ab^4 + c - d = 0
```

Now:

```
If a = 0 and d = c:
  All real numbers
If a ≠ 0 and d = c:
  x = -b
If a ≥ 0 and d < c:
  No solution
If a ≤ 0 and d > c:
  No solution
If a > 0 and d > c:
  x = r₁
  x = r₂
If a < 0 and d < c:
  x = r₁
  x = r₂
  r₁: the smallest real root of ar₁^4 + 4abr₁^3 + 6ab^2r₁^2 + 4ab^3r₁ + ab^4 + c - d = 0
  r₂: the 2nd smallest real root of ar₂^4 + 4abr₂^3 + 6ab^2r₂^2 + 4ab^3r₂ + ab^4 + c - d = 0
```

### `a x^3+b x+c=0`, for x

Before (L66/real):

```
If a = 0 and b = 0 and c = 0:
  All real numbers
If a = 0 and b = 0 and c ≠ 0:
  No solution
If a = 0 and b ≠ 0:
  x = -c/b
If a > 0 and b < 0 and c = 2√(-3ab^3)/(9a):
  x = r₁
  x = r₂
If a < 0 and b > 0 and c = 2√(-3ab^3)/(9a):
  x = r₁
  x = r₂
If a > 0 and b < 0 and c = -2√(-3ab^3)/(9a):
  x = r₁
  x = r₂
If a < 0 and b > 0 and c = -2√(-3ab^3)/(9a):
  x = r₁
  x = r₂
If a < 0 and b ≤ 0:
  x = r₁
If a > 0 and b ≥ 0:
  x = r₁
If a > 0 and b < 0 and -2√(-3ab^3)/(9a) < c < 2√(-3ab^3)/(9a):
  x = r₁
  x = r₂
  x = r₃
If a < 0 and b > 0 and c < 2√(-3ab^3)/(9a):
  x = r₁
If a > 0 and b < 0 and c < -2√(-3ab^3)/(9a):
  x = r₁
If a > 0 and b < 0 and c > 2√(-3ab^3)/(9a):
  x = r₁
If a < 0 and b > 0 and 2√(-3ab^3)/(9a) < c < -2√(-3ab^3)/(9a):
  x = r₁
  x = r₂
  x = r₃
If a < 0 and b > 0 and c > -2√(-3ab^3)/(9a):
  x = r₁
  r₁: the smallest real root of ar₁^3 + br₁ + c = 0
  r₂: the 2nd smallest real root of ar₂^3 + br₂ + c = 0
  r₃: the 3rd smallest real root of ar₃^3 + br₃ + c = 0
```

Now:

```
If a = 0 and b = 0 and c = 0:
  All real numbers
If a ≠ 0 and b = 0 and c = 0:
  x = 0
If a = 0 and b = 0 and c ≠ 0:
  No solution
If a = 0 and b ≠ 0:
  x = -c/b
If a ≠ 0 and c ≠ 0 and 27ac^2 + 4b^3 = 0:
  x = -3c/(2b)
  x = 3c/b
If a > 0 and 27ac^2 + 4b^3 > 0:
  x = r₁
If a > 0 and 27ac^2 + 4b^3 < 0:
  x = r₁
  x = r₂
  x = r₃
If a < 0 and 27ac^2 + 4b^3 > 0:
  x = r₁
  x = r₂
  x = r₃
If a < 0 and 27ac^2 + 4b^3 < 0:
  x = r₁
  r₁: the smallest real root of ar₁^3 + br₁ + c = 0
  r₂: the 2nd smallest real root of ar₂^3 + br₂ + c = 0
  r₃: the 3rd smallest real root of ar₃^3 + br₃ + c = 0
```

### `(x^2+a)^2-b*(x^2+a)+4=0`, for x

Before (L499/real):

```
If a ≥ 2 and b = (a^2 + 4)/a:
  x = r₁
If -2 ≤ a < 0 and b = (a^2 + 4)/a:
  x = r₁
If 0 < a < 2 and b = (a^2 + 4)/a:
  x = r₁
  x = r₂
  x = r₃
If a < -2 and b = (a^2 + 4)/a:
  x = r₁
  x = r₂
  x = r₃
If a < -2 and b = -4:
  x = r₁
  x = r₂
If a = 0 and b = 4:
  x = -√2
  x = √2
If a = 0 and b < 4:
  No solution
If a = 0 and b > 4:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
If -2 ≤ a < 0 and b = 4:
  x = r₁
  x = r₂
If 0 < a < 2 and b = 4:
  x = r₁
  x = r₂
If a < -2 and b = 4:
  x = r₁
  x = r₂
If a ≥ 2 and b > (a^2 + 4)/a:
  x = r₁
  x = r₂
If a ≥ 2 and b < (a^2 + 4)/a:
  No solution
If -2 ≤ a < 0 and (a^2 + 4)/a < b < 4:
  No solution
If -2 ≤ a < 0 and b < (a^2 + 4)/a:
  x = r₁
  x = r₂
If -2 ≤ a < 0 and b > 4:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
If 0 < a < 2 and b > (a^2 + 4)/a:
  x = r₁
  x = r₂
If a < -2 and (a^2 + 4)/a < b < -4:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
If a < -2 and -4 < b < 4:
  No solution
If 0 < a < 2 and 4 < b < (a^2 + 4)/a:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
If 0 < a < 2 and b < 4:
  No solution
If a < -2 and b < (a^2 + 4)/a:
  x = r₁
  x = r₂
If a < -2 and b > 4:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
  r₁: the smallest real root of r₁^4 + 2ar₁^2 - br₁^2 + a^2 - ab + 4 = 0
  r₂: the 2nd smallest real root of r₂^4 + 2ar₂^2 - br₂^2 + a^2 - ab + 4 = 0
  r₃: the 3rd smallest real root of r₃^4 + 2ar₃^2 - br₃^2 + a^2 - ab + 4 = 0
  r₆: the 4th smallest real root of r₆^4 + 2ar₆^2 - br₆^2 + a^2 - ab + 4 = 0
```

Now:

```
If a ≥ -2 and b ≤ 4 and ab - a^2 - 4 = 0:
  x = r₁
If a ≤ 2 and b > 4 and ab - a^2 - 4 = 0:
  x = r₁
  x = r₂
  x = r₃
If a > 2 and ab - a^2 - 4 = 0:
  x = r₁
If a < -2 and ab - a^2 - 4 = 0:
  x = r₁
  x = r₂
  x = r₃
If a < -2 and b = -4:
  x = r₁
  x = r₂
If a > -2 and b = -4:
  No solution
If a = 0 and b = 4:
  x = -√2
  x = √2
If 0 < a < 2 and b = 4:
  x = r₁
  x = r₂
If a < 0 and b = 4:
  x = r₁
  x = r₂
If 0 < a ≤ 2 and b > 4 and a^2 - ab + 4 > 0:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
If a > 2 and b ≥ 4 and a^2 - ab + 4 > 0:
  No solution
If a ≥ -2 and -4 < b < 4:
  No solution
If a ≥ -2 and b < -4 and a^2 - ab + 4 > 0:
  No solution
If a ≤ 0 and b > 4:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
If ab - a^2 - 4 > 0:
  x = r₁
  x = r₂
If a < -2 and -4 < b < 4:
  No solution
If a < -2 and b < -4 and a^2 - ab + 4 > 0:
  x = r₁
  x = r₂
  x = r₃
  x = r₆
  r₁: the smallest real root of r₁^4 + 2ar₁^2 - br₁^2 + a^2 - ab + 4 = 0
  r₂: the 2nd smallest real root of r₂^4 + 2ar₂^2 - br₂^2 + a^2 - ab + 4 = 0
  r₃: the 3rd smallest real root of r₃^4 + 2ar₃^2 - br₃^2 + a^2 - ab + 4 = 0
  r₆: the 4th smallest real root of r₆^4 + 2ar₆^2 - br₆^2 + a^2 - ab + 4 = 0
```

### `x^3+p*x+q=0`, for x

Before (L658/real):

```
If p < 0 and q = -2√(-3p^3)/9:
  x = r₁
  x = r₂
If p < 0 and q = 2√(-3p^3)/9:
  x = r₁
  x = r₂
If p ≥ 0:
  x = r₁
If p < 0 and -2√(-3p^3)/9 < q < 2√(-3p^3)/9:
  x = r₁
  x = r₂
  x = r₃
If p < 0 and q < -2√(-3p^3)/9:
  x = r₁
If p < 0 and q > 2√(-3p^3)/9:
  x = r₁
  r₁: the smallest real root of r₁^3 + pr₁ + q = 0
  r₂: the 2nd smallest real root of r₂^3 + pr₂ + q = 0
  r₃: the 3rd smallest real root of r₃^3 + pr₃ + q = 0
```

Now:

```
If p = 0 and q = 0:
  x = 0
If p ≠ 0 and 4p^3 + 27q^2 = 0:
  x = -3q/(2p)
  x = 3q/p
If 4p^3 + 27q^2 > 0:
  x = r₁
If 4p^3 + 27q^2 < 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^3 + pr₁ + q = 0
  r₂: the 2nd smallest real root of r₂^3 + pr₂ + q = 0
  r₃: the 3rd smallest real root of r₃^3 + pr₃ + q = 0
```

### `a*z^3+b*z+c=0`, for z

Before (L804/real):

```
If a = 0 and b = 0 and c = 0:
  All real numbers
If a = 0 and b = 0 and c ≠ 0:
  No solution
If a = 0 and b ≠ 0:
  z = -c/b
If a > 0 and b < 0 and c = 2√(-3ab^3)/(9a):
  z = r₁
  z = r₂
If a < 0 and b > 0 and c = 2√(-3ab^3)/(9a):
  z = r₁
  z = r₂
If a > 0 and b < 0 and c = -2√(-3ab^3)/(9a):
  z = r₁
  z = r₂
If a < 0 and b > 0 and c = -2√(-3ab^3)/(9a):
  z = r₁
  z = r₂
If a < 0 and b ≤ 0:
  z = r₁
If a > 0 and b ≥ 0:
  z = r₁
If a > 0 and b < 0 and -2√(-3ab^3)/(9a) < c < 2√(-3ab^3)/(9a):
  z = r₁
  z = r₂
  z = r₃
If a < 0 and b > 0 and c < 2√(-3ab^3)/(9a):
  z = r₁
If a > 0 and b < 0 and c < -2√(-3ab^3)/(9a):
  z = r₁
If a > 0 and b < 0 and c > 2√(-3ab^3)/(9a):
  z = r₁
If a < 0 and b > 0 and 2√(-3ab^3)/(9a) < c < -2√(-3ab^3)/(9a):
  z = r₁
  z = r₂
  z = r₃
If a < 0 and b > 0 and c > -2√(-3ab^3)/(9a):
  z = r₁
  r₁: the smallest real root of ar₁^3 + br₁ + c = 0
  r₂: the 2nd smallest real root of ar₂^3 + br₂ + c = 0
  r₃: the 3rd smallest real root of ar₃^3 + br₃ + c = 0
```

Now:

```
If a = 0 and b = 0 and c = 0:
  All real numbers
If a ≠ 0 and b = 0 and c = 0:
  z = 0
If a = 0 and b = 0 and c ≠ 0:
  No solution
If a = 0 and b ≠ 0:
  z = -c/b
If a ≠ 0 and c ≠ 0 and 27ac^2 + 4b^3 = 0:
  z = -3c/(2b)
  z = 3c/b
If a > 0 and 27ac^2 + 4b^3 > 0:
  z = r₁
If a > 0 and 27ac^2 + 4b^3 < 0:
  z = r₁
  z = r₂
  z = r₃
If a < 0 and 27ac^2 + 4b^3 > 0:
  z = r₁
  z = r₂
  z = r₃
If a < 0 and 27ac^2 + 4b^3 < 0:
  z = r₁
  r₁: the smallest real root of ar₁^3 + br₁ + c = 0
  r₂: the 2nd smallest real root of ar₂^3 + br₂ + c = 0
  r₃: the 3rd smallest real root of ar₃^3 + br₃ + c = 0
```

### `x^4+p*x^2+r=0`, for x

Before (L852/real):

```
If p < 0 and r = p^2/4:
  x = r₁
  x = r₂
If p ≥ 0 and r = 0:
  x = r₁
If p < 0 and r = 0:
  x = r₁
  x = r₂
  x = r₃
If p ≥ 0 and r < 0:
  x = r₁
  x = r₂
If p ≥ 0 and r > 0:
  No solution
If p < 0 and r < 0:
  x = r₁
  x = r₂
If p < 0 and r > p^2/4:
  No solution
If p < 0 and 0 < r < p^2/4:
  x = r₁
  x = r₂
  x = r₃
  x = r₄
  r₁: the smallest real root of r₁^4 + pr₁^2 + r = 0
  r₂: the 2nd smallest real root of r₂^4 + pr₂^2 + r = 0
  r₃: the 3rd smallest real root of r₃^4 + pr₃^2 + r = 0
  r₄: the 4th smallest real root of r₄^4 + pr₄^2 + r = 0
```

Now:

```
If p < 0 and r = p^2/4:
  x = r₁
  x = r₂
If p ≥ 0 and r = 0:
  x = r₁
If p < 0 and r = 0:
  x = r₁
  x = r₂
  x = r₃
If p > 0 and 0 < r ≤ p^2/4:
  No solution
If r < 0:
  x = r₁
  x = r₂
If r > p^2/4:
  No solution
If p < 0 and 0 < r < p^2/4:
  x = r₁
  x = r₂
  x = r₃
  x = r₄
  r₁: the smallest real root of r₁^4 + pr₁^2 + r = 0
  r₂: the 2nd smallest real root of r₂^4 + pr₂^2 + r = 0
  r₃: the 3rd smallest real root of r₃^4 + pr₃^2 + r = 0
  r₄: the 4th smallest real root of r₄^4 + pr₄^2 + r = 0
```

### `\frac{1}{xz}=a`, for x

Before (L885/real):

```
If a = 0:
  No solution
If a ≠ 0 and z = 0:
  No solution
If a ≠ 0 and z ≠ 0:
  x = 1/(az)
```

Now:

```
If a = 0 and z ≠ 0:
  No solution
If z = 0:
  No solution
If a ≠ 0 and z ≠ 0:
  x = 1/(az)
```

### `\frac{1}{z-a}=\frac{1}{z-b}`, for z

Before (L887/real):

```
If b = a:
  z ∈ (-∞, a) ∪ (a, ∞)
If b ≠ a:
  No solution
```

Now:

```
If b = a:
  z ∈ (-∞, a) ∪ (a, ∞)
Otherwise:
  No solution
```

### `x^{12}-a x^6+b=0`, for x

Before (L903/real):

```
If a ≤ 0 and b = 0:
  x = r₁
If a > 0 and b = 0:
  x = r₁
  x = r₂
  x = r₃
If a > 0 and b = a^2/4:
  x = r₁
  x = r₂
If a ≤ 0 and b < 0:
  x = r₁
  x = r₂
If a ≤ 0 and b > 0:
  No solution
If a > 0 and 0 < b < a^2/4:
  x = r₁
  x = r₂
  x = r₃
  x = r₄
If a > 0 and b < 0:
  x = r₁
  x = r₂
If a > 0 and b > a^2/4:
  No solution
  r₁: the smallest real root of r₁^12 - ar₁^6 + b = 0
  r₂: the 2nd smallest real root of r₂^12 - ar₂^6 + b = 0
  r₃: the 3rd smallest real root of r₃^12 - ar₃^6 + b = 0
  r₄: the 4th smallest real root of r₄^12 - ar₄^6 + b = 0
```

Now:

```
If a ≤ 0 and b = 0:
  x = r₁
If a > 0 and b = 0:
  x = r₁
  x = r₂
  x = r₃
If a > 0 and b = a^2/4:
  x = r₁
  x = r₂
If a ≤ 0 and b > 0:
  No solution
If a > 0 and 0 < b < a^2/4:
  x = r₁
  x = r₂
  x = r₃
  x = r₄
If a > 0 and b > a^2/4:
  No solution
If b < 0:
  x = r₁
  x = r₂
  r₁: the smallest real root of r₁^12 - ar₁^6 + b = 0
  r₂: the 2nd smallest real root of r₂^12 - ar₂^6 + b = 0
  r₃: the 3rd smallest real root of r₃^12 - ar₃^6 + b = 0
  r₄: the 4th smallest real root of r₄^12 - ar₄^6 + b = 0
```

### `a*(z^2+1)^3+c=d`, for z

Before (L1255/real):

```
If a = 0 and d = c:
  All real numbers
If a = 0 and d ≠ c:
  No solution
If a ≠ 0 and d = a + c:
  z = r₁
If a > 0 and d > a + c:
  z = r₁
  z = r₂
If a > 0 and d < a + c:
  No solution
If a < 0 and d > a + c:
  No solution
If a < 0 and d < a + c:
  z = r₁
  z = r₂
  r₁: the smallest real root of ar₁^6 + 3ar₁^4 + 3ar₁^2 + a + c - d = 0
  r₂: the 2nd smallest real root of ar₂^6 + 3ar₂^4 + 3ar₂^2 + a + c - d = 0
```

Now:

```
If a = 0 and d = c:
  All real numbers
If a ≠ 0 and d = a + c:
  z = r₁
If a ≥ 0 and d < a + c:
  No solution
If a ≤ 0 and d > a + c:
  No solution
If a > 0 and d > a + c:
  z = r₁
  z = r₂
If a < 0 and d < a + c:
  z = r₁
  z = r₂
  r₁: the smallest real root of ar₁^6 + 3ar₁^4 + 3ar₁^2 + a + c - d = 0
  r₂: the 2nd smallest real root of ar₂^6 + 3ar₂^4 + 3ar₂^2 + a + c - d = 0
```

### Same text, stored differently

The two sides of one stored equation changed places. Nothing you see changes: `a z+b=c` (L816/real), `a z+b=c` (L816/complex), `a z+b=c z+d` (L818/real), `a z+b=c z+d` (L818/complex), `\sin\left(A z+B\right)=c` (L914/real), `a x+b=c` (L1154/real), `a x+b=c` (L1154/complex), `a e^z+c=d` (L1273/real), `a\ln\left(z\right)+c=d` (L1274/real), `a\sin\left(z\right)+c=d` (L1275/real).

## Part 2: refusals that now have a result

17 problems. In 16 of them a constant such as π or e stands beside letters; the last kind, `(x^5+a)/(x-m) = 0`, needed the conditions as signs. Sixteen are proven, and one is not checked (it takes about 15 seconds; you decided to keep it, decision 31).

These rows come from an old list of test problems. In some of them `Re` and `cis` were meant as functions; the page reads them as letters, with e as Euler's number, and says so under Names.

- `Re(z)=1`, for z (L80/real): proven

```
If R ≠ 0:
  z = 1/(Re)
Otherwise:
  No solution
```

- `x=\operatorname{cis}\left(-\frac{\pi}{2}\right)`, for x (L158/real): proven

```
x = -πcis/2
```

- `x=\frac{\pi}{4}+\frac{\pi k}{2}`, for x (L185/real): proven

```
x = πk/2 + π/4
```

- `x=\frac{\pi k}{2}`, for x (L186/real): proven

```
x = πk/2
```

- `x=\frac{\pi}{8}+\frac{\pi k}{2}`, for x (L187/real): proven

```
x = πk/2 + π/8
```

- `x=\pi+2\pi k`, for x (L188/real): proven

```
x = 2πk + π
```

- `z^3+z+1=\frac{\pi}{2}+2\pi n`, for z (L640/real): proven

```
z = r₁
  r₁: the smallest real root of 2r₁^3 + 2r₁ - 4πn + 2 - π = 0
```

- `z^4+z+1=\pi+2\pi n`, for z (L641/real): proven

```
If 2048π^3n^3 - 3072π^2n^2 + 3072π^3n^2 + 1536πn - 3072π^2n + 1536π^3n - 229 + 768π - 768π^2 + 256π^3 = 0:
  z = r₁
If 2048π^3n^3 - 3072π^2n^2 + 3072π^3n^2 + 1536πn - 3072π^2n + 1536π^3n - 229 + 768π - 768π^2 + 256π^3 > 0:
  z = r₁
  z = r₂
If 3072π^2n^2 - 2048π^3n^3 - 3072π^3n^2 - 1536πn + 3072π^2n - 1536π^3n + 229 - 768π + 768π^2 - 256π^3 > 0:
  No solution
  r₁: the smallest real root of r₁^4 + r₁ - 2πn + 1 - π = 0
  r₂: the 2nd smallest real root of r₂^4 + r₂ - 2πn + 1 - π = 0
```

- `\frac{x^5+a}{x-m}=0`, for x (L686/real): proven

```
If a = -m^5:
  No solution
If a ≠ -m^5:
  x = r₁
  r₁: the smallest real root of r₁^5 + a = 0
```

- `\log\left(z+a\right)=b`, for z (L694/real): proven

```
z = e^(bln(10)) - a
```

- `\frac{z+a}{z+b}+\frac{z+c}{z+d}=e`, for z (L879/real): tested (it was "not checked" when you read this list; the checker is fixed, decision 37). The complete answer is in `l879.md`.

- `x=2\pi k`, for x (L974/real): proven

```
x = 2πk
```

- `x=\frac{\pi}{4}+\frac{\pi n}{2}`, for x (L1087/real): proven

```
x = πn/2 + π/4
```

- `\sqrt{2}x=a`, for x (L1182/real): proven

```
x = a√2/2
```

- `x=\pi+2\pi n`, for x (L1331/real): proven

```
x = 2πn + π
```

- `x=\frac{\pi}{8}+\frac{\pi n}{2}`, for x (L1332/real): proven

```
x = πn/2 + π/8
```

- `F r^2=k e^2`, for F (input1/1/real): proven

```
If k = 0 and r = 0:
  All real numbers
If k ≠ 0 and r = 0:
  No solution
If r ≠ 0:
  F = ke^2/r^2
```

## Part 3: benchmark

26 new problems. I worked out each answer by hand before reading the solver's, and a separate program (SymPy) agrees with both at 10 to 84 values of the letters. "As good" means the solver writes the answer in another way that I accept; "longer" means it is right but longer than it should be, and stays marked as such in the benchmark.

| Problem | For | Check | Compared with the hand answer |
|---|---|---|---|
| `x^2+y^2=a` ; `y=x` | x, y | proven | longer: √a√2/2 for √(a/2), and a = 0 is not a case of its own (a gap before W3a) |
| `x+y=1` ; `x^2+y^2=a` | x, y | proven | as good (a gap before W3a) |
| `x\pi=a` | x | proven | the same (a gap before W3a) |
| `x+y=s` ; `xy=p` | x, y | proven | as good |
| `x^2+y^2=r^2` ; `y=mx+c` | x, y | tested | as good |
| `y=x^2` ; `y=ax+b` | x, y | proven | as good |
| `\frac{x^2}{a^2}+\frac{y^2}{b^2}=1` ; `y=mx+c` | x, y | tested | longer: the radicand is multiplied out: √(a⁴b²m² + a²b⁴ − a²b²c²) for ab√(a²m² + b² − c²) |
| `v=u+gt` ; `s=ut+\frac{gt^2}{2}` | u, t | proven | as good |
| `xy=a` ; `x^2+y^2=b` | x, y | proven | longer: numbered roots where √a and √(b ± 2a) would do |
| `x^2=a^4` ; `x^3=b^4` | x | proven | longer: four cases where a⁶ = b⁴ and a⁶ ≠ b⁴ would do |
| `x+y+z=a` ; `xy+yz+zx=b` ; `xyz=c` | x, y, z | tested | as good |
| `x^2+y^2=1` ; `uy=vx` | x, y | proven | longer: √(u⁴ + u²v²)/(u² + v²) for u/√(u² + v²), so u = 0 needs a case of its own |
| `vxy+ux^2+x=0` ; `uy^2+x^2=0` | x, y | proven | longer: √(−u/u²)/u for 1/√(−u), and quotients that are not reduced |
| `ax+by=a` ; `bx+ay=b` | x, y | proven | as good |
| `x^3+bx+a=0` | x | proven | as good |
| `x^5+ax+b=0` | x | proven | as good |
| `\frac{x^5+a}{x-m}=0` | x | proven | as good |
| `x^3-ax^2+bx-1=0` | x | proven | as good |
| `x^3-3a^2x+2a^3-1=0` ; `x>b` | x | proven | longer: (2a³ − 1)/(2a²) for −a and (1 − 2a³)/a² for 2a where 4a³ = 1, and the roots are numbered as they appear |
| `A=\pi r^2` | r | proven | as good |
| `ax^2+ex+1=0` | x | proven | as good |
| `\sqrt{2}x^2+\sqrt{3}x+a=0` | x | proven | as good |
| `V=\frac{4}{3}\pi r^3` | r | proven | longer: ∛6∛(V/π)/2 for ∛(3V/(4π)) |
| `T^2=\frac{4\pi^2r^3}{GM}` | r | proven | longer: ∛2∛(GMT²/π²)/2 for ∛(GMT²/(4π²)) |
| `T=2\pi\sqrt{\frac{L}{g}}` | L | proven | as good |
| `\sin(\pi x)=a` | x | proven | as good |
| `x^2+y^2\le\pi a` | x, y | proven | as good |
| `(2\pi-2e-1)x>0` | x | proven | the same |
| `(\ln4-2\ln2)x=a` | x | proven | as good |

### 003. `x^2+y^2=a` ; `y=x`, for x, y

By hand:

```
If a < 0:
  No solution
If a = 0:
  (x, y) = (0, 0)
If a > 0:
  (x, y) = (-√(a/2), -√(a/2))
  (x, y) = (√(a/2), √(a/2))
```

The solver:

```
If a ≥ 0:
  (x, y) = (√a√2/2, √a√2/2)
  (x, y) = (-√a√2/2, -√a√2/2)
Otherwise:
  No solution
```

### 013. `x+y=1` ; `x^2+y^2=a`, for x, y

By hand:

```
If a < 1/2:
  No solution
If a = 1/2:
  (x, y) = (1/2, 1/2)
If a > 1/2:
  (x, y) = ((1 - √(2a - 1))/2, (1 + √(2a - 1))/2)
  (x, y) = ((1 + √(2a - 1))/2, (1 - √(2a - 1))/2)
```

The solver:

```
If a ≥ 1/2:
  (x, y) = ((1 - √(2a - 1))/2, (1 + √(2a - 1))/2)
  (x, y) = ((1 + √(2a - 1))/2, (1 - √(2a - 1))/2)
If a < 1/2:
  No solution
```

### 014. `x\pi=a`, for x

By hand and by the solver:

```
x = a/π
```

### 015. `x+y=s` ; `xy=p`, for x, y

By hand:

```
If s^2 < 4p:
  No solution
If s^2 = 4p:
  (x, y) = (s/2, s/2)
If s^2 > 4p:
  (x, y) = ((s - √(s^2 - 4p))/2, (s + √(s^2 - 4p))/2)
  (x, y) = ((s + √(s^2 - 4p))/2, (s - √(s^2 - 4p))/2)
```

The solver:

```
If p = s^2/4:
  (x, y) = (s/2, s/2)
If p > s^2/4:
  No solution
If p < s^2/4:
  (x, y) = ((s - √(s^2 - 4p))/2, (s + √(s^2 - 4p))/2)
  (x, y) = ((s + √(s^2 - 4p))/2, (s - √(s^2 - 4p))/2)
```

### 016. `x^2+y^2=r^2` ; `y=mx+c`, for x, y

By hand:

```
If r^2(1 + m^2) < c^2:
  No solution
If r^2(1 + m^2) = c^2:
  (x, y) = (-mc/(1 + m^2), c/(1 + m^2))
If r^2(1 + m^2) > c^2:
  (x, y) = ((-mc - √(r^2(1 + m^2) - c^2))/(1 + m^2), (c - m√(r^2(1 + m^2) - c^2))/(1 + m^2))
  (x, y) = ((-mc + √(r^2(1 + m^2) - c^2))/(1 + m^2), (c + m√(r^2(1 + m^2) - c^2))/(1 + m^2))
```

The solver:

```
If m^2r^2 - c^2 + r^2 = 0:
  (x, y) = (-cm/(m^2 + 1), c/(m^2 + 1))
If c^2 - m^2r^2 - r^2 > 0:
  No solution
If m^2r^2 - c^2 + r^2 > 0:
  (x, y) = ((-cm + √(m^2r^2 - c^2 + r^2))/(m^2 + 1), (c + m√(m^2r^2 - c^2 + r^2))/(m^2 + 1))
  (x, y) = ((-cm - √(m^2r^2 - c^2 + r^2))/(m^2 + 1), (c - m√(m^2r^2 - c^2 + r^2))/(m^2 + 1))
```

### 017. `y=x^2` ; `y=ax+b`, for x, y

By hand:

```
If a^2 + 4b < 0:
  No solution
If a^2 + 4b = 0:
  (x, y) = (a/2, a^2/4)
If a^2 + 4b > 0:
  (x, y) = ((a - √(a^2 + 4b))/2, (a^2 + 2b - a√(a^2 + 4b))/2)
  (x, y) = ((a + √(a^2 + 4b))/2, (a^2 + 2b + a√(a^2 + 4b))/2)
```

The solver:

```
If b = -a^2/4:
  (x, y) = (a/2, a^2/4)
If b > -a^2/4:
  (x, y) = ((a - √(a^2 + 4b))/2, b + a(a - √(a^2 + 4b))/2)
  (x, y) = ((a + √(a^2 + 4b))/2, b + a(a + √(a^2 + 4b))/2)
If b < -a^2/4:
  No solution
```

### 018. `\frac{x^2}{a^2}+\frac{y^2}{b^2}=1` ; `y=mx+c`, for x, y

By hand:

```
If a = 0:
  No solution
If a ≠ 0 and b = 0:
  No solution
If a ≠ 0 and b ≠ 0 and a^2m^2 + b^2 < c^2:
  No solution
If a ≠ 0 and b ≠ 0 and a^2m^2 + b^2 = c^2:
  (x, y) = (-a^2mc/(a^2m^2 + b^2), b^2c/(a^2m^2 + b^2))
If a ≠ 0 and b ≠ 0 and a^2m^2 + b^2 > c^2:
  (x, y) = ((-a^2mc - ab√(a^2m^2 + b^2 - c^2))/(a^2m^2 + b^2), (b^2c - abm√(a^2m^2 + b^2 - c^2))/(a^2m^2 + b^2))
  (x, y) = ((-a^2mc + ab√(a^2m^2 + b^2 - c^2))/(a^2m^2 + b^2), (b^2c + abm√(a^2m^2 + b^2 - c^2))/(a^2m^2 + b^2))
```

The solver:

```
If a ≠ 0 and b ≠ 0 and a^2m^2 + b^2 - c^2 = 0:
  (x, y) = (-a^2cm/(a^2m^2 + b^2), b^2c/(a^2m^2 + b^2))
If a = 0 and b ≠ 0:
  No solution
If b = 0:
  No solution
If a ≠ 0 and b ≠ 0 and a^2m^2 + b^2 - c^2 > 0:
  (x, y) = ((-a^2cm + √(a^4b^2m^2 + a^2b^4 - a^2b^2c^2))/(a^2m^2 + b^2), (b^2c + m√(a^4b^2m^2 + a^2b^4 - a^2b^2c^2))/(a^2m^2 + b^2))
  (x, y) = ((-a^2cm - √(a^4b^2m^2 + a^2b^4 - a^2b^2c^2))/(a^2m^2 + b^2), (b^2c - m√(a^4b^2m^2 + a^2b^4 - a^2b^2c^2))/(a^2m^2 + b^2))
If a ≠ 0 and b ≠ 0 and c^2 - a^2m^2 - b^2 > 0:
  No solution
```

### 019. `v=u+gt` ; `s=ut+\frac{gt^2}{2}`, for u, t

By hand:

```
If g = 0 and v = 0 and s = 0:
  u = 0, t ∈ ℝ
If g = 0 and v = 0 and s ≠ 0:
  No solution
If g = 0 and v ≠ 0:
  (u, t) = (v, s/v)
If g ≠ 0 and v^2 < 2gs:
  No solution
If g ≠ 0 and v^2 = 2gs:
  (u, t) = (0, v/g)
If g ≠ 0 and v^2 > 2gs:
  (u, t) = (√(v^2 - 2gs), (v - √(v^2 - 2gs))/g)
  (u, t) = (-√(v^2 - 2gs), (v + √(v^2 - 2gs))/g)
```

The solver:

```
If g = 0 and s = 0 and v = 0:
  u = 0
If g = 0 and s ≠ 0 and v = 0:
  No solution
If g = 0 and v ≠ 0:
  (t, u) = (s/v, v)
If g ≠ 0 and 2gs - v^2 = 0:
  (t, u) = (v/g, 0)
If g ≠ 0 and v^2 - 2gs > 0:
  (t, u) = ((v + √(v^2 - 2gs))/g, -√(v^2 - 2gs))
  (t, u) = ((v - √(v^2 - 2gs))/g, √(v^2 - 2gs))
If 2gs - v^2 > 0:
  No solution
```

### 020. `xy=a` ; `x^2+y^2=b`, for x, y

By hand:

```
If a = 0 and b = 0:
  (x, y) = (0, 0)
If b < 2a:
  No solution
If b ≥ 2a and b < -2a:
  No solution
If a > 0 and b = 2a:
  (x, y) = (-√a, -√a)
  (x, y) = (√a, √a)
If a < 0 and b = -2a:
  (x, y) = (-√(-a), √(-a))
  (x, y) = (√(-a), -√(-a))
If b > 2a and b > -2a:
  (x, y) = ((√(b + 2a) + √(b - 2a))/2, (√(b + 2a) - √(b - 2a))/2)
  (x, y) = ((√(b + 2a) - √(b - 2a))/2, (√(b + 2a) + √(b - 2a))/2)
  (x, y) = ((-√(b + 2a) + √(b - 2a))/2, (-√(b + 2a) - √(b - 2a))/2)
  (x, y) = ((-√(b + 2a) - √(b - 2a))/2, (-√(b + 2a) + √(b - 2a))/2)
```

The solver:

```
If a = 0 and b = 0:
  (x, y) = (0, 0)
If a = 0 and b > 0:
  (x, y) = (0, -√b)
  (x, y) = (0, √b)
  (x, y) = (-√b, 0)
  (x, y) = (√b, 0)
If b = -2a and b > 0:
  (x, y) ≈ (r₁, a/x)
  (x, y) ≈ (r₂, a/x)
If a > 0 and b = 2a:
  (x, y) ≈ (r₁, a/x)
  (x, y) ≈ (r₂, a/x)
If 2a ≤ b < -2a:
  No solution
If a ≠ 0 and b > -2a and b > 2a:
  (x, y) ≈ (r₁, a/x)
  (x, y) ≈ (r₂, a/x)
  (x, y) ≈ (r₃, a/x)
  (x, y) ≈ (r₄, a/x)
If b < 2a:
  No solution
  r₁: the smallest real root of r₁^4 - br₁^2 + a^2 = 0
  r₂: the 2nd smallest real root of r₂^4 - br₂^2 + a^2 = 0
  r₃: the 3rd smallest real root of r₃^4 - br₃^2 + a^2 = 0
  r₄: the 4th smallest real root of r₄^4 - br₄^2 + a^2 = 0
```

### 021. `x^2=a^4` ; `x^3=b^4`, for x

By hand:

```
If a^6 = b^4:
  x = a^2
If a^6 ≠ b^4:
  No solution
```

The solver:

```
If b^2 - a^3 = 0 and a^3 + b^2 ≤ 0:
  x = 0
If b^2 - a^3 = 0 and a^3 + b^2 ≠ 0:
  x = a^2
If b^2 - a^3 ≠ 0 and a^3 + b^2 = 0:
  x = a^2
If b^2 - a^3 ≠ 0 and a^3 + b^2 ≠ 0:
  No solution
```

### 022. `x+y+z=a` ; `xy+yz+zx=b` ; `xyz=c`, for x, y, z

By hand:

```
If a^2b^2 - 4b^3 - 4a^3c + 18abc - 27c^2 < 0:
  No solution
If a^2b^2 - 4b^3 - 4a^3c + 18abc - 27c^2 = 0 and a^2 = 3b:
  (x, y, z) = (a/3, a/3, a/3)
If a^2b^2 - 4b^3 - 4a^3c + 18abc - 27c^2 = 0 and a^2 ≠ 3b:
  (x, y, z) = ((ab - 9c)/(2(a^2 - 3b)), (ab - 9c)/(2(a^2 - 3b)), a - (ab - 9c)/(a^2 - 3b))
  (x, y, z) = ((ab - 9c)/(2(a^2 - 3b)), a - (ab - 9c)/(a^2 - 3b), (ab - 9c)/(2(a^2 - 3b)))
  (x, y, z) = (a - (ab - 9c)/(a^2 - 3b), (ab - 9c)/(2(a^2 - 3b)), (ab - 9c)/(2(a^2 - 3b)))
If a^2b^2 - 4b^3 - 4a^3c + 18abc - 27c^2 > 0:
  (x, y, z) = (r₁, r₂, r₃)
  (x, y, z) = (r₁, r₃, r₂)
  (x, y, z) = (r₂, r₁, r₃)
  (x, y, z) = (r₂, r₃, r₁)
  (x, y, z) = (r₃, r₁, r₂)
  (x, y, z) = (r₃, r₂, r₁)
  r₁: the smallest real root of r₁^3 - ar₁^2 + br₁ - c = 0
  r₂: the 2nd smallest real root of r₂^3 - ar₂^2 + br₂ - c = 0
  r₃: the 3rd smallest real root of r₃^3 - ar₃^2 + br₃ - c = 0
```

The solver:

```
If b ≠ a^2/3 and 4a^3c - a^2b^2 - 18abc + 4b^3 + 27c^2 = 0:
  (x, y, z) = (a + 2(ab - 9c)/(6b - 2a^2), (ab - 9c)/(2a^2 - 6b), (ab - 9c)/(2a^2 - 6b))
  (x, y, z) = ((ab - 9c)/(2a^2 - 6b), a + 2(ab - 9c)/(6b - 2a^2), (ab - 9c)/(2a^2 - 6b))
  (x, y, z) = ((ab - 9c)/(2a^2 - 6b), (ab - 9c)/(2a^2 - 6b), a + 2(ab - 9c)/(6b - 2a^2))
If b = a^2/3 and c = a^3/27:
  (x, y, z) = (a/3, a/3, a/3)
If 4a^3c - a^2b^2 - 18abc + 4b^3 + 27c^2 > 0:
  No solution
If a^2b^2 - 4a^3c + 18abc - 4b^3 - 27c^2 > 0:
  (x, y, z) ≈ (r₁, r₂, r₃)
  (x, y, z) ≈ (r₁, r₃, r₂)
  (x, y, z) ≈ (r₂, r₁, r₃)
  (x, y, z) ≈ (r₂, r₃, r₁)
  (x, y, z) ≈ (r₃, r₁, r₂)
  (x, y, z) ≈ (r₃, r₂, r₁)
  r₁: the smallest real root of r₁^3 - ar₁^2 + br₁ - c = 0
  r₂: the 2nd smallest real root of r₂^3 - ar₂^2 + br₂ - c = 0
  r₃: the 3rd smallest real root of r₃^3 - ar₃^2 + br₃ - c = 0
```

### 023. `x^2+y^2=1` ; `uy=vx`, for x, y

By hand:

```
If u = 0 and v = 0:
  -1 ≤ x ≤ 1 and y = -√(1 - x^2)
  -1 ≤ x ≤ 1 and y = √(1 - x^2)
If u ≠ 0:
  (x, y) = (-u/√(u^2 + v^2), -v/√(u^2 + v^2))
  (x, y) = (u/√(u^2 + v^2), v/√(u^2 + v^2))
If u = 0 and v ≠ 0:
  (x, y) = (-u/√(u^2 + v^2), -v/√(u^2 + v^2))
  (x, y) = (u/√(u^2 + v^2), v/√(u^2 + v^2))
```

The solver:

```
If u = 0 and v = 0:
  x = -1 and y = 0
  or -1 < x < 1 and:
    y = -√(1 - x^2)
    or y = √(1 - x^2)
  or x = 1 and y = 0
If u = 0 and v ≠ 0:
  (x, y) = (0, -1)
  (x, y) = (0, 1)
If u ≠ 0:
  (x, y) = (√(u^4 + u^2v^2)/(u^2 + v^2), v√(u^4 + u^2v^2)/(u^3 + uv^2))
  (x, y) = (-√(u^4 + u^2v^2)/(u^2 + v^2), -v√(u^4 + u^2v^2)/(u^3 + uv^2))
```

### 024. `vxy+ux^2+x=0` ; `uy^2+x^2=0`, for x, y

By hand:

```
If u > 0:
  (x, y) = (0, 0)
If u = 0:
  x = 0, y ∈ ℝ
If u < 0 and u^3 + v^2 = 0:
  (x, y) = (0, 0)
  (x, y) = (u^2/(2v^2), -1/(2v))
If u < 0 and u^3 + v^2 ≠ 0:
  (x, y) = (0, 0)
  (x, y) = (-√(-u)/(u√(-u) - v), 1/(u√(-u) - v))
  (x, y) = (-√(-u)/(u√(-u) + v), -1/(u√(-u) + v))
```

The solver:

```
If v < 0 and u^3 + v^2 = 0:
  (x, y) = (0, 0)
  (x, y) = (-1/(2u), 1/(2√(-u^3)))
If v > 0 and u^3 + v^2 = 0:
  (x, y) = (0, 0)
  (x, y) = (-1/(2u), -1/(2√(-u^3)))
If u < 0 and v = 0:
  (x, y) = (0, 0)
  (x, y) = (-1/u, -√(-u/u^2)/u)
  (x, y) = (-1/u, √(-u/u^2)/u)
If u = 0:
  x = 0
If v ≠ 0 and u^3 + v^2 < 0:
  (x, y) = (0, 0)
  (x, y) = ((-u^2 - √(-uv^2))/(u^3 + v^2), (-v^2 + u√(-uv^2))/(u^3v + v^3))
  (x, y) = ((-u^2 + √(-uv^2))/(u^3 + v^2), (-v^2 - u√(-uv^2))/(u^3v + v^3))
If u < 0 and u^3 + v^2 > 0:
  (x, y) = (0, 0)
  (x, y) = ((-u^2 - √(-uv^2))/(u^3 + v^2), (-v^2 + u√(-uv^2))/(u^3v + v^3))
  (x, y) = ((-u^2 + √(-uv^2))/(u^3 + v^2), (-v^2 - u√(-uv^2))/(u^3v + v^3))
If u > 0:
  (x, y) = (0, 0)
```

### 025. `ax+by=a` ; `bx+ay=b`, for x, y

By hand:

```
If a = 0 and b = 0:
  All real numbers
If a = b and b ≠ 0:
  x = 1 - y, y ∈ ℝ
If a = -b and b ≠ 0:
  x = y + 1, y ∈ ℝ
If a^2 ≠ b^2:
  (x, y) = (1, 0)
```

The solver:

```
If a = 0 and b = 0:
  x, y ∈ ℝ
If a = 0 and b ≠ 0:
  (x, y) = (1, 0)
If a ≠ 0 and a^2 - b^2 = 0:
  x = (a - by)/a, y ∈ ℝ
If a ≠ 0 and a^2 - b^2 ≠ 0:
  (x, y) = (1, 0)
```

### 026. `x^3+bx+a=0`, for x

By hand:

```
If a = 0 and b = 0:
  x = 0
If b ≠ 0 and 27a^2 + 4b^3 = 0:
  x = 3a/b
  x = -3a/(2b)
If 27a^2 + 4b^3 < 0:
  x = r₁
  x = r₂
  x = r₃
If 27a^2 + 4b^3 > 0:
  x = r₁
  r₁: the smallest real root of r₁^3 + r₁b + a = 0
  r₂: the 2nd smallest real root of r₂^3 + r₂b + a = 0
  r₃: the 3rd smallest real root of r₃^3 + r₃b + a = 0
```

The solver:

```
If a = 0 and b = 0:
  x = 0
If a ≠ 0 and 4b^3 + 27a^2 = 0:
  x = 3a/b
  x = -3a/(2b)
If 4b^3 + 27a^2 > 0:
  x = r₁
If 4b^3 + 27a^2 < 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^3 + br₁ + a = 0
  r₂: the 2nd smallest real root of r₂^3 + br₂ + a = 0
  r₃: the 3rd smallest real root of r₃^3 + br₃ + a = 0
```

### 027. `x^5+ax+b=0`, for x

By hand:

```
If a = 0 and b = 0:
  x = 0
If a ≠ 0 and 256a^5 + 3125b^4 = 0:
  x = r₁
  x = r₂
If 256a^5 + 3125b^4 < 0:
  x = r₁
  x = r₂
  x = r₃
If 256a^5 + 3125b^4 > 0:
  x = r₁
  r₁: the smallest real root of r₁^5 + ar₁ + b = 0
  r₂: the 2nd smallest real root of r₂^5 + ar₂ + b = 0
  r₃: the 3rd smallest real root of r₃^5 + ar₃ + b = 0
```

The solver:

```
If a = 0 and b = 0:
  x = 0
If b ≠ 0 and 256a^5 + 3125b^4 = 0:
  x = r₁
  x = r₂
If 256a^5 + 3125b^4 < 0:
  x = r₁
  x = r₂
  x = r₃
If 256a^5 + 3125b^4 > 0:
  x = r₁
  r₁: the smallest real root of r₁^5 + ar₁ + b = 0
  r₂: the 2nd smallest real root of r₂^5 + ar₂ + b = 0
  r₃: the 3rd smallest real root of r₃^5 + ar₃ + b = 0
```

### 028. `\frac{x^5+a}{x-m}=0`, for x

By hand:

```
If m^5 + a = 0:
  No solution
If m^5 + a ≠ 0:
  x = r₁
  r₁: the smallest real root of r₁^5 + a = 0
```

The solver:

```
If a = -m^5:
  No solution
If a ≠ -m^5:
  x = r₁
  r₁: the smallest real root of r₁^5 + a = 0
```

### 029. `x^3-ax^2+bx-1=0`, for x

By hand:

```
If a^2b^2 - 4a^3 - 4b^3 + 18ab - 27 < 0:
  x = r₁
If a^2b^2 - 4a^3 - 4b^3 + 18ab - 27 = 0 and a^2 = 3b:
  x = 1
If a^2b^2 - 4a^3 - 4b^3 + 18ab - 27 = 0 and a^2 ≠ 3b:
  x = (ab - 9)/(2(a^2 - 3b))
  x = a - (ab - 9)/(a^2 - 3b)
If a^2b^2 - 4a^3 - 4b^3 + 18ab - 27 > 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^3 - ar₁^2 + br₁ - 1 = 0
  r₂: the 2nd smallest real root of r₂^3 - ar₂^2 + br₂ - 1 = 0
  r₃: the 3rd smallest real root of r₃^3 - ar₃^2 + br₃ - 1 = 0
```

The solver:

```
If b ≠ a^2/3 and 4a^3 - a^2b^2 + 4b^3 - 18ab + 27 = 0:
  x = (ab - 9)/(2a^2 - 6b)
  x = a + 2(ab - 9)/(6b - 2a^2)
If a = 3 and b = 3:
  x = 1
If 4a^3 - a^2b^2 + 4b^3 - 18ab + 27 > 0:
  x = r₁
If a^2b^2 - 4a^3 - 4b^3 + 18ab - 27 > 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^3 - ar₁^2 + br₁ - 1 = 0
  r₂: the 2nd smallest real root of r₂^3 - ar₂^2 + br₂ - 1 = 0
  r₃: the 3rd smallest real root of r₃^3 - ar₃^2 + br₃ - 1 = 0
```

### 030. `x^3-3a^2x+2a^3-1=0` ; `x>b`, for x

By hand:

```
If 4a^3 < 1 and b^3 - 3a^2b + 2a^3 - 1 < 0:
  x = r₁
If 4a^3 < 1 and b^3 - 3a^2b + 2a^3 - 1 ≥ 0:
  No solution
If 4a^3 = 1 and b < -a:
  x = -a
  x = 2a
If 4a^3 = 1 and -a ≤ b < 2a:
  x = 2a
If 4a^3 = 1 and b ≥ 2a:
  No solution
If 4a^3 > 1 and b < -a and b^3 - 3a^2b + 2a^3 - 1 < 0:
  x = r₁
  x = r₂
  x = r₃
If 4a^3 > 1 and b < -a and b^3 - 3a^2b + 2a^3 - 1 ≥ 0:
  x = r₂
  x = r₃
If 4a^3 > 1 and -a ≤ b < a and b^3 - 3a^2b + 2a^3 - 1 > 0:
  x = r₂
  x = r₃
If 4a^3 > 1 and -a ≤ b < a and b^3 - 3a^2b + 2a^3 - 1 ≤ 0:
  x = r₃
If 4a^3 > 1 and b ≥ a and b^3 - 3a^2b + 2a^3 - 1 < 0:
  x = r₃
If 4a^3 > 1 and b ≥ a and b^3 - 3a^2b + 2a^3 - 1 ≥ 0:
  No solution
  r₁: the smallest real root of r₁^3 - 3a^2r₁ + 2a^3 - 1 = 0
  r₂: the 2nd smallest real root of r₂^3 - 3a^2r₂ + 2a^3 - 1 = 0
  r₃: the 3rd smallest real root of r₃^3 - 3a^2r₃ + 2a^3 - 1 = 0
```

The solver:

```
If -a < b ≤ a and 2a^3 - 3a^2b + b^3 - 1 = 0:
  x = r₁
If b < -a and 2a^3 - 3a^2b + b^3 - 1 = 0:
  x = r₂
  x = r₁
If -a ≤ b ≤ a and 4a^3 = 1:
  x = r₂
If b > a and 3a^2b - 2a^3 - b^3 + 1 > 0 and 4a^3 = 1:
  x = r₂
If b < -a and 4a^3 = 1:
  x = (2a^3 - 1)/(2a^2)
  x = (1 - 2a^3)/a^2
If b ≤ a and 2a^3 - 3a^2b + b^3 - 1 > 0:
  x = r₂
  x = r₁
If b > a and 2a^3 - 3a^2b + b^3 - 1 ≥ 0:
  No solution
If b ≥ -a and 3a^2b - 2a^3 - b^3 + 1 > 0 and 4a^3 > 1:
  x = r₁
If 3a^2b - 2a^3 - b^3 + 1 > 0 and 4a^3 < 1:
  x = r₃
If b < -a and 3a^2b - 2a^3 - b^3 + 1 > 0 and 4a^3 > 1:
  x = r₃
  x = r₂
  x = r₁
  r₁: the 3rd smallest real root of r₁^3 - 3a^2r₁ + 2a^3 - 1 = 0
  r₂: the 2nd smallest real root of r₂^3 - 3a^2r₂ + 2a^3 - 1 = 0
  r₃: the smallest real root of r₃^3 - 3a^2r₃ + 2a^3 - 1 = 0
```

### 031. `A=\pi r^2`, for r

By hand:

```
If A < 0:
  No solution
If A = 0:
  r = 0
If A > 0:
  r = -√(A/π)
  r = √(A/π)
```

The solver:

```
If A = 0:
  r = 0
If A > 0:
  r = √(πA)/π
  r = -√(πA)/π
If A < 0:
  No solution
```

### 032. `ax^2+ex+1=0`, for x

By hand:

```
If a = 0:
  x = -1/e
If a = e^2/4:
  x = -2/e
If a ≠ 0 and a < e^2/4:
  x = (-e - √(e^2 - 4a))/(2a)
  x = (-e + √(e^2 - 4a))/(2a)
If a > e^2/4:
  No solution
```

The solver:

```
If a = 0:
  x = -e^(-1)
If a = e^2/4:
  x = -2e^(-1)
If a ≠ 0 and a < e^2/4:
  x = (-e - √(e^2 - 4a))/(2a)
  x = (-e + √(e^2 - 4a))/(2a)
If a > e^2/4:
  No solution
```

### 033. `\sqrt{2}x^2+\sqrt{3}x+a=0`, for x

By hand:

```
If a < 3√2/8:
  x = (-√3 - √(3 - 4a√2))/(2√2)
  x = (-√3 + √(3 - 4a√2))/(2√2)
If a = 3√2/8:
  x = -√6/4
If a > 3√2/8:
  No solution
```

The solver:

```
If a = 3√2/8:
  x = -√6/4
If a < 3√2/8:
  x = √2(√(3 - 4a√2) - √3)/4
  x = √2(-√3 - √(3 - 4a√2))/4
If a > 3√2/8:
  No solution
```

### 034. `V=\frac{4}{3}\pi r^3`, for r

By hand:

```
r = ∛(3V/(4π))
```

The solver:

```
r = ∛6∛(V/π)/2
```

### 035. `T^2=\frac{4\pi^2r^3}{GM}`, for r

By hand:

```
If G = 0:
  No solution
If G ≠ 0 and M = 0:
  No solution
If G ≠ 0 and M ≠ 0:
  r = ∛(GMT^2/(4π^2))
```

The solver:

```
If M = 0:
  No solution
If G = 0 and M ≠ 0:
  No solution
If G ≠ 0 and M ≠ 0:
  r = ∛2∛(GMT^2/π^2)/2
```

### 036. `T=2\pi\sqrt{\frac{L}{g}}`, for L

By hand:

```
If g = 0:
  No solution
If g ≠ 0 and T < 0:
  No solution
If g ≠ 0 and T ≥ 0:
  L = gT^2/(4π^2)
```

The solver:

```
If g = 0:
  No solution
If T ≥ 0 and g ≠ 0:
  L = g(T/π)^2/4
If T < 0 and g ≠ 0:
  No solution
```

### 037. `\sin(\pi x)=a`, for x

By hand:

```
If a = -1:
  x = -1/2 + 2k, k ∈ ℤ
If a = 1:
  x = 1/2 + 2k, k ∈ ℤ
If a^2 < 1:
  x = arcsin(a)/π + 2k, k ∈ ℤ
  x = 1 - arcsin(a)/π + 2k, k ∈ ℤ
If a^2 > 1:
  No solution
```

The solver:

```
If a = -1:
  x = -1/2 + 2k, k ∈ ℤ
If a = 1:
  x = 1/2 + 2k, k ∈ ℤ
If a^2 < 1:
  x = arcsin(a)/π + 2k, k ∈ ℤ
  x = (π - arcsin(a))/π + 2k, k ∈ ℤ
If a^2 > 1:
  No solution
```

### 038. `x^2+y^2\le\pi a`, for x, y

By hand:

```
If a < 0:
  No solution
If a = 0:
  (x, y) = (0, 0)
If a > 0:
  -√(πa) ≤ x ≤ √(πa) and -√(πa - x^2) ≤ y ≤ √(πa - x^2)
```

The solver:

```
If a = 0:
  (x, y) = (0, 0)
If a > 0:
  -√(πa) ≤ x ≤ √(πa) and -√(πa - x^2) ≤ y ≤ √(πa - x^2)
If a < 0:
  No solution
```

### 039. `(2\pi-2e-1)x>0`, for x

By hand and by the solver:

```
x ∈ (-∞, 0)
```

### 040. `(\ln4-2\ln2)x=a`, for x

By hand:

```
If a = 0:
  All real numbers
If a ≠ 0:
  No solution
```

The solver:

```
If a = 0:
  All real numbers
Otherwise:
  No solution
```

## Part 4: numbers that move with the list

**Planted mistakes.** Each right answer is changed in one place, and the checker must not call the changed one proven. No wrong answer is proven in any of the 406 problems, and none is even "tested" in the new rows.

- New rows: the 29 benchmark problems of Part 3, related-c9 (answered since W3a), and six small problems with constants: x² − (π + a)x + πa = 0, x² < πa, ex + a > 0, x + y = π with x − y = a, |x| = πa, ax = π.
- Fewer changes to plant, because the answers have fewer cases:

| Row | Recorded: planted, refused, other right answers, stopped, tested | Now |
|---|---|---|
| plant-k1 | 71, 68, 3, 0, 0 | 40, 40, 0, 0, 0 |
| plant-k3 | 106, 100, 6, 0, 0 | 87, 83, 4, 0, 0 |
| plant-k6 | 223, 187, 36, 0, 0 | 114, 114, 0, 0, 0 |
| related-c2 | 70, 59, 3, 0, 8 | 40, 38, 0, 2, 0 |

**Recorded answers:** 5,695 in all. 5,622 are exact, 2 are equal in meaning as before, and 71 differ: the problems of Parts 1 and 2 with their copies from the page.

**Recorded routes:** all 2,904 as before.

**Pinned work of all recorded answers:** 94,762,488,646 units (recorded 90,866,907,188) and 2,220,023,904 words (recorded 1,275,316,529). Most of the increase is problems that were refused at once and are now solved.

**Benchmark grades of older problems:** 003 from "gap" to "weaker form", 013 and 014 from "gap" to "pass".
