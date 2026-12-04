# Completion report — G2 THEME1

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

- **Instrument is the app's first theme, as design tokens** (`src/styles/themes/instrument.css`, `data-theme="instrument"` on the root; theme token contract §3a).
- **Converted:** `shell.css` (the tab strip, page frame, Settings, History, Guide's page), `guide.css`, `index.css`, `new-integration.css`, and the MathLive package's overlay. They hold no raw colour, gradient, shadow or blur.
- **The ratchet** is in CI (`npm run test:colour-literals`): 783 raw colours and 76 paint values remain in 30 files (Graphing, Notebook, New Equation and their scripts), down from 1,192 and 144.
- **Tooling kept for later themes:** `npm run theme:capture` and `theme:compare` (both engines, CIEDE2000 per pixel, heatmaps), `npm run probe:css-engines`.
- **Reviewed by the owner on two private pages:** the palette (approved with four points: merges up to ΔE 2.5, high contrast's reach, the cream focus ring, proposed role colours) and the before-and-after report.
- **Fixed on the way:** the Settings brand covered the Language entry at 1440×900; the section list now scrolls.

## Found, not fixed

- `graphing.css` reads the undefined `--border-subtle` in two `color-mix()` borders, so they never draw. Defining it would change Graphing, which is frozen; the token check lists the two reads as known.
- `--font-sans` (`guide.css`) and `--font-mono` (`shell.css`) are read but defined nowhere (not colours; outside G2).

## Not done here

- **Stylelint's selector-order suppressions** in the converted files (shell 79, guide 12, overlay 2): the conversion changed values, not selectors. Reordering about 90 rules is a cascade change of its own, for a later pass with the same screenshot proof.
- New Equation (W0B-1 rebuilds it on tokens), Graphing and Notebook (each converts when it is rebuilt).
- Paper and the Settings theme picker: once every screen reads tokens.
