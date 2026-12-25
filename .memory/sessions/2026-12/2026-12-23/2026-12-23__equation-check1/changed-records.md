# Recorded answers that will say "Tested, not proven"

Of 1,777 different answered problems in `tests/vectors/responses.tsv`, 82 will say "Tested, not proven" (it was 427 before Part 7). In the file these are 157 of 5,695 lines, since many problems are recorded twice (typed in the page, and read directly). In each line only that one word changes.

| Kind | Problems | Why there is no proof yet |
|---|---|---|
| Functions inside functions | 34 | sin(x²) = 1/2, sin(cos eˣ) = 1/2, e^(x²) = 5 over ℂ. The families are right at the members that were put back; for every k they need the certificate of the second review ("sin u = c exactly when …", step by step). |
| Letters under a root, an absolute value or a sine, over ℝ | 29 | √(a + x) = 4, |z − a| = b, sin x = a. The case lists are right at every tested value; the same certificate would prove them. |
| A repeating answer without one value | 6 | (sin x)/x = 0: x = kπ without k = 0. The divisor must be shown not to be zero at every other member. |
| Roots given by digits | 9 | ln(x − 1) + 1/(x − 2) = 3 and systems such as x² + y² = 4, eˣ = y. Each root is certified in its interval; that no other exists is not shown here. Also 2·log x = 1, whose √10 is written as a root of x² − 10. |
| Letters over ℂ with roots in the conditions | 4 | (x³ + x + 1)/(x − m) = 0, where m is itself a root; 4/x² + 1/y² = 24. |

Two other records change:

- **The benchmark's grade of `adv-system-002`** (x² + y² = −1): from fail to pass. The right answer "No solution" used to be called wrong.
- **The pin of the total work** over all recorded answers (`responses-outputs.txt`): 90,647,479,690 units of work and 1,117,857,002 of memory, against 90,990,674,077 and 1,484,936,017. The word itself changes the digest.

The 56 slow runs that no lane runs (`responses-slow.tsv`) keep their records until their own gate.

## Functions inside functions

- `\exp((x-1)/(x+2))=1` (ℂ)
- `\exp(x^2)=1` (ℂ)
- `\exp(\frac{x^2+1}{x-2})=\imaginaryI` (ℂ)
- `\sin(x^2)=\frac{1}{2}` (ℂ)
- `\sin((x+1)^2)=0` (ℂ)
- `\sin(x^2+x)=\frac{1}{2}` (ℂ)
- `\sin(x^2)=5` (ℂ)
- `e^{x^2-1}=5` (ℂ)
- `2e^{z^2}+1=3` (ℂ)
- `e^{x^2}=5` (ℂ)
- `\sin(x^2)=0` (ℂ)
- `\sin((2x+1)^3)=0`
- `\sin((x+1)^2)=0`
- `\sin(x^2)=0`
- `\sin(x^2)>0`
- `\tan(\sqrt{\ln(\frac{1}{x^2})})\le1`
- `\sin(\cos(e^{x}))=\frac{1}{2}`
- `\sin(x^2)=\frac{1}{2}`
- `\tan(\ln(x+1))=1`
- `\sin(e^x)=\frac{1}{2}`
- `\sin(x^2+x)=\frac{1}{2}`
- `\sin(\sqrt{x+1}-2)=\frac{1}{2}`
- `\sin(|x-1|)=\frac{1}{2}`
- `\sin(x^{\frac{1}{3}}-1)=\frac{1}{2}`
- `\sin(\ln(x+1)-2)=\frac{1}{2}`
- `\sin(\ln(x+1))=\frac{1}{2}`
- `\arcsin(\sin(\sqrt{x+1}-2))=\frac{1}{2}`
- `\sin((2x+1)^3+5)=0`
- `\sin((x+1)^4+5)=0`
- `\sin(x^3)^2-5\sin(x^3)+4=0`
- `|\sin(x^2+x)|^2=\frac{1}{4}`
- `\tan(\sin(\ln(x)+1))=1`
- `\tan(\sin(\ln(z)+1))=1`
- `\tan(\sin(\ln(x)+1))=1`

## Letters under a root, an absolute value or a sine, over ℝ

- `z^4+z+1=b^4`
- `u=\sqrt[3]{a}`
- `\sqrt{a+x}=4`
- `\sqrt{a+x}=1`
- `|z-a|=b`
- `2|z-a|+c=d`
- `\sqrt{z+a}=b`
- `\sqrt{z-a}+c=b`
- `(z^3+z+1)^2=a+c`
- `R=-\frac{q}{2}+\sqrt{\Delta}`
- `\sqrt{z+a}+\frac{1}{b}=c`
- `z^4+z+1=b^6`
- `t = |x|`
- `\sqrt{x+a}=b`
- `2|z-1|+c=d`
- `(x+a)^{13}=32`
- `\sqrt{x+c}-t=v^2`
- `|az|=b`
- `\sin(A z+B)=c`
- `\sin(az)=b`
- `a\sin(z)+c=d`
- `\cos(z^2+x)=100+400n`
- `\sin(x)=a`
- `\sin(z)=a`
- `\cos(z+a)=b`
- `2\sin(z+a)+c=d`
- `\sin(z+a)=b`
- `\frac{\sin(x)}{c}=0`
- `\sin(x)+c=0`

## A repeating answer without one value

- `\frac{\sin(x)}{x}=0`
- `\frac{\sin(x)}{x}=0`
- `\frac{\sin(z)}{z}=0`
- `\frac{\sin(x)}{x}=0` (ℂ)
- `\frac{\sin(x)}{x}=0` (ℂ)
- `\frac{\sin(z)}{z}=0` (ℂ)

## Roots given by digits

- `2\log(x)-1=0`
- `\ln(x-1)+\frac{1}{x-2}=3`
- `\ln(z-1)+\frac{1}{z-2}=3`
- `\sin(z)+\log(z)+2^z=0`
- `\ln(x-1)+\frac{1}{x-2}=3`
- `\ln(x-1)+1/(x-2)=3`
- `y=\sin x ; x+e^y=2`
- `x+e^y=2 ; y=\sin x ; z=x+y`
- `x^2+y^2=4 ; e^x=y`

## Letters over ℂ with roots in the conditions

- `\frac{x^3+x+1}{x-m}=0` (ℂ)
- `\frac{x^5+x+1}{x-m}=0` (ℂ)
- `4/x^2+1/y^2=24` (ℂ)
- `5/x^2-2/y^2+4=0` (ℂ)
