# Completion report — W0B-1 part 1c

Date: 2026-12-06. Specification: `docs/architecture/equation/w0b1-wiring1-spec.md` §6 (decisions) and §10 (results).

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

1c is the Equation page's look ([the page's look](../../../../../docs/architecture/equation/equation-page-look.md)), with the focus colour #6ea8ff app-wide and the tab strip's clipped ring fixed (2026-12-05).

After testing 1b, the user added (2026-12-06):
- stop flagging spaces (the page's Space types `\quad`);
- Settings and Guide fill the window like History;
- History's problems go to their own gate after Wave 0 (the Phase 2 roadmap's H row).

## What was built

- **The binder** reports display commands only, in words; seam 1 names "reading skips spacing" itself.
- **The shell:** every page fills the window; the focus ring is blue app-wide; the tab strip draws its ring inside.
- **The Equation page:** the Instrument look on tokens (`new-equation.css` at 0 raw colours), phone width, high contrast, and the MathLive package's `mle-field` class on the page's fields.
- **Tools:** 9 new screenshot scenes in `tools/theme-screenshots/scenes.mjs`, with a scene that keeps its keyboard focus.

## Left for later

- **The user's review of the role colours,** before merging.
- **History** (the H gate after Wave 0): its LaTeX default, `Nothing` answers, plain text's `\mathrm`, Equation's answers, and exact reopening.
- **For E2 and later:** MathLive's toggles take room in narrow fields at phone width (pain log).
