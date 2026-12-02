# Verification summary — W0A-2 SPIKE1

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

## Checks

- **Parity:**
  - All 14 cases give output byte-identical to TypeScript's in `spike-native --check-only`, in every Node and Chromium engine run (checked before and after timing), and in `tools/spike1/wasm-parity.mjs`.
  - `expected.json` reproduces byte for byte after rebuilding the TypeScript bundle (md5 `e1901ccb…`).
- **`npm run test:rust-core` passes:**
  - the policy;
  - fmt;
  - clippy for 64-bit digits, 32-bit digits and wasm32;
  - workspace tests with 64-bit digits;
  - `rezanova-bigint`, `rezanova-equation` and `rezanova-spike` tests with 32-bit digits: 17 ported unit tests, the harness tests, parity on the small and medium cases, and the peak-heap test;
  - the WebAssembly builds;
  - 145,791 BigInt checks;
  - WebAssembly parity on 8 cases.
- **Mutation checks:**
  - flipping the refinement's bisection branch fails `cad_matches_typescript`;
  - changing the equal-degree generator's seed fails `factor_matches_typescript`.
- **Gates:**
  - `test:file-sizes`;
  - `test:ci-gate-alignment`;
  - ESLint on the new TypeScript and tools;
  - `tsc -p tsconfig.app.json --noEmit`;
  - the Equation core guards `no-caps.test.ts` and `isolation.test.ts`;
  - the memory validator.
- **Timing** ran only locally, never in CI:
  - Node 24.22.3 and native in one run;
  - headless Chromium 158 afterwards, on its own;
  - the op bench after both.
- **Integration:** no Integration test files were run.
