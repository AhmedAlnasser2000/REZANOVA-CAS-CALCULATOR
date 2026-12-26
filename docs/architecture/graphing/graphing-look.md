# The Look of Graphing

Date: 2026-12-25. Status: **decided by the owner on 2026-12-25; being built.** GRAPH-TRUTH1 has built items 1, 2, 3, 5, 10 and 14 of §6 and three of the five parts of item 9 (its steps T1 to T3). It pauses there (owner, 2026-12-25); T4 to T6 start later, on his word. This is what GRAPH-E0's rest settled: how the graph, its answer states and its frame look in 2D and 3D, and the order of the work that gets there. The evidence (four specialist studies, their review and the mock sheet) is in E0's dossier, `.memory/sessions/2026-12/2026-12-05/2026-12-05__graph-e0/look-report.md`.

Companion documents: the [roadmap](graphing-roadmap.md), the [outcome ladder](graphing-outcome-ladder.md) and the [motion rules](graphing-motion-rules.md).

## 1. The decisions

| # | Question | Decided |
| --- | --- | --- |
| 1 | How loudly proof speaks | **Quiet.** A proved graph carries no mark. Only a doubt is marked, and one muted word under the graph speaks for the rest. |
| 2 | The mark of an undecided place | **Four corner brackets**, with light lines inside when the place is large. |
| 3 | Digits on a label | **Six, then more on a click** (sixteen). |
| 4 | The frame | **One slim bar**, no gaps or boxes; a row's buttons appear when it is pointed at. |
| 5 | Backgrounds, lines, colours | **Three backgrounds** (Dark, Light, Midnight), a line that is **plain or glowing**, and **eight colours** per background, with a brighter green on dark (§3). |
| 6 | The grid's strength | **Medium**, and **a setting** with Light, Medium and Strong (§4). The setting is the owner's addition. |
| 7 | The 3D surface | **Satin**, in the curve's own colour. Matte, metallic and coloured by height stay available. |

## 2. The answer states

The states are the ladder's. Nothing depends on colour alone, a number is cut and never rounded, and a finished picture shows no "≈".

| State | On the graph | Words |
| --- | --- | --- |
| all proved | nothing | "Proved", 12 px, muted, in the status line |
| exact | plain disc | `x = 2√3`; opened: "Exact value." |
| proved, within a tiny range of a round number | plain disc | zeros after the point: `Maximum (−1.00000, 3.00000)`; a plain −1 is only for a value proved exactly (owner, 2026-12-25: "Zeros after the point") |
| proved | plain disc | `x = 0.347296…`; opened: "Proved: exactly one root here, and every digit shown is right." |
| proved count | disc in a 1.5 px ring at the true size, at least 22 px, with the number beside it | "2 roots here"; opened: "Proved: 2 roots in this ring. They may be one double root or two very close ones." |
| undecided | the curve, inside four corner brackets: 1.5 px, arms 6 px, 4 px clear of the curve, at least 16 px across; past 24 px, light lines at 45° inside | status line: "Proved, except 1 marked place"; opened: "Undecided at this zoom. Nothing outside these marks is missing. Zoom in to look closer." |
| still working | the curve in full colour at once, no markers; after half a second, a 2 px line on the top edge | after half a second, "Checking…" |
| out of memory | amber brackets with crossed lines | "Memory ran out in 1 marked place. Zoom in there to finish it." |
| unsupported | nothing | the reason, in the row |

- A count that comes from a complex disc may hold two roots that are not real. It then reads "2 roots, real or complex".
- Dashes mean asymptotes and edges that are not included, and nothing else. A hidden part of a 3D curve fades to 35%.
- On a 3D surface the brackets' lines stay fixed to the screen, with a 1.5 px outline.
- Bracket colours: `#c9d6cf` on Dark, `#c9d6e4` on Midnight, `#36433c` on Light. Amber: `#f2b76f` on Dark and Midnight, `#9a5a00` on Light.

The states themselves come with the kernel. What the interface can do before then is in §6.

## 3. Backgrounds, lines and colours

| Background | Canvas | Replaces |
| --- | --- | --- |
| Dark | `#081416` | Technical; Luminous is Dark with the line set to Glow |
| Light | `#f4f0e6` | Paper |
| Midnight | `#071523` | Aurora |

A saved graph keeps its background and its line finish: the four stored theme names map onto these. The line is 2.25 px in every renderer. **Glow** is one 3 px blur for every curve and works on all three backgrounds.

| | blue | orange | green | pink | yellow | violet | cyan | grey |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Dark and Midnight | `#aebdff` | `#e66700` | `#05d372` | `#b764a5` | `#ffe806` | `#895fff` | `#78fff2` | `#98918b` |
| Light | `#1e57ff` | `#913a00` | `#2f9a6a` | `#db53a7` | `#9e8700` | `#4800a2` | `#015463` | `#35342d` |

- **Why the dark set changed.** The first proposal's green (`#289666`) looked dull. With the other seven colours fixed, no clearly brighter green keeps its distance from them, so all eight were searched together, each held inside its own name, on a fixed grid and then in fixed steps (no randomness).
- **How far apart they are.** The distance is CAM02-UCS, the smallest over normal sight and full red-, green- and blue-blindness (Machado's simulation), as in Petroff 2024. The closest pair is 17.2 on Dark and 18.8 on Light. Petroff's own sets have 18.1 for eight colours and 16.2 for ten. The first proposal had 18.3 and today's five colours have 2.8. A green of medium brightness (`#00ae67`) would have kept 18.0 and still looked dull beside the others.
- **Contrast with the canvas:** at least 4.5:1 on Dark and Midnight (the green went from 5.0 to 9.4), and at least 3.1:1 on Light.
- From the ninth curve the colours repeat, and each curve's name is printed at its end.
- "Accessible colors" no longer changes the curves, because the set is safe by default.
- These are computed values. No colour-blind reader has tested them yet.

## 4. The grid

A setting named **Grid** with three strengths. It opens on Medium. Each value is the opacity of the major and minor lines.

| | Light | Medium | Strong |
| --- | --- | --- | --- |
| Dark and Midnight (white) | 0.12 / 0.06 | **0.16 / 0.08** | 0.35 / 0.12 |
| Light (`#141e1a`) | 0.15 / 0.075 | **0.20 / 0.10** | 0.44 / 0.15 |

- It stands with the grid's other controls: the kind, major lines, minor lines and axis numbers, which stay as they are.
- It is the person's own setting (owner, 2026-12-25): it is remembered and holds for every graph, 2D and the 3D floor alike. A graph sent to someone shows with their own strength.
- At every strength a step of 1 or 5 is divided by five and a step of 2 by four, so that the minor lines pass through the whole numbers; the lines sit on device pixels. The division is built (GRAPH-TRUTH1, T3); the strengths and the setting come with item 16.

## 5. The frame and the 3D surface

**The space around a 3D graph** (owner, 2026-12-25 and 26; built by [APP-FRAME1](../app-shell/app-frame1-spec.md), F3b, its §7): Studio, Day, Evening or Dark, with an endless ground at height zero and a first view low enough to show the horizon. The backgrounds of §3 are for 2D.

- **The horizon** (owner, 2026-12-27, from mock sheets; GRAPH3D-FIX1): the sky keeps its colour down to the ground, with no light strip. A thin dim line is a setting for who needs one ("Light line at the horizon", off at first), for all 3D graphs.
- **While a formula is typed in 3D** the view stays in 3D; a complex map opens Complex when its row is finished (Enter, or leaving it). In 2D the view follows when typing rests for half a second.
- **One graphics context** serves all 3D views, one after the other. Three.js never lets go of a renderer that has drawn a lit surface, so a context per view fills a phone's memory. New 3D code takes its context from `renderers/three/stage.ts`.
- **A notch of the wheel** is spread over about 0.1 s, and the point in the hand stays under the pointer while moving and zooming at once.

- **Frame:** no gaps or cards, 1 px dividers; toolbar 44 px, status line 26 px. Built with [APP-FRAME1](../app-shell/app-frame1-spec.md) (F3), tab strip included: at 1440 × 810 the graph went from 45% to 67% of the window.
- **Rows:** at least 48 px; the eye and "⋯" on hover, focus or selection, and always on touch.
- **Surface:** the curve's own colour; satin is roughness 0.38 with reflections at 0.12. The floor stands at the bottom of the view box, with numbers on the nearest edges.

## 6. The order of the work

**First, what is untrue or broken** (the owner chose this order on 2026-12-25: the mock sheets, then these). Size is small, medium or large.

| # | Change | Needs | Size |
| --- | --- | --- | --- |
| 1 | 3D: a picked point's height is computed from the formula; nothing is printed where it disagrees with the drawn surface. Built (GRAPH-TRUTH1, T2): the notes below | interface | small |
| 2 | A click on a named point keeps the point and its name; a free trace shows the shortest decimal inside the clicked pixel. Built (GRAPH-TRUTH1, T1): the notes below | interface | medium |
| 3 | The PROVED and VERIFIED pills go, and so does "≈" beside a proved value. Built (GRAPH-TRUTH1, T1) | interface | small |
| 4 | The colour-blind phase map becomes a closed ring (`#e8b019`, `#f4f1ea`, `#3f7fe0`, `#1b2430` at 0, π/2, π, 3π/2), so it draws no false cut | interface | small |
| 5 | Axis numbers are no longer cut or struck through, stay in view, and match the step. Built (GRAPH-TRUTH1, T3): the notes below | interface | small, then medium |
| 6 | The empty page's hint no longer suggests `x² − 4`, because typing `x^2-4` straight puts the −4 in the power (§7) | interface | small |
| 7 | "Enter an expression" shows only when every row is empty; each message says what is wrong and what to do | interface | small |
| 8 | On Paper, open points are filled with the canvas colour and every label is readable. The controls and words on the 3D graph, the 2D/3D switch and the empty page's hint are readable since T2 (owner: "make sure controls or text is visible on white themes") | interface | small |
| 9 | (Its phone parts are built by [APP-FRAME1](../app-shell/app-frame1-spec.md), F4.) Five plain defects: the switch over the panel's title, the phone menu and the dead 3D button on complex maps (these three built, GRAPH-TRUTH1, T3), the phone strip, the focus outline. Seen by T3's tester and part of this: a phone on its side opens with the list over half the graph, and the maths keyboard covers the field there; after turning a phone the tabs' "+" and "☰" lie on the tab's own buttons; Tab does not reach an open Grid & Axes | interface | small |
| 10 | The 3D sky light points up. Built (GRAPH-TRUTH1, T2) | interface | small |
| 11 | Even dashes (8 on, 6 off, along the curve) and one stroke width in every renderer | interface | medium |
| 12 | No false walls on `z = tan x`, no torn edge on a half-sphere | kernel | large |
| 13 | No false corner on `sin(1/x)`; doubt marked in its place | kernel | large |

**GRAPH-TRUTH1** builds the first group in six steps, one commit each: T1 points and labels (items 2 and 3); T2 3D numbers, light and controls (1, 10 and 14); T3 axis numbers (5), the 2D/3D switch in the toolbar and the rule that nothing interferes with another thing (part of 9); T4 colours and small defects (4, 8 and the rest of 9); T5 messages (6 and 7, and the half second); T6 lines (11). T1 to T3 are built and go to `main` together; T4 to T6 start later, in a pull request of their own (owner, 2026-12-25). Items 12 and 13 wait for the kernel.

How T1 writes a value:

- Each coordinate has its own state: exact, proved with its own bound, or not proved. A coordinate is never proved by its neighbour's proof, and a bound is never assumed: it comes from rational arithmetic or from a guaranteed range.
- A label shows six digits and an opened one up to sixteen, cut and never rounded, and only the digits that both ends of the proved range share. Dots follow a cut number.
- "≈" stays on every value today's engine has not proved: limits at a hole, most values on complex maps, the parameter at a named point.
- Names: `Root x = …`; every other point as a pair (`y-intercept (0, 1)`, `Maximum (…, …)`); `Hole (2, undefined) · limit ≈ 4`.
- A click within 12 px of a named point takes it (20 px for a finger). The label stays until the next click, Escape or a move of the view. A click on the label, or Enter, opens more digits and one sentence. The curve stays selected while the view moves; a click on empty space lets it go.
- "Proved: a root is here" is what today's engine can say. "Exactly one root" comes with the kernel.

How T2 reads a point and moves the view:

- **The number is the formula's, not the drawing's.** The line of sight through the clicked pixel is followed to the drawn net, cell by cell, on the same net the graphics card draws. The crossing with the surface itself is then proved within one cell of that net. x and y are the shortest decimals within a pixel of the click, and z is computed from the formula there and written by T1's rules.
- **No number where the picture is not the surface.** A number shows only when the drawn place and the true place are within a pixel, or when the function is proved to have no break in that cell. A click on the wall that is drawn across a break selects the graph and says why there is no number. So does a point that a slider carries onto a pole.
- **Curves on the floor** read as they do in 2D.
- **The controls are data.** An input is a short text (`drag:0`, `Shift+drag:0`, `scroll`, `key:KeyF`, `char:+`), and four ready sets give each action its inputs. The setting `graph3dControls` keeps the chosen set and only what the person changed, for each set. A damaged entry is left out by itself. The desktop app keeps the setting too.
- **Letters and digits count by their place on the keyboard,** signs by what they print; where both fit, the place wins.
- **The view is drawn outside React,** once per display frame, and saved when it rests. A new graph opens with all of it in view, unless the person moved it first.
- **The first direction** is the usual one, unless the surface would look like a line from there, as z = x does. Then the view is turned about the z axis in steps of 30°. "Like a line" is measured: from the usual side the surface covers less than a quarter of the picture that it covers from its best side. The house button goes back to the same direction.
- **How close the camera comes** follows the floor (a five-hundredth of its shorter side) and not the height, because a surface may be thousands of times as tall as it is wide. Such a surface still opens as a thin line; the height range of item 21 is the answer to that.
- **Readable on every background.** A browser test measures the contrast of everything written on the 3D graph and its frame: at least 4.5:1 for words.

How T3 numbers the axes (owner's choices, 2026-12-25):

- **A line is a whole number times 1, 2 or 5 times a power of ten,** counted in whole-number arithmetic, never reached by adding rounded steps. Its text is written from its digits, so a number is exactly the number of its line at every zoom. The step follows the zoom alone.
- **Each number decides for itself** whether it shows, from its own value and the zoom. Moving the graph changes nothing about it. Zooming in, the numbers that show stay, except that 5, 15 and 25 leave once and come back, because 5 is no multiple of 2.
- **While zooming a number is as strong as the share of the zooms within 7% at which it shows,** and it settles within 0.15 s. With reduced motion it changes at once.
- **Writing:** groups of three from five digits on. From seven digits on every decimal of the step is written, and the digits shared with the number before (on the side of zero) are fainter. Powers of ten (`2.5×10⁶`) when the step is a million or more, and near zero when it is a millionth or less.
- **Place:** on the axes, above the curves, with an outline in the background's colour. For an axis out of view they wait at the nearest edge. No number stands under a control of the graph.
- **Multiples of π are a setting for each axis** (`graphAxes`, the person's own, for all 2D graphs, in Settings and under Grid & Axes): from π/1800 up, each part of π containing the next coarser one. Finer than that, plain numbers go on. A curve never changes with it.
- **Polar grids** write angles as parts of π at the edge of the picture, and begin a finer angle only where there is room for it. Distances stay plain; with the pole out of view they stand on the line from it through the middle, each where a number of its length has room in every direction.
- **Zooming in ends** where one pixel is as small as the step between two neighbouring numbers of the computer, and says so. No other way to a view (Auto-Fit, Recenter, 1:1) leads closer. Zooming without an end is a step of its own in Rust (roadmap §2.3).
- **Method:** the wish that a label shown at one zoom does not vanish at the next is D1 of Been, Daiches and Yap (2006); a zoom range for each label, chosen once and independent of the view, follows Been, Nöllenburg, Poon and Wolff (2010); the outline is supported by the reading test of Jankowski and others (2010), more clearly on dark backgrounds than on light ones.

**Nothing interferes with another thing** (owner, 2026-12-25; T3, for every later step too):

- **At rest no two things share a place.** The 2D/3D switch is in the toolbar, for the page and not for a pane. With only Complex open it waits on 2D; with Both it turns the Real pane. The chip that names the view stands in the status bar beside REZANOVA | Graphing (owner, 2026-12-25), so the toolbar has its room.
- **An open menu or panel may lie over other things, and is then wholly on top:** it has a solid background, nothing is drawn over it, every control in it can be pressed, and it stays inside the window.
- **How:** everything on the graph is locked in a layer of its own. Menus of the expression list and the Examples window open in the browser's top layer, where nothing can cut them off. Such a menu closes when its row is scrolled out of the list.
- **The browser test** `graphing-panels.spec.ts` checks this in five window sizes, in 2D, 3D, Complex and Both. A new thing on the graph belongs in its list.

**Then, the look and the handling.** All interface work unless stated.

| # | Change | Size |
| --- | --- | --- |
| 14 | Moved to the first group (owner, 2026-12-25) and built (GRAPH-TRUTH1, T2): the 3D controls, and a setting to change their keys and mouse buttons. A plain left drag turns, right drag moves, the wheel zooms to the surface under the pointer; arrows, +, − and Home. The owner tried them on a page before they were built | medium |
| 15 | 2D: +, − and Home in the corner and on the keys; arrows pan; Fit frames the curves, and a second press changes nothing (today it goes further out each time on sin x) | medium |
| 16 | The grid of §4, with its setting | small |
| 17 | The frame of §5. Built ([APP-FRAME1](../app-shell/app-frame1-spec.md), F3) | medium |
| 18 | The rows of §5, and with them the compact slider row (§7): about 76 px instead of 201, with range, step and speed opening on demand | medium |
| 19 | Markers shown without a click on the row being edited; a kind is hidden when its markers are closer than 12 px | medium |
| 20 | Analyze: one line per point, no duplicates. It stands beside the graph since [APP-FRAME1](../app-shell/app-frame1-spec.md) (F3) | medium |
| 21 | 3D view box with a height range; "Fit height" shows its factor. A proved cut edge needs the kernel | medium |
| 22 | 3D axis numbers and letters; the floor at the bottom of the box | medium |
| 23 | The 3D surface of §5; "Lines: Mesh, Contours, None" in place of Wireframe | medium |
| 24 | The backgrounds, lines and eight colours of §3 | small |
| 25 | One View panel for everything about appearance; eight controls on the bar | medium |
| 26 | Keyboard tracing starts at the visible point nearest the centre; Up and Down change curve | small |

**With the kernel (K5 and K6):** the states of §2 other than "still working" and "unsupported", on 2D curves and on 3D surfaces.

Smaller items, unordered: one system of text sizes (16, 14, 12), corners (4, 8) and heights (32, 40); panels that open in 250 ms and close in 167 ms; tooltips on every icon; axis numbers and size lines on complex maps; the 3D key light on the camera; "See through" for surfaces.

## 7. Settled by question, and open

Settled by the owner on 2026-12-25:

1. **Exponent typing stays as it is** ("Keep it as today"): `+`, `−` and `=` stay in the exponent, as the shared editor does on purpose (EDITOR-KEYFLOW1), so a power like 2n + 1 needs no bracket. Only Graphing's misleading hint changes (item 6).
2. **"Checking…" appears after half a second.** Today's "Drawing…" label waits 120 ms (motion rules §6) and changes with this.
3. **The compact slider row is built with the new rows** (item 18), not after the switch to Rust as he first thought. The deeper analysis of a parameter (roadmap §2.3) still waits for the kernel.
4. **The grid's strength is remembered for the person,** not with each graph.
5. **A value proved only to within a tiny range of a round number shows zeros after the point** (`1.00000`). A plain `1` is for a value proved exactly, and "≈" for one that is not proved.

Open: whether the page around the Light background turns light too. Light looks like a cut-out inside a dark page. It is a visual choice, so mock-ups come first, with item 24.
