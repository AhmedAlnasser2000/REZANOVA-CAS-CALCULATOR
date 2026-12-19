// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { PHONE_MEDIA_QUERY } from '../device/phone';
import { hidePhoneEditBar } from './phone-edit-bar';
import { attachPhoneSwipe, EDIT_BAR_AFTER_MS, LONG_PRESS_MS } from './phone-field-swipe';

// PHONE-KEYBOARD-FIX (user, 2026-12-19, on an iPhone 15 Pro): a sweep across a field only scrolls it; selecting
// takes a long press first. MathLive selects on every finger movement it hears, so the movements of a sweep are kept from it.
type Field = HTMLElement & { selection: unknown; selectionIsCollapsed?: boolean; value?: string };
const editBar = () => document.querySelector<HTMLElement>('[data-testid="phone-edit-bar"]');
const originalMatchMedia = window.matchMedia;

function setPhone(phone: boolean) {
  window.matchMedia = ((query: string) => ({
    matches: phone && query === PHONE_MEDIA_QUERY, media: query, onchange: null, addListener: vi.fn(), removeListener: vi.fn(),
    addEventListener: vi.fn(), removeEventListener: vi.fn(), dispatchEvent: vi.fn(),
  })) as unknown as typeof window.matchMedia;
}

/** A field whose inside hears finger movements the way MathLive's content does. */
function setUp() {
  const field = document.createElement('math-field') as Field;
  field.selection = { ranges: [[3, 3]] };
  const inside = document.createElement('span');
  field.append(inside);
  document.body.append(field);
  const heard = vi.fn();
  inside.addEventListener('pointermove', heard);
  const detach = attachPhoneSwipe(field);
  return { field, inside, heard, detach };
}

function finger(target: Element, type: string, x = 100, pointerType = 'touch') {
  const event = Object.assign(new Event(type, { bubbles: true, cancelable: true, composed: true }), { pointerType, clientX: x, clientY: 20 });
  target.dispatchEvent(event);
  return event;
}

describe('a sweep across a phone field', () => {
  beforeEach(() => { vi.useFakeTimers(); document.body.replaceChildren(); setPhone(true); });
  afterEach(() => { vi.runOnlyPendingTimers(); hidePhoneEditBar(); vi.useRealTimers(); window.matchMedia = originalMatchMedia; });

  it('keeps the finger\'s movements from MathLive, so nothing is selected', () => {
    const { inside, heard } = setUp();
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointermove', 104);
    finger(inside, 'pointermove', 140);
    expect(heard).not.toHaveBeenCalled();
    // The page may scroll under the finger.
    expect(finger(inside, 'touchmove', 140).defaultPrevented).toBe(false);
  });

  it('puts the caret or selection back where it was once the sweep has become a scroll', () => {
    const { field, inside } = setUp();
    const before = field.selection;
    finger(inside, 'pointerdown', 100);
    // MathLive moves the caret to the finger as the touch begins.
    field.selection = { ranges: [[9, 9]] };
    finger(inside, 'pointermove', 140);
    finger(inside, 'pointercancel', 140);
    vi.runOnlyPendingTimers();
    expect(field.selection).toBe(before);
  });

  it('leaves the caret where a tap put it', () => {
    const { field, inside } = setUp();
    finger(inside, 'pointerdown', 100);
    const tapped = { ranges: [[9, 9]] };
    field.selection = tapped;
    finger(inside, 'pointerup', 100);
    vi.runOnlyPendingTimers();
    expect(field.selection).toBe(tapped);
  });

  it('selects after a long press: the movements reach MathLive and the page does not scroll', () => {
    const { field, inside, heard } = setUp();
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointermove', 103);
    expect(heard).not.toHaveBeenCalled();
    vi.advanceTimersByTime(LONG_PRESS_MS + 10);
    finger(inside, 'pointermove', 140);
    expect(heard).toHaveBeenCalledTimes(1);
    expect(finger(inside, 'touchmove', 140).defaultPrevented).toBe(true);
    // What was selected stays.
    const selected = { ranges: [[3, 9]] };
    field.selection = selected;
    finger(inside, 'pointerup', 140);
    vi.runOnlyPendingTimers();
    expect(field.selection).toBe(selected);
  });

  // MathLive redraws its content as a touch begins, before the touch's own events; the touch then reports only to the
  // element it began on.
  it('still holds the page after a long press when the element under the finger has left the page', () => {
    const { field, inside } = setUp();
    finger(inside, 'pointerdown', 100);
    inside.remove();
    expect(finger(inside, 'touchmove', 104).defaultPrevented).toBe(false);
    vi.advanceTimersByTime(LONG_PRESS_MS + 10);
    expect(finger(inside, 'touchmove', 140).defaultPrevented).toBe(true);
    // The next touch starts clean: the old element is no longer listened to. (Pointer events still reach the field:
    // MathLive captures the pointer on its content, which stays in the page.)
    const stopListening = vi.spyOn(inside, 'removeEventListener');
    finger(field, 'pointerup', 140);
    expect(stopListening).toHaveBeenCalledWith('touchmove', expect.any(Function));
    expect(finger(inside, 'touchmove', 150).defaultPrevented).toBe(false);
  });

  it('keeps what a long press selected even if the browser then takes the touch', () => {
    const { field, inside } = setUp();
    finger(inside, 'pointerdown', 100);
    vi.advanceTimersByTime(LONG_PRESS_MS + 10);
    const selected = { ranges: [[3, 9]] };
    field.selection = selected;
    finger(inside, 'pointercancel', 140);
    vi.runOnlyPendingTimers();
    expect(field.selection).toBe(selected);
  });

  // OFFLINE1 decision 31: a pause before a sweep is not a long press. At 0.45 s it was, and sweeps selected.
  it('still scrolls when the finger rests for half a second before it sweeps', () => {
    const { inside, heard } = setUp();
    finger(inside, 'pointerdown', 100);
    vi.advanceTimersByTime(500);
    finger(inside, 'pointermove', 140);
    expect(heard).not.toHaveBeenCalled();
    expect(finger(inside, 'touchmove', 140).defaultPrevented).toBe(false);
    expect(editBar()?.hidden ?? true).toBe(true);
    expect(LONG_PRESS_MS).toBe(700);
  });

  // The sign that a drag will now select: the bar comes while the finger is still down, and follows the selection.
  it('brings up the edit bar the moment the long press is recognised, and keeps it up to date during the drag', () => {
    const { field, inside } = setUp();
    Object.assign(field, { selectionIsCollapsed: true, value: 'x+1' });
    finger(inside, 'pointerdown', 100);
    vi.advanceTimersByTime(LONG_PRESS_MS - 20);
    expect(editBar()?.hidden ?? true).toBe(true);
    vi.advanceTimersByTime(40);
    const offered = () => [...editBar()!.querySelectorAll('button')].filter((button) => !button.hidden).map((button) => button.textContent);
    expect(editBar()!.hidden).toBe(false);
    expect(offered()).toEqual(['Paste', 'Select all']);
    // MathLive selects as the finger moves.
    field.selectionIsCollapsed = false;
    finger(inside, 'pointermove', 140);
    vi.advanceTimersByTime(1);
    expect(offered()).toEqual(['Cut', 'Copy', 'Paste', 'Select all']);
    finger(inside, 'pointerup', 140);
    vi.advanceTimersByTime(EDIT_BAR_AFTER_MS + 10);
    expect(editBar()!.hidden).toBe(false);
  });

  // OFFLINE1 decision 30: the edit bar comes with a long press, with or without a drag.
  it('brings up the edit bar when a long press ends, and not after a tap or a sweep', () => {
    const { field, inside } = setUp();
    Object.assign(field, { selectionIsCollapsed: false, value: 'x+1' });
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointerup', 100);
    vi.advanceTimersByTime(EDIT_BAR_AFTER_MS + 10);
    expect(editBar()?.hidden ?? true).toBe(true);
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointermove', 140);
    finger(inside, 'pointercancel', 140);
    vi.advanceTimersByTime(EDIT_BAR_AFTER_MS + 10);
    expect(editBar()?.hidden ?? true).toBe(true);
    finger(inside, 'pointerdown', 100);
    vi.advanceTimersByTime(LONG_PRESS_MS + 10);
    finger(inside, 'pointermove', 140);
    finger(inside, 'pointerup', 140);
    vi.advanceTimersByTime(EDIT_BAR_AFTER_MS + 10);
    expect(editBar()!.hidden).toBe(false);
    expect([...editBar()!.querySelectorAll('button')].filter((button) => !button.hidden).map((button) => button.textContent)).toEqual(['Cut', 'Copy', 'Paste', 'Select all']);
  });

  it('does not count a press that moved early as a long press', () => {
    const { inside, heard } = setUp();
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointermove', 130);
    vi.advanceTimersByTime(LONG_PRESS_MS + 10);
    finger(inside, 'pointermove', 160);
    expect(heard).not.toHaveBeenCalled();
  });

  it('leaves a mouse, a pen and every device that is not a phone alone', () => {
    const { inside, heard, detach } = setUp();
    finger(inside, 'pointerdown', 100, 'mouse');
    finger(inside, 'pointermove', 140, 'mouse');
    expect(heard).toHaveBeenCalledTimes(1);
    setPhone(false);
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointermove', 140);
    expect(heard).toHaveBeenCalledTimes(2);
    setPhone(true);
    detach();
    finger(inside, 'pointerdown', 100);
    finger(inside, 'pointermove', 140);
    expect(heard).toHaveBeenCalledTimes(3);
  });
});
