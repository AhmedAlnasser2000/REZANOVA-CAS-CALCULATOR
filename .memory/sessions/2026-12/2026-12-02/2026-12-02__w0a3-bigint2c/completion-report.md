# Completion report — W0A-3 BIGINT2 part 2c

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

- **PR #43 (part 2b)** was squash-merged by the user. The branch continues with the merge of `main`.
- **The gate check passed:** the `core::arch::wasm32` intrinsics the kernels use are safe functions with `simd128`; only raw-pointer loads and stores are `unsafe`, and the kernels avoid them. `rezanova-bigint` stays `forbid(unsafe_code)`.
- **Two WebAssembly builds:**
  - plain, and SIMD (`-C target-feature=+simd128`, built into `crates/target/simd/`), with identical results;
  - chosen at load time by `WebAssembly.validate` on a minimal SIMD probe module, in the spike harness and the checks only (the product's loader comes with W0C);
  - `tools/wasm-builds.mjs` holds the environments and paths; the spike tools take `--wasm plain|simd` and record `wasmBuild`.
- **Kernels** (`nat/lanes.rs`, `nat/ntt.rs`):
  - the SIMD multiplication and squaring basecase (product scanning in four-column blocks) were built, tested, measured at 0.52–0.66× of the scalar basecase where they would run, and removed;
  - the transform's four-lane Montgomery butterflies, pointwise products and scaling were kept: 1.55–1.90× of the scalar transform. They are `Tier::NttSimd` (code 7), the SIMD build's only transform.
- **Thresholds:** the SIMD build's full set was measured in two passes (`tuning-2c-*.json`, Toom-32 re-measured). By user decision, it ships the plain build's constants for the tiers that run the same scalar code and its own transform crossover (1,922 digits; 7,384 plain).
- **Tools:**
  - the check module reports its build (op 36);
  - the BigInt harness checks the four-lane transform in the SIMD module and its refusal in the plain one;
  - `test:rust-core` adds the SIMD clippy, build, BigInt check and spike parity;
  - `bigint-tune` gains `--wasm simd` and the sets `2c-keep` and `2c`;
  - the timing tools refuse any Node but `package.json`'s 24.
- **SPIKE1 re-measured with the SIMD build** (picked at load time on both engines): CAD 1.91× on Chromium and 2.61× on Node; Gröbner 6.46× and 9.72×; every kernel at least 1.5×; S₅ 0.89× and 1.38×. Results are in `benchmarks/spike1/*-bigint2c.json`, and the superseded run with the SIMD build's own constants in `*-bigint2c-ownset.json`.
- **Findings:**
  - the WebAssembly SIMD basecase loses to V8's scalar 64-bit multiply: building lanes from digits, splitting products into halves and keeping four accumulators cost more than the widening multiplies save;
  - the compiler turns widening multiplies with a known or loop-invariant splat, or with split halves of one vector, into slow 64-bit lane multiplies; closures spill accumulators;
  - the SIMD build's own constants for the near-parity scalar tiers moved with the noise and made the CAD exact-zero cases 8–14% slower; with the plain constants every spike case is at parity, and large products are 1.2–1.85× faster.
- **Records:** `docs/architecture/equation/w0a3-bigint2-spec.md` §1 and §13–§19, the roadmap (2c done; the next Wave 0 gate is the user's choice), the SPIKE1 report note, AGENTS and memory.
- **Next:** the user chooses the next Wave 0 gate to plan. W0A-6 SIGNREFINE1 stays separately planned.
