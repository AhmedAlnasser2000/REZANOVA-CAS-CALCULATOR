// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  keyInputs,
  mouseInput,
  scrollInput,
  viewActionFor,
  type ViewActionId,
} from '../../../lib/graphing/three-controls/bindings';
import type { GraphThreeControls } from '../../../lib/graphing/three-controls/setting';
import { GraphPointerGesture, isFinger } from '../graph-pointer-gesture';
import { swallowNextMenu } from './next-menu';
import {
  add, basis, between, cornersOf, depthOf, dot, fit, floorOf, isFrom, look, move, mul, OPPOSITE, project, reachOf, SIDES, sightAt, sub, turn, walk, zoom,
  type Vec, type View, type ViewBox, type ViewSide, type ViewSize,
} from './view-camera';

// Turns what the hands do on a 3D graph into views (GRAPH-TRUTH1 T2). The view lives here, not in React: it is drawn
// once per display frame and handed over to be saved when it has come to rest.

/** What is true around the view, and who listens to it. */
export type ViewSurroundings = {
  /** The drawn extent of the graph. */
  box: ViewBox;
  /** The direction a new graph is first seen from. */
  from: () => readonly [number, number];
  size: ViewSize;
  controls: GraphThreeControls;
  /** The system asks for less motion. */
  calm: boolean;
  /** The place drawn under a point of the picture, or null over empty space. */
  under: (view: View, x: number, y: number) => Vec | null;
  /** The point a key brings to the middle: the one that was read, or the selected graph's. */
  chosen: () => Vec | null;
  draw: (view: View, turningAbout: Vec | null) => void;
  /** The view has come to rest. */
  rest: (view: View) => void;
  /** A click or a tap that reads a point. */
  read: (x: number, y: number) => void;
  /** Esc outside walking. */
  clear: () => void;
  walking: (on: boolean) => void;
};

type Point = { x: number; y: number };
type Drag = {
  id: ViewActionId | null;
  pointer: number;
  finger: boolean;
  button: Parameters<typeof mouseInput>[1] | null;
  /** Where it began; not known yet for the finger that stays when another lifts. */
  start: Point | null;
  at: Point;
  moving: boolean;
  trail: Array<Point & { t: number }>;
  /** The point a move or a zoom has taken hold of; not known yet for two fingers that have not moved. */
  anchor: Vec | null;
};

const TURN_KEYS: Partial<Record<ViewActionId, readonly [number, number]>> = { turnLeft: [-1, 0], turnRight: [1, 0], turnUp: [0, -1], turnDown: [0, 1] };
const MOVE_KEYS: Partial<Record<ViewActionId, readonly [number, number]>> = { moveLeft: [1, 0], moveRight: [-1, 0], moveUp: [0, 1], moveDown: [0, -1] };
const WALK_KEYS: Partial<Record<ViewActionId, readonly [number, number, number]>> = { walkForward: [1, 0, 0], walkBack: [-1, 0, 0], walkLeft: [0, -1, 0], walkRight: [0, 1, 0], walkUp: [0, 0, 1], walkDown: [0, 0, -1] };
/** A press becomes a drag after this many pixels: a finger is less steady than a mouse. */
const DRAG_START = { mouse: 4, finger: 10 } as const;
/** Dragging over this share of the picture's height turns by one radian. */
const TURN_SHARE = 0.43;
const MOVE_TO_MS = 250;
/** The closest the camera comes, as a share of the shorter side of the floor. */
const NEAREST = 0.002;
/** What holds an action down when it is not a key. */
const BUTTON = 'button';
/** Parts of the page laid over the graph that take their own clicks. */
const OWN_CLICKS = '[data-view-control]';
/** The label of the point that was read. It appears beside the finger, where the second tap of a double tap lands. */
const POINT_LABEL = '.graph-three-trace';

export class ThreeViewController {
  walkingOn = false;
  private now: View;
  private saved: View;
  private queued = 0;
  private last = 0;
  private quiet = 0;
  private changed = false;
  private motion: { from: View; to: View; start: number } | null = null;
  private gliding: { id: ViewActionId; vx: number; vy: number; drag: Drag } | null = null;
  private zooming: { left: number; anchor: Vec; pace: number } | null = null;
  private drag: Drag | null = null;
  private readonly gesture = new GraphPointerGesture();
  /** Held keys and buttons, and those that have made a step already. */
  private readonly held = new Map<ViewActionId, string>();
  private readonly stepped = new Set<ViewActionId>();
  private fast = false;
  /** The point under the pointer to turn about, when the person chose that. */
  private about: Vec | null = null;
  private moved = false;
  /** The graph may not be seen whole any more, which a view from outside never says. */
  private zoomed = true;
  /** The person has moved this view, so nothing else may choose it. */
  private own = false;
  private tapped: (Point & { t: number }) | null = null;
  private lastByFinger = false;
  /** The press under way is the second tap of a double tap on the point's label, so the label must not answer its click. */
  private takenFromLabel = false;
  private host: HTMLElement | null = null;
  /** Said before the graph's element is listened to. */
  private live!: ViewSurroundings;

  constructor(view: View) { this.now = view; this.saved = view; }

  /** Says what is true around the view now. It draws nothing by itself. */
  surround(live: ViewSurroundings) { this.live = live; }

  get view() { return this.now; }

  /** Takes over a view that came from outside: a loaded graph, an undo. */
  adopt(view: View) { this.stop(); this.drop(); this.now = view; this.saved = view; this.moved = false; this.zoomed = true; this.own = false; this.refresh(); }
  /** Opens a new graph with all of it in view, unless the person was faster. The view is saved only when it is `kept`. */
  open(lens: Pick<View, 'flat' | 'tan'>, kept: boolean) {
    if (this.own) return; const view = this.opening(lens); if (!kept) { this.adopt(view); return; }
    this.stop(); this.now = view; this.refresh();
  }
  /** Something around the view changed: draw it again. */
  refresh() { this.changed = true; this.wake(); }

  // ---- Drawing: only when something changes, once per display frame ----

  private wake() { if (!this.queued) this.queued = requestAnimationFrame((time) => this.frame(time)); }
  private set(view: View) { this.own = true; this.now = view; this.refresh(); }

  private frame(time: number) {
    this.queued = 0; const dt = Math.min(0.1, this.last ? (time - this.last) / 1000 : 1 / 60); this.last = time;
    if (this.motion) {
      const { from, to, start } = this.motion; const t = Math.min(1, Math.max(0, time - start) / MOVE_TO_MS);
      this.now = t < 1 ? between(from, to, t * t * (3 - 2 * t)) : to; if (t >= 1) this.motion = null; this.changed = true;
    }
    if (this.gliding) {
      const { id, vx, vy, drag } = this.gliding; const fade = Math.exp(-dt / 0.16); this.apply(id, vx * dt, vy * dt, drag);
      this.gliding = Math.hypot(vx, vy) * fade < 6 ? null : { id, vx: vx * fade, vy: vy * fade, drag };
    }
    if (this.zooming) {
      const { left, anchor, pace } = this.zooming; const after = left * Math.exp(-dt / pace); const done = Math.abs(after) < 5e-4;
      this.zooming = done ? null : { left: after, anchor, pace }; this.zoomBy(Math.exp(done ? left : left - after), anchor);
    }
    for (const id of this.held.keys()) this.step(id, dt);
    const busy = Boolean(this.motion || this.gliding || this.zooming || this.held.size);
    if (this.changed) { this.changed = false; this.quiet = 0; this.live.draw(this.now, this.turning() ? this.about ?? this.now.target : null); } else this.quiet += 1;
    // At rest: a frame has passed with nothing new, and no hand is on it.
    if (busy || this.quiet < 1) { this.wake(); return; }
    this.last = 0;
    if (!this.drag?.moving && this.now !== this.saved) { this.saved = this.now; this.live.rest(this.now); }
  }

  private turning() {
    if (this.walkingOn) return false;
    return Boolean((this.drag?.id === 'turn' && this.drag.moving) || this.gliding?.id === 'turn' || [...this.held.keys()].some((id) => TURN_KEYS[id]));
  }
  /** The hand is off the graph, whether it let go or was cut off. */
  private drop() {
    const { drag } = this; this.drag = null; if (this.host) delete this.host.dataset.dragging;
    // The walking keys belong to the button that looks around.
    if (drag?.id === 'look' && !this.walkingOn) for (const id of this.held.keys()) if (WALK_KEYS[id]) this.held.delete(id);
    if (drag) this.refresh();
  }
  /** Nothing goes on by itself any more. */
  private stop() { this.motion = null; this.gliding = null; this.zooming = null; }
  private go(to: View) {
    this.stop(); this.own = true; if (this.live.calm) { this.set(to); return; }
    this.motion = { from: this.now, to, start: performance.now() }; this.wake();
  }

  // ---- Where things take hold ----

  /** How close and how far. The floor decides how close: a surface may be a million times as tall as its floor is wide. */
  private limits(): [number, number] {
    const { box } = this.live; return [Math.min(floorOf(box)[0] * NEAREST, this.now.dist), Math.max(reachOf(box) * 60, this.now.dist)];
  }
  /** Where a move takes hold: the drawing under the pointer, else the plane through the middle of the picture. */
  private grip(x: number, y: number): Vec {
    const { under, size } = this.live; const hit = under(this.now, x, y); if (hit) return hit;
    const { o, d } = sightAt(this.now, x, y, size); const { b } = basis(this.now);
    return add(o, mul(d, dot(sub(this.now.target, o), b) / dot(d, b)));
  }
  /** Over empty space a zoom goes to the middle, so the graph cannot slide away. */
  private zoomAnchor({ x, y }: Point): Vec {
    const { under, controls } = this.live; return (controls.feel.zoomToward === 'pointer' ? under(this.now, x, y) : null) ?? this.now.target;
  }
  /** What the wheel goes to. A hand on the graph has chosen it: the point it holds, or the one it turns about. */
  private wheelAnchor(at: Point): Vec {
    const { drag } = this; const { zoomToward } = this.live.controls.feel;
    if (drag?.moving && drag.id === 'move' && drag.anchor && zoomToward === 'pointer') return drag.anchor;
    return drag?.moving && drag.id === 'turn' && !this.walkingOn ? this.about ?? this.now.target : this.zoomAnchor(at);
  }
  /**
   * Before a turn, once the graph was moved or is too close to be seen whole: the turning point goes onto the graph in
   * the middle of the picture. A turning point in empty space confuses people. The picture itself does not change.
   */
  private settle() {
    const { box, size, under } = this.live; if (!this.moved && !this.zoomed) return;
    const whole = cornersOf(box).every((corner) => { const at = project(this.now, corner, size); return at.depth > 0 && at.x >= 0 && at.x <= size.width && at.y >= 0 && at.y <= size.height; });
    if (!this.moved && whole) return;
    this.moved = this.zoomed = false; const hit = under(this.now, size.width / 2, size.height / 2); if (!hit) return;
    const dist = this.now.flat ? this.now.dist : depthOf(this.now, hit); if (dist > 0) this.now = { ...this.now, target: hit, dist };
  }

  // ---- Changing the view ----

  private zoomBy(factor: number, anchor: Vec) { this.zoomed = true; this.set(zoom(this.now, factor, anchor, this.limits())); }

  /** One movement of the hand, in pixels. */
  private apply(id: ViewActionId, dx: number, dy: number, { anchor }: Pick<Drag, 'anchor'>) {
    const { size, controls: { feel } } = this.live; const perPixel = feel.turnSpeed / (TURN_SHARE * size.height);
    if (id === 'turn' && !this.walkingOn) this.set(turn(this.now, this.about ?? this.now.target, -dx * perPixel, dy * perPixel * (feel.tip === 'with' ? 1 : -1)));
    else if (id === 'turn' || id === 'look') { this.moved = true; this.set(look(this.now, -dx * perPixel * 0.6, dy * perPixel * 0.6)); }
    // How far away the point in the hand is now, after any zoom since: so it stays under the pointer.
    else if (id === 'move') { this.moved = true; this.set(move(this.now, dx, dy, anchor ? depthOf(this.now, anchor) : this.now.dist, size.height)); }
    else if (id === 'zoom') this.zoomBy(Math.exp(dy * 0.006 * feel.zoomSpeed), anchor ?? this.now.target);
  }
  /** One step of a held key or button. */
  private step(id: ViewActionId, dt: number) {
    this.stepped.add(id); const { box, size, controls: { feel } } = this.live; const angle = 1.6 * dt * feel.turnSpeed; const pan = 0.7 * size.height * dt;
    const pace = floorOf(box)[1] * 0.35 * dt * (this.fast ? 3 : 1); const [turned, panned, walked] = [TURN_KEYS[id], MOVE_KEYS[id], WALK_KEYS[id]];
    if (turned) this.set(this.walkingOn ? look(this.now, -turned[0] * angle, turned[1] * angle) : turn(this.now, this.now.target, -turned[0] * angle, turned[1] * angle));
    if (panned) { this.moved = true; this.set(move(this.now, panned[0] * pan, panned[1] * pan, this.now.dist, size.height)); }
    if (walked) { this.moved = true; this.set(walk(this.now, walked[0] * pace, walked[1] * pace, walked[2] * pace)); }
    if (id === 'zoomIn' || id === 'zoomOut') this.zoomBy(Math.exp((id === 'zoomIn' ? -1.6 : 1.6) * dt * feel.zoomSpeed), this.now.target);
  }
  press(id: ViewActionId, by = BUTTON) {
    this.stop(); this.about = null; if (TURN_KEYS[id] && !this.walkingOn) this.settle(); this.stepped.delete(id); this.held.set(id, by); this.wake();
  }
  /** Lets go. A tap shorter than one frame still counts as one small step. */
  letGo(id: ViewActionId) { if (this.held.has(id) && !this.stepped.has(id)) this.step(id, 1 / 30); this.held.delete(id); this.wake(); }
  /** One press from the keyboard or an assistant: a fixed step. */
  nudge(id: ViewActionId) {
    const turned = TURN_KEYS[id]; this.stop(); this.about = null; if (turned) this.settle();
    this.go(turned ? turn(this.now, this.now.target, -turned[0] * Math.PI / 12, turned[1] * Math.PI / 12) : zoom(this.now, id === 'zoomIn' ? 0.8 : 1.25, this.now.target, this.limits()));
  }

  /** The view a graph opens with: all of it, from where it is seen well. */
  opening(lens: Pick<View, 'flat' | 'tan'> = this.now) { const { box, from, size } = this.live; return fit(box, ...from(), size, lens); }
  home() { this.moved = this.zoomed = false; this.go(this.opening()); }
  /** Looks along an axis; from there already, looks from the other side. */
  face(side: ViewSide, other = true) {
    const { box, size } = this.live; const to = other && isFrom(this.now, side) ? OPPOSITE[side] : side;
    this.moved = this.zoomed = false; this.go(fit(box, ...SIDES[to], size, this.now));
  }
  centre(point: Vec | null) { if (!point) return; this.moved = this.zoomed = false; this.go({ ...this.now, target: point }); }
  toggleLens() { this.stop(); this.set({ ...this.now, flat: !this.now.flat }); }
  setWalking(on: boolean) { if (on === this.walkingOn) return; this.walkingOn = on; this.held.clear(); this.stop(); this.live.walking(on); this.wake(); }

  private act(id: ViewActionId) {
    if (id === 'home') this.home(); else if (id === 'top' || id === 'front' || id === 'right') this.face(id, false); else if (id === 'lens') this.toggleLens();
    else if (id === 'walk') this.setWalking(!this.walkingOn); else if (id === 'centre') this.centre(this.live.chosen()); else return false;
    return true;
  }

  // ---- Mouse, trackpad and fingers ----

  private local(event: { clientX: number; clientY: number }): Point { const box = this.host!.getBoundingClientRect(); return { x: event.clientX - box.left, y: event.clientY - box.top }; }
  private fresh(more: Partial<Drag>): Drag {
    return { id: null, pointer: -1, finger: false, button: null, start: null, at: { x: 0, y: 0 }, moving: false, trail: [], anchor: null, ...more };
  }
  private begin(drag: Drag, at: Point) {
    this.about = null; drag.moving = true; drag.at = at; if (!drag.id) return;
    if (drag.id === 'turn' && !this.walkingOn) { this.settle(); if (this.live.controls.feel.turnAbout === 'pointer') this.about = this.live.under(this.now, at.x, at.y); }
    if (drag.id === 'move') drag.anchor = this.grip(at.x, at.y);
    if (drag.id === 'zoom') drag.anchor = this.zoomAnchor(at);
    this.host!.dataset.dragging = drag.id;
  }

  private readonly onPointerDown = (event: PointerEvent) => {
    const host = this.host!; const at = this.local(event); const finger = isFinger(event.pointerType); const target = event.target as Element;
    this.takenFromLabel = finger && target.closest(POINT_LABEL) !== null && this.secondTap(at, event.timeStamp);
    if (target.closest(OWN_CLICKS) && !this.takenFromLabel) return;
    event.preventDefault(); host.focus({ preventScroll: true }); this.stop(); host.setPointerCapture?.(event.pointerId); this.lastByFinger = finger; this.wake();
    if (!finger) {
      const { button, ctrlKey, altKey, shiftKey, metaKey } = event; const pressed = { button, ctrlKey, altKey, shiftKey, metaKey };
      this.drag = this.fresh({ id: viewActionFor(this.live.controls.bindings, mouseInput('drag', pressed)), pointer: event.pointerId, button: pressed, start: at, at });
      return;
    }
    this.gesture.down(event.pointerId, at);
    if (this.gesture.count === 1) this.drag = this.fresh({ id: 'turn', finger, pointer: event.pointerId, start: at, at });
    else this.drag = this.fresh({ id: 'move', finger, moving: true });
  };

  private readonly onPointerMove = (event: PointerEvent) => {
    const { drag } = this; if (!drag) return; const at = this.local(event);
    // The button was let go where the graph could not hear it, as under another window.
    if (!drag.finger && drag.pointer === event.pointerId && event.buttons === 0) { this.drop(); return; }
    if (drag.finger) {
      const frame = this.gesture.move(event.pointerId, at); if (!frame) return;
      if (frame.pointers > 1) {
        // The point between the fingers stays between them, and the graph grows with their distance.
        drag.anchor ??= this.grip(frame.originX, frame.originY);
        this.apply('move', frame.stepX, frame.stepY, drag); this.zoomBy(1 / frame.stepScale, drag.anchor); return;
      }
    } else if (drag.pointer !== event.pointerId) return;
    drag.start ??= at;
    if (!drag.moving) {
      if (Math.hypot(at.x - drag.start.x, at.y - drag.start.y) <= DRAG_START[drag.finger ? 'finger' : 'mouse']) return;
      // Then all of the movement counts, from where it began.
      this.begin(drag, drag.start);
    }
    const [dx, dy] = [at.x - drag.at.x, at.y - drag.at.y]; drag.at = at; if (!drag.id) return;
    const samples = event.getCoalescedEvents?.() ?? []; for (const sample of samples.length ? samples : [event]) drag.trail.push({ t: sample.timeStamp, x: sample.clientX, y: sample.clientY });
    this.apply(drag.id, dx, dy, drag);
  };

  private readonly onPointerEnd = (event: PointerEvent) => {
    // A finger that lifts is always counted out, whatever else holds the graph.
    const fingers = this.gesture.has(event.pointerId) ? this.gesture.up(event.pointerId) : null;
    const { drag } = this; if (!drag) return; const cancelled = event.type === 'pointercancel';
    if (drag.finger) {
      if (fingers === null) return;
      if (fingers > 0) { this.drag = this.gesture.count === 1 ? this.fresh({ id: 'turn', finger: true }) : this.fresh({ id: 'move', finger: true, moving: true }); return; }
    } else if (drag.pointer !== event.pointerId) return;
    if (drag.button?.button === 2) swallowNextMenu(this.host!); this.drop(); if (cancelled) return;
    if (!drag.moving) { if (!drag.finger || !this.gesture.multiTouch) this.tap(drag, event.timeStamp); return; }
    this.startGlide(drag, event.timeStamp);
  };

  private secondTap({ x, y }: Point, t: number) { return this.tapped !== null && t - this.tapped.t < 300 && Math.hypot(x - this.tapped.x, y - this.tapped.y) < 30; }
  private tap({ start, finger, button }: Drag, t: number) {
    if (!start) return;
    if (finger) {
      const twice = this.secondTap(start, t); this.tapped = twice ? null : { t, ...start };
      if (twice) { this.centre(this.live.under(this.now, start.x, start.y)); return; }
    } else if (viewActionFor(this.live.controls.bindings, mouseInput('click', button!)) !== 'pick') return;
    this.live.read(start.x, start.y);
  }
  /** The glide starts at the hand's speed over its last 60 ms, so a hand that stopped first leaves no glide. */
  private startGlide(drag: Drag, t: number) {
    const { controls, calm } = this.live; const recent = drag.trail.filter((sample) => t - sample.t < 60); if (!controls.feel.glide || calm || !drag.id || recent.length < 2) return;
    const [first, end] = [recent[0]!, recent.at(-1)!]; const span = Math.max(8, t - first.t) / 1000; const [vx, vy] = [(end.x - first.x) / span, (end.y - first.y) / span];
    if (Math.hypot(vx, vy) >= 60) this.gliding = { id: drag.id, vx, vy, drag };
  }

  /** After a click on a button of the graph the keys belong to the graph again. A press from the keyboard stays where it is. */
  private readonly onClick = (event: MouseEvent) => {
    if (this.takenFromLabel) { this.takenFromLabel = false; event.stopPropagation(); return; }
    if (event.detail > 0 && (event.target as Element).closest('button, [role="button"]')) this.host!.focus({ preventScroll: true });
  };
  private readonly onDoubleClick = (event: MouseEvent) => {
    if (this.lastByFinger || (event.target as Element).closest(OWN_CLICKS)) return;
    const { controls, under } = this.live; const at = this.local(event);
    if (viewActionFor(controls.bindings, mouseInput('double', event)) === 'centre') this.centre(under(this.now, at.x, at.y));
  };
  private readonly onWheel = (event: WheelEvent) => {
    if ((event.target as Element).closest('select')) return; event.preventDefault();
    const { controls: { bindings, feel }, size, calm } = this.live; const input = scrollInput(event); const id = viewActionFor(bindings, input); if (!id) return; this.motion = null; const at = this.local(event);
    const unit = event.deltaMode === 1 ? 32 : event.deltaMode === 2 ? size.height : 1; let [dx, dy] = [event.deltaX * unit, event.deltaY * unit];
    // With Shift, browsers report an up-and-down wheel as a sideways one.
    if (event.shiftKey && dx && !dy) [dx, dy] = [0, dx];
    if (id !== 'zoom') { this.about = null; if (id === 'turn') this.settle(); this.apply(id, -dx, -dy, { anchor: id === 'move' ? this.grip(at.x, at.y) : null }); return; }
    const pinch = input.endsWith('pinch'); const amount = dy * (pinch ? 0.01 : 0.0015) * feel.zoomSpeed * (feel.scroll === 'normal' || pinch ? 1 : -1); const anchor = this.wheelAnchor(at);
    // A notch of a wheel is a big step, so it is spread over a tenth of a second, or longer where things glide. Fingers on a trackpad make small steps themselves.
    if (calm || (pinch && !feel.glide)) this.zoomBy(Math.exp(amount), anchor);
    else { this.own = true; this.zooming = { left: (this.zooming?.left ?? 0) + amount, anchor, pace: feel.glide ? 0.05 : 0.025 }; this.wake(); }
  };
  /** The middle button must not start the browser's own scrolling. */
  private readonly onMouseDown = (event: MouseEvent) => { if (event.button === 1) event.preventDefault(); };
  private readonly onContextMenu = (event: MouseEvent) => event.preventDefault();

  // ---- Keys: only while the graph itself has the focus ----

  private readonly onKeyDown = (event: KeyboardEvent) => {
    // Esc works from the buttons on the graph and from the label too, which goes away with the focus on it.
    if (event.key === 'Escape' && !(event.target as Element).closest('select')) {
      if (this.walkingOn) this.setWalking(false); else this.live.clear(); this.host!.focus({ preventScroll: true }); return;
    }
    if (event.target !== this.host) return;
    // While ⌘ is down, a Mac does not say when another key is let go.
    if (event.key === 'Meta') { this.onBlur(); return; }
    const walking = this.walkingOn || this.drag?.id === 'look'; this.fast = event.shiftKey && walking;
    // While walking, Shift only makes it faster.
    const inputs = this.fast ? [...keyInputs(event), ...keyInputs({ code: event.code, key: event.key, ctrlKey: event.ctrlKey, altKey: event.altKey, metaKey: event.metaKey })] : keyInputs(event);
    const id = viewActionFor(this.live.controls.bindings, inputs, walking); if (!id) return; event.preventDefault();
    if (event.repeat || this.act(id)) return; this.press(id, event.code);
  };
  private readonly onKeyUp = (event: KeyboardEvent) => {
    if (event.key === 'Shift') this.fast = false; const { bindings } = this.live.controls;
    for (const [id, code] of [...this.held]) if (code === event.code || (event.key === 'Shift' && bindings[id].some((input) => input.startsWith('Shift+')))) this.letGo(id);
  };
  /** Without the focus no key is held any more. A button of the pad is: pressing it is what took the focus. */
  private readonly onBlur = () => { for (const [id, by] of [...this.held]) if (by !== BUTTON) this.held.delete(id); };
  private readonly onPageBlur = () => { this.held.clear(); };
  /** Lets go of every button of the pad, as when it goes away under the finger. */
  letGoButtons() { for (const [id, by] of [...this.held]) if (by === BUTTON) this.letGo(id); }

  /** Listens to the graph's element; returns how to stop. */
  connect(host: HTMLElement) {
    this.host = host; const page = host.ownerDocument.defaultView!;
    const own = { pointerdown: this.onPointerDown, pointermove: this.onPointerMove, pointerup: this.onPointerEnd, pointercancel: this.onPointerEnd, click: this.onClick, dblclick: this.onDoubleClick,
      mousedown: this.onMouseDown, contextmenu: this.onContextMenu, keydown: this.onKeyDown, blur: this.onBlur };
    for (const [name, listen] of Object.entries(own)) host.addEventListener(name, listen as EventListener);
    host.addEventListener('wheel', this.onWheel, { passive: false }); page.addEventListener('keyup', this.onKeyUp); page.addEventListener('blur', this.onPageBlur);
    return () => {
      for (const [name, listen] of Object.entries(own)) host.removeEventListener(name, listen as EventListener);
      host.removeEventListener('wheel', this.onWheel); page.removeEventListener('keyup', this.onKeyUp); page.removeEventListener('blur', this.onPageBlur);
      if (this.queued) cancelAnimationFrame(this.queued); this.queued = 0; this.held.clear(); this.gesture.reset(); this.drag = null; delete host.dataset.dragging; this.stop();
      // A view that was still on its way is not lost with the page.
      if (this.now !== this.saved) { this.saved = this.now; this.live.rest(this.now); }
    };
  }
}
