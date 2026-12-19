// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

// OFFLINE1 decision 25: the tip shows while the keyboard is open, and goes for good after the first long press.
type Keyboard = EventTarget & { visible: boolean; boundingRect: DOMRect };
const keyboard = () => window.mathVirtualKeyboard as unknown as Keyboard;
const tip = () => document.querySelector<HTMLElement>('[data-testid="phone-keyboard-tip"]');

async function install() {
  vi.resetModules();
  const { installPhoneKeyboardTip, PHONE_KEYBOARD_TIP } = await import('./phone-keyboard-tip');
  installPhoneKeyboardTip();
  return { installPhoneKeyboardTip, PHONE_KEYBOARD_TIP };
}

function show(height: number) {
  Object.assign(keyboard(), { visible: height > 0, boundingRect: new DOMRect(0, 0, 375, height) });
  keyboard().dispatchEvent(new Event('geometrychange'));
}

/** A keyboard key in the page, with or without a corner mark. */
function keycap(marked: boolean): HTMLElement {
  const board = document.createElement('div');
  board.className = 'ML__keyboard';
  board.innerHTML = `<div class="MLK__row"><div>=${marked ? '<span class="rz-more">≠</span>' : ''}</div></div>`;
  document.body.append(board);
  return board.querySelector<HTMLElement>('.MLK__row > div')!;
}

const pointer = (type: string, target: Element) => target.dispatchEvent(new MouseEvent(type, { bubbles: true }));

describe('the phone keyboard\'s first-time tip', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    window.localStorage.clear();
    document.body.replaceChildren();
    Object.assign(keyboard(), { visible: false, boundingRect: new DOMRect(0, 0, 0, 0) });
  });
  afterEach(() => { vi.useRealTimers(); });

  it('shows just above the keyboard while it is open', async () => {
    const { PHONE_KEYBOARD_TIP } = await install();
    expect(tip()?.hidden).toBe(true);
    show(282);
    expect(tip()?.hidden).toBe(false);
    expect(tip()?.textContent).toBe(PHONE_KEYBOARD_TIP);
    expect(tip()?.style.getPropertyValue('--rz-keyboard-height')).toBe('282px');
    show(0);
    expect(tip()?.hidden).toBe(true);
  });

  it('stays through taps and through a hold on a key that hides nothing', async () => {
    await install();
    show(282);
    const marked = keycap(true);
    pointer('pointerdown', marked);
    pointer('pointerup', marked);
    const plain = keycap(false);
    pointer('pointerdown', plain);
    document.body.insertAdjacentHTML('beforeend', '<div class="MLK__variant-panel"></div>');
    vi.advanceTimersByTime(1000);
    pointer('pointerup', plain);
    expect(tip()).not.toBeNull();
    expect(window.localStorage.getItem('rezanova.phone-keyboard-tip.v1')).toBeNull();
  });

  it('goes for good once a long press opens the hidden keys', async () => {
    await install();
    show(282);
    const marked = keycap(true);
    pointer('pointerdown', marked);
    vi.advanceTimersByTime(300);
    expect(tip()).not.toBeNull();
    document.body.insertAdjacentHTML('beforeend', '<div class="MLK__variant-panel"></div>');
    vi.advanceTimersByTime(200);
    expect(tip()).toBeNull();
    expect(window.localStorage.getItem('rezanova.phone-keyboard-tip.v1')).toBe('seen');

    // The next visit installs nothing.
    await install();
    show(282);
    expect(tip()).toBeNull();
  });
});
