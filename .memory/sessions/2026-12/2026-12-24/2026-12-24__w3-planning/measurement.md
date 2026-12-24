# W3 · what the solver does today (measured before planning)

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

**How:** 2026-12-24, on `main` at `1089c5bf`. Each problem was read as the page reads it (`tools/equation-benchmark/reading.ts`) and answered with the page's limits by a temporary runner, natively, four at a time on four processors. The times are for comparison only. The answers were looked through by eye, not proved by hand; none of these problems is a benchmark case yet.

## Result

| Group | Problems | Answered | Refused | Other |
| --- | --- | --- | --- | --- |
| A. Systems with letters | 32 | 5 | 27 | |
| B. Quantifiers with letters in the answer | 34 | 24 | 7 | 3 with ⇒, which the page does not pass on |
| C. One unknown, higher degree, letters | 24 | 19 | 5 | |
| D. Roots, logarithms, absolute values, sine with letters | 37 | 7 | 30 | |
| E. Constants such as π together with letters | 16 | 1 | 15 | |
| F. Systems and regions without letters | 24 | 20 | 4 | |
| H. Hard quantifier problems, several from the literature | 37 | 36 | | 1 stopped at the work limit |

- **Quantifiers over polynomials are strong already.** What they miss is ⇒, absolute values, roots and fractions under a quantifier, and speed: H11, H26, H37 and H03 take 15 to 54 seconds, and H27 stops.
- **Letters are the gap:** 77 of the 109 problems in groups A, C, D and E are refused, among them A = πr² for r, x + y = s with xy = p, and √(x + a) = x.
- H25 was mistyped (its letter does not occur), and A11 names y as a letter, so neither says anything.

## Two experiments without any new code

1. **The refused systems of group A with one inequality added that always holds** (x² + y² ≥ 0). That sends them to the decomposition into cells. Of 25: 20 answered, most of them in under two seconds; two stopped by the check (it cannot read a root of degree 3 or more as the value of one of several unknowns); A16 at the work limit; A27 because the page reads e as the number; A10 did not finish within 580 s.
   - **Why A10 does not finish:** the decomposition is done, but joining its cases is not (`cad/cases.rs`, `join_opposites`). After each join the search starts over and builds the text key of every pair again, although a join changes none of them. The work limit counts these steps too cheaply: other problems reach it after 105 to 130 s. For W3's first gate.
2. **Problems of groups B, D and E rewritten by hand as polynomial problems:** a root or an absolute value becomes a new unknown with its exact condition (t² = x + a, t ≥ 0), a constant becomes a letter with a range (3 < p < 4). All 26 that the page read were answered.
   - Such a range is enough: what holds for every p in it holds for π.
   - B16, D23 and D03 are slow (126, 12 and 4 seconds), and each of them is linear in some unknown, or becomes so once an equation is factored. Substituting a linear unknown is planned for W3 (W2 decisions 36 and 41).

## The papers' own problems (added after the owner brought them)

Systems with the extra row of experiment 1; times native.

| Problem | Today | Seconds |
| --- | --- | --- |
| x² + y² = 1, uy = vx | right; 3 cases, 2 are enough | 0.5 |
| vxy + ux² + x = 0, uy² + x² = 0 | right, "tested"; 9 cases, 4 are enough | 1.5 |
| (y + 1)x = s, (x + 1)y = s | right; 5 cases, 2 are enough: y is written as s/(x + 1), whose denominator can vanish | 0.4 |
| Triangle with side a, height h, circumradius R (Yang and Xia) | stopped at the work limit | 5.3 |
| Collins and Johnson (Hong) | right; numbered roots where signs are enough | 0.4 |
| Solotareff (Hong) | right: (a, b) = (1, −11/27) | 3.3 |
| ∀x: x⁴ + px² + qx + r ≥ 0 (Hong) | right; 8 rows, 5 sign conditions are enough | 0.4 |

**To look at in W3a:** the triangle problem uses up the 2·10¹⁰ units in 5 s, where other problems need 105 to 130 s for them. A unit is charged there for much less time, as A10 is charged too little.

## The 167 problems of groups A to F

| Id | Rows | Unknowns | Today | Seconds |
| --- | --- | --- | --- | --- |
| A01 | `x^2+y^2=a; y=x` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A02 | `x+y=s; xy=p` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A03 | `x^2+y^2=r^2; y=mx+c` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A04 | `x^2+y^2=r^2; y=mx` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A05 | `y=x^2; y=ax+b` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A06 | `x^2+y^2=a; x^2-y^2=b` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A07 | `y=ax; y=x^2` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A08 | `x+y=1; x^2+y^2=a` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A09 | `x^2=a; y^2=b` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A10 | `\frac{x^2}{a^2}+\frac{y^2}{b^2}=1; y=mx+c` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A11 | `(x-h)^2+(y-k)^2=r^2; y=0` | x | answered | 0.06 |
| A12 | `x^2+y^2=1; (x-a)^2+y^2=1` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A13 | `v=u+gt; s=ut+\frac{gt^2}{2}` | u, t | refused: a nonlinear system with parameters | 0.00 |
| A14 | `v=u+gt; s=ut+\frac{gt^2}{2}` | v, t | refused: a nonlinear system with parameters | 0.00 |
| A15 | `mx+ny=p; mx^2+ny^2=q` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A16 | `x+y+z=a; xy+yz+zx=b; xyz=c` | x, y, z | refused: a nonlinear system with parameters | 0.00 |
| A17 | `x^2+ay=0; y^2+ax=0` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A18 | `ax+by=c; x^2+y^2=1` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A19 | `\frac{xy}{x+y}=p; x+y=s` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A20 | `x+y=a; xy=b; x>0; y>0` | x, y | answered | 0.08 |
| A21 | `xy=a; x^2+y^2=b` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A22 | `y=\frac{a}{x}; y=x+b` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A23 | `ax^2+y=1; x+y=1` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A24 | `x^2+y^2+z^2=1; z=ax; y=x` | x, y, z | refused: a nonlinear system with parameters | 0.00 |
| A25 | `x^2-y=a; y^2-x=a` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A26 | `x^3+y=a; x+y=1` | x, y | refused: a nonlinear system with parameters | 0.00 |
| A27 | `ax+by=e; cx+dy=f` | x, y | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| A28 | `x+ay=1; y+az=1; z+ax=1` | x, y, z | answered | 0.12 |
| A29 | `x+y=a; x<y` | x, y | answered | 0.01 |
| A30 | `\sqrt{x}+\sqrt{y}=a; x-y=b` | x, y | refused: kernels of the targets with parameters in a system | 0.00 |
| A31 | `e^x+e^y=a; x+y=b` | x, y | refused: kernels of the targets with parameters in a system | 0.00 |
| A32 | `x^2+y^2=a; x>y` | x, y | answered | 0.04 |
| B01 | `\exists x:ax^2+bx+c=0` | a, b, c | answered | 0.02 |
| B02 | `\forall x:ax^2+bx+c>0` | a, b, c | answered | 0.01 |
| B03 | `\exists x:x^2+bx+c=0` | b, c | answered | 0.01 |
| B04 | `\forall x:x^2+bx+c>0` | b, c | answered | 0.01 |
| B05 | `\forall x:x^4+px^2+q>0` | p, q | answered | 0.01 |
| B06 | `\exists x:x^3+px+q=0\land x>0` | p, q | answered | 0.01 |
| B07 | `\exists x:x^2+ax+b=0\land x>0` | a, b | answered | 0.01 |
| B08 | `\exists x:\exists y:x^2+y^2\le1\land x+y\ge a` | a | answered | 0.06 |
| B09 | `\exists x:\exists y:x^2+y^2=1\land ax+by=c` | a, b, c | answered | 1.35 |
| B10 | `\forall x:x^2\le1\implies ax+b\ge0` | a, b | not read by the page |  |
| B11 | `\exists x:0<x\land x<1\land x^2+ax+b=0` | a, b | answered | 0.04 |
| B12 | `\exists x:ax=b` | a, b | answered | 0.00 |
| B13 | `\exists x:ax+b>0\land x<0` | a, b | answered | 0.00 |
| B14 | `\forall x:x>0\implies x+\frac{a}{x}\ge2` | a | not read by the page |  |
| B15 | `\forall x:\left\|x\right\|\ge a` | a | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B16 | `\exists x:\left\|x-a\right\|+\left\|x-b\right\|\le c` | a, b, c | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B17 | `\forall x:e^x\ge ax` | a | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B18 | `\forall x:\forall y:x^2+axy+y^2\ge0` | a | answered | 0.00 |
| B19 | `\exists x:\sqrt{x}=a` | a | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B20 | `\forall x:x^4+ax+b>0` | a, b | answered | 0.01 |
| B21 | `\forall x:x^4+px^2+qx+r\ge0` | p, q, r | answered | 0.23 |
| B22 | `\exists x:x^4+ax+b=0` | a, b | answered | 0.01 |
| B23 | `\exists x:x^5+ax+1=0\land x>1` | a | answered | 0.01 |
| B24 | `\exists x:\exists y:x^2+y^2=1\land y=ax+b` | a, b | answered | 0.36 |
| B25 | `\forall x:\exists y:x^2+y^2=a\lor x>1` | a | answered | 0.01 |
| B26 | `\forall x:\left(x>1\implies x^2>a\right)` | a | not read by the page |  |
| B27 | `\exists x:x^2=a\land x\ne0` | a | answered | 0.00 |
| B28 | `\exists x:\exists y:\exists z:x^2+y^2+z^2=r\land x+y+z=1` | r | answered | 0.42 |
| B29 | `\exists t:x=t^2\land y=t^3` | x, y | answered | 0.01 |
| B30 | `\exists t:x=\frac{1-t^2}{1+t^2}\land y=\frac{2t}{1+t^2}` | x, y | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B31 | `\forall x:\sin x\le a` | a | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B32 | `\exists x:x+\ln a=0` | a | refused: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters | 0.00 |
| B33 | `\forall x:\forall y:x^2+y^2\ge ax+by` | a, b | answered | 0.01 |
| B34 | `\forall x:\forall y:\forall z:x^2+y^2+z^2\ge k(xy+yz+zx)` | k | answered | 0.02 |
| C01 | `x^3+ax+b=0` | x | answered | 0.06 |
| C02 | `x^3+bx+a=0` | x | refused: a parameter case bounded by a root of degree ≥ 3 in the other parameters | 0.01 |
| C03 | `x^3+px+q=0` | x | answered | 0.06 |
| C04 | `x^3+px^2+qx+r=0` | x | answered | 0.45 |
| C05 | `ax^3+bx+c=0` | x | answered | 0.30 |
| C06 | `x^4+ax+b=0` | x | refused: a parameter case bounded by a root of degree ≥ 3 in the other parameters | 0.01 |
| C07 | `x^4+ax^2+b=0` | x | answered | 0.07 |
| C08 | `x^5+ax+b=0` | x | refused: a parameter case bounded by a root of degree ≥ 3 in the other parameters | 0.04 |
| C09 | `x^5+ax+1=0` | x | answered | 0.38 |
| C10 | `\frac{x^5+a}{x-m}=0` | x | refused: a parameter case bounded by a root of degree ≥ 3 in the other parameters | 0.00 |
| C11 | `x^3-3ax+2=0` | x | answered | 0.02 |
| C12 | `x^3+ax^2+1=0` | x | answered | 0.10 |
| C13 | `x^4+px^2+qx+r=0` | x | refused: a parameter case bounded by a root of degree ≥ 3 in the other parameters | 0.51 |
| C14 | `x^3+ax+b>0` | x | answered | 0.07 |
| C15 | `ax^2+bx+c>0` | x | answered | 0.10 |
| C16 | `ax^2+bx+c\le0` | x | answered | 0.13 |
| C17 | `(x-a)(x-b)(x-c)>0` | x | answered | 0.16 |
| C18 | `\frac{x-a}{x-b}>0` | x | answered | 0.01 |
| C19 | `\frac{1}{x-a}+\frac{1}{x-b}=1` | x | answered | 0.05 |
| C20 | `\frac{a}{x}+\frac{b}{x+1}=1` | x | answered | 0.08 |
| C21 | `\frac{x^2}{a-x}=K` | x | answered | 0.05 |
| C22 | `\frac{x^2}{(a-x)(b-x)}=K` | x | answered, "tested" | 7.06 |
| C23 | `x^4+x^3+ax^2+x+1=0` | x | answered | 0.04 |
| C24 | `x^6+ax^3+b=0` | x | answered | 0.03 |
| D01 | `\sqrt{x+a}=x` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D02 | `\sqrt{x+a}=-x` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D03 | `\sqrt{x+a}+\sqrt{x+b}=c` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D04 | `\sqrt{x^2+a^2}=x+b` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D05 | `\sqrt{a^2x^2}=a; a>0` | x | refused: a kernel argument that is not affine in the target | 0.00 |
| D06 | `T=2\pi\sqrt{\frac{L}{g}}` | L | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D07 | `\ln(x-a)+\ln(x+a)=\ln b` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D08 | `\log_{2}(x)+\log_{2}(x-2)=3` | x | refused: non-rational multiple of a logarithm | 0.00 |
| D09 | `\log_{a}(x)=b` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D10 | `A=P(1+r)^t` | t | refused: the target in an exponent with parameters | 0.00 |
| D11 | `ae^{bx}=c` | x | answered | 0.09 |
| D12 | `a^x=b` | x | refused: the target in an exponent with parameters | 0.00 |
| D13 | `2^x+2^{-x}=a` | x | refused: the target in an exponent with parameters | 0.00 |
| D14 | `e^{2x}+ae^x+b=0` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D15 | `\sqrt{x}+x=a` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D16 | `x-\sqrt{x}=a` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D17 | `\ln x+\ln(x+a)=b` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D18 | `(\ln x)^2+a\ln x+b=0` | x | refused: a kernel level of degree ≥ 2 with parameters | 0.00 |
| D19 | `\sqrt[3]{x+a}=b` | x | answered | 0.01 |
| D20 | `x^{3/2}=a` | x | refused: a non-unit rational power of the target with parameters | 0.00 |
| D21 | `\left\|x-a\right\|=b` | x | answered | 0.01 |
| D22 | `\left\|x-a\right\|<b` | x | answered, "tested" | 0.01 |
| D23 | `\left\|x-a\right\|+\left\|x-b\right\|=c` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D24 | `\left\|x-\left\|x-a\right\|\right\|=a; a>0` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D25 | `\left\|x^2-a\right\|=b` | x | refused: a kernel argument that is not affine in the target | 0.00 |
| D26 | `a\sin x+b\cos x=c` | x | refused: mixed or nested kernels of the target with parameters | 0.00 |
| D27 | `\sin(ax)=b` | x | answered | 0.14 |
| D28 | `\tan x=a` | x | refused: tan of the target with parameters | 0.00 |
| D29 | `\sin^2x=a` | x | refused: a kernel level of degree ≥ 2 with parameters | 0.00 |
| D30 | `\sin^2x+a\sin x+b=0` | x | refused: a kernel level of degree ≥ 2 with parameters | 0.01 |
| D31 | `\cos(ax+b)=c` | x | answered | 0.36 |
| D32 | `\sin x=\sin a` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D33 | `\sin x>a` | x | refused: sin/cos inequalities with parameters | 0.00 |
| D34 | `e^x=ax` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D35 | `\frac{1}{\sqrt{1-\frac{v^2}{c^2}}}=g` | v | refused: a kernel level of degree ≥ 2 with parameters | 0.00 |
| D36 | `xe^x=a` | x | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| D37 | `\sqrt{x-a}>b` | x | answered, "tested" | 0.01 |
| E01 | `x\pi=a` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E02 | `\sqrt{2}x=a` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E03 | `x^2=\pi a` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E04 | `A=\pi r^2` | r | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E05 | `V=\frac{4}{3}\pi r^3` | r | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E06 | `x\ln2=a` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E07 | `x^2+\pi x+a=0` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E08 | `x+\pi=a` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E09 | `ax^2+ex+1=0` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E10 | `X=2\pi fL` | f | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E11 | `f=\frac{1}{2\pi\sqrt{LC}}` | C | refused: the target outside its kernel with parameters (mixed kernels, follow-up ledger) | 0.00 |
| E12 | `x^2=2a` | x | answered | 0.01 |
| E13 | `ax=\sqrt{2}` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E14 | `x^2+a=\sin1` | x | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E15 | `V=\pi r^2h` | h | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| E16 | `F=\frac{kqQ}{4\pi er^2}` | r | refused: transcendental constants or functions of the parameters together with parameters | 0.00 |
| F01 | `x^2+y^2=-1` | x, y | answered | 0.00 |
| F02 | `x^2+y^2+z^2=1; x+y+z=1` | x, y, z | answered | 0.07 |
| F03 | `x^2+y^2+z^2+1=0; x+y=1` | x, y, z | answered | 0.01 |
| F04 | `x^4+y^4+z^4+1=x^2y^2; x=y` | x, y, z | answered | 0.01 |
| F05 | `x^4+y^4+1=x^2y^2` | x, y | answered | 0.01 |
| F06 | `x^4y^2+x^2y^4+1=3x^2y^2` | x, y | answered | 0.02 |
| F07 | `(x^2+y^2-1)^2+(x-y)^2=0` | x, y | answered | 0.03 |
| F08 | `\left\|x\right\|+\left\|y\right\|=1` | x, y | refused: 1 equations in 2 unknowns with no unknown isolable exactly (certified numerics takes square systems) | 0.00 |
| F09 | `\left\|x\right\|+\left\|y\right\|\le1` | x, y | refused: inequalities in a system | 0.00 |
| F10 | `\sqrt{x}+\sqrt{y}=3; x+y=5` | x, y | answered, "tested" | 0.00 |
| F11 | `e^x+e^y=3; e^x-e^y=1` | x, y | refused: the solutions are not bounded in y; add range rows for y, such as −10 ≤ y ≤ 10 | 0.01 |
| F12 | `y=\sin x; y=\frac{1}{2}` | x, y | answered, "tested" | 0.01 |
| F13 | `x^2+y^2=1; x>y` | x, y | answered | 0.03 |
| F14 | `x^2+y^2<1; y>x^2` | x, y | answered | 0.02 |
| F15 | `xy>1` | x, y | answered | 0.00 |
| F16 | `x^2+y^2+z^2<1` | x, y, z | answered | 0.02 |
| F17 | `x+y+z=1; x>0; y>0; z>0` | x, y, z | answered | 0.01 |
| F18 | `x^2+y^2=z^2; x+y+z=12; x>0; y>0` | x, y, z | answered | 0.04 |
| F19 | `x^3+y^3=3xy` | x, y | refused: a dependent target given by a root of degree ≥ 3 | 0.02 |
| F20 | `y^2=x^3-x` | x, y | answered | 0.03 |
| F21 | `x^2+y^2=z; z<1` | x, y, z | answered | 0.02 |
| F22 | `xy=z; yz=x; zx=y` | x, y, z | answered | 0.00 |
| F23 | `x^2+y^2=1; \left\|x\right\|=y` | x, y | answered, "tested" | 0.01 |
| F24 | `\ln x+\ln y=0; x+y=2` | x, y | answered, "tested" | 0.01 |

## Group H

| Id | Rows | Unknowns | Today | Seconds |
| --- | --- | --- | --- | --- |
| H01 | `\exists c:\forall b:\forall a:\left(\lnot\left((a=d\land b=c)\lor(a=c\land b=1)\right)\lor a^2=b\right)` | d | answered | 0.26 |
| H02 | `\exists u:\exists v:x=uv\land y=v\land z=u^2` | x, y, z | answered | 0.10 |
| H03 | `\forall x:\forall y:\left(b^2(x-c)^2+a^2y^2-a^2b^2\ne0\lor x^2+y^2\le1\right)` | a, b, c | answered, "tested" | 15.79 |
| H04 | `\forall x:\forall y:\left(4x^2+y^2>4\lor ax+by\le1\right)` | a, b | answered | 0.29 |
| H05 | `\forall x:\forall y:\forall z:x^4+y^4+z^4+k\ge xyz` | k | answered | 0.37 |
| H06 | `\forall x:\forall y:\forall z:\forall w:x^2+y^2+z^2+w^2\ge a(xy+yz+zw+wx)` | a | answered | 0.41 |
| H07 | `\forall x:\forall y:x^4+y^4+a x^2y^2+1\ge0` | a | answered | 0.01 |
| H08 | `\exists x:\exists y:x^2+y^2<r\land xy>1` | r | answered | 0.02 |
| H09 | `\exists x:\exists y:(x-3)^2+(y-4)^2\le r\land x^2+y^2\le1` | r | answered | 0.19 |
| H10 | `\exists x:\exists y:x+y\le a\land x-y\ge b\land x\ge0\land y\ge0` | a, b | answered | 0.07 |
| H11 | `\exists x:\exists y:\exists z:x+y+z\le a\land x-y\ge b\land y-z\ge c\land x\ge0\land y\ge0\land z\ge0` | a, b, c | answered, "tested" | 29.04 |
| H12 | `\exists x:\exists y:\exists z:\exists w:x+y+z+w=a\land x-y=b\land x>0\land y>0\land z>0\land w>0` | a, b | answered | 0.80 |
| H13 | `\exists x:\exists y:x^2+y^2=1\land px+qy>1` | p, q | answered | 0.28 |
| H14 | `\exists x:\exists y:x^2+y^2\le1\land(x-t)^2+(y-t)^2\le1` | t | answered | 0.25 |
| H15 | `\exists s:\exists t:x=s+t\land y=st` | x, y | answered | 0.05 |
| H16 | `\exists x:ax^2+bx+c=0\land x>1` | a, b, c | answered | 0.13 |
| H17 | `\forall x:ax^2+bx+c\ge0\lor x<0` | a, b, c | answered | 0.02 |
| H18 | `\exists x:ax^2+bx+c=0\land x>d` | a, b, c, d | answered | 0.17 |
| H19 | `\forall x:ax^3+bx^2+cx+d>0` | a, b, c, d | answered | 0.39 |
| H20 | `\exists x:ax+b>0\land cx+d>0` | a, b, c, d | answered | 0.05 |
| H21 | `\exists x:x^3+px+q=0\land0<x\land x<1` | p, q | answered | 0.06 |
| H22 | `\exists x:x^4+px^2+qx+r=0` | p, q, r | answered | 0.19 |
| H23 | `\exists x:x^5+ax+b=0\land x>0` | a, b | answered | 0.04 |
| H24 | `\forall x:x^6+ax^2+b>0` | a, b | answered | 0.01 |
| H25 | `\forall x:\forall y:x^2+y^2+z^2=1` | a | answered | 0.00 |
| H26 | `\exists x:\exists y:\exists z:x^2+y^2+z^2=1\land x^3+y^3+z^3=a` | a | answered | 54.23 |
| H27 | `\exists x:\exists y:\exists z:x+y+z=0\land x^2+y^2+z^2=1\land xyz=a` | a | stopped at the work limit | 130.39 |
| H28 | `\exists x:\exists y:\exists z:x^2+y^2+z^2=1\land x+2y+3z=m` | m | answered | 2.90 |
| H29 | `\forall x:\exists y:\forall z:x+y+z^2>a\lor z<x` | a | answered | 0.10 |
| H30 | `\exists a:\exists b:\exists c:a>0\land b>0\land c>0\land a+b+c=1\land ab+bc+ca=s` | s | answered | 0.63 |
| H31 | `\exists a:\exists b:\exists c:a>0\land b>0\land c>0\land a+b>c\land b+c>a\land c+a>b\land a^2+b^2+c^2=s(ab+bc+ca)` | s | answered | 1.35 |
| H32 | `\exists y:\exists z:x^2+y^2+z^2=1\land xy>z` | x | answered | 0.02 |
| H33 | `\forall x:\forall y:\left(x<y\land x>0\lor x^2-y^2\le a\right)` | a | answered | 0.01 |
| H34 | `\exists t:x=t^2-1\land y=t^3-t` | x, y | answered | 0.17 |
| H35 | `\exists t:x=t^3\land y=t^4+t` | x, y | answered | 0.07 |
| H36 | `\exists x:\exists y:x^2+y^2=a\land xy=b` | a, b | answered | 0.07 |
| H37 | `\exists x:\exists y:x+y=a\land xy=b\land x^2+y^2=c` | a, b, c | answered, "tested" | 33.70 |

## Experiment 1

| Id | Rows | Unknowns | Today | Seconds |
| --- | --- | --- | --- | --- |
| A01 | `x^2+y^2=a; y=x; x^2+y^2\ge0` | x, y | answered | 0.04 |
| A02 | `x+y=s; xy=p; x^2+y^2\ge0` | x, y | answered | 0.79 |
| A03 | `x^2+y^2=r^2; y=mx+c; x^2+y^2\ge0` | x, y | answered, "tested" | 1.79 |
| A04 | `x^2+y^2=r^2; y=mx; x^2+y^2\ge0` | x, y | answered | 0.20 |
| A05 | `y=x^2; y=ax+b; x^2+y^2\ge0` | x, y | answered, "tested" | 0.96 |
| A06 | `x^2+y^2=a; x^2-y^2=b; x^2+y^2\ge0` | x, y | answered, "tested" | 1.65 |
| A07 | `y=ax; y=x^2; x^2+y^2\ge0` | x, y | answered | 0.02 |
| A08 | `x+y=1; x^2+y^2=a; x^2+y^2\ge0` | x, y | answered | 0.09 |
| A09 | `x^2=a; y^2=b; x^2+y^2\ge0` | x, y | answered | 0.06 |
| A10 | `\frac{x^2}{a^2}+\frac{y^2}{b^2}=1; y=mx+c; x^2+y^2\ge0` | x, y | not finished within 580 s | |
| A12 | `x^2+y^2=1; (x-a)^2+y^2=1; x^2+y^2\ge0` | x, y | answered | 0.10 |
| A13 | `v=u+gt; s=ut+\frac{gt^2}{2}; u^2+t^2\ge0` | u, t | answered, "tested" | 1.48 |
| A14 | `v=u+gt; s=ut+\frac{gt^2}{2}; v^2+t^2\ge0` | v, t | answered, "tested" | 1.64 |
| A15 | `mx+ny=p; mx^2+ny^2=q; x^2+y^2\ge0` | x, y | answered, "tested" | 7.49 |
| A16 | `x+y+z=a; xy+yz+zx=b; xyz=c; x^2+y^2+z^2\ge0` | x, y, z | stopped at the work limit | 105.02 |
| A17 | `x^2+ay=0; y^2+ax=0; x^2+y^2\ge0` | x, y | answered | 0.04 |
| A18 | `ax+by=c; x^2+y^2=1; x^2+y^2\ge0` | x, y | answered, "tested" | 3.57 |
| A19 | `\frac{xy}{x+y}=p; x+y=s; x^2+y^2\ge0` | x, y | answered | 1.27 |
| A21 | `xy=a; x^2+y^2=b; x^2+y^2\ge0` | x, y | the check stopped it: an indexed root outside a cell needs a single target | 0.37 |
| A22 | `y=\frac{a}{x}; y=x+b; x^2+y^2\ge0` | x, y | answered | 0.37 |
| A23 | `ax^2+y=1; x+y=1; x^2+y^2\ge0` | x, y | answered | 0.06 |
| A24 | `x^2+y^2+z^2=1; z=ax; y=x; x^2+y^2+z^2\ge0` | x, y, z | answered, "tested" | 1.45 |
| A25 | `x^2-y=a; y^2-x=a; x^2+y^2\ge0` | x, y | answered | 0.77 |
| A26 | `x^3+y=a; x+y=1; x^2+y^2\ge0` | x, y | the check stopped it: an indexed root outside a cell needs a single target | 1.68 |
| A27 | `ax+by=e; cx+dy=f; x^2+y^2\ge0` | x, y | refused: inequalities in a system | 0.00 |

## Experiment 2 (by hand; the ids are those of the problems they stand for)

| Id | Rows | Unknowns | Today | Seconds |
| --- | --- | --- | --- | --- |
| D01 | `t^2=x+a; t=x; t\ge0` | x, t | answered | 0.07 |
| D02 | `t^2=x+a; t=-x; t\ge0` | x, t | answered | 0.02 |
| D03 | `t^2=x+a; u^2=x+b; t+u=c; t\ge0; u\ge0` | x, t, u | answered, "tested" | 4.00 |
| D04 | `t^2=x^2+a^2; t=x+b; t\ge0` | x, t | answered | 1.68 |
| D05 | `t^2=a^2x^2; t=a; t\ge0; a>0` | x, t | answered | 0.01 |
| D07 | `(x-a)(x+a)=b; x-a>0; x+a>0` | x | answered | 0.01 |
| D08 | `x(x-2)=8; x>0; x-2>0` | x | answered | 0.00 |
| D14 | `t^2+at+b=0; t>0` | t | answered | 0.03 |
| D15 | `t^2=x; t+x=a; t\ge0` | x, t | answered | 0.02 |
| D18 | `t^2+at+b=0` | t | answered | 0.01 |
| D23 | `t^2=(x-a)^2; u^2=(x-b)^2; t+u=c; t\ge0; u\ge0` | x, t, u | answered, "tested" | 11.78 |
| D25 | `t^2=(x^2-a)^2; t=b; t\ge0` | x, t | answered | 0.12 |
| D29 | `t^2=a; t\ge-1; t\le1` | t | answered | 0.01 |
| D30 | `t^2+at+b=0; t\ge-1; t\le1` | t | answered | 0.38 |
| D35 | `t^2=1-\frac{v^2}{c^2}; \frac{1}{t}=g; t\ge0` | v, t | answered | 0.10 |
| E04 | `A=pr^2; p>3; p<4` | r | answered | 0.03 |
| E05 | `V=\frac{4}{3}pr^3; p>3; p<4` | r | answered | 0.02 |
| E07 | `x^2+px+a=0; p>3; p<4` | x | answered | 0.02 |
| E09 | `ax^2+px+1=0; p>2; p<3` | x | answered | 0.04 |
| E11 | `t^2=LC; f=\frac{1}{2pt}; t\ge0; p>3; p<4` | C, t | answered | 0.10 |
| E16 | `F=\frac{kqQ}{4p\epsilon r^2}; p>3; p<4` | r | answered | 8.26 |
| E02 | `sx=a; s^2=2; s>0` | x | answered | 0.02 |
| B15 | `≥a\|a\|\forall x:\forall t:\left(t^2\ne x^2\lor t<0\lor t\ge a\right)` | x | not read by the page |  |
| B16 | `\exists x:\exists t:\exists u:t^2=(x-a)^2\land u^2=(x-b)^2\land t\ge0\land u\ge0\land t+u\le c` | a, b, c | answered, "tested" | 125.84 |
| B19 | `\exists x:\exists t:t^2=x\land t\ge0\land t=a` | a | answered | 0.01 |
| B10 | `≤1 ⇒ ax+b≥0\|a,b\|\forall x:\left(x^2>1\lor ax+b\ge0\right)` | x | not read by the page |  |
| B14 | `\forall x:\left(x\le0\lor x^2+a\ge2x\right)` | a | answered | 0.01 |
| B30 | `\exists t:x(1+t^2)=1-t^2\land y(1+t^2)=2t` | x, y | answered | 0.06 |
