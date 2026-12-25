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

The order of [the look](../../../../../docs/architecture/graphing/graphing-look.md) §6, chosen by the owner on 2026-12-25, and his go-ahead the same day with the 3D controls and changeable key bindings added (T2). Interface work only: the TypeScript engine gets no new kernel code. Subagents are allowed since T2 (owner: reviewer, implementer, researcher, tester); the root agent checks their work and commits. One commit per step, each after its report and the owner's word; one pull request at the end.

| Step | Content | State |
| --- | --- | --- |
| T1 | Points and labels | committed (`da4281524`) |
| T2 | 3D numbers, light and controls, with changeable keys and mouse buttons (tried on a page first) | built |
| T3 | Axis numbers | next |
| T4 | Colours and small defects | planned |
| T5 | Messages | planned |
| T6 | Lines | planned |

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
