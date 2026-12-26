# Completion report — GRAPH-TRUTH1: what is untrue or broken in the Graphing page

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

The order of [the look](../../../../../docs/architecture/graphing/graphing-look.md) §6, chosen by the owner on 2026-12-25, and his go-ahead the same day with the 3D controls and changeable key bindings added (T2). Interface work only: the TypeScript engine gets no new kernel code. Subagents are allowed since T2 (owner: reviewer, implementer, researcher, tester); the root agent checks their work and commits. One commit per step. After T3 the milestone pauses on the owner's word (2026-12-25: "once T3 is done please open a PR, i will stop at T3 for now and record the changes. T4 and others start later"): T1 to T3 go to `main` in one pull request, and T4 to T6 start later.

| Step | Content | State |
| --- | --- | --- |
| T1 | Points and labels | committed (`da4281524`) |
| T2 | 3D numbers, light and controls, with changeable keys and mouse buttons (tried on a page first) | committed (`dc099a8c0`) |
| T3 | Axis numbers. Added by the owner during the step: the 2D/3D switch in the toolbar, and nothing on the page interferes with another thing | built |
| T4 | Colours and small defects | later, on the owner's word |
| T5 | Messages | later |
| T6 | Lines | later |

## T1 (`ui`): points and labels

**What a person sees.**

- A click on or beside a named point takes the point, with its name. The label stays until the next click, Escape or a move of the view.
- A click on the label, or Enter, opens up to sixteen digits and one sentence on how the value is known.
- The PROVED and VERIFIED pills are gone, on the graph, on complex maps and in Analyze.
- A number says how well it is known by how it is written: `2√3`, `0.347296…`, `1.00000`, `≈ 4`.
- A trace at no special point reads at the shortest decimal inside the clicked pixel, and the height is computed there.
- A curve stays selected while the view is moved or zoomed.

**How it is built.**

- `src/app/graphing/ptx/ptx-number-text.ts` writes every value from its state (exact, proved with a bound, not proved). The digits are cut from the exact decimal expansion of both ends of the proved range.
- `src/lib/graphing/analysis/known-value.ts` asks the existing solver port for exact rational values, exact roots, the exact vertex of a quadratic and guaranteed ranges.
- Analysis gives every height its own bound: roots, intercepts, turning points and crossings, on plain, piecewise, parametric, polar and implicit curves.

**Faults found on the way, and fixed.**

- Rounded coordinates were called exact (x² and y = 2 at "1.4142135623731"; now √2).
- The bound of a proved point on a curve was half the range it can lie in; it is now the whole range.
- A line's and a piecewise curve's guaranteed ranges never reached the finder for curves, so their crossings with a circle stayed unproved.
- A pointer step still waiting for its frame could hide the label of the curve clicked next. The new code brought this in, and it was caught before the report.

**Left as it is.** "≈" stays where today's engine proves nothing; the kernel removes it (K5, K6).

## T2 (`ui`): 3D numbers, light and controls

**What a person sees.**

- A click on a surface reads the height of the formula there. Before, it read the height of the drawn net, and with Height at 2x or 5x that number was multiplied too.
- On a wall that is drawn across a break, the graph is selected and a note says why there is no number.
- The light comes from above.
- A plain left drag turns, a right drag moves, the wheel zooms to what is under the pointer, a double-click brings a point to the middle. Arrows turn, Shift with an arrow moves, and Walk moves with W, A, S, D.
- Three axis balls in the corner replace the buttons Top, Front, Right and Iso. A house button goes back to the first view.
- Settings, Graphing, has the 3D controls: four ready sets, how it feels, and what does what, each input changeable. An input that already does something else is never taken without asking.
- A new graph opens with the whole surface in view. One that would look like a line from the usual side opens from another side.
- On a phone nothing covers anything else, down to 360 × 640 and 640 × 360. A small button opens the arrow buttons.
- Words and controls on the 3D graph can be read on light backgrounds.
- The Guide has the article "Control a 3D graph", with a picture.

**How it is built.**

- `src/app/graphing/three-controls/`: `surface-pick.ts` reads the point, `view-camera.ts` is the camera's arithmetic, `view-controller.ts` is the hands and the drawing outside React. `src/lib/graphing/three-controls/`: `bindings.ts` and `setting.ts`, the controls as data.
- `src/app/graphing/graph-camera.ts` is gone. The saved graph format did not change; old graphs open with their view.
- The desktop app keeps the setting (`src-tauri/src/lib.rs`), without looking into it beyond its size.
- No kernel code was added. The proof that a surface has no break in a cell is a question to the existing port.

**Helpers.** A researcher (how other 3D programs are controlled), a reviewer (16 points) and a tester (used the build as a person would). Their findings were checked one by one, and fixed except where listed below.

**Found on the way, and fixed.**

- The desktop app would have dropped the new setting, so a change there would have undone itself.
- z = x opened as an empty line, because the usual direction lies in that plane.
- A point that a slider carried onto a pole showed a number.
- The depth range of the drawing was fixed. It follows the zoom now.

**Left as it is.**

- A surface thousands of times as tall as it is wide still opens as a thin line (the look, item 21).
- Wireframe draws every cell and looks like noise (item 23).
- While the "+" menu of the tabs is open, the graph keeps its keys. This is the whole app's behaviour.
- An exact 0 that comes from a slider reads `0.00000`, because today's engine proves only a range there (the kernel, K5 and K6).

## T3 (`ui`): the numbers of the axes, and nothing that interferes

**What a person sees.**

- Every number is exactly the number of its line, at every zoom. Before, a number kept five decimals at most, so lines close in carried the same number.
- Moving the graph changes no number: it only slides, or leaves at the edge. While zooming, numbers fade with the zoom and settle within 0.15 s.
- Curves no longer run through the numbers. In long numbers the digits shared with the number before are fainter. Very large and very small numbers use powers of ten.
- Numbers of an axis out of view wait at the nearest edge.
- Each axis can count in multiples of π (Settings, Graphing, and Grid & Axes on the graph). The curve stays the same.
- Polar grids write `π/6`, begin finer angles only where there is room, and keep their distances when the middle is out of view.
- Zooming in ends where the computer has no numbers in between, and says so.
- The 2D/3D switch is in the toolbar. With only Complex open it waits on 2D; with Both it turns the Real graph.
- An open menu or panel lies wholly on top of what it covers; at rest no two things share a place.
- The chip that names the view ("Real · SVG reference") stands at the bottom right beside REZANOVA | Graphing (owner's wish of 2026-12-25). The toolbar has its room: at 1280 px every control fits without the "…" button. In windows up to 1100 px wide the chip gives way.

**How it is built.**

- `src/lib/graphing/axes/`: `exact-lines.ts` counts lines in whole numbers, `axis-numbers.ts` decides which carry a number, `axis-layout.ts` and `polar-lines.ts` place them, `number-fade.ts` is their strength. They replace `sampling/grid.ts`.
- The numbers have a layer of their own above the curves. The grid scene is version 3 and lives in memory only; the saved graph format did not change.
- The setting `graphAxes` follows T2's `graph3dControls`.
- `src/app/graphing/useMenuBeside.ts` opens the menus of the expression list in the browser's top layer. Everything that stands on the graph is locked in a layer of its own.
- `mostZoom` in `graph-pointer-gesture.ts` is the one zoom limit for wheel, pinch and complex maps; `withinZoomLimit` keeps every other way to a view (Auto-Fit, Recenter, 1:1) inside it.
- No kernel code was added.

**Found on the way, and fixed.**

- An old crash: the list of places to click was filled with squares far outside the picture. Zooming far into a curve filled the memory until the page stopped.
- On phones "…" opened under the expression list, so Grid & Axes could not be tapped. Grid & Axes left the window on a phone and a tablet.
- The menus for a curve's style, a slider's play options, a piecewise branch and "+ Add item" were cut off by the list. The Examples window lay partly under the graph.
- Slivers of covered buttons stuck out beside Analyze.
- The hint on an empty graph shared its place with the numbers.
- Firefox draws the thin space between groups of digits as wide as a digit, so long numbers left the picture there. The gap is a distance now.
- The desktop app would have dropped the choice for the axes, because it keeps only settings it knows. Its Rust side knows `graph_axes` now.
- The first version was slower than `main` while zooming (numbers drawn twice in a frame, a page layout after every step, rings of over a hundred pieces). Rings are cubic arcs now, at most a fiftieth of a pixel off their circle.
- The corpus of formulas for the Rust kernel was behind since T1: it collects the formulas of all tests, and T1 and T2 had added 38. It is written again (661 formulas, 21,609 answers) and pinned. Compared formula by formula, there is no new difference between the two engines; only the counts moved. T2's check of the static tests had missed this. T3 then missed the corpus's second pin, `crates/rezanova-graph-wasm/tests/corpus-digest.txt` (every answer through the WebAssembly boundary): #179's Rust checks failed on it, and it was merged before they had ended. The pin follows in a small pull request of its own: 4,187 calls instead of 3,987. Today's kernel still gives the old digest on the old corpus, so no old answer changed. The corpus tool now names both pins.

**Found by the reviewer, and fixed.** Every one was checked against the code first, and each has a test now.

- Auto-Fit, Recenter and 1:1 did not know the zoom limit. On the curve y = 4·10¹⁵ ten numbers stood on four places.
- Opening Analyze on an empty graph moves the hint, and the numbers did not know its new place.
- "As close as it goes" stayed after the view had changed in another way.
- Far in, distances on a polar grid could vanish or swap while the graph only moved. Each one now decides for itself, angles too.
- A view as wide as the computer's numbers reach would have stopped the page. No way there is known in ordinary use.
- A menu stayed open when its row was scrolled out of the list. It closes.
- The y axis had no 0 when x = 0 was out of view.
- At the closest zoom on a very low graph, 1:1 could try for ever. This is older than T3.
- Two rare effects of rounding: a number missing at the edge after a resize, and a step that changed while moving at exactly round views.

**Found by the tester, and fixed.**

- With 1:1 on, the graph zoomed out at every change of its size and never came back (older than T3; four changes between Real and Both made 20 units 323). T3's toolbar made phones open that way. The view that was asked for is kept now, and every size starts from it: back at the old size, the old view is back. A phone opens at ±10, before T3 at ±22.
- Near some zooms the two sides of zero showed different numbers, because a minus needs room.
- A polar grid had no distances while its middle was near the right or the lower edge.
- "Switch to Polar grid" stood on the complex map and on 3D graphs, where it does nothing.
- The note "As close as it goes" covered a number.

**Older than T3, found on the way, and left for later steps.**

- For T4: a phone on its side opens with the list over half the graph; after turning a phone, the "+" and "☰" of the tabs lie on the tab's own buttons; the maths keyboard covers the field on a phone on its side; Tab does not reach an open Grid & Axes panel.
- For T5: "Enter an x-based expression to begin" also shows when a curve is only out of view or a parameter has no value.
- For the kernel: very far in ("Precise mode"), a region that covers the whole picture, such as y < x² deep inside, is left empty. At ordinary zooms it is filled. Seen while the pictures were taken; `main` does the same.
- For item 15 of the look: Auto-Fit goes further out at each press on curves such as sin x.
- Outside Graphing: a card in Settings, General is cut at the right at 1280 × 800; two menus of the tabs do not follow the arrow keys.

**Left as it is.**

- 5, 15 and 25 leave once while zooming in and come back (known cost of steps 1, 2, 5).
- Multiples of π go over to plain numbers finer than π/1800.
- Fading numbers cost a little: twelve wheel steps on a page with ten curves take 7% more of the computer's time, moving a polar grid 11% more. Every frame stays within 17 ms.
- 3D graphs and complex maps have no axis numbers yet (the look, item 22 and the smaller items).
