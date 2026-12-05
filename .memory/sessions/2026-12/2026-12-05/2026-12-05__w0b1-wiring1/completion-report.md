# Completion report — W0B-1 WIRING1 part 1a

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

- **The reader:** the Equation page reads its rows with the Rust binder (`rezanova-input-wasm`) in a worker, not with Compute Engine. One shared worker serves every tab; the latest rows win; a failed load shows a message with Retry and keeps Solve off.
- **The bridge** (`src/lib/new-equation/bridge/`) turns the bound problem into the solver's rows:
  - `var` names are the automatic unknowns;
  - a parameter's guards and its `where` become assumption rows;
  - a `constant` stays a symbol and is assumed positive;
  - `let` is written out, parameters in order;
  - `function`, `sequence`, `index`, Re, Im and conj are refused, each at its place.
- **The solver** takes these rows, not LaTeX. Compute Engine remains only as the tests' LaTeX reader, and a check fails if the runtime reaches it. Seam 1 is a pinned test.
- **The page:** declaration rows with the kind list, slash commands and keyword-and-space, `[+ where]` (by button or by typing `where `), `[+ unit]`, and the constant's meaning slot; the keypad's log₁₀; version 2 drafts, with version 1 read once.
- **The binder** reads typed `\lbrack` brackets and has the `units-not-yet` rule, so a unit never passes silently.
- **Size:** eager JavaScript 2.39 MB → 1.36 MB; the solver worker 1.72 MB → 0.67 MB.
- **Keys typed at once** reach the field they were meant for. Before, MathLive's late focus dropped them, or typed them into the row before (after Shift+Enter). The adapter's `takeFocusAtOnce` serves every MathEditor. Also on `main`; fixed here by owner decision.

## Not done here

- **Tidier answers:** the owner chose a gate of its own after 1a, to be discussed first. Today assumptions are not used to simplify conditions, and double negatives stay.

- **Part 1b:** marks, the gutter, the lightbulb and meaning menus, completion, the Names and Problems panel, per-rule hiding, the paste banner and siunitx conversion. Until then, only errors show, as text under the row.
- **Part 1c:** the Instrument look, the role colours, the app-wide focus colour, the tab strip's clipped focus ring.
- **Cloudflare's build command** is the owner's change, before 1a merges.
