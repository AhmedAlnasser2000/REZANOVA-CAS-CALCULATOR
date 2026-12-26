# W3a task 4 · measured problems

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

What the solver answers on 2026-12-25 with task 4 built. "proven" and "tested" are the checker's own words for its evidence. C1, C2, C4, C5 and R03 have letters only, to compare with.

| | problem | for | check | answer |
|---|---|---|---|---|
| A27 | `ax+by=e ; cx+dy=f` | x, y | proven | If a ≠ 0 and c = afe^(-1) and d = bfe^(-1):<br>  x = (e - by)/a, y ∈ ℝ<br>If a = 0 and b ≠ 0 and c = 0 and d = bfe^(-1):<br>  y = e/b, x ∈ ℝ<br>If a = 0 and b ≠ 0 and c = 0 and d ≠ bfe^(-1):<br>  No solution<br>If a ≠ 0 and c ≠ afe^(-1) and ad - bc = 0:<br>  No solution<br>If a = 0 and b = 0:<br>  No solution<br>If a = 0 and b ≠ 0 and c ≠ 0:<br>  (x, y) = ((bf - de)/(bc), e/b)<br>If a ≠ 0 and ad - bc ≠ 0:<br>  (x, y) = ((de - bf)/(ad - bc), (af - ce)/(ad - bc)) |
| A27 | `ax+by=e ; cx+dy=f` | x, y | proven | If a ≠ 0 and c = afe^(-1) and d = bfe^(-1):<br>  x = (e - by)/a, y ∈ ℝ<br>If a = 0 and b ≠ 0 and c = 0 and d = bfe^(-1):<br>  y = e/b, x ∈ ℝ<br>If a = 0 and b ≠ 0 and c = 0 and d ≠ bfe^(-1):<br>  No solution<br>If a ≠ 0 and c ≠ afe^(-1) and ad - bc = 0:<br>  No solution<br>If a = 0 and b = 0:<br>  No solution<br>If a = 0 and b ≠ 0 and c ≠ 0:<br>  (x, y) = ((bf - de)/(bc), e/b)<br>If a ≠ 0 and ad - bc ≠ 0:<br>  (x, y) = ((de - bf)/(ad - bc), (af - ce)/(ad - bc)) |
| C1 | `\cos(x)=ca` | x | tested | If ac = -1:<br>  x = π + 2πk, k ∈ ℤ<br>If ac = 1:<br>  x = 2πk, k ∈ ℤ<br>If a^2c^2 > 1:<br>  No solution<br>If a^2c^2 < 1:<br>  x = -arccos(ac) + 2πk, k ∈ ℤ<br>  x = arccos(ac) + 2πk, k ∈ ℤ |
| C2 | `\cos(x)=a` | x | proven | If a = -1:<br>  x = π + 2πk, k ∈ ℤ<br>If a = 1:<br>  x = 2πk, k ∈ ℤ<br>If a^2 < 1:<br>  x = -arccos(a) + 2πk, k ∈ ℤ<br>  x = arccos(a) + 2πk, k ∈ ℤ<br>If a^2 > 1:<br>  No solution |
| C3 | `\sin(x)=\pi a` | x | tested | If a = 1/π:<br>  x = π/2 + 2πk, k ∈ ℤ<br>If a = -1/π:<br>  x = -π/2 + 2πk, k ∈ ℤ<br>If π^2a^2 > 1:<br>  No solution<br>If π^2a^2 < 1:<br>  x = arcsin(πa) + 2πk, k ∈ ℤ<br>  x = π - arcsin(πa) + 2πk, k ∈ ℤ |
| C4 | `\sin(x)=ca` | x | tested | If ac = -1:<br>  x = -π/2 + 2πk, k ∈ ℤ<br>If ac = 1:<br>  x = π/2 + 2πk, k ∈ ℤ<br>If a^2c^2 > 1:<br>  No solution<br>If a^2c^2 < 1:<br>  x = arcsin(ac) + 2πk, k ∈ ℤ<br>  x = π - arcsin(ac) + 2πk, k ∈ ℤ |
| C5 | `2^x=a` | x | refused | the target in an exponent with parameters (follow-up ledger) |
| C6 | `\cos(\pi x)=a` | x | proven | If a = -1:<br>  x = 1 + 2k, k ∈ ℤ<br>If a = 1:<br>  x = 2k, k ∈ ℤ<br>If a^2 < 1:<br>  x = -arccos(a)/π + 2k, k ∈ ℤ<br>  x = arccos(a)/π + 2k, k ∈ ℤ<br>If a^2 > 1:<br>  No solution |
| C7 | `\tan(x)=\pi a` | x | refused | tan of the target with parameters (follow-up ledger) |
| C8 | `\cos(x)=\pi` | x | proven | No solution |
| E01 | `x\pi=a` | x | proven | x = a/π |
| E02 | `\sqrt{2}x=a` | x | proven | x = a√2/2 |
| E03 | `x^2=\pi a` | x | proven | If a = 0:<br>  x = 0<br>If a > 0:<br>  x = √(πa)<br>  x = -√(πa)<br>If a < 0:<br>  No solution |
| E04 | `A=\pi r^2` | r | proven | If A = 0:<br>  r = 0<br>If A > 0:<br>  r = √(πA)/π<br>  r = -√(πA)/π<br>If A < 0:<br>  No solution |
| E05 | `V=\frac{4}{3}\pi r^3` | r | proven | r = ∛6∛(V/π)/2 |
| E06 | `x\ln2=a` | x | proven | x = a/ln(2) |
| E07 | `x^2+\pi x+a=0` | x | proven | If a = π^2/4:<br>  x = -π/2<br>If a > π^2/4:<br>  No solution<br>If a < π^2/4:<br>  x = (-π + √(π^2 - 4a))/2<br>  x = (-π - √(π^2 - 4a))/2 |
| E08 | `x+\pi=a` | x | proven | x = a - π |
| E09 | `ax^2+ex+1=0` | x | proven | If a = 0:<br>  x = -e^(-1)<br>If a = e^2/4:<br>  x = -2e^(-1)<br>If a ≠ 0 and a < e^2/4:<br>  x = (-e - √(e^2 - 4a))/(2a)<br>  x = (-e + √(e^2 - 4a))/(2a)<br>If a > e^2/4:<br>  No solution |
| E10 | `X=2\pi fL` | f | proven | If L = 0 and X = 0:<br>  All real numbers<br>If L = 0 and X ≠ 0:<br>  No solution<br>If L ≠ 0:<br>  f = X/(2πL) |
| E11 | `f=\frac{1}{2\pi\sqrt{LC}}` | C | refused | the target outside its kernel with parameters (mixed kernels, follow-up ledger) |
| E12 | `x^2=2a` | x | proven | If a ≥ 0:<br>  x = √a√2<br>  x = -√a√2<br>Otherwise:<br>  No solution |
| E13 | `ax=\sqrt{2}` | x | proven | If a ≠ 0:<br>  x = √2/a<br>Otherwise:<br>  No solution |
| E14 | `x^2+a=\sin1` | x | proven | If a = sin(1):<br>  x = 0<br>If a < sin(1):<br>  x = -√(sin(1) - a)<br>  x = √(sin(1) - a)<br>If a > sin(1):<br>  No solution |
| E15 | `V=\pi r^2h` | h | proven | If V = 0 and r = 0:<br>  All real numbers<br>If V ≠ 0 and r = 0:<br>  No solution<br>If r ≠ 0:<br>  h = V/(πr^2) |
| E16 | `F=\frac{kqQ}{4\pi er^2}` | r | proven | 33 cases |
| F01 | `e^2x+ea=0` | x | proven | x = -ae^(-1) |
| F02 | `\ln(2)x+\ln(4)y=a` | x | proven | x = (a - 2yln(2))/ln(2) |
| F03 | `\pi x^2+ex+a=0` | x | proven | If a = e^2/(4π):<br>  x = -e/(2π)<br>If a > e^2/(4π):<br>  No solution<br>If a < e^2/(4π):<br>  x = (-e + √(e^2 - 4πa))/(2π)<br>  x = (-e - √(e^2 - 4πa))/(2π) |
| F04 | `(\ln 4-2\ln 2)x=a` | x | proven | If a = 0:<br>  All real numbers<br>Otherwise:<br>  No solution |
| F05 | `(\sin^2(1)+\cos^2(1)-1)x=a` | x | refused | whether an expression in the constants alone is zero |
| F06 | `ax^2-\pi x+\pi^2=0` | x | proven | If a = 0:<br>  x = π<br>If a = 1/4:<br>  x = 2π<br>If a ≠ 0 and a < 1/4:<br>  x = (π + √(π^2 - 4π^2a))/(2a)<br>  x = (π - √(π^2 - 4π^2a))/(2a)<br>If a > 1/4:<br>  No solution |
| F07 | `\sqrt{2}x^2+\sqrt{3}x+a=0` | x | proven | If a = 3√2/8:<br>  x = -√6/4<br>If a < 3√2/8:<br>  x = √2(√(3 - 4a√2) - √3)/4<br>  x = √2(-√3 - √(3 - 4a√2))/4<br>If a > 3√2/8:<br>  No solution |
| F08 | `(\sqrt{6}-\sqrt{2}\sqrt{3})x=a` | x | proven | If a = 0:<br>  All real numbers<br>Otherwise:<br>  No solution |
| F09 | `x^3-\pi x=a` | x | proven | If 27a^2 = 4π^3:<br>  x = 3a/π<br>  x = -3a/(2π)<br>If 27a^2 < 4π^3:<br>  x = r₁<br>  x = r₂<br>  x = r₃<br>If 27a^2 > 4π^3:<br>  x = r₁<br>  r₁: the smallest real root of r₁^3 - πr₁ - a = 0<br>  r₂: the 2nd smallest real root of r₂^3 - πr₂ - a = 0<br>  r₃: the 3rd smallest real root of r₃^3 - πr₃ - a = 0 |
| F10 | `ax\ge\pi` | x | proven | If a = 0:<br>  No solution<br>If a > 0:<br>  x ∈ [π/a, ∞)<br>If a < 0:<br>  x ∈ (-∞, π/a] |
| F11 | `x+y=\pi a ; xy=1` | x, y | proven | If π^2a^2 = 4:<br>  (x, y) = (πa/2, πa/2)<br>If π^2a^2 < 4:<br>  No solution<br>If π^2a^2 > 4:<br>  (x, y) = ((πa + √(π^2a^2 - 4))/2, (πa - √(π^2a^2 - 4))/2)<br>  (x, y) = ((πa - √(π^2a^2 - 4))/2, (πa + √(π^2a^2 - 4))/2) |
| F12 | `ex=-1` | x | proven | x = -e^(-1) |
| F13 | `ex=-a` | x | proven | x = -ae^(-1) |
| F14 | `\sqrt{x}=\pi a` | x | proven | If a ≥ 0:<br>  x = (πa)^2<br>Otherwise:<br>  No solution |
| F15 | `a^2x=\sqrt{2}+\pi` | x | proven | If a ≠ 0:<br>  x = (π + √2)/a^2<br>Otherwise:<br>  No solution |
| F16 | `(e^2-e\cdot e)x=a` | x | proven | If a = 0:<br>  All real numbers<br>Otherwise:<br>  No solution |
| F17 | `e^2x^2+ex+a=0` | x | proven | If a = 1/4:<br>  x = -e^(-1)/2<br>If a > 1/4:<br>  No solution<br>If a < 1/4:<br>  x = e^(-2)(√(e^2 - 4ae^2) - e)/2<br>  x = e^(-2)(-e - √(e^2 - 4ae^2))/2 |
| F18 | `|x-\pi|=a` | x | proven | If a = 0:<br>  x = π<br>If a > 0:<br>  x = a + π<br>  x = π - a<br>If a < 0:<br>  No solution |
| F19 | `x^2+\pi x+a<0` | x | proven | If a ≥ π^2/4:<br>  No solution<br>If a < π^2/4:<br>  x ∈ ((-π - √(π^2 - 4a))/2, (-π + √(π^2 - 4a))/2) |
| F20 | `\pi^{\frac{1}{2}}x+\pi y=a` | x | proven | x = 1/√π(a - πy) |
| K01 | `T=2\pi\sqrt{\frac{L}{g}}` | L | proven | If g = 0:<br>  No solution<br>If T ≥ 0 and g ≠ 0:<br>  L = g(T/π)^2/4<br>If T < 0 and g ≠ 0:<br>  No solution |
| K02 | `T=2\pi\sqrt{\frac{L}{g}}` | g | refused | the target outside its kernel with parameters (mixed kernels, follow-up ledger) |
| K03 | `f=\frac{1}{2\pi\sqrt{LC}}` | C | refused | the target outside its kernel with parameters (mixed kernels, follow-up ledger) |
| K04 | `\sin(\pi x)=a` | x | proven | If a = -1:<br>  x = -1/2 + 2k, k ∈ ℤ<br>If a = 1:<br>  x = 1/2 + 2k, k ∈ ℤ<br>If a^2 < 1:<br>  x = arcsin(a)/π + 2k, k ∈ ℤ<br>  x = (π - arcsin(a))/π + 2k, k ∈ ℤ<br>If a^2 > 1:<br>  No solution |
| K05 | `\exp(x)=\pi a` | x | proven | If a > 0:<br>  x = ln(πa)<br>Otherwise:<br>  No solution |
| K06 | `|x-\pi|<a` | x | tested | If a > 0:<br>  x ∈ (π - a, a + π)<br>Otherwise:<br>  No solution |
| K07 | `|\pi x-a|=\sqrt{2}` | x | proven | x = (a + √2)/π<br>x = (a - √2)/π |
| K08 | `\sqrt{\pi x+a}=b` | x | proven | If b ≥ 0:<br>  x = (b^2 - a)/π<br>Otherwise:<br>  No solution |
| K09 | `\ln(x)=\pi a` | x | proven | x = e^(πa) |
| K10 | `\exp(\pi x)=a` | x | proven | If a > 0:<br>  x = ln(a)/π<br>Otherwise:<br>  No solution |
| K11 | `x^2+y^2=\pi^2 ; x+y=1` | x, y | refused | transcendental constants or functions of the parameters together with parameters (follow-up ledger) |
| K12 | `x^2+y^2=\pi a ; x+y=0` | x, y | proven | If a = 0:<br>  (x, y) = (0, 0)<br>If a > 0:<br>  (x, y) = (√2√(πa)/2, -√2√(πa)/2)<br>  (x, y) = (-√2√(πa)/2, √2√(πa)/2)<br>If a < 0:<br>  No solution |
| K13 | `x^2+y^2\le\pi` | x, y | refused | inequalities in a system |
| K14 | `\sin(a)x=\pi` | x | refused | transcendental constants or functions of the parameters together with parameters (follow-up ledger) |
| K15 | `\pi x+ey=a ; ex-\pi y=b` | x, y | proven | (x, y) = ((πa + be)/(π^2 + e^2), (ae - πb)/(π^2 + e^2)) |
| K16 | `S=2\pi r^2+2\pi rh` | r | proven | If S = -πh^2/2:<br>  r = -h/2<br>If S < -πh^2/2:<br>  No solution<br>If S > -πh^2/2:<br>  r = (-πh - √(π^2h^2 + 2πS))/(2π)<br>  r = (-πh + √(π^2h^2 + 2πS))/(2π) |
| K17 | `S=2\pi r^2+2\pi rh` | h | proven | If S = 0 and r = 0:<br>  All real numbers<br>If S ≠ 0 and r = 0:<br>  No solution<br>If r ≠ 0:<br>  h = (S - 2πr^2)/(2πr) |
| K18 | `A=\pi r\sqrt{r^2+h^2}` | h | refused | the target outside its kernel with parameters (mixed kernels, follow-up ledger) |
| R01 | `x^2+y^2\le\pi a` | x, y | proven | If a = 0:<br>  (x, y) = (0, 0)<br>If a > 0:<br>  -√(πa) ≤ x ≤ √(πa) and -√(πa - x^2) ≤ y ≤ √(πa - x^2)<br>If a < 0:<br>  No solution |
| R02 | `y\ge x^2 ; y\le\pi a` | x, y | proven | If a = 0:<br>  (x, y) = (0, 0)<br>If a > 0:<br>  -√(πa) ≤ x ≤ √(πa) and x^2 ≤ y ≤ πa<br>If a < 0:<br>  No solution |
| R03 | `x^2+y^2\le a` | x, y | proven | If a ≥ 0:<br>  -√a ≤ x ≤ √a and -√(a - x^2) ≤ y ≤ √(a - x^2)<br>Otherwise:<br>  No solution |
| R04 | `xy=\pi ; x+y=a` | x, y | proven | If a^2 = 4π:<br>  (x, y) = (a/2, a/2)<br>If a^2 < 4π:<br>  No solution<br>If a^2 > 4π:<br>  (x, y) = ((a + √(a^2 - 4π))/2, (a - √(a^2 - 4π))/2)<br>  (x, y) = ((a - √(a^2 - 4π))/2, (a + √(a^2 - 4π))/2) |
| R05 | `x^2+y^2=\pi a ; xy=b` | x, y | proven | 7 cases |
| R06 | `y=\pi x+a ; x^2+y^2=r^2` | x, y | proven | If r^2 - a^2 + π^2r^2 = 0:<br>  (x, y) = (-πa/(1 + π^2), a/(1 + π^2))<br>If a^2 - r^2 - π^2r^2 > 0:<br>  No solution<br>If r^2 - a^2 + π^2r^2 > 0:<br>  (x, y) = ((-πa + √(r^2 - a^2 + π^2r^2))/(1 + π^2), (a + π√(r^2 - a^2 + π^2r^2))/(1 + π^2))<br>  (x, y) = ((-πa - √(r^2 - a^2 + π^2r^2))/(1 + π^2), (a - π√(r^2 - a^2 + π^2r^2))/(1 + π^2)) |
| R07 | `V=\frac{1}{3}\pi r^2h` | r | proven | If V = 0 and h = 0:<br>  All real numbers<br>If V ≠ 0 and h = 0:<br>  No solution<br>If V = 0 and h ≠ 0:<br>  r = 0<br>If hV > 0:<br>  r = -√3√(πhV)/(πh)<br>  r = √3√(πhV)/(πh)<br>If hV < 0:<br>  No solution |
| R08 | `\frac{x}{x-\pi}=a` | x | proven | If a ≠ 1:<br>  x = πa/(a - 1)<br>Otherwise:<br>  No solution |
| R09 | `x^4+\pi x^2+a=0` | x | proven | If a = 0:<br>  x = r₁<br>If a > 0:<br>  No solution<br>If a < 0:<br>  x = r₁<br>  x = r₂<br>  r₁: the smallest real root of r₁^4 + πr₁^2 + a = 0<br>  r₂: the 2nd smallest real root of r₂^4 + πr₂^2 + a = 0 |
| R10 | `x^5+\pi x+a=0` | x | proven | x = r₁<br>  r₁: the smallest real root of r₁^5 + πr₁ + a = 0 |
| R11 | `\cos(x)=\pi a` | x | tested | If a = 1/π:<br>  x = 2πk, k ∈ ℤ<br>If a = -1/π:<br>  x = π + 2πk, k ∈ ℤ<br>If π^2a^2 > 1:<br>  No solution<br>If π^2a^2 < 1:<br>  x = -arccos(πa) + 2πk, k ∈ ℤ<br>  x = arccos(πa) + 2πk, k ∈ ℤ |
| R12 | `\log_2(x)=\pi a` | x | proven | x = e^(πaln(2)) |
| R13 | `N=N_0\exp(-\ln(2)\frac{t}{T})` | t | proven | If N = 0 and N₀ = 0 and T ≠ 0:<br>  All real numbers<br>If N ≠ 0 and N₀ = 0 and T ≠ 0:<br>  No solution<br>If T = 0:<br>  No solution<br>If N₀ ≠ 0 and T ≠ 0 and NN₀ ≤ 0:<br>  No solution<br>If T ≠ 0 and NN₀ > 0:<br>  t = -Tln(N/N₀)/ln(2) |
| R14 | `2^{x}=\pi a` | x | refused | the target in an exponent with parameters (follow-up ledger) |
| R15 | `(x-\pi)(x-a)(x-\sqrt{2})=0` | x | proven | x = √2<br>x = π<br>x = a |
| S01 | `V=\frac{4}{3}\pi r^3` | r | proven | r = ∛6∛(V/π)/2 |
| S02 | `\pi x^4=a` | x | proven | If a = 0:<br>  x = 0<br>If a > 0:<br>  x = ∜(a/π)<br>  x = -∜(a/π)<br>If a < 0:<br>  No solution |
| S03 | `\pi x^5+a=0` | x | proven | x = (-a/π)^(1/5) |
| S04 | `\pi x^3=ab` | x | proven | x = ∛(ab/π) |
| S05 | `x^3=\pi a` | x | proven | x = ∛(πa) |
| S07 | `L=4\pi R^2ST^4` | T | proven | 11 cases |
| S08 | `(1-\pi)x^3=a` | x | proven | x = ∛(-a/(π - 1)) |
| S09 | `T^2=\frac{4\pi^2r^3}{GM}` | r | proven | If M = 0:<br>  No solution<br>If G = 0 and M ≠ 0:<br>  No solution<br>If G ≠ 0 and M ≠ 0:<br>  r = ∛2∛(GMT^2/π^2)/2 |
