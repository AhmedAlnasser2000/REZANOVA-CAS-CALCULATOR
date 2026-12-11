# W2b: evaluation of Gemini's outside review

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

Date: 2026-12-11. Input: Gemini's review of `docs/architecture/equation/w2b-number-fields-handoff.md` (`gemini-review.md` in this folder).

**How each point was checked:**
- **The mathematics** by hand.
- **The engineering claims** against W2a's code (`core/algebra/van_hoeij.rs`).
- **The sources:** the three the user brought were read (§5): Belabas 2004 and BHKS 2009 as text, Encarnación 1995 page by page (a scan). Claims resting on any other source are marked **source not yet read**.

**Verdict:**
- **The first correction is a real soundness bug** in the handoff's draft of Belabas's method, and its fix is sound.
- **The second is a speed matter, not a soundness one.** It is adopted.
- **Most answers are adopted.** Four items went to the user, who decided them on 2026-12-11 (§4).
- **Seven claims are corrected** (§3): two by hand, five from the sources.

## 1. The corrections

| # | Claim | Checked | Outcome |
|---|---|---|---|
| C1 | On ℤ[θ′] ≠ O_K, a true factor's CLDs lie in O_K but not always in ℤ[θ′]. Their nearest lattice vector in ℤ[θ′] coordinates is then not short, so the cut can drop a true factor. The fix: multiply every CLD, and every rebuilt factor, by M′(r_a) mod p^a, because M′(θ′)·O_K ⊆ ℤ[θ′] | **Correct, a soundness bug.** Euler's lemma: the trace dual of ℤ[θ′] is M′(θ′)⁻¹ℤ[θ′]. Integral elements have integral traces, so O_K ⊆ O_K^∨ ⊆ M′(θ′)⁻¹ℤ[θ′]. The counterexample checks out: in ℚ(√5) with θ′ = √5, f = y² − y − 1 has the factor y − (1 + √5)/2, and the constant CLD is (√5 − 1)/2 ∉ ℤ[√5]. Times M′(√5) = 2√5 it is 5 − √5. The cut's proof needs every true vector within the bound, so without the multiplier a single part can survive, divide f trivially, and declare f irreducible. **Non-monic f is covered too:** for f ∈ O_K[y] with a root α, the coefficients of f/(y − α) are algebraic integers, so the CLDs of the monic true factors lie in O_K. **For the rebuild,** lc(f)·g ∈ O_K[y] for every monic factor g, by Gauss's lemma for content ideals over a Dedekind domain. So the multiplier M′(r_a)·lc(f)(r_a) is right. It is a unit mod p, because M′(r) ≢ 0 mod p. | **Adopt.** Both the multiplier and its rebuild form. |
| C2 | Stacking raw CLD blocks grows the lattice to r + s·d columns with entries of size p^a. Instead, feed one or two CLDs at a time into a lattice of dimension k + s·d, cut, project the kept vectors back to ℤ^r, and window the columns through B⁻¹ at about 24–32 bits | **Sound, and a speed matter, not soundness.** **Windowing** is the generalization of W2a's column scaling (`scale_down` by 2^t). A = p^a·B⁻¹ is an integer matrix, since det B = ±p^a. The true vector's window coordinate u is at most 2^w·B_coord·Σⱼ\|A_{j,u}\|/p^a plus r/2 for rounding, which is the review's E_u. **Projection** is new relative to W2a, which keeps every fed column. It is sound: after the cut, every true vector is an integer combination of the kept vectors, so its 0/1 part lies in the ℤ-span of their projections. The span must be re-based (by HNF or LLL), because the projections can be dependent. **Read (§5):** "CML" is not Belabas's term. The projection is his Strategy A (Hanrot and Zimmermann's idea) and BHKS's Proposition 5.2; Belabas found Strategy B, decreasing p-adic precision, by far the most efficient. | **Adopt** windowing and projection. Whether projection also pays over ℤ is measured, never assumed. |
| C3 | Rename the integral minimal polynomial μ′ to M, so it never collides with the derivative M′ | Notation only. | **Adopt.** |

## 2. Answers Q1–Q10

| Q | Answer | Checked | Outcome |
|---|---|---|---|
| Q1 | **Shifts:** at most C(d,2)·n² bad s. **Square-freeness:** a square-free reduction mod one prime p ∤ lc(N) proves N square-free, so bad shifts can be filtered mod p before N is built. **The norm:** a multimodular resultant. **lc(f):** make f monic over K, then clear one rational denominator c₀ | **The bound is correct:** a collision σᵢ(α_a) + sσᵢ(θ) = σⱼ(α_b) + sσⱼ(θ) with i ≠ j fixes s, since σᵢθ ≠ σⱼθ. Roots of one conjugate never collide, because f is square-free. **The modular test is a valid one-way proof:** a square factor over ℚ would reduce to one mod p when p ∤ lc. So the first s whose norm mod p is square-free, at full degree, is certified good. The choice of s never changes the factors. The resultant by evaluation over ℚ against a multimodular one is a speed matter. Collins 1971 (J. ACM 18): **source not yet read**. **Monic over K is sound,** but inverting lc(f) in K can enlarge coefficients; measured. | **Adopt** the bound, the modular certificate and the monic normalization. The multimodular resultant is deferred unless measured (decision 16). |
| Q2 | The incremental construction is sound; the gcd is linear exactly when cⱼ is primitive; at most C(D,2)·d(d − 1) bad cⱼ. Factor mⱼ over K_{j−1} first (a tower). A polredbest-like reduction of M by LLL | **The direction used is proven:** a linear gcd gives γⱼ ∈ ℚ(θⱼ), and then θⱼ₋₁ = θⱼ − cⱼγⱼ, so θⱼ is primitive. The review's converse (primitive implies linear) is not proven by its argument: a collision with a pair of conjugates that is not an embedding of the field is not excluded. It is not needed, since a non-linear gcd only moves to the next cⱼ. **A sharper bound:** with θⱼ₋₁ and γⱼ fixed, each bad cⱼ comes from θ^(a) + cγ′ = θⱼ₋₁ + cγⱼ with γ′ ≠ γⱼ, so there are at most (D − 1)(d − 1). **The tower is right:** when mⱼ has a linear factor over K_{j−1} vanishing at γⱼ, γⱼ is already in the field. Otherwise the char polynomial of θⱼ has the true degree D·e and, when square-free, is θⱼ's minimal polynomial with no factoring over ℚ. The reduction: Cohen–Diaz y Diaz 1991 (JTNB 3): **source not yet read**. It is a speed matter only. | **Adopt the tower** (decision 14). **Defer the reduction** unless measured (decision 16). |
| Q3 | **Degree-one primes,** several sampled, with Musser's degree sets intersected. p ∤ disc(M) tested as gcd(M, M′) = 1 mod p. Lifting through r_a and W2a's `hensel_lift_exponent` is sound. **An exact CLD coordinate bound** B_coord = d·n·‖M‖₁·B₁(f, M). **The lattice:** an ℓ²-reduced basis B of 𝔭^a, windowing, cut bound E_u, a ≈ d·log_p(2B_coord). **The rebuild:** Babai rounding against B, with a threshold on a beyond which it provably recovers | **All checked.** **Degree sets:** a factorization over K reduces to one of the same degrees mod every good 𝔭. M′(r) ≢ 0 mod p already makes 𝔭 = (p, θ′ − r) regular: M splits off (x − r̂) over ℤ_p, so ℤ_p[θ′] ≅ ℤ_p × ℤ_p[x]/(M₁). **The bound:** by Lagrange interpolation, β = M′(θ′)·α has power-basis polynomial Σₛ σₛ(α)·M(z)/(z − σₛθ′); the M′(σₛθ′) cancel. Each coefficient of M(z)/(z − ρ) is at most ‖M‖₁, by W2a's argument, and \|σₛ(α)\| ≤ n·‖f^σₛ‖₁. So \|bⱼ\| ≤ n·‖M‖₁·Σₛ‖f^σₛ‖₁ ≤ d·n·‖M‖₁·B₁. **Recovery:** if \|β·B⁻¹\|∞ < ½ then β is the unique rounding. The density "≥ 1/d!" is a valid lower bound by Chebotarev. **Read (§5):** Belabas uses traces with a rational denominator and |·|₂ for the reduction of 𝔭^a; his density bound is sharper (> 1/d). | **Adopt.** The rebuild is tried early as in W2a; a failed early rebuild never proves anything (Q8.5). |
| Q4 | Use M′(θ′), not disc(M), as the denominator multiplier. A rational alternative, d₀ = den(M′(θ′)⁻¹), divides disc(M). No partial maximal order | **Correct.** d₀/M′(θ′) ∈ ℤ[θ′], so d₀·O_K ⊆ ℤ[θ′]. disc(M) = ±N(M′(θ′)), so d₀ \| disc(M). N(M′(θ′)) = ±disc(M), against N(disc) = disc^d for the rational multiplier. The 5–20× cost figure is unverified. | **Adopt** M′(θ′). No maximal order in W2b. |
| Q5 | Trager with W2a's van Hoeij on the norm wins for d ≤ 4 and modest n; Belabas wins for d ≥ 5 or large n·d. Keep both behind a measured crossover | **Plausible:** N has degree n·d and often about d times f's modular factor count. **Contradicted by Belabas 2004** (§3 item 3): he expects Trager to be faster when deg f is small against d, and uses it when 3·deg f < d. BHKS has no number-field measurements. Encarnación 1997: **source not yet read**. | **Measure,** as decided (decision 11). The crossover, if any, is set by the measurement. |
| Q6 | N(g) is a power of one irreducible polynomial over ℚ. Route (a) for small norms, route (b) when f splits into small factors. Three shortcuts: g over ℚ; linear g; stop once deg g roots are found | **Correct.** All conjugates of g share one minimal polynomial over ℚ. **The shortcuts are sound:** an irreducible g ∈ ℚ[y] has N(g) = g^d; a linear g's root is α(θ) itself; g \| h in K[y] with h square-free, so exactly deg g roots of h are g's. | **Adopt** all three. The exact-count stop also applies to today's one-generator code and changes recorded work (decision 17). |
| Q7 | A stress set: ℚ(√5) and its golden-ratio factors; Dedekind's non-monogenic cubic; z⁴ − 100z² + 1 factored over its own field; Swinnerton-Dyer polynomials over ℚ(√2), ℚ(√2, √3), ℚ(√2, √3, √5); cyclotomics over subfields (Φ₃₀, Φ₆₀, Φ₁₀₅ over ℚ(ζ₃), ℚ(ζ₅), ℚ(cos 2π/7)); (y² − √2)(y² + √2), whose norm (y⁴ − 2)² forces s ≠ 0; Mignotte-like polynomials; x⁸ − 2 over ℚ(√2, i); a non-monic unbalanced product over ℚ(∛2) | **Mostly correct by construction:** z⁴ − 100z² + 1 has roots ±θ and ±1/θ, with 1/θ = 100θ − θ³; x⁸ − 2 = (x⁴ − √2)(x⁴ + √2) over ℚ(ζ₈), each factor irreducible; Φ₁₀₅ splits into three factors of degree 16 over ℚ(cos 2π/7). **One claim is wrong** (§3). The Mignotte-like and unbalanced cases have no factorization known by construction, so they serve as cross-checks between the methods only. **Read (§5):** Belabas's own cases are Φₙ(X + Y) over six small fields, (X − α)(X + α) over ℚ(2^(1/32)), S₇ and S₈ over the fields of S₄ and S₃, and (S₇S₈)(X + Y) over fields of degree 1 to 50. BHKS has none for number fields. | **Adopt,** with the corrected denominator case (§3). |
| Q8 | Pitfalls: index primes (C1); lc(f)(r) ≢ 0 mod p; a defining polynomial with large coefficients; a slow gcd in K[y]; early rebuilds are not proofs | **Correct.** | **Adopt** the checks. The modular gcd is measured first (decision 15). |
| Q9 | With projection and windowing, W2a's exact LLL fits. Lazy lifting; a cache keyed by the field and the monic f | **Consistent with W2a's code.** | **Adopt.** |
| Q10 | A checklist: M′(θ′) in the CLDs and the rebuild; lc(f)(r_a) in the rebuild; a modular gcd; the shift filter mod p. References: DOIs added for Trager 1976, Belabas 2004, BHKS 2009 | **Correct;** the DOIs are taken as given until the papers are read. | **Adopt.** |

The review's §2, "superior machinery":
- **A modular gcd in K[y]** (Langemyr–McCallum 1989; Encarnación 1995): measured first (decision 15).
- **Composed sums** (Bostan–Flajolet–Salvy–Schost 2006): stay W4's, as planned.
- **Van Hoeij–Pal's linear-factor path** (JTNB 2012): W2a's singleton sweep, carried over K, already finds a factor that is a single modular factor. A generator already in the field is that case.
- **A polredbest-like reduction:** deferred unless measured (decision 16).

## 3. Corrections to the review

1. **Dedekind's cubic is not a denominator test as stated.** For M(z) = z³ − z² − 2z − 8, M(y) = (y − θ)(y² + (θ − 1)y + (θ² − θ − 2)) over K. Synthetic division by a monic linear factor keeps the quotient in ℤ[θ][y], so neither factor has a denominator. The field is still a useful non-monogenic case (2 divides the index of every generator). The denominator case there is the minimal polynomial of an integral element outside ℤ[θ], such as (θ + θ²)/2, which is integral in this field; it is checked by the test itself.
2. **"The gcd is linear exactly when cⱼ is primitive"** is proven in one direction only (Q2). The direction the design relies on is proven.
3. **Which method wins where (Q5) is reversed.** Gemini: Belabas's method wins for d ≥ 5. Belabas 2004 §3.7: "When deg(P) is small compared to d, Trager's algorithm is expected to be faster than relative methods", because reconstruction modulo 𝔭^a dominates at large d. His implementation uses Trager when 3·deg P < [K:ℚ] (§3.11.1). His relative method wins on Φₙ(X + Y) over small fields, by 4 to 50 times.
4. **M′(θ′) is attributed to Weinberger–Rothschild, Belabas 2004 and BHKS 2009.** It appears in neither paper that was read; a search of both texts finds it nowhere. Belabas multiplies by a rational multiple f of the index: the largest f₀ with f₀² | disc(h), or disc(h) itself. Encarnación 1995 (Theorem 3.2) gives (1/(f·d))ℤ[α] for monic divisors, with f = res(M, lc(F)) and d² | disc(M), even when α is not integral. The multiplier stands on Euler's lemma, proven here (C1). Its norm is \|disc(M)\|, against d^d for a rational multiplier.
5. **"CML"** is not Belabas's term (C2).
6. **The density of degree-one primes:** Gemini's ≥ 1/d! holds but is weak. Belabas (Remark 3.5, after Neukirch): more than 1/d, with equality exactly when K/ℚ is Galois.
7. **"Belabas uses T₂"** for the reduction of 𝔭^a is wrong. He uses |·|₂ in coordinates so that an integral LLL applies (Remark 3.13, after Fieker–Friedrichs), as Gemini itself recommends; T₂ only enters his bounds.

## 4. Decided by the user (2026-12-11)

| # | Question | Decision |
|---|---|---|
| 14 | The primitive element: a tower or one flat resultant | **Tower** (user: "Tower (Recommended)"): mⱼ is factored over K_{j−1} by W2b's own factoring; a generator already in the field costs nothing |
| 15 | A modular gcd in K[y] | **Measure first** (user: "Measure first (Recommended)"): plain Euclid in K[y], profiled; a modular gcd only if the gcd dominates, with the user's approval then |
| 16 | The reduction of M, a multimodular resultant, composed sums | **Deferred unless measured** (user: "Defer unless measured (Recommended)"); composed sums stay W4's |
| 17 | Stopping a root search once deg g roots are proven | **Adopt, re-pin later** (user: "Adopt, re-pin later (Recommended)"): also on today's one-generator path; outputs byte for byte, the changed work pins listed for approval |

## 5. What the sources say (read 2026-12-11)

Copies stay outside the repository (copyright); only these notes are kept.

**K. Belabas, A relative van Hoeij algorithm over number fields, *J. Symbolic Comput.* 37 (2004) 641–668:**
- **Setting (§3.1–3.2):** K = ℚ(α) with α an algebraic integer (h monic), an order O ⊇ ℤ[α] with a basis (ωᵢ), and a rational denominator f with O_K ⊆ (1/f)·O. P is made monic with coefficients in ℤ[α] by a change of variables. No integral basis is required.
- **Trager, in his words (§3.2):** each ℚ-factor G of the shifted norm gives one K-factor, gcd(G(X + λY), P). The bottleneck is the recombination when factoring the norm. Van Hoeij's method suits norms, which often have many modular factors.
- **Bounds (§3.3):**
  - Lemma 3.1: monic divisors of a monic P ∈ O_K[X] lie in O_K[X], by contents.
  - Lemma 3.2: the Newton sums are in O_K and bounded through root bounds.
  - Lemma 3.3: the coordinate norm is at most C_T2·T₂, with C_T2 = ‖M⁻¹V⁻¹‖₂, using certified roots of h.
- **Primes (§3.4):**
  - 𝔭 ∤ disc(h), with P mod 𝔭 square-free; several are tried.
  - A degree-one prime is best for lifting and the Newton sums; a larger residue degree makes reconstruction easier.
- **Reconstruction (§3.5–3.6):** y = x − M⌊M⁻¹x⌉ is the unique representative with \|y\| < r_max (Lemma 3.7). r_max is computed exactly from the reduced basis (Lemma 3.8). a is doubled until r_max exceeds the bound.
- **The relative knapsack (§3.8–3.9):**
  - its rows are [C·Idₙ | 0] and [S | Q], with S = lift(f·S_K𝔭), the traces, and Q block-diagonal with 𝔭^a's matrix;
  - the truncation T^(a,t) needs r_max ≥ B_trace and ‖Q⁻¹S‖∞ ≤ ½, giving the bound B_high (8).
- **Strategies (§2.3–2.4):**
  - A, decreasing dimension, projects to ℤ^(r_k) after each reduction;
  - B, decreasing b, feeds p-adic digits progressively and is "by far the most efficient".
- **Measurements (§3.7, §3.11):**
  - reconstruction modulo 𝔭^a dominates at large d;
  - an all-integral LLL for the degree-12 reconstruction took 1,540 s against 29 s in floating point;
  - Trager is used when 3·deg P < d;
  - the relative method wins on Φₙ(X + Y) for n ≤ 100 over ℚ(√2), ℚ(∛3), ℚ(ζ₅), ℚ(5^(1/5)), ℚ(ζ₇) and ℚ(ζ₁₁): 1.8–11.9 s against 7.9–599 s;
  - Trager wins on (X − α)(X + α) over ℚ(2^(1/32)): 0.02 s.

**K. Belabas, M. van Hoeij, J. Klüners, A. Steel, Factoring polynomials over global fields, *J. Théor. Nombres Bordeaux* 21 (2009) 15–39:**
- **Scope:** only ℚ and F_q(t) are completed; number fields "combine the first three sections of this paper with techniques from [Bel03]".
- **The CLDs:** they use Φ(g) = f·g′/g. Lemma 3.1: Φ(g) ∈ O[X] for every K-factor g when f ∈ O[X], whatever lc(f), by a valuation argument. This confirms C1's integrality claim for non-monic f.
- **Over ℚ (§5):** the CLD bound \|aᵢ\| ≤ C(n−1, i)·n·M(f), through the Mahler measure; W2a's n·‖f‖₁ is an alternative.
- **"One coefficient at a time" (§5.4):**
  - polynomial time is proven;
  - after each reduction the kept vectors are projected to their first r entries (Proposition 5.2), with a rounding error of at most r, as in W2a;
  - the recommended practice is Belabas's incremental Strategy B.

**M. J. Encarnación, Computing GCDs of polynomials over algebraic number fields, *J. Symbolic Comput.* 20 (1995) 299–313** (read from a scan):
- **Denominators (Theorem 3.2):** for F ∈ ℤ[α][x], with α not necessarily integral, every monic divisor lies in (1/(f·d))ℤ[α][x], with f = res(M, lc(F)) and d² \| disc(M). Lemma 2.1: δ·ρ₁⋯ρ_k is integral for P = δ∏(x − ρᵢ) with integral coefficients, which is the rebuild multiplier's lc(f) part.
- **The gcd (§4):**
  - it is Langemyr–McCallum's modular gcd over F_p[t]/(M_p), with p ∤ ℓ·D, by Chinese remaindering;
  - "version C" reconstructs the monic gcd by rational reconstruction, needs no explicit bound, and is proven by trial division;
  - converting to an integral generator ℓα costs O(n⁵) against O(n³) word operations (Theorems 4.4–4.6), and was the slowest in the experiments (Tables 1–2).
- **For W2b:**
  - K's arithmetic and Trager's gcds keep θ as given, integral or not;
  - only Belabas's lattice needs θ′ = ℓθ or a rational multiplier;
  - the modular gcd is decision 15's, measured first.

**Not read** (they back only deferred items or facts proven here):
- Trager 1976;
- Weinberger–Rothschild 1976;
- Collins 1971;
- Cohen–Diaz y Diaz 1991;
- Langemyr–McCallum 1989;
- Encarnación 1997;
- van Hoeij–Pal 2012.
