// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-integration`: Integration's kernel in Rust (PORT1 onward; design in
//! `docs/architecture/calculus/integration-port-design1-spec.md`, plan in `integration-port1-spec.md`).
//!
//! Native ports of the TypeScript reconstruction kernel (`src/lib/symbolic-engine/integration/core/`), which stays
//! frozen as the parity referee. The mathematics and its results are ported exactly (normalizations, signs, order);
//! the TypeScript-specific plumbing (owner registries, forged-prototype checks, frames that emulate explicit stacks)
//! is replaced by Rust ownership. Only work and allocation budgets limit a computation (no size or degree caps).
//!
//! Layers (a module imports only lower layers):
//! - L0 [`execution`]: the metered context and typed errors;
//! - L1 [`integer`], [`rational`]: metered big integers and canonical rationals;
//! - L1 [`field`]: the exact ring and field traits every higher algorithm is generic over;
//! - L1 [`finite`]: small primes, prime fields F_p and Berlekamp's factorization over them;
//! - L2 [`fq_poly`] (PORT4 G3): TypeScript's Bezout over a field, powers modulo a polynomial, and Rabin's
//!   irreducibility evidence with its whole Frobenius chain;
//! - L3 [`fq`] (PORT4 G3): finite fields F_q, word-size F_p and towers of extensions admitted on Rabin's evidence, as
//!   flat coordinate buffers in TypeScript's element-index order;
//! - L4 [`fq_factor`] (PORT4 G3): factorization over F_q in TypeScript's order, Berlekamp's kernel split by
//!   deterministic root finding, each factor with Rabin's evidence;
//! - L4 [`alg_lattice`] (PORT4 G9): lattices over k\[x\] for any exact field k (LCM chains with their Bézout steps,
//!   Hermite forms, bases, inverses, coordinates, preimages, intersections), the field's rules supplied by the caller;
//! - L5 [`alg_hess`] (PORT4 G9): Riemann–Roch spaces by Hess's reduction over any exact field, TypeScript's steps,
//!   checked by a certificate without replaying them;
//! - L5 [`fq_lattice`] (PORT4 G3): lattices over F_q[x] (common denominators, Hermite forms, bases, coordinates,
//!   preimages) and the local row Hermite form over F_q[u]_(u), through [`alg_lattice`];
//! - L6 [`fq_hess`] (PORT4 G3): Riemann–Roch spaces by Hess's reduction over F_q, through [`alg_hess`] (unimodular
//!   transformation, recomputed weights, an invertible leading matrix);
//! - L6 [`reduced_curve`] (PORT4 G3): a curve reduced modulo a prime: its algebra, its two chart orders with their
//!   tables and discriminants, and their ideals (products, inverses, powers);
//! - L7 [`reduced_normality`] (PORT4 G3): maximality of a chart order by Trager's corollary (one radical and one
//!   idealizer for the repeated primes of the discriminant, no factoring);
//! - L11 [`reduced_class`] (PORT4 G3): divisor classes against an anchor, their sums, equality and principality,
//!   and divisor orders (TypeScript's proof; its search kept for curves without a rational place);
//! - L11 [`class_key`] (PORT4 G7): unique class keys along a rational place (Hess's maximally reduced divisors),
//!   class sums in that form, and the exact order by a hashed baby-step giant-step search;
//! - L12 [`reduced_hyper`] (PORT4 G7): class orders of divisors on reduced hyperelliptic curves through Cantor's
//!   and the balanced arithmetic, every place transported and every function kept as a principal witness;
//! - L12 [`reduced_pell`] (PORT4 G7): the order of c·(∞⁺ − ∞⁻) on a reduced split curve from the least Pell unit;
//! - L10 [`alg_model`] (PORT4 G8): Q(x) values in TypeScript's form, LCM chains, x → 1/u, and a function field's
//!   integral models on both charts, admitted by transport;
//! - L11 [`alg_order`] (PORT4 G8): orders of an integral model (multiplication tables, traces checked by Newton's
//!   identities, the trace form, the discriminant); [`alg_conditions`] (PORT4 G8): a construction's conditions with
//!   TypeScript's provenance paths, and powers of functions;
//! - L12 [`alg_basis`] (PORT4 G8): integral closures by Round 2, TypeScript's rounds and attempts step for step (residue
//!   fields, trace kernels, radical and idealizer Hermite forms);
//! - L13 [`alg_space`] (PORT4 G8): the constants as the functions regular on both charts (one system over Q);
//! - L14 [`alg_constants`] (PORT4 G8): the exact constant field of every height of a tower over Q(x) (primitive
//!   element, its minimal polynomial by TypeScript's descent, the number field, the parent's constants, conditions;
//!   degree-one levels transported), seeds screened at a rational point;
//! - L15 [`alg_curve`] (PORT4 G9): the curve over its exact constants C: θ's coordinates over C(x) (one N×N inverse),
//!   the chart orders as C\[x\] and C\[u\] lattices with their tables, traces and discriminants, certified;
//! - L16 [`alg_ideal`] (PORT4 G9): fractional ideals of the chart orders (products, inverses, intersections, powers);
//!   [`alg_residue`] (PORT4 G9): residue algebras O/pO factored over C, coefficient systems, the global functions;
//!   [`alg_models`] (PORT4 G9): the quadratic, Weierstrass, split and ramified hyperelliptic models and rational
//!   parametrizations;
//! - L17 [`alg_base_change`] (PORT4 G9): the curve over a larger constant field C′, its two levels admitted as regular
//!   extensions, its orders transported;
//! - L18 [`alg_quotient`] (PORT4 G9): values of a base change brought back over C through the relative field C′/C;
//! - L19 [`alg_place`] (PORT4 G10): the places over a base prime of C\[x\] or C\[u\] (the residue algebra factored by
//!   Trager, each residue field, the residue map's kernel and the place ideal), Σ e·f = n checked;
//! - L20 [`alg_valuation`] (PORT4 G10): polynomial orders with their Bézout certificates and valuations at places
//!   (norms, powers of the place ideal until non-membership);
//! - L21 [`alg_divisor`] (PORT4 G10): divisors combined by place equality, their sums and multiples, and principal
//!   divisors (the norm and denominator factored over C, every support prime decomposed, degree zero checked);
//! - L22 [`alg_rr`] (PORT4 G10): Riemann–Roch spaces of divisors by G9's Hess reduction, coordinates, the constant
//!   projection and principality (both rules); [`alg_local`] (PORT4 G10): local parameters, uniformizers and local
//!   expansions to a given precision;
//! - L23 [`alg_geometry`] (PORT4 G10): the canonical divisor and the genus, the curve's geometry (L(0) = C) and factored
//!   functions;
//! - L24 [`alg_reduction`] (PORT4 G10): good reduction at a prime (number reductions, reduced orders, maximality, the
//!   model, matching genus) and place integral models; [`alg_hyper_class`] (PORT4 G10): divisor classes on
//!   hyperelliptic curves over their constants (Cantor on odd models, balanced on even models, Pell at infinity);
//! - L25 [`alg_differential`] (PORT4 G11): differentials f·dx (div f + div dx), the primitive's pole bound and the
//!   complete list of places where f·dx can have poles; [`alg_hermite`] (PORT4 G11): Trager's integral-basis Hermite
//!   reduction, its congruence split by the factor common with E (one inverse) and the rest (strongly connected blocks);
//! - L26 [`alg_infinity`] (PORT4 G11): Schultz's reduction at infinity on the normal basis, layer by layer, with its
//!   obstruction witness; the reduction to simple poles; exactness decided by it;
//! - L27 [`alg_diff_residue`] (PORT4 G11): residues by evaluation at places, the residue polynomial, the residue
//!   theorem and Trager's resultant as a characteristic polynomial on O/pO;
//! - L28 [`alg_residue_split`] (PORT4 G11): residues over their splitting field and their rational relations, with the
//!   degree-zero divisors that the torsion gates decide;
//! - L29 [`alg_primitive`] (PORT4 G11): constant and root extensions, trace-log and native primitives, their
//!   derivatives in the constant quotient and the elementary evidence;
//! - L30 [`alg_genus_zero`] (PORT4 G11): genus zero: a parameter over the smallest field found (degree one, odd degree,
//!   or the anticanonical divisor's place of degree ≤ 2), the hybrid integration with logs grouped by residue, exactness
//!   on rational presentations and PORT1's root-log primitives on a curve;
//! - L31 [`alg_specialize`] (PORT4 G12): divisors specialized at a good reduction (each place's ideal reduced, its
//!   base prime square-free, the special places' valuations and the ideal's complete factorization);
//! - L32 [`alg_torsion_order`] (PORT4 G12): the only order a torsion divisor can have, from Katz's primes (the first
//!   prime's reduced order, two screens of [m]D̄ = 0 and [m/ℓ]D̄ ≠ 0; Mazur over Q in genus one);
//!   [`alg_class_double`] (PORT4 G12): whether N·D is principal over C by doubling with Hess's reduction along an
//!   anchor at infinity (one Riemann–Roch space of bounded degree per step), with the factored witness;
//! - L33 [`alg_torsion`] (PORT4 G12): torsion on any curve (Katz's primes, then the doubling at the candidate);
//!   [`alg_hyper_torsion`] (PORT4 G12): torsion on hyperelliptic models by Cantor's and the balanced arithmetic;
//! - L34 [`alg_log_term`] (PORT4 G13): the logarithmic part: the residue divisors screened on shared primes, each
//!   torsion decided by its route, the witnesses expanded and scaled, the weights, the descent from C′ to C;
//! - L35 [`alg_decision`] (PORT4 G13): whether ∫h dx is elementary, in one decision (genus zero; simple poles
//!   directly, else the reduction; the log part; a nonzero holomorphic remainder or the answer checked back);
//! - L3 [`irreducible`] (PORT4 G15a): shorter irreducibility certificates over Z (degree patterns, the large-prime
//!   factor witness with Pratt's prime certificates) and Rabin's test;
//! - L36 [`alg_proof`] (PORT4 G15a): an answer's log part over K\[β\]/(r), checked by multiplication and
//!   differentiation (C inside K, every inverse, F multiplied back);
//! - L37 [`alg_maximal`] (PORT4 G15a): maximality certificates of the chart orders (the discriminant's squarefree
//!   blocks; per block the radical by a projection identity and the idealizer by a left inverse, all modulo the block);
//! - L38 [`alg_obstruction`] (PORT4 G15a): holomorphy through the codifferents, and the infinity obstruction (a
//!   normal basis and one inconsistent linear system);
//! - L39 [`alg_certificate`] (PORT4 G15a): the self-contained proof of an algebraic answer and its check with every
//!   producer refused; the irreducibility shortcuts applied when it is built;
//! - L40 [`alg_places`] (PORT4 G15b): components of residue divisors over C′ (residue classes by idempotents over the
//!   unramified poles, ramified places by Kummer–Dedekind), their residues and their ideals by bases;
//! - L41 [`alg_residue_divisors`] (PORT4 G15b): the residue divisors certified (the poles, C exact, C → C′, the
//!   components on both charts, the rational relations, degree zero), the input of G15c's non-torsion proof;
//! - L42 [`alg_katz`] (PORT4 G15c): a prime of C′ (Rabin's evidence, a simple factor: e = 1 < p − 1) and the curve
//!   reduced there from the proof's own data (both orders' tables, G15a's maximality re-checked over F_q, the normal
//!   basis kept with its weights: good reduction);
//! - L43 [`alg_fq_class`] (PORT4 G15c): divisor classes on the reduced curve, certified by memberships and one rank
//!   (the components specialized, products, Hess's reduction steps along r·(x)∞, N·D̄ principal or not);
//! - L44 [`alg_fq_chain`] (PORT4 G15c): their producer by linear algebra over F_q (Riemann–Roch spaces as kernels, the
//!   colon, the components' integral bases by p-adic saturation);
//! - L45 [`alg_non_torsion`] (PORT4 G15c): kind 12's non-torsion reason (two primes with Katz's injectivity; a torsion
//!   bound in genus one over fields of degree at most three);
//! - L46 [`gr`] (PORT4 G15d): Galois rings GR(p^r, f), the coefficients of the curve modulo 𝔭^r (big-integer
//!   coordinates; units by Newton's iteration; the Hensel factor checked against the scaled relation);
//! - L47 [`alg_lift_curve`] (PORT4 G15d): the curve modulo 𝔭^r (C′ → GR with the ψ-trick for p in denominators; the
//!   η-table over GR\[x\], its weights kept);
//! - L48 [`alg_subspace`] (PORT4 G15d): Khuri-Makdisi subspaces over GR in systematic form (product by chosen
//!   products, division by a generating set, one function's image; the add-flip; the end test modulo p^r);
//! - L49 [`alg_route_c`] (PORT4 G15d): route C, non-torsion from one prime modulo 𝔭^r (each component's point
//!   certified over C′ by exact membership, n·D by add-flips, the end test; Hensel factors and the level climb);
//! - L50 [`alg_coleman_model`] (PORT4 G15e): Cai–Keller's good model from η (y, Q, W⁰, r, the connection M⁰ = r·G⁰
//!   and its residue matrix at ∞), exact over the constant field;
//! - L51 [`alg_de_rham`] (PORT4 G15e): H¹_dR(U) ⊃ H¹_dR(X) ⊃ H⁰(Ω¹) in Cai–Keller's boxes (residues by the
//!   projector onto the 0-eigenspace, every root of r at once), the basis and its inverse, exact;
//! - L52 [`alg_dagger`] (PORT4 G15e): S† and R† modulo p^N over GR as finite sums, and the σ-semilinear Frobenius
//!   lift by Newton's steps, certified by its two identities;
//! - L53 [`alg_padic`] (PORT4 G15e): the producer's p-adic numbers p^e·u over GR (zero at a cap, elimination
//!   pivoting on the least valuation);
//! - L54 [`alg_reduce`] (PORT4 G15e): Cai–Keller's reduction to the de Rham basis over any field (finite, infinite,
//!   final) and the exact differential of a finite-sum function;
//! - L55 [`alg_frobenius`] (PORT4 G15e): the producer's A_σ and correction functions (lift, pullbacks, reduction),
//!   A_q by σ-twisted products, and characteristic polynomials;
//! - L56 [`alg_coleman`] (PORT4 G15e): Coleman integrals of degree-zero divisors over unramified extensions of Q_p
//!   (Frobenius of points, tiny integrals, the orbit formula, one solve per divisor);
//! - L57 [`alg_moving`] (PORT4 G15e): each component moved into good discs by a function of route C's space
//!   (the residual's norm checked over C′ and at 𝔭), the factors and their Hensel lifts, the orbits' points;
//! - L58 [`alg_route_d`] (PORT4 G15e): route D, non-torsion by a certified nonzero Coleman integral (the identity
//!   F*ω = dF + B·ω checked exactly modulo p^M, Cai–Keller's bounds, the moved points, the integral and its digit);
//! - L59 [`alg_pairing`] (PORT4 G15e): the residue pairing, route C's second certificate (the class of O(D₀ − F) in
//!   H¹(X̄, O) on two charts from the end test's own residue, paired with a holomorphic form by Tate's residues);
//! - L10 [`reduced_rr`] (PORT4 G3): Riemann–Roch spaces of divisors and principality;
//! - L9 [`reduced_divisor`] (PORT4 G3): divisors on a reduced curve, valuations at places and principal divisors;
//! - L8 [`reduced_model`] (PORT4 G3): the smooth model: maximal orders, Laurent gluing, constants as the only
//!   global functions, and the genus;
//! - L8 [`reduced_place`] (PORT4 G3): the places over a prime, by TypeScript's cyclic-element search, with their
//!   ideals, ramification and residue degrees;
//! - L1 [`modular`] (PORT3 G1a): the integers modulo m, for p-adic lifting, and rational reconstruction;
//! - L1 [`quadratic`]: real quadratic fields Q(√d) and the exact real-field operations of the readability algebra;
//! - L2 [`poly`]: dense univariate polynomials, division, GCD, pseudo- and monic division;
//! - L2 [`multivariate`]: sparse multivariate polynomials, their GCD and content;
//! - L2 [`sparse`] (PORT3 G1a): the sparse helpers of multivariate factorization: division by leading terms, shifts,
//!   specialization points, the square-free decomposition in the outer variable (settled by one image when it can, 9A
//!   G2a) and integral normalization;
//! - L2 [`sturm`]: exact real-root counting by Sturm sequences;
//! - L2 [`subresultant`], [`square_free`], [`linear`]: Brown's subresultant PRS, square-free decomposition and exact
//!   linear systems;
//! - L3 [`rational_function`], [`quotient`]: rational function fields K(x), square-free quotients K[z]/(m);
//! - L4 [`cantor`] (PORT4 G5a): Cantor's arithmetic on Mumford pairs over any field (composition, classical
//!   reduction, binary multiples, every step kept, Miller's functions in factored form);
//! - L5 [`balanced`] (PORT4 G5a): balanced divisors on split even models (Galbraith–Harrison–Mireles Morales):
//!   the parts at infinity, weights, ordinary and infinity flips, normalization, sums, inverses and multiples;
//! - L4 [`pell`] (PORT4 G5b): the bounded polynomial Pell equation over any field (the continued fraction of √h,
//!   every step kept, the first constant norm or the degree cut, and its verifier);
//! - L3 [`factor`]: complete factorization over Q;
//! - L3 [`subresultant_specialization`] (PORT4 G2b): subresultant chains evaluated at a point;
//! - L3 [`poly_module`] (PORT4 G2b): the row Hermite form of polynomial matrices, TypeScript's elimination step for
//!   step, with its operations as evidence;
//! - L3 [`alg_matrix`] (PORT4 G2b): small exact matrices, inverted by TypeScript's elimination and checked exactly
//!   (a kernel vector certifies singularity);
//! - L3 [`univariate`], [`lattice`] (PORT3 G1b), [`knapsack`] (PORT4 G4b1): certified factorization over Q of
//!   univariate images (Zassenhaus up to 10 modular factors; above, van Hoeij's knapsack fed gradually, one window
//!   of digits per column, with an integral LLL, early termination and a chain of steps as evidence);
//! - L3 [`series`], [`lecerf`], [`line`] (PORT3 G1b): truncated series and Hensel lifting over Q and F_p, Lecerf's
//!   bivariate (2010) and multivariate (2007) recombinations, and his line reduction with word-size modular lifting;
//! - L3 [`mv_factor`] (PORT3 G1): multivariate factorization over Q, certified, in TypeScript's order (its choice of a
//!   point, a prime and the modular factors replayed node by node);
//! - L3 [`differential`], [`admission`]: differential fields (PORT2 G1): the [`differential::Differential`] trait, Q(x)
//!   with d/dx, one exponential t = e^{a(x)} over any differential base, and the admission of Q(x)(t);
//! - L4 [`execution_input`] (PORT2 G1): the integrand as the decision receives it, in Q(x) or Q(x)(t);
//! - L4 [`first_hermite`], [`first_residue`] (PORT2 G2a): Hermite reduction in t, and the residues and log terms of the
//!   residual (a nonconstant residue proves the integral non-elementary);
//! - L4 [`rde`], [`exp_sum`], [`exp_decision`] (PORT2 G2b): the rational Risch equation, the Laurent part integrated
//!   term by term (a Risch equation without a rational solution proves the integral non-elementary), and the
//!   exponential decision's candidate; [`first_primitive`]: an exponential answer's parts, log-term derivative
//!   certificates and conditions;
//! - L4 [`normalize`] (generalized to the exponential basis and classification in PORT2 G1), [`hermite`], [`primitive`], [`lrt`], [`decision`]: the rational decision (PORT1 G2): the
//!   integrand's normalization with its restrictions, Hermite reduction, Lazard–Rioboo–Trager and the candidate.
//! - L5 [`realform`], [`readable`]: the readability algebra (PORT1 G4): familiar ln and arctan forms (Rioboo), merged
//!   and scaled logs, and always-true conditions, proved by differentiation;
//! - L5 [`readable_exp`] (PORT2 G4): the same for exponential answers, with t = e^g as the variable of the logs in t;
//! - L7 [`contract`]: the versioned JSON boundary (problem in, result out) that the WebAssembly crate exports;
//! - test support: [`harness`], the G1 and G2 vector replay shared by the native tests and the WebAssembly harness
//!   build (nothing in the product module refers to it, so the linker leaves it out);
//! - L7 [`verify`], [`proof`]: independent verification by exact differentiation (PORT1 G3), and Rust's proof format
//!   v1 (canonical binary, bounded decoding, replay without producers);
//! - L7 [`exp_verify`] (PORT2 G3a): the same for exponential antiderivatives in Q(x)(t), with proof kind 2;
//! - L7 [`exp_certificate`] (PORT2 G3b): certificates that an exponential integrand has no elementary antiderivative
//!   (a nonconstant residue, or a Laurent coefficient's Risch equation without a rational solution), with proof kinds
//!   3 and 4.
//! - L4 [`nf_proof`] (PORT4 G2b): the number-field routines' proof records as plain data (remainder sequences,
//!   proven points, norms, Trager's factorization evidence);
//! - L5 [`alg_separable`] (9A G2c, decision 29): a level's separability by one place with coprime images;
//! - L5 [`algebraic`] (PORT4 G2a): algebraic extensions of Q and Q(x) and towers of them, one height seen as a field;
//! - L6 [`nf_prime`] (PORT4 G2a): a tower of number fields modulo a word-size prime as one simple extension
//!   (Ansari–Monagan's primitive element), with deterministic primes and tensor coordinates over Q;
//! - L6 [`nf_kron`] (PORT4 G2b): exact products over Q and its simple extensions by Kronecker substitution;
//! - L6 [`nf_modular`] (PORT4 G2a/G2b): polynomials over one prime's image, Chinese remaindering and MQRR in tensor
//!   coordinates, shared by the modular number-field routines;
//! - L6 [`alg_embed`] (PORT4 G4): embeddings between fields of towers (identity, base, lift, extension by a
//!   generator's image), TypeScript's chains;
//! - L9 [`hyper_domain`] (PORT4 G5a): registered Cantor and balanced domains over number fields (the tower's
//!   whole evidence, the square-free identity, the root naming ∞⁺), the Pell entry over number fields (G5b), and
//!   Mazur's list;
//! - L9 [`nf_present`] (PORT4 G4): primitive presentations over Q and Q(x): TypeScript's seeds judged by the
//!   characteristic polynomial from power sums and a certified square-free test, one inverse for the accepted
//!   seed, the new field admitted by construction;
//! - L9 [`nf_relative`] (PORT4 G4): number fields over embedded number fields, and minimal polynomials over a subfield
//!   (the degree guessed by a modular rank, then the relation and one inconsistency certificate);
//! - L9 [`nf_reduce`] (PORT4 G4): number fields modulo a prime (integral presentation, G3's factoring), the row unit
//!   and a value's trace and norm;
//! - L10 [`nf_split`] (PORT4 G4): splitting fields over a number field, TypeScript's route (Trager's factorization,
//!   the first nonlinear factor, the absolute presentation);
//! - L6 [`alg_derivative`] (PORT4 G2b): d/dx on towers of algebraic extensions of Q(x), checked by dual numbers;
//! - L8 [`alg_factor`] (PORT4 G2b): factorization over a tower's field by Trager's norms, in TypeScript's order, and
//!   levels over algebraic fields;
//! - L7 [`nf_norm`] (PORT4 G2b): resultants with polynomial coefficients by proven points, and Trager's norms;
//! - L7 [`nf_resultant`] (PORT4 G2b): resultants over number fields, proven by the monic remainder sequence;
//! - L6 [`nf_gcd`] (PORT4 G2a, over `nf_prime`): the monic GCD over a number field by modular images, MQRR and exact division, with
//!   one prime's degree evidence;
//! - L4 [`tower_derivative`] (PORT3 G5a): a tower derivative's evidence and its check by dual numbers; every producer
//!   refuses to run once the context forbids producers ([`execution::Ctx::forbid_producers`]), for replay.
//! - L12 [`symbolic_constants`] (9A G1): the field Q(c₁, …, c_k) of symbolic constants as a base of algebraic towers
//!   (the twin of Q(x): flat elements at arity k, the constants a tower's innermost variables), with every base trait
//!   but an ordering.
//! - L12 [`sc_image`] (9A G2a): a tower over the constants modulo a word prime at a point, with the monic Euclidean
//!   algorithm over it and zero divisors split by the Chinese remainder theorem;
//! - L12 [`sc_gcd`] (9A G2a): the GCD over Q(c₁, …)(α₁, …) by Javadi and Monagan's sparse modular GCD with Javadi's
//!   corrections (MQRR, single scaling, transposed Vandermonde systems), unproved;
//! - L12 [`sc_coprime`] (9A G2a): its certificate (exact cofactors and coprimality witnesses, checked without
//!   producers), and Yun's square-free decomposition over Q(c₁, …)(α₁, …) certified by one witness.
//! - L12 [`rel_ring`], [`rel_bounds`], [`rel_place`], [`rel_hensel`], [`rel_lift`], [`rel_knapsack`], [`rel_factor`]
//!   (9A G2b):
//!   Integration's own relative van Hoeij factoring over a simple number field (decisions 18, 23 and 24): the
//!   integral presentation Z[θ], exact bounds with no numerics, degree-one places and degree patterns, the lifted
//!   levels and reconstruction lattice, the knapsack fed gradually with its one-matrix stage certificate, and the
//!   route with Trager's norms as the fallback.
//! - L12 [`ef_point`], [`ef_series`], [`ef_recombine`], [`ef_lift`], [`ef_patterns`], [`ef_factor`], [`ef_route`]
//!   (9A G2c): efactor over fields with algebraic levels over the symbolic constants (decisions 19 and 25–31): the
//!   presentation over Q(c), good points and degree patterns at places of K, truncated series over L in the constants'
//!   offsets, Hensel lifting one constant at a time with the earlier ones interpolated, recombination (subsets, then
//!   Systems A and B), the certificate by the good-point theorem, and the engine's entry (Yun, then efactor per part,
//!   Trager's norms for the rest).
//! - L2 [`coprime_base`] (9A G1): natural coprime bases of positive integers by factor refinement (no integer
//!   factoring), each input's exponents multiplied back as the certificate;
//! - L4 [`integer_hnf`] (9A G1): the Hermite normal form over Z with both transformations, checked by two products
//!   and the form;
//! - L5 [`root_relations`] (9A G1): Zheng's exact generic branch: roots of one polynomial proved multiplicatively
//!   independent, or no verdict;
//! - L13 [`constant_symbols`] (9A G1): the symbol table of the symbolic constants (sources, provenance, exact relations
//!   and normal forms, refinement with its substitution), checked without producers.
//! - L14 [`constant_nonzero`] (9A G1): the per-step certifier: an element of Q(c) (or of Q(c)(α), through its norm)
//!   proved nonzero at the true values by a tiered certificate checked without producers, or assumed;
//! - L15 [`constant_obligations`] (9A G2a): decision 22's typed obligations beyond nonzero (not an integer, not
//!   rational, Q-linearly independent, algebraically independent), each proved by a certificate checked without
//!   producers, or assumed;
//! - L16 [`constant_conditions`] (9A G1, typed in G2a): a run's record of the obligations it relied on, each proved or
//!   assumed, saying whether "not elementary" may be given and which provisos an answer states, verified as a whole
//!   without producers.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod admission;
pub mod alg_base_change;
pub mod alg_basis;
pub mod alg_certificate;
pub mod alg_class_double;
pub mod alg_coleman;
pub mod alg_coleman_model;
pub mod alg_conditions;
pub mod alg_constants;
pub mod alg_curve;
pub mod alg_dagger;
pub mod alg_de_rham;
pub mod alg_decision;
pub mod alg_derivative;
pub mod alg_diff_residue;
pub mod alg_differential;
pub mod alg_divisor;
pub mod alg_embed;
pub mod alg_factor;
pub mod alg_fq_chain;
pub mod alg_fq_class;
pub mod alg_frobenius;
pub mod alg_genus_zero;
pub mod alg_geometry;
pub mod alg_hermite;
pub mod alg_hess;
pub mod alg_hyper_class;
pub mod alg_hyper_torsion;
pub mod alg_ideal;
pub mod alg_infinity;
pub mod alg_katz;
pub mod alg_lattice;
pub mod alg_lift_curve;
pub mod alg_local;
pub mod alg_log_term;
pub mod alg_matrix;
pub mod alg_maximal;
pub mod alg_model;
pub mod alg_models;
pub mod alg_moving;
pub mod alg_non_torsion;
pub mod alg_obstruction;
pub mod alg_order;
pub mod alg_padic;
pub mod alg_pairing;
pub mod alg_place;
pub mod alg_places;
pub mod alg_primitive;
pub mod alg_proof;
pub mod alg_quotient;
pub mod alg_reduce;
pub mod alg_reduction;
pub mod alg_residue;
pub mod alg_residue_divisors;
pub mod alg_residue_split;
pub mod alg_route_c;
pub mod alg_route_d;
pub mod alg_rr;
pub mod alg_rupture;
pub mod alg_separable;
pub mod alg_space;
pub mod alg_specialize;
pub mod alg_subspace;
pub mod alg_torsion;
pub mod alg_torsion_order;
pub mod alg_valuation;
pub mod algebraic;
pub mod balanced;
pub mod cantor;
pub mod class_key;
pub mod coefficients;
pub mod compact;
pub mod conditions;
pub mod constant_conditions;
pub mod constant_nonzero;
pub mod constant_obligations;
pub mod constant_symbols;
pub mod contract;
pub mod coprime_base;
pub mod decision;
pub mod differential;
pub mod ef_factor;
pub mod ef_lift;
pub mod ef_patterns;
pub mod ef_point;
pub mod ef_recombine;
pub mod ef_route;
pub mod ef_series;
pub mod execution;
pub mod execution_input;
pub mod exp_certificate;
pub mod exp_decision;
pub mod exp_sum;
pub mod exp_verify;
pub mod factor;
pub mod field;
pub mod finite;
pub mod first_hermite;
pub mod first_primitive;
pub mod first_residue;
pub mod fq;
pub mod fq_factor;
pub mod fq_hess;
pub mod fq_hyper;
pub mod fq_lattice;
pub mod fq_order;
pub mod fq_poly;
pub mod gr;
pub mod harness;
pub mod hermite;
pub mod hyper_decision;
pub mod hyper_domain;
pub mod integer;
pub mod integer_hnf;
pub mod integer_roots;
pub mod irreducible;
pub mod knapsack;
pub mod lattice;
pub mod lecerf;
pub mod limited;
pub mod line;
pub mod linear;
pub mod log_admission;
pub mod log_decision;
pub mod log_polynomial;
pub mod log_relations;
pub mod lrt;
pub mod modular;
pub mod multivariate;
pub mod mv_factor;
pub mod nf_gcd;
pub mod nf_kron;
pub mod nf_modular;
pub mod nf_norm;
pub mod nf_present;
pub mod nf_prime;
pub mod nf_proof;
pub mod nf_reduce;
pub mod nf_relative;
pub mod nf_resultant;
pub mod nf_split;
pub mod normalize;
pub mod param_rde;
pub mod pell;
pub mod poly;
pub mod poly_module;
pub mod primitive;
pub mod proof;
pub mod quadratic;
pub mod quotient;
pub mod rational;
pub mod rational_function;
pub mod rde;
pub mod readable;
pub mod readable_exp;
pub mod realform;
pub mod reduced_class;
pub mod reduced_curve;
pub mod reduced_divisor;
pub mod reduced_hyper;
pub mod reduced_model;
pub mod reduced_normality;
pub mod reduced_pell;
pub mod reduced_place;
pub mod reduced_rr;
pub mod rel_bounds;
pub mod rel_factor;
pub mod rel_hensel;
pub mod rel_knapsack;
pub mod rel_lift;
pub mod rel_place;
pub mod rel_ring;
pub mod restrictions;
pub mod root_relations;
pub mod sc_coprime;
pub mod sc_gcd;
pub mod sc_image;
pub mod series;
pub mod sparse;
pub mod square_free;
pub mod sturm;
pub mod subresultant;
pub mod subresultant_specialization;
pub mod symbolic_constants;
pub mod tower;
pub mod tower_admission;
pub mod tower_conditions;
pub mod tower_decision;
pub mod tower_decision_check;
pub mod tower_derivative;
pub mod tower_factor;
pub mod tower_field;
pub mod tower_level;
pub mod tower_poles;
pub mod tower_rde;
pub mod tower_rde_check;
pub mod tower_rde_solve;
pub mod tower_relations;
pub mod tower_spde;
pub mod univariate;
pub mod verify;
pub mod zmv;
