# Verification summary: BIGINT9 part A

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Machine: a 4-core cloud machine; Chromium 159, SIMD build. What ran here is listed; the whole project's checks run in the pull request's CI.

## The plan's conditions

| Condition | Result |
|---|---|
| Every answer of the core benchmark and every recorded answer identical, work and memory included | **Met here** in the SIMD build; the other builds in CI |
| Typed Integration at least 2× faster in Chromium, heavy at least 1.5×, no group slower | **Met:** 2.83× and 1.77× |
| No counted problem needs more than 0.5% more instructions | **Met:** the least gain is 0.6% fewer |
| The app's modules grow by no more than 1 KB | **Met:** Equation 0.5 KB smaller, Integration 3.0 KB smaller |
| All checks green | on the pull request |

## Speed

Against `main` at `706dbb1f`. The core benchmark **passed** on all 630 problems (`benchmarks/core/results-bigint9a-2026-12.json`). The instructions are counted on the same two builds.

| Group | Time | Instructions: mean / least / best problem |
|---|---|---|
| Integration, typed | **2.83×** | 3.14 / 1.33 / 5.5 |
| Integration, heavy | **1.77×** | 1.87 / 1.11 / 5.1 |
| Equation, typed | **1.13×** | 1.17 / 1.006 / 1.6 |
| Equation, heavy | **1.06×** | 1.07 / 1.01 / 1.2 |
| Graphing | 1.00× | not counted |

**Tried and left out:** a short path for comparing fractions in Equation (0.07%), and for differences there (0.1%).

## Correctness

| Check | Result |
|---|---|
| All 617 counted answers, byte for byte | identical |
| Recorded answers of both engines in the SIMD build, work and memory included | passed (at `1278b98a`; since then only the wording of `shl` and tests changed) |
| The short cuts against the general path, on numbers around every edge, on both digit sizes | passed |
| The fractions against their old steps, without limits and at every limit on work and allocation, in both engines | passed |
| `rezanova-bigint`, all tests, both digit sizes | passed |
| The SIMD module against JavaScript's BigInt | 224,572 checks passed |
| Deliberate mistakes | 32 of 32 caught; two slipped through at first and showed a gap in Equation's test. Three more from the independent review, caught now |
| The numerics session's proofs of `shl`, `shr_floor` and `is_odd` | 78 theorems pass in its check, on this code; CI runs the check |

## Reviews

- **Outside review of the plan** (Gemini): `gemini-review-check.md`. The fractions were his idea.
- **Independent review of the code:** no defect; three gaps in the tests, closed (`independent-review-part-a.md`).
- **Integration:** fine. **Equation:** fine, if the rust-core checks of the pull request pass. **Numerics:** fine (`review-request-part-a.md`).
