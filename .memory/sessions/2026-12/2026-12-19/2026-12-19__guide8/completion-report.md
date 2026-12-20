# GUIDE8 · 2026-12-19 to 2026-12-20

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

## Model
- This session runs on Claude Opus 5.5 since the owner switched it from Claude Fable 5.2; earlier records by Codex, Claude Fable 5.2 and Claude Opus 5.5 stand as written.

## Owner decisions
- The live example: "Small editable graph". Scope: "wait a minute, didnt you include images in guide before in GUIDE 7? if yes then only parabola is enough", then "Parabola live, others pictured". Build: "Guide graph from parts". Slider wiring: "Move it to a shared hook". Design: "Approve the design". Plan size: "3 to 5 big are enough". Go: "yes start building".
- Close: "Close it I will read at Guide 9". The read and the two Graph observations move on (GUIDE9; open questions).

## Built (4 tasks)
- The Graph page's slider-motion wiring in a shared hook (`useGraphPageMotion`), and a fixed view for its viewport (no pan or zoom; a tap still traces; the page scrolls over it).
- The parabola live in its article: Try it here, the example's rows and slider, Reset, Open in New Tab, Close; held in memory only and cleared when no Guide tab is open.
- Nine pictures of the other graph examples (and the parabola before a try), made from what Graphing draws, checked against it in CI, drawn from an allowlist with theme colours; Guide text for the live example.
- Browser checks (`e2e/guide8.spec.ts`), the audit (`docs/architecture/guide/guide8-audit.md`) and these records.

## Found and fixed on the way
- A Graphing crash, about one Try it here in ten: a sample's buffers released twice (Graph controller, since PTX-REAL-POI1). Fixed with `graph-sample-results.ts` and a guarded release, with tests.
- The tan x picture's missing asymptotes; the path picture's text; the launcher's place (compartment gate); the graph-kernel corpus count.
- Main's DEAD-CODE-REMOVAL1 merged into claude/guide7 (PR 141 had a conflict) and then into claude/guide8.

## Calls of mine the owner may overturn
- A checkpoint commit before the close (the plan had one).
- The Graph controller's fix made here, since the live graph exposed it.
- An emptied row stays in the live graph; while live, the card's own Open in New Tab is hidden; focus goes to the live graph, not a row.
- Five picture series (Graph's five palette colours); a region stored as its outline.

## Remaining
- The owner's read (GUIDE9), and the two Graph observations (open questions).
- GUIDE8's pull request, on the owner's word, after PR 141.
- Still from GUIDE6: the desktop-app check of desktop-only controls.
