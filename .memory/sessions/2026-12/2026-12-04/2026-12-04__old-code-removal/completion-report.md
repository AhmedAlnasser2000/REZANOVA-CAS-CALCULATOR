# Completion report — OLD-CODE-REMOVAL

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

- **G0, the dependency map: done (2026-12-04).** See [g0-map.md](g0-map.md).
  - 238 removal roots (67,836 lines), 135 files dead once they go (27,762 lines), 19 edit sites.
  - The owner gave the go and decided that all dead files go with their tests.
- **G1, the app without the shell: done.** The shell, its launcher and side panels, old Calculus, the old Integration engine, the V1 guard, the History replay lane and the startup-closure guard went together (each imported the others).
- **G2, the dead code: done.** 159 files G1 left dead, with their tests; Formula Viewer and the compartment error boundary; the 35 retired old-engine tests and the old algebra only they reached; 2,900 lines of unused stylesheet rules.
- **G3, Guide and the `calculus` ID: done.** Guide keeps the Algebra domain, the New Equation article, symbol lookup and search; `calculus` is no longer a mode ID; the quick History notation setting went.
- **G4, the desktop leftovers: done.** The desktop shell's commands for the calculator shell, the ODE solver, the saved mode and variables, the kernel's runtime hosts, old Calculus's OOE plan and hosts, and the docs.
- **Totals against `316bb728`:** 812 files changed, 631 deleted, 8 added; 147,830 lines removed, 1,664 added. Files the app reaches: 1,248 before, 846 after.

## Kept on purpose

- New Integration's home names: the `calculus` compartment, result owner, OOE plan category, keyboard page and ratchet lanes all point at `src/lib/calculus/`, which holds New Integration.
- History's write path (`append_history`, `appendHistoryEntry`) and the History on/off setting, with calculator memory: to be rebuilt or fixed to meet the new workspaces' needs (owner).
- The calculus corpus ledgers in `benchmarks/calculus-corpus/` (data; `limits/` holds the removed Limits engine's sourced cases).

## Left for other owners or later

- Registry matchers pointing at removed paths (harmless, they count zero): detail-segment 28, display-contract inversion 93, printer migration 29, seam impact about 20. They come from G1 STRIP1, the Equation session's wipe and this milestone.
- The desktop OOE registry's plans and hosts for G1 STRIP1's workspaces, and the OOE validator's pilot-tier fixture names.
- `current-state.md` lines from before G1 STRIP1 that still describe Statistics, Linear Algebra and their request facades.
- Files nothing reaches that predate this milestone: Integration's measurement scripts, Equation's spike kernels, `lessons.ts`, `rational-primitive-v5.ts`, an overlay stylesheet.
