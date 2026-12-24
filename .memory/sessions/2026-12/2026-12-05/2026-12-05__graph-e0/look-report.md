# GRAPH-E0, the rest: the look, the states and the report

Date: 2026-12-25 (work on 2026-12-24 and 2026-12-25). The decisions and the order of the work are in `docs/architecture/graphing/graphing-look.md`. This file records how they were reached.

## How it was done

1. **Pictures of the same graphs, side by side:** ours, Equation.io and GeoGebra (both run from local copies) and Graphest. They stay outside git.
2. **Four separate studies** at the owner's request, each by a subagent in the role of a senior specialist: the picture, the interface around it, how people use it, and 3D (which the owner added to E0). Each used the page itself, measured it, and searched the literature and the designs of existing applications.
3. **A fifth reviewer** (`claude-fable-5-2`) tried to disprove all four. Of 40 findings it confirmed 33, confirmed 7 in part, and dropped several sub-claims. None was wrong as a whole.
4. **I repeated the most serious findings myself** on the page before showing them to the owner.
5. **A mock sheet** with seven choices, each option drawn on the same graph on dark and on Paper. The owner chose on 2026-12-25: "go with your suggestions, and brighten the green", and added the grid's strength as a setting.

## What is untrue or broken today

Measured on the build of 2026-12-20 at 1440 × 900. This is the TypeScript engine.

| Seen | Value |
| --- | --- |
| Clicking a root loses it | Hover says "Root (0.347296, 0)"; the click says "(0.347443, -0.000387047) PROVED". Six of six named points |
| 3D prints heights that are not the function's | On `2 sin x cos y` the error is 0.039 in the middle case and 0.157 at worst (25 points). On `tan x`, 52 of 58 points are off by more than 1 |
| 3D draws surface that is not there | Walls through the poles of `tan x` and `1/x`; a torn edge on a half-sphere |
| The colour-blind phase map draws a cut | Blue meets red along the positive real axis, under the words "0 branch cuts in view" |
| Typing the page's own hint draws something else | The hint says "Try x² − 4"; typing `x^2-4` gives x to the power 2 − 4 |
| Axis numbers are cut, struck through or repeated | Every tick is centred by a style rule although the renderer asks for its ends; "−10" pokes 8 px out |
| A valid graph shown as an empty page | `y = x³` zoomed out to ±6,554 shows "Enter an x-based expression to begin" |
| Paper keeps dark parts | An open endpoint is a near-black dot; two labels have a contrast near 1:1 |
| Five colours for every background | The sixth curve repeats the first; blue and violet are 2.8 apart for a colour-blind reader; four of the five fail on Paper |

The full list, with sizes and where each fix belongs, is §6 of the look document.

## What was read

About 30 papers, standards and product guides, **mostly in part**; each study says which parts. The ones the decisions rest on:

- Petroff, "Accessible Color Sequences for Data Visualization" (arXiv 2107.02270v3): the colour distance and its bar. Our calculation reproduces its published values.
- Bartram and Stone, "Whisper, Don't Scream: Grids and Transparency" (IEEE TVCG 2011): the grid's strength.
- While and Sarvghad, "Dark Mode or Light Mode?" (IEEE VIS 2024): offer both.
- The Chromium project's account of its lock icon (2018, 2023): safe is unmarked, trouble is marked.
- Pennycook et al., "The Implied Truth Effect" (2020, abstract only): why one word still says "Proved".
- Figma's account of its floating panels: why Analyze is docked.
- O'Shea (2012) and Hoffmann et al. (2006): the light's height, and mesh lines along x and y.
- Kovesi (arXiv 1509.03700) and Wegert (arXiv 1007.2295): a phase map must close on itself.

**Weak support, said plainly:** brackets rest on judgement, not on a study; the timing of "Checking…" and the view glide are to be tested; no colour-blind reader and no student has tried any of this.

## The brighter green

- With the other seven colours fixed, no clearly brighter green kept the distance.
- All eight were searched together: every combination on a fixed grid first, then small fixed steps from the best ones, with no randomness. Runs took seconds.
- Compared by eye as curves, in normal sight and two kinds of colour-blind sight: the old set (closest pair 18.3), a medium-bright green (18.0), a vivid green (17.2) and a lime (16.5). The vivid one was taken: its green has the same weight as the other curves.

## Kept outside git

The studies, their scripts and pictures, the mock pages and the colour search are in `.task_tmp/graph-e0-look/`: no code goes into git without a milestone, and the pictures are for private comparison only.
