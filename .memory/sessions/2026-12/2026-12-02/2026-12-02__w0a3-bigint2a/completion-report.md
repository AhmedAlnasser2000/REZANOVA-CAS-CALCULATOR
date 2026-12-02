# Completion report — W0A-3 BIGINT2 part 2a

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

- **PR #41 (W0A-2 SPIKE1)** was squash-merged by the user. The branch continues with the merge of `main`.
- **`rezanova-bigint` fast multiplication:**
  - Karatsuba and its squaring;
  - Toom-3 and its squaring;
  - Toom-32 and Toom-42;
  - block splitting;
  - a three-prime NTT with Garner reconstruction;
  - the dispatcher with per-digit-size thresholds;
  - zero digits at the bottom set aside before a tier is chosen.
- **Tools:**
  - a hidden `tiers` API;
  - check-crate ops 28–30 and the raw timing exports;
  - the `bigint-tune` binary and `tools/bigint-tune.mjs` (two passes, evidence in `benchmarks/bigint2/`);
  - the op bench extended (65,536 bits and a 16:1 shape);
  - the spike runners and report gained suffix and compare modes.
- **SPIKE1 re-measured:** CAD went from 1.18× to 1.65× on Chromium and from 1.67× to 2.47× on Node, and every kernel is at least 1.5×. Results are in `benchmarks/spike1/*-bigint2a.json`.
- **Records:** `docs/architecture/equation/w0a3-bigint2-spec.md`, the roadmap (with W0A-3 split into 2a and 2b), AGENTS and memory.
- **Next:** plan part 2b. W0A-6 SIGNREFINE1 stays separately planned.
