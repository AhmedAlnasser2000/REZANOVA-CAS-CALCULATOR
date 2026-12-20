# REZANOVA Guide

Reference implementation · 19 December 2026 · source review at `d37967248`

## Purpose

The owner chose an interactive mathematical environment. Guide is the complete in-app manual and a place to investigate mathematics. A reader can get unstuck in a few lines, follow a worked example, or pursue a question across subjects. Notebook owns recording and sharing work. Visual styling remains open while Aero is paused.

The Guide documentation policy in `AGENTS.md` applies to every new or changed mathematical capability. The plan below also addresses the existing backlog.

## Reader experience

Keep one Guide page. Put search and symbol lookup within reach throughout. Give the home page two paths into the same material.

| Use REZANOVA | Explore mathematics |
| --- | --- |
| Get started, choose a workspace, enter notation, understand an answer, recover from an error | Browse a subject, follow a question, try an investigation, understand a method, discover its history and sources |

For instance, searching for “keep a constant”, browsing Equation → Solve for, or following a link from the parabola investigation should all reach the same explanation of parameters. Search should also accept symbols, typed spellings and relevant message text. Return readers to the exact section and search position they left. A help link within the app should lead directly to the relevant section.

Today, Copy Input and Open in New Tab let readers try the example. In GUIDE8, offer an editable example in the article. Keep advanced work available through an explicit action to open the reader’s current inputs in a fresh workspace tab. Preserve the original page and experiment when switching back. A reader who just wants the answer can read straight through without activating anything.

## Current reference

The [coverage inventory](../../../src/lib/guide/coverage.ts) links tasks to sections. [Content checks](../../../src/lib/guide/content.test.ts) compare open pages, declaration names and the Rust input rule catalog with the English articles. [Example checks](../../../src/lib/guide/examples.test.ts) exercise the owning engines and graph input. [Browser tests](../../../e2e/guide-page.spec.ts) check navigation, independent drafts, recovery, offline access and phone restoration.

The inventory groups the seven open workspaces into 72 tasks. After the GUIDE6 close the audit records 67 reviewed groups and 5 partial groups, with none missing. Three of the partial groups wait for the owner's desktop-app check, one for the Schema 15 rewrite of floating pictures, and one for platform-specific install prompts. The Graphing and Integration review is recorded in [the control audit](guide-reference3-audit.md), and the Notebook, History and Settings review in [the GUIDE6 audit](guide6-audit.md). Check the source, example and recovery links when a capability changes. Tests compare registered pages, unavailable menu entries, input rules, phone symbols and Notebook templates with the reference. Individual commands and the precision of each explanation still require human review.

Show the practical steps first. Put optional derivations and methods in searchable disclosures. A direct link opens the relevant explanation. Back and reload restore the reader’s place. Keep restrictions that affect the answer visible alongside the steps.

Use stable article, section and example IDs across translations. Store bookmarks and the last article position under a versioned local key, with a separate reset. Keep search history in memory only. The owner deferred a Rust port. The TypeScript reader can use a different catalog later if it preserves IDs, message lookup and workspace targets.

## Questions the manual must answer

This is a starting inventory for the audit. For each task, record its current workspace, accepted inputs, relevant settings, source and test evidence, article and section, verified example, recovery guidance and coverage gaps. Confirm the behavior in the current app before publishing. A roadmap, historical article or keyboard shortcut alone is insufficient evidence.

| Reader question | First article | What to check |
| --- | --- | --- |
| Where do I begin? | Open a workspace and return to your work | Menu labels, available pages, independent tabs, what survives closing or reloading |
| How do I type this? | Enter, paste and edit mathematics | Typed shortcuts, displayed notation, accepted syntax per workspace, desktop and phone alternatives, long press |
| What does this symbol mean here? | Find a symbol or function | Search by name, notation and typed form, with the correct keyboard location and supported uses |
| How do I choose a variable? | Unknowns, parameters and assumptions | Automatic selection, Names panel, multiple rows, assumptions, real and complex choices |
| Why does my answer have conditions? | Read a result | Restrictions, cases, verification, approximations, stale answers and incomplete work, with workspace-specific wording |
| Can I explore a family of curves? | Make a graph and vary a parameter | Graph rows, slider, view, viewport, tracing and limits of visual evidence |
| How do I enter an integral? | Choose the differential and run New Integration | Accepted forms, missing input, preview versus checked result, stop and recovery |
| Where did my work go? | Find past work | History filters, drafts, what each workspace records and the limits of recovery |
| Can I use this on my phone or offline? | Set up REZANOVA | Keyboard access, installation, offline readiness, updates, readability and accessibility settings |
| Why was this refused? | Understand a message | Match exact message and plain-language query to cause, smallest correction and next step |

Keep Notebook changes outside this work. Cover its role in navigation. Keep unavailable workspaces out of actionable examples and explain their status where users encounter it.

## Article design

1. **Answer the question.** Start with an action, its location and any essential conditions. Give touch and keyboard instructions where they differ.
2. **Show the input.** Distinguish what the reader types, what the editor displays and what the workspace accepts. Include defaults that change the interpretation.
3. **Work through it.** Give a reproducible example, explain the mathematics and interpret the actual result. Show relevant restrictions near the step where they matter.
4. **Recover.** Show a likely mistake, the real message where available, a correction and any unsupported case. Explain when the app cannot decide.
5. **Explore.** Ask a question, invite a prediction, change one thing and explain why. Link to prerequisites, related tasks, foundations and sources. Keep deeper material optional.

Use the parts that fit the task. A keyboard lookup should stay short. A mathematical capability needs the full coverage required by the project policy, possibly across linked sections.

## First investigation

**When does a parabola just touch the horizontal axis?** Start with the family `y = x² + ax + 1`. Ask the reader to predict what changes as they move `a`. Let them compare two values, then ask how they would establish the boundary exactly. Link the graph to the Equation topic on unknowns and parameters. Offer completing the square and the discriminant as two ways deeper into the same question.

The reader should be able to pause after the visual exploration. Anyone continuing should learn the difference between a graph suggesting a boundary and a proof establishing it. Keep the proof readable without the interactive controls. Verify both workspace paths on the current build before publishing any results. A past demonstration in a standalone Graph tab gives no evidence that embedding works.

## Safeguards for live examples

- Reading an article should start no computation. Provide a clear way to start and reset an experiment. Changes belong to that example alone. Keep original instructions distinguishable from the reader's edits.
- Guide owns the lesson. The owning workspace handles the mathematics, verification and its normal cancellation behavior. Reuse the app’s input, execution and display infrastructure. Review the interface with the workspace owner before enabling a live example. No solver logic belongs in Guide.
- Begin with a reproducible example containing the inputs, workspace, relevant settings and a clear question. A graph may need ordered rows, a viewport and slider state, as in the [Graphing gallery](../../../src/app/graphing/graph-examples.ts). An Equation example may need several rows, a domain and chosen unknowns. A single copied expression is insufficient for these cases.
- Test reset, rerun, navigation during a run, returning to the article and closing Guide. A late result must never replace a newer edit or reach another article or tab. Keep practice out of ordinary drafts and History by default. No automatic saving of learning notes.
- Provide a readable worked example even when a live control is unavailable. Offer only actions supported in that state. Keep existing tabs untouched when transferring an example.

## Current reference gate

The owner chose complete Graphing and Integration coverage for GUIDE-REFERENCE3, including complex graphs and 3D, with short examples and connected investigations. The [implementation plan](guide-reference3-plan.md) defines the checkpoints and publication evidence. GUIDE-REFERENCE3 is implemented and verified in Chromium, including an emulated touch phone. Physical-device and packaged-app checks remain outstanding.

GUIDE6 follows [its own plan](guide6-plan.md), approved by the owner on 19 December 2026. Its text is checked against the pages' source by unit and component tests. Its browser spec, `e2e/guide6.spec.ts`, first ran in Chromium at the GUIDE6 close on 19 December 2026. Its seven scenarios pass after four faults in the spec itself were fixed, and the run found one fault in the app (Settings clipped choice labels on phones), which was fixed. The desktop-app checklist remains the owner's.

## Delivery order

Publish each verified English chapter in turn. Complete the reference before live experiments.

| Stage | Scope | Evidence or remaining work |
| --- | --- | --- |
| GUIDE0 | Capability audit | The inventory covers all open pages. Review individual commands, defaults and unsupported cases as the app evolves. |
| GUIDE1 | Discovery and reading | Two paths, search, symbols, links, Back, local bookmarks and position recovery. |
| GUIDE2 | Getting started | Desktop and phone input, installation, offline use and updates. Check real devices separately. |
| GUIDE3 | Equation | Eighteen examples across Equation and mathematical input, declarations, domain choices, solution evidence, input diagnostics and recovery. |
| GUIDE4 | Graphing | Thirteen examples across 2D, complex and real 3D views. Controls, evidence, conditions and current complex-3D limitation documented. |
| GUIDE5 | Integration | Seven examples covering primitives, root sums, exclusions, exponentials, a checked negative conclusion and unsupported input. Saved-file and cancellation recovery documented. |
| GUIDE6 | Notebook, History and Settings | Eight articles on writing, formatting, pages, the library, export, History, Settings and Notebook preferences, written against source under [the GUIDE6 plan](guide6-plan.md). Controls without effect are documented as such. No engine examples: these pages compute nothing. Browser run done at the GUIDE6 close; four of the twelve recorded defects fixed there (History's Delete Selected, the earlier app name, a stale Settings hint, Calculate in Open in Tool). The owner's desktop-app check is outstanding. |
| GUIDE7 | Cross-links and acceptance | Built on claude/guide7 under [the GUIDE7 plan](guide7-plan.md) and signed off by the owner on 2026-12-19 ([audit](guide7-audit.md)): all 38 examples checked on screen, a control census with a source scan, Explain links beside routed messages, a Guide entry in Notebook's File menu, every Guide browser spec in CI, and the owner's chapter-by-chapter read. Done when the pull request's CI passes. A valid destination alone cannot establish complete documentation. |
| GUIDE8 | Inline investigations | Built on claude/guide8 under [the GUIDE8 plan](guide8-plan.md) and closed on 2026-12-20 ([audit](guide8-audit.md)): the parabola live in its article, held in memory and never saved; pictures of the other eight 2D graph examples, made ahead of time from what Graphing draws and checked against it in CI. Reading starts no computation. The browser checks found and fixed a Graphing crash (a sample's buffers released twice). The owner's read moves to GUIDE9. |
| GUIDE9 | Deeper learning | Add foundations, historical discoveries, cited research and personalized learning notes. Also carries the owner's read of GUIDE8 (the live parabola and the nine pictures) and the outside review's investigation-style pilots. |

## Evidence for publication

- **Backend.** Validate stable article and section IDs, links, workspace availability, symbol references, search terms and example inputs. Run examples against the owning engine with explicit settings. Check the mathematical claim and relevant conditions. A string saved in an article cannot verify itself.
- **UI.** Inspect real Playwright runs on desktop and phone. Check the original example, an edit, an error and recovery, answer cards, assumptions, details, overflow, keyboard focus, touch controls and return to reading. Exercise offline access after installation or caching. Record evidence against a revision.
- **Maintenance.** Map each changed capability to its article and checked examples during the same change. Keep the existing documentation gap visible. Review changes to labels, accepted syntax, results and messages against the affected articles.
