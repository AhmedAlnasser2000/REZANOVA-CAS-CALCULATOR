# Completion report — W0A-5 MATHLIVE1 part 5a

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

## Outcome

- **Decisions (user, 2026-12-03):** MathLive was upgraded first (MATHLIVE-UPGRADE1). W0A-5 ships in two parts (5a the editor mechanics, 5b the overlay prototype), with a dev prototype page plus a private link, and the Names chips and Problems in a side panel.
- **New:**
  - `src/lib/mathlive-ext/`:
    - `meanings.ts`: `meaningToken`, `tokenSpans`, `meaningAt`, `caretOutside`, `keepCaretOutsideTokens`;
    - `snap.ts`: `snappingNames`, `declaredNameShortcut`;
    - `index.ts` and the unit tests.
  - `prototypes/mathlive/`: the Vite and Playwright configs, `editor.html` and `editor.ts`, `tests/editor.spec.ts` and `tests/bind.ts`, and the tsconfig.
  - The docs: `docs/architecture/input/w0a5-mathlive1-spec.md` and `mathlive-upstream-report.md`.
- **Wiring:**
  - `package.json` gains `test:mathlive-ext`;
  - the root `tsconfig.json` references the prototypes;
  - ESLint stops product code from importing `prototypes/`;
  - `AGENTS.md` states when to run the check.
- **Taken while building, for the user to confirm** (spec §3):
  - **The phantom fence:** a regression test, not a workaround.
  - **Meaning tokens:** no `markMeaning` API.
  - **The caret guard:** its direction comes from the last arrow key.
  - **Backspace after a snap:** removes the token's last letter.
  - **Prefix names:** a declared name that begins another never snaps.
  - **Running the check:** local, not in CI.
  - **Upstream:** one defect drafted for the user to file.
- **Records:**
  - the roadmap (W0A-5 5a ✅, next 5b) and `AGENTS.md`;
  - memory (decisions, journal, current state);
  - the 4c-2 dossier's commit log gains `7384e1a8` and its squash merge.
