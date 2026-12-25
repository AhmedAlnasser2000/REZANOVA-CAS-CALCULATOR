# W3a: recorded answers that change (for the owner's list)

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

State after task 3's second part (2026-12-25), measured with `REZANOVA_RESPONSE_REPORT` on the vectors lane. Nothing is re-recorded until the owner approves this list (it grows with tasks 4 and 5).

- **Responses:** 5,695 recorded; 5,651 exact, 2 by meaning (L1257 and its page copy, as before), 42 differ: 21 entries below and their page copies.
- **Routes:** all 2,904 as recorded.
- **Kinds of change:**
  - conditions on two or more letters written as signs, with formulas where roots meet (decision 5 of the design): L57, L66 (real), L499, L658, L804 (real), L852, L885, L887, L903, L1255;
  - a refusal that becomes an answer: L686, (x⁵ + a)/(x − m) = 0;
  - stored side order of an equation only, text unchanged (owner's decision of 2026-12-25, "Take the fix"): L816, L818, L914, L1154, L1273, L1274, L1275 (real and, where listed, complex).
- Every changed answer is proven ("independent"); none carries a −(…) wrapped around a sum (L1255 had three today).
- The pinned work total of `response_outputs_are_the_same_everywhere` changes with these answers; it is re-pinned with them. After decision 17 and the clutter fixes the responses are byte for byte those of the third part, and the total is 91,528,481,602 units and 1,397,928,688 words (pinned 90,866,907,188 and 1,275,316,529); the texts are unchanged, the work moves with the new proofs.
- **Benchmark grades** (`benchmarks/equation/grades.tsv`): w3-par-003 and w3-par-013 move from `gap` to `review` (answered; the forms are graded by the owner). No other grade moves.
- **Planted mistakes** (`tests/vectors/planted.tsv`): no planted wrong answer is proven. The pinned counts change for w3-par-003 and w3-par-013 (new rows, 19 planted answers each, all refuted), plant-k1 (71 → 40 planted), plant-k3 (106 → 87), plant-k6 (223 → 114), related-c2 (70 → 39) and related-c9 (new row), because their answers have fewer cases. After decision 17 (the letter order from the polynomials): related-c2 has 39 planted, 36 refuted and 3 stopped (all 39 refuted before), and related-c9 38 planted, 37 refuted, 1 stopped (38: 36 refuted, 1 proven as another right answer, 1 stopped), because x⁵ + ax + b's answer now has an equation where it had a ≥; each planted change was compared one by one, none is proven.
- **Letter names:** plant-k1 left the list of problems whose answers depend on what the letters are called (`NAMES_MATTER` in `tests/planted.rs`): with its letters reversed it is now answered and proven like the original. related-c2 left it too with decision 17: with its letters reversed it is answered in the same 4 cases and proven. The list is now empty.

### L57/real (and its page copy): `a(x+b)^4+c=d`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L66/real (and its page copy): `a x^3+b x+c=0`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L499/real (and its page copy): `(x^2+a)^2-b*(x^2+a)+4=0`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L658/real (and its page copy): `x^3+p*x+q=0`

Before (success, independent):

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
```

Now (success, independent):

```
If p ≠ 0 and 4p^3 + 27q^2 = 0:
  x = -3q/(2p)
  x = 3q/p
If p = 0 and q = 0:
  x = r₁
If 4p^3 + 27q^2 > 0:
  x = r₁
If 4p^3 + 27q^2 < 0:
  x = r₁
  x = r₂
  x = r₃
```

### L686/real (and its page copy): `\frac{x^5+a}{x-m}=0`

Before (error, not-applicable):

```
Not solved yet: a parameter case bounded by a root of degree ≥ 3 in the other parameters
```

Now (success, independent):

```
If a = -m^5:
  No solution
If a ≠ -m^5:
  x = r₁
```

### L804/real (and its page copy): `a*z^3+b*z+c=0`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L816/real (and its page copy): `a z+b=c`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L816/complex (and its page copy): `a z+b=c`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L818/real (and its page copy): `a z+b=c z+d`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L818/complex (and its page copy): `a z+b=c z+d`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L852/real (and its page copy): `x^4+p*x^2+r=0`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L885/real (and its page copy): `\frac{1}{xz}=a`

Before (success, independent):

```
If a = 0:
  No solution
If a ≠ 0 and z = 0:
  No solution
If a ≠ 0 and z ≠ 0:
  x = 1/(az)
```

Now (success, independent):

```
If a = 0 and z ≠ 0:
  No solution
If z = 0:
  No solution
If a ≠ 0 and z ≠ 0:
  x = 1/(az)
```

### L887/real (and its page copy): `\frac{1}{z-a}=\frac{1}{z-b}`

Before (success, independent):

```
If b = a:
  z ∈ (-∞, a) ∪ (a, ∞)
If b ≠ a:
  No solution
```

Now (success, independent):

```
If b = a:
  z ∈ (-∞, a) ∪ (a, ∞)
Otherwise:
  No solution
```

### L903/real (and its page copy): `x^{12}-a x^6+b=0`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L914/real (and its page copy): `\sin\left(A z+B\right)=c`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L1154/real (and its page copy): `a x+b=c`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L1154/complex (and its page copy): `a x+b=c`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L1255/real (and its page copy): `a*(z^2+1)^3+c=d`

Before (success, independent):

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
```

Now (success, independent):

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
```

### L1273/real (and its page copy): `a e^z+c=d`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L1274/real (and its page copy): `a\ln\left(z\right)+c=d`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

### L1275/real (and its page copy): `a\sin\left(z\right)+c=d`

Stored side order of an equation only (0 = X → X = 0); the text is unchanged. Owner's decision of 2026-12-25 ("Take the fix").

