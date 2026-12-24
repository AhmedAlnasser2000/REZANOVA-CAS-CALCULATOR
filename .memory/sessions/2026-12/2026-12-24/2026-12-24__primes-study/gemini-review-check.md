# Gemini's review of the primes design: checked point by point (2026-12-24)

Each point was checked against the tools' sources, our own runs and a fresh search. Gemini's reply (`REZANOVA_Certified_Number-Theory_Crate_Design_Review_Reply.md`) is held by the owner, not in git. The review it answers is `gemini-review-handoff.md` in this folder.

## Confirmed, and adopted
1. **The ECPP checker needs explicit checks beyond my summary:**
   - P lies on E (mod N);
   - gcd(4a³ + 27b², N) = 1, not merely ≢ 0;
   - 1 < q < N;
   - q | m with an explicit cofactor k;
   - the Hasse condition in exact integers: r² ≤ q and (r − 1)^4 > N;
   - for Q = [k]P, gcd(Z_Q, N) = 1;
   - for [q]Q, Z ≡ 0 and **gcd(Y, N) = 1**, which rejects a (0:0:0) result modulo a prime factor.
   - Adversarial certificates must target each edge case modulo one factor of a composite N = p₁p₂.
   - This matches FLINT's checker design (a case-free chain where any exceptional case forces Z ≡ 0) and PARI's hole (equal x treated as infinity).
2. **No unverified table inside the machine-checked checker.** The checker's leaves go down to small primes by trial division (below 2^16) or short Pocklington steps. The Feitsma–Galway-derived 64-bit table stays outside the checker, for fast queries and in the untrusted prover. A proof assistant cannot check a table that covers 2^64 numbers.
3. **Schoenfeld's bound assumes RH.** Checking π(x) against it is a sanity check only, and it may be used unconditionally only in a proven range: 2657 ≤ x ≤ 1.4·10^25 by Büthe (Math. Comp. 2016), extended to 1.101·10^26 in arXiv 2109.02249 (Platt–Trudgian zero data).
   - **Gemini's citation is wrong:** it attributes the range to "Büthe, Math. Comp. 87:2467–2490 (2018)", but Büthe's 2018 paper is about ψ(x) and positivity to 10^19.
   - The bracket is wide (about 1.6·10^9 at 10^18), so it catches only gross errors, as my draft said.
4. **Relation filtering** (singletons, duplicates, cliques, structured Gaussian elimination) before block Lanczos is mandatory with double large primes. My review file left it out.
5. **Direct interval sieving without buckets is not universal.** YAFU itself chooses between direct and bucket sieving by the L2 cache size. For us the choice must be a fixed rule by input size (Gemini suggests buckets above about 70 digits), measured on our own portable code.
6. **N+1 and combined BLS before ECPP:** agreed. They are cheap, cover special forms, and also serve as fast steps inside ECPP.
7. **Strengthened BPSW (2021) as the single probable-prime test**, with a label such as "Probable prime (strengthened BPSW, 2021; not proved)".
8. **Work meter:** charge per logical operation by bit-length class (64-bit word ceilings), never by native digit count, and check budgets only at deterministic points (end of a curve, a polynomial). This fits `rezanova-bigint`'s `cost.rs` model.
9. **Deterministic randomness with ChaCha (32-bit add, xor and rotate),** identical and fast on wasm32. Philox-4x64 needs 64×64→128 products. Lemire's rejection sampling avoids modulo bias. Our crate builds its own stream derivation (no outside crates).
10. **The other gaps in the correctness plan, all adopted:**
    - BLS forgeries;
    - bit-identical SIQS matrices across digit sizes;
    - word-boundary overflow suites (2^32, 2^63, 2^64 − k, 2^128 − k);
    - canonical-root tests;
    - Gourdon at x = p², p³, p⁴ ± 1;
    - memory caps alongside work budgets (wasm32 has 4 GiB of address space, and browsers often allow less).
11. **The dependency direction must be a strict DAG.** Gemini's proposal: the primes crate stays pure-integer on bigint only, and the few float-needing parts (Rademacher partitions, analytic π(x), ball class polynomials) go in a layer above both crates. This is now the owner's choice (decision list).
12. **Unconditional class groups are much harder than PARI's GRH timings suggest.** Shanks's baby-step giant-step with a rigorously bounded L(1, χ) works to about 20–25 digits. Beyond that, unconditional verification (Biasse–Fieker–Jacobson) is hard. The roadmap must say so, since the owner ruled out GRH.

## Corrected (Gemini is wrong here)
1. **"YAFU's 32 µs per 64-bit semiprime comes from 8 curves at once in AVX-512 IFMA":** false. YAFU's own table says "The two builds run the same scalar code" (`docs/micro_tiny_edwards_plan.md` §E3; `getfactor_uecm` scalar against `getfactor_uecm_edw` scalar: 40.66 against 31.68 µs at 64 bits). So scalar micro-ECM is about 10× faster than FLINT's and PARI's rho/SQUFOF cascades in our runs (400 and 275 µs, on another CPU).
   - Gemini is right that wasm32 lacks the 64×64→128 product, which hurts micro-ECM more than SQUFOF.
   - The choice is made by measuring our own scalar code, native and wasm32.
2. **"Batch stage 1 only wins for B1 ≤ 250k; prime-by-prime PRAC wins above 10^6":** contradicted by GMP-ECM itself. Its default parametrization is a batch mode whenever the modular representation allows it, for any B1 (`parametrizations.c:449-471`), and our B1 = 10^6 run used it ("Computing batch product … B1=1000000").
   - That default also depends on GMP's word size (`GMP_NUMB_BITS == 64`, `BATCH_SQUARE`, else `BATCH_32BITS_D`), which is a portability trap we must avoid.
   - Gemini's nuance stands: cost per operation depends on the size of N, and the base point is fixed small.
3. **"EDS stage 2 is a GPU trick, slower than the polynomial stage 2 on CPUs":** contradicted by YAFU's own CPU measurements, where EDS was 1.5× faster at B2 = 10^9 and about 2× at 10^10, at similar memory (`docs/avxecm_stage2_eds_design.md` §6).
   - We agree with the order: the polynomial stage 2 first, EDS optional later, decided by our own measurement.
4. **"Primo's format omits the BLS N±1 certificates":** false. Primo's types 1 and 2 are N−1 and N+1 proofs; types 3 and 4 are ECPP (Math::Prime::Util's converter and verifier).
5. **"numerics needs primes for multi-prime argument reduction and prime-swing factorials":** overstated. Multi-prime reduction needs only a small fixed list of primes, and the numerics findings use binary splitting, not factorials. The DAG point (11 above) still stands on its own.

## Not verified (not used)
- **"Slug Factory", a Rust GNFS factoring 100–115 digits in about 4 minutes (November 2026):** no trace found.
- **`leanprover/hex-primality` (December 2026), and whether Mathlib has Hasse's bound:** not found. Checking this is part of choosing the proof tool.
- **"CUDA-MPQS" (arXiv 2610.07126) factoring RSA-155 by GPU SIQS, and "Buhrow's 2025 RSA-150 CPU QS record":** not checked; GPU-only in any case.
- **FLINT issue #2999 / PR #3017:** not checked. The behaviour itself (Miller's test at 82–256 bits with IFMA) we confirmed in the source.
- **The memory and time estimates for Gourdon at 10^20–10^24 and for our future ECPP:** plausible estimates, not measurements.
- **"Harvey–Sutherland, ANTS-XI 2014" for all Bernoulli numbers at once:** the citation looks confused (that paper is about Hasse–Witt matrices). The remainder-tree idea stands.
- **"Euler pseudoprimes to 47 bases" (arXiv 2602.21840):** not checked.
- **Gemini's name `rezanova-nt`:** a suggestion, now in the owner's decision list.
