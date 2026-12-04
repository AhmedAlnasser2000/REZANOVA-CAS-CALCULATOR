# OLD-CODE-REMOVAL — Remove Old Calculus, the Old Integration Engine and the Calculator Shell

Date: 2026-12-04. Status: **G0 done (the dependency map); the removal gates are under way** (CRITICAL route; the owner gave the go on 2026-12-04).

## 1. Decision

[G1 STRIP1](g1-strip1-spec.md) removed the eight locked workspaces and left old Calculus and the calculator shell to this milestone (its §9 handoff). The [Integration roadmap](../calculus/integration-reconstruction-roadmap.md) planned it, as a CRITICAL route starting from a dependency map. It runs **before G2 THEME1** of the [strip-and-theme pause](strip-theme-pause-roadmap.md) (owner, 2026-12-04), so THEME1 converts a smaller shell.

User decisions (2026-12-04):

| Topic | Decision |
| --- | --- |
| The calculator shell | removed: `AppMain`'s shell half, the key and action routers, `DisplayPanel`, `KeypadPanel`, `ModeStrip`, the soft menus, `keypad.css` and `calculus.css` |
| Guide | stays as its page tab (`GuidePage`) only. Its role will grow (documentation, syntax and grammar help, user notes) and its name and features may change. Every piece of old-engine code is stripped from it, and its articles of gone workspaces are removed: Calculus, Trigonometry, Geometry, Statistics, Discrete, Algebra and Basics |
| Old Calculus | removed entirely: no launcher entry and no ID. Saved Calculus tabs are dropped when older data loads, and the load must not break |
| The old Integration engine | removed (`src/lib/symbolic-engine/integration/` outside `core/`). The reconstruction kernel in `core/` stays as the Rust port's referee |
| Code left with no users | all of it removed with its tests, including the old shared algebra the map finds dead. Rust-first: nothing is revived in TypeScript |
| The Canonical Result V1 guard | retired (its baseline, its enforcement tool, their scripts and CI hooks) once its last V1 sites, all old Calculus, are gone |
| Old code | git tag `pre-old-code-removal` on `316bb728f1d77e744256cbddbce1d4cc53bd1375`, the last `main` commit before removal. Pushed with the pull request, when the owner says |
| Delivery | one pull request. G0's map was reported and the owner gave the go. G1–G4 are committed once verified, without separate reports; G5 ends with the full report before its commit |

## 2. The gates

| Gate | Work |
| --- | --- |
| **G0** | The dependency map (`.memory/sessions/2026-12/2026-12-04/2026-12-04__old-code-removal/g0-map.md`): 238 removal roots (67,836 lines), 135 files dead once they go (27,762 lines), 19 edit sites, and the references outside the import graph |
| **G1** | Cut the shared couplings (runtimes, schemas, History replay, goldens, probes, execution types) and drop saved Calculus state on load |
| **G2** | Old Calculus: workspace, runtimes, mode engine, worker and library; its launcher entry and ID; the V1 guard; its fixtures, goldens, canaries, ratchet entries and corpus ledgers |
| **G3** | The old Integration engine, and the code the map finds dead |
| **G4** | The calculator shell and Guide's old-engine code and articles. Formula Viewer keeps the two display components it uses, moved to a neutral folder |
| **G5** | The Tauri placeholder commands and `AngleUnit`, the kernel's runtime hosts, docs and records; the full report |

## 3. Done when

- `tsc`, ESLint, the unit and UI tests, the build, the file-size and memory checks, and the remaining ratchet validators pass.
- New Integration's tests pass, and the Rust core suite passes.
- Playwright shows:
  - the launcher's remaining entries;
  - an older saved state with Calculus and the locked workspaces' tabs loading;
  - the Guide page;
  - New Equation, New Integration, Graphing, Notebook, History and Settings working.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
