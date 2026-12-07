# Verification summary — W0B-2 CONTRACT1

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

- **Rust:**
  - `cargo test -p rezanova-input -p rezanova-input-wasm`: 91 tests, including the build identity and the fingerprint;
  - fmt, and clippy native and wasm32 with `-D warnings`;
  - `input-wasm-check`, including the build identity against today's sources.
- **Seam 1:** 1,397 same, 9 explained, 0 unexplained.
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (one warning in Graphing that was already there);
  - unit: 275 files, 2,358 tests;
  - UI: 47 files, 286 tests;
  - `test:result-contract`: 11 files, 105 tests.
- **The proof:** the stored problem round trip over all 1,540 corpus rows and 7 multi-row problems under both Solve for choices; the largest record is under 16 KB.
- **Policy checks:** file sizes, the colour ratchet, CI gate alignment, memory protocol.
- **Playwright** (built app, Chromium): `new-equation.spec.ts` and CI's subset, 15 of 15.
- **WebKitGTK 2.52.6** (built app): a solve verifies with the record in the request.

## Mutation checks (6 of 6 caught)

| Mutation | Caught by |
| --- | --- |
| An origin cut down to its kind | the round-trip test (the validator refuses it) |
| The validator accepting an extra key on a name | the contract test |
| The solver not copying the record | the solver test |
| Solve for stored as the resolved list | the runtime test |
| The comparison ignoring the notes | the round-trip test |
| The build identity skipping a source tree | the Rust fingerprint test |

## Not run

Integration's slow lanes, Notebook suites, crusher cases (standing instructions).
