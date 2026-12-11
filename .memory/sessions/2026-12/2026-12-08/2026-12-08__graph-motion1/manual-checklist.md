# Manual checklist — GRAPH-MOTION1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live

For the user, in the desktop app, before merging. Launch from the branch's worktree with a throwaway profile (this branch stores sliders in a shape `main` cannot read):

```bash
cd ~/.cache/rezanova-worktrees/graph-motion1
XDG_DATA_HOME=/tmp/rezanova-motion1-profile \
CARGO_TARGET_DIR=/home/ahmed/Documents/Calculator/src-tauri/target \
npm run tauri:dev
```

Open a new Graph for each part. Each line says what to do and what should be seen.

## 1. A dragged slider (M1)

1. Type `a = 1`, then `y = sin(ax)`. Drag the slider. The curve follows the hand without pauses; the readout and the Value box show the same exact value.
2. Click the curve so that its roots and turning points show, then drag the slider. The markers hide while it moves and are back, in their new places, at the release.
3. Press Undo once. The whole drag is undone.
4. Type `0.5` in Step and drag. The slider moves in steps of 0.5. Clear the Step box. It is continuous again.
5. Click the slider and press the right arrow key. The value moves by one small step and is saved when the key is released.
6. Type `x^2 + y^2 = a^2` and drag the slider. The circle follows.

## 2. Play (M2)

1. With `a = 1` and `y = sin(ax)`, press Play. The knob glides, turns at both ends, and the readout follows.
2. Press Pause. The readout is an exact value. One Undo returns to 1.
3. Open the button beside Play (it shows `⇄ 1×`). Choose Once and 4×, press Play. It stops by itself at the maximum. Press Play again: it starts over from the minimum.
4. Choose Repeat. Play jumps back to the minimum at the end.
5. Choose Indefinitely and press Play, then Pause after the knob has passed the old maximum. The Max box shows the grown range. One Undo restores value and range.
6. Type `1` in Step and press Play. Only whole values show.
7. While it plays, drag the knob and let go. It follows the hand, then Play carries on from there.
8. Close and reopen the graph tab while a slider plays. The slider is not playing; its mode and speed are kept.

## 3. Typing and the finished picture (M3)

1. Type `y = x^2`, then change it to `y = x^3`. The curve changes at once and is sharp at once.
2. Type `y = sin(10x)`. No broken zigzag flashes before the right curve.
3. Type `y = x^2 +` and stop. The old curve stays for a moment; then the message appears and the curve goes. Add `3`. The curve is back at once.
4. With one row showing an error, edit another row. It is drawn at once.
5. Click a curve. Its roots and turning points appear sooner than they used to.
6. Open Analyze on a heavy curve. If its search runs out of time, the panel says that there may be more, and the status line says that some points may be missing.

## 4. Pan and zoom (M4)

1. Drag the graph of `y = sin(10x)`. The curve stays right while it moves and fills in at the edges at once.
2. Scroll the wheel. The picture is sharp and the markers are there as soon as the wheel stops, with no pause.
3. Scroll in one long motion. It zooms as far as the wheel is turned.
4. Type `f(z) = z^2` and scroll in the complex pane. It behaves the same.
5. Zoom by single notches on a graph with many rows. Tell me if it stutters on this machine.

## 5. Things that should be unchanged

1. Old graphs with sliders open as before, with their steps.
2. A Note row, a Point Set row and a piecewise row edit as before.
3. Tracing a curve with the pointer works after a pan, a zoom and a slider release.
4. 3D: orbit and pan as before (not part of this milestone).
