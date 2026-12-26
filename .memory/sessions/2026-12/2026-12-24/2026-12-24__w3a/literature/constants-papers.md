# The two papers the owner brought for Task 4 (constants beside letters)

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Read on 2026-12-25 from the owner's copies (not kept in the repository). They are items 1 and 2 of `constants.md`'s "Could not access" list; its statements marked [secondary] about them can now be read as [read].

## McCallum and Weispfenning, "Deciding polynomial-transcendental problems", J. Symbolic Comput. 47 (2012) 16–31

- **Definition 2 (Anai–Weispfenning):** a function is *strongly transcendental* with exceptional point ω when, away from ω, x and f(x) are never both algebraic. By Lindemann's theorem (their Theorem 1), exp, ln, sin, cos, tan, arcsin, arccos and arctan are, with exceptional point 0 or 1.
- **Proposition 15:** for h ∈ Z[x, y] primitive and of positive degree in y, and α ≠ ω algebraic, h(α, trans(α)) ≠ 0. For Task 4 this is the fact that makes one constant safe: e = exp(1), π = 4·arctan(1) and ln 2 are values of such functions at algebraic points, so a nonzero polynomial in one of them never vanishes, and narrowing its interval always ends. No conjecture is used; the paper says so in its introduction and in §6.
- **§3.3 (sample points):** the sign of a polynomial at a transcendental sample is found by refining an isolating interval until it holds no zero (Theorem 7: two coprime polynomials have no common transcendental zero except ω). This is the design's "a box narrowed until no projection polynomial vanishes on it".
- **Scope:** one transcendental function, applied only to the outermost variable. "Further extension to problems with several exponential variables … appears difficult while Schanuel's conjecture remains unresolved" (introduction). The design's stop at the work limit for two constants matches this.

## Strzeboński, "Cylindrical decomposition for systems transcendental in the first variable", J. Symbolic Comput. 46 (2011) 1284–1290

- **Algorithm 1 (CTD1):** replace each transcendental function of the first variable by a new variable tᵢ, decompose with t₁ … t_m after x, then put the functions back. Step (8): a condition on tₖ alone against a root of a polynomial in x and the earlier t's has one truth value on each cell of x, so it is replaced by that truth value. For constants this is the design's "factors that hold only constants have a known sign and leave the conditions" (A·π > 0 becomes A > 0).
- **Zero tests:** "the zero testing algorithm for elementary constants relies on Schanuel's conjecture for proof of termination" (§1, after Definition 1). The design never assumes it: with two or more constants a possible zero stops the run at the work limit with its reason.
- **Order:** the transcendental quantities come first in the variable order, as the design puts constants outermost.

## What changes in Task 4

Nothing in the design. Two points for the build, both already in the design: the constants are the outermost letters, and a condition on the constants alone is decided and dropped, never written.
