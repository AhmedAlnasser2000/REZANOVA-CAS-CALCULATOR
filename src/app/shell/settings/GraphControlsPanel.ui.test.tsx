// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { DEFAULT_GRAPH_THREE_CONTROLS, type GraphThreeControlsSetting } from '../../../lib/graphing/three-controls/setting';
import { DEFAULT_SETTINGS, type Settings } from '../../../types/calculator';
import { SettingsPage } from '../SettingsPage';
import { GraphControlsPanel } from './GraphControlsPanel';

/** The panel with the setting it changes; `now()` is the newest. */
function panel(first: GraphThreeControlsSetting = DEFAULT_GRAPH_THREE_CONTROLS) {
  let latest = first;
  function Held() { const [setting, setSetting] = useState(first); return <GraphControlsPanel onChange={(next) => { latest = next; setSetting(next); }} setting={setting} />; }
  render(<Held />); return () => latest;
}
const row = (name: string) => screen.getByRole('group', { name });
const ask = (name: string) => { fireEvent.click(within(row(name)).getByRole('button', { name: `Add to ${name}` })); return within(row(name)).getByRole('group', { name: `New input for ${name}` }); };
const press = (box: HTMLElement, init: object) => { fireEvent.pointerDown(box, { button: 0, ...init }); fireEvent.pointerUp(box, { button: 0, ...init }); };

describe('the 3D controls in Settings', () => {
  it('changes what the mouse and the keys do on 3D graphs from the Graphing category', () => {
    const onPatch = vi.fn();
    render(<SettingsPage initialCategoryId="graphing" onClearHistory={vi.fn()} onPatch={onPatch} onResetCalculatorMemory={vi.fn()} settings={DEFAULT_SETTINGS satisfies Settings} />);
    fireEvent.click(screen.getByRole('radio', { name: /^Trackpad/u })); expect(onPatch).toHaveBeenLastCalledWith({ graph3dControls: { set: 'trackpad', feel: {}, inputs: {} } });
    fireEvent.click(screen.getByRole('switch', { name: 'Glide' })); expect(onPatch).toHaveBeenLastCalledWith({ graph3dControls: { set: 'suggested', feel: { glide: true }, inputs: {} } });
    const box = ask('Turn'); expect(box).toHaveFocus(); expect(box).toHaveTextContent('Hold a mouse button here and let go, or scroll here.'); press(box, { button: 1, ctrlKey: true });
    expect(onPatch).toHaveBeenLastCalledWith({ graph3dControls: { set: 'suggested', feel: {}, inputs: { suggested: { turn: ['drag:0', 'Ctrl+drag:1'] } } } });
  });

  it('says who has an input already, and moves it only when told to', () => {
    const now = panel(); press(ask('Move'), {}); expect(within(row('Move')).getByRole('status')).toHaveTextContent('Left drag is now “Turn”.'); expect(now()).toBe(DEFAULT_GRAPH_THREE_CONTROLS);
    fireEvent.click(screen.getByRole('button', { name: 'Leave it' })); expect(now()).toBe(DEFAULT_GRAPH_THREE_CONTROLS); expect(within(row('Move')).getByRole('button', { name: 'Add to Move' })).toHaveFocus();
    press(ask('Move'), {}); fireEvent.click(screen.getByRole('button', { name: 'Use it for “Move”' })); expect(row('Turn')).toHaveTextContent('Not set'); expect(row('Move')).toHaveTextContent('Left drag');
    fireEvent.click(screen.getByRole('button', { name: 'Undo my changes' })); expect(row('Turn')).toHaveTextContent('Left drag'); expect(screen.queryByRole('button', { name: 'Undo my changes' })).toBeNull();
    // That button is gone, so the focus goes to the chosen set and not to the top of the page.
    expect(screen.getByRole('radio', { name: 'Suggested' })).toHaveFocus();
  });

  it('records keys by their place and signs by what they print, and says why it refuses some', () => {
    const now = panel(); let box = ask('Zoom in'); fireEvent.keyDown(box, { key: 'k', code: 'KeyK', ctrlKey: true }); expect(box).toHaveTextContent('Keys with Ctrl, Alt or ⌘ belong to the browser.');
    fireEvent.keyDown(box, { key: 'F2', code: 'F2' }); expect(box).toHaveTextContent('F1 to F12 belong to the browser.'); fireEvent.keyDown(box, { key: 'Shift', code: 'ShiftLeft', shiftKey: true }); expect(box).toBeInTheDocument();
    fireEvent.keyDown(box, { key: 'ش', code: 'KeyA' }); expect(now().inputs.suggested!.zoomIn).toEqual(['char:+', 'char:=', 'key:KeyA']); expect(row('Zoom in')).toHaveTextContent('A');
    box = ask('Zoom in'); fireEvent.keyDown(box, { key: 'Escape', code: 'Escape' }); expect(screen.queryByRole('group', { name: 'New input for Zoom in' })).toBeNull(); expect(within(row('Zoom in')).getByRole('button', { name: 'Add to Zoom in' })).toHaveFocus();
    fireEvent.click(within(row('Zoom in')).getByRole('button', { name: 'Remove = from Zoom in' })); expect(now().inputs.suggested!.zoomIn).toEqual(['char:+', 'key:KeyA']);
  });

  it('takes a double-click of the left button only, and keeps the browser’s menu away', () => {
    const now = panel(); const box = ask('Bring a point to the middle'); press(box, { button: 2 }); expect(now()).toBe(DEFAULT_GRAPH_THREE_CONTROLS);
    const note = screen.getByText('A double-click uses the left button.'); expect(note.closest('[role="status"]')).not.toBeNull(); press(box, { button: 0, shiftKey: true }); expect(now().inputs.suggested!.centre).toEqual(['double:0', 'key:KeyF', 'Shift+double:0']);
    const menu = () => fireEvent.contextMenu(document.body); expect(menu()).toBe(false); expect(menu()).toBe(true); press(ask('Look around'), { button: 3 }); expect(menu()).toBe(true); press(ask('Look around'), { button: 2, altKey: true }); expect(menu()).toBe(false);
  });

  it('takes a scroll or a pinch where it can be used, and keeps the page still under it', () => {
    const now = panel(); const wheel = (box: HTMLElement, init: WheelEventInit) => { const event = new WheelEvent('wheel', { bubbles: true, cancelable: true, deltaY: 5, ...init }); fireEvent(box, event); return event.defaultPrevented; };
    let box = ask('Turn'); fireEvent.keyDown(box, { key: 'k', code: 'KeyK' }); expect(box).toHaveTextContent('K is a key. This row takes the mouse and trackpad only.'); expect(wheel(box, { ctrlKey: true })).toBe(true); expect(box).toHaveTextContent('A pinch can only zoom.'); wheel(box, { altKey: true }); expect(now().inputs.suggested!.turn).toEqual(['drag:0', 'Alt+scroll']);
    box = ask('Zoom'); wheel(box, { ctrlKey: true, shiftKey: true }); expect(now().inputs.suggested!.zoom).toEqual(['scroll', 'pinch', 'Shift+pinch']);
  });

  it('says why a mouse row takes no key, and offers what the key can do instead', () => {
    const now = panel(); const pressKey = (name: string, key: string, code: string) => { const box = ask(name); fireEvent.keyDown(box, { key, code }); return box; };
    const box = pressKey('Move', 'k', 'KeyK'); expect(within(box).getByRole('status')).toHaveTextContent('K is a key. This row takes the mouse and trackpad only.A key moves the graph one way. Which way should K move it?');
    expect(now()).toBe(DEFAULT_GRAPH_THREE_CONTROLS); expect(within(box).getAllByRole('button').map((button) => button.textContent)).toEqual(['Move left', 'Move right', 'Move up', 'Move down']);
    fireEvent.click(within(box).getByRole('button', { name: 'Move up' })); expect(now().inputs.suggested!.moveUp).toContain('key:KeyK'); expect(now().inputs.suggested!.move).toBeUndefined();
    expect(within(row('Move')).getByRole('status')).toHaveTextContent('K is now “Move up”, under Keys.'); expect(within(row('Move')).getByRole('button', { name: 'Add to Move' })).toHaveFocus();
    // K moves the graph up now, so Zoom asks before it takes the key away.
    fireEvent.click(within(pressKey('Zoom', 'k', 'KeyK')).getByRole('button', { name: 'Zoom in' })); expect(within(row('Zoom')).getByRole('status')).toHaveTextContent('K is now “Move up”.');
    fireEvent.click(screen.getByRole('button', { name: 'Leave it' })); expect(now().inputs.suggested!.zoomIn).toBeUndefined();
    fireEvent.click(within(pressKey('Zoom', 'k', 'KeyK')).getByRole('button', { name: 'Zoom in' })); fireEvent.click(screen.getByRole('button', { name: 'Use it for “Zoom in”' }));
    expect(now().inputs.suggested!.zoomIn).toContain('key:KeyK'); expect(now().inputs.suggested!.moveUp ?? []).not.toContain('key:KeyK');
  });

  it('says why a key row takes no mouse, and goes to the row that does', () => {
    const now = panel(); const box = ask('Turn left'); fireEvent.click(box); expect(within(box).getByRole('status')).toHaveTextContent('That was the mouse. This row takes keys only.Turning with the mouse has its own row, Turn.');
    fireEvent.click(within(box).getByRole('button', { name: 'Show that row' })); expect(within(row('Turn')).getByRole('button', { name: 'Add to Turn' })).toHaveFocus(); expect(now()).toBe(DEFAULT_GRAPH_THREE_CONTROLS);
  });

  it('keeps what a person changed in each set, and how it feels in all of them', () => {
    const now = panel(); fireEvent.change(screen.getByRole('slider', { name: 'Turning speed' }), { target: { value: '1.5' } }); fireEvent.click(within(screen.getByRole('group', { name: 'Turn about' })).getByRole('button', { name: 'Point under the pointer' }));
    press(ask('Look around'), { button: 1, altKey: true }); fireEvent.click(screen.getByRole('radio', { name: /^Like Blender/u })); expect(row('Turn')).toHaveTextContent('Middle drag'); expect(row('Look around')).toHaveTextContent('Not set');
    expect(now()).toEqual({ set: 'blender', feel: { turnSpeed: 1.5, turnAbout: 'pointer' }, inputs: { suggested: { look: ['Alt+drag:1'] } } });
    fireEvent.click(screen.getByRole('radio', { name: /^Suggested/u })); expect(row('Look around')).toHaveTextContent('Alt + middle drag'); expect(screen.getByRole('slider', { name: 'Turning speed' })).toHaveValue('1.5');
    fireEvent.click(screen.getByRole('switch', { name: 'Reverse up and down' })); fireEvent.click(screen.getByRole('switch', { name: 'Reverse scrolling' })); expect(now().feel).toMatchObject({ tip: 'against', scroll: 'reversed' });
  });
});
