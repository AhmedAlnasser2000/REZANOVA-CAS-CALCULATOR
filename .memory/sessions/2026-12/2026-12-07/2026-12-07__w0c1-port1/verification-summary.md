# Verification summary — W0C-1 PORT1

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

## Ran and passed

- **Rust** (`npm run test:rust-core`, every step):
  - fmt; clippy with 64-bit and 32-bit digits, wasm32 and SIMD, `-D warnings`;
  - the native tests with both digit sizes, including the vectors;
  - the spike's parity, still byte-identical;
  - the WebAssembly builds: the product module's exports, and the harness builds' parity (plain and SIMD).
  - After the outputs digest was added: fmt, clippy (native and wasm32 with `harness`), the vectors with both digit sizes, and both harness builds' parity again.
- **The vectors:** 16,791. 16,261 byte for byte, 7 by meaning, 523 float values where V8 is not correctly rounded. Work 637,784,815, allocation 150,547,812 and the outputs' digest `a3ef2bfb399cee3d` are the same natively with 64-bit and 32-bit digits and in both WebAssembly builds.
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (one warning in Graphing that was already there);
  - unit: 277 files, 2,364 tests;
  - UI: 47 files, 286 tests;
  - the loader's tests (6).
- **`npm run test:equation-engine`:** Node (the build choice, both builds' identity, the schema-7 validator on the Rust document, the memory stop, a crash) and Chromium with real workers (the same, plus Stop with the spare).
- **WebKitGTK 2.52.6** (by hand, the same test page): SIMD build, the answer, the memory stop, a crash, Stop with the next run 2 ms later.
- **Policy checks:** the Rust policy, file sizes, the colour ratchet, CI gate alignment (28 tests), memory protocol.

## Mutation checks (6 of 6 caught)

| Mutation | Caught by |
| --- | --- |
| A coefficient sign flipped in root arithmetic (the sum's shift) | the vectors |
| Bisection replaced by quadratic refinement in the referee mode | the vectors |
| The JSON writer escaping backspace as `\u0008` | the contract's writer test |
| The out-of-memory flag never set | `test:equation-engine` (the memory stop reads as a crash) |
| The ready worker not replaced after a run | the pool test (Stop) |
| One more work unit per charge with 32-bit digits | the vectors' outputs test |

## Not run

Integration's slow lanes, Notebook suites, crusher cases (standing instructions). Nothing on the Equation page changed and the app imports nothing from the loader, so the app's Playwright suites were not rerun here; CI's e2e job runs its subset on the pull request.
