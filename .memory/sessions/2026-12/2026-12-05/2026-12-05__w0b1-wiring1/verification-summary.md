# Verification summary — W0B-1 WIRING1 part 1a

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

## Checks (2026-12-05, Rust 1.100.1, Node 24)

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-input -p rezanova-input-wasm`, 64-bit and 32-bit digits | pass (`units_wait_for_the_units_wave` and the bracket cases among them) |
| `cargo fmt --all --check`; clippy `-D warnings`, workspace and wasm32 | pass |
| The input module's corpus check, plain and SIMD builds | pass (1,540 rows bind as native) |
| Rust core policy | pass |
| Seam 1 through the bridge (pinned test and report) | 1,397 same, 110 unread, 9 explained, 11 new-only, 13 today-only, 0 unexplained |
| `test:unit` (without Integration's slow lanes and Notebook) | 272 files, 2,355 tests pass |
| `test:ui` | 46 files, 269 tests pass |
| Playwright, Chromium, built app: `e2e/new-equation.spec.ts` | 5 of 5 (three new) |
| Keys typed at once (click, Shift+Enter, `where `, click inside text), and the same test with the fix removed | pass; fails without it (field `""`) |
| WebKitGTK 2.52.6 focus timing after a press and after `focus()` | 0 ms with the fix, 65 ms without |
| Playwright: canaries; persistence, History and Guide; the MathLive prototype | 2; 8; 31 pass |
| After the focus fix: `test:ui`; canaries; CI's browser smoke | 269 tests; 2; 7 pass |
| WebKitGTK 2.52.6 smoke through G2's runner | the built app binds, solves x² = 4 and the diode |
| Mutation checks: `where` dropped; constant not positive; `let` parameters swapped; declared unknowns ignored; runtime importing the test reader | all five caught |
| `tsc -b`, ESLint, stylelint, colour ratchet, file sizes, CI alignment, seam selector, clipboard contract, placeholders, feature probes, canary registry, boundaries | pass (ESLint: one existing Graphing warning) |
| `npm run build` from a clean generated directory; bundle report | pass; sizes in the specification's §8 |
| `tools/cloudflare-build.sh` with Rust present and from an empty home | pass |
| `test:memory-protocol` | pass |

## Not run

- Integration's slow lanes and the full `npm run test:rust-core` (the owner's rule: not waited on locally); every step touching the changed crates was run directly, and CI runs the rest.
- Notebook suites (left out until Notebook is rebuilt) and crusher cases.
