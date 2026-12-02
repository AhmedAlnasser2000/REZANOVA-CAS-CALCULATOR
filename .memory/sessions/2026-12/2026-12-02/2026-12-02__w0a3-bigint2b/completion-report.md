# Completion report — W0A-3 BIGINT2 part 2b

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

## Outcome

- **PR #42 (part 2a)** was squash-merged by the user. The branch continues with the merge of `main`.
- **`rezanova-bigint`:**
  - division: zero digits of the divisor set aside, then Knuth, Burnikel–Ziegler or a Newton reciprocal with Barrett quotients, by the shorter of divisor and quotient;
  - GCD: a digit-level Lehmer (reused buffers; the cosequence in the digit size's double-width word, cheap quotients, steps that must shrink), a matrix-tracking `reduce`, and Möller's half-GCD for `gcd` and `ext_gcd`; `ext_gcd` normalizes to Euclid's pair, so its results and `mod_inverse`'s are unchanged;
  - divide-and-conquer decimal conversion both ways, over the word-at-a-time loops;
  - allocation-free Toom-3, its squaring, Toom-32 and Toom-42 over one scratch buffer;
  - thresholds for every new tier, and the Toom ones re-measured; a tier never ahead in range is `NEVER`.
- **Tools:**
  - `tiers` gains division, GCD and conversion; forced recursive tiers split at the top;
  - the check crate's `TierCase` times any tier natively and in WebAssembly; ops 31–35;
  - `bigint-tune --set 2b` (and `--only` for re-measures); the crossover rule now forgives a dip at the largest size;
  - the WebAssembly harness checks every new tier and `ext_gcd` exactly; `fast_div`, `fast_gcd` and `fast_radix` run optimized in `test:rust-core`;
  - the op bench gains `xgcd`, `tostr` and `parse`.
- **SPIKE1 re-measured:** CAD 1.76× on Chromium (1.65× after 2a) and 2.65× on Node (2.47×); Gröbner 6.85× and 10.35×; every kernel at least 1.5×; S₅ 0.99× and 1.71×. The CAD exact-zero cases are unchanged. Results are in `benchmarks/spike1/*-bigint2b.json`.
- **Findings:**
  - part 2a's native transform crossover (20,262) was an artifact of Toom-3's sub-products crossing the pass-1 threshold;
  - Newton division and the half-GCD for plain `gcd` never pay in the measured range;
  - the first Lehmer cosequence (128-bit, checked products) was slower than step 1's in WebAssembly; the rewrite is 2.9–4.4× faster than after 2a.
- **Records:** `docs/architecture/equation/w0a3-bigint2-spec.md` §7–§12, the roadmap (2b done, the 2c row, W0C after 2c), the SPIKE1 report note, AGENTS and memory.
- **Next:** plan part 2c (the WebAssembly SIMD basecase) and the final re-measure before W0C. W0A-6 SIGNREFINE1 stays separately planned.
