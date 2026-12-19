// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { isPhone } from '../device/phone';
import { showPhoneEditBar, type EditBarField, type EditBarOptions } from './phone-edit-bar';

/**
 * A sweep across a phone's math field only scrolls it; selecting takes a long press first (PHONE-KEYBOARD-FIX, user
 * 2026-12-19, on an iPhone 15 Pro: "the input is highlighted and scrolled while being highlighted ... what should
 * happen for selecting is when a long press"; docs/architecture/app-shell/offline1-spec.md §14).
 *
 * MathLive extends a selection on every finger movement it hears, and it hears the first ones before the browser's
 * own scrolling takes the touch over. So on a phone:
 *
 * - the movements of a touch are kept from MathLive (stopped on their way down to its content) until the finger has
 *   rested for a long press;
 * - a sweep that became a scroll puts the caret or selection back where it was, since MathLive moved the caret to
 *   the finger as the touch began;
 * - after a long press the movements pass, so MathLive selects under the finger, and the page is kept from scrolling;
 * - the edit bar (phone-edit-bar.ts) comes up the moment the long press is recognised, while the finger is still
 *   down, as the sign that a drag will now select; it follows what is selected, and stays when the finger lifts.
 *
 * An unfocused field scrolls too: src/styles/app/phone.css lets touches reach inside it (MathLive turns them away
 * until the field is focused, so the browser had nothing to scroll).
 *
 * Only DOM events and MathLive's documented `selection` property are used. A mouse, a pen, tablets and the desktop
 * are untouched.
 */

/**
 * How long the finger rests before its movement selects (user, 2026-12-19: "0.7 second"). At 0.45 s an ordinary pause
 * before a sweep turned the sweep into a selection.
 */
export const LONG_PRESS_MS = 700;
/** How far the finger may drift during that rest. */
const REST_PX = 8;
/** The edit bar is set again this long after the finger lifts, once the keyboard has opened and the page has settled. */
export const EDIT_BAR_AFTER_MS = 60;

export type PhoneSwipeField = EditBarField & { selection?: unknown };
type Touch = {
  readonly x: number; readonly y: number; selecting: boolean; moved: boolean; timer: ReturnType<typeof setTimeout> | undefined; readonly before: unknown;
  /** Stops listening to the element the finger landed on. */
  release?: () => void;
};

const byFinger = (event: Event) => (event as PointerEvent).pointerType === 'touch';

/** Wires one math field. Returns the function that unwires it. */
export function attachPhoneSwipe(field: PhoneSwipeField, editBar: EditBarOptions = {}): () => void {
  let touch: Touch | null = null;
  const end = () => {
    if (touch) clearTimeout(touch.timer);
    touch?.release?.();
    touch = null;
  };

  const onDown = (event: Event) => {
    end();
    if (!isPhone() || !byFinger(event)) return;
    const { clientX: x, clientY: y } = event as PointerEvent;
    const started: Touch = { x, y, selecting: false, moved: false, timer: undefined, before: field.selection };
    started.timer = setTimeout(() => {
      if (touch !== started || started.moved) return;
      started.selecting = true;
      // The sign that a drag now selects.
      showPhoneEditBar(field, started.x, editBar);
    }, LONG_PRESS_MS);
    touch = started;
    // MathLive redraws its content as a touch begins (at once when the touch also focuses the field), which takes the
    // element under the finger out of the page. A touch keeps reporting to the element it began on, so the rest of
    // this touch is heard only by listening on that element. This runs before MathLive's own handling of the event.
    const landedOn = event.composedPath()[0];
    if (landedOn instanceof Node && landedOn !== field) {
      landedOn.addEventListener('touchmove', onTouchMove, { passive: false });
      started.release = () => landedOn.removeEventListener('touchmove', onTouchMove);
    }
  };
  const onMove = (event: Event) => {
    if (!touch || !byFinger(event)) return;
    if (touch.selecting) {
      // MathLive selects further down this same event; the bar then offers what the selection allows.
      const selecting = touch;
      setTimeout(() => { if (touch === selecting && field.isConnected) showPhoneEditBar(field, selecting.x, editBar); }, 0);
      return;
    }
    const { clientX, clientY } = event as PointerEvent;
    if (Math.hypot(clientX - touch.x, clientY - touch.y) > REST_PX) touch.moved = true;
    // MathLive's content, further down, does not hear it.
    event.stopPropagation();
  };
  // Not passive: after a long press the page must stay still under the finger.
  const onTouchMove = (event: Event) => { if (touch?.selecting && event.cancelable) event.preventDefault(); };
  const onUp = () => {
    const pressedLong = touch?.selecting ? touch : null;
    end();
    if (!pressedLong) return;
    // Where it came up, so it does not jump as the finger lifts.
    setTimeout(() => { if (field.isConnected) showPhoneEditBar(field, pressedLong.x, editBar); }, EDIT_BAR_AFTER_MS);
  };
  // The browser took the touch over to scroll.
  const onCancel = () => {
    const swept = touch && !touch.selecting ? touch : null;
    end();
    if (!swept || swept.before === undefined) return;
    // After MathLive's own handling of the same event.
    setTimeout(() => { if (field.isConnected) field.selection = swept.before; }, 0);
  };

  field.addEventListener('pointerdown', onDown, true);
  field.addEventListener('pointermove', onMove, true);
  field.addEventListener('pointerup', onUp, true);
  field.addEventListener('pointercancel', onCancel, true);
  field.addEventListener('touchmove', onTouchMove, { capture: true, passive: false });
  return () => {
    end();
    field.removeEventListener('pointerdown', onDown, true);
    field.removeEventListener('pointermove', onMove, true);
    field.removeEventListener('pointerup', onUp, true);
    field.removeEventListener('pointercancel', onCancel, true);
    field.removeEventListener('touchmove', onTouchMove, { capture: true });
  };
}
