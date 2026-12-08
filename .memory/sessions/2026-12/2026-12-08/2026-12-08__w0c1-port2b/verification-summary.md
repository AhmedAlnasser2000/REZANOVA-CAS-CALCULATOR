# Verification summary — W0C-1 PORT2b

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

- **Rust** (`npm run test:rust-core`, every step, exit 0):
  - the policy and its tests; fmt; clippy with 64-bit and 32-bit digits, wasm32 and SIMD, `-D warnings`;
  - the native tests with both digit sizes: PORT1's base vectors and PORT2a's decision vectors (unchanged), the 1,040 response vectors and the 2,904 route vectors, and the unit tests of `rezanova-contract`, `rezanova-display` (86 TypeScript printer cases) and `rezanova-equation`;
  - the WebAssembly builds: the product module (8 functions, its memory and `req_preview` imported, no harness text, an answer with its preview first, a route not ported yet answered as PORT1 did), and both Equation harness builds replaying all four vector sets with the native tallies and digests.
- **The response vectors:** 1,039 byte for byte, 1 by meaning (L1257/complex); all 1,040 equal by meaning in the product mode. Work 390,004,162, allocation 178,451,247 and the outputs' digest `2a153d00ebd78035` are the same natively with 64-bit and 32-bit digits and in both WebAssembly builds.
- **The routes:** 2,261 the same as TypeScript, 643 needing the CAD check first, natively and in WebAssembly.
- **`npm run test:equation-engine`:** Node, both product builds: 1,040 responses by meaning, each document approved by the schema-7 validator, 532 previews exactly where the referee gave them, seven routes outside the share not ported yet; the memory stop and a crash typed. Chromium with real workers: the same 1,040, each preview posted before its answer, in about 14 s.
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (the one Graphing warning that was already on `main`);
  - unit (`npm run test:unit:ci`): 278 files, 2,371 tests;
  - UI (`npm run test:ui`): 47 files, 286 tests;
  - the loader's own tests (the host with two hand-built modules, the pool's preview order and Stop).
- **Policy checks:** the Rust policy, file sizes (no cap raised; the largest new file is `presentation/layout/mod.rs`, 1,115 lines), CI gate alignment, memory protocol.
- **The benchmark** (not CI, 2026-12-08): whole responses TypeScript 7.0 s, native 2.6 s, WebAssembly 4.0 s; median request 2.95× faster in WebAssembly; 79 slower (70 refusals under 6 ms, 9 polynomial runs at 0.77–0.98×).

## Mutation checks (8 of 8 caught)

| Mutation | Caught by |
| --- | --- |
| The node limit at 10,001 | the document builder's test |
| Replay skipping the set comparison | the replay test (added: the vectors cannot reach it) |
| Negative bases printed without brackets | the printer's TypeScript cases |
| A decimal rounded half-down | the response vectors (x = ±1/128, added) |
| The router's constraint check ignoring `abs` | the route and response vectors |
| The preview sent after verification | the preview test (added) |
| The request check accepting 51 digits | the request-check test and the response vectors |
| A row note given to the next row | the rows test and the response vectors (the `rows/…` checks, added) |

Dropping only the printer's `signed(…).negative` clause changes nothing: every negative base already prints below atom precedence (both engines).

## Not run

- Integration's slow lanes and Notebook's suites (standing instruction).
- WebKitGTK by hand: the loader's change is the preview message, which Node and Chromium cover.
- The corpus crusher cases (standing instruction).
