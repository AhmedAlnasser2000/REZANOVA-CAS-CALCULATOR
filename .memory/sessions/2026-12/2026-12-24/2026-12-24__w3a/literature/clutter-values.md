# Simplifying case values and conditions under the case's own side conditions: literature findings

Researcher's notes, 2026-12-25. Research only: no file in the repository was changed.

## Markers

- **[read: source §]**: I read it in the full text of that source (all arXiv PDFs, text extracted with pdftotext).
- **[secondary: X]**: the primary source was out of reach. The statement comes from X, which cites or describes it. "X = search snippet" means only a WebSearch result summary; treat it as a lead, not a verified citation.
- **[checked]**: I verified it myself with sympy 1.14 (exact arithmetic). The scripts are `cv-scripts/check_clutter.py` and `cv-scripts/check_saturation.py`, and their outputs `*.out` are in the same folder. The full paths are at the end.
- **[derived]**: my own short deduction from cited facts. No source states it in this form.
- **[memory]**: a textbook or bibliographic detail I did not see in an opened source. Confirm it against a copy.

## Access

- arxiv.org worked.
- One try each was refused by the proxy (403): groups.csail.mit.edu (Moses 1971 copy), www.cas.mcmaster.ca (Carette 2004), cecm-www.dcr.sfu.ca (Monagan–Pearce 2006) and jsxgraph.uni-bayreuth.de (a copy of Stoutemyer 2011). None was retried.
- WebSearch, which returns metadata and snippets only, was used five times for classic papers that are not on arXiv.

Each download is in its own folder, `research/cv-<arXiv id>/`.

---

## 0. Short answers

1. **Modulo the case's equations.** Reduction by a Gröbner basis gives a normal form that is **canonical for the ideal**: two values have the same normal form iff their difference lies in the ideal, for a fixed term order. It is **canonical for the case's points** only when the ideal is radical (over ℂ) or real radical (over ℝ).
   - The ≠ conditions are handled by saturation, or equivalently by adding a letter t for 1/q (Rabinowitsch).
   - Then c/c → 1 under c ≠ 0 is ordinary normal-form reduction.
   - A triangular-set or Thomas reduction gives a **zero test**, not a canonical form.
   - Rational values: Monagan–Pearce minimise the degrees of numerator and denominator modulo a prime ideal. The literature's precondition for cancelling is that the cancelled factor is nonzero wherever the expression is used: Stoutemyer's "provisos".
2. **Radicals.**
   - Over ℝ: (√u)² = u wherever √u is defined; √(u²) = |u|; |u| = ±u by the sign of u.
   - Over ℂ (principal branch): (√u)² = u always; √(u²) = csgn(u)·u.
   - Each rewrite needs one sign fact about u on the case. Deciding such facts is semialgebraic: CAD or sample-point testing (Beaumont et al.), or a Positivstellensatz certificate.
3. **Theory.**
   - Canonical simplifier: equal inputs give identical outputs. Normal (zero-recognising) simplifier: inputs equal to 0 give 0.
   - Richardson: zero-equivalence is undecidable once |x|, sin, exp, π and ln 2 are allowed.
   - For polynomial, rational and radical expressions under polynomial side conditions, both kinds of simplifier exist.
   - Stoutemyer adds "candid": no form that visibly belongs to a simpler class. He ranks correctness first, then candidness, then aesthetics.
   - Carette defines "simpler" via a length function.
4. **Parametric systems.**
   - Montes' reduced comprehensive Gröbner systems require every output polynomial to be **reduced modulo the case's null ideal N**, to have **content 1** and to have a **leading coefficient that is a product of the case's ≠ factors**.
   - Montes also describes each case canonically: radical N with its reduced Gröbner basis, plus irreducible ≠ factors none of which lies in a prime component of N.
   - Thomas decomposition substitutes a case's equations into the other polynomials and takes square-free parts per case.
   - Regular-chain tools give NormalForm and Normalize = NF(H⁻¹·P) modulo the chain.
5. **An algorithm with a checkable proof obligation exists.** Section 5 gives it: reduced Gröbner basis of the equations; normal forms of ≠, sign and value polynomials; cancellation backed by cross-multiplication. Every step emits a certificate that polynomial arithmetic checks:
   - ideal-membership cofactors;
   - a power for radical membership;
   - a sum of squares for real radicals;
   - a sign fact for radicals and |·|.

---

## 1. Normal forms of a value modulo the case's equations (question 1)

### 1.1 Gröbner normal form: what it guarantees

- Fix a term order. An ideal has a **unique reduced Gröbner basis**. [read: Wibmer, "Gröbner Bases for Families of Affine or Projective Schemes", arXiv math/0608019 (2006), abstract: "For a chosen term order this ideal has a unique reduced Gröbner basis"]
- For a Gröbner basis G of I, f ∈ I iff the remainder of f on division by G is 0. [read: Shen, Guo, Liu, Zhi, "Automated Tactics for Polynomial Reasoning in Lean 4", arXiv 2604.13514 (2026), §3.2 "Ideal Membership Problem"]
- Hence NF_G(f) = NF_G(g) iff f − g ∈ I. The normal form is a **canonical simplifier on k[x]/I**. [memory: Cox, Little, O'Shea, *Ideals, Varieties, and Algorithms*, Ch. 2 §6; Buchberger's 1965 thesis]
- **Consequence for conditions.** Replacing a case's equations by the reduced Gröbner basis of their ideal is canonical. It removes duplicates and rewrites "c = a and c = 0" as "a = 0 and c = 0". [checked: `check_clutter.out` §1: ⟨b, b⟩ → {b}; ⟨c − a, c⟩ → {c, a} under either lex order]
- **The normal form depends on the term order.** For the case a = −c, the value ac + a reduces to −c² − c under lex(a > c) and to −a² + a under lex(c > a). [checked: §4]
  - Canonical therefore means "canonical for a fixed order". The order also decides which letters survive in the displayed value.

### 1.2 The case is a set of points, not an ideal: radical and real radical

- NF_G(f) = 0 proves that f vanishes on the case (soundness). The converse fails unless I is radical:
  - case a² = 0: the value a has normal form a, although a = 0 on the case. [checked: §5]
  - over ℝ, case a² + b² = 0: the value a has normal form a, although a = 0 at every real point. [checked: §6]
- Hilbert's Nullstellensatz: √I = I(V_ℂ(I)).
- Real Nullstellensatz: the real radical ᴿ√I = {p : p^{2m} + Σ q_j² ∈ I} equals I(V_ℝ(I)).
- I is real radical iff p₁² + … + p_k² ∈ I ⇒ every p_i ∈ I. [read: Lasserre, Laurent, Rostalski, "Semidefinite characterization and computation of zero-dimensional real radical ideals", arXiv math/0609528 (2007), §2.1, Lemma 2.1, Thm 2.2]
- Computing real radicals is "much more difficult" than computing ordinary radicals (they quote Becker–Neuhaus). [read: same source, §1]
- Montes makes the same point for parametric cases: to test whether a parameter polynomial vanishes on a case "it is not sufficient to divide it by N. Instead, we must test if it belongs to √N". [read: Montes, "On the canonical discussion of polynomial systems with parameters", arXiv math/0601674 v6 (2007), §2, text before Def. 4]
- **For REZANOVA** [derived]:
  - Reduction modulo the case ideal is always **sound**, because any equation it produces holds on the case.
  - It is **complete** (all equal values look equal) only after the radical, or for real cases the real radical, of the case's equations. Usually the radical is not needed, because the case equations come out square-free.
  - The certificates that strengthen an ideal are short:
    - h is added because h^k ∈ I: cofactors for h^k;
    - p_i is added because Σ p_j² ∈ I: cofactors for the sum of squares.

### 1.3 ≠ conditions: saturation, Rabinowitsch, and rational values such as c/c

- **Saturation.** I : H^∞ = {Q : H^m Q ∈ I for some m}. A triangular set T has quasi-component W(T) = V(T) \ V(h_T) and saturated ideal sat(T) = ⟨T⟩ : h_T^∞. The zero set of sat(T) is the Zariski closure of W(T). (The overline for closure is lost in the text extraction; the paper defines that notation just before.) [read: Li, Moreno Maza, Pan, "Computations Modulo Regular Chains", arXiv 0903.3690 (ISSAC 2009), §2.1]
- **Rabinowitsch.** f ∉ √⟨B⟩ is certified by 1 ∉ ⟨B, 1 − t·f⟩. [read: Shen et al. 2026, §3.2 "Radical Membership Problem"]
- **Radical membership in practice.** CGS algorithms test case consistency, V(a) \ V(b) ≠ ∅, by radical membership through such an extra letter, without computing radicals. [read: Bigatti, Palezzato, Torielli, "A new iterative algorithm for comprehensive Gröbner systems", arXiv 2404.13514 (2024), §3.1]
- **Canonical form for values on a case with ≠ conditions** [derived, standard algebra]:
  - Let q be the product of the case's ≠ polynomials and J = I + ⟨q·t − 1⟩ ⊂ k[x, t].
  - Then k[x, t]/J ≅ (k[x]/I) localised at q, and J ∩ k[x] = I : q^∞ [memory: CLO Ch. 4 §4].
  - So reduction by the reduced Gröbner basis of J is a canonical simplifier for every value whose denominator is a product of the case's ≠ polynomials. t is printed as 1/q.
  - Checks [checked: `check_saturation.out`, `check_clutter.out` §3]:
    - case {c ≠ 0}: NF(c·t) = 1 and NF(−c·t) = −1;
    - case {a + c = 0, c ≠ 0}: Gröbner basis {s + t, ct − 1, a + c} with s = 1/a, and NF(−c·s) = 1, so −c/a → 1;
    - case {b = a², a ≠ 0}: NF(b/a) = a, NF((b + a)/a) = a + 1, NF(b²/a³) = a;
    - case {ac = 0, a ≠ 0}: the basis of ⟨ac, at − 1⟩ contains c, so the condition becomes c = 0 and a ≠ 0.
  - Completeness on the point set again needs √J (ℂ), or real reasoning over ℝ.
- **Inverse modulo a chain.**
  - For a zero-dimensional normalized regular chain (initials in k), T is a lexicographic Gröbner basis and NormalForm(P, T) is the Gröbner normal form.
  - Normalize(P, T) = NormalForm(H⁻¹·P, T), where H = init(P) is invertible modulo ⟨T⟩.
  - P is invertible modulo T iff its iterated resultant with respect to T is nonzero.
  [read: Li, Moreno Maza, Pan 2009, §2.2 "NormalForm", "Normalize"; §5.3 citing their [4], Thm 1]
- **The precondition for cancelling.** Stoutemyer accepts cancelling w/w → 1 and removable singularities, but asks systems to "build in provisos such as '| w ≠ 0' … attached automatically to intermediate and final results containing canceled removable singularities". He lists as goal 1: "The result should be equivalent to the input wherever the input is defined". [read: Stoutemyer, "Simplifying products of fractional powers of powers", arXiv 1203.1350 (2012), §2, §3 goal 1]
  - In a REZANOVA case the proviso is already a condition of the case. Cancelling is then exact, not "generic". [derived]
- **Domain contraction.** Partial fractions or making a ratio proper "introduces poles … forcing the use of a piecewise result to avoid contracting the domain of definition. (Unfortunately, most current computer algebra systems quietly do such domain reductions.)" [read: Stoutemyer, "A computer algebra user interface manifesto", arXiv 1305.3215 (2013), §4.3.3]

### 1.4 Triangular sets, regular chains, simple systems: a zero test, not a canonical form

- **Pseudo-remainder test.** "P is null (resp. regular) w.r.t. sat(T) if and only if prem(P, T) = 0 (resp. res(P, T) ≠ 0)". [read: Li, Moreno Maza, Pan 2009, §2.1]
- **Thomas decomposition.** A *simple system* is triangular, has non-vanishing initials and is square-free on every solution of the lower part. A Thomas decomposition is a **disjoint** decomposition into simple systems. [read: Bächler, Gerdt, Lange-Hegermann, Robertz, "Algorithmic Thomas Decomposition of Algebraic and Differential Systems", arXiv 1108.0817 (JSC 2012), §2, Def. 2.2, Def. 2.4]
- Their reduction "does not need to be a canonical normal form, however, the algorithm recognizes polynomials that vanish on all solutions":
  - Cor. 2.8: Reduce(S, p) = 0 ⇒ p vanishes on Sol(S).
  - Rem. 2.9(1): for a simple S, Reduce(S, p) ≠ 0 ⇒ some solution has p ≠ 0.
  - The test is therefore complete over the algebraic closure for simple systems. They note this implies Wang 1998, Thm 4.
  [read: same source, §2, after Rem. 2.7, Cor. 2.8, Rem. 2.9]
- **For REZANOVA** [derived]: the Thomas-style case format (equations plus ≠) has an exact, complete zero test over ℂ. A canonical display form needs a Gröbner basis (lex) or a normalized chain on top.

### 1.5 Rational functions modulo an ideal; unit normal; content

- **Monagan–Pearce.**
  - "Rational Simplification Modulo a Polynomial Ideal", ISSAC 2006, DOI 10.1145/1145768.1145809.
  - Two Gröbner-based algorithms. The ideal must be **prime**, since k[x]/I has to be a domain.
  - With polynomial=False, the second algorithm "computes a rational simplification which minimizes the sum of the total degrees of the numerator and the denominator". With polynomial=True it "just brings numerator and denominator into a canonical form".
  [secondary: sympy 1.14 `ratsimpmodprime` docstring, which cites the paper; WebSearch snippet of the preprint abstract]
  - Behaviour [checked: `check_clutter.out` §9]:
    - ratsimpmodprime(−c/a, ⟨a + c⟩) = 1;
    - ratsimpmodprime((a² − b)/(a − b), ⟨a² − b⟩) = 0, returned **without any proviso** although a − b vanishes on the case at a = b ∈ {0, 1}. The definedness check must be separate.
- **Montes' "reduced polynomial".** Over a case given by a red-specification (N, W), f is reduced if:
  - f equals its own reduction modulo N (written with an overline in the paper);
  - cont_x(f) = 1;
  - lc(f) ∈ W*, the products of the ≠ polynomials times nonzero constants.
  - "Specializes well" means proportional up to factors in W*.
  [read: Montes 2007 (arXiv math/0601674), §2, Def. 5, Def. 6]
- **Unit normal and canonical rational forms.**
  - Buchberger–Loos give canonical simplification for polynomials, rational expressions, radical expressions and some transcendental expressions, plus completion methods: Knuth–Bendix and Gröbner bases. [secondary: WebSearch snippet of the abstract of Buchberger & Loos, "Algebraic simplification", in *Computer Algebra: Symbolic and Algebraic Computation*, Computing Suppl. 4, Springer 1982, pp. 11–43]
  - Their unit-normal convention: numerator/denominator coprime, denominator with a normalised leading coefficient. [memory]
- **Candid.** "Reduction over a common denominator yields a candid form for rational expressions … no superfluous variables and … maximum possible cancellation of poles with coincident zeros". [read: Stoutemyer 2013, §4.3.1]

---

## 2. Radicals under sign conditions (question 2)

- **Principal branch, real and complex.**
  - (w²)^{1/2}/w → 1 if Re w > 0 or (Re w ≥ 0 and Im w ≥ 0), and −1 otherwise. This is Maple's csgn. [read: Stoutemyer 2012, eq. (7), eq. (22), §§4–5]
  - "If w ≥ 0, then τ = 0" (Prop. 2), so (w^β)^γ = w^{βγ}. The same holds if −1 < β ≤ 1 (Prop. 3), and (−1)^τ = 1 if γ is an integer (Prop. 4). [read: same, §5]
  - The general correction factor is (−1)^τ, τ = 2γκ(β ln w), with κ the unwinding number of Corless & Jeffrey (1996). [read: same, eq. (24)] [secondary for the unwinding paper itself]
  - Caution: "(w^{−2})^{−1/2} → (w²)^{1/2}" is a "mal-transformation": the two sides differ along the whole imaginary axis. [read: same, §3, reason 1]
- **What I checked** [checked: `check_clutter.out` §7, `check_saturation.out`]:
  - (√(−2a))² = −2a and 0·√(−2a) = 0 for a < 0.
  - √(u²) = |u| for real u.
  - Over ℂ, √(z²) = z exactly for z ∈ {1, i, 2+3i, 2−3i}, and fails for z ∈ {−1, −i, −2±3i}.
  - (√z)² = z for z = −1−2i.
  - √(−1)·√(−1) = −1 ≠ √((−1)(−1)) = 1: splitting √(uv) needs a nonnegative factor.
- **Radical as a new letter.** Treat √u as r with r² − u = 0 and r ≥ 0. Then (√u)² → u, r³ → u·r, and so on are plain normal forms modulo ⟨r² − u⟩ (+ case ideal). [checked: `check_saturation.out`: NF(r²) = −2a for r² = −2a] [derived: standard device]
- **How identities with branch cuts are proven.**
  - Decompose the space by CAD with respect to the branch cuts, then test the identity at one sample point per region.
  - "The first truly algorithmic approach is ten years old ([20] Bradford, Corless, Davenport, Jeffrey, Watt 2002, refined in [7] Beaumont, Bradford, Davenport, Phisanbut, 'Testing elementary function identities using CAD', AAECC 18, 2007)".
  - They list "many algebraic simplification rules are not universally valid" as a separate class of program error ("Manipulation").
  [read: Davenport, Bradford, England, Wilson, "Program Verification in the presence of complex numbers, functions with branch cuts etc.", arXiv 1212.5417 (SYNASC 2012), Abstract, §I, §II, §V.A] [secondary for [7] and [20]]
- **For our real radicals** [derived]: the rewrites need only **one sign fact** about u on the case. Ways to prove it:
  - NF of u equals c·p with c > 0 and p > 0 a condition of the case;
  - REZANOVA's prover decides "case ∧ u < 0" is empty;
  - a Positivstellensatz incompatibility S + N + Z = 0 for "case ∧ u < 0", with S in the monoid of squares of the ≠ part, N in the cone of the ≥ part and Z in the ideal of the = part. [read: Lombardi, Perrucci, Roy, arXiv 1404.2338, §1.2, Def. 1.2.4]
- **Denesting.**
  - The classics are Borodin–Fagin–Hopcroft–Tompa, "Decreasing the nesting depth of expressions involving square roots", JSC 1 (1985) 169–188; Landau, "How to tangle with a nested radical", Math. Intelligencer 16 (1994); and Zippel, "Simplification of expressions involving radicals", JSC 1 (1985). [secondary: Cavallo, "Denesting cubic radicals", arXiv 2403.04776 (2024), §1 and refs [1], [5], [6]] [memory: Landau, SIAM J. Comput. 21 (1992), "Simplification of nested radicals"]
  - Square-root rule: √(a + b√c) = √((a+d)/2) + sgn(b)·√((a−d)/2) with d = √(a² − b²c). It helps when d is rational, or of lower nesting.
    - Conditions [derived]: c ≥ 0, a² − b²c ≥ 0 and a ≥ d ≥ 0, so that both inner radicands are ≥ 0.
    - Proof: square both sides, using (a² − d²)/4 = b²c/4, and note that both sides are ≥ 0.
    - [checked: `check_clutter.out` §8, four numeric cases, equal to sympy's `sqrtdenest`]
  - With letters, the sign conditions must come from the case.
  - None of the owner's clutter examples needs denesting.
- **Numeric radicals.** Rich & Stoutemyer discuss canonical forms for products of fractional powers of positive rationals ("absurd numbers") and how systems fail to simplify differences of equivalent forms to 0. [read: Rich, Stoutemyer, arXiv 1302.2169 (2013), abstract, §1]

---

## 3. Canonical vs. normal simplifiers; what "simplest" should mean (question 3)

- **Definitions** [read: Stoutemyer 2012, §2]:
  - "A canonical form for a class of expressions is one for which all equivalent expressions in the class are represented uniquely."
  - "Zero-recognizing simplification … all expressions in the class equivalent to 0 are transformed to 0."
  - "Candid simplification produces results that are not equivalent to an expression that visibly manifests a simpler expression class." Examples: x(y + 1) − xy (superfluous y), (x + 1)² − x² (looks quadratic but is linear), (x + 1)/(x² + 2x + 1). [read: Stoutemyer 2013, §4.3.1, crediting the Ten Commandments paper]
  - "Canonical forms are unnecessarily costly and rigid for the entire class of expressions … However, canonical forms are acceptable and good for default simplification of some simple classes". [read: 2012, §2]
- **Stoutemyer's ranked goals** [read: 2012, §3]: "The most important concern is correctness, followed by candidness, then aesthetics and compliance with custom".
  - Goal 6: "Inputs that are equivalent where both are defined should produce the same (canonical) result."
  - Goal 7: "Results should be idempotent."
- **Ten Commandments.** Stoutemyer, "Ten commandments for good default expression simplification", JSC 46(7) (2011) 859–887, DOI 10.1016/j.jsc.2010.08.017. It indicates "what transformations are necessary and sufficient for good simplification when no particular canonical result form is required". [secondary: WebSearch snippet; reference lists of the 2012 and 2013 arXiv papers] The ten goals themselves were not read.
- **Moses 1971.** "Algebraic simplification: a guide for the perplexed", Proc. 2nd SYMSAM pp. 282–304, and CACM 14(8), 1971.
  - Section 3.1 "The Politics of Simplification" covers radicals, new left, liberals, conservatives and catholics. Section 3.3 is "Canonical Simplifiers and Theoretical Results". [secondary: WebSearch snippet of the table of contents]
  - The history paper credits Moses' paper as "possibly his most highly-cited paper". [read: Corless, Norman, Recio, Turkel, Watt, "Symbolic Mathematical Computation 1965–1975", arXiv 2501.16457 (2026), §3.1]
- **Richardson and Caviness.**
  - With ln 2, π, exp and sin, deciding E < 0 is undecidable. "Adding the function |x| … makes determining if E = 0 undecidable." Caviness 1970 (JACM 17(2) 385–396) discusses the implications for simplification. [secondary: same history paper, §3.2; it dates Richardson to 1969, while its reference gives JSL 33(4) 514–520, and vol. 33 is 1968]
  - [derived] Richardson's undecidability needs transcendental functions and |x| of a variable. The values here are polynomial, rational or radical in the letters under polynomial conditions. For them, zero-equivalence on a case is decidable (Gröbner bases over ℂ; CAD / real algebra over ℝ).
- **Buchberger & Loos 1982.**
  - The abstract is in §1.5.
  - The standard definitions [memory]: a *canonical simplifier* S satisfies S(t) ∼ t and s ∼ t ⇒ S(s) = S(t); a *normal* (zero-equivalence) simplifier satisfies S(t) ∼ t and t ∼ 0 ⇒ S(t) = 0. For classes closed under subtraction, a normal simplifier decides equivalence. Confirm all of this in the chapter.
- **Carette 2004.** "Understanding expression simplification", ISSAC 2004, pp. 72–79, DOI 10.1145/1005285.1005298.
  - "Simpler" is defined by a total length function compatible with the subexpression relation (slides, Def. 1), inside biform theories.
  - It justifies the "magic constants" that simplifiers use to choose between equivalent forms.
  [secondary: WebSearch snippets of the abstract and slides]
- **Carette 2007** (ISSAC 2007, pp. 77–84) gives a canonical form for piecewise-defined functions. [secondary: Stoutemyer 2012, ref. [2] and §5] It is relevant to case lists in one letter.
- **Comprehensive vs generic results.** "A comprehensive result lists explicit expressions for each set of special parameter values, while a generic result is correct for 'most'… values" (Def. 1.1, 1.2).
  - In their comprehensive example (1.2), the special-case consequent is already rewritten with the special values. For λ + σ = 0 it is written in λ alone.
  - Tables use "any special-case values … to simplify the integrand and then the resulting integrand and its antiderivative".
  [read: Corless, Jeffrey, Stoutemyer, "Integrals of functions containing parameters", arXiv 2009.08431 (2020), §1]
  - This is the practice the owner asks for.

---

## 4. Parametric systems: how values and conditions are presented per case (question 4)

- **Comprehensive Gröbner systems (CGS).** A CGS is a set of pairs (S_i, B_i), where S_i is a constructible set and σ_α(B_i) is a Gröbner basis of σ_α(I) for every α ∈ S_i. [read: Manubens, Montes, "Minimal Canonical Comprehensive Groebner Systems", arXiv math/0611948 (JSC 2009), §1]
- **The MCCGS definition** [read: same, Def. 1]:
  - (i) disjoint;
  - (ii) reduced: "the polynomials in B_i have content 1 w.r.t. x, B_i specializes to the reduced Gröbner basis … their leading coefficients are non-null on S_i and their lpp remain stable";
  - (iii) segments "intrinsic … and described in a canonical form";
  - (iv) a minimal number of segments.
  - Its existence depends on a conjecture (Montes 2007, Conj. 7). Grouping uses the semi-algorithm GENIMAGE, "that uses arbitrary bounds". [read: same, §1]
  - For REZANOVA this matters only for form, never for correctness. [derived]
- **Canonical description of a case** [read: Montes 2007, §2, Def. 4; Manubens–Montes, §2, Thm 2]:
  - The *red-specification* (N, W): N is a radical ideal given by its reduced Gröbner basis; W is a set of distinct irreducible polynomials; no prime component of N contains h = ∏W.
  - Every diff-specification V(N) \ V(M) has a **unique** *can-specification* ∪ᵢ (V(N_i) \ ∪ⱼ V(M_ij)), built from the prime decompositions.
  - [derived] This is the literature's precise form of "conditions without clutter": radical, reduced equations; irreducible ≠ factors, none redundant.
- **Not faithful.** In BUILDTREE, "B_v is reduced wrt Σ_v (not faithful)": the case's polynomials are reduced modulo the case's null conditions, so they no longer lie in the original ideal. [read: Montes 2007, §2, BUILDTREE property 3]
  - Kapur–Sun–Wang (KSW) instead output **faithful** systems (G_i ⊆ I), and make leading coefficients monic in the parameters. [read: Kapur, Yang, "An Algorithm for Computing a Minimal Comprehensive Gröbner Basis…", arXiv 2003.07957 (2020), §2, Defs. 2.1–2.5, §3.1]
  - [derived] For *displayed values*, the non-faithful reduced form is the right one. Faithfulness matters only for a comprehensive Gröbner basis, not for a case answer.
- **Thomas decomposition presents degenerate cases already substituted** [read: Bächler et al., Ex. 2.5]:
  - for ax² + bx + c with a = 0, the system "simplifies to {(bx + c)=, (a)=}";
  - in the case 4ac − b² = 0, "as p is a square in this system, we can replace it by its square-free part 2ax − b" (sign as extracted).
- **Regular semi-algebraic systems.** RealTriangularize presents each case as [Q, T, P>]:
  - Q is a quantifier-free condition on the free letters, defining a nonempty open set;
  - T is a regular chain that "specializes well" on it;
  - P> are positivity conditions, and every point of Q has at least one real zero.
  - Lower-dimensional cases are produced by recursive calls on the border polynomials (h₁ = 0, h₂ = 0).
  [read: Chen, Davenport, May, Moreno Maza, Xia, Xiao, "Triangular Decomposition of Semi-algebraic Systems", arXiv 1002.4784 (ISSAC 2010 / JSC 2013), §1, example output]
- **Lazard–Rouillier** ("Solving parametric polynomial systems", JSC 2007, discriminant variety) and **Yang–Xia** real root classification: not opened. [memory] Earlier notes in `research/root-classification.md` cover root classification.
- **Extended QE answers.** Extended quantifier elimination (Redlog) returns cases with sample answers. The guards undergo "sophisticated simplification methods such as those described by Dolzmann and Sturm (1997b)". Answers are guaranteed only where their guard holds ("conditions are sufficient but not necessary"). [read: Košta, Sturm, Dolzmann, "Better Answers to Real Questions", arXiv 1501.05098 (2015), §2, §3] [secondary for Dolzmann–Sturm 1997, "Simplification of quantifier-free formulae over ordered fields", JSC 24]

---

## 5. An exact, deterministic procedure with checkable proof obligations (question 5)

Each step is drawn from the sources above. The certificate format follows Shen et al. 2026 §3.1–3.2 [read]:
- remainder certification: f − r = Σ qᵢ bᵢ plus degree checks;
- ideal equality: membership certificates in both directions;
- radical membership: an exponent n and cofactors for fⁿ;
- non-membership: by Rabinowitsch.

A cofactor representation "can be considered as a certificate for ideal membership". Finding the sparsest one is NP-complete. [read: Hofstadler, Verron, "Short proofs of ideal membership", arXiv 2302.02832 (2024), abstract]

Input: one case C = (E equations, Q ≠ polynomials, P sign conditions) and its values (rational in the letters, possibly with √).

1. **Equations.** G = reduced Gröbner basis of ⟨E⟩ under one fixed lex order. The order is part of the specification, for example "the letters' order in the problem, last letter eliminated first".
   - Obligation: each e ∈ E is Σ c·g (division with remainder 0) and each g ∈ G is Σ c·e (tracked cofactors). Hence the same ideal and the same points.
   - Optional radical step: add h when h^k ∈ ⟨E⟩, with a certificate. Optional real step: add p_j when Σ p_j² ∈ ⟨E⟩, with a certificate.
2. **≠ conditions.** q ↦ NF_G(q), then factor into irreducibles, drop nonzero constants and duplicates.
   - Obligation: q − NF_G(q) = Σ h·g.
   - Empty case: drop C if (∏q)^k ∈ ⟨G⟩, with a certificate. Equivalently, 1 ∈ ⟨G, 1 − t·∏q⟩.
3. **Sign conditions.** p ⋈ 0 ↦ NF_G(p) ⋈ 0, made primitive by dividing by a positive constant. A negative constant flips ⋈.
   - Obligation: cofactors, plus the constant's sign.
   - Removing a condition implied by the others needs a real proof: "case ∧ ¬condition" is unrealizable, by the prover/CAD or a Positivstellensatz identity.
4. **Polynomial values.** v ↦ NF_G(v). Obligation: cofactors.
5. **Rational values.** v = N/D, where D ≠ 0 on the whole case. The old value must "have a value" (REZANOVA's own rule), and that is exactly what makes cancelling sound.
   - Rewrite to N'/D' (normal forms modulo G, cancel gcd(N', D') in ℚ[letters], denominator with positive leading coefficient and primitive content).
   - Or, canonically, take NF modulo the reduced Gröbner basis of G + ⟨q·t − 1⟩ and print t as 1/q.
   - Obligations: q^m·(N'·D − N·D') ∈ ⟨G⟩ (cofactors; m = 0 usually), and D' ≠ 0 on the case. The second holds if D' is a nonzero constant, a product of factors of the case's ≠ polynomials, or positive by a sign condition.
   - [derived] A common factor of N and D is automatically nonzero wherever D is. No extra condition is needed beyond "the old value was defined on the case".
6. **Radicals.** Replace √u by r with r² − u = 0 and r ≥ 0. Reduce modulo ⟨G, r² − u⟩.
   - For |u| and √(u²), obtain the sign of u on the case (§2).
   - Obligations: cofactors, plus "√u is defined on the case" (u ≥ 0 over ℝ), plus the sign fact.
7. **Choice of form.** Among the proven-equal candidates (expanded NF, factored NF, with or without the 1/q letter), pick the one with the least size under a fixed measure: a Carette-style length or the character count. Ties are broken by a fixed order.
   - [derived] This is a choice among exact forms. It never affects correctness.
   - Re-run the step: the output must be unchanged (Stoutemyer's goal 7, idempotency).

The TIDY2 checker's comparison already discharges steps 4–6. I read its wording, "difference is zero and both have a value under the case's conditions", in the repository's `.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/plan.md` and did not change that file. The certificates above make each rewrite checkable without a search. [derived]

---

## 6. The owner's clutter examples, rewritten and justified [checked unless stated]

| Shown | Case needs | Rewrite | Rule | Proof obligation |
|---|---|---|---|---|
| `0√(−2a)` | √(−2a) defined: a ≤ 0 (here a < 0) | `0` | 0·X → 0 when X is defined on the case | the case implies −2a ≥ 0 |
| `√(−2a)²` | a < 0, or any a where √(−2a) is defined | `−2a` | r² − u: (√u)² → u | NF modulo r² + 2a; definedness |
| `w/2 − w` | nothing | `−w/2` | polynomial normal form | expansion identity |
| `0/a` | a ≠ 0 in the case | `0` | N = 0 | old denominator nonzero on the case |
| `c/c`, `−c/c` | c ≠ 0 | `1`, `−1` | cancel gcd, or NF(c·t) with ct − 1 | N'D − ND' = 0; D' = 1 |
| `(−c/a)` with a = −c | c ≠ 0 (hence a ≠ 0) | `1` | NF modulo ⟨a + c, ct − 1⟩ (s = 1/a ↦ −t) | 1·a − (−c)·1 = a + c ∈ I |
| `−(b − a²/4)` | nothing | `a²/4 − b` (or `(a² − 4b)/4`, whichever is shorter) | normal form + size choice | expansion |
| `−d − (−c − a)` | nothing | `a + c − d` | normal form | expansion |
| `b = 0 and b = 0` | — | `b = 0` | reduced Gröbner basis | two-way cofactors |
| `c = a and c = 0` | — | `a = 0 and c = 0` | reduced Gröbner basis (lex) | c − a = 1·c − 1·a; a = c − (c − a) |
| `ac = 0 and a ≠ 0` (an extra example) | — | `c = 0 and a ≠ 0` | saturation: Gröbner basis of ⟨ac, at − 1⟩ | c = t·(ac) − c·(at − 1) |

---

## (a) Recommendation: exact rewrite rules for case answers

Notation: I = ideal of the case's equations, G = its reduced Gröbner basis (fixed order), q = product of the case's ≠ polynomials. "Cofactors" means an identity f − f' = Σ hᵢ gᵢ that is checked by expanding.

1. **Equations → reduced Gröbner basis.**
   - Condition: none. Proof: cofactors both ways, which give the same ideal and so the same points.
   - Optional: replace h^k by h (certificate h^k ∈ I). Over ℝ, replace Σ p_j² = 0 by all p_j = 0 (certificate).
2. **≠ and sign polynomials → their normal form modulo G**, made primitive, with positive leading coefficient. Flip the sign condition when dividing by a negative constant.
   - Condition: none. Proof: cofactors plus the constant's sign.
   - Drop the case if (∏q)^k ∈ I. Proof: that identity.
3. **Polynomial value v → NF_G(v)**, then the expanded or factored form with the smaller fixed size.
   - Condition: none. Proof: cofactors.
4. **Rational value N/D → N'/D'** with gcd(N', D') = 1 and D' unit-normal (positive leading coefficient, primitive). Use NF modulo G, or canonically NF modulo G + ⟨qt − 1⟩ with t = 1/q.
   - Conditions: D ≠ 0 on the case (the old value has a value), and D' ≠ 0 on the case (a constant, a factor of q modulo I, or positive by a sign condition).
   - Proof: q^m·(N'D − ND') ∈ I with cofactors. Covers 0/a, c/c, −c/c and −c/a with a = −c.
5. **0·X → 0 and X/X → 1 for non-polynomial X.**
   - Condition: X is defined on the case (and X ≠ 0 for the quotient). Proof: the case implies the definedness condition (e.g. u ≥ 0 for √u).
6. **(√u)² → u, and √u^{2k(+1)} → u^k(·√u).**
   - Condition over ℝ: √u is defined on the case. Over ℂ: none.
   - Proof: NF modulo r² − u.
7. **√(u²) → |u| over ℝ; |u| → u if the case gives u ≥ 0, → −u if the case gives u ≤ 0.** Likewise √(u²v) → |u|√v when v ≥ 0.
   - Over ℂ: √(u²) → u only if csgn(u) = 1 on the case.
   - Proof: the sign fact (from the case's sign conditions after NF, or a prover/Positivstellensatz certificate of "case ∧ u < 0" being empty).
8. **√u·√v → √(uv)** over ℝ when both are defined. **√(uv) → √u·√v** only when u ≥ 0 and v ≥ 0. **(w^β)^γ → w^{βγ}** when w ≥ 0, or −1 < β ≤ 1, or γ ∈ ℤ.
   - Proof: sign facts.
9. **Denesting** √(a + b√c) → √((a+d)/2) + sgn(b)√((a−d)/2) with d² = a² − b²c.
   - Conditions: c ≥ 0 and a ≥ d ≥ 0 on the case, and d simpler (rational or less nested).
   - Proof: square both sides; both sides are ≥ 0.
10. **Order and idempotency.** Fix one letter order for the whole answer, so that a letter fixed by a case equation is the one eliminated. Re-run the step and require a fixed point. Let the TIDY2 checker confirm every rewrite. Its "difference is zero and both have a value" is exactly the obligation of rules 3–8.

Completeness caveat: rules 1–4 recognise every value equal on the case over ℂ only after the radical (and saturation by q). Over ℝ they need the real radical. Without these steps the rules stay sound and simply leave some clutter. [derived from §1.2]

## (b) Sources I could not open (for the owner to bring)

- Moses, J., "Algebraic simplification: a guide for the perplexed", Proc. 2nd ACM SYMSAM (1971) 282–304; CACM 14(8) (1971).
- Caviness, B. F., "On canonical forms and simplification", JACM 17(2) (1970) 385–396.
- Richardson, D., "Some undecidable problems involving elementary functions of a real variable", J. Symbolic Logic 33(4) (1968) 514–520.
- Buchberger, B., Loos, R., "Algebraic simplification", in *Computer Algebra: Symbolic and Algebraic Computation*, Computing Suppl. 4, Springer (1982) 11–43.
- Stoutemyer, D. R., "Ten commandments for good default expression simplification", JSC 46(7) (2011) 859–887.
- Carette, J., "Understanding expression simplification", ISSAC 2004, 72–79.
- Carette, J., "A canonical form for piecewise defined functions", ISSAC 2007, 77–84.
- Monagan, M., Pearce, R., "Rational simplification modulo a polynomial ideal", ISSAC 2006. Also R. Pearce's SFU MSc thesis, "Rational expression simplification with polynomial side relations".
- Dolzmann, A., Sturm, T., "Simplification of quantifier-free formulae over ordered fields", JSC 24(2) (1997) 209–231.
- Corless, R. M., Jeffrey, D. J., "The unwinding number", SIGSAM Bull. 30(2) (1996) 28–35; and "Well… it isn't quite that simple", SIGSAM Bull. 26(3) (1992).
- Beaumont, J., Bradford, R., Davenport, J. H., Phisanbut, N., "Testing elementary function identities using CAD", AAECC 18 (2007) 513–543.
- Bradford, R., Corless, R., Davenport, J., Jeffrey, D., Watt, S., "Reasoning about the elementary functions of complex analysis", Ann. Math. AI 36 (2002) 303–318.
- Borodin, Fagin, Hopcroft, Tompa (JSC 1985); Landau (SIAM J. Comput. 1992; Math. Intelligencer 1994); Zippel (JSC 1985): denesting.
- Kapur, Sun, Wang, "A new algorithm for computing comprehensive Gröbner systems" (ISSAC 2010) and the JSC 2013 version.
- Weispfenning, "Comprehensive Gröbner bases" (JSC 1992) and "Canonical comprehensive Gröbner bases" (JSC 2003).
- Montes, Wibmer, "Gröbner bases for polynomial systems with parameters" (JSC 2010; the Gröbner cover).
- Aubry, Lazard, Moreno Maza, "On the theories of triangular sets", JSC 28 (1999).
- Wang, D., 1998 (the Thm 4 cited by Bächler et al.).
- Lazard, Rouillier, "Solving parametric polynomial systems", JSC 42 (2007).
- Yang, Xia, real root classification (2005).
- Becker, Neuhaus (1993), on real radicals.
- Delahaye, Mayero, Coq `field` tactic (2001). Shen et al. 2026 cite it for interfacing a proof assistant with Maple to simplify field expressions [read]. That it emits "≠ 0" side conditions for denominators is [memory].
- Cox, Little, O'Shea, *Ideals, Varieties, and Algorithms* (the textbook facts marked [memory]: uniqueness of the normal form, saturation).

## Files

- Notes: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/clutter-values.md`
- Checks:
  - `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cv-scripts/check_clutter.py`, with output in `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cv-scripts/check_clutter.out`
  - `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cv-scripts/check_saturation.py`, with output in `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cv-scripts/check_saturation.out`
- Downloads: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cv-<arXiv id>/`. I also read earlier downloads in `research/dl/` (Montes 2007, Bigatti et al. 2024, Wibmer 2006), `research/dl-2003.07957/` (Kapur–Yang) and `research/dl-1404.2338/` (Lombardi–Perrucci–Roy).
