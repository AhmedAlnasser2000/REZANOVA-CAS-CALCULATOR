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
- Today its menus already read `--mle-*` variables, but its marks hardcode their colours; W0B-1 moves both onto the tokens above.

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
1. **The ratchet,** a CI check in the style of the file-size caps:
   - each file's count of raw colour literals may only go down;
   - a new file outside the theme files must have none.
   It lands in G2 THEME1 of [the strip-and-theme pause](strip-theme-pause-roadmap.md) (user decision 2026-12-04).
2. **The MathLive package** moves onto tokens in G2, and **W0B-1** is built on them from its first line, with Instrument as the only theme file.
3. **The shared shell** converts in G2, after OLD-CODE-REMOVAL removes the calculator shell's stylesheet blocks (user decisions 2026-12-04):
   - It maps its colours to the semantic tokens above, about 80–120, with tints derived from them (`color-mix()` or relative colour where the engines allow).
   - It is proven by side-by-side before-and-after screenshots and a perceptual-difference report that the user reviews. Instrument may change slightly where near-identical colours merge.
   - A pixel-identical conversion was rejected: the shell uses 455 distinct colours, and merging only invisible differences still leaves 424, about one token each.
4. **Each workspace converts when it is rebuilt,** and Notebook when it is reconstructed. Graphing's canvas reads computed tokens (§2, rule 6).
5. **The second theme** (Paper, dimmed) ships once every screen a user can see reads tokens.

**Engines (user decisions 2026-12-04):**
- **The web build and the tests run in Chromium. The Linux desktop app runs in the system WebKitGTK 4.1, with a floor of 2.52**, what Ubuntu 24.04 and Zorin 18 ship today.
- **The floor can rise easily.** Ubuntu ships new WebKitGTK series to its LTS releases in security updates (24.04 has had 2.46, 2.48 and 2.52), so a newer floor needs no distribution upgrade. Raising it means changing `package.json`'s `browserslist` target and re-running G2's engine probe.
- **The probe:** G2 starts by testing every CSS feature it plans to use in both engines (`CSS.supports` in Chromium and in the real WebKitGTK webview), and uses a feature only where both support it, with a fallback otherwise.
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
