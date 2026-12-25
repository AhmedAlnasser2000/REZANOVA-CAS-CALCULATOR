# GUIDE-REFERENCE3 control review

Reviewed against b1f8182b2 plus this milestone’s working changes on 19 December 2026. This document records documentation coverage of the current app. The engines and controls were not changed.

## Graphing

| Current actions and boundaries | Guide destination | Source authority |
| --- | --- | --- |
| Add expression, note and point set, edit, hide/show, delete, reorder and history | graph/rows, graph/point-edit | GraphWorkspacePage, GraphExpressionRow, graph-document |
| Color, width, line, curve/region opacity, halo, markers, labels, theme and accessible colors | graph/style | GraphAppearanceControls |
| Per-item asymptotes and complex-value components | graph/style | GraphItemDetails |
| Gallery load on empty scene, append, new tab and Back | graph/gallery | GraphExamplesGallery, graph-examples |
| Parameter value, min/max, step, arrows, play/pause, mode, speed and reduced motion | graph/controls, graph/slider | GraphParameterControls, GraphSliderPlayOptions |
| Expression rail, responsive overflow, Auto-Fit, 1:1, view switch, pan/zoom | graph/view, complex/views | GraphToolbar, GraphWorkspacePage, GraphSvgViewport |
| Cartesian/Polar/None, major/minor grid, axis numbers, angle values, unit circle | graph/grid | GraphToolbar |
| Explicit, implicit, regions, polar and parametric forms | graph-types/implicit, graph-types/parameter | graph-document, graph-item-routes |
| Piecewise branch fields, order, duplicate/remove, style, apply/cancel/discard | graph-types/edit-pieces | GraphPiecewiseEditor |
| First matching condition, otherwise, strip segments, gaps and endpoint inclusion | graph-types/pieces, graph-types/edit-pieces | GraphPiecewiseCoverageStrip, graph-piecewise-coverage |
| Trace, step/sweep, feature cards, preview, recenter, pin/unpin, resize and bounded search | graph-analysis/trace-keys, graph-analysis/panel | GraphSvgViewport, GraphAnalyzeOverlay, ptx |
| Exact/interval/numeric evidence, scope, method, certainty, residual and interval findings | graph-analysis/badges, graph-analysis/residual | GraphAnalyzeOverlay |
| Real/Complex/Both, pane divider, automatic view notice and Undo | complex/views | GraphToolbar, GraphPaneResizer, graph-view-auto-switch |
| Domain color, four components, map tracing and current complex 3D placeholder | complex/views, complex/color | GraphComplexViewport |
| Complex sets, roots, local assumptions, bounded counts and branch-geometry status | complex/counts, complex/sets | GraphAnalyzeOverlay, GraphComplexViewport |
| Real 3D shape and scale; mouse, trackpad, touch, keys, walking, arrow buttons, axis balls, point reading, perspective, height and wireframe; control sets and changed controls | surfaces/camera, graph-3d-controls (all sections) | GraphThreeViewport, three-controls, GraphControlsPanel |
| Finite surface bounds, locking and Use current view | surfaces/domain, graph-help/bounds | GraphSurfaceBoundsEditor |
| GPU Auto/Off, fallback, Graphics Diagnostics and rerun | graph-help/graphics | GraphingSettingsPanel, GraphicsDiagnosticsPanel |
| Updating, incomplete branches, missing markers and unresolved regions | graph-help/pending, graph-help/markers | GraphWorkspacePage, GraphExpressionRow |

All Graphing source names above are under src/app/graphing except the two settings panels under src/app/shell/settings. Mathematical guarantees belong to the evidence produced for each finding. The manual explicitly records that the Complex pane’s Riemann-surface 3D view is unavailable.

## Integration

| Current actions and boundaries | Guide destination | Source authority |
| --- | --- | --- |
| Integral insertion, differential, Example, submit, Integrate/Restart and New tab | integrate/input, integrate/run | NewIntegrationPage |
| Rational/exponential family, unsupported structures and variable choice | integrate/scope, integrate/family, integration-help/syntax | NewIntegrationPage, engine request boundary |
| Candidate, unchecked, verified, non-elementary and withdrawn results | primitive/check, integration-help/stopped, integration-help/verification | NewIntegrationPage, useNewIntegrationRuntime |
| Compact/full formulas, named terms, root-sum index, fallback and local branches | primitive/terms, primitive/local | NewIntegrationPage, integration-presentation |
| Conditions, original entries, exact check list, time and usage | primitive/conditions | NewIntegrationPage |
| Copy LaTeX/conclusion, clipboard failure, export preparation and failure | derivation/export, derivation/preparation | NewIntegrationPage, useNewIntegrationRuntime |
| File open in fresh tab, current-problem verify, mismatch and input preservation | derivation/walkthrough, integration-help/files | useNewIntegrationRuntime, integration-wasm/page |
| File size and damaged/unsupported file recovery | derivation/walkthrough, integration-help/files | NewIntegrationPage, integration-wasm/page/saved |
| Work, cumulative allocation, Stop, interrupted checking and retry | integration-help/limits, integration-help/stopped | NewIntegrationPage, useNewIntegrationRuntime |

NewIntegrationPage is under src/app/new-integration, useNewIntegrationRuntime under src/app/runtime, integration-presentation under src/lib/result-contract and the Rust page boundary under crates/rezanova-integration-wasm/src/page. In particular, file verification uses the current page’s limits. A displayed root-sum index can be a residue rather than a denominator root.

## Publication evidence

The session verification summary records the focused unit, UI and browser checks. New published examples were run through the app and inspected visually, including conditions, root-sum terms, a jump boundary, a complex component map, exact-proved complex findings and a real 3D surface. All ten changed articles were expanded at 360 pixels and checked for formula overflow.

Verification uses Chromium and emulated phone contexts. Physical-device and packaged desktop testing remain outstanding. Stop/check-failure browser evidence uses the existing worker-delivery controls to make brief states observable. This does not test the frequency of those states in normal use.

The capability inventory now has 70 task groups, with 58 reviewed, ten partial and two missing. The remaining partial and missing groups concern other documentation areas, including Notebook, History, general Settings and platform-specific installation.
