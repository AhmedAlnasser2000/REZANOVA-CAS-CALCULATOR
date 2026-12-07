# Verification summary — W0B-1 part 1c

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
  - `cargo test -p rezanova-input -p rezanova-input-wasm` (the corpus, the sweeps, the contract pin re-pinned in texts only);
  - `cargo fmt --all --check`, and clippy native and wasm32 with `-D warnings`;
  - the module rebuilt, and `input-wasm-check` (1,540 rows as native).
- **Seam 1:** 1,397 same, 110 unread, 9 explained, 11 new-only, 13 today-only, 0 unexplained.
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (one warning in Graphing that was already there);
  - unit: 273 files, 2,342 tests;
  - UI: 47 files, 285 tests, including the two new panel cases (no hint for typed spaces; a display command named in words);
  - the MathLive freeze test.
- **Policy checks:** the colour ratchet (`new-equation.css` leaves the baseline at 0 and 0), file sizes, CI gate alignment, memory protocol, the theme tools' tests.
- **Playwright** (built app, Chromium):
  - `new-equation.spec.ts` with the new 1c test, and CI's subset (History persistence, Guide): 15 of 15;
  - `graphing-gpu-diagnostics.spec.ts` (opens Settings): 1 of 1.
- **WebKitGTK** (built app): typed spaces give no hint; the LCD fields and answer; Solve verified.
- **Screenshots:** before (`main`, `10a6c588`) and after, 29 scenes in each engine. History, Graph, Notebook and New Integration are at ΔE 0 in both; the Equation scenes, Settings and Guide change as intended.

## Mutation checks (7 of 7 caught)

| Mutation | Caught by |
| --- | --- |
| A spacing command reported again | the checker test |
| A raw colour in `new-equation.css` | the colour ratchet |
| The page card capped again | Playwright (Settings narrower than the window) |
| The focus ring left cream | Playwright (the tab ring's colour) |
| The tab's ring drawn outside the tab | Playwright (the ring's offset) |
| High contrast not reaching the Equation page | Playwright (the page's ink) |
| `mle-field` removed from the row field | Playwright (the caret colour) |

## Not run

- Integration's slow lanes, Notebook suites, crusher cases (standing instructions).
- The ring in WebKitGTK: a scripted focus is not keyboard focus there; Chromium measures it.
