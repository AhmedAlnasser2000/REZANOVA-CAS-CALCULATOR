# W2e step 5: fast exact real-root isolation (decisions 82, 97)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## What was measured before designing (2026-12-13)

**The four cases stopped in isolation** (Katsura-7, Reimer-5, Chandra-7, Bacillus) were run with the page's work limit (2·10¹⁰ units) and the three-minute ceiling: `tests/systems_measure.rs`, `GATE0_ONLY`.

**New profile sections** were added: `iso_factor` (factoring before isolation), `iso_real` (VCA), `iso_sturm` (the Sturm cross-check) and `iso_complex` (the complex catalog). They count only under the `profile` feature.

**The experiments** were throwaway switches, read from the environment and reverted afterwards:
- `EXP_NO_STURM`: no Sturm cross-check;
- `EXP_REAL_ONLY`: no complex roots in the catalog;
- `EXP_FUJI`: Fujiwara's root bound, rounded up to a power of two, in place of Cauchy's.

### 1. Today (the baseline reproduced; exclusive shares)

| Case | Outcome | Sturm check | VCA | Complex catalog | Factoring |
| --- | --- | --- | --- | --- | --- |
| Katsura-7 | stopped, 25.0 s | **83.5%** | 0.2% | not reached | 3.0% |
| Reimer-5 | stopped, 26.3 s | not reached | **74.9%** | — | 3.1% |
| Chandra-7 | stopped, 17.4 s | **46.8%** | **42.2%** | not reached | 7.7% |
| Bacillus | stopped, 20.2 s | **80.0%** (eliminants) | 1.8% | 12.3% | 3.5% |

### 2. No Sturm check

| Case | Outcome | Main cost |
| --- | --- | --- |
| Katsura-7 | stopped, 61.6 s | complex catalog 80.2% |
| Reimer-5 | stopped | VCA 74.9% |
| Chandra-7 | stopped | VCA 86.9% |
| Bacillus | verified, 7.6·10⁹; answer over the 10,000-node limit (decision 83) | complex catalog 37.4% |

### 3. No Sturm check, real roots only

| Case | Outcome | Main cost |
| --- | --- | --- |
| Katsura-7 | verified, 1.33·10¹⁰, 70.8 s; over the node limit | factoring 35.5%, matching 24.3% |
| Reimer-5 | stopped | VCA 74.9% |
| Chandra-7 | stopped | VCA 86.9% |
| Bacillus | verified, 2.4·10⁹, 7.7 s; over the node limit | factoring 36.3% |

### 4. Why VCA is slow: Cauchy's bound

The polynomials were dumped and sized. msolve 0.6.5 was run as a black box, only to time and count; the counts agree with the suite's.

| f | Degree | Coefficient bits | Real roots | log₂ Cauchy | log₂ Fujiwara | msolve |
| --- | --- | --- | --- | --- | --- | --- |
| Reimer-5 | 144 | 616 | 24 | 476 | 11 | 0.63 s |
| Chandra-7 | 64 | 1,873 | 64 | 432 | 14 | 0.12 s |
| Katsura-7 | 128 | 581 | 44 | 5 | 4 | 0.09 s |
| Bacillus | 44 | 705 | 12 | 36 | 7 | 0.05 s |

Chandra-7's eliminants are as bad (Cauchy 2⁴³²–2⁴⁶⁸, against 2¹⁴–2¹⁶). VCA walks through about 460 levels that hold no root, while each level's Taylor shift grows the coefficients by n bits.

### 5. Fujiwara's bound, no Sturm check, real roots only

| Case | Outcome | Main cost | VCA |
| --- | --- | --- | --- |
| Katsura-7 | verified, 1.22·10¹⁰, 71.1 s; over the node limit | factoring 38.7%, matching 21.6% | 3.1% |
| **Reimer-5** | **solved, 24 points, 9.47·10⁹, 14.6 s** | representation's substitution 84.2% | 0.6% |
| Chandra-7 | verified, 3.16·10⁹, 10.2 s; over the node limit | factoring 62.6% | 4.2% |
| Bacillus | verified, 1.82·10⁹, 6.9 s; over the node limit | factoring 47.2% | 3.3% |

**Conclusion:** with a tight root bound, Descartes isolation costs 0.6–4% of each case. ANewDsc's gain would come from that share alone. The work is in three exact fixes:
- the root bound;
- the Sturm cross-check, which alone exceeds 1.6·10¹⁰ on Katsura-7 and Bacillus;
- the complex catalog over ℝ.

**The isolating intervals reach the answer document** (`result.rs`: a real root's `lo` and `hi`), so a different bound changes recorded documents, though never the number.

## Decided (2026-12-13; spec decisions 99–102)

- **99.** ANewDsc is dropped from W2e. Isolation is 0.6–4% of each case once the bound is tight.
- **100.** The bound is the smaller of Cauchy's and Fujiwara's.
- **101.** The Sturm cross-check is replaced by a recheck of the Descartes certificate.
- **102.** Fujiwara's bound is rounded tightly, to 2^(k+1).
- **Correction:** the copy LaTeX includes the interval, so it changes in 19 runs. The rows on screen change in none.

## Built (commits 50/n–52/n)

- **`core/algebraic/certificate.rs`:** `Leaf`, `Certificate` and `check_certificate`.
  - The bound by p(x + 1)'s signs.
  - The tiling.
  - Each interval's count from Sagraloff–Mehlhorn's P_I, by its own Horner scheme.
  - The endpoint roots from P_I's end coefficients.
- **`core/algebraic/real_roots.rs`:** `fujiwara_bound`, `root_bound`, and the subdivision returning its certificate. Isolation checks both orientations' certificates and requires the count they prove. `sturm_real_root_count` stays as the tests' independent count.
- **`core/algebraic/root_of.rs`:** the root list split into a real part and a complex part. `real_roots_of_irreducible` and `complete_roots` keep the complete list's order of work.
- **`core/representation/root_identity.rs`:** `RootCatalog::real_roots`, and a real root's canonical index taken from the real roots.
- **`core/systems/zero_dim.rs` and `verify_zero_dim.rs`:** over ℝ, f's real roots and the eliminants' real roots only, in the solver and the verifier.
- **Profile sections (feature `profile` only):** `iso_factor`, `iso_real`, `iso_check`, `iso_complex`.
- **Tests (`certificate_tests.rs`):**
  - the bounds (x⁹ − 9; x − 32; 3x³ − 10¹²x + 1; x² − 2);
  - 240 seeded polynomials against the Sturm count;
  - the certificate of (2x − 1)(3x − 1)(x² + 1)(x + 2);
  - eleven tampered certificates;
  - the catalog's real roots and their later completion.

## Measured after the build (page limits, three-minute ceiling)

| Case | Outcome | Units | Time | Certificate check | Descartes |
| --- | --- | --- | --- | --- | --- |
| Reimer-5 | **solved, 24 points** | 9.61·10⁹ | 15.0 s | 1.2% | 0.5% |
| Katsura-7 | verified; over the node limit | 1.29·10¹⁰ | 73.1 s | 5.6% | 2.5% |
| Chandra-7 | verified; over the node limit | 3.41·10⁹ | 11.1 s | 7.5% | 3.7% |
| Bacillus | verified; over the node limit | 1.93·10⁹ | 7.4 s | 5.9% | 2.9% |

## Recorded vectors and pins

- **Changed and re-recorded:** 72 responses (37 runs), 18 decisions and 78 base vectors. Listed in `step5-changed-vectors.md`, with how each was checked.
- **Work pins:**

| Pin | Work, before | Work, after | Allocation, before | Allocation, after |
| --- | --- | --- | --- | --- |
| Base layers | 599,495,158 | 103,688,480 | 138,483,999 | 58,418,636 |
| Decisions | 23,482,619 | 22,650,124 | 15,780,483 | 15,328,349 |
| Responses | 91,051,391,916 | 90,990,674,077 | 1,517,375,646 | 1,484,936,017 |

## Planted bugs (`raw/step5-mutations.txt`)

- **First run:** 10 of 14 caught.
- **M3 and M5 survived together:** the left-end and right-end root checks covered each other. The left-end check was removed.
- **M2 (no tiling) and M6 (a count above 1) survived:** no test presented a gap, an overlap or an interval claimed at 2. The new test `gaps_overlaps_and_counts_above_one_are_refused` covers all three.
- **After 54/n:** 13 of 13 caught.

## The whole suite after step 5 (`raw/step5.jsonl`; page limits, three-minute ceiling)

- **26 solved** (24 after step 3, 25 after step 4 with Cyclic-4). Reimer-5 is new.
- **8 verified but over the 10,000-node answer limit** (decision 83). Katsura-7, Chandra-7 and Bacillus join Katsura-5, Katsura-6, Chandra-5, Chandra-6 and D1.
- **3 stopped:**
  - Katsura-8 and Cyclic-7 in step 2's representation (D = 256 and 924);
  - ipp in its rebuild over ℚ.
- **No case does more work for the same outcome** than at step 3 (`raw/step3.jsonl`).
- **The largest savings:**
  - Katsura-6: 4.71·10⁹ → 4.94·10⁸;
  - Chandra-6: 1.05·10⁹ → 1.51·10⁸;
  - Reimer-4: 6.67·10⁷ → 3.17·10⁷;
  - D1: 1.39·10¹⁰ → 5.13·10⁹.
- **Other checks:** the WebAssembly benchmark validates 363 cases, and 0 of 278 differ in both the plain and SIMD builds. The vectors lane passes 12 of 12 under both digit sizes.

## Playwright on the Equation page (decision 98; AGENTS.md's visual verification)

These ran in Chromium on the built app (`npm run build`, then `vite preview`), with a scratch spec (`e2e/scratch-w2e.spec.ts`, not committed). The screenshots are in the session scratchpad.

| Case | Time on the page | Card | Answer |
| --- | --- | --- | --- |
| Cyclic-4 | 0.2 s | Verified exactly | its two curves: w = ±1/z, x = −z, y = ∓1/z with z ≠ 0 |
| Cyclic-6 | 8.4 s | Verified exactly | 24 points |
| Eco-8 | 3.4 s | Verified exactly | 8 points: one rational, (−49, −1/7, …, −1/7), the rest roots of degree-15 polynomials |
| Reimer-5 | 17.6 s | Verified exactly | 24 points, roots of degree-36 and degree-24 polynomials |

- **Long polynomials:** each answer row scrolls sideways inside the card (`.ne-math`, `overflow-x: auto`, the existing design), so nothing is cut off. Rows, the verified line, conditions and the copy buttons render without other overflow.
- **A changed recorded run, S4** (√x + √(x+1) + √(x+2) = 5): the copied LaTeX now ends "in (0, 16)" (it was "(0, 25177/2048)"). The copied text and the rows on screen are unchanged.

## The spike's recorded answers (decision 103)

- **What failed:** the scoped Rust check stopped at `rezanova-spike`'s `cad_matches_typescript`. The spike's CAD kernel writes each real root's isolating interval.
- **The five that changed:** `cad-small`, `cad-small-zero`, `cad-medium`, `cad-heavy` and `cad-heavy-zero` differ only in the roots' `lo`/`hi`. Their polynomials, root counts and signs are identical.
- **Re-recorded:** the five lines of `benchmarks/spike1/expected.json` take Rust's output. The spike parity test passes at every size (`SPIKE_PARITY_ALL=1`).
- **Still open:** AGENTS.md's wording, to be discussed with the user at the end of this gate.

## Pre-PR checks (AGENTS.md, workspace-scoped)

- **`npm run test:rust-core`:** passed. The scope is `rezanova-equation`, `rezanova-equation-wasm` and `rezanova-spike`: 23 steps in 1,189 s, including both WebAssembly builds matching the native pins. The first run stopped at the spike's CAD parity, which is decision 103.
- **Affected TypeScript tests:** `src/lib/new-equation/runtime.test.ts` and `src/lib/modes/runtime-probes/registry.test.ts`, 10 tests, passed. Vitest's affected list also named `src/lib/calculus/new-integration/runtime.test.ts`. It was not run: it is an Integration test file, and W2e does not touch Integration (AGENTS.md).
- **`npm run test:equation-engine`:** passed. Both builds give 5,695 responses by meaning with the schema-7 validator's approval, and the browser check runs them through real workers.
- **Earlier in this step:** the vectors lane (12 of 12, both digit sizes), the WebAssembly benchmark (0 of 278 differ in both builds), Playwright, the memory protocol and the file sizes.
