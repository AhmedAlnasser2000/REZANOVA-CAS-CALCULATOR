# Completion report — W0A-7 BIGINT3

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

- **PR #44 (part 2c and the review outcome)** was squash-merged by the user. The branch continues with the merge of `main`.
- **`rezanova-bigint`:**
  - Toom-4 and its squaring (`nat/toom4.rs`): points 0, ±1, ±2, ½, ∞; an interpolation of our own needing only exact divisions by 2, 4, 3 and 15; allocation-free; never inlined;
  - exact division generalized to any odd digit;
  - the truncated transform (`nat/tft.rs`) on the three-prime transform, with the padded transform kept as reference (`ntt::Variant`);
  - `Tier::Toom4` (code 3), `MUL_TOOM4`, `SQR_TOOM4` and `TFT_FILL` in every threshold set.
- **Tools:**
  - `TierCase` kinds 7 and 8 time the transform variants;
  - `bigint-tune --set 3` and `--set 3-simd`, with the confirmation-window rule and the ratios' quartiles in every record (natively and in WebAssembly);
  - the BigInt harness checks Toom-4 at its crossovers and the transform around powers of two.
- **Measurements:**
  - two passes per build;
  - the truncated transform missed the planned bar (≥ 0.97 just below powers of two: 0.74–0.99), so by user decision it runs only below a measured fill: 995 / 940 / 880 thousandths (native / plain / SIMD);
  - Toom-4 from 625 digits in WebAssembly and 781 natively, where it is now the top tier.
- **Finding:** the first A/B showed the stress case S₅ 4–6% slower in the SIMD build, although S₅ never runs Toom-4. Toom-4 inlined into the dispatcher slowed short products; `#[inline(never)]` fixed it.
- **Results:**
  - every spike case at 0.98–1.04× of part 2c's build in one process;
  - large products 1.04–1.10× and SIMD long-by-short 1.23–1.49× faster;
  - SPIKE1: CAD 1.79× Chromium, 2.48× Node.
- **Records:** `docs/architecture/equation/w0a7-bigint3-spec.md`, the roadmap (BIGINT3 done), the SPIKE1 report note, and memory.
- **Next:** the user chooses the next Wave 0 gate to plan. W0A-6 SIGNREFINE1 stays separately planned.
