# Integration stage 9A: mixed towers

**Status (2026-12-23):** plan approved by the owner; C0 (these records) built on `claude/integration-9a` from `main`
`33591108d`. The outside review is out (§7); G0 starts once its answers are checked. No engine code yet. Dossier:
`.memory/sessions/2026-12/2026-12-23/2026-12-23__integration-9a/`. Papers and reading notes (`literature-notes.md`)
stay in the branch's git-ignored `.task_tmp/integration-9a/`.

## 1. What 9A is

Stage 9 decides integrals that mix algebraic functions (√, roots of polynomials) with eˣ and log, such as e^{√x} or
√(1 + eˣ). 9A builds the fields those integrands live in and carries symbolic constants through the existing layers.
9B (e^/log over an algebraic base), the research step, 9C (algebraic over an e^/log base) and 9D (both orders)
integrate in them.

Today Rust has towers of e^/log over Q(x) (PORT2–3) and towers of algebraic levels over Q(x) with complete algebraic
decisions (PORT4). Neither may sit on the other, and every constant is rational or algebraic.

## 2. Owner decisions

2026-12-15:
1. **Transcendental constants (e³ from e^{x+3} beside eˣ, log 2 from log(2x) beside log x): full support in 9A**, as
   named symbols, through every layer (rational, exponential and logarithmic towers, algebraic curves).
2. **Constants of a mixed tower by the algebraic route:** they are the tower's elements algebraic over its constant
   base (Bronstein, *Symbolic Integration I*, Corollary 3.3.1), found by specialization, PORT4's constant field and
   lifting, completeness by equal degrees. The roadmap's route (orders, then the kernel of D by Barkatou's solver) is
   replaced; the roadmap row is reworded.
3. **The builder is in 9A:** integrand expression → certified mixed tower. The page refuses mixed integrals until
   9B/9C.
4. **An outside review of this plan before building**, its points checked against the literature and recorded.

2026-12-16:
5. **Assumed independence blocks only "not elementary".** An antiderivative found over constants assumed independent
   stays correct if they are dependent (Bronstein 1990, p. 171, citing Davenport 1981); it is returned, verified by
   differentiation, with every denominator built from those constants stated as a nonzero condition. "Not elementary"
   needs proved independence, otherwise "undecided" with the constants named.
6. **Branch constants are fixed by a stated region.** log(x²) − 2·log x is 2πi times an unwinding number (Corless,
   Jeffrey, Watt, Bradford, Davenport); the engine's local-branch practice states the region where it is 0 (x > 0) as
   a condition. No π symbol.
7. **Reduced towers** (Cherry 1985, Appendix, Theorem A.1): the builder rewrites fractional powers of logarithms as
   radicals, e^{½·log x + x} → √x·eˣ. This does not bring special functions in: answers in Ei, erf or elliptic
   integrals stay outside New Integration (owner, 2026-10-12, a separate future workspace). Reduced towers give
   readable answers, one canonical tower per integrand, and keep that future work possible without rebuilding towers.
   Side effect, stated: an integrand like e^{½·log x + x} becomes mixed (√x below eˣ), so its decision waits for 9B;
   nothing users see changes, since the app does not adopt logarithmic towers yet and 9B–9D come before wiring.
8. **12 gates, three pull requests:** G1–G5 (the towers), G6–G10 (the layers over symbolic constants), G11 (the
   finale).

2026-12-23:
9. **The plan is approved,** and C0 is done while the outside review is out.

## 3. The mathematics it rests on (sources read; details in `literature-notes.md`)

- **The structure theorem with algebraic levels.** Bronstein's book, Theorem 9.3.1 (Risch 1979) and Corollary 9.3.1
  with the algorithm on p. 285: in an elementary extension of C(x) (algebraic generators allowed) with constants C, a
  new log a or e^b is a monomial exactly when a rational linear system has no solution; a solution gives the
  dependency and the constant it introduces (Example 5.2.1: log(2x² + 2x) = log 2 + log x + log(x + 1)). Hebisch
  2018 (Lemma 12) states it for any l-closed field: algebraic levels add nothing to the span W. Blake 2026 (Part III,
  p. 6) found 7 false "not elementary" certificates without it. Theorem 9.4.1 is Rothstein–Caviness.
- **Constants.** Corollary 3.3.1 (constants of an algebraic extension = algebraic closure of the old constants) and
  monomials keep constants, so a tower's constants are its elements algebraic over its constant base. Chèze–Lecerf
  2007: the same field is the field of definition of the absolute factors.
- **Regular extensions** (Bronstein 1990, p. 128): each algebraic level needs the algebraic closure of the field
  below in it (y² = x over Q(x)(eˣ) lives over Q(x)(√x)); 9B–9D assume it.
- **Blake does not check the constants** (Part II, (T4) "out of scope"): 9A does, with a certificate.
- **Independence that can be proved:** e^{α₁}, …, e^{α_k} for algebraic αᵢ linearly independent over Q
  (Lindemann–Weierstrass); one logarithm of an algebraic number, π included (Hermite–Lindemann); π with e^{π√d}
  (Nesterenko 1996). Two independent logarithms, or eᵅ with a logarithm, are open (Schanuel's conjecture). Completed
  from the newest literature in G0.

## 4. The gates (build order; each reported before its commit)

| Gate | Content | Exit evidence |
| --- | --- | --- |
| C0 (built) | Records: 9A planned (spec, roadmap row reworded, decisions 1–9, journal, current state, dossier); INTEGRATION-TS-REMOVAL (#119) and DEAD-CODE-REMOVAL1 (#142) closed; the 2026-12-20 answer lifecycle in the roadmap. | Memory check green. |
| G0 | Study, read-only: where each Rust layer assumes constants in Q or a number field and what it needs over Q(c₁, …); the fixture corpus checked exactly (scratch); the constants method over Q(c₁, …) settled; the independence table; the outside review validated. | G0 report; the gate list confirmed or changed (recorded the same day). |
| G1 | Symbolic constants: Q(c₁, …, c_k) and its algebraic extensions as one exact field type; each symbol's source (e^α, log β) and independence certificate or "assumed"; relations found and normalized (e⁶ = (e³)², log 4 = 2·log 2, e^{3/2}). | Field laws, relation normal forms, certificates replayed. |
| G2 | The mixed field: levels of any kind in any order over Q(x), coefficients in G1's field; arithmetic, the derivation (implicit for algebraic levels) checked by dual numbers; embeddings; algebraic levels proved irreducible and separable over their actual parent. | Laws, derivation checks, irreducibility certificates. |
| G3 | Constants of a mixed tower (the algebraic route) and each algebraic level's regular extension (the algebraic closure of the field below in it). | P4 finds √2; y² = x over Q(x)(eˣ) adds no constant and lives over Q(x)(√x); certificates replayed. |
| G4 | e^/log admission by the structure theorem: W kept along the tower; the rational-coefficient system with number-field and symbolic constants; a dependent level's invariant (replacement, refined generator θ = θ′ᵈ, or a new constant symbol); branch constants fixed by region. | Every admission replayed with producers refused; dependent cases give their invariants. |
| G5 | The builder: expression → reduced, certified mixed tower (structure theorem before each new e^/log; fractional refinement; radicals of exponentials absorbed, Blake II Lemma 3.2; Cherry's reducedness; irreducibility over the actual parent); the integrand as an element. | Blake's dependent cases, the review's P1–P9 and N1–N8 built; first pull request. |
| G6 | The rational and exponential layers (PORT1–2) over symbolic constants. | Frozen vectors unchanged; new constant cases. |
| G7 | The logarithmic and exponential towers (PORT3) over symbolic constants: each descent to Q classified (rational unknowns stay over Q, constant unknowns over Q(c₁, …)). | Same. |
| G8 | Number fields over symbolic constants (GCD, norms, factoring, splitting and rupture fields over Q(c₁, …)(α)). | Same, with exact checks. |
| G9 | Algebraic curves over symbolic constants: integral bases, constants, places, divisors, Riemann–Roch, Hermite reduction, residues. | Same; `records-alg.jsonl` unchanged. |
| G10 | Torsion and non-torsion over symbolic constants: specialize the constants at a good rational point and reuse PORT4's proofs there (torsion injects under good specialization; non-torsion there proves non-torsion); torsion witnesses by Riemann–Roch over Q(c₁, …); the decision. | Same; second pull request. |
| G11 | The finale: the corpus end to end (towers built and certified; integrals the existing layers decide, decided over symbolic constants); proof formats and replay; 9A's frozen vectors and canonical records; both WebAssembly builds. | Third pull request. |

## 5. Why these gates

- **One certified object per gate.** Each gate ends with something that has its own checker and proof replay: a
  field, a constant field, an admission, a builder, one layer over symbolic constants. Gates are reported before
  their commits, and a reportable unit has to be checkable on its own.
- **Strict dependency order.** G1 before G2: every coefficient lives in the constant field, so the mixed field is
  built on symbolic constants once instead of being rebuilt on them later. G3 before G4: Theorem 9.3.1 assumes the
  constants of the tower so far are known. G4 before G5: the builder composes admissions. G6–G10 follow the
  layers' own dependencies: only the algebraic layer uses number fields (G8 before G9), and torsion comes last
  because it needs curves and reuses PORT4 at a specialization.
- **Size.** The layers that must work over symbolic constants hold about 55,000 code lines (rational 2.1k,
  exponential 2.4k, towers 8.8k, number fields 5.0k, algebraic curves 27.2k, finite fields and reduction 6.3k). My
  first list put them in three gates; one gate per slice keeps each review bounded and lets each slice's frozen
  vectors prove nothing changed. G9 is still the largest; if G0 shows it must split, the split is recorded the same
  day.
- **Not more.** The tower gates are each one object whose parts are only testable together (arithmetic and
  derivation in G2; the system and its invariants in G4).
- **G0 can change the list.** The constants method over Q(c₁, …) and the review's findings are settled there.

## 6. Delivery and verification

- Three pull requests (G1–G5, G6–G10, G11), opened when you say. Each gate committed once verified and reported.
- Rust only: the touched modules' tests and their dependents; new vectors from exact computations; every certificate
  replayed with producers refused; the frozen vectors and canonical records unchanged; clippy, fmt, file sizes,
  license headers, the memory check; planted faults and the full check list once on the final code; WebAssembly
  parity where exported.

## 7. Before G0

The outside review: a self-contained handoff (claims M1–M8, seven questions, the gate list, the literature status) goes
to an outside reviewer through the owner. Each answer is checked against the literature and recorded, with what is
adopted, refined or dropped, before G0 starts.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: claude / claude-opus-5-5 / opus-5.5 (the research and the plan, 2026-12-15 and 2026-12-16)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
