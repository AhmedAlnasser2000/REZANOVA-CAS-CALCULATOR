// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { showTypedRow } from './keyboard-room';
import { isPhone } from '../device/phone';
import { PHONE_EDIT_BAR_CLASS } from './phone-edit-bar';

/**
 * When the phone keyboard opens, types and closes (PHONE-KEYBOARD-FIX, user 2026-12-19; found on an iPhone 15 Pro in
 * Chrome, docs/architecture/app-shell/offline1-spec.md §14). The rules are ours and rest on what the user touched,
 * not on which element the browser says is focused:
 *
 * - touching a field opens the keyboard (a touch that becomes a scroll does not);
 * - the keyboard icon keeps MathLive's own answer: it opens a closed keyboard and closes an open one;
 * - the touch itself gives the field its focus. MathLive focuses a touched field 60 ms later from a timer, and iOS
 *   ignores a focus that does not come from inside a touch event; without the browser's focus the field's keyboard
 *   icon does not answer touches at all (MathLive's own style rule). `MathEditor` fields focus at once when asked
 *   (src/lib/mathlive-ext/adapter.ts, `takeFocusAtOnce`);
 * - the keys type into the field that was touched last. MathLive's keys reach only a field it counts as focused, and
 *   a phone's browser can take the focus away after a tap, so the field gets it back;
 * - a tap anywhere else closes the keyboard, unless that tap puts the focus in a field (Add row);
 * - the field stays in view above the keys. The app's pages scroll inside their own area, which MathLive's own
 *   scrolling (the whole document) does not reach, so that area gets room below it while the keyboard is open.
 *
 * Only what MathLive documents is used: `show`, `hide` and `visible` on `window.mathVirtualKeyboard`, and a field's
 * `focus`, `hasFocus` and focus events. Desktop and tablets are untouched.
 */

/** How long after a tap elsewhere the keyboard closes. A field that takes the focus in that time keeps it open. */
export const KEYBOARD_CLOSE_MS = 350;
/** MathLive's on-screen keyboard, the panel a long press on a key opens, and our edit bar: a touch on any of them is typing. */
const KEYBOARD_PARTS = `.ML__keyboard, .MLK__variant-panel, .${PHONE_EDIT_BAR_CLASS}`;

export type PhoneKeyboardField = HTMLElement & {
  hasFocus?: () => boolean;
  value?: string;
  selectionIsCollapsed?: boolean;
  mode?: string;
  canUndo?: () => boolean;
  canRedo?: () => boolean;
};
/** What MathLive's keyboard needs to know about a field to show the right edit icons (its documented `updateToolbar`). */
type ToolbarState = { value: string; selectionIsCollapsed: boolean; canUndo: boolean; canRedo: boolean; mode: string; style: Record<string, never> };
type Keyboard = {
  visible: boolean; show: () => void; hide: () => void; boundingRect?: { height: number };
  addEventListener?: (type: string, listener: () => void) => void;
  updateToolbar?: (field: ToolbarState) => void;
};
/** The gap kept between the field and the top of the keys. */
const GAP_ABOVE_KEYS = 8;
type Touched = 'field' | 'keyboard' | 'elsewhere';

/** The field the user touched last: the one the keys type into. */
let active: PhoneKeyboardField | null = null;
/** Whether the keyboard was open when the current touch began (its icon may have closed it since). */
let openWhenTouched = false;
let touched: Touched = 'elsewhere';
/** Focus is given back at most once per touch, so a browser that keeps taking it cannot start a chase. */
let focusReturns = 0;
let closing: ReturnType<typeof setTimeout> | undefined;
let installed = false;
/** The page area that was given room below it for the keyboard, and the padding it had. */
let roomGiven: { area: HTMLElement; before: string } | null = null;

const keyboard = (): Keyboard | undefined => (typeof window === 'undefined' ? undefined : window.mathVirtualKeyboard as unknown as Keyboard | undefined);
/** The browser's focus: what makes the field's own icon answer a touch, and what a hardware keyboard types into. */
const browserFocused = (field: PhoneKeyboardField) => document.activeElement === field;
/** MathLive's focus: what its on-screen keys type into. On iOS the two can differ. */
const keysReach = (field: PhoneKeyboardField) => (typeof field.hasFocus === 'function' ? field.hasFocus() : browserFocused(field));

/**
 * Tells the keyboard what the field holds, so its undo, redo, cut, copy and paste icons are right. MathLive does this
 * itself when its own icon opens the keyboard or the field changes; a keyboard we opened shows no icons until then.
 */
function refreshEditIcons(field: PhoneKeyboardField) {
  keyboard()?.updateToolbar?.({
    value: field.value ?? '',
    selectionIsCollapsed: field.selectionIsCollapsed ?? true,
    canUndo: field.canUndo?.() ?? false,
    canRedo: field.canRedo?.() ?? false,
    mode: field.mode ?? 'math',
    style: {},
  });
}

function keepOpen() {
  if (closing === undefined) return;
  clearTimeout(closing);
  closing = undefined;
}

/** The areas that may scroll the field, nearest first: its ancestors that scroll on their own, then the document. */
function scrollAreasOf(field: HTMLElement): Element[] {
  const areas: Element[] = [];
  for (let node = field.parentElement; node; node = node.parentElement) {
    const overflow = getComputedStyle(node).overflowY;
    if (overflow === 'auto' || overflow === 'scroll') areas.push(node);
  }
  if (document.scrollingElement) areas.push(document.scrollingElement);
  return areas;
}

function takeRoomBack() {
  if (!roomGiven) return;
  roomGiven.area.style.paddingBottom = roomGiven.before;
  roomGiven = null;
}

/**
 * Scrolls so the field sits above the open keyboard. Each area that can scroll is tried, nearest first (on a phone
 * most pages scroll the document, which MathLive already pads for its keyboard). If the field is still behind the
 * keys, its own scroll area gets room below it for as long as the keyboard is open. A page that ends above the keys by
 * itself (keyboard-room.ts) only scrolls to the row.
 */
function bringAboveKeys(field: PhoneKeyboardField) {
  const board = keyboard();
  const height = board?.visible ? board.boundingRect?.height ?? 0 : 0;
  if (!(height > 0) || !field.isConnected) return;
  if (field.closest('[data-keyboard-room]')) { showTypedRow(field); return; }
  // The first-time tip lies on the keys' upper edge (phone-keyboard-tip.ts).
  const tip = document.querySelector<HTMLElement>('.rz-keyboard-tip')?.offsetHeight ?? 0;
  const hidden = () => field.getBoundingClientRect().bottom - (window.innerHeight - height - tip) + GAP_ABOVE_KEYS;
  const scroll = (area: Element) => { if (typeof area.scrollBy === 'function') area.scrollBy({ top: hidden(), behavior: 'instant' }); };
  const areas = scrollAreasOf(field);
  for (const area of areas) {
    if (hidden() <= 0) return;
    scroll(area);
  }
  const own = areas[0];
  if (hidden() <= 0 || !(own instanceof HTMLElement) || own === document.scrollingElement) return;
  if (roomGiven?.area !== own) {
    takeRoomBack();
    roomGiven = { area: own, before: own.style.paddingBottom };
    own.style.paddingBottom = `calc(${getComputedStyle(own).paddingBottom || '0px'} + ${Math.round(height)}px)`;
  }
  scroll(own);
}

function whatWasTouched(target: EventTarget | null): Touched {
  if (!(target instanceof Element)) return 'elsewhere';
  if (target.closest(KEYBOARD_PARTS)) return 'keyboard';
  return target.closest('math-field') ? 'field' : 'elsewhere';
}

function onDocumentPointerDown(event: Event) {
  if (!isPhone()) return;
  touched = whatWasTouched(event.target);
  focusReturns = 1;
  const board = keyboard();
  // A key is about to be pressed: it reaches only a focused field.
  if (touched === 'keyboard' && active?.isConnected && board?.visible && !keysReach(active)) {
    active.focus();
  }
}

function onDocumentPointerUp() {
  const board = keyboard();
  if (!isPhone() || touched !== 'elsewhere' || !board?.visible || closing !== undefined) return;
  closing = setTimeout(() => {
    closing = undefined;
    board.hide();
  }, KEYBOARD_CLOSE_MS);
}

/** A phone's browser moves the focus on the mouse event it sends after a tap; MathLive itself listens to pointers. */
function onDocumentMouseDown(event: Event) {
  if (isPhone() && (whatWasTouched(event.target) === 'keyboard' || hasSlipped(event))) event.preventDefault();
}

/**
 * The tap that opens the keyboard moves the page, and the browser sends that tap's click to whatever stands under the
 * finger by then. The finger touched the field, so nothing else is pressed. A click made with a key has no `detail`.
 */
const hasSlipped = (event: Event) => touched === 'field' && (event as MouseEvent).detail > 0 && whatWasTouched(event.target) === 'elsewhere';
function onDocumentClick(event: Event) {
  if (!isPhone() || !hasSlipped(event)) return;
  event.preventDefault(); event.stopImmediatePropagation();
}

function install() {
  if (installed || typeof document === 'undefined') return;
  installed = true;
  document.addEventListener('pointerdown', onDocumentPointerDown, true);
  document.addEventListener('pointerup', onDocumentPointerUp, true);
  document.addEventListener('mousedown', onDocumentMouseDown, true);
  document.addEventListener('click', onDocumentClick, true);
  // MathLive's documented event for the keyboard opening or closing.
  keyboard()?.addEventListener?.('virtual-keyboard-toggle', () => { if (!keyboard()?.visible) takeRoomBack(); });
  // Once the keys have their height, the tip and the title bar have taken or left their place.
  keyboard()?.addEventListener?.('geometrychange', () => requestAnimationFrame(() => { if (isPhone() && active && keyboard()?.visible && keysReach(active)) bringAboveKeys(active); }));
}

/** Wires one math field. Returns the function that unwires it. */
export function attachPhoneKeyboard(field: PhoneKeyboardField): () => void {
  install();

  const onDown = () => {
    if (!isPhone()) return;
    active = field;
    openWhenTouched = Boolean(keyboard()?.visible);
    keepOpen();
  };
  // The end of a tap (a scroll ends in pointercancel instead). The click is the same tap seen a second way.
  const onTap = () => {
    const board = keyboard();
    if (!isPhone() || !board || active !== field) return;
    if (!board.visible && !openWhenTouched) {
      board.show();
      refreshEditIcons(field);
    }
    // Inside the touch event, where iOS allows it.
    if (board.visible && (!browserFocused(field) || !keysReach(field))) {
      field.focus();
    }
    bringAboveKeys(field);
  };
  const onMouseDown = (event: Event) => { if (isPhone()) event.preventDefault(); };
  const onFocus = () => {
    if (!isPhone()) return;
    active = field;
    keepOpen();
    // A row added while the keyboard is open may sit behind it.
    bringAboveKeys(field);
  };
  const onBlur = () => {
    if (!isPhone() || active !== field || touched === 'elsewhere' || focusReturns <= 0 || !keyboard()?.visible) return;
    focusReturns -= 1;
    // MathLive is still inside its own blur here; it takes a new focus only afterwards.
    setTimeout(() => {
      if (active !== field || !field.isConnected || !keyboard()?.visible || keysReach(field)) return;
      field.focus();
    }, 0);
  };

  field.addEventListener('pointerdown', onDown, true);
  field.addEventListener('pointerup', onTap, true);
  field.addEventListener('click', onTap, true);
  field.addEventListener('mousedown', onMouseDown, true);
  field.addEventListener('focus', onFocus);
  field.addEventListener('blur', onBlur);
  return () => {
    field.removeEventListener('pointerdown', onDown, true);
    field.removeEventListener('pointerup', onTap, true);
    field.removeEventListener('click', onTap, true);
    field.removeEventListener('mousedown', onMouseDown, true);
    field.removeEventListener('focus', onFocus);
    field.removeEventListener('blur', onBlur);
    if (active === field) active = null;
  };
}
