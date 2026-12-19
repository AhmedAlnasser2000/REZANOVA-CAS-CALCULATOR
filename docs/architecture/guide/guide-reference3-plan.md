# GUIDE-REFERENCE3 plan

Approved scope · 19 December 2026 · follows local commit b1f8182b2

## Owner decisions

Cover the complete current Graphing and Integration reference, including complex graphs and 3D. Combine short examples for individual features with connected investigations. Continue the existing practical instructions, expandable Why it works and Go deeper sections. Work directly without subagents.

## Scope and ownership

Guide remains TypeScript. Expand the existing articles in src/lib/guide/content/graphs.ts and integrals.ts, their coverage inventory, search terms, examples and relevant contextual links. Preserve stable article and section IDs. Add articles only when the content needs its own reader task.

The mathematical engines, their capabilities and result authority remain owned by their workspaces. Confirm current behavior from controls, runtime, source and the running app. Document unsupported cases explicitly. If verification uncovers a capability defect, record it and discuss any repair outside Guide before widening the work.

## Checkpoints

These checkpoints form one GUIDE-REFERENCE3 milestone. Each needs evidence before completion.

| Checkpoint | Kind | Deliverable |
| --- | --- | --- |
| Current capabilities | backend | Expand the Graphing and Integration action inventory from the current controls. Map every action to instructions, defaults, restrictions, recovery and source evidence. Include their workspace-specific settings and diagnostics. |
| Graphing reference | ui | Rows, notes, point sets, editing, styles, visibility, reorder, undo/redo, example replacement, sliders and playback. Grid and individual axes, bounds, auto-fit, equal scales, pan and zoom. Implicit, polar, parametric and piecewise input, including boundaries. Trace, Analyze, markers, badges and the scope of each guarantee. Complex Real/Complex/Both views, coloring, cuts, roots, counts and contour messages. 3D camera, projection, height scale, wireframe, Fly, picking and desktop/touch controls. Explain the actual drawn and unresolved states and graphics diagnostics. |
| Integration reference | ui | Input and supported families, differential, execution and restart. Compact/full formulas and root sums, original restrictions, local logarithm branches and check status. Distinguish a checked primitive, checked non-elementarity, unsupported input, an unchecked preview and a withdrawn result. Cover copy/export, opening a saved problem, verification against current input, mismatched files, Stop and execution limits with recovery. |
| Examples and acceptance | backend and ui | Checked short examples and connected investigations, searchable deeper sections, contextual help, correct launch state, return/reload behavior and readable desktop/phone layouts. Update inventory only where the evidence establishes coverage. |

## Worked examples and investigations

Use short reproducible cases for individual features, including point sets, a discontinuous piecewise function, a marker near a singularity, complex views, 3D controls, a full root sum and derivation recovery. Each records accepted input, relevant settings, observed output, conditions, interpretation and a useful correction. Choose the smallest examples that demonstrate the feature accurately. Do not set a quota for examples.

Connect these into two candidate investigations.

- Follow a parameter from a graph prediction to the existing Equation explanation of a boundary. Keep the distinction between a visual observation and the evidence establishing the claim explicit.
- Follow one rational integrand through its graph, a verified primitive, local conditions and saved derivation. Compare supported real and complex presentations where the app provides them. Explain how the verification establishes the derivative identity.

Confirm all candidate inputs and actions against the actual app before publishing. Use existing Copy Input and Open in New Tab actions. Additional scenes, point sets or piecewise state may need a small extension to Guide launch data, with focused tests that preserve the reader’s current tabs. Do not embed editors or start jobs while reading.

## Completion evidence

- A source-to-article inventory covers every current action in both workspaces, including errors, defaults and unsupported cases. Recheck previously reviewed groups as well as the six Graphing and three Integration partial groups. A valid link alone does not establish coverage.
- Run mathematical examples through their owning engines. Inspect real Playwright output, assumptions, conditions, details and warnings for every new example and representative changed explanations. An unsupported path remains documented as such.
- Exercise export, reopen, mismatched-current-input verification, cancellation and rerun. Inspect Graphing desktop and emulated phone controls, complex and 3D scenes, disclosures, deep links and return/reload state. Record physical-device and native-app limitations separately.
- Use focused Guide and affected workspace tests, incremental TypeScript, file sizes, relevant contract checks, memory validation and diff hygiene. Keep raw screenshots and logs in .task_tmp/guide3/. Any new artwork is SVG.
- Record evidence in the session dossier and update the inventory, current-state and journal. One milestone commit after implementation and verification, with owner authorization.

## Boundaries

Rust migration, live embedded experiments, new solver or renderer capabilities, Aero styling and Notebook development remain deferred. Completion of this gate covers the current Graphing and Integration reference. Other workspace gaps remain visible in the audit.
