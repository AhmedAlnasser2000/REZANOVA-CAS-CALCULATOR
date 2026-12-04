# The Strip-and-Theme Pause

Date: 2026-12-04. Status: **a short pause of the Equation Phase 2 roadmap** (user decisions 2026-12-04). Phase 2 stops before W0B-1 WIRING1 and resumes there once both gates below are merged.

**Progress:** G1 STRIP1 is merged ([spec](g1-strip1-spec.md)). OLD-CODE-REMOVAL runs next, before G2 THEME1 (owner, 2026-12-04; [spec](old-code-removal-spec.md)), so THEME1 converts a smaller shell.

## Why

- **The locked workspaces are dead weight.** Calculate, Matrix, Vector, Table, Trigonometry, Statistics, Geometry and Labs already show "Unavailable: being rebuilt".
  - They cannot be opened.
  - Their runtimes no longer run at startup (W0-PREP).
  - Their tests are out of CI.
  - Their code still costs build and lint time, about 270 colour literals to convert, and every agent's reading time.
- **The app has no theme system** (1,696 raw colour literals in its stylesheets; [theme token contract](theme-token-contract.md)). W0B-1 should start on tokens rather than retrofit them.

## Gates

| Gate | Owner | Work | Done when |
| --- | --- | --- | --- |
| **G1 STRIP1** | claude | Strip the eight locked workspaces above (Calculus excluded). Starts with a full dependency map. Shared helpers move into shared algebra first: the exact linear solve used by partial fractions and the resultant, Trigonometry's angle parsing and trig matchers used by the domain proofs, and whatever else the map finds. Then their screens, runtimes, dormant stand-ins, mode engines, workers, tests, stylesheets, and History-replay and golden paths are removed. Kept: their IDs, the greyed launcher entries and the sign, so saved tabs and desktop data from older versions still load; and the calculator shell, which Guide uses. The last commit before removal is tagged, and the tag and its hash are recorded in the gate's spec. | tsc, lint, unit and UI tests and the build pass. Integration's tests pass, because the helper move affects them. Playwright shows the launcher's signed entries, a saved state with old tabs, Guide, New Equation, New Integration, Graphing, Notebook, History and Settings working. |
| **G2 THEME1** | claude | The theme foundation, by the [contract](theme-token-contract.md): Instrument's theme file and `data-theme` on the root; the colour ratchet in CI; the shared shell converted to tokens (smaller after G1); the MathLive package's marks and menus on tokens. **Current CSS (user request 2026-12-04):**<br>• CSS has no version numbers, so "latest" means the newest features every target engine supports, and up-to-date tooling.<br>• G2 starts by checking its engines: Chromium (the web build and the tests) and the system WebKitGTK 4.1 under the Linux desktop app, whose version depends on the user's distribution.<br>• It updates the CSS tooling to its latest releases (today Vite 7's own pipeline, with no PostCSS, stylelint or browserslist configuration) and sets an explicit CSS target.<br>• The tokens and the converted shell use current CSS (candidates: cascade layers, nesting, `color-mix()`, `oklch()`, `light-dark()`, `@property`) wherever every target engine supports them, with a fallback or another choice where one does not. | Before-and-after screenshots of every shell surface differ in no pixel; every CSS feature used is supported by each target engine. |
| **OLD-CODE-REMOVAL** | another agent | Old Calculus and the old Integration engine, as planned in the [Integration roadmap](../calculus/integration-reconstruction-roadmap.md). | Its own plan; it starts after G1 merges, so the two never edit the same shared files at once (`AppMain`, the key routers, the mode registry, the retired-tests list). |

One pull request per gate, planned and approved before it starts.

## After the pause

Equation Phase 2 resumes at W0B-1 WIRING1, which builds on tokens from its first line.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
