# OLD-CODE-REMOVAL — Remove Old Calculus, the Old Integration Engine and the Calculator Shell

Date: 2026-12-04. Status: **G0–G4 done**: the dependency map, the app without the shell (with old Calculus and the old Integration engine), the dead code, Guide and the `calculus` ID, and the desktop leftovers (CRITICAL route; the owner gave the go on 2026-12-04).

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
| The launcher and side panels | retired with the shell: the tab strip's Menu (Ctrl+K, "+") is the way into every workspace, and the seven locked workspaces stay there greyed and signed. The side Variables, History, Settings and OOE diagnostics panels go; History and Settings stay as pages |
| Delivery | one pull request. G0's map was reported and the owner gave the go. G1–G3 are committed once verified, without separate reports; G4 ends with the full report before its commit |

## 2. The gates

| Gate | Work |
| --- | --- |
| **G0** | The dependency map (`.memory/sessions/2026-12/2026-12-04/2026-12-04__old-code-removal/g0-map.md`): 238 removal roots (67,836 lines), 135 files dead once they go (27,762 lines), 19 edit sites, and the references outside the import graph |
| **G1** | The app without the shell, old Calculus and the old Integration engine, removed together because each imports the others (regrouped by the agent so every commit compiles and passes): `AppMain` holds only the pages; the tab model has no calculator modes; the launcher and side panels; old Calculus's workspace, runtimes, mode engine, worker, library and launcher entry; the old Integration engine outside `core/`; the V1 guard with the producer-version registry only it used; the History replay lane (old Calculus's 20 fixtures); old Calculus's golden cases, canaries, runtime probe, coverage routes and inversion lane; the startup-closure guard (nothing dormant is left to guard). Older saved data loads with its saved mode, variables, answer and Calculus session dropped |
| **G2** | The code G1 leaves dead, by the import map (159 files, no app or tool user), with their tests; Formula Viewer and the compartment error boundary (owner, after G1); the 35 old-engine tests kept on disk for this removal, with the retired-tests list and the old algebra only they reached (inequality, polynomial domain and elimination, value domain, capability readiness); the stylesheet rules no source uses |
| **G3** | Guide's old-engine code (mode references, the Mode Guide, soft actions, Best Modes, launch payloads, the unit circle) and its articles and domains of gone workspaces: Guide keeps the Algebra domain with the New Equation article, its symbol lookup and search. The `calculus` mode ID everywhere it was left: schemas, the result contract's mode lists, the clipboard envelope, the test-only OOE workspace pilot, Notebook's tool targets, the keyboard catalog (the ∂ keys and the Series page), the input canonicalizers' Calculus contexts, desktop boot (an unknown saved mode loads as `calculate`); old Calculus's saved History entries are dropped on load and counted in the notice. The quick History notation setting (owner, after G1). The language catalog and calculator types no code reads; the old engines' code owners; the boundary validators' rules for removed files. The calculus corpus ledgers stay: they are data, and New Integration's corpus reads them |
| **G4** | The desktop shell's eleven commands for the calculator shell (`evaluate_math`, `solve_expression`, `matrix_command`, `vector_command`, `generate_table`, the mode tree, launcher categories and saved mode, stored variables, and the numeric ODE solver with its `mathexpr` dependency), `AngleUnit` and `ModeId`; the saved mode and variables leave the desktop state file and the browser copy (ignored on read, dropped by the next save) and the start-up payload; the persistence wrappers only the shell called; the kernel's runtime hosts; old Calculus's OOE plan and two hosts (the `calculus` plan category stays: New Integration's plan is in it); docs that presented the shell or old Calculus as current; the full report |

## 3. Result

- **The whole milestone against `316bb728`:** 812 files changed, 631 deleted and 8 added; 147,830 lines removed and 1,664 added. Files the app reaches: 1,248 before, 846 after.
- **Kept on purpose:** New Integration's home names (the `calculus` compartment, result owner, OOE plan category, keyboard page and ratchet lanes, all on `src/lib/calculus/`); History's write path (`append_history`, `appendHistoryEntry`), for History's rebuild; the calculator-memory snapshot as it is; the calculus corpus ledgers (data).

## 4. Done when

- `tsc`, ESLint, the unit and UI tests, the build, the file-size and memory checks, and the remaining ratchet validators pass.
- New Integration's tests pass, and the Rust core suite passes.
- Playwright shows:
  - the Menu's entries, with the locked workspaces greyed;
  - an older saved state with old Calculus's memory loading;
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
