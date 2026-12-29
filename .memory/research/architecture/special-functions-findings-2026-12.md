# Special functions and definite integrals: findings from the discussion (December 2026)

This note holds what the owner and the Integration session discussed on 2026-12-27 and 2026-12-29. It is a discussion, not a study.
- **The owner's decisions** are in `.memory/decisions.md` (2026-12-29). §1 repeats them in short.
- **The shared crate in §5 is approved** (owner, 2026-12-29). Its contents, size and order in §5 are still proposals, for its own session's study. The handoff to that session: `docs/architecture/special-functions/special-functions-handoff.md`.
- **Sizes and gate counts are rough estimates,** made without a study.

**Provenance.**
- The owner's framework handoff of 2026-12-16 (13 frameworks in four tiers), kept by the owner outside the repository. §2 restates it in our own words, with the faults found in it.
- The repository, read at `18e12a5ed` (§4, §5).
- The literature named here is mostly known by title, abstract or excerpt. §7 lists what must be read in full. A live search of the newest work has not been done yet.

## 1. What the owner decided

- **Special functions and definite integrals will be supported.** They are capabilities, never a workspace.
- **They are built on frameworks,** not function by function.
- **Special functions are inputs as well as answers.**
- **Definite integration is part of Integration,** which is indefinite only for now.
- **Special functions get one shared crate** with a session of its own.
- **Equation's list of 300 functions is not the plan's basis** (`docs/architecture/equation/special-functions-priority.md`). It came before the search for frameworks and only counted functions.

## 2. The frameworks

### The four tiers of the handoff

| Tier | Frameworks |
| --- | --- |
| 1 | Named functions outside the holonomic class; pFq; Meijer G; holonomic functions with certified numerics |
| 2 | Differential elimination (Rosenfeld–Gröbner, Ritt–Wu); Fox H; Heun |
| 3 | Painlevé; Appell and Kampé de Fériet; motivic periods and symbol calculus |
| 4 | General D-modules and twisted cohomology; A-hypergeometric (GKZ); elliptic hypergeometric |

Its rules:
- build first what joins the frameworks: one representation, canonical parameters, and translation back to readable functions;
- choose between symbolic and numeric work by the structure of the function, with certified numbers;
- track domains and convergence conditions;
- keep everything beyond tier 2 as separate modules.

Faults found in it:
- **It files erf, the incomplete Γ and β and the elliptic integrals as non-holonomic. They are holonomic.** Johansson (arXiv 2611.38074, §2.1) lists erf, incomplete Γ, pFq and Bessel functions as holonomic, and Γ(x), ζ(x) and tan x as not.
- **Its coverage figures (85–99 %) have no source.** They are not used here.
- **It takes its numerics from outside libraries.** Ours come from `rezanova-numerics`.

### Two engines hold most of it

1. **Holonomic functions.** A function is kept as a linear differential equation with polynomial coefficients, plus starting values.
   - The class is closed under sums, products, derivatives, antiderivatives and algebraic substitution. It is not closed under division or general composition.
   - It contains pFq, Meijer G, Heun, Appell and GKZ functions, and Fox H when its weights are rational.
   - Creative telescoping, on the same Ore algebra, gives differential equations for definite integrals with a parameter, and recurrences for sums.
2. **Differential towers** (Risch, Bronstein, Raab), which Integration is building.
   - They hold what the first engine cannot: tan x, e^{eˣ}, √(1 + eˣ), quotients.
   - erf, Ei, Si, Li₂, the incomplete Γ and the elliptic integrals enter as further levels, each an antiderivative of something below it.

Around the two:
- **Naming:** Kovacic's algorithm, van Hoeij's factoring of operators and solutions of ₂F₁ type turn a differential equation back into Bessel, Legendre or other named functions.
- **Symbol calculus** for polylogarithms.
- **Differential elimination** for nonlinear systems. It can grow beyond any practical limit.
- **Proofs that no answer exists in a given list of functions:** the extensions of Liouville's theorem (Singer–Saunders–Caviness, Cherry, Baddoura, Raab).
- **Exact facts about values:** the theorems on E-functions (Siegel–Shidlovskii, Beukers), which are proved and do not need Schanuel's conjecture.
- **Certified values:** the numerical solution of linear differential equations with proved bounds (Mezzarobba), with bit-burst for high precision.

"Fox-Heun" in the discussion names two unrelated things: Fox's H-function (a contour integral) and Heun's functions (an equation with four singular points).

## 3. Special functions as inputs to Integration

| Input | How it is handled |
| --- | --- |
| erf, Ei, Si, Li₂, incomplete Γ, elliptic integrals | One more tower level |
| Bessel, Airy, Legendre, pFq | An exact holonomic answer; named when a name is found |
| Lambert W, ℘ | Case by case, by their own algebraic differential equations |
| Γ, ζ | Values and graphs; their integrals mostly as certified numbers, or "undecided" |

- **What Integration has:** `tower_admission.rs` already admits levels built as an antiderivative or as an exponential. The final decision (`tower_decision.rs`) takes only log and exp.
- **π:** a π typed by the user is already a symbolic constant (9A decision 16). erf brings √π by itself, and |sin x| needs ⌊x/π⌋, so decision 6 ("no π for branch constants") is looked at again when these are planned.
- **Definite integrals need a layer of their own inside Integration:** convergence, singular points on the path, boundary terms and branch crossings. An antiderivative alone does not give the answer.

## 4. What the repository has today

- **Reading:** `rezanova-input` reads 20 special functions: erf, erfc, the polylogarithm, Γ, ζ, pFq, Lambert W, Bessel J, Y, I and K, Legendre P, Hermite, Laguerre, elliptic K and E, Chebyshev T and U, Airy Ai and Bi. It also reads harmonic and Bernoulli numbers (`src/bind/registry.rs`).
- **Computing:** Equation computes with Lambert W only. New Integration refuses special functions. Graphing has none.
- **Plans that touch this:**
  - Equation's roadmap has its own special-function stages (S1–S9), a holonomic layer and a core pFq layer. None is built. The crate's session settles this with Equation's and the owner; nothing in Equation's documents changes before that.
  - The numerics roadmap names "Gamma and similar functions" under "Later".

## 5. The shared crate

### The owner's terms

- **It uses what `rezanova-bigint`, `rezanova-numerics` and `rezanova-primes` have or plan,** and never duplicates them.
- **Its size is no obstacle,** even 300,000 lines, as long as it is powerful, accurate, efficient and honest: "undecided" where a case is impossible.
- **It does not take Integration's code.** It writes its own algebra. What workspaces have in common is shared later, because they change quickly now, and sharing now is risky and would hinder them.
- **Each workspace takes what it needs** and tunes it for itself.

### What would be where (proposed)

| In the crate | In each workspace |
| --- | --- |
| Definitions: equation, starting values, singular points, branch cuts | Integration: deciding integrals, telescoping for them, proofs that no answer exists, definite integrals |
| Operations on holonomic functions and conversions between frameworks | Equation: solving and inverting |
| Certified values, on `rezanova-numerics` | Graphing: fast sampling |
| Its own algebra (Integration's equivalent is about 11,000 code lines) | Notebook: display |

What it takes from the three shared crates:
- **bigint:** integers, gcd, modular arithmetic.
- **numerics:** balls (built); ball polynomials (N3–N4); √, π, e, exp, log, sin, cos, atan (N6); complex balls (N7); fast versions (N8); the other elementary functions (N9). Γ is requested there.
- **primes:** primality to 128 bits (built); factoring (P3–P4); modular roots (P7); factorials, binomials and Bernoulli numbers (P10).
- **In nobody's plan, so in this crate:** certified values of the solution of a differential equation.

What serving every workspace adds: sums and recurrences; inverse functions such as quantiles, mostly not holonomic; functions outside both engines (Γ, ζ).

### Who gains

- **Most:** Integration, and Statistics when it is rebuilt (distributions, their inverses).
- **Much:** Equation (differential equations) and Graphing (certified values can be graphed like any other).
- **Less:** Notebook, and Geometry if it comes (arc lengths, areas).

### Size and order (estimates)

- **Core:** 40,000–60,000 code lines. **Serving everyone:** 80,000–150,000. Both are loose guesses.
- For scale, code lines outside tests at `18e12a5ed`: bigint 7,500, numerics 2,100, primes 5,800, graph 9,200, equation 78,900, integration 95,300.
- **Order:**
  1. the holonomic core in one variable;
  2. certified values, with numerics N6 and N7;
  3. Meijer G, Heun and naming;
  4. several variables and GKZ, when definite integrals with parameters need them.
- It does not depend on 9B, and 9B does not depend on it.
- **Proof policy, suggested:** the certificate checkers and the error bounds are machine-checked, and the search code is not trusted. The owner chooses, in the study.

### Limits, stated honestly

- **Equality can be undecided.** Two holonomic functions with exact starting values are compared exactly, but the starting values may be constants, such as values of Γ or ζ, whose equality nobody can prove.
- **Several variables can grow beyond any practical limit.** Such a stop is reported as a resource stop, never as an answer.
- **Fox H with irrational weights stays outside** the holonomic engine.

## 6. Integration's road after 9A, with estimates

The gate counts are in the roadmap (`docs/architecture/calculus/integration-reconstruction-roadmap.md`, "Rough size of the road after 9A"). What the user would then see for an indefinite integral of elementary functions:
- an antiderivative, checked by differentiation;
- or "not elementary", with a certificate that can be replayed;
- or "undecided", with the reason named: independence that only Schanuel's conjecture would give, a part the research step cannot close, or a zero or sign question that nobody can decide.

A resource stop is reported separately and is never a verdict. We do not claim to be first or most complete before the field is read in full.

New leads for the research step (the logarithmic part of 9C):
- **Heights:** the certified-numerics crate makes proved Néron–Tate heights possible (van Bommel, Holmes and Müller, arXiv 1809.06791). They may close the case where a relation falls in the constant part of the Jacobian, which is "undecided" in today's plan.
- **Linear systems over fields such as Q(x)(eˣ)** (Barkatou and Raab, ISSAC 2012): the solver that a negative verdict over such a field needs.

## 7. To read in full before planning

- Johansson, arXiv 2611.38074 (only §2.1 was used here).
- arXiv 2605.04978; CertiRisch (Lean 4); arXiv 2510.26248; Blake, arXiv 2609.25616 (seen only in excerpts).
- van Bommel–Holmes–Müller and Barkatou–Raab, above.
- The Liouville-type theorems, the E-function theorems and the certified evaluation papers named in §2.
- **Still to be searched live:** the newest work on holonomic integration and creative telescoping, and on integration in terms of special functions.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
- The owner, Ahmed Faisal Alnasser, set the direction, the terms of §5 and the decisions of §1.
