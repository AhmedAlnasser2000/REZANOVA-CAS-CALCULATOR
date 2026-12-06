# Verification summary — W0B-1 part 1b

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

- **Rust:**
  - `cargo test -p rezanova-input` passes: every binding test, the corpus and the sweeps check that every text keeps its maths marked;
  - `cargo test -p rezanova-input-wasm` passes;
  - fmt and clippy are clean, native and wasm32;
  - `input-wasm-check`: 1,540 corpus rows bind as native, and the rules document reads.
- **Desktop** (`src-tauri`): 79 library tests pass, including the hidden-rules round trip. The clipboard integration test needs an X11 display, so it fails here.
- **Unit:** `vitest run`: 273 files, 2,342 tests.
- **UI:** `test:ui`: 47 files, 283 tests.
- **Static:** `tsc -b` and `npm run lint` (only a warning in Graphing that was already there); the colour ratchet (its baseline went down), file sizes, and the compartment, OOE and surface boundaries.
- **Seam 1:** still 0 unexplained. The report changed in its texts only.
- **Playwright** (built app, Chromium):
  - CI's subset, with `new-equation.spec.ts`: 14 of 14 pass, including the new panel test;
  - the MathLive prototype's suite (not in CI): 30 of 31; its marks-follow-a-moved-field test failed in the full run and passed alone 3 of 3.
- **WebKitGTK 2.52.6** (built app):
  - the panel, a warning with no raw LaTeX, beside the rows;
  - hiding works, and Ctrl+Shift+M focuses the heading;
  - Solve answers.
- **Mutation checks, 7, each caught:**
  - an unmarked LaTeX display;
  - the hidden filter ignored;
  - an error rule made hideable;
  - a rule missing from `rules.ts`;
  - the panel under the rows at 800 px;
  - warnings under rows;
  - the desktop sanitizing removed.
- **Not run:** Integration's slow lanes, Notebook suites, crusher cases.
