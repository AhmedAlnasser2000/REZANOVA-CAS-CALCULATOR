# Completion report — MATHLIVE-UPGRADE1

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

- **Decision (user, 2026-12-03):** MathLive moves to the latest release, 0.111.4, pinned exactly, in its own pull request before W0A-5 MATHLIVE1.
- **Changed:**
  - `package.json` (`"mathlive": "0.111.4"`) and `package-lock.json`. MathLive's nested Compute Engine 0.30.2 is gone; the `devEngines` block is kept.
  - `src/mathlive-runtime.ts`: the comment, since 0.111 no longer consults Compute Engine while typesetting.
- **No code change was needed:** none of the APIs 0.111 removed are used.
- **Behaviour on the built app** (Chromium, compared with 0.108.3):
  - typing keeps its first keystroke;
  - the virtual keyboard inserts;
  - the context menu has no Evaluate, Simplify or Solve;
  - an upstream label defect (SSML marks in the textbox's label) is noted for W0A-5's upstream report.
- **The phantom bracket is fixed by the upgrade** (ledger). An open fence set with nothing after it (`x=\left(`) left a stuck `\left…\right.` on 0.108.3 for all ten fence spellings tried, and on 0.111.4 for none. W0A-5 keeps a regression test instead of a workaround.
- **Bundle:** `vendor-mathlive` grows by 5.5 kB raw (2.3 kB gzip). There was no duplicate Compute Engine in the bundle to drop.
- **Records:**
  - decisions (W0A-5 and Notebook), the journal and the current state;
  - the phase 2 roadmap (W0A-5's decisions);
  - the reconstruction roadmap's MathLive ledger row (the exact pin).
