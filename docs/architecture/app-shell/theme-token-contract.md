# Theme Token Contract

Date: 2026-12-04. Status: **binding for new UI code** (user decisions 2026-12-04, after an outside review by Gemini of the Equation page mockups). The Equation page's own look is in [the page's look](../equation/equation-page-look.md).

## 1. Decisions (user, 2026-12-04)

- **Themes are design tokens.** Every theme shares one DOM and one layout, so a theme is only a set of CSS custom properties, chosen by `data-theme` on the root element.
- **The conversion is staged, with a ratchet** (§5). It is not a rewrite before W0B-1.
- **Instrument stays the only theme in practice** until every screen a user can see reads tokens. Switching earlier would leave unconverted screens in the old colours.
- **The order of later themes:**
  1. **Paper, dimmed,** is the light theme, built second.
  2. **Ink** comes later.
  3. **Aero** comes after Equation Phase 3 (§6).
- **A "follow the system" setting** can pick between light and dark once two themes exist.
- **Instrument's declaration keys are recessed** (the review's restraint rules; [the page's look](../equation/equation-page-look.md) §2).

## 2. Rules

1. **No raw colours, shadows, gradients or blurs outside the theme files.** This covers components, page stylesheets and inline styles. Everything else reads `var(--…)`.
2. **No theme checks in TSX.** No component asks which theme is active. Every visual difference lives in a theme file.
3. **Solve is the only solid, bright control on a page.** Real/Complex and other toggles are recessed, so red errors and amber warnings stay unmistakable.
4. **Declaration keys and name chips are recessed:** a dark fill, coloured text and a subtle coloured edge, never a solid sticker.
5. **Maths sits on opaque, high-contrast surfaces** in every theme, Aero included: rows, declaration fields and the answer display. Dense LaTeX, subscripts and squiggles must never lose legibility.
6. **Canvas drawing** (Graphing's renderers, Notebook's canvas) cannot use CSS variables directly. It reads the computed token values when it draws, and again when the theme changes.

## 3. Token groups

The review's five groups, with three changes it could not make without the repository (§4).

**1. Surfaces:**
- `--surface-shell`
- `--surface-panel`
- `--surface-math` (rows and the answer display; always opaque)
- `--surface-popover`
- `--surface-banner-error`

**2. Ink:**
- `--ink-primary`
- `--ink-secondary`
- `--ink-muted`
- `--ink-math`

**3. Roles,** one set per kind the reader reports:

| Role | Source |
| --- | --- |
| `unknown` | Solve-for targets |
| `param`, `var`, `let`, `constant` | declaration keywords |
| `function`, `sequence`, `index`, `matrix`, `field` | declaration keywords |
| `unit` | the units work, later |

Each role has four tokens:
- `--role-<kind>-fg`: text and icons on panels;
- `--role-<kind>-border`;
- `--role-<kind>-bg`;
- `--role-<kind>-fg-math`: the same colour where it sits on `--surface-math`.

**4. Diagnostics:**
- `--diag-error`, `--diag-warning` and `--diag-hint` (the reader's levels), each with a `-math` variant for marks drawn on `--surface-math`;
- `--status-verified-fg` and `--status-verified-bg`.

**5. Controls and elevation:**

| Tokens | What they style |
| --- | --- |
| `--btn-primary-bg`, `--btn-primary-fg`, `--btn-primary-shadow` | Solve |
| `--btn-control-bg`, `--btn-control-border`, `--btn-control-highlight` | other controls |
| `--border-hairline` | hairline borders |
| `--shadow-panel`, `--shadow-popover` | elevation |
| `--backdrop-popover` | `none` except in Aero |
| `--radius-panel`, `--radius-control` | corner radii |
| `--focus-ring` | focus |

**The MathLive extension package:**
- It reads only these tokens and never knows the theme.
- Its stylesheet maps MathLive's public CSS variables to them:
  - `--caret-color`, `--selection-background-color` and `--contains-highlight-background-color`;
  - text colour and background, inherited.
- No MathLive internals are used for theming.
- **Since G2 THEME1** its marks and menus read only these tokens (the error squiggle is a CSS mask coloured by `--diag-error-math`), and `src/lib/mathlive-ext/theme.css` maps MathLive's caret, selection, highlight, placeholder and fence colours to them for fields the host marks with the class `mle-field`. Other math fields keep MathLive's own colours.

## 3a. Instrument as built (G2 THEME1, 2026-12-04)

The tokens live in `src/styles/themes/instrument.css`, under `:root[data-theme='instrument']`; `index.html` sets the attribute, so there is no colour flash. The file is the list; this section is its shape.

**Role scales for the shell (user decision: scales, not one name per use).** Values are the shell's own colours, near-identical ones merged (CIEDE2000 ≤ 2, a few edges and labels up to 2.5; the merges were approved on a review page):
- **Ink:** `--ink-bright`, `--ink-primary`, `--ink-control`, `--ink-body`, `--ink-soft`, `--ink-note`, `--ink-secondary`, `--ink-quiet`, `--ink-label`, `--ink-dim`, `--ink-faint`, `--ink-muted`.
- **Surfaces:** `--surface-page`, wells `--surface-well-1…4`, `--surface-popover`, tints `--surface-tint-1…2`, a switch's `--surface-knob` and `--surface-knob-on`.
- **Borders:** `--border-1…5` and `--border-shade`.
- **Accent:** `--accent` (text), `--accent-ink-dim`, `--accent-ink-bright`, `--accent-ink-glow`, tints `--accent-tint-1…5`, fills `--accent-fill-1…3`, edges `--accent-border-1…13`, and `--focus-ring`.
- **Statuses and chips:** danger text, fills and edges (`--status-danger-*`), `--status-warning-fg`, `--status-busy-border`, History's chip tones (`--chip-blue-*`, `--chip-amber-*`, `--chip-violet-*`), `--chip-note-border`, and New Integration's own (`--status-unchecked-fg`, `--border-slate-1…2`, `--btn-action-bg` and `-fg`, `--field-border-focus`).
- **Paint,** whole values: `--surface-shell` (the app's backdrop), `--surface-panel`, `--paint-*` (page bars, workbenches, accent fills, Guide's panels), `--shadow-*` (panel, control, popover, menu, dialog, rails, knob), `--btn-control-bg` and `-hover`, `--btn-control-highlight`, `--field-bg`, `--backdrop-scrim`. The tab strip and what opens at a button have `--surface-strip*`, `--surface-tab-open`, `--surface-menu*`, `--border-menu` and `--shadow-menu`, and each workspace's mark has `--workspace-*` (APP-FRAME1).

**Contract tokens W0B-1 builds on** are all defined: `--surface-math` (the LCD gradient), `--surface-banner-error`, `--ink-math`, the diagnostics with their `-math` variants, `--status-verified-*`, `--btn-primary-*`, `--btn-control-border`, `--border-hairline`, `--backdrop-popover` (`none`), `--radius-panel` and `--radius-control`, and the eleven roles × 4. Unknown, param and constant come from [the page's look](../equation/equation-page-look.md); var, let, function, sequence, index, matrix, field and unit are proposals to tune in W0B-1. A role's `-border` is 62% of its colour and its `-bg` 13% on `#0d1617` (the page look's recessed keys).

**Legacy aliases:** `--page-ink`, `--page-muted`, `--page-subtle`, `--page-accent`, `--page-border` and `--page-bg-raised` stay on `.app-page` for Graphing, Notebook and New Equation, pointing at the tokens above. Each goes when its last reader converts.

**High contrast** (Settings → Display) is a token override on pages, as before: `[data-theme='instrument'] .active-surface--page.is-high-contrast .app-page` lifts `--ink-primary`, `--ink-secondary`, `--ink-muted`, `--accent` and `--border-2`. Tokens that alias these are declared again on `.app-page`, so they follow it. Since G2, converted uses that merged into these tokens follow it too (user decision).

**The focus ring is blue for the whole app** (`#6ea8ff`, W0B-1 1c; it was the shell's cream, `rgba(215, 223, 171, 0.82)`, until then). `--field-border-focus` reads it, and `--shadow-field-focus` is its 42% ring.

**The Equation page's tokens (W0B-1 1c):** the answer's LCD `--surface-math-answer`, `--border-math`, `--shadow-math` and `--shadow-math-error`; per declaration kind (var, param, constant, let, function, sequence, index) the LCD tint `--surface-math-<kind>`, its band `--shadow-math-<kind>` and the key's light ink `--role-<kind>-ink` (with `--role-unknown-ink`); the recessed key `--shadow-key`; the recessed switch's selected half `--surface-segment-selected`, `--ink-segment-selected` and `--shadow-segment-selected`; the selected menu line `--surface-menu-selected` and `--shadow-menu-selected`; and `--status-warning-tint` and `--status-warning-border`. High contrast reaches the Equation page through its own block, because the page is not an `.app-page`.

## 4. What changed from the review, and why

- **A `-math` variant for role and diagnostic colours.** Instrument puts a light sage display inside dark panels:
  - Violet `#a78bfa` reads well on a dark chip but fails on the display, which needs `#5a2bb5`.
  - An error is `#ff6b5b` in the Problems panel but a `#b3261e` squiggle on the display.
  - Where the maths surface matches the panels (Ink), both values are the same.
- **Roles follow the reader's kinds,** not a hand-picked list. The review named constant, param, unknown and let, but the reader also has var, function, sequence, index, matrix and field, and units are coming.
- **The scope is staged** (§5), not "every workspace now". The repository has about 1,700 raw colours, and Notebook is not reconstructed yet.
- **`--diag-hint`, not `--diag-info`,** because the reader's quiet level is called a hint.

## 5. Migration

**Raw colour literals measured on 2026-12-04:**

| Area | Literals |
| --- | --- |
| The shared shell (`shell.css`, `display.css`, `guide.css`, `workspace-common.css`, `side-surfaces.css`, `keypad.css`, `index.css`) | ~740 |
| Graphing stylesheets | ~345 |
| Graphing and Notebook TypeScript (canvas and inline) | ~130, in 18 files |
| Notebook stylesheets | ~310 |
| Other workspaces (Statistics, Labs, Linear Algebra, Calculus, the old Equation, Trigonometry, Geometry) | ~270, mostly removed by the pause's G1 STRIP1 |
| New Equation and New Integration | ~35 |

**The order:**
1. **The ratchet,** a CI check in the style of the file-size caps, landed in G2 THEME1 (`tools/colour-literals-core.mjs`, `npm run test:colour-literals`):
   - it counts two things per file: raw colours (hex, colour functions, named colours, `%23` hex in data URIs) in CSS and in TS/TSX strings, and paint (gradients, shadows, blurs not written as a lone `var()`) (user decision 2026-12-04);
   - each count may only go down (`tools/colour-literal-baseline.json`; `npm run update:colour-literals` lowers it), and a new file outside the theme files must have none;
   - every theme file must define the same tokens, and a contract-prefixed token a stylesheet reads must exist (`KNOWN_UNDEFINED` lists `graphing.css`'s two reads of the undefined `--border-subtle`, whose borders never draw, until Graphing converts).
   After G2 the repository holds 783 raw colours and 76 paint values in 30 files, down from 1,192 and 144.
2. **The MathLive package** moves onto tokens in G2, and **W0B-1** is built on them from its first line, with Instrument as the only theme file.
3. **The shared shell** converts in G2, after OLD-CODE-REMOVAL removes the calculator shell's stylesheet blocks (user decisions 2026-12-04). **Done in G2:** `shell.css`, `guide.css`, `index.css` and `new-integration.css` read tokens only, and the before-and-after report in both engines was reviewed. The plan as decided:
   - It maps its colours to the semantic tokens above, about 80–120, with tints derived from them (`color-mix()` or relative colour where the engines allow).
   - It is proven by side-by-side before-and-after screenshots and a perceptual-difference report that the user reviews. Instrument may change slightly where near-identical colours merge.
   - A pixel-identical conversion was rejected: the shell uses 455 distinct colours, and merging only invisible differences still leaves 424, about one token each.
4. **Each workspace converts when it is rebuilt,** and Notebook when it is reconstructed. Graphing's canvas reads computed tokens (§2, rule 6). **The Instrument look itself** (the LCD, the bright primary control, recessed switches, kinds of name) is adopted the same way, by each workspace's owner (user, 2026-12-07); [the handoff](instrument-look-handoff.md) lists the tokens to reuse.
5. **The second theme** (Paper, dimmed) ships once every screen a user can see reads tokens.

**Engines (user decisions 2026-12-04):**
- **The web build and the tests run in Chromium. The Linux desktop app runs in the system WebKitGTK 4.1, with a floor of 2.52**, what Ubuntu 24.04 and Zorin 18 ship today.
- **The floor can rise easily.** Ubuntu ships new WebKitGTK series to its LTS releases in security updates (24.04 has had 2.46, 2.48 and 2.52), so a newer floor needs no distribution upgrade. Raising it means changing `package.json`'s `browserslist` target and re-running G2's engine probe.
- **The probe:** G2 starts by testing every CSS feature it plans to use in both engines (`CSS.supports` in Chromium and in the real WebKitGTK webview), and uses a feature only where both support it, with a fallback otherwise. Results: [the engine probe](css-engine-probe.md) (`npm run probe:css-engines`). G2 uses custom properties, `color-mix()` in sRGB and `-webkit-mask`; the web target was kept (user decision 2026-12-04).
- **TOOLCHAIN1 set the tooling:** Vite 8 minifies CSS with Lightning CSS; one explicit target serves JavaScript and CSS; stylelint runs with the recommended rules. G2 adds the colour and token rules.

## 6. Aero, after Equation Phase 3

Built on this contract with no component changes, with the review's four refinements:
1. **No painted window chrome.** The desktop app keeps the operating system's own frame, and the glass wraps the real tab strip and shell.
2. **Inline error and status messages sit in a frosted `--surface-banner-error` pill,** never raw red text on bright glass.
3. **Solve is an amber or emerald gel,** distinct from the blue Real toggle and the blue glass. Constant and parameter chips differ by tinted text and a subtle inner glow.
4. **A 60 fps budget on WebKitGTK** (the Linux desktop app):
   - gels, chips and math wells drawn with multi-stop gradients and inset shadows;
   - the sky backdrop as one composited layer;
   - live `backdrop-filter` blur on at most two floating surfaces (the open popover and a modal), never over rows or Graphing's canvas.

**One addition:** the low-transparency fallback is also a switch in Settings. Whether WebKitGTK supports `prefers-reduced-transparency` is not known, and is checked when Aero is built.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
