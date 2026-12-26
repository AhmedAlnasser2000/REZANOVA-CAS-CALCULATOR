# Completion report — GRAPH3D-FIX1: 3D on a phone, the horizon, and moving while zooming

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

The owner's report of 2026-12-27, with two pictures: on a phone, typing and turning a 3D graph lag and crash the page; the light strip at the horizon is large and bright, like a fog; zooming while the mouse button is held to move makes the picture stutter. His choices on the same day, from mock sheets:

| Question | His choice |
| --- | --- |
| Horizon | No strip; the thin dim line is a setting, off at first |
| A half-typed formula that means a complex map | 3D stays until the row is finished (Enter, or leaving it); in 2D the view follows when typing rests for half a second |
| A notch of the wheel | Spread over about 0.1 s |
| Where the phone trouble is | An iPhone, while turning the graph with a finger |

## What was wrong, and what was done

1. **The crash.** Every opened 3D view made a graphics context, and none was ever let go: Three.js (r185) keeps every renderer that has drawn a lit surface registered with a lighting table that all of them share. Typing `z=sin(x)` passes through `z` and `z=si`, which are complex maps, so the page went from 3D to Complex and back with every formula. Eight formulas made 21 contexts, and Safari's engine allows 16. Now one context is kept and used by all 3D views, one after the other (`renderers/three/stage.ts`), and the view waits while a formula is typed (`graph-view-auto-switch.ts`).
2. **The freezes while typing.** The graphics card's program for a new formula was made while the page waited. It is made in the background now, and the drawing before it stays until it is ready. A phone's surface has as many points as its picture needs (224 instead of 384 on each side), and all height lines are one object.
3. **The horizon.** The sky keeps its colour down to the ground in all four spaces. "Light line at the horizon" (Settings, Graphing) and "Horizon line" (Grid & Axes, in 3D) bring a thin dim line, for all 3D graphs.
4. **The stutter.** A notch of the wheel changed the size by 14% in one frame, and the move under way went on with the distance from before the zoom. The notch is spread now, and the point in the hand stays under the pointer while moving and zooming.
5. **A press that was lost** (found through the test that failed on GitHub for #187). The view saves itself when it rests, and the saved view comes back to it a moment later. With two of them on their way, as on a slow device, the first was taken for a view from elsewhere: the graph turned back and dropped what the person was doing. The view knows every one it sent now (`three-controls/saved-views.ts`).
6. **The first picture** of a new 3D graph was drawn from an older, steeper view and then jumped. It opens with the right one now.

## Not done here

- No real iPhone was at hand: the numbers are from Safari's engine on a computer and from a slowed processor. The owner tries it on his phone.
- On an iPhone in Low Power Mode, which draws 30 pictures a second, the check for late pictures may keep surfaces coarse. To look at if he sees it.
