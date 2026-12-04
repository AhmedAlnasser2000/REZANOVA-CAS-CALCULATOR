# Completion report — GRAPH-KERNEL-ROADMAP1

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

- **Roadmap:** `docs/architecture/graphing/graph-kernel-roadmap.md`. It covers the decisions, today's TypeScript kernel, the technique per layer (§3), the evidence each part brings (§4), the build order K1–K7 (§5), open choices (§6) and sources (§8). Nothing is built.
- **Search (2026-12-04, live):**
  - emulation of directed rounding in round-to-nearest (Rump–Zimmermann 2007, Rump–Ogita–Morikura–Oishi 2016, Park–Lim–Nagarakatte 2026);
  - correctly rounded binary64 functions (CORE-MATH and its correctness notes; the ACM Computing Surveys 2025 article; RLibm-MultiRound, PLDI 2025);
  - the platform: WebAssembly has no scalar fused multiply-add (relaxed SIMD `madd` is not guaranteed fused), and Rust's `core::f64::math::mul_add` is nightly-only, so TwoProduct uses Dekker's splitting.
- **Facts from the repository:** the core crates `rezanova-bigint`, `rezanova-input` and `rezanova-integration` are `no_std`, which has no `sin`, `exp` or `ln`, so own elementary functions are needed from the start. The TypeScript kernel is about 10,500 lines.
- **Records:** `decisions.md`, the 2026-12-04 journal, the Graphing line in `current-state.md`, this report.

## Open

The four choices in the roadmap's §6 await the user.

## Verification

- `npm run test:memory-protocol`: pass.
