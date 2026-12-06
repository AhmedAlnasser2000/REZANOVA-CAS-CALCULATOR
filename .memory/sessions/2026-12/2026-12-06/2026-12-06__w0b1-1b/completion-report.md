# Completion report — W0B-1 part 1b

Date: 2026-12-06. Specification: `docs/architecture/equation/w0b1-wiring1-spec.md` §5 (the reduced part) and §9 (results).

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

## What was asked

1b was reduced under the MathLive freeze (user, 2026-12-05) to three things: the Names panel, the Problems panel, and per-rule hiding.

The user decided on 2026-12-06:
- Solve for moves into the Names panel;
- Readings chips and fixes are shown only, until E2;
- warnings and hints go in the Problems panel only;
- "Hide this rule" with Undo;
- the panel follows the answer below 1000 px.

## What was built

- **Binder texts with marked maths** (Rust): `text.rs` and every message, reading and title site, checked in every binding test. TypeScript renders the marked maths: `text.ts`, `BinderText` and `plainBinderText`.
- **The rules document:**
  - Rust: `Rule::ALL`, `Rule::title`, `Rule::is_reading` and `ri_rules`;
  - TypeScript: `decodeRules`, `Binder.rules`, and `rules.ts` with its matching test.
- **The `equationHiddenRules` setting:** the web schema, the desktop store and the feature probe. Settings → Equation is added.
- **The side panel:**
  - `panel-model.ts`, `NamesPanel` and `ProblemsPanel`;
  - the page's layout, and Real/Complex beside Solve;
  - Ctrl+Shift+M;
  - "Row n" focuses the named field.

## Left for later

- **For E2:** marks, the gutter, the menus, completion, applying fixes and reading switches, placing the caret at a range, and all paste handling.
- **Open questions:** the desktop settings gap, and Ctrl+Shift+M in browsers.
