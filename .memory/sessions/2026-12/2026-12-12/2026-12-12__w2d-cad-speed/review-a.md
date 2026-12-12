# W2d: outside review A of the handoff (verbatim)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Provenance

Brought by the user on 2026-12-12, one of two outside reviews of `docs/architecture/equation/w2d-cad-speed-handoff.md` (the user named Gemini and GPT Astra 6.3 as the reviewers; which one wrote this review is to be confirmed). Kept verbatim below; the evaluation of both reviews is `review-evaluation.md`, and the second review is `review-b.md`.

---

# REZANOVA Equation · W2d design review

**12 December 2026 · Pre-implementation review of the supplied handoff**

**Decision — approve the priority and the use of embedded number fields. Revise the default lifting algorithm before implementation.** The proposed route still solves many unnecessary conjugate problems, pays for irreducibility before it is needed and recomputes signs recoverable from root order. Keep the owner’s exactness, portability, work budget, full verifier and projection constraints.

The numbers below come from the handoff. I checked the cited literature to the extent indicated and verified the case 8 polynomial identity and witness by exact arithmetic. I did not inspect the Rust implementation or run the full benchmarks. The performance recommendations are hypotheses to test.

| Observation from the profile | Decision it supports |
| --- | --- |
| Case 3 spends 19.9 billion of 20 billion units in 34 algebraic fibre calls. Case 2 spends 1.3 billion in 6,602. | The average recorded cost per call differs by about 2,970×. Capture the worst calls with their inputs. A count of calls alone is nearly useless here. |
| Case 5 spends 18.6 billion of about 19 billion in verification. | Even a free primary solve would improve total work by only about 2% if verification stayed unchanged. Optimize the shared lifting machinery and the verifier order. |
| Cases 6 and 7 stop during verification. Case 8 reports zero work on zero signs. | A zero-test-only milestone leaves major failures untouched. |
| Inclusive fibre, sign and verifier columns overlap. Stopped runs are censored. | Avoid adding the columns or estimating a speedup from them. No comparison with QEPCAD B establishes which subroutine caused a timing gap. |

## Q1. Fibres over an embedded field

**Agree on the representation. Reject mandatory primitive-element conversion, full factorization and norm isolation for every stack.** Here a stack means the ordered sections and intervening sectors over one parent cell. A section is a root position in that stack.

### What must be exact

Let $K=\mathbb Q(\theta)\subset\mathbb R$ with a **specified** real embedding. Store the exact images of the parent coordinates, the irreducible defining polynomial of $\theta$ and a certified choice of its root. A rational sector coordinate reuses the parent. A section in $K$ also reuses it. An irreducible $h\in K[t]$ containing the chosen root $\beta$ really is its relative minimal polynomial up to normalization. A square-free polynomial need not be irreducible.

If a child needs a single field, use the relative factor to extend the parent. Check the new primitive element’s degree, the coordinate identities, and the **joint** embedding against the chosen parent and section. A polynomial identity alone can select a conjugate. Siblings may share abstract arithmetic but their embeddings and order comparisons must remain distinguishable.

### The pipeline I would build

1. **Specialize with the parent information available.** Keep ordinary specialization for truth and Lazard evaluation for subdivision separate. Determine the actual degree, leading sign, constant and identically zero cases. Reuse already certified coefficient and projection signs wherever their provenance proves the exact identity. Do not substitute away the original multivariate polynomial before a required Lazard evaluation.
2. **Handle degree one immediately.** For $At+B$ with $A\ne0$ the root $-B/A$ is in the parent field. No norm, new generator or factorization is needed. An exact fraction with a certified denominator suffices. Compare fractions by signed cross multiplication.
3. **Use existing projection information to bypass work.** With degree preserved, a certified nonzero discriminant proves square-freeness, and a certified nonzero pairwise resultant proves disjointness. Reconstruct the complete projected expression, including content. If a certificate is absent, zero, or inapplicable after a degree drop, resolve that ambiguity locally [21, §§5.1–5.3]. A zero resultant by itself identifies no particular shared real root.
4. **On ambiguous fibres, compute a square-free, pairwise coprime basis over $K$.** Use W2b’s square-free decomposition and split overlaps by gcd. For monic blocks $u,v$ replace them by the nonconstant members of $u/d,d,v/d$ for $d=\gcd(u,v)$, merging identical blocks. The common block inherits the sum of the two multiplicity vectors. Preserve leading factors separately. Repeat until distinct blocks are coprime. Each nontrivial split lowers the sum of the distinct block degrees before any new input is added. This requires no general irreducible factorization. Check the reconstruction in Q2.
5. **Isolate the real roots at this embedding.** Start with direct, certified isolation of the coprime blocks. Refine intervals from different blocks until ordered. They must separate because the blocks are coprime. On a generic stack, certified simple, disjoint isolators covering every fibre can themselves avoid many gcd computations. Keep a bounded exact fallback for collisions.
6. **Defer extension.** Internally a section can be the parent embedding, a square-free defining block, an isolating interval or exact singleton, its root index and its owner list. When a surviving child actually needs a field, factor just its block over $K$ if necessary, identify the unique factor containing the selected root, and promote. An irreducible block may define several real roots, so the index or interval is essential. Over the same parent, cache a factorization by its normalized block and share it across the block’s roots. Never run field inversion modulo a merely square-free reducible block.
7. **Respect the current output boundary.** Where the existing public sample or verifier needs a minimal polynomial over $\mathbb Q$, materialize it and check the embedding. If every sample is serialized today, instrument that cost explicitly. Start by keeping temporary section data within lifting. This need not become the W3 public RootOf redesign.

Classical precedent for primitive coordinates and rational sectors is [1, §4]. QEPCAD B has both primitive and extended representations [2, §7.1.2]. Brown describes the expense of conversion and distinguishes work demonstrated in 2D from a proposed 3D extension [3, §§2.3 and 6.2]. I verified the classical joint account. The precise implementation choices in Collins’s 1975 paper and the particular QEPCAD B 1.74 binary remain unverified.

### A practical direct isolator for W2d

For a square-free $h\in K[t]$ of degree $n$, take a strict dyadic root bound, for example a power of two strictly above $1+\max_{i<n}|h_i/h_n|$ using certified upper bounds. On an open interval $(l,r)$ use the coefficients of

$$
(1+u)^n h\!\left(\frac{l+ru}{1+u}\right).
$$

Positive $u$ maps bijectively to the interval. Ignoring exact zeros, zero sign variations exclude roots and one certifies exactly one. Otherwise subdivide. Fixed-point outward enclosures can decide signs cheaply. A transformed coefficient that remains ambiguous must eventually receive an exact test in $K$. A coefficient can be exactly zero even for a square-free input. Test every split point, emit an exact midpoint root once and process both open halves. For a non-singleton root, ensure nonroot endpoints before using endpoint tests. Record the outer bound and the subdivision cover. Use a Sturm count over $K$ as an independent check or fallback. Agreement with a count requires disjoint, individually valid isolators.

For the first experiment, reuse the rational subdivision logic with a certified coefficient-sign operation. This is a simpler exact Descartes variant. The complexity guarantees for the modified algorithms in [4–5] do not automatically transfer to it. Evaluate it in the **same** W2d comparison as norms. The ISSAC experiments [4, §5] favor the indirect method at some small extension degrees and the direct method as extension degree grows. Those data supply no portable crossover for your integer engine.

### Repair the norm route as well

For a nonzero fibre of actual degree $e$ over a field of degree $D$, its field norm has degree $De$. Before specialization effects, the tensor construction can reach $e\prod_j d_j$, where $d_j$ are the separate coordinate degrees. A pair of coprime extension degrees forces the compositum degree to equal their product, by divisibility and the product upper bound. There is then no degree saving from building a primitive element. One algebraic coordinate, tiny independent fields or a one-off use can favor the old route. Repeated or dependent coordinates favor the common field. For example $(\sqrt2,2\sqrt2)$ has degree 2 together and tensor dimension 4. With incompatible conjugate combinations a tensor norm can even vanish identically. For $f=(y+2x)t$, this happens at that example despite its nonzero true specialization.

**A field norm still requires selection.** For $K=\mathbb Q(\sqrt2)$, $h=t-\sqrt2$ gives $N(h)=t^2-2$. The negative root is wrong for the chosen embedding. Conversely $h=t-1$ gives $(t-1)^2$ even though the fibre is simple. Norm multiplicity is unusable as fibre multiplicity.

A cheaper exact selection method is already close to the current implementation [4, Remark 6 and §3.2].

- Take a square-free block $h$ **after** specialization. Isolate the distinct real roots of the square-free part of its nonzero norm.
- On each isolator with nonroot endpoints $l,r$, keep the candidate exactly when $h(l)h(r)<0$ in the selected embedding. The interval contains at most one distinct root of $h$ and every real root of $h$ is simple. Evaluate rational singleton candidates directly.
- Recover multiplicities from the decomposition of the original fibre. This removes the expensive test at the algebraic candidate. Certified disks are another option if they prove matching and reality. Overlap and a matching count alone do not prove correspondence.

**Another saving when a minimal polynomial is required.** For monic irreducible $h$ over $K$ and one root $\beta$, its monic norm is

$$
N_{K/\mathbb Q}(h)=m_{\beta,\mathbb Q}^{[K(\beta):\mathbb Q(\beta)]}.
$$

Indeed the product ranges over embeddings of $K(\beta)$, and each embedding of $\mathbb Q(\beta)$ has the same number of extensions in characteristic zero. Thus the monic square-free part already is the absolute minimal polynomial. Skip a second general integer factorization in this case. Normalize scalar content if the raw resultant used a nonmonic defining polynomial. This shortcut does not extend to arbitrary square-free blocks.

## Q2. Exact zeros and signs across an entire stack

**Agree with exact reduction. Go further and eliminate most per-sample sign calls.** I could not establish a standard named “Strzeboński exact zero test.” The 2006 paper describes validated lifting and singularity information [6]. Wolfram’s own documentation separates known incidence, validation, a sufficient-accuracy test and conversion to a single algebraic root [7]. It also describes an unsafe numerical mode. Remove the ambiguous attribution from the roadmap.

### Recover the complete sign table

For every non-nullified ordinary specialization retain an identity

$$
g_i(t)=c_i\prod_j b_j(t)^{m_{ij}},
$$

where $b_j$ are monic, square-free, pairwise coprime, $c_i\in K^\times$, and $m_{ij}\ge0$. The following is an elementary consequence of this identity and continuity.

1. On the rightmost sector the sign of $g_i$ is the sign of $c_i$, its actual leading coefficient.
2. Visit roots from right to left. At a root of $b_j$, every owner with $m_{ij}>0$ is zero. Every nonowner keeps its adjacent sign.
3. Crossing the root changes exactly the signs with odd $m_{ij}$. This follows by writing $g_i=(t-\beta)^{m_{ij}}u(t)$ with $u(\beta)\ne0$. Store sparse changes rather than copying a dense sign table into each cell.
4. Reconstruct each atom with its signed scalar, lower-level content and factor exponents. Enforce rational-expression definedness according to the original formula, including Boolean scope. Check that the leftmost sign equals $(-1)^{\deg g_i}\operatorname{sgn}(c_i)$.

Example over $x=0$ with globally distinct factors $g_1=t^2-x$ and $g_2=t-x$. Their specialized forms are $t^2$ and $t$. The one section has owner multiplicities 2 and 1. Both signs vanish there. The signs to the right are $(+,+)$ and to the left $(+,-)$. An owner list without multiplicity cannot recover that distinction.

This covers **all zeros of the tracked ordinary nonzero fibres** if their full ordered root union is certified. It covers no omitted polynomial by implication alone. Equational-constraint lifting may skip other roots. In that situation use a separate sign query on the relevant sections, or compute an auxiliary root list for sign purposes without changing the CAD cells. Do not infer invariance over a cell from a sample sign.

### The Lazard distinction is mandatory

Take $f(x,y,t)=xt+y$ at $x=y=0$ in coordinate order $x,y$. Ordinary specialization is identically zero. Lazard evaluation specializes $x=0$ to $y$, removes $y$ and yields 1. Every value of the original polynomial is zero along the fibre, despite the absence of residual roots. With $f=x+yt$ the residual is $t$, yet the original still vanishes everywhere.

Maintain an ordinary nullification flag and a separate residual with valuation and root ownership. The residual controls lifting, and the original controls truth. The distinction is explicit in [8, Definition 2.6]. Check the exact theorem used for **reduced equational-constraint projection** on nullified cells. The base Lazard proof alone does not justify every reduction. The related result [9, Theorem 3.3] distinguishes the curtain case where the constraint vanishes above a base set. Its hypotheses concern a specific operator. If the existing reduction lacks a valid certificate in a case, use the already justified full Lazard fallback where available or return a typed stop. The handoff does not establish whether the existing implementation covers this case.

### Exact decisions for remaining expressions

| Information available | Decisive operation |
| --- | --- |
| All coordinates represented in the selected $K$ | Substitute and take the canonical remainder modulo irreducible $\mu$. Zero exactly when the remainder vanishes. For rational functions first prove the denominator nonzero. |
| $\beta$ has known irreducible relative polynomial $h$ | $p(\beta)=0$ exactly when $p\bmod h=0$. |
| $\beta$ is isolated in $(l,r)$ by square-free, possibly reducible $h$ | Compute $d=\gcd(h,p)$. Zero exactly when $d$ has a root there. Because $d\mid h$, a sign change of $d$ at the nonroot endpoints suffices. A nonconstant gcd alone is inconclusive. |
| Need to merge independently isolated roots | Refine to separate, or prove a common gcd root in the overlap of two one-root isolators. Overlap alone proves nothing. Handle singleton endpoints explicitly. |
| Need a three-way sign at a difficult section | Apply the local Sturm–Tarski query in Q3. |

For example $h=t^2-1$, $p=t-1$ at $\beta=-1$ has a nonconstant gcd but $p(\beta)=-2$. A resultant can likewise vanish because of another root. For the minimal $\mu$ over the rationals, a zero resultant with a representative is decisive but generally superfluous once a remainder is available.

## Q3. Hard nonzero signs

**Keep adaptive precision and shared refinement. Reject a worst-case separation bound as the starting precision.** A root separation bound concerns distinct roots. A lower bound on a nonzero evaluated value is a different quantity. Neither estimates how many bits the next typical sign will need.

### Use the projection result you have already paid for

Suppose an equational section is defined by $f(t)=At+B$, $A\ne0$, and another row has specialized polynomial $q$ of degree $d$. With the resultant convention of [10, p. 44],

$$
\operatorname{Res}_t(f,q)=A^d q(-B/A).
$$

Thus the sign at the section is the sign of the resultant times $\operatorname{sgn}(A)^d$. If projection already supplied that **signed expression**, this is just a lookup and parity correction. Alternatively evaluate $\sum_i q_i(-B)^i A^{d-i}$ exactly. There is no new algebraic coordinate to isolate for this sign. For $f=-2t+1$, $q=t$, the resultant is $-1$ and the sign sought is positive. This is a useful mutation test.

More generally, for a square-free real $f$ with exactly one real root and nonzero resultant with $q$, the same sign rule applies at that real root. Nonreal conjugate pairs contribute $|q(\gamma)|^2>0$ in the product formula. With multiple real roots the leading-sign-corrected resultant sign gives the product of the real signs, so it can recover one missing sign if all others are known and nonzero. A zero resultant may come solely from a nonreal pair. For a cached formula verify argument order, degree convention, dropped leading coefficients, signed units, powers and every content factor. If any are uncertain, recompute locally. This uses existing projection information and changes no projection operator.

### Use a local Sturm–Tarski query for hard cases

For an isolator $(l,r)$ containing just $\beta$ among the roots of $h$, endpoints not roots of $h$,

$$
\operatorname{sgn}q(\beta)
=\sum_{\substack{h(u)=0\\l<u<r}}\operatorname{sgn}q(u)
=V(l)-V(r).
$$

Here $V$ counts sign variations, ignoring zeros, in a correctly signed remainder sequence for $(h,h'q)$. One may reduce $h'q$ modulo $h$ first, as the discarded polynomial quotient contributes no poles. Use signed Euclidean remainders for a reference implementation. If coefficient swell matters, move to a sign-corrected subresultant or signed pseudo-remainder sequence. Blindly replacing ordinary remainders by pseudo-remainders can reverse signs. See [11, Theorem 1].

This works over the embedded parent field and recursively reduces endpoint signs to the parent. It can decide zero, positive and negative without a new primitive element. For $q(\theta)$ use $h=\mu_\theta$ and rational endpoints. Cache a sequence for the same $(h,q)$ across sibling intervals when reuse warrants the space. A generic sequence on symbolic parameters may specialize incorrectly at a degree drop. Construct it after specialization or verify its hypotheses.

### Precision and cache policy

- First use a known sign, an incidence, a signed resultant or an existing enclosure. For an unresolved cheap expression, try small outward-rounded dyadic intervals, for example 32 then 64 bits. Those are trial settings. If zero remains possible, switch to the cheap exact test for the representation. For certified nonzero values, refine adaptively or use the query above.
- Direct coordinate evaluation often wins for sparse polynomials and tight boxes. Reduction in $K$ wins when dependencies cancel or a common representation already exists. For example $y-2x+2^{-200}$ at $(\sqrt2,2\sqrt2)$ reduces to a positive rational immediately. Isolating the algebraic value itself is a last resort for a sign alone.
- Use safeguarded quadratic interval refinement on a simple defining root with a certified bracket [12]. Reject an unsuccessful step and bisect. Refine the square-free defining block for a multiple root of the original polynomial.
- Share nested, certified enclosures by exact root identity, including the parent embedding, interval convention and root index. Never key solely by polynomial, approximate value or a mutable interval. A change of primitive element requires a checked embedding map. Retain a stable output isolator and sampling rule separate from the tight working enclosure.
- Start each run and its independent verifier with separate deterministic cache state. Traverse in a fixed order. Base work charges and eviction on logical precision, degree, canonical bit length and deterministic operation counts. Charge misses, failed attempts and promotions. Avoid native limb counts, elapsed time, pointer order, hash iteration and machine floating point. In particular, cache-safe mathematics does not guarantee reproducible work counts.

## Q4. Verifier order and budget

**Replace unconditional reversal. Keep full verification.** The first constraint on an order is logical admissibility [13, §2.2.1]. Project the innermost quantifier block first and the free-variable block last. Permute within a block, preserving dependencies and any fixed output constraints. Lift in the opposite direction. For example $\forall x\,\exists y\;(y=x)$ is true, and $\exists y\,\forall x\;(y=x)$ is false. Reversing the quantifier semantics would invalidate the check.

A distinct **whole tuple** is sufficient for the stated diversity policy. Requiring every position to change can exclude all alternatives. In case 8 the free parameter $M$ stays fixed and only $a,b,c$ permute. For a prefix of singleton blocks there may be only one legal order. If a distinct order is mandatory, return a typed inability to verify in that case. A same-order independent checker would require a separate policy decision. Different orders still share possible bugs in algebra, preprocessing and formula reconstruction.

### Ranking

Use **T1 as the inexpensive first challenger**, with deterministic final ties. At each projection step minimize lexicographically over legal variables [14–16].

1. Sum of the maximum exponent of the variable in each polynomial, the greedy **gmods** score.
2. Mean across polynomials of their mean monomial exponent of that variable, including zeros.
3. Sum of all those exponents, then stable variable identifier.

Compare means by exact integer cross products. For ranking complete permutations, record the sequence of these scores in projection order and compare the sequences lexicographically after excluding the solver’s tuple. For a three-variable block, if projection remains cheap, measure all legal orders. Compare T1 against Brown, full sotd and the following degree estimate. Brown uses maximum variable degree, maximum total degree among terms containing that variable, then the number of such terms. **sotd sums total degrees of individual monomials** over all projection sets. Summing one maximum degree per polynomial is a different metric [13, §2.1]. Brown’s projection paper is not the source of his order heuristic [14, §1]. Benchmark studies use other systems and objectives. None settles REZANOVA’s work ranking.

**An experimental score specific to this profile.** For level $k$ let $e_{kj}$ be the main-variable degrees of the actual lifting polynomials. Put

$$
C_k=1+2\sum_j e_{kj},\qquad
H_k=1+\sum_j e_{kj}+\sum_j e_{kj}^2.
$$

$C_k$ bounds the stack size [15, Eq. 2]. For a parent of field degree $D$, there are at most $1+\sum e_{kj}$ rational-sector extensions of degree $D$ and at most $e_{kj}$ sections from polynomial $j$, each of degree at most $D e_{kj}$. Hence the sum of child field degrees is at most $D H_k$, even if we overcount shared roots. This derivation assumes the stated rational-sector sampling and a complete list of lifting polynomials, including any added auxiliary polynomials.

For a candidate order in **lifting** sequence, try ranking by $\sum_{k=1}^{n} C_k\prod_{i<k}H_i$, breaking ties by sotd. It favors deferring high-degree algebraic coordinates until later. I propose it as an experimental score. It has no runtime guarantee. It ignores heights, actual real-root counts and pruning. Report order regret against the best completed admissible order on held-out examples.

### Budget and verification contract

A geometric split is sound for accepting a completed, exact verification but can squander the budget. With 100 units remaining, a first order costing 51 and all alternatives costing more than 100, a non-resumable 50/25/… schedule loses a possible success. Make order selection work count too.

Start with one deterministically ranked full attempt. Test a second policy that gives the best two legal orders small bounded probes, saves their exact states and gives remaining work to one. As an experiment, cap combined probes at 10% of remaining work. Include projection, arithmetic growth and expensive individual fibres in the comparison. Do not spend a second probe if one already verifies. If a reliable resume mechanism is unavailable, use the single ranked attempt first. A stop proves nothing. A completed disagreement is a failure and must never trigger a search for agreement.

**Verify equality of sets.** For free inputs $u$, original quantified statement $F(u)$ and returned region $A(u)$, require emptiness of

$$
\{u\mid F(u)\mathbin{\mathrm{XOR}}A(u)\}.
$$

Equivalently, the second full CAD needs a proof of truth invariance for both expressions on its common free cells, plus a check on every such cell. Preserve the original prefix when lifting $F$ and compare after truth propagation. Include exact branch semantics for returned root descriptors. An equational constraint of $F$ need not be implied by the symmetric difference. Check that any reduction used for comparison is justified. Testing only positive answer samples misses omitted components. For instance, if the true set is $x\ne0$, every sample from the proposed answer $x>0$ passes, yet the answer omits the negative half-line. A second order does not repair an incomplete comparison. Retain the independent original-row checks required by the handoff.

## Q5. Homogeneity

**Approve ordinary positive scaling with a proof of scope. Defer general weighted region reconstruction.** The argument below is a direct proof. [17] covers the underlying scaling and rational invariant machinery. I found no source giving this exact mixed-prefix CAD rewrite, so I do not attribute it to that paper.

### The three cases and mixed quantifiers

Suppose each atom, written as $p\,\bowtie\,0$, is homogeneous in the scaled variables with degree $d_p$, possibly different across atoms. Include domain guards and restrictions, and keep parameters fixed. For $v\ne0$ take $\lambda=1/|v|>0$. Then $p(\lambda x)=\lambda^{d_p}p(x)$ on those variables. **There is no odd-degree sign flip on the negative chart.** The pivot becomes $-1$ and the multiplier is positive. Parity matters only if a negative scale is used to merge the two charts.

Equality, disequality, strict and weak comparisons and Boolean combinations all survive. For $v=0$, substitute zero in the original formula and recurse only where justified. Evaluate the all-zero tuple explicitly, including degree-zero atoms. Scaling cannot recover the origin from a nonzero point.

A sufficient rule for a mixed prenex prefix is to choose the **first scaled quantified variable** as pivot, after legal within-block reordering. All other scaled variables must be bound later. Earlier variables and free parameters remain fixed. For each fixed nonzero pivot, multiplying each later scaled variable by the same positive factor is a bijection of its real domain. By induction through the remaining quantifiers, including alternating ones, the truth of the entire suffix is unchanged. Replace this pivot’s quantifier at its original scope by the conjunction of the three suffixes for $\forall$, or their disjunction for $\exists$. Leave any outer quantifiers where they are. Restricted domains must transform with their guards.

The formula $\forall x\,\exists y\;(y=x)$ demonstrates the danger. Choosing $x$ first works. Restricting $y$ to $0,\pm1$ while leaving earlier $x$ fixed fails at $x=2$.

### A stronger reduction for case 8

Write $F=ab(a^2-b^2)+bc(b^2-c^2)+ca(c^2-a^2)$ and $Q=a^2+b^2+c^2$. For fixed real $M$, the entire input is equivalent to

$$
\forall u\,\forall v\quad F(1,u,v)\le M(1+u^2+v^2)^2.
$$

The origin satisfies the inequality. Any other triple has a nonzero coordinate. Cyclically permute it to the first position, preserving both polynomials, then divide all coordinates by that coordinate. Degree four makes the multiplier positive. The reverse implication follows by restriction. **One chart suffices.** More generally a transitive symmetry group on a single uniform block and proven invariance under negative scaling allow this shortcut with a separate origin check. There is also a density argument here because a universal weak polynomial inequality holds on the closure of a dense set. That argument fails for strict inequalities, for example $x^2>0$ at zero. The symmetry proof needs no closure argument.

### Region output and weights

For free scaled coordinates $(v,z)$ and chart answers $A_+,A_-,A_0$ in the remaining coordinates, render the union

$$
(v>0\land A_+(z/v))\lor
(v<0\land A_-(z/(-v)))\lor
(v=0\land A_0(z)).
$$

For a polynomial chart atom $q$ of degree $d$ in normalized coordinates, multiply by $|v|^d$ within its guarded branch and expand or factor back into polynomial form. Preserve all independent parameters. A free pivot must stay visible in the output. For mixed free and bound scaled variables normalize by a free pivot before evaluating the suffix, keeping all earlier fixed parameters unscaled. Rebuilding this cone preserves the set and can change the cylindrical partition, sample choices and output bytes. Treat that change separately from fibre arithmetic. Do not share an unchecked normalization between solve and verifier. Verify the original problem, or independently check a permitted equivalence proof before verifying a transformed problem.

For positive integer weights $w_i$, test equality of monomial weighted degrees within each polynomial. Use $\lambda=|v|^{-1/w_v}$ and $x_i\mapsto\lambda^{w_i}x_i$. The same quantified proof works. For free regions, nonintegral ratios $w_i/w_v$ can introduce radicals. Favor a weight-one pivot or a pivot dividing all active weights. Otherwise defer until the output representation can handle this exactly. No supplied case needs the full weighted machinery.

## Q6. What the QEPCAD B comparison establishes

**The profile establishes a gap. Its cause is unmeasured.** Collins and Hong describe interleaving truth evaluation and construction [18]. Brown’s account of QEPCAD B documents conditional use of reduced McCallum projection and validated numerical lifting [19–20]. Baker documents the two sample representations and conversion procedure [2]. These facts do not establish which branches executed in version 1.74 on the eight inputs.

The draft already has truth propagation. Check separately whether the solver performs **trial evaluation before constructing a stack**. Substitute truth values of atoms already invariant on the parent and leave genuinely unresolved atoms unknown. If the Boolean formula is forced over the whole remaining cylinder, a partial solver may avoid that lift [21, §4.2]. For two mandatory equalities in the same lifting variable, a certified nonzero resultant throughout the parent excludes a simultaneous solution [21, Lemma 5]. Neither rule applies to arbitrary disjuncts. Respect the owner’s full-lifting verifier. If exact preservation of the primary cell tree is required, isolate pruning as a separate experiment.

For an honest comparison, pin the same free variables, quantifier prefix, order, domain guards, Boolean scope and answer request. Record external settings and cell counts. Compare primary solve with primary solve, and separately publish REZANOVA’s full verification and total. A program constructing one partial CAD and a program additionally checking a second full CAD face different workloads. The handoff’s optimized test profile also differs from a release build. There is no justified QEPCAD speed multiplier to quote.

## Q7. What I would implement and measure

### The eight cases as targeted experiments

The observations below concern the displayed polynomials when the indicated variable is lifted last. The profile lacks the exact expensive call sites and orders. Projection polynomials can dominate even if the input equation is linear.

| Case | Exact structure and the experiment |
| --- | --- |
| 1 | In $z$, the equation is $(x+y)z+xy-1=0$. If $x+y=0$, the constant is $-x^2-1$, so no section. Otherwise use the linear section and signed resultant rule. Test $x=-2$ with the original disjunction. |
| 2 | Put $r=x^2+y^2$. The equation is $z^2=4(x^2-y^2)-r^2$. A negative right side gives no real root, zero gives one double root and a positive value gives two simple real roots. Keep the $y=0$ guard scoped correctly. This already solved case is a regression control. |
| 3 | The equation is $(xy+x+y)z+xy=0$. If the leading coefficient vanishes, the equation has no solution unless $x=y=0$, where it is identically true. At that point the remaining rows permit $z=0$. Test that this point survives. Capture the single most expensive fibre before blaming the equation. |
| 4 | With $x\ne y$ and $x\ne-y$, compare $z(x+y)-x(x-y)$ using the sign of $(x-y)(x+y)$. Equivalently, their product must be negative. Preserve the linear-in-$z$ factors and signs. Test both pole planes and negative denominators. |
| 5 | For $r=x^2+y^2$, the quartic is $(z^2+r+3)^2-16r$. Real roots exist precisely for $1\le r\le9$. At either endpoint $z=0$ is double. In the interior there are two simple real roots. Use this as a test of even-polynomial lifting and alternate verifier orders. |
| 6 | Try a legal order lifting $y$ last, giving a linear equation $2y+z^3-3xz=0$. For $z$ last the cubic discriminant is $108(x^3-y^2)$. Test the double-root locus and the triple root at the origin. Compare both complete verifier costs where legal. |
| 7 | For $z$ last, $z=1-xy$ and the sphere impose $x^2+y^2+(1-xy)^2-2=0$. Reuse the projected compatibility condition if certified, then compute signs on the linear section. Test the multiple-constraint logic separately in the solver and verifier. |
| 8 | Measure the original and one-chart problems separately. Preserve the unreduced case in the benchmark so that preprocessing cannot conceal an expensive generic fibre. Check the exact threshold below. |

For case 3, an additional regression is $(x,y,z)=(1,1,-1/3)$. The first equation vanishes, the squared norm is $19/9<4$ and the second disjunct holds. For case 7 the origin in the $x,y$ plane does not satisfy the compatibility equation. These point tests supplement the full-set check.

### A checked independent certificate for case 8

The official shortlist states the absolute-value version [22, A6]. The handoff gives a one-sided inequality. Swapping two coordinates negates $F$ and preserves $Q$, so universal quantification over all real triples makes the two versions equivalent.

Set $S=(a+b+c)^2$ and $T=(2a-b-c)(2b-a-c)(2c-a-b)$. I derived the following certificate for this review and verified it by expanding both sides as integer polynomials. Each side has 27 nonzero monomials after collection. The difference has none.

$$
\begin{aligned}
27(81Q^4-512F^2)
&=(4S-3Q)^2\big((4S-15Q)^2+18Q^2\big)\\
&\quad+512 S T^2.
\end{aligned}
$$

Every term on the right is nonnegative. One way to derive it is to factor $F=(a-b)(b-c)(a-c)(a+b+c)$, use $54(a-b)^2(b-c)^2(a-c)^2+2T^2=(3Q-S)^3$, then factor the remaining binary quartic in $S,Q$. The witness $(a,b,c)=(\sqrt2+3,\sqrt2,\sqrt2-3)$ gives $Q=24$ and $F=162\sqrt2$, checked in $\mathbb Z[\sqrt2]$. Thus the exact returned parameter set must be

$$
\boxed{M\ge 9\sqrt2/32}
\qquad\Longleftrightarrow\qquad
\boxed{M\ge0\ \land\ 512M^2\ge81}.
$$

Check the boundary itself, values on both sides and the spurious negative branch introduced by squaring. This is a test oracle and a compact algebraic proof. Hard-coding a recognition rule for this benchmark would undermine the measurement.

### Two advanced options after the baseline

**Dynamic evaluation at a chosen real root.** If promotion still dominates, keep a square-free modulus $b$ and selected isolator over a genuine parent field. On an attempted inverse of $u$, compute $d=\gcd(b,u)$. For $d=1$ Bézout gives the inverse. For a proper divisor split into $d$ and $b/d$ and retain the unique branch containing the isolated root. On the $d$ branch the denominator is zero. On the other branch inversion is valid. If $d=b$, the denominator is zero immediately. Reduce cached expressions to the selected branch and recheck any conditional degree decisions. Each proper split decreases the degree. This can avoid complete factorization even for some children. It requires its own checked arithmetic interface. The approach has precedent in [21, §5.2]. I would defer a general tower of such quotients.

**One-sided modular certificates.** If exact gcd computation dominates, choose a fixed sequence of primes preserving denominators and degrees. Map the coefficient ring used by the input into a finite field by reducing $\mu$ and choosing a verified irreducible factor. A nonzero image of a resultant proves the original resultant was nonzero. Equivalently a degree-preserving coprime modular image proves coprimality, including the test against the derivative. A zero modular image proves nothing. Never infer a real sign from residues. This works on a localized coefficient ring with every inverted denominator checked. There is no such unital homomorphism on the entire characteristic-zero field. Add it only if the counters justify another arithmetic path.

### Implementation order and acceptance

| Gate | Change | Evidence before promotion |
| --- | --- | --- |
| 0 | Record exclusive work and worst-fibre replay inputs. Audit verification semantics and legal orders. | Same baseline outcomes and deterministic work counts on native and Wasm for the same configuration. |
| 1 | Ordinary versus Lazard bookkeeping, linear sections, sign propagation and signed resultant reuse. Independently test ranked verifier orders. | Every inferred sign agrees with an independent exact check on completed reference stacks. Cases 5–7 report solver and verifier separately. |
| 2 | Embedded parent fields, square-free gcd splitting, repaired norm selection, direct isolation and deferred promotion as separately switchable paths. | Compare the same captured fibres and full runs. Track where a full absolute minimal polynomial is still forced. Keep the small-field winner. |
| 3 | Adaptive precision, local Sturm–Tarski, deterministic caches and optional measured optimizations. | Reproduce near-zero, true-zero, coincident, degree-drop, endpoint and wrong-embedding tests, including very small budgets. |
| 4 | Ordinary homogeneity with scope checks and independent verification. | Chart-on and chart-off comparisons, case 8 threshold, origin and mixed-prefix mutations. Record any approved output changes separately. |

For each expensive call capture the canonical inputs, phase, order, level, parent path, polynomial IDs, degrees before and after specialization, coefficient heights, separate coordinate degrees, actual field degree when known, norm degree and height, isolator counts, rejected conjugates, number of gcd splits, factorization and promotion counts, peak precision, cache effects, and the reason a sign was requested. Count work at entry and exit, subtract nested charges for exclusive totals, and record unfinished work at budget exhaustion. Keep diagnostic output out of algorithm decisions.

For each configuration report verified completions under 20 billion units first, then work distribution, maximum individual fibre cost, peak storage and release time. Report stops separately. An incomplete run only gives a lower bound on required work. Keep all old recorded answers byte-stable unless an explicit change is approved. Compare native and Wasm work **within** each configuration. The purpose of changing algorithms is to change work between configurations.

**Mutation tests beyond the draft.** Drop an even multiplicity, merge two roots because intervals overlap, select the wrong conjugate, treat a square-free quotient as a field, erase a leading sign, use a Lazard residual for truth, cancel a denominator at a pole, cross quantifier blocks, omit a true component, merge positive and negative charts for an odd atom, and reuse a warm cache across runs. Each must be detected or end in a typed stop before any incorrect result is returned.

**Bottom line.** Begin with the three experiments that can change the decision fastest. Replay the worst case 3 fibre on both isolators, compare all admissible alternate verifier orders for cases 5–7, and count how often the complete stack sign sweep removes an exact sample evaluation. Use those results to decide when to promote fields and when to keep norms.

## Reading list and evidence limits

**Read first** [4, §§3.2 and 5] for norm filtering and the crossover, [21, §§5.1–5.3] for avoiding algebraic work during lifting, [8–9] for the nullification audit, [11] for the rare hard signs, and [16, Table 10] for the order experiment. Brown [3, §6.2] is especially relevant if eager primitive-element conversion is still being considered.

Locators refer to the linked versions. I give a section, table or named procedure when there is no verified theorem number. The stack sweep, order proxy, homogeneity proof, benchmark algebra and implementation policies above are derivations or proposals for this review.

1. D. S. Arnon, G. E. Collins and S. McCallum, [*Cylindrical Algebraic Decomposition I: The Basic Algorithm*](https://doi.org/10.1137/0213054), SIAM Journal on Computing 13, 1984. Checked [Purdue report 82-427](https://www.lacl.fr/~pvanier/cours/2015-2016/lm/articles/Cylindrical%20Algebraic%20Decomposition%20I-%20The%20Basic%20Algorithm.pdf), §4, especially the discussion before algorithm CAD and step 2.
2. H. Baker, [*Cylindrical Algebraic Decompositions With Monotone Cell*](https://purehost.bath.ac.uk/ws/portalfiles/portal/360721124/submit-final.pdf#page=139), University of Bath PhD thesis, 2025, §7.1.2, pp. 138–139. Primitive and extended sample points and CONVERT. This implementation account does not trace the benchmark binary.
3. C. W. Brown, [*Constructing Cylindrical Algebraic Decompositions of the Plane Quickly*](https://www.usna.edu/Users/cs/wcbrown/research/MOTS2002.1.pdf), technical report MOTS 2002.1, 2002, §§2.3, 3 and 6.2.
4. A. Strzeboński and E. P. Tsigaridas, [*Univariate Real Root Isolation in an Extension Field*](https://who.paris.inria.fr/Elias.Tsigaridas/files/st-issac-2011.pdf), ISSAC 2011, Remark 6, §3.2, Theorems 8, 10 and 11, §5 and Tables 1–4. These numbers refer to the conference paper. Also see their [ISSAC 2012 multiple-extension paper](https://who.paris.inria.fr/Elias.Tsigaridas/b2hd-st-issac-2012.html), pp. 343–350, and [2019 journal article](https://doi.org/10.1016/j.jsc.2017.12.001), JSC 92, pp. 31–51. I checked the latter two at abstract level only. Do not transfer the 2011 complexity exponents to the journal version.
5. K. Mehlhorn and M. Sagraloff, [*A Deterministic Algorithm for Isolating Real Roots of a Real Polynomial*](https://doi.org/10.1016/j.jsc.2010.09.004), JSC 46, 2011, pp. 70–90. The linked [author manuscript](https://people.mpi-inf.mpg.de/~mehlhorn/ftp/DeterministicBitstreamDescartes.pdf) is titled *A Deterministic Descartes Algorithm for Real Polynomials*. See its Algorithms 1–3 and Theorem 2.
6. A. W. Strzeboński, [*Cylindrical Algebraic Decomposition Using Validated Numerics*](https://doi.org/10.1016/j.jsc.2006.06.004), JSC 41, 2006, pp. 1021–1038. Publisher abstract checked. The author’s [Hybrid 2011 slides](https://cs.uwaterloo.ca/conferences/hybrid2011/slides/AdamStrzebonski.pdf#page=17) also discuss the role of leading coefficients and principal subresultant coefficients.
7. Wolfram Research, [*Real Polynomial Systems*](https://reference.wolfram.com/language/tutorial/RealPolynomialSystems.html), Wolfram Language documentation, sections on lifting, CADDefaultPrecision, CADZeroTest and ProveMultiplicities, consulted December 2026. Descriptions of that system’s choices, with no claim that these are a single named theorem.
8. S. McCallum, A. Parusiński and L. Păunescu, [*Validity Proof of Lazard’s Method for CAD Construction*](https://doi.org/10.1016/j.jsc.2017.12.002), JSC 92, 2019, pp. 52–69. Definition 2.6, Example 2.7, Remark 2.8, Algorithm 1 and Theorem 5.1. The [preprint](https://arxiv.org/pdf/1607.00264) also circulates with the algorithm numbered 2.12.
9. J. H. Davenport, A. Nair, G. Sankaran and A. K. Uncu, [*Lazard-style CAD and Equational Constraints*](https://arxiv.org/pdf/2302.05813), ISSAC 2023, Theorem 3.3, §4 and Theorem 4.1. Pay attention to the particular projection assumptions and point curtains.
10. B. Sturmfels, [*Solving Systems of Polynomial Equations*](https://math.berkeley.edu/~bernd/cbms.pdf#page=50), AMS CBMS 97, 2002, ch. 4, p. 44, product formula just before Proposition 4.2. The sign shortcuts are deductions from that formula.
11. W. Li and L. C. Paulson, [*A Modular, Efficient Formalisation of Real Algebraic Numbers*](https://www.cl.cam.ac.uk/~lp15/papers/Formath/LiRealAlgebraicNumbers.pdf), CPP 2016, Theorem 1 and the following bivariate sign construction.
12. J. Abbott, [*Quadratic Interval Refinement for Real Roots*](https://doi.org/10.1145/2644288.2644291), ACM Communications in Computer Algebra, 2014. [Abstract](https://arxiv.org/abs/1203.1227) checked for the simple-root convergence condition.
13. A. Dolzmann, A. Seidl and T. Sturm, [*Efficient Projection Orders for CAD*](https://andreasseidl.com/publications/DSS04a.pdf), ISSAC 2004, §§2.1 and 2.2.1 and Algorithm 1, Greedy Projection.
14. Z. Huang, M. England, D. Wilson, J. H. Davenport and L. C. Paulson, [*A Comparison of Three Heuristics to Choose the Variable Ordering for Cylindrical Algebraic Decomposition*](https://arxiv.org/pdf/1405.6082), ACM Communications in Computer Algebra 48, 2014, §§1–2. Brown most frequently selected a best cell count in this study. Average savings on quantifier-free cases could favor sotd.
15. T. del Río and M. England, [*New Heuristic to Choose a Cylindrical Algebraic Decomposition Variable Ordering Motivated by Complexity Analysis*](https://pure.coventry.ac.uk/ws/files/74267734/Post_Print.pdf), CASC 2022, LNCS 13366, pp. 300–317, §§3.1–3.2, Eqs. 1–2 and §5.
16. L. Pickering, T. del Río Almajano, M. England and K. Cohen, [*Explainable AI Insights for Symbolic Computation: A Case Study on Selecting the Variable Ordering for Cylindrical Algebraic Decomposition*](https://pure.coventry.ac.uk/ws/portalfiles/portal/79258045/1-s2.0-S0747717123000901-main.pdf), JSC 123, 2024, article 102276, Tables 8–10 and Figure 7. T1 performed best for total time and completions in their comparison. The fixed final tie-break proposed here is a modification.
17. E. Hubert and G. Labahn, [*Rational Invariants of Scalings from Hermite Normal Forms*](https://cs.uwaterloo.ca/~glabahn/Papers/HubertLabahn.pdf), ISSAC 2012, §3.2 and Theorem 4.2. Background on scaling and rational invariants only.
18. G. E. Collins and H. Hong, [*Partial Cylindrical Algebraic Decomposition for Quantifier Elimination*](https://doi.org/10.1016/S0747-7171%2808%2980152-6), JSC 12, 1991, pp. 299–328. Publisher abstract checked for the interleaving principle. See [21] for the explicit trial-evaluation lemma.
19. C. W. Brown, [*QEPCAD B — A Program for Computing with Semi-algebraic Sets Using CADs*](https://usna.edu/Users/cs/wcbrown/research/MOTS2002.2.pdf), MOTS 2002.2, §3.1, published in [ACM SIGSAM Bulletin 37(4), 2003](https://www.sigsam.org/cca/issues/issue146.html).
20. G. E. Collins, J. R. Johnson and W. Krandick, [*Interval Arithmetic in Cylindrical Algebraic Decomposition*](https://doi.org/10.1006/jsco.2002.0547), JSC 34, 2002, pp. 145–157. Publisher abstract and the explicit implementation attribution in [19, §3.1].
21. H. Iwane, H. Yanami and H. Anai, [*An Effective Implementation of a Symbolic-Numeric Cylindrical Algebraic Decomposition for Optimization Problems*](https://www.csd.uwo.ca/~mmorenom/SNC-11-file-for-ACM/p168-Iwane.pdf), SNC 2011, §4.2 Lemma 3, §§5.1–5.3, Eq. 4 and Lemma 5. Their coefficient availability depends on their projection method. Reuse only information the present projection actually provides.
22. International Mathematical Olympiad, [*IMO 2006 Shortlisted Problems*](https://math.imo-official.org/problems/IMO2006SL.pdf#page=19), Algebra A6, pp. 18–19. Official problem, factorization and sharp value. The expanded sum-of-squares identity above is a separate certificate.
