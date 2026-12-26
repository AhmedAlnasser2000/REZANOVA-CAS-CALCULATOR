// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { PHONE_MEDIA_QUERY } from '../device/phone';

// PHONE-KEYBOARD-FIX (user, 2026-12-19, found on an iPhone 15 Pro in Chrome): on a phone, touching a field opens the
// keyboard, the keys reach the field that was touched even if the browser dropped its focus, and a tap elsewhere closes it.
type Keyboard = { visible: boolean; show: () => void; hide: () => void };
type Field = HTMLElement & { hasFocus: () => boolean };
const keyboard = () => window.mathVirtualKeyboard as unknown as Keyboard;
const originalMatchMedia = window.matchMedia;

function setPhone(phone: boolean) {
  window.matchMedia = ((query: string) => ({
    matches: phone && query === PHONE_MEDIA_QUERY, media: query, onchange: null, addListener: vi.fn(), removeListener: vi.fn(),
    addEventListener: vi.fn(), removeEventListener: vi.fn(), dispatchEvent: vi.fn(),
  })) as unknown as typeof window.matchMedia;
}

let detachField: (() => void) | undefined;

/** One field in the page, wired. The module is the page's one copy; each test ends by unwiring and letting timers run. */
async function setUp() {
  const module = await import('./phone-keyboard-open');
  const field = document.createElement('math-field') as Field;
  field.tabIndex = 0;
  // MathLive's own idea of focus, which the browser's focus does not always follow on iOS.
  let counted = false;
  field.hasFocus = () => counted;
  const browserFocus = field.focus.bind(field);
  field.focus = vi.fn(() => { counted = true; browserFocus(); });
  document.body.append(field);
  const detach = module.attachPhoneKeyboard(field);
  detachField = detach;
  return { field, detach, mathLiveForgets: () => { counted = false; }, ...module };
}

function keycap(): HTMLElement {
  const board = document.createElement('div');
  board.className = 'ML__keyboard';
  board.innerHTML = '<div class="MLK__row"><div>7</div></div>';
  document.body.append(board);
  return board.querySelector<HTMLElement>('.MLK__row > div')!;
}

const fire = (target: Element, type: string) => {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, composed: true });
  target.dispatchEvent(event);
  return event;
};
const tap = (target: Element) => { fire(target, 'pointerdown'); fire(target, 'pointerup'); fire(target, 'click'); };

describe('opening the phone keyboard', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    document.body.replaceChildren();
    const board = keyboard();
    Object.assign(board, { visible: false, show: vi.fn(() => { board.visible = true; }), hide: vi.fn(() => { board.visible = false; }) });
    setPhone(true);
  });
  afterEach(() => {
    detachField?.();
    vi.runOnlyPendingTimers();
    vi.useRealTimers();
    window.matchMedia = originalMatchMedia;
  });

  it('opens when a field is touched, and the touch itself gives the field its focus', async () => {
    const { field } = await setUp();
    tap(field);
    expect(keyboard().show).toHaveBeenCalledTimes(1);
    expect(field.focus).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(field);
  });

  // iOS: MathLive counts the field as focused from the touch's start, but its late focus call was ignored.
  it('gives the browser\'s focus on the touch even when MathLive already counts the field as focused', async () => {
    const { field } = await setUp();
    field.hasFocus = () => true;
    tap(field);
    expect(document.activeElement).toBe(field);
  });

  it('does nothing on a desktop', async () => {
    setPhone(false);
    const { field } = await setUp();
    tap(field);
    expect(fire(field, 'mousedown').defaultPrevented).toBe(false);
    expect(keyboard().show).not.toHaveBeenCalled();
    expect(field.focus).not.toHaveBeenCalled();
  });

  it('does not open for a touch that became a scroll', async () => {
    const { field } = await setUp();
    fire(field, 'pointerdown');
    fire(field, 'pointercancel');
    expect(keyboard().show).not.toHaveBeenCalled();
  });

  it('leaves a tap that the keyboard icon answered alone: closed stays closed, open is not opened twice', async () => {
    const { field } = await setUp();
    // The icon closes an open keyboard as the touch begins.
    keyboard().visible = true;
    fire(field, 'pointerdown');
    keyboard().visible = false;
    fire(field, 'pointerup');
    fire(field, 'click');
    expect(keyboard().show).not.toHaveBeenCalled();
    // The icon opens a closed keyboard as the touch begins.
    fire(field, 'pointerdown');
    keyboard().visible = true;
    fire(field, 'pointerup');
    fire(field, 'click');
    expect(keyboard().show).not.toHaveBeenCalled();
  });

  it('gives the touched field its focus back when a key is pressed and the browser had dropped it', async () => {
    const { field, mathLiveForgets } = await setUp();
    tap(field);
    mathLiveForgets();
    (field.focus as ReturnType<typeof vi.fn>).mockClear();
    fire(keycap(), 'pointerdown');
    expect(field.focus).toHaveBeenCalledTimes(1);
  });

  it('takes focus back, once, when the field loses it right after a tap on it or on the keyboard', async () => {
    const { field, mathLiveForgets } = await setUp();
    tap(field);
    (field.focus as ReturnType<typeof vi.fn>).mockClear();
    mathLiveForgets();
    field.dispatchEvent(new Event('blur'));
    vi.runOnlyPendingTimers();
    expect(field.focus).toHaveBeenCalledTimes(1);
    // A second loss within the same touch is left alone, so the two cannot chase each other.
    mathLiveForgets();
    field.dispatchEvent(new Event('blur'));
    vi.runOnlyPendingTimers();
    expect(field.focus).toHaveBeenCalledTimes(1);
  });

  it('keeps a tap on the field or the keyboard from moving focus the browser\'s own way', async () => {
    const { field } = await setUp();
    expect(fire(field, 'mousedown').defaultPrevented).toBe(true);
    expect(fire(keycap(), 'mousedown').defaultPrevented).toBe(true);
    const button = document.createElement('button');
    document.body.append(button);
    expect(fire(button, 'mousedown').defaultPrevented).toBe(false);
  });

  it('closes after a tap elsewhere, but not after a scroll elsewhere', async () => {
    const { field, KEYBOARD_CLOSE_MS } = await setUp();
    const button = document.createElement('button');
    document.body.append(button);
    tap(field);
    fire(button, 'pointerdown');
    fire(button, 'pointercancel');
    vi.advanceTimersByTime(KEYBOARD_CLOSE_MS + 50);
    expect(keyboard().hide).not.toHaveBeenCalled();
    tap(button);
    expect(keyboard().hide).not.toHaveBeenCalled();
    vi.advanceTimersByTime(KEYBOARD_CLOSE_MS + 50);
    expect(keyboard().hide).toHaveBeenCalledTimes(1);
  });

  it('stays open when the tap elsewhere puts the focus in a field (Add row)', async () => {
    const { field, KEYBOARD_CLOSE_MS } = await setUp();
    const button = document.createElement('button');
    document.body.append(button);
    tap(field);
    tap(button);
    field.dispatchEvent(new Event('focus'));
    vi.advanceTimersByTime(KEYBOARD_CLOSE_MS + 50);
    expect(keyboard().hide).not.toHaveBeenCalled();
  });

  it('keeps the touched field above the keys: it scrolls, a page area that cannot scroll far enough gets room below, and the room goes when the keyboard closes', async () => {
    const { field } = await setUp();
    const area = document.createElement('div');
    area.style.overflowY = 'auto';
    area.style.paddingBottom = '12px';
    area.scrollBy = vi.fn() as unknown as typeof area.scrollBy;
    document.body.append(area);
    area.append(field);
    const board = keyboard() as Keyboard & EventTarget & { boundingRect: DOMRect };
    board.boundingRect = new DOMRect(0, window.innerHeight - 282, 375, 282);
    field.getBoundingClientRect = () => new DOMRect(0, window.innerHeight - 60, 300, 50);
    tap(field);
    // Its own 12 px plus the keyboard's 282 (jsdom adds the two up).
    expect(area.style.paddingBottom).toMatch(/^calc\((294px|12px \+ 282px)\)$/u);
    // The field's bottom was 10 px above the screen's bottom edge: 272 px behind the keys, plus the 8 px gap.
    expect(area.scrollBy).toHaveBeenLastCalledWith({ top: 280, behavior: 'instant' });
    board.hide();
    board.dispatchEvent(new Event('virtual-keyboard-toggle'));
    expect(area.style.paddingBottom).toBe('12px');
  });

  it('presses nothing that comes under the finger when the keyboard moves the page (APP-FRAME1)', async () => {
    const { field } = await setUp(); const below = document.createElement('button'); const pressed = vi.fn(); below.addEventListener('click', pressed); document.body.append(below);
    const click = (detail: number) => below.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail }));
    fire(field, 'pointerdown'); fire(field, 'pointerup'); const down = new MouseEvent('mousedown', { bubbles: true, cancelable: true, detail: 1 }); below.dispatchEvent(down); expect(down.defaultPrevented).toBe(true);
    click(1); expect(pressed).not.toHaveBeenCalled(); click(0); expect(pressed).toHaveBeenCalledTimes(1);
    fire(below, 'pointerdown'); fire(below, 'pointerup'); click(1); expect(pressed).toHaveBeenCalledTimes(2);
  });

  it('counts the first-time tip above the keys as part of the keyboard (APP-FRAME1)', async () => {
    const { field } = await setUp(); const area = document.createElement('div'); area.style.overflowY = 'auto'; area.scrollBy = vi.fn() as unknown as typeof area.scrollBy; document.body.append(area); area.append(field);
    const tip = document.createElement('div'); tip.className = 'rz-keyboard-tip'; Object.defineProperty(tip, 'offsetHeight', { value: 30 }); document.body.append(tip);
    (keyboard() as Keyboard & { boundingRect: DOMRect }).boundingRect = new DOMRect(0, window.innerHeight - 282, 375, 282);
    field.getBoundingClientRect = () => new DOMRect(0, window.innerHeight - 60, 300, 50); tap(field); expect(area.scrollBy).toHaveBeenLastCalledWith({ top: 310, behavior: 'instant' });
  });

  it('gives no room in a page that ends above the keys by itself (APP-FRAME1)', async () => {
    const { field } = await setUp(); const area = document.createElement('div'); area.style.overflowY = 'auto'; area.scrollBy = vi.fn() as unknown as typeof area.scrollBy;
    area.dataset.keyboardRoom = ''; document.body.append(area); area.append(field);
    (keyboard() as Keyboard & { boundingRect: DOMRect }).boundingRect = new DOMRect(0, window.innerHeight - 282, 375, 282);
    field.getBoundingClientRect = () => new DOMRect(0, window.innerHeight - 60, 300, 50);
    tap(field); expect(keyboard().visible).toBe(true); expect(area.style.paddingBottom).toBe(''); expect(area.scrollBy).not.toHaveBeenCalled();
  });

  // OFFLINE1 decision 30: the edit bar is typing too.
  it('treats the edit bar as part of the keyboard: a tap on it keeps the keyboard and the field\'s focus', async () => {
    const { field, KEYBOARD_CLOSE_MS } = await setUp();
    const editBar = document.createElement('div');
    editBar.className = 'rz-edit-bar';
    editBar.innerHTML = '<button>Copy</button>';
    document.body.append(editBar);
    const copy = editBar.querySelector('button')!;
    tap(field);
    expect(fire(copy, 'mousedown').defaultPrevented).toBe(true);
    tap(copy);
    vi.advanceTimersByTime(KEYBOARD_CLOSE_MS + 50);
    expect(keyboard().hide).not.toHaveBeenCalled();
  });

  // A keyboard we opened shows no undo, cut, copy or paste icons until it is told what the field holds.
  it('tells the keyboard what the field holds when it opens it, so its edit icons are right', async () => {
    const { field } = await setUp();
    const updateToolbar = vi.fn();
    Object.assign(keyboard(), { updateToolbar });
    Object.assign(field, { value: 'x+1', selectionIsCollapsed: false, mode: 'math', canUndo: () => true, canRedo: () => false });
    tap(field);
    expect(updateToolbar).toHaveBeenCalledTimes(1);
    expect(updateToolbar).toHaveBeenCalledWith({ value: 'x+1', selectionIsCollapsed: false, canUndo: true, canRedo: false, mode: 'math', style: {} });
    Reflect.deleteProperty(keyboard(), 'updateToolbar');
  });

  it('stops listening to a field that is gone', async () => {
    const { field, detach } = await setUp();
    detach();
    tap(field);
    expect(keyboard().show).not.toHaveBeenCalled();
  });
});
