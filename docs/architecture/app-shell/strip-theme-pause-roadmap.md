# The Strip-and-Theme Pause

Date: 2026-12-04. Status: **finished (2026-12-04): every gate below is merged** (TS7 was done inside OFFLINE1 on 2026-12-19, with TypeScript 7.1.2). It was a short pause of the Equation Phase 2 roadmap (user decisions 2026-12-04). Phase 2 resumes with W0A-6 SIGNREFINE1, then W0B-1 WIRING1 (user decision 2026-12-04).

**Progress:**
- G1 STRIP1 is merged ([spec](g1-strip1-spec.md)).
- OLD-CODE-REMOVAL is merged ([spec](old-code-removal-spec.md)), so G2 THEME1 converts a smaller shell.
- TOOLCHAIN1 is merged.
- W0A-9 BIGINT4, the shared big-integer extension Graphing's first kernel part needs, is merged (outside this pause; it touches only the big-integer crates; [specification](../equation/w0a9-bigint4-spec.md)).
- G2 THEME1 is merged (`AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR#73`): Instrument's tokens, the ratchet, and the shell, Guide, New Integration and the MathLive package on tokens ([contract](theme-token-contract.md) §3a).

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
| **TOOLCHAIN1** | claude | The toolchain G2 builds on, current as of 2026-12-04 (user decisions 2026-12-04):<br>• TypeScript 6.0.3 with typescript-eslint 8.74;<br>• ESLint 10 with its plugins; the existing findings the new rules report are recorded in `eslint-suppressions.json`, which only shrinks;<br>• Vite 8 (Rolldown; Lightning CSS minifies CSS) with plugin-react 6, and chunking through `codeSplitting` groups;<br>• one explicit browser target in `package.json`'s `browserslist`, for JavaScript and CSS;<br>• stylelint 18 with the recommended rules;<br>• Vitest 5 and Playwright 1.65;<br>• the desktop crate's Rust pinned to 1.100.1 by a root `rust-toolchain.toml`, like `crates/`. | tsc, lint (ESLint and stylelint), the CI gates, unit and UI tests and the build pass; the eager bundle does not grow; Playwright's kept-page specs pass on its own Chromium; the desktop crate checks and tests on the pinned Rust. |
| **G2 THEME1** | claude | The theme foundation, by the [contract](theme-token-contract.md): Instrument's theme file and `data-theme` on the root; the colour ratchet in CI; the shared shell converted to tokens (smaller after G1); the MathLive package's marks and menus on tokens. **Current CSS (user request 2026-12-04):**<br>• CSS has no version numbers, so "latest" means the newest features every target engine supports, and up-to-date tooling.<br>• G2 starts by checking its engines: Chromium (the web build and the tests) and the system WebKitGTK 4.1 under the Linux desktop app, whose version depends on the user's distribution.<br>• The CSS tooling and the explicit target come from TOOLCHAIN1; G2 raises the target only for features its engine probe finds in both engines.<br>• **The WebKitGTK floor is 2.52** (Ubuntu 24.04 and Zorin 18 today). Ubuntu ships new WebKitGTK series to its LTS releases in security updates, so the floor rises later by changing the target and re-running the probe.<br>• The tokens and the converted shell use current CSS (candidates: cascade layers, nesting, `color-mix()`, `oklch()`, `light-dark()`, `@property`) wherever every target engine supports them, with a fallback or another choice where one does not. | The shell reads the contract's semantic tokens (about 80–120, with tints derived from them), and the user approves side-by-side before-and-after screenshots of every shell surface with a perceptual-difference report (user decision 2026-12-04: pixel-identical would take about 420 tokens, one per colour the shell uses). Every CSS feature used is supported by each target engine. It starts after OLD-CODE-REMOVAL merges, so the two never edit the same stylesheets. |
| **OLD-CODE-REMOVAL** | another agent | Old Calculus and the old Integration engine, as planned in the [Integration roadmap](../calculus/integration-reconstruction-roadmap.md). | Its own plan; it starts after G1 merges, so the two never edit the same shared files at once (`AppMain`, the key routers, the mode registry, the retired-tests list). **Merged 2026-12-04** (`AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR#70`). |
| **TS7** (done 2026-12-19, inside OFFLINE1) | claude | TypeScript 7, the Go-native compiler. TypeScript 7.1.2 (stable, 2026-12-17) now does all type-checking, installed as `@typescript/native` beside TypeScript 6.0.3, which stays only for typescript-eslint (it accepts TypeScript 7 only as an optional extra) and the website's Astro check. Our four users of the API (file sizes, printer migration, result intent, and the Equation page-isolation test; detail segments and display-contract inversion left with TIDY1) moved to TypeScript 7's API with identical outputs. | `docs/architecture/app-shell/offline1-spec.md` §10. |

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
