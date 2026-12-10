# Review & Directives: Equation Slow Runs, Wave Ownership & Literature Baseline

**Status:** Plan **APPROVED WITH REQUIRED REVISIONS**.  
Deferring fixes to `W2–W5` (no throwaway pre-parity optimization gate) and placing the cleanup gate after `W5` is the right architectural sequence. Incorporate every decision, mathematical correction, profiling requirement, and literature addition below into the master plan before closing this review.

All ground rules remain hard invariants: exact and verified answers, zero unapproved heuristics, $100\%$ pure in-house Rust (no external math libraries), typed work/memory/`Stop` budgets only (no wall-clock caps), time measured never graded, and strict workspace isolation.

---

## 1. Binding Verdicts on the 4 Open Decisions

1. **Dedicated Gate Placement $\to$ LOCKED: After `W5`, before `U1`.**  
   `W5` changes answer representation (exact trig reduction) and simplification; placing the cleanup gate after `W4` guarantees rework. This approval is strictly coupled with the **mandatory pre-wave profiling rule** in Section 2.3.
2. **Rolle/Descartes Exponential-Sum Counting $\to$ LOCKED: Explicit `W4` deliverable.**  
   Name it directly in `W4` with Group A (`L473`, `L474`, `L1008`) as mandatory acceptance cases—paired with **Layer 2 Effective MRV Dominance** (Section 2.1). Do not defer known `"stopped"` gaps to the post-`W5` cleanup gate.
3. **Group C (7 runs now `0.2–0.9 s` in Wasm) $\to$ LOCKED: Unpark immediately after `PARITY1`.**  
   Once the frozen TypeScript referee is retired at `PARITY1`, sort and govern parking strictly by **WebAssembly execution time**, not retired TypeScript timings. Keeping 7 sub-second Wasm runs parked hides regressions across `E`, `H`, and `W1–W5` for zero benefit.
4. **Schanuel’s Conjecture $\to$ LOCKED: Strictly ruled out.**  
   Never assume an unproven conjecture to emit `Verified exactly`. Implement sound, Schanuel-free paths only; if a genuine transcendental zero-equivalence coincidence cannot be certified, return `"stopped"` / undecided honestly.

---

## 2. Mandatory Mathematical & Engineering Corrections

### 2.1 Cause 1 (Group A Tails) — Fix the MRV Fallacy & Layer the Tail Prover

**Correction to the proposal:** Knowing $\lim_{x \to \infty} f(x) = +\infty$ (via Gruntz’s MRV algorithm) **does not** prove $f$ has no roots on a specific finite tail $[m, \infty)$. A limit only guarantees existence of some unknown $M$; for example, $e^x - 10^{100}x^2 \to +\infty$ yet still has a root near $x \approx 241$.

**Diagnostic check on Group A (`L473`, `L474`, `L1008`):**  
For $f(x) = e^x - x^2 - 2$ and $g(x) = e^x - x^2 - 1$ (from $|x^2 + 1| = |e^x|$ on $\mathbb{R}$), $f'''(x) = e^x \gt 0$ everywhere on $\mathbb{R}$, $f''([1, \infty)) = [e - 2, \infty) \gt 0$ with zero interval dependency, and $f'((-\infty, 0]) = (0, 1] + [0, \infty) \gt 0$. In fact, $f'(x) = e^x - 2x$ reaches its global minimum at $x = \ln 2$ with value $2 - 2\ln 2 \gt 0$, so both functions are strictly increasing on all of $\mathbb{R}$. `L1008` finds $\{0\}$ locally, fails to certify the tail $[m, \infty)$, exhausts its budget, and discards $\{0\}$ into `"stopped"`.

**Required Two-Layer Architecture (`W4` / `W5`):**
* **Layer 1 (`W4` mandatory) — Rolle / Descartes Exponential-Sum Reduction & Higher-Derivative Tail Certification:**  
  Divide exponential-polynomial sums by the slowest exponential $e^{c_0 x}$, differentiate, and recurse via Rolle’s theorem to bound root counts and certify monotone zero-free tails via ball/interval evaluation of higher derivatives. Solves `L473`, `L474`, `L1008`, and general exponential sums cleanly without MRV or Schanuel.
* **Layer 2 (`W4` / `W5`) — Effective MRV Dominance Bounds:**  
  Use Gruntz MRV / van der Hoeven transseries *strictly* to identify the dominant asymptotic term $g(x)$, rewrite $f(x) = g(x)\bigl(1 + h(x)\bigr)$, and certify $|h([m, \infty))| \lt 1$ via ball/interval arithmetic on the factored ratio (eliminating the $\infty - \infty$ dependency). Required so tail proving does not stall on high-degree mixes ($e^x - x^{100}$) or nested exp-log-power forms ($\ln x - x^{1/10}$, $e^{x^2} - e^{2x} - 5$).
* **Strzeboński (2008 vs. 2012) Schanuel Boundary Clarification:**  
  Correct the note in the literature list: **both** Strzeboński (ISSAC 2008, `exp-log`) and Strzeboński (JSC 2012, `exp-log-arctan`) rely on Schanuel’s conjecture for *completeness* when testing zero-equivalence at roots of other exp-log functions. **Both remain $100\%$ sound without Schanuel** and complete on all square-free / simple-root problems (including all of Group A), provided unresolved zero tests return `"stopped"` instead of guessing $0$.

---

### 2.2 Cause 2 (`L430` Trig Reduction) — Replace Blind `tan x` With a 3-Way Exact Dispatch

The algebraic factorization of `L430` checks out identically:
$$\sin 4x + \sin 6x - 1 = \frac{4u(1 - u^4) + (6u - 20u^3 + 6u^5) - (1 + u^2)^3}{(1 + u^2)^3} = -\frac{(u + 1)(u^5 - 3u^4 + 6u^3 + 14u^2 - 11u + 1)}{(1 + u^2)^3}$$

However, **do not** blindly replace $t = e^{2iz}$ with $u = \tan x$. That generalization has three distinct mathematical bugs:
1. **Odd frequencies fail under $\tan x$:** $u = \tan x$ worked on `L430` only because $g = \gcd(4, 6) = 2 \implies \tan(gx/2) = \tan x$. For $\sin x + \cos x = 1$ ($g = 1$), $\tan x$ is irrational; the general Weierstrass substitution is **$u = \tan\!\left(\frac{gx}{2}\right)$** with pole checks at $x = \frac{\pi + 2k\pi}{g}$.
2. **Spurious complex roots at Picard values $u = \pm i$:** Over $\mathbb{C}$, $\tan z$ never attains $\pm i$ ($\arctan(\pm i)$ is singular). Clearing $(1 + u^2)^N$ on complex-coefficient trig polynomials manufactures spurious roots—e.g., $\cos 2z + i\sin 2z = 0 \implies \frac{-(u - i)^2}{1 + u^2} = 0$ produces $u = i$ even though $e^{2iz} = 0$ has **no** solutions in $\mathbb{C}$.
3. **Avoidable degree doubling & bloat:** Pure cosine/sine equations (e.g., $\cos 4x + \cos 6x = 1$) drop to half the degree under Chebyshev substitution ($y = \cos 2x \implies T_2(y) + T_3(y) = 1$, degree 3 vs. degree 6 in $\tan x$). Complex-coefficient equations gain zero field reduction from $\tan(gx/2)$ while incurring $(1 + u^2)^N$ coefficient swell.

**Required `W5` 3-Way Exact Trig Dispatch:**
1. **Pure cosine, pure sine, or symmetric-parity commensurate trig polynomial:** Use **Chebyshev reduction** ($y = \cos(gx)$ or $y = \sin(gx)$) for half the algebraic degree.
2. **General real-coefficient commensurate trig polynomial (over $\mathbb{R}$ or $\mathbb{C}$):** Use **$u = \tan(gx/2)$** (staying strictly over $\mathbb{Q}$, cutting $\mathbb{Q}$-degree in half vs. $e^{igz}$). Always check poles $x = \frac{\pi + 2k\pi}{g}$ separately, and over $\mathbb{C}$ explicitly strip/reject $u = \pm i$ by dividing out $\gcd(P(u), u^2 + 1)$.
3. **Complex-coefficient or mixed-exponential trig polynomial:** Retain **$t = e^{igz}$** (filtering $t = 0$).

**Required `W5` Exact Checker Rule for $\arctan(\beta)$:**  
When `W5` emits $x = \arctan(\beta) + k\pi$ (for real or complex `RootOf` $\beta$), the independent checker **must** verify $\sin(m\arctan\beta)$ and $\cos(m\arctan\beta)$ **algebraically in $\mathbb{Q}(\beta)$** using the exact rational identities in $u = \tan x$. Do not route this through numerical complex logs $\frac{1}{2i}\ln\!\left(\frac{1 + i\beta}{1 - i\beta}\right)$ and forfeit exact verification.

---

### 2.3 Mandatory Pre-Wave Profiling & Wasm Limb Discipline

* **Do not defer all profiling to the post-`W5` gate.** Code-reading hypotheses frequently misidentify secondary bottlenecks (such as naive polynomial GCDs or redundant square-free passes).
* **Rule:** At the start of each wave that claims parked runs (`W2`, `W3`, `W4`, `W5`), run a short flamegraph + operation-counter profile on its claimed parked runs *before* modifying solver machinery. Record the measured breakdown in the wave entry log so fixes target verified hot spots.
* **Wasm $2.7\times$ ratio on `L430`:** This is expected hardware behavior (`wasm32` lacks a single $64 \times 64 \to 128$ widening multiply instruction, so 32-bit limbs naturally trail native 64-bit limbs by $\sim 2.5\text{–}3\times$ under bignum pressure). **Do not** spend time micro-optimizing Wasm bignum limbs; eliminating the degree-144 resultants and Liouville refinement via `W2` and `W5` resolves the cost algorithmically.

---

### 2.4 Cause 3 (`L1472`) & `W3` Unified `RootOf` / Witness Discipline

* **Same-field reduction + ball fast-path:** Confirm reduction of $x^7 - x$ in $\mathbb{Q}(\alpha)$ via one polynomial division by $\alpha$’s minimal polynomial (yielding $\pm 5$ directly instead of degree-49 resultants). Architect `W3`’s single `RootOf` engine on the **ball-arithmetic fast-path + exact $\mathbb{Q}(\alpha)$ fallback** pattern (per Johansson’s *Calcium*): decide signs/inequalities first in midpoint-radius ball arithmetic, invoking exact algebraic reduction only when the ball encloses $0$, and plan explicitly for multi-extension isolation when multiple `RootOf`s interact.
* **Witness certificate rule:** Replacing full-line checker re-proofs with solver-emitted witness certificates is approved **only** under the strict independent-verification rule—the checker must independently verify the compact algebraic/interval witness certificate and never trust solver status flags.

---

## 3. Approved Execution & Ownership Matrix

| Stage | Parked-Run Policy | Mandatory Actions & Acceptance Ownership |
| :--- | :--- | :--- |
| **`PORT4`** | Record any new slow runs once, then park | Byte-for-byte parity with frozen TypeScript referee; zero premature fixes. |
| **`PARITY1`** | Cite recorded match; **unpark Group C immediately upon completion** | Retire frozen TypeScript engine. Re-key parking strictly by WebAssembly timing; return all 7 Group C runs to ordinary regression lanes. |
| **`E` & `H`** | Remaining parked runs (Group A + Group B) stay parked | Native editor (`E`) and History (`H`) proceed without solver regressions on Group C. |
| **`W1`** | Enter remaining parked runs from recorded baselines | Grade Group A explicitly as `"gap"`; do not re-run parked slow cases in standard lanes. |
| **`W2`** | **Pre-wave profile `L430` ($\mathbb{C}$) first** | Exact zero test (replacing Liouville refinement) + number-field factoring. Claims `L430` over $\mathbb{C}$. |
| **`W3`** | **Pre-wave profile `L1472` first** | Unified `RootOf` with ball fast-path + $\mathbb{Q}(\alpha)$ reduction + independently checked witness certificates. Claims `L1472`. |
| **`W4`** | **Pre-wave profile Group A + `L430` ($\mathbb{R}$) + Group C first** | Ball arithmetic (`Arb`-style), composed sums, contour/Pellet complex roots, Interval Newton / Krawczyk / Hansen–Sengupta, quadratic decimal refinement, **Rolle/Descartes exponential-sum counting + higher-derivative tails + effective MRV dominance bounds**. Claims Group A (`L473`, `L474`, `L1008` as mandatory acceptance cases), complex runs, and Group C speedup. |
| **`W5`** | **Pre-wave profile `L430` ($\mathbb{R}$, $\mathbb{C}$) first** | **3-way exact trig dispatch** (Chebyshev / $u = \tan(gx/2)$ with poles & $u \ne \pm i$ / $e^{igz}$), exact $\mathbb{Q}(\beta)$ checker for $\arctan(\beta)$, full simplifier. Claims `L430` over $\mathbb{R}$ and $\mathbb{C}$. |
| **Post-`W5` Gate (before `U1`)** | Profile all remaining parked runs | Classify every leftover as *poor optimization*, *missing machinery*, or *broken logic*; fix leftovers, return fixed runs to ordinary lanes, assign named owners to any remaining gaps. |

---

## 4. Literature Baseline: Approved & Added

All 11 newly proposed references in your handoff are **approved** (with the Strzeboński 2008/2012 Schanuel-boundary note applied above). Add the following **8 references** to the master literature baseline, mapped directly to the four causes (all used as pure algorithmic blueprints for our in-house Rust code):

**Cause 1 — Effective Asymptotics & Schanuel-Free Zero Recognition (`W4`/`W5`):**
* J. van der Hoeven, *Transseries and Real Differential Algebra*, Springer LNM 1888, 2006 (algebraic foundation for effective asymptotic dominance and zero-free tails beyond raw MRV limits).
* D. Richardson, "How to recognize zero", *J. Symbolic Comput.* 24(6):627–645, 1997 (separating sound Schanuel-free zero recognition from the Schanuel boundary).

**Cause 2 — Complex Root Isolation & Multiprecision Scaling (`W2`/`W4`):**
* R. Imbach, V. Y. Pan, C. Yap, "Implementation of a Near-Optimal Complex Root Clustering Algorithm" (`Ccluster`), *ICMS 2018*, arXiv:1806.10584 (practical implementation companion to Becker–Sagraloff–Sharma–Yap 2018: Pellet filters, Graeffe iterations, ball-arithmetic root clustering).
* D. A. Bini, G. Fiorentino, "Design, analysis, and implementation of a multiprecision polynomial rootfinder", *Numer. Algorithms* 23(2–3):127–173, 2000 (companion to Bini–Robol 2014 for Aberth–Ehrlich stopping bounds and overflow scaling).

**Cause 3 — Unified `RootOf` & Multi-Extension Arithmetic (`W3`):**
* F. Johansson, "Calcium: computing in exact real and complex fields", arXiv:2011.01728, 2020 (blueprint for `W3`’s single `RootOf`: ball-arithmetic fast-path sign/equality tests falling back to exact $\mathbb{Q}(\alpha)$ reduction only when a ball contains $0$).
* A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in multiple extension fields", *ISSAC 2012* (prevents resultant blowup once multiple `RootOf` extensions interact).

**Cause 4 — Midpoint-Radius Ball Arithmetic & Real Root Isolation (`W4`):**
* F. Johansson, "Arb: efficient arbitrary-precision midpoint-radius interval arithmetic", *IEEE Trans. Comput.* 66(8):1281–1292, 2017 (core blueprint for `W4`’s midpoint-radius ball arithmetic, avoiding rational endpoint-interval bloat).
* A. Kobel, F. Rouillier, M. Sagraloff, "Computing Real Roots of Real Polynomials ... and now For Real!" (`ANewDsc`), *ISSAC 2016* (Descartes isolation paired with quadratic Newton steps and precision doubling, replacing plain rational bisection).

---

## 5. Immediate Action Items

1. Update the slow-runs plan and `W2–W5` wave specifications with the 4 locked decisions, the 4 mathematical/engineering corrections (two-layer Group A tail prover, 3-way trig dispatch + $\mathbb{Q}(\beta)$ checker, pre-wave profiling mandate, `Calcium`-style `RootOf` + independent witness verification), and the 8 added papers.
2. Do **not** implement any slow-run fixes yet—resume active execution on **`PORT4` $\to$ `PARITY1`** under the existing byte-for-byte parity rules, and unpark Group C immediately after `PARITY1` closes.