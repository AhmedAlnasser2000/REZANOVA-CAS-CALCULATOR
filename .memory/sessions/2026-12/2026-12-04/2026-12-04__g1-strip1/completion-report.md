# Completion report — G1 STRIP1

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

- G1 STRIP1 built (`docs/architecture/app-shell/g1-strip1-spec.md`), the first gate of the strip-and-theme pause, in two commits:
  - commit 1 moves the helpers shared algebra borrows and stubs old Calculus's calls into Calculate, retiring `calculus.derivatives`;
  - commit 2 is the strip.
- Removed: the code of Calculate, Table, Matrix, Vector, Trigonometry, Geometry, Statistics and Labs, the old Equation's leftovers, and 95 shared files left with no users. Against `e08ca863`: 518 files deleted (171 tests and specs), about 108,000 lines under `src/`. Files reachable from the app entry went from 1,561 to 1,249, with no new orphans.
- Kept: the mode IDs, the greyed launcher entries and the sign; old Calculus and the calculator shell, for OLD-CODE-REMOVAL (spec §9 is its handoff).
- Tag `pre-strip1` on `e08ca8632d5b262e28da62665ec36988384429a0`.
- Keys:
  - Ctrl+K / Cmd+K opens the Menu from anywhere;
  - Escape closes only the topmost thing;
  - there are no app-wide F-keys, Enter or arrows.
- Settings: five removed on the web and desktop. History drops the retired fields on load.
- Packages: six npm packages removed.
- Ratchets: each change through its reasoned channel (spec §7).

## Found and fixed on the way

- **Startup leak:** the dormant Calculus stand-in imported the new radian constant from `calculus-runtime-state.ts`, pulling Calculus's derivative source, examples and workbench into startup. The startup-closure ratchet caught it; the constant now has its own module.
- **Lockfile pin:** npm 11.19 dropped the lockfile root's `devEngines` (Node 24, fail closed) when it rewrote the lockfile; `test:ci-gate-alignment` caught it, and it is restored.
- **Settings helper:** the canary settings helper still clicked the removed angle-unit control. New Equation's canaries run in CI, so the helper and the canary settings no longer carry the angle unit.

## Pre-existing, recorded in open questions

- Ctrl+, does nothing on a page, before and after (it toggles the calculator shell's Settings panel).
- The Settings page's brand block overlaps the last category button at 1440×900, before and after.

## Not run, by rule

- Integration's core and New Integration unit suites, and the Integration and Notebook browser specs: G1 touches no Integration or Notebook code, and CI runs them.
