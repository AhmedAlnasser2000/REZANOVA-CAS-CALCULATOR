// @vitest-environment jsdom
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { DEFAULT_GRAPH_THREE_CONTROLS, graphThreeControls, withViewFeel, type GraphThreeControlsSetting } from '../../../lib/graphing/three-controls/setting';
import { ThreeViewController, type ViewSurroundings } from './view-controller';
import { add, FIRST_DIRECTION, fit, length, mul, project, sightAt, sub, type Vec, type View, type ViewBox } from './view-camera';

// The hands on a 3D graph, one event at a time, with the display's frames counted by the test.

const BOX: ViewBox = [[-5, 5], [-5, 5], [-1, 1]]; const size = { width: 800, height: 600 };
const FIRST = fit(BOX, ...FIRST_DIRECTION, size, { flat: false, tan: Math.tan(Math.PI / 8) });
let frames: Array<(time: number) => void> = []; let now = 0;

beforeEach(() => {
  frames = []; now = 1000; vi.stubGlobal('requestAnimationFrame', (run: (time: number) => void) => { frames.push(run); return frames.length; }); vi.stubGlobal('cancelAnimationFrame', () => { frames = []; });
  vi.spyOn(performance, 'now').mockImplementation(() => now);
});
afterEach(() => { vi.unstubAllGlobals(); vi.restoreAllMocks(); document.body.replaceChildren(); });
/** Shows some frames of the display; at most `count`, or until nothing asks for one. */
function run(count = 400) { let shown = 0; while (frames.length && shown < count) { const next = frames; frames = []; now += 16; for (const frame of next) frame(now); shown += 1; } return shown; }

function opened(setting: GraphThreeControlsSetting = DEFAULT_GRAPH_THREE_CONTROLS, more: { calm?: boolean } = {}) {
  const host = document.createElement('div'); host.tabIndex = 0; const button = document.createElement('button'); button.dataset.viewControl = ''; host.append(button); document.body.append(host);
  host.getBoundingClientRect = () => ({ left: 0, top: 0, ...size }) as DOMRect;
  const live = { box: BOX, from: () => FIRST_DIRECTION, size, controls: graphThreeControls(setting), under: vi.fn<ViewSurroundings['under']>(() => null), chosen: vi.fn<ViewSurroundings['chosen']>(() => null), draw: vi.fn<ViewSurroundings['draw']>(), rest: vi.fn<ViewSurroundings['rest']>(), read: vi.fn(), clear: vi.fn(), walking: vi.fn(), calm: false, ...more };
  const controller = new ThreeViewController(FIRST); controller.surround(live); const close = controller.connect(host);
  const pointer = (type: string, x: number, y: number, init: PointerEventInit = {}, target: Element = host) => {
    const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, buttons: type === 'pointermove' ? 1 : 0, ...init }); Object.assign(event, { pointerId: init.pointerId ?? 1, pointerType: init.pointerType ?? 'mouse' }); Object.defineProperty(event, 'timeStamp', { value: now }); target.dispatchEvent(event); return event;
  };
  const drag = (dx: number, dy: number, init: PointerEventInit = {}) => { pointer('pointerdown', 400, 300, init); for (let step = 1; step <= 4; step += 1) { pointer('pointermove', 400 + dx * step / 4, 300 + dy * step / 4, init); run(1); } pointer('pointerup', 400 + dx, 300 + dy, init); };
  const key = (type: 'keydown' | 'keyup', code: string, name: string, init: KeyboardEventInit = {}) => { const event = new KeyboardEvent(type, { code, key: name, bubbles: true, cancelable: true, ...init }); host.dispatchEvent(event); return event; };
  return { host, button, live, controller, close, pointer, drag, key };
}
const off = (view: View, point: Vec) => { const at = project(view, point, size); return [at.x, at.y]; };

describe('the hands on a 3D graph', () => {
  it('draws once per frame, and saves once when the view rests', () => {
    const { controller, drag, live, pointer } = opened();
    pointer('pointerdown', 400, 300); for (const x of [410, 420, 430]) pointer('pointermove', x, 300); expect(live.draw).not.toHaveBeenCalled(); run(1); expect(live.draw).toHaveBeenCalledTimes(1);
    // A hand that rests on the graph has not let go of it: nothing is saved yet.
    run(); expect(live.rest).not.toHaveBeenCalled(); pointer('pointerup', 430, 300); run(); expect(live.rest).toHaveBeenCalledExactlyOnceWith(controller.view); expect(frames).toHaveLength(0);
    drag(0, 0); run(); expect(live.rest).toHaveBeenCalledTimes(1);
  });

  it('opens a new graph with all of it in view, but never over what the person did first', () => {
    const { controller, live } = opened(); const lens = { flat: false, tan: FIRST.tan }; controller.adopt({ ...FIRST, dist: 99 });
    // The floor alone: shown, not kept. The first surface: shown and kept.
    controller.open(lens, false); expect(controller.view).toEqual(FIRST); run(); expect(live.rest).not.toHaveBeenCalled();
    live.box = [[-5, 5], [-5, 5], [-4, 4]]; controller.open(lens, true); const whole = controller.view; expect(whole.dist).toBeGreaterThan(FIRST.dist); run(); expect(live.rest).toHaveBeenCalledExactlyOnceWith(whole);
    // A press on an axis ball before the surface has come stays.
    controller.adopt(FIRST); controller.open(lens, false); controller.face('front'); controller.open(lens, true); run(); expect(controller.view.el).toBeCloseTo(0, 9); expect(controller.view.az).toBeCloseTo(-Math.PI / 2, 9);
    controller.adopt(FIRST); controller.press('turnLeft'); run(2); controller.letGo('turnLeft'); const turned = controller.view; controller.open(lens, true); expect(controller.view).toBe(turned);
    // A view from outside may be opened again.
    controller.adopt(FIRST); controller.open(lens, true); expect(controller.view).toEqual(whole);
  });

  it('takes a small slip as a click, more for a finger than for a mouse', () => {
    const { controller, drag, live } = opened();
    drag(3, 0); expect(live.read).toHaveBeenLastCalledWith(400, 300); drag(9, 0, { pointerType: 'touch' }); expect(live.read).toHaveBeenCalledTimes(2); expect(controller.view).toBe(FIRST);
    drag(6, 0); expect(controller.view.az).toBeLessThan(FIRST.az); expect(live.read).toHaveBeenCalledTimes(2);
    drag(12, 0, { pointerType: 'touch' }); expect(live.read).toHaveBeenCalledTimes(2);
  });

  it('takes the second tap of a double tap also where the label of the first has appeared', () => {
    const spot: Vec = [1, 2, 0]; const { controller, host, live, pointer } = opened(); live.under.mockReturnValue(spot); const label = document.createElement('button'); label.className = 'graph-three-trace'; label.dataset.viewControl = ''; host.append(label);
    const answered = vi.fn(); document.body.addEventListener('click', answered, { once: true }); const finger = { pointerType: 'touch' }; const tap = (target: Element) => { pointer('pointerdown', 300, 300, finger, target); pointer('pointerup', 300, 300, finger, target); pointer('click', 300, 300, {}, target); run(); };
    // Later than a double tap, the label answers for itself.
    tap(host); expect(live.read).toHaveBeenCalledTimes(1); expect(answered).toHaveBeenCalledTimes(1); document.body.addEventListener('click', answered); now += 400; tap(label); expect(answered).toHaveBeenCalledTimes(2); expect(controller.view.target).toEqual(FIRST.target);
    now += 400; pointer('pointerdown', 300, 300, finger); pointer('pointerup', 300, 300, finger); now += 120; tap(label); expect(answered).toHaveBeenCalledTimes(2); expect(length(sub(controller.view.target, spot))).toBeLessThan(1e-6); document.body.removeEventListener('click', answered);
  });

  it('tips with the hand, or against it for who wants that', () => {
    const tip = (setting?: GraphThreeControlsSetting) => { const { controller, drag } = opened(setting); drag(0, 60); return controller.view.el - FIRST.el; };
    expect(tip()).toBeGreaterThan(0.1); expect(tip(withViewFeel(DEFAULT_GRAPH_THREE_CONTROLS, 'tip', 'against'))).toBeCloseTo(-tip(), 9);
  });

  it('comes as close as the floor asks for, however tall the surface is, and walks at the floor’s pace', () => {
    const tall = opened(); tall.live.box = [[-10, 10], [-6, 6], [0, 1e6]]; tall.controller.adopt({ ...FIRST, dist: 2e6 });
    const wheel = (deltaY: number) => { for (let turns = 0; turns < 200; turns += 1) tall.host.dispatchEvent(new WheelEvent('wheel', { deltaY, bubbles: true, cancelable: true })); run(); return tall.controller.view.dist; };
    expect(wheel(-1000)).toBeCloseTo(0.002 * 12, 9); expect(wheel(1000)).toBeCloseTo(60 * 1e6, 0);
    tall.controller.adopt({ ...FIRST, el: 0 }); tall.controller.setWalking(true); const { target } = tall.controller.view; tall.controller.press('walkForward'); run(10); tall.controller.letGo('walkForward');
    const gone = length(sub(tall.controller.view.target, target)); expect(gone).toBeGreaterThan(0.5); expect(gone).toBeLessThan(0.35 * 20 * 0.2);
  });

  it('turns and zooms at the person’s speeds, about the pointer or against the wheel for who wants that', () => {
    const with_ = <K extends Parameters<typeof withViewFeel>[1]>(name: K, value: Parameters<typeof withViewFeel<K>>[2]) => opened(withViewFeel(DEFAULT_GRAPH_THREE_CONTROLS, name, value));
    const turned = (test: ReturnType<typeof opened>) => { test.drag(100, 0); return FIRST.az - test.controller.view.az; };
    const zoomed = (test: ReturnType<typeof opened>) => { test.host.dispatchEvent(new WheelEvent('wheel', { deltaY: 100, bubbles: true, cancelable: true })); run(); return Math.log(test.controller.view.dist / FIRST.dist); };
    expect(turned(with_('turnSpeed', 2)) / turned(opened())).toBeCloseTo(2, 9); expect(zoomed(with_('zoomSpeed', 0.5)) / zoomed(opened())).toBeCloseTo(0.5, 9); expect(zoomed(with_('scroll', 'reversed'))).toBeCloseTo(-zoomed(opened()), 9);
    // About the point under the pointer: that point keeps its place.
    const about = with_('turnAbout', 'pointer'); const seen = add(sightAt(FIRST, 400, 300, size).o, mul(sightAt(FIRST, 400, 300, size).d, FIRST.dist - 3)); about.live.under.mockReturnValue(seen); about.drag(100, 0);
    expect(off(about.controller.view, seen)).toEqual([expect.closeTo(400, 6), expect.closeTo(300, 6)]); expect(length(sub(about.controller.view.target, FIRST.target))).toBeGreaterThan(0.1);
  });

  it('moves the view the way the arrow points', () => {
    const { controller, host, key } = opened(); host.focus(); const middle = controller.view.target;
    key('keydown', 'ArrowRight', 'ArrowRight', { shiftKey: true }); run(5); key('keyup', 'ArrowRight', 'ArrowRight', { shiftKey: true }); run(); expect(off(controller.view, middle)[0]).toBeLessThan(400);
    const next = controller.view.target; key('keydown', 'ArrowUp', 'ArrowUp', { shiftKey: true }); run(5); key('keyup', 'ArrowUp', 'ArrowUp', { shiftKey: true }); run(); expect(off(controller.view, next)[1]).toBeGreaterThan(300);
  });

  it('lets go when a drag is cut off: by the page, by another hand, or by a button nobody heard', () => {
    const turns = ({ controller, pointer }: ReturnType<typeof opened>) => {
      const { az, dist } = controller.view; pointer('pointerdown', 400, 300, { pointerId: 7, pointerType: 'touch' }); for (const x of [420, 440, 460]) pointer('pointermove', x, 300, { pointerId: 7, pointerType: 'touch' });
      pointer('pointerup', 460, 300, { pointerId: 7, pointerType: 'touch' }); run(); expect(controller.view.dist).toBeCloseTo(dist, 9); expect(controller.view.az).toBeLessThan(az - 0.1);
    };
    const finger = { pointerId: 3, pointerType: 'touch' };
    // A view from outside under a resting finger.
    const outside = opened(); outside.pointer('pointerdown', 300, 300, finger); outside.controller.adopt(FIRST); outside.pointer('pointerup', 300, 300, finger); turns(outside);
    // A mouse button pressed while a finger is down.
    const mixed = opened(); mixed.pointer('pointerdown', 300, 300, finger); mixed.pointer('pointerdown', 500, 300, { pointerId: 9 }); mixed.pointer('pointerup', 300, 300, finger); mixed.pointer('pointerup', 500, 300, { pointerId: 9 }); turns(mixed);
    // The graph went away and came back.
    const again = opened(); again.pointer('pointerdown', 300, 300, finger); again.close(); again.controller.connect(again.host); turns(again);
    // The button was let go over another window: the next move only finds that out.
    const { controller, host, live, pointer } = opened(); pointer('pointerdown', 400, 300); pointer('pointermove', 440, 300); run(); expect(host.dataset.dragging).toBe('turn'); expect(live.rest).not.toHaveBeenCalled(); const { az } = controller.view;
    pointer('pointermove', 600, 300, { buttons: 0 }); run(); expect(controller.view.az).toBe(az); expect(live.rest).toHaveBeenCalledOnce(); expect(host.dataset.dragging).toBeUndefined();
    pointer('pointerdown', 400, 300); pointer('pointermove', 440, 300); controller.adopt(FIRST); expect(host.dataset.dragging).toBeUndefined();
    // A press the system took away is no click.
    pointer('pointerdown', 400, 300); pointer('pointercancel', 400, 300); expect(live.read).not.toHaveBeenCalled();
  });

  it('keeps the browser’s menu away when the right button is let go outside the graph', () => {
    const { drag } = opened(); const menu = () => { const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true }); document.body.dispatchEvent(event); return event.defaultPrevented; };
    expect(menu()).toBe(false); drag(80, 0, { button: 2, buttons: 2 }); expect(menu()).toBe(true); expect(menu()).toBe(false); drag(80, 0); expect(menu()).toBe(false);
  });

  it('leaves the buttons on the graph their own clicks, and other buttons of the mouse no reading', () => {
    const { button, controller, drag, host, live, pointer } = opened();
    pointer('pointerdown', 10, 10, {}, button); pointer('pointermove', 90, 10); pointer('pointerup', 90, 10); expect(controller.view).toBe(FIRST); drag(0, 0, { button: 2 }); expect(live.read).not.toHaveBeenCalled();
    // A wheel over them still zooms the graph beneath, but not over an open list.
    const wheel = (target: Element) => { target.dispatchEvent(new WheelEvent('wheel', { deltaY: -100, bubbles: true, cancelable: true })); run(); return controller.view.dist; };
    const list = document.createElement('select'); button.append(list); expect(wheel(list)).toBe(FIRST.dist); expect(wheel(button)).toBeLessThan(FIRST.dist);
    // After a click the keys belong to the graph again; a press from the keyboard leaves the focus where it is.
    button.focus(); button.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 0 })); expect(document.activeElement).toBe(button); button.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 1 })); expect(document.activeElement).toBe(host);
  });

  it('turns about the drawing in the middle once the graph was moved, without a jump', () => {
    const { controller, drag, live } = opened(); drag(80, 20, { button: 2 }); const moved = controller.view;
    // Something is drawn in the middle of the picture, nearer than the old turning point.
    const { o, d } = sightAt(moved, 400, 300, size); const seen = add(o, mul(d, moved.dist - 1.5)); live.under.mockReturnValue(seen); drag(5, 0); const turned = controller.view;
    expect(length(sub(turned.target, seen))).toBeLessThan(1e-9); expect(turned.dist).toBeCloseTo(moved.dist - 1.5, 9);
    // The picture did not jump: a far corner went only as far as 5 pixels of turning take it.
    const [x, y] = off(moved, [5, 5, 1]); const [tx, ty] = off(turned, [5, 5, 1]); expect(Math.hypot(x! - tx!, y! - ty!)).toBeLessThan(10);
    live.under.mockReturnValue([9, 9, 9]); drag(30, 0); expect(length(sub(controller.view.target, seen))).toBeLessThan(1e-9);
  });

  it('keeps the point under the pointer still while it zooms, and goes to the middle over empty space', () => {
    const { controller, host, live } = opened(); const point: Vec = [2, 1, 0.5]; live.under.mockReturnValue(point); const before = off(FIRST, point);
    const wheel = (init: WheelEventInit) => { const event = new WheelEvent('wheel', { clientX: before[0], clientY: before[1], bubbles: true, cancelable: true, ...init }); host.dispatchEvent(event); run(); return event; };
    expect(wheel({ deltaY: -200 }).defaultPrevented).toBe(true); expect(controller.view.dist).toBeCloseTo(FIRST.dist * Math.exp(-0.3), 9); const after = off(controller.view, point); expect(after[0]).toBeCloseTo(before[0]!, 6); expect(after[1]).toBeCloseTo(before[1]!, 6);
    live.under.mockReturnValue(null); const { target } = controller.view; wheel({ deltaY: -100 }); expect(controller.view.target).toEqual(target);
    // Lines and pages are longer than pixels; a pinch goes faster.
    const { dist } = controller.view; wheel({ deltaY: 1, deltaMode: 1 }); expect(controller.view.dist).toBeCloseTo(dist * Math.exp(0.048), 9); wheel({ deltaY: -10, ctrlKey: true }); expect(controller.view.dist).toBeCloseTo(dist * Math.exp(0.048 - 0.1), 9);
    // Shift makes an up-and-down wheel a sideways one, which still zooms where Shift and scroll means zoom.
    const pad = opened({ ...DEFAULT_GRAPH_THREE_CONTROLS, set: 'trackpad' }); pad.host.dispatchEvent(new WheelEvent('wheel', { deltaX: 200, shiftKey: true, bubbles: true, cancelable: true })); run(); expect(pad.controller.view.dist).toBeCloseTo(FIRST.dist * Math.exp(0.3), 9);
  });

  it('spreads a notch of the wheel over a tenth of a second, but not a pinch, and not where the system wants calm', () => {
    const wheel = (test: ReturnType<typeof opened>, init: WheelEventInit) => { test.host.dispatchEvent(new WheelEvent('wheel', { bubbles: true, cancelable: true, ...init })); return () => Math.log(test.controller.view.dist / FIRST.dist); };
    const zoomed = wheel(opened(), { deltaY: -100 }); expect(zoomed()).toBe(0); const steps = Array.from({ length: 7 }, () => { const before = zoomed(); run(1); return before - zoomed(); });
    // No frame takes more than half of it, and after 7 frames (0.11 s) no more than a fiftieth is left.
    expect(Math.max(...steps)).toBeLessThan(0.075); expect(zoomed()).toBeLessThan(-0.147); run(); expect(zoomed()).toBeCloseTo(-0.15, 9);
    expect(wheel(opened(), { deltaY: -10, ctrlKey: true })()).toBeCloseTo(-0.1, 9); expect(wheel(opened(undefined, { calm: true }), { deltaY: -100 })()).toBeCloseTo(-0.15, 9);
  });

  it('keeps the point in the hand under the pointer while the graph is moved and zoomed at once', () => {
    const { controller, host, live, pointer } = opened(); const held: Vec = [2, 1, 0.5]; const [x, y] = off(FIRST, held) as [number, number]; const right = { button: 2, buttons: 2 };
    live.under.mockReturnValue(held); pointer('pointerdown', x, y, right); pointer('pointermove', x + 20, y, right); live.under.mockReturnValue([-3, -3, 0]);
    for (let step = 1; step <= 12; step += 1) {
      const at = [x + 20 + step * 5, y - step * 4] as const; pointer('pointermove', ...at, right);
      host.dispatchEvent(new WheelEvent('wheel', { deltaY: step % 3 ? -100 : 60, clientX: at[0], clientY: at[1], bubbles: true, cancelable: true })); run(2);
      expect(off(controller.view, held)).toEqual([expect.closeTo(at[0], 6), expect.closeTo(at[1], 6)]);
    }
    expect(controller.view.dist).toBeLessThan(FIRST.dist * 0.5);
  });

  it('zooms to the turning point while the graph is turned, so the graph does not slide sideways', () => {
    const { controller, host, live, pointer } = opened(); live.under.mockReturnValue([4, 4, 1]); pointer('pointerdown', 400, 300); pointer('pointermove', 440, 300); const { target } = controller.view;
    host.dispatchEvent(new WheelEvent('wheel', { deltaY: -100, clientX: 440, clientY: 300, bubbles: true, cancelable: true })); run(); expect(controller.view.target).toEqual(target); expect(controller.view.dist).toBeLessThan(FIRST.dist);
  });

  it('glides only when asked to, never when the hand stopped first or the system wants calm', () => {
    const setting = withViewFeel(DEFAULT_GRAPH_THREE_CONTROLS, 'glide', true); const shift = (test: ReturnType<typeof opened>) => { test.drag(160, 0); const { az } = test.controller.view; run(); return az - test.controller.view.az; };
    expect(shift(opened())).toBe(0); expect(shift(opened(setting))).toBeGreaterThan(0.05); expect(shift(opened(setting, { calm: true }))).toBe(0);
    const { controller, pointer } = opened(setting); pointer('pointerdown', 400, 300); for (const x of [440, 480, 560]) { pointer('pointermove', x, 300); run(1); } now += 100; pointer('pointerup', 560, 300); const { az } = controller.view; run(); expect(controller.view.az).toBe(az);
  });

  it('moves while a key is held, and at least one small step', () => {
    const { controller, host, key } = opened(); host.focus();
    expect(key('keydown', 'ArrowLeft', 'ArrowLeft').defaultPrevented).toBe(true); run(10); key('keyup', 'ArrowLeft', 'ArrowLeft'); run(); const long = controller.view.az - FIRST.az; expect(long).toBeGreaterThan(0.2);
    const { az } = controller.view; key('keydown', 'ArrowLeft', 'ArrowLeft'); key('keyup', 'ArrowLeft', 'ArrowLeft'); run(); expect(controller.view.az - az).toBeCloseTo(1.6 / 30, 6);
    // Without the focus no key is held any more; Shift let go first ends what it started.
    key('keydown', 'ArrowLeft', 'ArrowLeft'); host.blur(); run(); expect(frames).toHaveLength(0);
    // Nor when the whole window loses it, as with Alt and Tab, where the graph itself is told nothing.
    host.focus(); key('keydown', 'ArrowLeft', 'ArrowLeft'); run(2); window.dispatchEvent(new Event('blur')); run(); expect(frames).toHaveLength(0);
    host.focus(); key('keydown', 'ArrowUp', 'ArrowUp', { shiftKey: true }); run(3); key('keyup', 'ShiftLeft', 'Shift'); run(); expect(frames).toHaveLength(0);
    expect(key('keydown', 'KeyZ', 'z').defaultPrevented).toBe(false);
    // A Mac says nothing about keys let go while ⌘ is down.
    key('keydown', 'ArrowLeft', 'ArrowLeft'); run(2); key('keydown', 'MetaLeft', 'Meta', { metaKey: true }); run(); expect(frames).toHaveLength(0);
  });

  it('keeps a pad button held when the press takes the focus from the graph', () => {
    const { button, controller, host, key } = opened(); host.focus(); controller.press('turnUp'); button.focus(); run(10); expect(controller.view.el - FIRST.el).toBeLessThan(-0.2); controller.letGo('turnUp'); run(); expect(frames).toHaveLength(0);
    // The pad may go away under the finger; a key held meanwhile stays held.
    controller.press('turnUp'); host.focus(); key('keydown', 'ArrowLeft', 'ArrowLeft'); run(2); controller.letGoButtons(); const { az, el } = controller.view; run(5); expect(controller.view.el).toBe(el); expect(controller.view.az).toBeGreaterThan(az);
  });

  it('walks only while walking, faster with Shift, and leaves with Esc', () => {
    const { controller, host, key, live } = opened(); host.focus(); key('keydown', 'KeyW', 'w'); run(); expect(controller.view).toBe(FIRST);
    key('keydown', 'KeyG', 'g'); expect(live.walking).toHaveBeenLastCalledWith(true); const pace = (shiftKey: boolean) => { const from = controller.view.target; key('keydown', 'KeyW', 'w', { shiftKey }); run(10); key('keyup', 'KeyW', 'w'); run(); return Math.hypot(...controller.view.target.map((value, axis) => value - from[axis]!)); };
    const slow = pace(false); expect(slow).toBeGreaterThan(0.1); expect(pace(true) / slow).toBeCloseTo(3, 6);
    key('keydown', 'Escape', 'Escape'); expect(live.walking).toHaveBeenLastCalledWith(false); expect(live.clear).not.toHaveBeenCalled(); key('keydown', 'Escape', 'Escape'); expect(live.clear).toHaveBeenCalledOnce();
  });

  it('walks while the button that looks around is held, and no longer', () => {
    const { controller, host, key, pointer } = opened({ ...DEFAULT_GRAPH_THREE_CONTROLS, set: 'unity' }); host.focus();
    pointer('pointerdown', 400, 300, { button: 2, buttons: 2 }); pointer('pointermove', 420, 300, { buttons: 2 }); key('keydown', 'KeyW', 'w'); const from = controller.view.target; run(5); expect(length(sub(controller.view.target, from))).toBeGreaterThan(0.1);
    pointer('pointerup', 420, 300, { button: 2 }); const { target } = controller.view; run(); expect(controller.view.target).toBe(target); expect(frames).toHaveLength(0);
  });

  it('takes Esc from the buttons on the graph too, and has the focus after it', () => {
    const { button, host, live } = opened(); const esc = (target: Element) => target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true }));
    button.focus(); esc(button); expect(live.clear).toHaveBeenCalledOnce(); expect(document.activeElement).toBe(host);
    // An open list closes with Esc itself.
    const list = document.createElement('select'); host.append(list); esc(list); expect(live.clear).toHaveBeenCalledOnce();
  });

  it('goes to a side in a moment, at once when the system wants calm, and to the other side the second time', () => {
    const { controller } = opened(); controller.face('front'); run(3); expect(controller.view.el).toBeGreaterThan(0); run(); expect(controller.view.el).toBe(0); const front = controller.view.az; controller.face('front'); run(); expect(Math.cos(controller.view.az - front)).toBeCloseTo(-1, 9);
    const calm = opened(DEFAULT_GRAPH_THREE_CONTROLS, { calm: true }).controller; calm.face('top'); expect(calm.view.el).toBe(Math.PI / 2); calm.home(); expect(calm.view).toEqual(FIRST);
  });

  it('two fingers hold the point between them and zoom by their distance', () => {
    const { controller, pointer } = opened(); const finger = (type: string, id: number, x: number) => pointer(type, x, 300, { pointerId: id, pointerType: 'touch' });
    finger('pointerdown', 1, 350); finger('pointerdown', 2, 450); finger('pointermove', 1, 300); finger('pointermove', 2, 500); expect(controller.view.dist).toBeCloseTo(FIRST.dist / 2, 6); expect(off(controller.view, FIRST.target)[0]).toBeCloseTo(400, 6);
    // The finger that stays turns on, without a jump.
    finger('pointerup', 2, 500); const { az } = controller.view; finger('pointermove', 1, 300); finger('pointermove', 1, 304); expect(controller.view.az).toBe(az); finger('pointermove', 1, 340); expect(controller.view.az).toBeLessThan(az); finger('pointerup', 1, 340); run(); expect(frames).toHaveLength(0);
  });

  it('hands over a view that was still moving when the graph closes, and no view that came from outside', () => {
    const first = opened(); first.controller.toggleLens(); first.close(); expect(first.live.rest).toHaveBeenCalledOnce();
    const second = opened(); second.controller.adopt({ ...FIRST, az: 1 }); run(); second.close(); expect(second.live.rest).not.toHaveBeenCalled(); second.drag(100, 0); expect(second.controller.view.az).toBe(1);
  });
});
