# The 14 benchmark problems with several letters

For the owner's read (2026-12-23). Each answer was first derived by hand. The engine's answer has the same solutions at every small value of the letters, and all 14 are proven. The question is only the form. **The owner accepted these grades on 2026-12-24.**

- **Pass:** the same cases in as simple a form.
- **Weaker form:** right, but with a case that never holds or a value that is not simplified. EQUATION-TIDY2 is meant to turn these into passes.

| Problem | Solve for | Grade | Why |
|---|---|---|---|
| `letters-001` Ideal gas: `PV=nRT` | T | pass |  |
| `letters-002` Gravity: `F=\frac{Gmn}{r^2}` | r | weaker form | a case that never holds, and r = 0/F for it |
| `letters-003` Circle: `(x-a)^2+b^2=r^2` | x | weaker form | the factor 2 is not cancelled: √(4r² − 4b²)/2 for √(r² − b²) |
| `letters-004` Decay: `N=N_{0}e^{-kt}+B` | t | pass |  |
| `letters-005` Falling with drag: `mg-kv^2=ma` | v | weaker form | v = 0/k for v = 0, and √(4gkm − 4akm)/(2k) |
| `letters-006` Lens: `\frac{1}{f}=\frac{1}{u}+\frac{1}{v}` | v | weaker form | two cases that never hold |
| `letters-007` Energy: `E=\frac{1}{2}mv^2+mgh` | v | weaker form | v = 0/m for v = 0, and the condition m/2 ≠ 0 |
| `letters-008` Linear: `(a-b)x=c` | x | pass |  |
| `letters-009` Square: `(a-b)x^2=c` | x | weaker form | x = 0/(a − b) for x = 0, and √(4ac − 4bc)/(2(a − b)) |
| `letters-010` Product: `(x-a)(x-b)=c` | x | pass |  |
| `letters-011` Square inequality: `ax^2<b+c` | x | weaker form | conditions such as 4ac + 4ab > 0, and 0/a |
| `letters-012` Linear inequality: `ax+b<cx+d` | x | pass |  |
| `letters-013` Sum: `ax=b+c+d` | x | pass |  |
| `letters-014` Diode: `I=J\left(e^{\frac{qV}{kT}}-1\right)+g(cv+b^2)` | V | weaker form | e^(0q/(kT)) for 1, and "J = 0 and J = …" |

## letters-001 · Ideal gas: `PV=nRT`, solve for T

nR ≠ 0: divide by nR. nR = 0 leaves PV = 0, which T does not touch.

By hand:

```text
If n*R ≠ 0:
  T = PV/(nR)
If nR = 0 and PV = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If PV = 0 and nR = 0:
  All real numbers
If PV ≠ 0 and nR = 0:
  No solution
If nR ≠ 0:
  T = PV/(nR)
```

## letters-002 · Gravity: `F=\frac{Gmn}{r^2}`, solve for r

r ≠ 0. Then F·r² = Gmn. F = 0 leaves Gmn = 0: every r ≠ 0, or none. F ≠ 0: r² = Gmn/F, which must be positive because r ≠ 0.

By hand:

```text
If Gmn/F > 0:
  r = -√(Gmn/F)
  r = √(Gmn/F)
If F = 0 and Gmn = 0:
  r ≠ 0
Otherwise:
  No solution
```

The engine:

```text
If F = 0 and Gmn = 0:
  All real numbers except 0
If F = 0 and Gmn ≠ 0:
  No solution
If F ≠ 0 and Gmn ≠ 0 and 4FGmn = 0:
  r = 0/F
If F ≠ 0 and Gmn = 0:
  No solution
If F ≠ 0 and Gmn ≠ 0 and 4FGmn < 0:
  No solution
If F ≠ 0 and Gmn ≠ 0 and 4FGmn > 0:
  r = -√(FGmn)/F
  r = √(FGmn)/F
```

## letters-003 · Circle: `(x-a)^2+b^2=r^2`, solve for x

(x − a)² = r² − b²: two values, one or none, by the sign of the right side.

By hand:

```text
If r² - b² > 0:
  x = a - √(r² - b²)
  x = a + √(r² - b²)
If r² - b² = 0:
  x = a
Otherwise:
  No solution
```

The engine:

```text
If 4b^2 - 4r^2 = 0:
  x = a
If 4r^2 - 4b^2 > 0:
  x = (√(4r^2 - 4b^2) + 2a)/2
  x = (2a - √(4r^2 - 4b^2))/2
If 4b^2 - 4r^2 > 0:
  No solution
```

## letters-004 · Decay: `N=N_{0}e^{-kt}+B`, solve for t

N₀e^(−kt) = N − B. N₀ = 0: every t when N = B, else none. k = 0: every t when N₀ = N − B, else none. Otherwise e^(−kt) = (N − B)/N₀, solvable exactly when it is positive.

By hand:

```text
If k ≠ 0 and (N - B)/N_0 > 0:
  t = -ln((N - B)/N_0)/k
If N_0 = 0 and N = B, or k = 0 and N = N_0 + B:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If N = B and N₀ = 0 and k ≠ 0:
  All real numbers
If N₀ = N - B and k = 0:
  All real numbers
If N ≠ B and N₀ = 0 and k ≠ 0:
  No solution
If N₀ ≠ N - B and k = 0:
  No solution
If N₀ ≠ 0 and k ≠ 0 and BN₀ - NN₀ ≥ 0:
  No solution
If N₀ ≠ 0 and k ≠ 0 and NN₀ - BN₀ > 0:
  t = -ln((N - B)/N₀)/k
```

## letters-005 · Falling with drag: `mg-kv^2=ma`, solve for v

kv² = m(g − a). k = 0: every v when m(g − a) = 0, else none. k ≠ 0: v² = m(g − a)/k, by its sign.

By hand:

```text
If k ≠ 0 and m(g - a)/k > 0:
  v = -√(m(g - a)/k)
  v = √(m(g - a)/k)
If k ≠ 0 and m(g - a) = 0:
  v = 0
If k = 0 and m(g - a) = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If k ≠ 0 and 4akm - 4gkm = 0:
  v = 0/k
If k = 0 and am - gm = 0:
  All real numbers
If k = 0 and am - gm ≠ 0:
  No solution
If k ≠ 0 and 4akm - 4gkm > 0:
  No solution
If k ≠ 0 and 4gkm - 4akm > 0:
  v = -√(4gkm - 4akm)/(2k)
  v = √(4gkm - 4akm)/(2k)
```

## letters-006 · Lens: `\frac{1}{f}=\frac{1}{u}+\frac{1}{v}`, solve for v

The row needs f, u, v ≠ 0. Then 1/v = (u − f)/(fu), which is not zero exactly when u ≠ f.

By hand:

```text
If f ≠ 0 and u ≠ 0 and u ≠ f:
  v = fu/(u - f)
Otherwise:
  No solution
```

The engine:

```text
If f ≠ 0 and u = f and u ≠ 0 and fu = 0:
  All real numbers except 0
If f ≠ 0 and u ≠ f and u ≠ 0 and fu = 0:
  No solution
If f ≠ 0 and u = f and u ≠ 0 and fu ≠ 0:
  No solution
If f = 0 and u ≠ 0:
  No solution
If u = 0:
  No solution
If f ≠ 0 and u ≠ f and u ≠ 0 and fu ≠ 0:
  v = -fu/(f - u)
```

## letters-007 · Energy: `E=\frac{1}{2}mv^2+mgh`, solve for v

m = 0 leaves E = 0. m ≠ 0: v² = 2(E − mgh)/m, by its sign.

By hand:

```text
If m ≠ 0 and 2(E - mgh)/m > 0:
  v = -√(2(E - mgh)/m)
  v = √(2(E - mgh)/m)
If m ≠ 0 and E = mgh:
  v = 0
If m = 0 and E = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If 2Em - 2ghm^2 = 0 and m/2 ≠ 0:
  v = 0/m
If E = ghm and m/2 = 0:
  All real numbers
If E ≠ ghm and m/2 = 0:
  No solution
If 2Em - 2ghm^2 > 0 and m/2 ≠ 0:
  v = √(2Em - 2ghm^2)/m
  v = -√(2Em - 2ghm^2)/m
If 2ghm^2 - 2Em > 0 and m/2 ≠ 0:
  No solution
```

## letters-008 · Linear: `(a-b)x=c`, solve for x

a = b leaves 0 = c; otherwise divide by a − b.

By hand:

```text
If a ≠ b:
  x = c/(a - b)
If a = b and c = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If b = a and c = 0:
  All real numbers
If b = a and c ≠ 0:
  No solution
If b ≠ a:
  x = c/(a - b)
```

## letters-009 · Square: `(a-b)x^2=c`, solve for x

a = b leaves 0 = c; otherwise x² = c/(a − b), by its sign.

By hand:

```text
If a ≠ b and c/(a - b) > 0:
  x = -√(c/(a - b))
  x = √(c/(a - b))
If a ≠ b and c = 0:
  x = 0
If a = b and c = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If b = a and c = 0:
  All real numbers
If b = a and c ≠ 0:
  No solution
If b ≠ a and 4ac - 4bc = 0:
  x = 0/(a - b)
If b ≠ a and 4ac - 4bc > 0:
  x = √(4ac - 4bc)/(2(a - b))
  x = -√(4ac - 4bc)/(2(a - b))
If b ≠ a and 4bc - 4ac > 0:
  No solution
```

## letters-010 · Product: `(x-a)(x-b)=c`, solve for x

x² − (a + b)x + ab − c = 0 has the discriminant (a + b)² − 4ab + 4c = (a − b)² + 4c.

By hand:

```text
If (a - b)² + 4c > 0:
  x = (a + b - √((a - b)² + 4c))/2
  x = (a + b + √((a - b)² + 4c))/2
If (a - b)² + 4c = 0:
  x = (a + b)/2
Otherwise:
  No solution
```

The engine:

```text
If c = ab/2 - a^2/4 - b^2/4:
  x = (b + a)/2
If c < ab/2 - b^2/4 - a^2/4:
  No solution
If c > ab/2 - a^2/4 - b^2/4:
  x = (√(a^2 + b^2 + 4c - 2ab) + b + a)/2
  x = (b - √(a^2 + b^2 + 4c - 2ab) + a)/2
```

## letters-011 · Square inequality: `ax^2<b+c`, solve for x

a > 0: x² < (b + c)/a, which needs b + c > 0. a = 0: 0 < b + c. a < 0: x² > (b + c)/a, which is every x when b + c > 0, x ≠ 0 when b + c = 0, and two rays when b + c < 0.

By hand:

```text
If a > 0 and b + c > 0:
  -√((b + c)/a) < x < √((b + c)/a)
If a < 0 and b + c < 0:
  x < -√((b + c)/a) or x > √((b + c)/a)
If a < 0 and b + c = 0:
  x ≠ 0
If a ≤ 0 and b + c > 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If a = 0 and c ≤ -b:
  No solution
If a = 0 and c > -b:
  All real numbers
If a < 0 and 4ac + 4ab = 0:
  All real numbers except 0/a
If a > 0 and 4ac + 4ab ≤ 0:
  No solution
If a < 0 and 4ac + 4ab < 0:
  All real numbers
If a > 0 and 4ac + 4ab > 0:
  x ∈ (-√(4ac + 4ab)/(2a), √(4ac + 4ab)/(2a))
If a < 0 and 4ac + 4ab > 0:
  x ∈ (-∞, √(4ac + 4ab)/(2a)) ∪ (-√(4ac + 4ab)/(2a), ∞)
```

## letters-012 · Linear inequality: `ax+b<cx+d`, solve for x

(a − c)x < d − b, by the sign of a − c.

By hand:

```text
If a > c:
  x < (d - b)/(a - c)
If a < c:
  x > (d - b)/(a - c)
If a = c and b < d:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If c = a and d ≤ b:
  No solution
If c = a and d > b:
  All real numbers
If c > a:
  x ∈ ((d - b)/(a - c), ∞)
If c < a:
  x ∈ (-∞, (d - b)/(a - c))
```

## letters-013 · Sum: `ax=b+c+d`, solve for x

a = 0 leaves 0 = b + c + d; otherwise divide by a.

By hand:

```text
If a ≠ 0:
  x = (b + c + d)/a
If a = 0 and b + c + d = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If a = 0 and d = -c - b:
  All real numbers
If a = 0 and d ≠ -c - b:
  No solution
If a ≠ 0:
  x = (d + c + b)/a
```

## letters-014 · Diode: `I=J\left(e^{\frac{qV}{kT}}-1\right)+g(cv+b^2)`, solve for V

The row needs kT ≠ 0. J = 0 or q = 0 leaves s = 0. Otherwise e^(qV/(kT)) = s/J + 1, solvable exactly when it is positive.

By hand:

```text
With s = I - g(cv + b²).
If k ≠ 0 and T ≠ 0 and q ≠ 0 and s/J + 1 > 0:
  V = kT·ln(s/J + 1)/q
If k ≠ 0 and T ≠ 0 and Jq = 0 and s = 0:
  All real numbers
Otherwise:
  No solution
```

The engine:

```text
If I = J(e^(0q/(kT)) - 1) + g(cv + b^2) and q = 0 and kT ≠ 0:
  All real numbers
If I ≠ J(e^(0q/(kT)) - 1) + g(cv + b^2) and q = 0 and kT ≠ 0:
  No solution
If kT = 0:
  No solution
If J = 0 and J = b^2g - I + cgv and q ≠ 0 and kT ≠ 0:
  All real numbers
If J = 0 and J ≠ b^2g - I + cgv and q ≠ 0 and kT ≠ 0:
  No solution
If J ≠ 0 and q ≠ 0 and cgJv - J^2 + b^2gJ - IJ ≥ 0 and kT ≠ 0:
  No solution
If J ≠ 0 and q ≠ 0 and IJ - cgJv + J^2 - b^2gJ > 0 and kT ≠ 0:
  V = kTln((I - b^2g + J - cgv)/J)/q
```
