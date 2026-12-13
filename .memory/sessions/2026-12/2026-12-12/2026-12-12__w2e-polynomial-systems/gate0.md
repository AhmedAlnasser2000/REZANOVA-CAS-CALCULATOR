# W2e Gate 0: where the systems route spends its work

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live


Date: 2026-12-12. Branch `claude/w2-next-gate` at 4/n (`5a7611ea`): the engine of `main` at `8f0ff82e` plus exclusive profile sections over every step of the systems route (feature `profile` only). Spec `docs/architecture/equation/w2-spec.md` §8.3, decision 57; the user asked for Gate 0 on the stopped cases (2026-12-12).

- **Command:** `cargo test --profile vectors -p rezanova-equation --features profile --test systems_measure -- --ignored --nocapture` (`gate0_suite`), the page's limits (2·10¹⁰ work units), requests from `benchmarks/equation/w2e-stress-requests.jsonl`.
- **Runs:** the 17 cases the baseline has as stopped, in four parallel shards, then the 20 that finish (or end otherwise) in a fifth, so every step's share is known on runs that complete too.
- **Unchanged engine:** every one of the 37 runs used exactly the work `baseline.jsonl` records, and the recorded vectors (base layers, polynomial decisions, responses, routes; without `profile`) match the referee. The sections change no work.
- **Times** are native seconds with four runs at once on 4 cores, so only indicative; compare work.
- **Raw:** `gate0.jsonl` (each run's exclusive work by section, inclusive sections, each pass's shape, counted events) and `raw/gate0-sections.md` (the test's verbatim reports).

## How to read the tables

Shares are percentages of each run's work, from **exclusive** sections (a section's work less the sections opened inside it), grouped by step:

| Column | Step | Sections |
| --- | --- | --- |
| G | the solver's Gröbner basis (Buchberger with Gebauer–Möller, grevlex) | `groebner` |
| P-hermite | the points: multiplication matrices, the Hermite form (traces of products of the basis monomials' matrices), its rank and signature | `zd_multiplication`, `zd_hermite`, `zd_signature` |
| P-rur | the points: the RUR (characteristic polynomial of the separating element by D + 1 determinants and interpolation, its square-free part, the powers of M_t and their traces) | `zd_rur` |
| P-eliminants | the points: each kept unknown's characteristic polynomial, square-free part and roots | `zd_eliminant`, `zd_eliminant_roots` |
| P-match | the points: the roots of f, each coordinate matched by disks, radical forms | `zd_roots`, `zd_match`, `zd_forms` |
| V-basis | the verifier: its basis with cofactors, the cofactor check, the inputs reduced, Buchberger's criterion | `groebner_tracked`, `v_cofactors`, `v_reduce`, `v_buchberger` |
| V-hermite | the verifier: its own matrices, Hermite form and signature | `v_multiplication`, `v_hermite`, `v_signature` |
| V-rur | the verifier: its RUR, g′ inverted mod f to give rᵥ = gᵥ·g′⁻¹ mod f, the separating element reproduced | `v_rur`, `v_separating` |
| V-substitute | the verifier: every input at (r₁(t), …, r_w(t)) mod f | `v_substitute` |
| V-match | the verifier: the roots of f, each claimed coordinate matched to rᵥ(τ) (`same_root`: its minimal polynomial m, m(rᵥ(t)) mod f by Horner, then disks) | `v_roots`, `v_match`, `v_same_root` |
| roots | univariate factoring and isolation wherever called | `roots_factor`, `roots_isolate` |
| rest | outside every section: reading, the quotient's normal set, the document | — |

"<1" is under half a percent; "·" is no work. **Stopped in** is the last step a stopped run reached, in the route's order.

## The 17 stopped cases

| Case | Outcome | Work | G | P-hermite | P-rur | P-eliminants | P-match | V-basis | V-hermite | V-rur | V-substitute | V-match | roots | rest | Stopped in |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| katsura-5 | stopped | 2.0·10¹⁰ | <1 | 1 | 2 | 4 | <1 | <1 | 1 | 40 | 2 | 50 | <1 | <1 | v_same_root |
| katsura-6 | stopped | 2.0·10¹⁰ | 1 | 25 | 75 | · | · | · | · | · | · | · | · | <1 | zd_rur |
| katsura-7 | stopped | 2.0·10¹⁰ | 68 | 32 | · | · | · | · | · | · | · | · | · | <1 | zd_hermite |
| katsura-8 | stopped | 2.0·10¹⁰ | 100 | · | · | · | · | · | · | · | · | · | · | <1 | groebner |
| cyclic-6 | stopped | 2.0·10¹⁰ | 39 | 25 | 36 | · | · | · | · | · | · | · | · | <1 | zd_rur |
| cyclic-7 | stopped | 2.0·10¹⁰ | 100 | · | · | · | · | · | · | · | · | · | · | <1 | groebner |
| eco-8 | stopped | 2.0·10¹⁰ | <1 | 6 | 9 | 55 | 2 | 28 | · | · | · | · | <1 | <1 | groebner_tracked |
| noon-4 | stopped | 2.0·10¹⁰ | <1 | 2 | 19 | 6 | 4 | <1 | 2 | 68 | · | · | <1 | <1 | v_rur |
| noon-5 | stopped | 2.0·10¹⁰ | <1 | 100 | · | · | · | · | · | · | · | · | · | <1 | zd_hermite |
| reimer-4 | stopped | 2.0·10¹⁰ | <1 | <1 | 1 | <1 | 1 | 1 | <1 | 83 | 13 | · | <1 | <1 | v_substitute |
| reimer-5 | stopped | 2.0·10¹⁰ | <1 | 100 | · | · | · | · | · | · | · | · | · | <1 | zd_hermite |
| chandra-6 | stopped | 2.0·10¹⁰ | <1 | 1 | 4 | 7 | 12 | <1 | 1 | 74 | · | · | · | <1 | v_rur |
| chandra-7 | stopped | 2.0·10¹⁰ | <1 | 27 | 73 | · | · | · | · | · | · | · | · | <1 | zd_rur |
| ipp | stopped | 2.0·10¹⁰ | 100 | · | · | · | · | · | · | · | · | · | · | <1 | groebner |
| d1 | stopped | 2.0·10¹⁰ | 59 | 41 | · | · | · | · | · | · | · | · | · | <1 | zd_hermite |
| bacillus | stopped | 2.0·10¹⁰ | 2 | 98 | · | · | · | · | · | · | · | · | · | <1 | zd_hermite |
| cyclic-5-c | stopped | 2.0·10¹⁰ | <1 | 1 | 2 | 3 | 16 | <1 | 1 | 3 | 2 | 71 | <1 | <1 | v_same_root |

**Every stop has one of three walls:**

1. **The solver's Gröbner basis** (3 stops): Katsura-8, Cyclic-7 and ipp never finish Buchberger (100%). It also takes 68% of Katsura-7, 59% of D1 and 39% of Cyclic-6 before they stop further on. This is the first measured demand for a faster basis (F4, modular methods): W2d's planning profile never saw a basis above 2,275 units.
2. **The quotient's linear algebra over ℚ** (8 stops): Katsura-6, Katsura-7, Cyclic-6, Noon-5, Reimer-5, Chandra-7, D1 and Bacillus stop building the Hermite form or the RUR. All three of its steps are dense D × D rational matrix work of order D⁴:
   - the Hermite form multiplies out a D × D matrix for every basis monomial, then takes D² trace products;
   - every characteristic polynomial (the RUR's, and one eliminant per unknown) is D + 1 determinants and an interpolation;
   - the RUR's traces come from D − 1 powers of M_t.

   D reaches 233 (Noon-5), 156 (Cyclic-6) and 144 (Reimer-5). Where D is small, the coefficients are large instead: Bacillus has D = 44 with a 763-bit basis, and D1 has D = 48 with a 2,113-bit basis. Eco-8's eliminants alone (eight characteristic polynomials) cost 1.1·10¹⁰ (54%).
3. **The verifier** (6 stops): Katsura-5 and the complex Cyclic-5 stop matching points (`same_root`); Noon-4 and Chandra-6 stop in its RUR; Reimer-4 stops substituting; Eco-8 stops in its tracked basis. Each had finished the points first: the solver took 3–30% of five of them, and 72% of Eco-8 (its eliminants).

## The 20 runs that end

| Case | Outcome | Work | G | P-hermite | P-rur | P-eliminants | P-match | V-basis | V-hermite | V-rur | V-substitute | V-match | roots | rest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| katsura-3 | solved | 2.8·10⁶ | 1 | 5 | 5 | 14 | 5 | 4 | 5 | 7 | 1 | 13 | 2 | 37 |
| katsura-4 | solved | 1.2·10⁸ | <1 | 3 | 4 | 4 | 7 | 2 | 3 | 20 | 2 | 50 | <1 | 6 |
| cyclic-4 | incomplete | 3.9·10⁴ | 70 | · | · | · | · | · | · | · | · | · | · | 30 |
| cyclic-5 | solved | 3.6·10⁹ | <1 | 5 | 13 | 17 | 2 | <1 | 5 | 17 | 12 | 28 | <1 | <1 |
| eco-5 | solved | 2.5·10⁶ | 4 | 5 | 5 | 20 | 5 | 26 | 5 | 7 | 1 | 5 | 2 | 15 |
| eco-6 | solved | 2.8·10⁷ | 2 | 10 | 8 | 15 | 2 | 19 | 10 | 22 | 1 | 7 | <1 | 4 |
| eco-7 | solved | 2.2·10⁹ | <1 | 2 | 2 | 3 | 1 | 12 | 2 | 66 | <1 | 11 | <1 | <1 |
| noon-3 | solved | 6.8·10⁸ | <1 | <1 | 1 | <1 | <1 | <1 | <1 | 48 | 6 | 43 | <1 | <1 |
| reimer-3 | solved | 6.1·10⁶ | 1 | 11 | 9 | 11 | 4 | 9 | 11 | 11 | 1 | 9 | <1 | 21 |
| chandra-4 | solved | 2·10⁷ | <1 | 1 | 3 | 5 | 5 | 1 | 1 | 11 | 2 | 45 | 1 | 26 |
| chandra-5 | node limit | 2.3·10⁹ | <1 | <1 | 1 | 1 | 2 | <1 | <1 | 17 | 1 | 77 | · | <1 |
| boon | solved | 9.2·10⁷ | <1 | <1 | <1 | <1 | 1 | 93 | <1 | <1 | <1 | 2 | <1 | 2 |
| heart | solved | 8.9·10⁸ | 1 | <1 | <1 | <1 | <1 | 99 | <1 | <1 | <1 | <1 | <1 | <1 |
| katsura-4-c | solved | 1.5·10⁸ | <1 | 2 | 3 | 3 | 9 | 1 | 2 | 15 | 1 | 57 | <1 | 6 |
| eco-6-c | solved | 6.5·10⁷ | 1 | 4 | 4 | 6 | 32 | 8 | 4 | 9 | <1 | 22 | <1 | 9 |
| noon-3-c | solved | 2·10⁹ | <1 | <1 | <1 | <1 | 1 | <1 | <1 | 17 | 2 | 79 | <1 | <1 |
| reimer-3-c | solved | 1.4·10⁷ | <1 | 5 | 4 | 5 | 25 | 4 | 5 | 5 | 1 | 16 | <1 | 30 |
| chandra-4-c | solved | 2·10⁷ | <1 | 1 | 3 | 5 | 5 | 1 | 1 | 11 | 2 | 45 | 1 | 26 |
| boon-c | solved | 9.2·10⁷ | <1 | <1 | <1 | <1 | 1 | 93 | <1 | <1 | <1 | 2 | <1 | 2 |
| heart-c | solved | 9·10⁸ | 1 | <1 | <1 | <1 | <1 | 99 | <1 | <1 | <1 | <1 | <1 | <1 |

Cyclic-4 is refused as a positive-dimensional system that is not triangular (39,176 units). Chandra-5 finds its 16 points and passes the verifier, then the document is refused at the 10,000-node canonical limit (spec §8.2).

## The verifier, measured

- **Its RUR is the solver's in inverted form, with far larger coefficients.** The solver keeps each coordinate as gᵥ(t)/g′(t); the verifier inverts g′ mod f and works with rᵥ = gᵥ·g′⁻¹ mod f. Largest coefficient (bits), solver → verifier:
  - Reimer-4 133 → 2,253 (×17);
  - Katsura-5 110 → 1,411 (×13);
  - Noon-3 77 → 785 (×10);
  - Katsura-4 46 → 251 (×5.5);
  - Cyclic-5 262 → 1,085 (×4.1);
  - Eco-7 88 → 286 (×3.2).

  Substitution and matching then run on these. Where both finish, V-rur, V-substitute and V-match together are 97% of Noon-3, 95% of Chandra-5, 77% of Eco-7 and 57% of Cyclic-5.
- **`same_root` costs per call, not per search.** Most calls succeed: Cyclic-5 makes 106 calls, 34 of which differ, for 1.0·10⁹ (28%); Katsura-4 makes 83 (23 differ) for 5.8·10⁷ (50%). Each call evaluates the claimed coordinate's minimal polynomial (degree up to D) at rᵥ(t) mod f by Horner over ℚ.
- **The cofactors.** The verifier's basis tracks the cofactor of every input in every basis element. It costs far more than the solver's plain basis, with the cofactor check on top:

  | Case | Plain basis | Tracked basis | Ratio | Tracked basis and check, share of the run |
  | --- | --- | --- | --- | --- |
  | Heart | 6.0·10⁶ | 7.8·10⁸ | ×130 | 99% |
  | Boon | 1.5·10⁵ | 3.3·10⁷ | ×226 | 93% |
  | Eco-8 | 8.2·10⁷ | 5.6·10⁹ (stopped) | ≥ ×69 | 28% |
  | Reimer-4 | 1.8·10⁶ | 7.9·10⁷ | ×44 | 1% |
  | Eco-7 | 5.8·10⁶ | 1.3·10⁸ | ×23 | 11% |

- **The Hermite form is computed twice.** The verifier rebuilds the matrices and the Hermite form from its own basis, with exactly the solver's work every time. That is a cost of the verifier's independence, not an accident. It is small next to the walls above except where the Hermite form is itself the wall.

## The quotient's shapes

Each pass over a zero-dimensional quotient, as far as it got (from the `profile` shape record):
- **width:** variables, an exclusion's included;
- **basis, terms, basis bits:** the reduced basis's size and its largest numerator or denominator;
- **D:** the normal set;
- **rank, real:** the Hermite form's rank and signature;
- **eliminant:** the RUR's f;
- **RUR bits:** the gᵥ and g′ (solver) or the rᵥ (verifier).

| Case | Pass | width | basis | terms | basis bits | D | matrix bits | Hermite bits | rank | real | eliminant degree | eliminant bits | RUR bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| katsura-3 | solver | 4 | 7 | 45 | 17 | 8 | 18 | 52 | 8 | 6 | 8 | 17 | 18 |
| katsura-3 | verifier | 4 | 7 | 45 | 17 | 8 | 18 | 52 | 8 | 6 | 8 | 17 | 37 |
| katsura-4 | solver | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 46 |
| katsura-4 | verifier | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 251 |
| katsura-5 | solver | 6 | 22 | 506 | 88 | 32 | 92 | 203 | 32 | 16 | 32 | 106 | 110 |
| katsura-5 | verifier | 6 | 22 | 506 | 88 | 32 | 92 | 203 | 32 | 16 | 32 | 106 | 1411 |
| katsura-6 | solver | 7 | 41 | 1970 | 156 | 64 | 156 | 262 | 64 | 32 | — | — | — |
| katsura-7 | solver | 8 | 69 | 6709 | 395 | 128 | — | — | — | — | — | — | — |
| katsura-8 | (no quotient) | — | — | — | — | — | — | — | — | — | — | — | — |
| cyclic-4 | (no quotient) | — | — | — | — | — | — | — | — | — | — | — | — |
| cyclic-5 | solver | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 262 |
| cyclic-5 | verifier | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 1085 |
| cyclic-6 | solver | 6 | 45 | 1117 | 34 | 156 | 36 | 34 | 156 | 24 | — | — | — |
| cyclic-7 | (no quotient) | — | — | — | — | — | — | — | — | — | — | — | — |
| eco-5 | solver | 5 | 11 | 78 | 7 | 8 | 7 | 14 | 8 | 4 | 8 | 17 | 20 |
| eco-5 | verifier | 5 | 11 | 78 | 7 | 8 | 7 | 14 | 8 | 4 | 8 | 17 | 30 |
| eco-6 | solver | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 42 |
| eco-6 | verifier | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 87 |
| eco-7 | solver | 7 | 30 | 724 | 22 | 32 | 22 | 35 | 32 | 8 | 32 | 83 | 88 |
| eco-7 | verifier | 7 | 30 | 724 | 22 | 32 | 22 | 35 | 32 | 8 | 32 | 83 | 286 |
| eco-8 | solver | 8 | 56 | 2762 | 48 | 64 | 48 | 55 | 64 | 8 | 64 | 180 | 186 |
| noon-3 | solver | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 77 |
| noon-3 | verifier | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 785 |
| noon-4 | solver | 4 | 28 | 443 | 15 | 73 | 15 | 84 | 73 | 15 | 73 | 308 | 312 |
| noon-4 | verifier | 4 | 28 | 443 | 15 | 73 | 15 | 84 | 73 | 15 | — | — | — |
| noon-5 | solver | 5 | 72 | 2343 | 20 | 233 | — | — | — | — | — | — | — |
| reimer-3 | solver | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 14 |
| reimer-3 | verifier | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 22 |
| reimer-4 | solver | 4 | 17 | 418 | 19 | 36 | 24 | 44 | 36 | 8 | 36 | 135 | 133 |
| reimer-4 | verifier | 4 | 17 | 418 | 19 | 36 | 24 | 44 | 36 | 8 | 36 | 135 | 2253 |
| reimer-5 | solver | 5 | 38 | 2792 | 52 | 144 | — | — | — | — | — | — | — |
| chandra-4 | solver | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 201 |
| chandra-4 | verifier | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 268 |
| chandra-5 | solver | 5 | 16 | 179 | 91 | 16 | 122 | 207 | 16 | 16 | 16 | 394 | 412 |
| chandra-5 | verifier | 5 | 16 | 179 | 91 | 16 | 122 | 207 | 16 | 16 | 16 | 394 | 847 |
| chandra-6 | solver | 6 | 32 | 583 | 120 | 32 | 145 | 265 | 32 | 32 | 32 | 831 | 851 |
| chandra-6 | verifier | 6 | 32 | 583 | 120 | 32 | 145 | 265 | 32 | 32 | — | — | — |
| chandra-7 | solver | 7 | 64 | 1928 | 159 | 64 | 199 | 359 | 64 | 64 | — | — | — |
| boon | solver | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 79 |
| boon | verifier | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 152 |
| heart | solver | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 268 |
| heart | verifier | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 379 |
| ipp | (no quotient) | — | — | — | — | — | — | — | — | — | — | — | — |
| d1 | solver | 12 | 79 | 1296 | 2113 | 48 | — | — | — | — | — | — | — |
| bacillus | solver | 10 | 37 | 1201 | 763 | 44 | — | — | — | — | — | — | — |
| katsura-4-c | solver | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 46 |
| katsura-4-c | verifier | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 251 |
| cyclic-5-c | solver | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 262 |
| cyclic-5-c | verifier | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 1085 |
| eco-6-c | solver | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 42 |
| eco-6-c | verifier | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 87 |
| noon-3-c | solver | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 77 |
| noon-3-c | verifier | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 785 |
| reimer-3-c | solver | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 14 |
| reimer-3-c | verifier | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 22 |
| chandra-4-c | solver | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 201 |
| chandra-4-c | verifier | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 268 |
| boon-c | solver | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 79 |
| boon-c | verifier | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 152 |
| heart-c | solver | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 268 |
| heart-c | verifier | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 379 |

## What Gate 0 does not show

- **Each stopped run shows only its first wall.** Removing it moves the run to the next step, whose cost is unknown until then. For example, Noon-5 would reach its RUR at D = 233, and Katsura-8 its quotient at D = 256.
- **Nothing here measures the alternatives.** The trace-form Hermite matrix, faster characteristic polynomials, multi-modular arithmetic, F4 and other certificates are untested. The outside review (decision 61) is for them.
- **Positive dimension has one case:** Cyclic-4, refused at once. The suite gives it no further measured demand (decision 60).

## Candidate builds (for the user's decision)

| Build | Stops it targets | Also speeds |
| --- | --- | --- |
| **A. The verifier's arithmetic:** keep the RUR as gᵥ/g′ (no inverse mod f); substitute and match in that form; cheaper coordinate equality | Katsura-5, Noon-4, Reimer-4, Chandra-6, Cyclic-5 (ℂ) | Noon-3, Chandra-5, Eco-7, Cyclic-5, Katsura-4 |
| **B. The quotient's linear algebra:** the Hermite form from the trace form (normal forms of bᵢbⱼ, traces of the basis); characteristic polynomials and the RUR without D + 1 determinants; possibly multi-modular with rational reconstruction and an exact check | Katsura-6, Katsura-7, Cyclic-6, Noon-5, Reimer-5, Chandra-7, D1, Bacillus | Eco-8 (eliminants), Cyclic-5, every solved case's points |
| **C. The Gröbner basis:** F4, or multi-modular Buchberger, then the walk where an order change is needed | Katsura-8, Cyclic-7, ipp | Katsura-7, D1, Cyclic-6 |
| **D. The membership certificate:** something cheaper than cofactors tracked through Buchberger | Eco-8 (after B) | Heart, Boon, Reimer-4, Eco-7 |
| **E. Positive dimension** (non-triangular) | Cyclic-4 | — |
