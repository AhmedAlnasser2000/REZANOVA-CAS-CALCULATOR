# Completion report — APP-FRAME1: the frame, tabs, menus and phone layout

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Authority

The owner's request of 2026-12-25 ("a critical design issue that has lasted for long"), his choices from mock sheets on 2026-12-25 and 2026-12-26, and the approved plan. He gave this session the shared frame and tab bar for this milestone. The decisions and steps are in [the specification](../../../../../docs/architecture/app-shell/app-frame1-spec.md).

| Step | Content | State |
| --- | --- | --- |
| F0 | Drawings | approved |
| F1 | Frame and tabs | built |
| F2 | The clean look, own dropdowns and tips, the tab card, the key messages, the Guide's Symbols page | built |
| F3 | Graphing on a computer: flat inside, Analyze beside the graph, panels at their button, the complex switch in the toolbar | built |
| F3b | The 3D spaces | built |
| F4 | The phone | built |
| F5 | Fresh-eyes test, review, planted faults, speed, final checks | built |

## Seen by the tester, older than this milestone, not changed here

Which of these are done, and where, is the owner's decision.

- **Complex quotients with i**, such as w = (z − i)/(z + i), are refused as "not safe to evaluate": Compute Engine's canonical form of such a quotient has no value (`src/lib/graphing/parser/mathjson.ts`).
- **Work can be lost:** a reload keeps only Equation's tabs; closing a tab with work asks nothing and cannot be undone; Reset Calculator Memory asks nothing.
- **History** stays empty after solving in Equation and Integration. This is known: Settings says that no workspace writes to it yet.
- **Graphing:** typing `z=` shows Complex for a moment and moves the 2D and 3D buttons; labels of neighbouring asymptotes lie on one another (tan x); y = ax² still says "Enter an x-based expression to begin"; 1/z¹⁰ has no value near 0, because `src/lib/numeric/complex.ts` rounds parts below 1e-10 to 0; a quotient of degree 30 with long decimals takes 11 s in Analyze.
- **Small ones:** a Notebook tab has no Rename; the details of an answer ("Evidence") show internal names.
- **A matter of taste:** a placeholder looks as if it were selected; the words "SVG reference", "GPU" and "finding(s)"; Root and X Intercept are listed for the same point; Integration's buttons take four rows on a phone; Settings' content moves sideways between sections; the app has no light theme; a slider and a curve can share a colour; a double click does not rename a tab, and tabs cannot be reordered or duplicated.
