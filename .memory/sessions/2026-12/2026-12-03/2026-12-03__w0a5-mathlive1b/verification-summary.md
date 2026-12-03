# Verification summary — W0A-5 MATHLIVE1 part 5b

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

## Checks

- **Unit:** 12 tests in `src/lib/mathlive-ext` (5 positions, 2 completion, 5 from 5a).
- **Playwright** (`npm run test:mathlive-ext`; locally Chromium launched from `/opt/pw-browsers/chromium` through a config outside the repository): 22 checks pass on MathLive 0.111.4.
  - **Overlay:**
    - each mark's box against its atoms' boxes;
    - every sample placed;
    - the badge and bulb with no layout shift;
    - the menu by keyboard, with Undo;
    - Escape returning the focus;
    - a click on an underlined symbol;
    - a fix from the Problems list;
    - the meaning menu for one occurrence;
    - completion with Tab;
    - the side panel beside, then under, the rows.
  - **Model:** edits at UTF-16 positions, rows removed and added, and the binder's own fixes clearing their problems.
  - **5a's editor checks:** still pass.
- **The published page:** in claude.ai's viewer, the status reads "Read by the input language: 5 rows, 16 symbols". All five rows are drawn, with 4 marks, 3 problems and 17 chips.
- **Screenshots:** wide, narrow (the panel under the rows), a 400 px phone with no sideways scroll, and dark.
- **Mutation checks:** 4, each caught (spec §4):
  - a mark one atom off;
  - a fix at UTF-8 byte positions;
  - completion without declared names first;
  - the bulb on rows not being edited.
- **Gates:**
  - `tsc -b` and ESLint;
  - `test:file-sizes`, `test:ci-gate-alignment`, `test:memory-protocol` and `test:app-identity` (Node 24).
- **Not run:** Integration tests (the user's standing instruction) and Notebook's (user). No app code changed: the package is wired in by W0B-1.
