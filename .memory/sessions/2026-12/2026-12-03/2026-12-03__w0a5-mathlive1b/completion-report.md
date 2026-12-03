# Completion report — W0A-5 MATHLIVE1 part 5b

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

- **New in the package** (`src/lib/mathlive-ext/overlay/`):
  - `positions.ts`: the binder's UTF-16 ranges mapped to MathLive's atoms (`tokenize`, `placeAtoms`, `boxesOfRange`, `union`, `rangeAtOffset`). A row that does not match is refused, never guessed;
  - `layer.ts`: `MarkLayer`, `readGeometry`, `rectOfRange`, `rangeAtPoint`;
  - `menu.ts`: `openMenu`, a real menu with reading, switch, fix and explain lines;
  - `completion.ts`: `wordBeforeCaret`, `complete`, `insertCompletion`;
  - `overlay.css`, and unit tests for the positions and completion.
- **The prototype** (`prototypes/mathlive/`):
  - `index.html`, `page.ts`, `page.css`: the Equation rows with the gutter, menus, completion and the side panel;
  - `model.ts`: applying a fix or switch, and its reach;
  - `binder.ts`: the WebAssembly module;
  - `tests/overlay.spec.ts` (10 checks) and `tests/model.spec.ts` (3 checks).
- **The link:** a private claude.ai page built from the prototype, which loads and binds in claude.ai's viewer.
- **Taken while building, for the user to confirm** (spec §4):
  - **The problem scope writes tokens** into each occurrence present, since the language has no declaration for a letter's meaning.
  - **A click opens a menu only on an underlined symbol;** Ctrl+., Alt+Enter and the gutter icon open it anywhere.
  - **Titles with LaTeX:** the binder's titles are shown as text; W0B-1 renders them or asks for plain titles.
- **Records:**
  - the spec's part 5b and next steps;
  - the Phase 2 roadmap (W0A-5 5b ✅; W0B-1 next; the phantom-bracket workaround noted as not needed);
  - memory (decisions, journal, current state);
  - the 5a dossier's commit log gains `02033a19` and its squash merge.
