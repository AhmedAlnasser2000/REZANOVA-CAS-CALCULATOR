# EQUATION-CHECK1: planning measurements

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

Made on 2026-12-23 in a scratch copy of the engine at `33591108`, native release build with the work profile, single runs, up to four at once. Times are indicative; work counts repeat exactly. The planted bugs and experiments are not in the repository.

## 1. The discarded attempt

x + 9y = 6z, 6x + y = 9/(xy), x ≠ z − y, y ≠ 0: 9,160,154,896 units, of which 9,159,416,998 in one `decide_parametric_problem` call of the triangular route (target y, free z, degree 3), whose answer is then refused. By file: `lll.rs` 98.7%, `relative_van_hoeij.rs` 1.2%. The checker takes under 0.1 s.

Refusing first when the one equation is irreducible with degree 3 or more: 738,713 units, the same text. Six letter orders: xyz and yxz take 9.2 billion units, the other four about 1 million; with the refusal all six stay under 1.3 million, each with its own text unchanged.

Fifty systems (five linear equations with ten others): all fifty answers unchanged. The ten heaviest:

| System | Today | With the refusal |
|---|---|---|
| `x+9y=6z`, `6x^2y+xy^2=9` | 9,159,845,393 (11.05 s) | 510,149 (0.07 s) |
| `x-3y=2z`, `6x^2y+xy^2=9` | 2,768,436,935 (4.5 s) | 508,072 (0.03 s) |
| `x+y=z`, `6x^2y+xy^2=9` | 2,741,607,846 (4.64 s) | 479,832 (0.07 s) |
| `x+2y=5z`, `6x^2y+xy^2=9` | 1,080,255,175 (2.54 s) | 491,657 (0.07 s) |
| `x+9y=6z`, `xy(x+y)=2` | 1,050,440,012 (2.47 s) | 416,093 (0.07 s) |
| `x-3y=2z`, `xy(x+y)=2` | 352,108,626 (2.08 s) | 419,986 (0.02 s) |
| `2x-y=3z`, `6x^2y+xy^2=9` | 347,544,247 (1.35 s) | 482,372 (0.07 s) |
| `2x-y=3z`, `xy(x+y)=2` | 345,743,480 (1.13 s) | 420,711 (0.06 s) |
| `x-3y=2z`, `x^2y+xy^2=3` | 343,514,231 (2.72 s) | 1,112,953 (0.17 s) |
| `2x-y=3z`, `x^2y+xy^2=3` | 179,705,171 (1.14 s) | 1,075,167 (0.17 s) |

## 2. Planted solver bugs

- "No solution" turned into "all real numbers" on a boundary polynomial = 0: (a − 2)x = b caught; (a − 5)x = b, (a² − 2)x = b and (ac − 7)x = b accepted as verified.
- Every case that holds only on a boundary forgotten in the general route: y² = x²(x − 1) without (0, 0) and y² = (x − 5)²(x − 6) without (5, 0) accepted; the correct answers are rejected.
- Cases with no sample at all: 7 of 13 small problems with several letters; none in the 278 ordinary benchmark problems, 6 of which have two or more letters.

## 3. Proofs in place of the grid

For each full case: impossible under the assumptions, or it implies a kept case with the same set; and full and kept cases with different sets never hold together. Tiers: `letter` one letter's own conditions; `signs` signs of irreducible factors, where a sum of terms of one sign has that sign; `cad` the existing prover; `possible` CAD found the conditions can hold (a wasted question, avoidable by trying the kept case first).

| Problem | Equation | Assumed | Cases | Tiers | Proof work | Whole run |
|---|---|---|---|---|---|---|
| lin-4 | `ax=b+c+d` | a>0 | 3 of 3 → 1 | letter: 4, possible: 1 | 16,640 | 0.10 s |
| quad-4 | `ax^2=b+c+d` | a>0 | 5 of 5 → 3 | letter: 7, possible: 3, signs: 8 | 117,388 | 0.45 s |
| exp-4 | `e^{ax}=b+c+d` | a,b,c,d>0 | 4 of 4 → 1 | letter: 4, possible: 1, signs: 2 | 55,419 | 0.15 s |
| quadall-4 | `ax^2=b+c+d` | a,b,c,d>0 | 5 of 5 → 1 | letter: 4, possible: 1, signs: 4 | 69,189 | 0.26 s |
| lin-7 | `ax=b+c+d+f+g+h` | a>0 | 3 of 3 → 1 | letter: 4, possible: 1 | 138,738 | 0.09 s |
| quad-7 | `ax^2=b+c+d+f+g+h` | a>0 | 5 of 5 → 3 | letter: 7, possible: 3, signs: 8 | 1,983,879 | 1.96 s |
| exp-7 | `e^{ax}=b+c+d+f+g+h` | a,b,c,d,f,g,h>0 | 4 of 4 → 1 | letter: 4, possible: 1, signs: 2 | 440,334 | 0.23 s |
| quadall-7 | `ax^2=b+c+d+f+g+h` | a,b,c,d,f,g,h>0 | 5 of 5 → 1 | letter: 4, possible: 1, signs: 4 | 513,167 | 0.37 s |
| lin-10 | `ax=b+c+d+f+g+h+m+n+p` | a>0 | 3 of 3 → 1 | letter: 4, possible: 1 | 1,872,820 | 0.21 s |
| quad-10 | `ax^2=b+c+d+f+g+h+m+n+p` | a>0 | not finished |  |  |  |
| exp-10 | `e^{ax}=b+c+d+f+g+h+m+n+p` | a,b,c,d,f,g,h,m,n,p>0 | 4 of 4 → 1 | letter: 4, possible: 1, signs: 2 | 5,206,668 | 1.11 s |
| quadall-10 | `ax^2=b+c+d+f+g+h+m+n+p` | a,b,c,d,f,g,h,m,n,p>0 | 5 of 5 → 1 | letter: 4, possible: 1, signs: 4 | 5,986,940 | 1.50 s |
| lin-12 | `ax=b+c+d+f+g+h+m+n+p+r+s` | a>0 | 3 of 3 → 1 | letter: 4, possible: 1 | 9,566,400 | 0.75 s |
| quad-12 | `ax^2=b+c+d+f+g+h+m+n+p+r+s` | a>0 | not finished |  |  |  |
| exp-12 | `e^{ax}=b+c+d+f+g+h+m+n+p+r+s` | a,b,c,d,f,g,h,m,n,p,r,s>0 | 4 of 4 → 1 | cad over 5M work: 1, letter: 4, possible: 1, signs: 2 | 25,691,659 | 4.79 s |
| quadall-12 | `ax^2=b+c+d+f+g+h+m+n+p+r+s` | a,b,c,d,f,g,h,m,n,p,r,s>0 | 5 of 5 → 1 | cad over 5M work: 1, letter: 4, possible: 1, signs: 4 | 29,560,813 | 5.17 s |
| diode | `I=J\left(e^{\frac{qV}{kT}}-1\right)+g(cv+b^2)` | J,q,k,T>0 | 7 of 7 → 2 | letter: 10, possible: 2, signs: 6 | 1,465,508 | 1.08 s |
| kinetic | `E=\frac{1}{2}mv^2+mgh` | m,g>0 | 5 of 5 → 3 | letter: 7, possible: 3, signs: 8 | 166,354 | 0.34 s |
| gravity | `F=\frac{Gmn}{r^2}` | F,G,m,n>0 | 6 of 6 → 1 | letter: 4, possible: 1, signs: 6 | 70,009 | 0.32 s |
| rc | `V=E(1-e^{-\frac{t}{RC}})+D` | E,R,C>0 | 5 of 5 → 2 | letter: 5, possible: 2, signs: 6 | 128,713 | 0.16 s |
| decay | `N=N_{0}e^{-kt}+B` | N_{0},k>0 | 6 of 6 → 2 | letter: 10, possible: 2, signs: 4 | 89,986 | 0.13 s |
| lens | `\frac{1}{f}=\frac{1}{u}+\frac{1}{v}` | f,u>0 | 6 of 6 → 2 | letter: 4, possible: 2, signs: 7 | 52,997 | 0.07 s |
| gas | `PV=nRT` | P,n,R,T>0 | 3 of 3 → 1 | letter: 4, possible: 1 | 29,531 | 0.08 s |
| quadfull | `ax^2+bx+c=0` | a,c>0 | 6 of 6 → 3 | letter: 11, possible: 3, signs: 6 | 123,147 | 0.16 s |
| quadfull2 | `ax^2+bx+c=0` | a,b,c>0 | 6 of 6 → 3 | letter: 11, possible: 3, signs: 6 | 127,752 | 0.12 s |
| ineq | `ax^2<b+c` | a>0 | 7 of 7 → 2 | letter: 14, possible: 2, signs: 4 | 66,047 | 0.08 s |
| ineq2 | `ax+b<cx+d` | a,c>0 | 4 of 4 → 4 | possible: 4, signs: 12 | 85,668 | 0.18 s |
| drag | `mg-kv^2=ma` | m,g,k>0 | 5 of 5 → 3 | letter: 7, possible: 3, signs: 9 | 136,584 | 0.21 s |
| two | `(a-b)x=c` | a,b>0 | 3 of 3 → 3 | letter: 2, possible: 3, signs: 4 | 52,271 | 0.03 s |
| ab | `(a-b)x^2=c` | a,b,c>0 | 5 of 5 → 3 | letter: 4, possible: 4, signs: 10 | 108,390 | 0.11 s |
| prod | `(x-a)(x-b)=c` | c>0 | 3 of 3 → 1 | cad: 4, possible: 1 | 113,577 | 0.24 s |
| circle | `(x-a)^2+b^2=r^2` | r>0 | 3 of 3 → 3 | possible: 3, signs: 8 | 70,364 | 0.12 s |

## 4. The cases cover every value

Every combination of signs of the conditions' irreducible factors falls in exactly one case.

| Problem | Equation | Result |
|---|---|---|
| ab | `(a-b)x^2=c` | 5 cases, 3 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| circle | `(x-a)^2+b^2=r^2` | 3 cases, 3 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| decay | `N=N_{0}e^{-kt}+B` | 6 cases, 4 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| diode | `I=J\left(e^{\frac{qV}{kT}}-1\right)+g(cv+b^2)` | 7 cases, 9 parameters: NOT a polynomial condition |
| drag | `mg-kv^2=ma` | 5 cases, 4 parameters: PROVEN (3 factors, 27 sign rows, 0 uncovered, 0 in several cases) |
| exp-10 | `e^{ax}=b+c+d+f+g+h+m+n+p` | 4 cases, 10 parameters: PROVEN (3 factors, 27 sign rows, 0 uncovered, 0 in several cases) |
| exp-12 | `e^{ax}=b+c+d+f+g+h+m+n+p+r+s` | 4 cases, 12 parameters: PROVEN (3 factors, 27 sign rows, 0 uncovered, 0 in several cases) |
| exp-4 | `e^{ax}=b+c+d` | 4 cases, 4 parameters: PROVEN (3 factors, 27 sign rows, 0 uncovered, 0 in several cases) |
| exp-7 | `e^{ax}=b+c+d+f+g+h` | 4 cases, 7 parameters: PROVEN (3 factors, 27 sign rows, 0 uncovered, 0 in several cases) |
| gas | `PV=nRT` | 3 cases, 4 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| gravity | `F=\frac{Gmn}{r^2}` | 6 cases, 4 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| ineq | `ax^2<b+c` | 7 cases, 3 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| ineq2 | `ax+b<cx+d` | 4 cases, 4 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| kinetic | `E=\frac{1}{2}mv^2+mgh` | 5 cases, 4 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| lens | `\frac{1}{f}=\frac{1}{u}+\frac{1}{v}` | 6 cases, 2 parameters: PROVEN (3 factors, 27 sign rows, 0 uncovered, 0 in several cases) |
| lin-10 | `ax=b+c+d+f+g+h+m+n+p` | 3 cases, 10 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| lin-12 | `ax=b+c+d+f+g+h+m+n+p+r+s` | 3 cases, 12 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| lin-4 | `ax=b+c+d` | 3 cases, 4 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| lin-7 | `ax=b+c+d+f+g+h` | 3 cases, 7 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m0 | `(a-3)x=b` | 3 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m1 | `(a-4)x=b` | 3 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m10 | `(a^2+b^2-3)x=1` | 2 cases, 2 parameters: PROVEN (1 factors, 3 sign rows, 0 uncovered, 0 in several cases) |
| m11 | `ax+b=cx+d` | 3 cases, 4 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m12 | `(5a-3)x^2=b` | 5 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m2 | `(a^2-3)x=b` | 3 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m3 | `(a+b-7)x=1` | 2 cases, 2 parameters: PROVEN (1 factors, 3 sign rows, 0 uncovered, 0 in several cases) |
| m4 | `ax^2+bx+c=0` | 6 cases, 3 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| m5 | `x^2+ax+b=0` | 3 cases, 2 parameters: PROVEN (1 factors, 3 sign rows, 0 uncovered, 0 in several cases) |
| m6 | `(ab-6)x=c` | 3 cases, 3 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m7 | `(3a-1)x=b` | 3 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m8 | `(a-10)x=b` | 3 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| m9 | `ax=b` | 3 cases, 2 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| prod | `(x-a)(x-b)=c` | 3 cases, 3 parameters: PROVEN (1 factors, 3 sign rows, 0 uncovered, 0 in several cases) |
| quad-4 | `ax^2=b+c+d` | 5 cases, 4 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| quad-7 | `ax^2=b+c+d+f+g+h` | 5 cases, 7 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| quadall-10 | `ax^2=b+c+d+f+g+h+m+n+p` | 5 cases, 10 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| quadall-12 | `ax^2=b+c+d+f+g+h+m+n+p+r+s` | 5 cases, 12 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| quadall-4 | `ax^2=b+c+d` | 5 cases, 4 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| quadall-7 | `ax^2=b+c+d+f+g+h` | 5 cases, 7 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |
| quadfull | `ax^2+bx+c=0` | 6 cases, 3 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| quadfull2 | `ax^2+bx+c=0` | 6 cases, 3 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| rc | `V=E(1-e^{-\frac{t}{RC}})+D` | 5 cases, 5 parameters: PROVEN (4 factors, 81 sign rows, 0 uncovered, 0 in several cases) |
| two | `(a-b)x=c` | 3 cases, 3 parameters: PROVEN (2 factors, 9 sign rows, 0 uncovered, 0 in several cases) |

The diode's list holds e^(0·q/(kT)) in two conditions, which is not a polynomial until it is simplified to 1 where kT ≠ 0.

## 5. Shifted ends

Every end, coordinate and condition of a right answer was moved by 1/1000, up and down, one at a time, just before the engine's own checker. "Not shifted" are roots without a closed form. A few of the changed answers may still describe the same set (an end moved to where the rows have no solution anyway).

**Several unknowns with inequalities, and several letters** (the decomposition checker, except the row marked *):

| Problem | Changed answers | Passed today | Passed with Part 5's steps 1 and 3 | Not shifted |
|---|---|---|---|---|
| `x^2+y^2<4` | 8 | 5 | 0 | 0 |
| `y>x^2 ; y<4` | 8 | 5 | 0 | 0 |
| `x+y<1 ; x>0 ; y>0` | 8 | 4 | 0 | 0 |
| `x^2+y^2\le 2 ; y=x` | 4 | 2 | 0 | 0 |
| `xy>1 ; x+y<3` | 12 | 8 | 0 | 0 |
| `x^2+y^2<4 ; y>x` | 16 | 9 | 0 | 0 |
| `x-3y>2` | 2 | 1 | 0 | 0 |
| `x^3+ax+b=0` | 24 | 19 | 0 | 20 |
| `ax^3=b` | 10 | 0 | 0 | 2 |
| `x^4+ax^2+b=0` | 34 | 17 | 0 | 28 |
| `x^2+ax+b<0` * | 8 | 0 | 0 | 0 |
| `x>a ; x<b` | 8 | 4 | 0 | 0 |
| `ax^3+bx+c=0` | 90 | 60 | 0 | 40 |
| **All** | **232** | **134** | **0** | |

**Other kinds,** nothing passed: `x^2<4`, `x^3-2x+1\ge0`, `ax^2<b+c`, `ax+b<cx+d`, `x^2<a`, `ax=b`, `ax^2+bx+c=0`, `x^2=a`, `(a-3)x=b`, `x^3-3x+a=0`, `e^{ax}=b`, `x+y=3 ; x-y=1`, `x^2+y^2=5 ; xy=2`, `x+y+z=1 ; x-y=2`, `y^2=x^3`, `e^x<5`, `\ln x+x=2` (210 changed answers, all caught). In `\sin x=\frac{1}{2}` and `\sin x>\frac{1}{2}` nothing was shifted, because the trial does not reach periodic sets, so they show nothing.

The trial walks a decomposition in the answer's own order, requires every end and condition to land exactly on a computed boundary in every cell, and compares the answer with the problem at every cell's sample. It does not yet check that the end follows the boundary along the whole cell (Part 5, step 2).

**The benchmark:** 17 of the 278 ordinary problems use this checker. All 17 right answers were accepted.

| Problem | Ends and conditions | Extra work | Share of the run |
|---|---|---|---|
| w2-cad-001 | 14 | 151,278 | 20% |
| w2-cad-002 | 8 | 45,008 | 25% |
| w2-cad-003 | 3 | 5,076 | 15% |
| w3-ineq-001 | 4 | 6,355 | 18% |
| w3-ineq-002 | 12 | 15,457 | 21% |
| w3-qe-001 | 2 | 8,053 | 15% |
| w3-qe-002 | 2 | 7,934 | 14% |
| w3-qe-003 | 1 | 5,694 | 13% |
| w3-qe-004 | 1 | 3,293 | 12% |
| w3-qe-005 | 1 | 3,285 | 11% |
| w3-qe-006 | 1 | 12,238 | 11% |
| w3-qe-007 | 2 | 43,413 | 14% |
| w3-qe-008 | 3 | 17,706 | 13% |
| w3-qe-009 | 0 | 16,274 | 40% |
| w3-qe-010 | 0 | 11,218 | 14% |
| w3-qe-011 | 2 | 13,579 | 16% |
| w3-qe-012 | 1 | 6,630 | 13% |

With several letters: x³ + ax + b = 0 costs 1,383,240 extra (64% of the run, 0.16 s in all), ax³ + bx + c = 0 costs 4,064,709 (71%, 0.34 s in all), x⁴ + ax² + b = 0 costs 339,583 (41%). The heavier decomposition problems were not run.

## 6. Related conditions, and degree 3 and above

- Eight problems whose conditions are related to each other, such as (a − 2)(a − 5)x = b, (a + b − 1)x = (a + b − 3)c and (a² + b²)x = c: the sign table proves in all eight that the cases cover every value, without a rule for the order between related factors.
- Today the solver answers x³ + ax + b = 0, x³ + ax² + bx + c = 0, ax³ + bx + c = 0, x³ = a + b, ax³ = b, x⁴ + ax² + b = 0 and x³ − ax = 0. It does not answer x⁵ + ax + b = 0 or P = T/(v − b) − a/v² for v, because a case would be bounded by a root of degree 3 or more in the other letters (W3).
