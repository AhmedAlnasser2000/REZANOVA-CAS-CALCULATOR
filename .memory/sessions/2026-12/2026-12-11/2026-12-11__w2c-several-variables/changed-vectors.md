# W2c: the recorded outputs the wiring changes

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Summary

Date: 2026-12-11. The vectors lane (`cargo test --profile vectors -p rezanova-equation --test vectors -- --ignored --skip slow_`) on commit 11/n's code, against the recorded outputs: the base, polynomial and route vectors are unchanged byte for byte, work included. **18 corpus runs change**, each in the real and the complex domain and through the referee and the page (72 entries in `responses.tsv`). Every changed answer is a success the engine's own verifier accepted (`result.rs` verifies before answering), and each was checked by hand below. The work pin of the responses (`responses-outputs.txt`) changes for every run reaching a wiring point.

**Status:** approved by the user (decision 32) and re-recorded: the 72 lines of `tests/vectors/responses.tsv` take Rust's referee-mode output, and `responses-outputs.txt` is re-pinned from 91,057,814,628 work units and 1,520,995,638 allocation units to 91,055,990,854 and 1,522,109,905 (the wiring adds work; the new closed forms save more). The vectors lane passes, with the tally unchanged (5,693 exact).

## L488: `(x^2+a)^2-5(x^2+a)+4=0`

**Hand check:** (x² + a)² − 5(x² + a) + 4 = (x² + a − 1)(x² + a − 4): x² = 1 − a or 4 − a. Real: four roots for a ≤ 1, two for 1 < a ≤ 4, none above; at a = 1 and a = 4 a root of value 0 is listed twice (±√0), the set is unchanged.

**Real, before:**

```
If 4 = a:
  x = 0
If a = 1:
  x = -√3 ≈ -1.732051
  x = 0
  x = √3 ≈ 1.732051
If a < 1:
  x = r₃
  x = r₄
  x = r₅
  x = r₆
If 1 < a < 4:
  x = r₃
  x = r₄
If a > 4:
  No solution
  r₃: the smallest real root of r₃^4 + r₃^2(-5 + 2a) + 4 + a^2 - 5a = 0
  r₄: the 2nd smallest real root of r₄^4 + r₄^2(-5 + 2a) + 4 + a^2 - 5a = 0
  r₅: the 3rd smallest real root of r₅^4 + r₅^2(-5 + 2a) + 4 + a^2 - 5a = 0
  r₆: the 4th smallest real root of r₆^4 + r₆^2(-5 + 2a) + 4 + a^2 - 5a = 0
```

**Real, after:**

```
If a ≤ 1:
  x = √(-4(a - 1))/2
  x = √(-4(a - 4))/2
  x = -√(-4(a - 1))/2
  x = -√(-4(a - 4))/2
If 1 < a ≤ 4:
  x = √(-4(a - 4))/2
  x = -√(-4(a - 4))/2
If a > 4:
  No solution
```

**Complex, before:**

```
x is any root of x^4 + x^2(-5 + 2a) + 4 + a^2 - 5a = 0
```

**Complex, after:**

```
x = √(-4(a - 1))/2
x = √(-4(a - 4))/2
x = -√(-4(a - 1))/2
x = -√(-4(a - 4))/2
```

## L493: `(x+a)^4-5(x+a)^2+4=0`

**Hand check:** ((x + a)² − 1)((x + a)² − 4): x = ±1 − a, ±2 − a.

**Real, before:**

```
x = r₁
x = r₂
x = r₃
x = r₄
  r₁: the smallest real root of r₁^4 + 4ar₁^3 + r₁^2(-5 + 6a^2) + r₁(4a^3 - 10a) + 4 - 5a^2 + a^4 = 0
  r₂: the 2nd smallest real root of r₂^4 + 4ar₂^3 + r₂^2(-5 + 6a^2) + r₂(4a^3 - 10a) + 4 - 5a^2 + a^4 = 0
  r₃: the 3rd smallest real root of r₃^4 + 4ar₃^3 + r₃^2(-5 + 6a^2) + r₃(4a^3 - 10a) + 4 - 5a^2 + a^4 = 0
  r₄: the 4th smallest real root of r₄^4 + 4ar₄^3 + r₄^2(-5 + 6a^2) + r₄(4a^3 - 10a) + 4 - 5a^2 + a^4 = 0
```

**Real, after:**

```
x = 2 - a
x = -2 - a
x = 1 - a
x = -1 - a
```

**Complex, before:**

```
x is any root of x^4 + 4ax^3 + x^2(-5 + 6a^2) + x(4a^3 - 10a) + 4 - 5a^2 + a^4 = 0
```

**Complex, after:**

```
x = 2 - a
x = -2 - a
x = 1 - a
x = -1 - a
```

## L494: `(a+x)^2=4`

**Hand check:** (a + x)² = 4: x = ±2 − a (the old radical simplifies to the same).

**Real, before:**

```
x = (√(4a^2 - 4(a^2 - 4)) - 2a)/2
x = (-2a - √(4a^2 - 4(a^2 - 4)))/2
```

**Real, after:**

```
x = 2 - a
x = -2 - a
```

**Complex, before:**

```
x = (√(4a^2 - 4(a^2 - 4)) - 2a)/2
x = (-2a - √(4a^2 - 4(a^2 - 4)))/2
```

**Complex, after:**

```
x = 2 - a
x = -2 - a
```

## L495: `(a+x)^2=1`

**Hand check:** (a + x)² = 1: x = ±1 − a.

**Real, before:**

```
x = (-2a - √(4a^2 - 4(a^2 - 1)))/2
x = (√(4a^2 - 4(a^2 - 1)) - 2a)/2
```

**Real, after:**

```
x = 1 - a
x = -1 - a
```

**Complex, before:**

```
x = (-2a - √(4a^2 - 4(a^2 - 1)))/2
x = (√(4a^2 - 4(a^2 - 1)) - 2a)/2
```

**Complex, after:**

```
x = 1 - a
x = -1 - a
```

## L501: `(x^7+a)^2-5(x^7+a)+4=0`

**Hand check:** (x⁷ + a − 1)(x⁷ + a − 4): x⁷ = 1 − a or 4 − a; one real seventh root each.

**Real, before:**

```
x = r₁
x = r₂
  r₁: the smallest real root of r₁^14 + r₁^7(-5 + 2a) + 4 + a^2 - 5a = 0
  r₂: the 2nd smallest real root of r₂^14 + r₂^7(-5 + 2a) + 4 + a^2 - 5a = 0
```

**Real, after:**

```
x = (1 - a)^(1/7)
x = (4 - a)^(1/7)
```

**Complex, before:**

```
x is any root of x^14 + x^7(-5 + 2a) + 4 + a^2 - 5a = 0
```

**Complex, after:**

```
x is any root of x^7 - 1 + a = 0
x is any root of x^7 - 4 + a = 0
```

## L772: `x^3-a*x^2=0`

**Hand check:** x²(x − a): x = 0, a.

**Real, before:**

```
x = (a - √(a^2))/2
x = (a + √(a^2))/2
```

**Real, after:**

```
x = 0
x = a
```

**Complex, before:**

```
x = (a - √(a^2))/2
x = (a + √(a^2))/2
```

**Complex, after:**

```
x = 0
x = a
```

## L773: `x^5-a*x^3=0`

**Hand check:** x³(x² − a): 0, and ±√a when a > 0.

**Real, before:**

```
If a ≤ 0:
  x = r₁
If a > 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^3 - ar₁ = 0
  r₂: the 2nd smallest real root of r₂^3 - ar₂ = 0
  r₃: the 3rd smallest real root of r₃^3 - ar₃ = 0
```

**Real, after:**

```
If a ≤ 0:
  x = 0
Otherwise:
  x = 0
  x = √a
  x = -√a
```

**Complex, before:**

```
x is any root of x^3 - ax = 0
```

**Complex, after:**

```
x = 0
x = √a
x = -√a
```

## L774: `x^{12}-a*x^{10}=0`

**Hand check:** x¹⁰(x² − a): as L773.

**Real, before:**

```
If a ≤ 0:
  x = r₁
If a > 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^3 - ar₁ = 0
  r₂: the 2nd smallest real root of r₂^3 - ar₂ = 0
  r₃: the 3rd smallest real root of r₃^3 - ar₃ = 0
```

**Real, after:**

```
If a ≤ 0:
  x = 0
Otherwise:
  x = 0
  x = √a
  x = -√a
```

**Complex, before:**

```
x is any root of x^3 - ax = 0
```

**Complex, after:**

```
x = 0
x = √a
x = -√a
```

## L775: `(x+c)^3-a*(x+c)^2=0`

**Hand check:** (x + c)²(x + c − a): x = −c, a − c.

**Real, before:**

```
x = (a - 3c)/3 + (a - 3√(a^2))/6
x = (a - 3c)/3 + (3√(a^2) + a)/6
```

**Real, after:**

```
x = a - c
x = -c
```

**Complex, before:**

```
x = (a - 3c)/3 + (a - 3√(a^2))/6
x = (a - 3c)/3 + (3√(a^2) + a)/6
```

**Complex, after:**

```
x = a - c
x = -c
```

## L776: `(2x-1)^5-a*(2x-1)^3=0`

**Hand check:** (2x − 1)³((2x − 1)² − a): x = 1/2, (1 ± √a)/2 = (4 ± √(16a))/8.

**Real, before:**

```
If a ≤ 0:
  x = r₁
If a > 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of 8r₁^3 - 12r₁^2 + r₁(6 - 2a) - 1 + a = 0
  r₂: the 2nd smallest real root of 8r₂^3 - 12r₂^2 + r₂(6 - 2a) - 1 + a = 0
  r₃: the 3rd smallest real root of 8r₃^3 - 12r₃^2 + r₃(6 - 2a) - 1 + a = 0
```

**Real, after:**

```
If a ≤ 0:
  x = 1/2 ≈ 0.500000
Otherwise:
  x = 1/2 ≈ 0.500000
  x = (4 - √(16 - 16(1 - a)))/8
  x = (4 + √(16 - 16(1 - a)))/8
```

**Complex, before:**

```
x is any root of 8x^3 - 12x^2 + x(6 - 2a) - 1 + a = 0
```

**Complex, after:**

```
x = 1/2 ≈ 0.500000
x = (4 - √(16 - 16(1 - a)))/8
x = (4 + √(16 - 16(1 - a)))/8
```

## L777: `x^2-a^2=0`

**Hand check:** x = ±a (old ±√(a²) is the same set).

**Real, before:**

```
x = √(a^2)
x = -√(a^2)
```

**Real, after:**

```
x = a
x = -a
```

**Complex, before:**

```
x = √(a^2)
x = -√(a^2)
```

**Complex, after:**

```
x = a
x = -a
```

## L778: `(x+c)^2-a^2=0`

**Hand check:** (x + c − a)(x + c + a): x = −c ± a; the old vacuous case 4a² < 0 disappears.

**Real, before:**

```
If 4a^2 = 0:
  x = -c
If 4a^2 < 0:
  No solution
If 4a^2 > 0:
  x = √(a^2) - c
  x = -√(a^2) - c
```

**Real, after:**

```
x = a - c
x = -c - a
```

**Complex, before:**

```
If 4a^2 = 0:
  x = -c
Otherwise:
  x = √(a^2) - c
  x = -√(a^2) - c
```

**Complex, after:**

```
x = a - c
x = -c - a
```

## L779: `x^3-a^3=0`

**Hand check:** (x − a)(x² + ax + a²): real x = a; complex also aω, aω².

**Real, before:**

```
x = ∛(a^3)
```

**Real, after:**

```
x = a
```

**Complex, before:**

```
x is any root of x^3 - a^3 = 0
```

**Complex, after:**

```
x = a
x = (-√(-3a^2) - a)/2
x = (√(-3a^2) - a)/2
```

## L781: `x*(x+a)+b*(x+a)=0`

**Hand check:** (x + a)(x + b): x = −a, −b.

**Real, before:**

```
If a^2 + b^2 - 2ab = 0:
  x = -(a + b)/2
If 2ab - b^2 - a^2 > 0:
  No solution
If a^2 + b^2 - 2ab > 0:
  x = (-√(a^2 + b^2 - 2ab) - a - b)/2
  x = (√(a^2 + b^2 - 2ab) - a - b)/2
```

**Real, after:**

```
x = -b
x = -a
```

**Complex, before:**

```
If a^2 + b^2 - 2ab = 0:
  x = -(a + b)/2
Otherwise:
  x = (-√(a^2 + b^2 - 2ab) - a - b)/2
  x = (√(a^2 + b^2 - 2ab) - a - b)/2
```

**Complex, after:**

```
x = -b
x = -a
```

## L782: `(x+c)^2+(a+b)*(x+c)+a*b=0`

**Hand check:** (x + c + a)(x + c + b): x = −c − a, −c − b.

**Real, before:**

```
If a^2 + b^2 - 2ab = 0:
  x = -(a + 2c + b)/2
If 2ab - b^2 - a^2 > 0:
  No solution
If a^2 + b^2 - 2ab > 0:
  x = (√(a^2 + b^2 - 2ab) - a - 2c - b)/2
  x = (-√(a^2 + b^2 - 2ab) - a - 2c - b)/2
```

**Real, after:**

```
x = -c - a
x = -c - b
```

**Complex, before:**

```
If a^2 + b^2 - 2ab = 0:
  x = -(a + 2c + b)/2
Otherwise:
  x = (√(a^2 + b^2 - 2ab) - a - 2c - b)/2
  x = (-√(a^2 + b^2 - 2ab) - a - 2c - b)/2
```

**Complex, after:**

```
x = -c - a
x = -c - b
```

## L784: `x^7-a*x^3=0`

**Hand check:** x³(x⁴ − a): 0, and ±∜a when a > 0 (real); 0 and the roots of x⁴ − a (complex).

**Real, before:**

```
If a ≤ 0:
  x = r₁
If a > 0:
  x = r₁
  x = r₂
  x = r₃
  r₁: the smallest real root of r₁^5 - ar₁ = 0
  r₂: the 2nd smallest real root of r₂^5 - ar₂ = 0
  r₃: the 3rd smallest real root of r₃^5 - ar₃ = 0
```

**Real, after:**

```
If a ≤ 0:
  x = 0
Otherwise:
  x = 0
  x = ∜a
  x = -∜a
```

**Complex, before:**

```
x is any root of x^5 - ax = 0
```

**Complex, after:**

```
x = 0
x is any root of x^4 - a = 0
```

## L861: `\frac{x^5+x+1}{x-m}=0`

**Hand check:** x⁵ + x + 1 = (x² + x + 1)(x³ − x² + 1): the same roots, named by the irreducible factors.

**Real, before:**

```
If r₁ = m:
  No solution
If r₁ ≠ m:
  x = r₂
  r₁ ≈ -0.754878: the real root of r₁^3 - r₁^2 + 1 = 0
  r₂: the smallest real root of r₂^5 + r₂ + 1 = 0
```

**Real, after:**

```
If r₁ = m:
  No solution
If r₁ ≠ m:
  x = r₂
  r₁ ≈ -0.754878: the real root of r₁^3 - r₁^2 + 1 = 0
  r₂: the smallest real root of r₂^3 - r₂^2 + 1 = 0
```

**Complex, before:**

```
If r₁ = m:
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₆:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₃:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₂:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₇:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If 1 - m^2 + m^3 ≠ 0 and 1 + m^2 + m ≠ 0:
  x is any root of x^5 + x + 1 = 0
  r₁ ≈ -0.754878: the real root of r₁^3 - r₁^2 + 1 = 0
  r₆ ≈ -0.500000 + 0.866025i: a root of r₆^2 + r₆ + 1 = 0
  r₃ ≈ 0.877439 - 0.744862i: a root of r₃^3 - r₃^2 + 1 = 0
  r₂ ≈ 0.877439 + 0.744862i: a root of r₂^3 - r₂^2 + 1 = 0
  r₇ ≈ -0.500000 - 0.866025i: a root of r₇^2 + r₇ + 1 = 0
```

**Complex, after:**

```
If r₁ = m:
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₆:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₃:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₂:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If m = r₇:
  x ≈ -0.754878
    the real root of x^3 - x^2 + 1 = 0
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x ≈ 0.877439 + 0.744862i
    a root of x^3 - x^2 + 1 = 0
  x ≈ 0.877439 - 0.744862i
    a root of x^3 - x^2 + 1 = 0
If 1 - m^2 + m^3 ≠ 0 and 1 + m^2 + m ≠ 0:
  x = (√(-3) - 1)/2 ≈ -0.500000 + 0.866025i
  x = (-1 - √(-3))/2 ≈ -0.500000 - 0.866025i
  x is any root of x^3 - x^2 + 1 = 0
  r₁ ≈ -0.754878: the real root of r₁^3 - r₁^2 + 1 = 0
  r₆ ≈ -0.500000 + 0.866025i: a root of r₆^2 + r₆ + 1 = 0
  r₃ ≈ 0.877439 - 0.744862i: a root of r₃^3 - r₃^2 + 1 = 0
  r₂ ≈ 0.877439 + 0.744862i: a root of r₂^3 - r₂^2 + 1 = 0
  r₇ ≈ -0.500000 - 0.866025i: a root of r₇^2 + r₇ + 1 = 0
```

## L899: `(x+a)^6-5(x+a)^3+4=0`

**Hand check:** ((x + a)³ − 1)((x + a)³ − 4) = (x + a − 1)((x + a)² + (x + a) + 1)((x + a)³ − 4): x = 1 − a, the quadratic's two (discriminant −3), the cubic's.

**Real, before:**

```
x = r₁
x = r₂
  r₁: the smallest real root of r₁^6 + 6ar₁^5 + 15a^2r₁^4 + r₁^3(-5 + 20a^3) + r₁^2(15a^4 - 15a) + r₁(6a^5 - 15a^2) + 4 - 5a^3 + a^6 = 0
  r₂: the 2nd smallest real root of r₂^6 + 6ar₂^5 + 15a^2r₂^4 + r₂^3(-5 + 20a^3) + r₂^2(15a^4 - 15a) + r₂(6a^5 - 15a^2) + 4 - 5a^3 + a^6 = 0
```

**Real, after:**

```
x = 1 - a
x = r₁
  r₁: the smallest real root of r₁^3 + 3ar₁^2 + 3a^2r₁ - 4 + a^3 = 0
```

**Complex, before:**

```
x is any root of x^6 + 6ax^5 + 15a^2x^4 + x^3(-5 + 20a^3) + x^2(15a^4 - 15a) + x(6a^5 - 15a^2) + 4 - 5a^3 + a^6 = 0
```

**Complex, after:**

```
x = 1 - a
x = (-1 - 2a - √((1 + 2a)^2 - 4(1 + a + a^2)))/2
x = (√((1 + 2a)^2 - 4(1 + a + a^2)) - 1 - 2a)/2
x is any root of x^3 + 3ax^2 + 3a^2x - 4 + a^3 = 0
```
