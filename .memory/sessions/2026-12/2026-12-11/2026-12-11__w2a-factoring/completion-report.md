# Completion report — W2a the factoring base

Date: 2026-12-11. Specification: `docs/architecture/equation/w2-spec.md` (§2, §3, §4).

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## What was asked

W2's first gate (plan approved, user decisions 2026-12-11):
- profile L430 over ℂ, the run W2 claims;
- LLL, both the exact integral one and L², kept by measurement;
- van Hoeij's recombination for factoring in one variable over ℤ, with Zassenhaus kept below a measured threshold;
- a handoff to Gemini first; then certified interval cuts, pre-steps only for large r, and a factorization cache (the user's choices on the review).

The user then asked to finish the gate, checking the new workspace-scoped verification policy (AGENTS.md, #101) before the pull request.

## What was built

- **The profile** (a test-only `profile` feature): work tallied by the calling algorithm, each factorization's degree, modular factors and subsets; callgrind for the time side (`profile.md`).
- **The factoring base:** our own multiprecision float with intervals; the exact integral LLL; L²; the certified cut; van Hoeij's recombination (CLDs with a bound n·‖f‖₁ derived here, lazy lifting to exactly p^a, every partition proved by exact division); the large path (deflation, ten primes with Musser's degree sets, Zassenhaus or van Hoeij); a cache of factorizations per run (spec §4.1).
- **Tests:** the property tests of both LLLs, the cut, the float, Hensel lifting to any exponent, van Hoeij against Zassenhaus and against factorizations known by construction (Swinnerton-Dyer, cyclotomic, non-monic, unbalanced), and the large path against today's; all on a finite work budget.
- **Measurements:** `tests/factoring_measure.rs` (spec §4.2) and the profile of L430 over ℂ (spec §4.3).
- **Benchmark:** three cases, approved by the user.

## Results

- **No recorded answer changed:** all 23,018 recorded vectors give byte-for-byte the same output as on main.
- **Speed:** above about 16 modular factors van Hoeij wins by an order of magnitude or more, and it alone finishes S₆ and S₇; the benchmark's S₅·S₃ = 0 drops from 238 s to 4.4 s.
- **L430 over ℂ:** its degree-400 factorization now finishes (6.1·10⁹ units). The run still stops, in real-root isolation, and stays parked.
- **The finding:** S₆(x) = 0 is factored in 3.3 s, then its answer exceeds the canonical result's 10,000-node limit.

## User decisions on the results (2026-12-11)

- Re-pin the cache's work pins.
- All three benchmark cases; S₅·S₃ = 0 a weaker form; S₆ a fail with the node limit as an open question.
- L² stays, off by default; removed later only with the user's approval.

## Left open

See the specification's §4.6 and `.memory/open-questions.md`: the node limit; L430 over ℂ (W4, W5); the threshold R; Gemini's unread sources; L² in W2b.
