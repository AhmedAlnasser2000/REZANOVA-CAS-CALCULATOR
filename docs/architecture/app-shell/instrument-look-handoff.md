# The Instrument Look: Handoff to the Other Workspaces

Date: 2026-12-07. Status: **user decision.** The Equation page has the Instrument look (W0B-1 part 1c, [specification §10](../equation/w0b1-wiring1-spec.md)). Every other workspace adopts it in its own rebuild, done by its owner, who chooses when. Nothing here obliges a workspace to change now.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. Who takes it

| Workspace | Owner | When |
| --- | --- | --- |
| Equation | the Equation session | Done (W0B-1 1c) |
| Graphing | the Graphing session | Its owner decides; the [theme token contract](theme-token-contract.md) §5 says "when it is rebuilt" |
| Integration | **No active owner.** The Codex agent no longer works in this repository (user, 2026-12-07); its past records stay | When the user assigns Integration's next owner |
| Notebook | Its reconstruction's owner | At its reconstruction |

## 2. Already app-wide (nothing to do)

- The shared shell reads the Instrument tokens (G2 THEME1).
- Focus rings are `--focus-ring`, #6ea8ff (W0B-1 1c). A workspace's own focus rules should read it too.
- Every `.app-page` fills the window.
- High contrast (Settings → Display) lifts the tokens on `.app-page`.

## 3. What a workspace can reuse

Use the tokens, never Equation's stylesheet or class names: each workspace writes its own stylesheet. The tokens live in `src/styles/themes/instrument.css` and are listed in the theme token contract §3.

| Piece | Tokens |
| --- | --- |
| Maths on a pale LCD | `--surface-math`, `--ink-math`, `--border-math`, `--shadow-math`; the larger answer display `--surface-math-answer` |
| A field's error | `--shadow-math-error`, `--diag-error-math` on the LCD, `--diag-error` for the note |
| The one bright control (Solve, Compute) | `--btn-primary-bg`, `--btn-primary-fg`, `--btn-primary-shadow` |
| Other buttons | `--btn-control-bg`, `--btn-control-border`, `--btn-control-highlight`, `--radius-control` |
| A recessed switch (Real/Complex) | `--surface-segment-selected`, `--ink-segment-selected`, `--shadow-segment-selected`, `--shadow-key` |
| Kinds of name | Every kind (unknown, param, constant, var, let, function, sequence, index, matrix, field, unit): `--role-<kind>-fg`, `-bg`, `-border`, and `-fg-math` on the LCD. The seven declaration keywords (var, param, constant, let, function, sequence, index) and unknown also have `--role-<kind>-ink` (light key text); the seven also have a declaration LCD's tint and band, `--surface-math-<kind>` and `--shadow-math-<kind>` |
| Statuses | `--diag-error`, `--diag-warning`, `--diag-hint` (each with `-math` on the LCD), `--status-verified-fg`, `--status-warning-tint`, `--status-warning-border` |
| Panels and menus | `--surface-panel`, `--shadow-panel`, `--radius-panel`, `--surface-popover`, `--shadow-popover`, `--surface-menu-selected`, `--shadow-menu-selected` |

**MathLive fields** (frozen until the native editor, AGENTS.md): give the field the class `mle-field` and import `src/lib/mathlive-ext/theme.css`. Caret, selection and placeholder then follow `--ink-math`. This is CSS on the host element only, within the freeze.

**Canvas drawing** (Graphing) reads the computed token values when it draws and again when the theme changes (theme token contract §2, rule 6).

## 4. How to check it

- **The colour ratchet** (`npm run test:colour-literals`): a converted stylesheet's count only goes down; `npm run update:colour-literals` lowers the baseline.
- **Screenshots** (`tools/theme-screenshots`): add the workspace's scenes to `scenes.mjs`, capture before and after in Chromium and WebKitGTK, and compare with `npm run theme:compare`. Other workspaces should stay at ΔE 0.
- **Review:** the user reviews the before-and-after pictures before the change merges, as for Equation.

## 5. What not to do

- No theme switcher and no second theme until every screen a user can see reads tokens (theme token contract §1).
- Don't edit another workspace's stylesheets to restyle it; the owner does.
- New tokens go into the theme file, never as raw colours in a workspace stylesheet.
