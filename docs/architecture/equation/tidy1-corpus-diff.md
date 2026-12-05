# TIDY1 corpus before/after report

Status: evidence for TIDY1 (`docs/architecture/equation/tidy1-spec.md` §7). Recorded 2026-12-05.

## What was run

- **Corpus:** `tools/equation-parity/corpus.json`, 1,540 cases, each solved over ℝ and over ℂ: 3,080 runs a side.
- **Before:** `2ca5e79b` (main with W0B-1 part 1a). **After:** `2216bcab` (TIDY1 5a/5, the last TIDY1 code commit).
- **Harness:** a copy of `tools/equation-parity/runner.ts` that records `executeEquation(...).presentations.exact.plainText`,
  run by the parity runner (4 shards, 60 s per case) in worktrees pinned to each commit. The copy was not committed.

## Results

| Check | Result |
| --- | --- |
| Outcome kind changed (solved, no solution, case tree, stopped …) | **0** of 3,080 |
| Answer text changed | 183 runs (118 cases) |
| … "If … / Otherwise" | 114 runs |
| … a double negative `-(-…)` removed | 24 runs, and 6 more counted under "Otherwise" (`-(-` appears in 30 answers before, 0 after) |
| … signs, isolated conditions, other | 45 runs |
| "Otherwise" next to a root definition (r₁: …) | 0 |
| Over the 60 s limit | before: case 429 over ℂ (killed at 60 s); after: none — the same run stopped at its work limit in 45 s. Both are non-answers; the before run shared the machine with another run (318 s against 170 s for the whole corpus). |

Every change was read. None changes a value, a case or a condition's meaning; each says the same thing in fewer minus
signs, with a condition read for one name, or with "Otherwise".

**The first after-run** (at `7acd97bf`, TIDY1 4/5) changed 208 texts. Three kinds were worse, and `2216bcab` corrects them:

- `d = 2c/2`: isolation by a rational coefficient now divides the rest term by term (`d = c`, `n = -99/400`).
- `-(c + a)` printed as `-c - a`: a −1 goes into a fraction's numerator only when that leaves fewer minus signs.
- Root definitions printed under "Otherwise": an answer with root definitions keeps every case.

**Seen, not TIDY1's** (for SIMPLIFY-DESIGN1):

- Polynomial conditions are not factored (`9999 + 160000n^2 + 80000n > 0` is `(400n + 99)(400n + 101) > 0`).
- `z = 0/(abs)` is not reduced. These corpus rows were mined with `abs(z)` read as the name `abs` times `z`; the text is
  the same before and after apart from "Otherwise".

## Every change

Each block is a diff of the exact text: `-` before, `+` after. Runs over ℝ and ℂ with the same change are shown once.

### Two complementary cases read "If … / Otherwise" (step 4) (74)

**L79** `abs(z)=0` over ℂ and ℝ

```diff
 If abs = 0:
   All complex numbers
-If abs ≠ 0:
+Otherwise:
   z = 0/(abs)
```

**L81** `Im(z)=1` over ℂ and ℝ

```diff
-If Im = 0:
-  No solution
 If Im ≠ 0:
   z = 1/(Im)
+Otherwise:
+  No solution
```

**L82** `conj(z)=z` over ℂ and ℝ

```diff
 If cjno = 1:
   All complex numbers
-If cjno ≠ 1:
+Otherwise:
   z = 0/(cjno - 1)
```

**L84** `\operatorname{Re}(z)=1` over ℂ and ℝ

```diff
-If Re = 0:
-  No solution
 If Re ≠ 0:
   z = 1/Re
+Otherwise:
+  No solution
```

**L85** `\operatorname{Im}(z)=1` over ℂ and ℝ

```diff
-If Im = 0:
-  No solution
 If Im ≠ 0:
   z = 1/Im
+Otherwise:
+  No solution
```

**L87** `\operatorname{conj}(z)=1` over ℂ and ℝ

```diff
-If conj = 0:
-  No solution
 If conj ≠ 0:
   z = 1/conj
+Otherwise:
+  No solution
```

**L88** `conj(z)=1` over ℂ and ℝ

```diff
-If cjno = 0:
-  No solution
 If cjno ≠ 0:
   z = 1/(cjno)
+Otherwise:
+  No solution
```

**L90** `\operatorname{Re}(a)=1` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   Re = 1/a
+Otherwise:
+  No solution
```

**L99** `x^2=a` over ℝ

```diff
 If a ≥ 0:
   x = √a
   x = -√a
-If a < 0:
+Otherwise:
   No solution
```

**L101** `x^4=a` over ℝ

```diff
 If a ≥ 0:
   x = ∜a
   x = -∜a
-If a < 0:
+Otherwise:
   No solution
```

**L143** `(x+a)^4=b` over ℝ

```diff
 If b ≥ 0:
   x = ∜b - a
   x = -∜b - a
-If b < 0:
+Otherwise:
   No solution
```

**L145** `(x+a)^{12}=b` over ℝ

```diff
 If b ≥ 0:
   x = b^(1/12) - a
   x = -b^(1/12) - a
-If b < 0:
+Otherwise:
   No solution
```

**L320** `\frac{34x^3-z^2}{a}=25` over ℂ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   x is any root of 34x^3 - 25a - z^2 = 0
+Otherwise:
+  No solution
```

**L330** `az+1=3` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   z = 2/a
+Otherwise:
+  No solution
```

**L442** `u=-\frac{x}{y}` over ℂ and ℝ

```diff
-If y = 0:
-  No solution
 If y ≠ 0:
   x = -uy
+Otherwise:
+  No solution
```

**L507** `\sqrt{z+a}=b` over ℝ

```diff
 If b ≥ 0:
   z = b^2 - a
-If b < 0:
+Otherwise:
   No solution
```

**L512** `(z-a)^2=b` over ℂ

```diff
 If 4b = 0:
   z = a
-If 4b ≠ 0:
+Otherwise:
   z = √b + a
   z = a - √b
```

**L520** `z^2-a=b` over ℂ

```diff
-If 4a + 4b = 0:
+If b = -a:
   z = 0
-If 4a + 4b ≠ 0:
+Otherwise:
   z = -√(4a + 4b)/2
   z = √(4a + 4b)/2
```

**L521** `z^2-a=-b` over ℂ

```diff
-If 4a - 4b = 0:
+If b = a:
   z = 0
-If 4a - 4b ≠ 0:
+Otherwise:
   z = -√(4a - 4b)/2
   z = √(4a - 4b)/2
```

**L529** `z^2+a=b^2` over ℂ

```diff
-If 4a - 4b^2 = 0:
+If a = b^2:
   z = 0
-If 4a - 4b^2 ≠ 0:
+Otherwise:
   z = √(4b^2 - 4a)/2
   z = -√(4b^2 - 4a)/2
```

**L650** `az=1` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   z = 1/a
+Otherwise:
+  No solution
```

**L652** `A=\frac{b}{a}` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   A = b/a
+Otherwise:
+  No solution
```

**L653** `B=\frac{c}{a}` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   B = c/a
+Otherwise:
+  No solution
```

**L655** `R=-\frac{q}{2}+\sqrt{\Delta}` over ℝ

```diff
-If R ≥ -q/2:
+If q ≥ -2R:
   Delta = (R + q/2)^2
-If R < -q/2:
+Otherwise:
   No solution
```

**L664** `\frac{1}{x}=a` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   x = 1/a
+Otherwise:
+  No solution
```

**L687** `e^z=a` over ℝ

```diff
-If a ≤ 0:
-  No solution
 If a > 0:
   z = ln(a)
+Otherwise:
+  No solution
```

**L690** `e^{z+a}=b` over ℝ

```diff
-If b ≤ 0:
-  No solution
 If b > 0:
   z = ln(b) - a
+Otherwise:
+  No solution
```

**L761** `(z^2-a)(z-b)=0` over ℝ

```diff
   z = √a
   z = b
   z = -√a
-If a < 0:
+Otherwise:
   z = b
```

**L778** `(x+c)^2-a^2=0` over ℂ

```diff
 If 4a^2 = 0:
   x = -c
-If 4a^2 ≠ 0:
+Otherwise:
   x = √(a^2) - c
   x = -√(a^2) - c
```

**L781** `x*(x+a)+b*(x+a)=0` over ℂ

```diff
 If a^2 + b^2 - 2ab = 0:
   x = -(a + b)/2
-If a^2 + b^2 - 2ab ≠ 0:
+Otherwise:
   x = (-√(a^2 + b^2 - 2ab) - a - b)/2
   x = (√(a^2 + b^2 - 2ab) - a - b)/2
```

**L782** `(x+c)^2+(a+b)*(x+c)+a*b=0` over ℂ

```diff
 If a^2 + b^2 - 2ab = 0:
   x = -(a + 2c + b)/2
-If a^2 + b^2 - 2ab ≠ 0:
+Otherwise:
   x = (√(a^2 + b^2 - 2ab) - a - 2c - b)/2
   x = (-√(a^2 + b^2 - 2ab) - a - 2c - b)/2
```

**L788** `az=0` over ℂ and ℝ

```diff
 If a = 0:
   All complex numbers
-If a ≠ 0:
+Otherwise:
   z = 0
```

**L789** `z=a+\frac{1}{b}` over ℂ and ℝ

```diff
-If b = 0:
+If b ≠ 0:
+  z = (1 + ab)/b
+Otherwise:
   No solution
-If b ≠ 0:
-  z = -(-1 - ab)/b
```

**L808** `\frac{1}{z}=a` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   z = 1/a
+Otherwise:
+  No solution
```

**L817** `z=\frac{c-b}{a}` over ℂ and ℝ

```diff
-If a = 0:
+If a ≠ 0:
+  z = (c - b)/a
+Otherwise:
   No solution
-If a ≠ 0:
-  z = -(b - c)/a
```

**L819** `z=\frac{d-b}{a-c}` over ℂ and ℝ

```diff
-If c = a:
+If c ≠ a:
+  z = (d - b)/(a - c)
+Otherwise:
   No solution
-If c ≠ a:
-  z = -(b - d)/(a - c)
```

**L821** `x\cdot z=1` over ℂ and ℝ

```diff
-If z = 0:
-  No solution
 If z ≠ 0:
   x = 1/z
+Otherwise:
+  No solution
```

**L822** `z=\frac{1}{x}` over ℂ and ℝ

```diff
-If z = 0:
-  No solution
 If z ≠ 0:
   x = 1/z
+Otherwise:
+  No solution
```

**L824** `xz=1` over ℂ and ℝ

```diff
-If z = 0:
-  No solution
 If z ≠ 0:
   x = 1/z
+Otherwise:
+  No solution
```

**L825** `z^2+a=0` over ℝ

```diff
 If a ≤ 0:
   z = -√(-4a)/2
   z = √(-4a)/2
-If a > 0:
+Otherwise:
   No solution
```

**L828** `a+z=b^2+z^2-2bz` over ℂ

```diff
-If 1 + 4a + 4b = 0:
-  z = -(-1 - 2b)/2
-If 1 + 4a + 4b ≠ 0:
+If b = -1/4 - a:
+  z = (1 + 2b)/2
+Otherwise:
   z = (1 + 2b + √(1 + 4a + 4b))/2
   z = (1 + 2b - √(1 + 4a + 4b))/2
```

**L831** `z-a=z-b` over ℂ and ℝ

```diff
 If b = a:
   All complex numbers
-If b ≠ a:
+Otherwise:
   No solution
```

**L839** `z^2-a=0` over ℝ

```diff
 If a ≥ 0:
   z = √a
   z = -√a
-If a < 0:
+Otherwise:
   No solution
```

**L840** `z^2+x z+1=0` over ℂ and ℝ

```diff
-If z = 0:
-  No solution
 If z ≠ 0:
   x = -(1 + z^2)/z
+Otherwise:
+  No solution
```

**L843** `K^2-k=0` over ℝ

```diff
 If k ≥ 0:
   K = -√k
   K = √k
-If k < 0:
+Otherwise:
   No solution
```

**L845** `x z^2+1=0` over ℂ and ℝ

```diff
-If z = 0:
-  No solution
 If z ≠ 0:
   x = -1/z^2
+Otherwise:
+  No solution
```

**L846** `xz^2+1=0` over ℂ and ℝ

```diff
-If z = 0:
-  No solution
 If z ≠ 0:
   x = -1/z^2
+Otherwise:
+  No solution
```

**L862** `z=\frac{ab+1}{b}` over ℂ and ℝ

```diff
-If b = 0:
+If b ≠ 0:
+  z = (1 + ab)/b
+Otherwise:
   No solution
-If b ≠ 0:
-  z = -(-1 - ab)/b
```

**L863** `\frac{z+1}{z-a}=2` over ℝ

```diff
-If a = -1:
-  No solution
 If a ≠ -1:
   z = 1 + 2a
+Otherwise:
+  No solution
```

**L867** `z=\frac{bc+a}{1-c}` over ℂ and ℝ

```diff
-If c = 1:
-  No solution
 If c ≠ 1:
   z = -(a + bc)/(c - 1)
+Otherwise:
+  No solution
```

**L872** `z=\frac{-(ab)+a+b}{1-b}` over ℂ and ℝ

```diff
-If b = 1:
-  No solution
 If b ≠ 1:
   z = -(a - ab + b)/(b - 1)
+Otherwise:
+  No solution
```

**L875** `\frac{z+a}{b}=c` over ℂ and ℝ

```diff
-If b = 0:
-  No solution
 If b ≠ 0:
   z = bc - a
+Otherwise:
+  No solution
```

**L882** `\frac{K}{K-k}=2` over ℂ and ℝ

```diff
-If k = 0:
-  No solution
 If k ≠ 0:
   K = 2k
+Otherwise:
+  No solution
```

**L942** `y=x^2` over ℝ

```diff
 If y ≥ 0:
   x = -√y
   x = √y
-If y < 0:
+Otherwise:
   No solution
```

**L956** `y=x^2+4x` over ℝ

```diff
 If y ≥ -4:
   x = (-4 - √(16 + 4y))/2
   x = (√(16 + 4y) - 4)/2
-If y < -4:
+Otherwise:
   No solution
```

**L982** `\operatorname{Re}\left(a\right)>0\ \lor\ \left(\operatorname{Re}\left(a\right)=0\ \land\ \operatorname{Im}\left(a\right)\ge0\right)` over ℝ

```diff
   Im ∈ (-∞, 0/a]
 If aRe ≠ 0:
   No solution
-If aRe ≤ 0:
-  No solution
 If aRe > 0:
   All real numbers
+Otherwise:
+  No solution
```

**L1075** `z^2=a` over ℝ

```diff
 If a ≥ 0:
   z = √a
   z = -√a
-If a < 0:
+Otherwise:
   No solution
```

**L1076** `z^2=-a` over ℝ

```diff
 If a ≤ 0:
   z = -√(-4a)/2
   z = √(-4a)/2
-If a > 0:
+Otherwise:
   No solution
```

**L1129** `t = e^x` over ℝ

```diff
-If t ≤ 0:
-  No solution
 If t > 0:
   x = ln(t)
+Otherwise:
+  No solution
```

**L1150** `mass=5` over ℂ and ℝ

```diff
-If ms^2 = 0:
-  No solution
 If ms^2 ≠ 0:
   a = 5/(ms^2)
+Otherwise:
+  No solution
```

**L1155** `x^2+a=0` over ℝ

```diff
 If a ≤ 0:
   x = -√(-4a)/2
   x = √(-4a)/2
-If a > 0:
+Otherwise:
   No solution
```

**L1159** `\frac{1}{x+1}=a` over ℂ and ℝ

```diff
-If a = 0:
+If a ≠ 0:
+  x = (1 - a)/a
+Otherwise:
   No solution
-If a ≠ 0:
-  x = -(a - 1)/a
```

**L1160** `\sqrt{x+a}=b` over ℝ

```diff
 If b ≥ 0:
   x = b^2 - a
-If b < 0:
+Otherwise:
   No solution
```

**L1163** `e^x=a` over ℝ

```diff
-If a ≤ 0:
-  No solution
 If a > 0:
   x = ln(a)
+Otherwise:
+  No solution
```

**L1167** `a z+1=3` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   z = 2/a
+Otherwise:
+  No solution
```

**L1215** `Im(z)=2` over ℂ and ℝ

```diff
-If Im = 0:
-  No solution
 If Im ≠ 0:
   z = 2/(Im)
+Otherwise:
+  No solution
```

**L1230** `x=-\frac{A}{3}+U_{0}-\frac{p}{3U_{0}}` over ℂ and ℝ

```diff
-If U₀ = 0:
-  No solution
 If U₀ ≠ 0:
   x = -(p/3 - U₀^2 + AU₀/3)/U₀
+Otherwise:
+  No solution
```

**L1237** `z=\frac{b}{2}-\frac{1}{2b}` over ℂ and ℝ

```diff
-If b = 0:
+If b ≠ 0:
+  z = (b^2 - 1)/(2b)
+Otherwise:
   No solution
-If b ≠ 0:
-  z = -(1 - b^2)/(2b)
```

**L1346** `y=\frac{2x+3}{x-4}` over ℝ

```diff
-If 2 = y:
+If 2 ≠ y:
+  x = (3 + 4y)/(y - 2)
+Otherwise:
   No solution
-If 2 ≠ y:
-  x = -(-3 - 4y)/(y - 2)
```

**L1452** `z=\frac{1}{a}` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   z = 1/a
+Otherwise:
+  No solution
```

**L1455** `\frac{\sin(x)}{c}=0` over ℝ

```diff
-If c = 0:
-  No solution
 If c ≠ 0:
   x = πk, k ∈ ℤ
+Otherwise:
+  No solution
```

**L1509** `mass=2` over ℂ and ℝ

```diff
-If ms^2 = 0:
-  No solution
 If ms^2 ≠ 0:
   a = 2/(ms^2)
+Otherwise:
+  No solution
```

**L1519** `\sqrt{x+c}-t=v^2` over ℝ

```diff
 If t ≥ -v^2:
   x = (v^2 + t)^2 - c
-If t < -v^2:
+Otherwise:
   No solution
```

**L1530** `x=\frac{2}{a}` over ℂ and ℝ

```diff
-If a = 0:
-  No solution
 If a ≠ 0:
   x = 2/a
+Otherwise:
+  No solution
```

### Double negatives removed (steps 1a and 1b) (18)

**L60** `\frac{1}{z-a}+\frac{1}{z-b}+\frac{1}{z-c}=d` over ℝ

```diff
 If b = a and c = a and d > 0:
   z = r₂
 If b = a and c > a and d = 0:
-  z = -(-2c - √(4c^2 - 8ac + 4a^2) - 4a)/6
+  z = (2c + √(4c^2 - 8ac + 4a^2) + 4a)/6
 If b = a and c < a and d = 0:
-  z = -(√(4c^2 - 8ac + 4a^2) - 2c - 4a)/6
+  z = (2c + 4a - √(4c^2 - 8ac + 4a^2))/6
 If b = a and c > a and d < 0:
   z = r₁
   z = r₃
   z = r₁
   z = r₃
 If b < a and c = a and d = 0:
-  z = -(√(4b^2 - 8ab + 4a^2) - 2b - 4a)/6
+  z = (2b + 4a - √(4b^2 - 8ab + 4a^2))/6
 If b > a and c = a and d = 0:
-  z = -(-2b - 4a - √(4b^2 - 8ab + 4a^2))/6
+  z = (2b + 4a + √(4b^2 - 8ab + 4a^2))/6
 If b < a and c = a and d < 0:
   z = r₁
   z = r₂
   z = r₂
   z = r₃
 If b < a and c = b and d = 0:
-  z = -(-2a - √(4b^2 - 8ab + 4a^2) - 4b)/6
+  z = (2a + √(4b^2 - 8ab + 4a^2) + 4b)/6
 If b > a and c = b and d = 0:
-  z = -(√(4b^2 - 8ab + 4a^2) - 2a - 4b)/6
+  z = (2a - √(4b^2 - 8ab + 4a^2) + 4b)/6
 If b < a and c < b and d = 0:
-  z = -(-2a - 2c - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2b)/6
-  z = -(√(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2a - 2c - 2b)/6
+  z = (2a + 2c + √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2b)/6
+  z = (2a - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2c + 2b)/6
 If b > a and a < c < b and d = 0:
-  z = -(-2a - 2c - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2b)/6
-  z = -(√(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2a - 2c - 2b)/6
+  z = (2a + 2c + √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2b)/6
+  z = (2a - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2c + 2b)/6
 If b < a and c > a and d = 0:
-  z = -(-2a - 2c - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2b)/6
-  z = -(√(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2a - 2c - 2b)/6
+  z = (2a + 2c + √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2b)/6
+  z = (2a - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2c + 2b)/6
 If b < a and b < c < a and d = 0:
-  z = -(-2a - 2c - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2b)/6
-  z = -(√(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2a - 2c - 2b)/6
+  z = (2a + 2c + √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2b)/6
+  z = (2a - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2c + 2b)/6
 If b > a and c < a and d = 0:
-  z = -(-2a - 2c - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2b)/6
-  z = -(√(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2a - 2c - 2b)/6
+  z = (2a + 2c + √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2b)/6
+  z = (2a - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2c + 2b)/6
 If b > a and c > b and d = 0:
-  z = -(-2a - 2c - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2b)/6
-  z = -(√(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) - 2a - 2c - 2b)/6
+  z = (2a + 2c + √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2b)/6
+  z = (2a - √(4b^2 - 4bc + 4c^2 - 4ac - 4ab + 4a^2) + 2c + 2b)/6
 If b < a and c = b and d < 0:
   z = r₁
   z = r₃
```

**L83** `abs(z-1)=2` over ℂ and ℝ

```diff
 If abs = 0 and abs ≠ -2:
   No solution
 If abs ≠ 0:
-  z = -(-2 - abs)/(abs)
+  z = (2 + abs)/(abs)
```

**L140** `34x^3-z^2=25` over ℝ

```diff
-x = ∛(-(-25 - z^2)/34)
+x = ∛((25 + z^2)/34)
```

**L163** `\ln((x-1)/(x+2))=4` over ℝ

```diff
-x = -(-1 - 2e^4)/(1 - e^4)
+x = (1 + 2e^4)/(1 - e^4)
```

**L252** `\ln\left(\frac{x-1}{x+2}\right)<4` over ℝ

```diff
-x ∈ (-∞, -(-1 - 2e^4)/(1 - e^4)) ∪ (1, ∞)
+x ∈ (-∞, (1 + 2e^4)/(1 - e^4)) ∪ (1, ∞)
```

**L541** `z=\frac{ab^2+1}{b^2}` over ℂ and ℝ

```diff
 If b ≠ 0 and ab^2 ≠ -1 and b^2 = 0:
   No solution
 If b ≠ 0 and b^2 ≠ 0:
-  z = -(-1 - ab^2)/b^2
+  z = (1 + ab^2)/b^2
```

**L682** `\Delta=1+\left(\frac{p}{3}\right)^3` over ℂ and ℝ

```diff
-Delta = -(-27 - p^3)/27
+Delta = (27 + p^3)/27
```

**L790** `\frac{1}{z-a}=b` over ℂ and ℝ

```diff
 If b = 0 and 1 ≠ 0 and ab ≠ -1:
   No solution
 If b ≠ 0 and 1 ≠ 0:
-  z = -(-1 - ab)/b
+  z = (1 + ab)/b
```

**L828** `a+z=b^2+z^2-2bz` over ℝ

```diff
-If 1 + 4a + 4b = 0:
-  z = -(-1 - 2b)/2
-If 1 + 4a + 4b > 0:
+If b = -1/4 - a:
+  z = (1 + 2b)/2
+If b > -1/4 - a:
   z = (1 + 2b + √(1 + 4a + 4b))/2
   z = (1 + 2b - √(1 + 4a + 4b))/2
-If -1 - 4a - 4b > 0:
+If b < -1/4 - a:
   No solution
```

**L830** `z-a=b-z` over ℂ and ℝ

```diff
-z = -(-b - a)/2
+z = (b + a)/2
```

**L870** `\frac{1}{z-a}+\frac{1}{z+b}=c` over ℂ

```diff
 If b = -a and c = 0 and 2 ≠ 0 and 2 + ac + bc ≠ 0 and ac ≠ -2:
   No solution
 If b ≠ -a and c = 0 and 2 + ac - bc ≠ 0:
-  z = -(a - b - abc)/(bc - 2 - ac)
+  z = (b - a + abc)/(bc - 2 - ac)
 If b = -a and c ≠ 0 and 2 + ac + bc = 0:
   No solution
 If b = -a and c ≠ 0 and 2 ≠ 0 and 2 + ac + bc ≠ 0:
-  z = -(-2 - ac)/c
+  z = (2 + ac)/c
 If b ≠ -a and c ≠ 0 and 4 + a^2c^2 + 2abc^2 + b^2c^2 = 0:
-  z = -(bc - 2 - ac)/(2c)
+  z = (2 + ac - bc)/(2c)
 If b ≠ -a and c ≠ 0 and 4 + a^2c^2 + 2abc^2 + b^2c^2 ≠ 0:
   z = (2 - √(4 + a^2c^2 + 2abc^2 + b^2c^2) + ac - bc)/(2c)
   z = (√(4 + a^2c^2 + 2abc^2 + b^2c^2) + 2 + ac - bc)/(2c)
```

**L870** `\frac{1}{z-a}+\frac{1}{z+b}=c` over ℝ

```diff
 If b = -a and c = 0 and 2 ≠ 0 and 2 + ac + bc ≠ 0 and ac ≠ -2:
   No solution
 If b ≠ -a and c = 0 and 2 + ac - bc ≠ 0:
-  z = -(a - b - abc)/(bc - 2 - ac)
+  z = (b - a + abc)/(bc - 2 - ac)
 If b = -a and c ≠ 0 and 2 + ac + bc = 0:
   No solution
 If b = -a and c ≠ 0 and 2 ≠ 0 and 2 + ac + bc ≠ 0:
-  z = -(-2 - ac)/c
+  z = (2 + ac)/c
 If b ≠ -a and c ≠ 0 and 4 + a^2c^2 + 2abc^2 + b^2c^2 = 0:
-  z = -(bc - 2 - ac)/(2c)
-If b ≠ -a and c ≠ 0 and -4 - a^2c^2 - b^2c^2 - 2abc^2 > 0:
+  z = (2 + ac - bc)/(2c)
+If b ≠ -a and c ≠ 0 and 4 + a^2c^2 + b^2c^2 + 2abc^2 < 0:
   No solution
 If b ≠ -a and c ≠ 0 and 4 + a^2c^2 + 2abc^2 + b^2c^2 > 0:
   z = (2 - √(4 + a^2c^2 + 2abc^2 + b^2c^2) + ac - bc)/(2c)
```

**L1206** `5^{x-1}=17` over ℝ

```diff
-x = -(-ln(5) - ln(17))/ln(5)
+x = (ln(5) + ln(17))/ln(5)
```

**L1208** `10^{3x-4}=2` over ℝ

```diff
-x = -(-ln(2) - 4ln(10))/(3ln(10))
+x = (ln(2) + 4ln(10))/(3ln(10))
```

**L1210** `9^{x-2}=5` over ℝ

```diff
-x = -(-ln(5) - 4ln(3))/(2ln(3))
+x = (ln(5) + 4ln(3))/(2ln(3))
```

**L1267** `\ln\left(\frac{z-1}{z+2}\right)+1=5` over ℝ

```diff
-z = -(-1 - 2e^4)/(1 - e^4)
+z = (1 + 2e^4)/(1 - e^4)
```

**L1322** `2abs(x-1)+3=11` over ℂ and ℝ

```diff
 If 2abs = 0 and 2abs ≠ -8:
   No solution
 If 2abs ≠ 0:
-  x = -(-4 - abs)/(abs)
+  x = (4 + abs)/(abs)
```

**L1346** `y=\frac{2x+3}{x-4}` over ℂ

```diff
 If 2 = y:
   No solution
 If y ≠ 2:
-  x = -(-3 - 4y)/(y - 2)
+  x = (3 + 4y)/(y - 2)
```

### Signs, isolated conditions and other changes (steps 1–3) (33)

**L135** `\cos(z^2+x)=100+400n` over ℝ

```diff
-If 400n = -99:
+If n = -99/400:
   x = -z^2 + 2πk, k ∈ ℤ
-If 400n = -101:
+If n = -101/400:
   x = π - z^2 + 2πk, k ∈ ℤ
 If 9999 + 160000n^2 + 80000n > 0:
   No solution
-If -9999 - 160000n^2 - 80000n > 0:
+If 9999 + 160000n^2 + 80000n < 0:
   x = -arccos(100 + 400n) - z^2 + 2πk, k ∈ ℤ
   x = arccos(100 + 400n) - z^2 + 2πk, k ∈ ℤ
```

**L318** `\frac{\sin(z+a)}{b}+c=d` over ℝ

```diff
   No solution
 If b ≠ 0 and 1 - b^2c^2 + 2b^2cd - b^2d^2 > 0:
   z = arcsin(bd - bc) - a + 2πk, k ∈ ℤ
-  z = π - a - arcsin(bd - bc) + 2πk, k ∈ ℤ
+  z = π - arcsin(bd - bc) - a + 2πk, k ∈ ℤ
 If b ≠ 0 and b^2d^2 - 1 - 2b^2cd + b^2c^2 > 0:
   No solution
```

**L322** `\frac{a z+b}{c+d}=k` over ℂ and ℝ

```diff
 If a = 0 and b ≠ dk + ck and d ≠ -c:
   No solution
 If a ≠ 0 and d ≠ -c:
-  z = -(b - dk - ck)/a
+  z = (dk + ck - b)/a
```

**L426** `\log_{4}\left(4x\right)+\log\left(6x\right)=5` over ℝ

```diff
-x = e^(-(ln(6)/ln(10) - 4)/(1/ln(10) + 1/(2ln(2))))
+x = e^((4 - ln(6)/ln(10))/(1/ln(10) + 1/(2ln(2))))
```

**L505** `2\left|z-a\right|+c=d` over ℝ

```diff
-If 2c - 2d = 0:
+If d = c:
   z = a
-If 2c - 2d > 0:
+If d < c:
   No solution
-If 2d - 2c > 0:
-  z = (c - d)/2 + a
-  z = a - (c - d)/2
+If d > c:
+  z = a + (d - c)/2
+  z = a - (d - c)/2
```

**L520** `z^2-a=b` over ℝ

```diff
-If 4a + 4b = 0:
+If b = -a:
   z = 0
-If 4a + 4b > 0:
+If b > -a:
   z = -√(4a + 4b)/2
   z = √(4a + 4b)/2
-If -4a - 4b > 0:
+If b < -a:
   No solution
```

**L521** `z^2-a=-b` over ℝ

```diff
-If 4a - 4b = 0:
+If b = a:
   z = 0
-If 4a - 4b > 0:
+If b < a:
   z = -√(4a - 4b)/2
   z = √(4a - 4b)/2
-If 4b - 4a > 0:
+If b > a:
   No solution
```

**L529** `z^2+a=b^2` over ℝ

```diff
-If 4a - 4b^2 = 0:
+If a = b^2:
   z = 0
-If 4b^2 - 4a > 0:
+If a < b^2:
   z = √(4b^2 - 4a)/2
   z = -√(4b^2 - 4a)/2
-If 4a - 4b^2 > 0:
+If a > b^2:
   No solution
```

**L760** `(z-a)(z^2+x z+1)=0` over ℂ and ℝ

```diff
 If a + az^2 - z - z^3 ≠ 0 and az - z^2 = 0:
   No solution
 If az - z^2 ≠ 0:
-  x = -(a + az^2 - z - z^3)/(az - z^2)
+  x = (z - a - az^2 + z^3)/(az - z^2)
```

**L814** `2z+a=7` over ℂ and ℝ

```diff
-z = -(a - 7)/2
+z = (7 - a)/2
```

**L815** `z=\frac{7-a}{2}` over ℂ and ℝ

```diff
-z = -(a - 7)/2
+z = (7 - a)/2
```

**L816** `a z+b=c` over ℂ and ℝ

```diff
 If a = 0 and c ≠ b:
   No solution
 If a ≠ 0:
-  z = -(b - c)/a
+  z = (c - b)/a
```

**L818** `a z+b=c z+d` over ℂ and ℝ

```diff
 If c = a and d ≠ b:
   No solution
 If c ≠ a:
-  z = -(b - d)/(a - c)
+  z = (d - b)/(a - c)
```

**L836** `\sqrt{z+a}+\frac{1}{b}=c` over ℝ

```diff
 If b = 0:
   No solution
 If b ≠ 0 and b^2c - b ≥ 0:
-  z = ((1 - bc)/b)^2 - a
+  z = ((bc - 1)/b)^2 - a
 If b ≠ 0 and b - b^2c > 0:
   No solution
```

**L877** `\frac{\frac{z-a}{z+b}}{\frac{z+c}{z-d}}=k` over ℂ

```diff
 If a ≠ -ck - bk - dk and a ≠ d - ck - 2dk - bk and c ≠ -a - bk - dk and k = 1 and ad + bd + ab + b^2 ≠ 0 and cdk + bck + bdk + d^2k = 0:
   No solution
 If d ≠ -a - ck - bk and k = 1 and ad + bd + ab + b^2 ≠ 0 and ad + ac + cd + c^2 ≠ 0 and cdk + bck + bdk + d^2k ≠ 0:
-  z = -(bck - ad)/(a + ck + d + bk)
+  z = (ad - bck)/(a + ck + d + bk)
 If k ≠ 1 and ad + bd + ab + b^2 ≠ 0 and ad + ac + cd + c^2 ≠ 0 and cdk + bck + bdk + d^2k ≠ 0 and a^2 - 2ad + 2cdk + 4bck + 2bdk + c^2k^2 + 2abk + 4adk + b^2k^2 + 2ack + d^2 - 2bck^2 = 0:
   z = -(a + ck + d + bk)/(2(k - 1))
 If a = d - ck - 2dk - bk and k ≠ 1 and ad + bd + ab + b^2 ≠ 0 and cdk + bck + bdk + d^2k = 0:
```

**L877** `\frac{\frac{z-a}{z+b}}{\frac{z+c}{z-d}}=k` over ℝ

```diff
 If a ≠ -ck - bk - dk and a ≠ d - ck - 2dk - bk and c ≠ -a - bk - dk and k = 1 and ad + bd + ab + b^2 ≠ 0 and cdk + bck + bdk + d^2k = 0:
   No solution
 If d ≠ -a - ck - bk and k = 1 and ad + bd + ab + b^2 ≠ 0 and ad + ac + cd + c^2 ≠ 0 and cdk + bck + bdk + d^2k ≠ 0:
-  z = -(bck - ad)/(a + ck + d + bk)
+  z = (ad - bck)/(a + ck + d + bk)
 If k ≠ 1 and ad + bd + ab + b^2 ≠ 0 and ad + ac + cd + c^2 ≠ 0 and cdk + bck + bdk + d^2k ≠ 0 and a^2 - 2ad + 2cdk + 4bck + 2bdk + c^2k^2 + 2abk + 4adk + b^2k^2 + 2ack + d^2 - 2bck^2 = 0:
   z = -(a + ck + d + bk)/(2(k - 1))
 If a = d - ck - 2dk - bk and k ≠ 1 and ad + bd + ab + b^2 ≠ 0 and cdk + bck + bdk + d^2k = 0:
```

**L912** `2\sin\left(z+a\right)+c=d` over ℝ

```diff
 If d = 2 + c:
   z = π/2 - a + 2πk, k ∈ ℤ
 If 4 + 2cd - c^2 - d^2 > 0:
-  z = arcsin(-(c - d)/2) - a + 2πk, k ∈ ℤ
-  z = π - arcsin(-(c - d)/2) - a + 2πk, k ∈ ℤ
+  z = arcsin((d - c)/2) - a + 2πk, k ∈ ℤ
+  z = π - arcsin((d - c)/2) - a + 2πk, k ∈ ℤ
 If c^2 - 4 - 2cd + d^2 > 0:
   No solution
```

**L950** `a*x+y=4` over ℂ and ℝ

```diff
 If a = 0 and y ≠ 4:
   No solution
 If a ≠ 0:
-  x = -(y - 4)/a
+  x = (4 - y)/a
```

**L1134** `\ln\left(2x+1\right)=3` over ℝ

```diff
-x = -(1 - e^3)/2
+x = (e^3 - 1)/2
```

**L1136** `2x+1=e^{3}` over ℂ and ℝ

```diff
-x = -(1 - e^3)/2
+x = (e^3 - 1)/2
```

**L1154** `a x+b=c` over ℂ and ℝ

```diff
 If a = 0 and c ≠ b:
   No solution
 If a ≠ 0:
-  x = -(b - c)/a
+  x = (c - b)/a
```

**L1188** `2\left|z-1\right|+c=d` over ℝ

```diff
-If 2c - 2d = 0:
+If d = c:
   z = 1
-If 2c - 2d > 0:
+If d < c:
   No solution
-If 2d - 2c > 0:
-  z = 1 + (c - d)/2
-  z = 1 - (c - d)/2
+If d > c:
+  z = 1 - (d - c)/2
+  z = 1 + (d - c)/2
```

**L1207** `6^{x+2}=13` over ℝ

```diff
-x = -(2ln(6) - ln(13))/ln(6)
+x = (ln(13) - 2ln(6))/ln(6)
```

**L1211** `12^{2x+1}=19` over ℝ

```diff
-x = -(ln(12) - ln(19))/(2ln(12))
+x = (ln(19) - ln(12))/(2ln(12))
```

**L1220** `abs(z-1)=-2` over ℂ and ℝ

```diff
 If abs = 0 and abs ≠ 2:
   No solution
 If abs ≠ 0:
-  z = -(2 - abs)/(abs)
+  z = (abs - 2)/(abs)
```

**L1221** `abs(2z+4)=6` over ℂ and ℝ

```diff
 If 2abs = 0 and 4abs ≠ 6:
   No solution
 If 2abs ≠ 0:
-  z = -(2abs - 3)/(abs)
+  z = (3 - 2abs)/(abs)
```

**L1273** `a e^z+c=d` over ℝ

```diff
 If a ≠ 0 and ac - ad ≥ 0:
   No solution
 If a ≠ 0 and ad - ac > 0:
-  z = ln(-(c - d)/a)
+  z = ln((d - c)/a)
```

**L1274** `a\ln\left(z\right)+c=d` over ℝ

```diff
 If a = 0 and d ≠ c:
   No solution
 If a ≠ 0:
-  z = e^(-(c - d)/a)
+  z = e^((d - c)/a)
```

**L1275** `a\sin\left(z\right)+c=d` over ℝ

```diff
 If a ≠ 0 and d = c + a:
   z = π/2 + 2πk, k ∈ ℤ
 If a ≠ 0 and a^2 + 2cd - c^2 - d^2 > 0:
-  z = arcsin(-(c - d)/a) + 2πk, k ∈ ℤ
-  z = π - arcsin(-(c - d)/a) + 2πk, k ∈ ℤ
+  z = arcsin((d - c)/a) + 2πk, k ∈ ℤ
+  z = π - arcsin((d - c)/a) + 2πk, k ∈ ℤ
 If a ≠ 0 and c^2 - 2cd - a^2 + d^2 > 0:
   No solution
```

**L1291** `z=\frac{1+2a^2}{1-a^2}` over ℂ

```diff
   No solution
 If a = -1:
   No solution
-If a ≠ -1 and a ≠ 1:
+If a ≠ 1 and a ≠ -1:
   z = -(1 + 2a^2)/(a^2 - 1)
```

**L1352** `(x+a)^13=b` over ℂ and ℝ

```diff
-x = -(3a - b)/3
+x = (b - 3a)/3
```

**L1496** `\log_{e}(2x+1)=3` over ℝ

```diff
-x = -(1 - e^3)/2
+x = (e^3 - 1)/2
```

**L1497** `\log_{\exponentialE}(2x+1)=3` over ℝ

```diff
-x = -(1 - e^3)/2
+x = (e^3 - 1)/2
```
