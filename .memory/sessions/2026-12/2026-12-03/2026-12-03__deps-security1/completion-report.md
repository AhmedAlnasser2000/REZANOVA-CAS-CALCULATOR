# Completion report — DEPS-SECURITY1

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

## Scope (user decisions, 2026-12-03)

- One pull request, one commit per gate, latest release in each major; route `CRITICAL`, root only.
- Gate 1 (`ui`): Tiptap 3.27.3 → 3.35.1 and `prosemirror-view` 1.42.1 → 1.44.0 (paste XSS GHSA-c8x8-7fp4-3x9w; Tiptap `mergeAttributes` GHSA-cp6q-959q-f8rh and Markdown ReDoS GHSA-j95f-988m-3j2f).
- Gate 2 (`backend`): `zip` 3.0.0 → 9.9.0 in `src-tauri`. Gate 3 (`backend`): `zod` 4.3.6 → 4.6.7.
- Excluded: MathLive (its own milestone, MATHLIVE-UPGRADE1), the development-only alerts, Dependabot's npm and Cargo coverage, pull requests #3, #4, #5 and #30.

## Gate 1 (`ui`): Tiptap and ProseMirror

- **Changed:** the six direct `@tiptap/*` pins in `package.json`; 40 lockfile entries (all 31 `@tiptap/*` packages to 3.35.1, nine `prosemirror-*` packages, `prosemirror-view` to 1.44.0) and nothing else; the version the dependency-licenses test expects.
- **How:** npm refused the bump (ERESOLVE: the 25 extensions that come through `starter-kit` pin their peer `@tiptap/core` exactly), so only the `@tiptap/*` and `prosemirror-*` lockfile entries were removed and re-resolved. npm dropped the lockfile root's `devEngines` block again, as MATHLIVE-UPGRADE1 noted; it was restored in place.
- **Accepted regression (user decision, 2026-12-03):** 8 Notebook UI tests (jsdom) that passed before now fail; they go to a later fix gate, and the pull request's `test:ui` stays red until then.
  - 5 come from `prosemirror-view` 1.43 and later, which handles mouse selection itself (`posAtCoords` and `Selection.modify`, neither working in jsdom): with `prosemirror-view` held at 1.42.9 they pass.
  - 3 come with Tiptap 3.35.1 itself and are not yet classified: the accent-contrast warning, the underline reset after undo, and a section rename (`NotebookPage.ui.test.tsx` lines 243, 487 and 1214).
- **Behaviour change seen in Tiptap's code, not measured in the app:** `@tiptap/react` now sets a node view's `selected` only for a node selection; 3.27.3 also set it when a range covered the node. Notebook's math, image, evidence, semantic and section views use it for their highlight.
- **Not done:** no Playwright probe of a hostile paste (the advisory publishes no payload; the fix is confirmed by version), and no WebKit run.
