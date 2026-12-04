# Verification summary — G2 THEME1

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

## Checks (2026-12-04, Node 24)

| Check | Result |
| --- | --- |
| Determinism: two captures of one build, both engines | identical, after software rasterising (Chromium) and classic scrollbars (WebKitGTK) |
| Sweep: before against swept build, 21 scenes × 2 engines | ΔE 0 everywhere |
| Theme file alone, 21 scenes × 2 engines | ΔE 0 everywhere (WebKitGTK's Graphing scene re-captured once: the first capture caught the plot mid-draw) |
| Conversion, 21 scenes × 2 engines | merged colours ΔE 2.0–2.5 over areas, at most about 3.6 on a few edge pixels; intended: high contrast's converted edges (about ΔE 10) and the scrolled Settings list |
| Engine probe, Chromium 158 and WebKitGTK 2.52.6 | every feature G2 uses passes in both |
| `npm run test:colour-literals` (8 tests and the repository check) | pass |
| `tsc -b`, ESLint, stylelint (`src` and `prototypes`) | pass |
| File-size caps | pass |
| UI lane (`npm run test:ui`) | pass |
| Playwright, kept pages (Guide, History, New Equation, New Integration ×3, canonical Graphing and persistence, Graphing UI, canaries) on Chromium | 54 passed |
| MathLive prototype (`test:mathlive-ext` specs) | 30 of 31 pass; the click-on-marked-letter check fails on the commit before G2 too and passed on a re-run (timing) |
| The error squiggle as a mask | draws in `--diag-error-math` (#b3261e) |
| `npm run build` | pass |

## Not run

- Notebook suites (the owner's rule).
- The slow Integration lanes (the owner's rule); the unit lane, because G2 changed stylesheets, the theme import and the prototype only. CI runs it.
- Rust and `cargo`: G2 touches no Rust.
