// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { PHONE_MEDIA_QUERY } from '../device/phone';
import { showTypedRow, watchKeyboardRoom } from './keyboard-room';

const { matchMedia, mathVirtualKeyboard } = window; const root = document.documentElement;
let board: EventTarget & { visible: boolean; boundingRect: { height: number } };
beforeEach(() => {
  window.matchMedia = ((query: string) => ({ matches: query === PHONE_MEDIA_QUERY })) as unknown as typeof window.matchMedia;
  board = Object.assign(new EventTarget(), { visible: false, boundingRect: { height: 0 } }); window.mathVirtualKeyboard = undefined as never;
});
afterEach(() => { window.matchMedia = matchMedia; window.mathVirtualKeyboard = mathVirtualKeyboard; document.body.replaceChildren(); });
const set = (visible: boolean, height: number) => { Object.assign(board, { visible, boundingRect: { height } }); board.dispatchEvent(new Event('geometrychange')); };

it('tells the page the keyboard’s height, also when MathLive comes after the page', () => {
  const stop = watchKeyboardRoom(); expect(root.dataset.keyboard).toBeUndefined();
  window.mathVirtualKeyboard = board as never; document.dispatchEvent(new Event('focusin')); set(true, 281.6);
  expect(root.dataset.keyboard).toBe('open'); expect(root.style.getPropertyValue('--keyboard-height')).toBe('282px');
  set(false, 281.6); expect(root.dataset.keyboard).toBeUndefined(); expect(root.style.getPropertyValue('--keyboard-height')).toBe('0px');
  set(true, 200); stop(); expect(root.dataset.keyboard).toBeUndefined(); expect(root.style.getPropertyValue('--keyboard-height')).toBe('');
  set(true, 200); expect(root.dataset.keyboard).toBeUndefined();
});

it('makes no room on a computer or a tablet, where the page is not a phone’s', () => {
  window.matchMedia = (() => ({ matches: false })) as unknown as typeof window.matchMedia; window.mathVirtualKeyboard = board as never;
  const stop = watchKeyboardRoom(); set(true, 282); expect(root.dataset.keyboard).toBeUndefined(); expect(root.style.getPropertyValue('--keyboard-height')).toBe('0px'); stop();
});

it('brings the whole row into view, only in a page that ends above the keys', () => {
  document.body.innerHTML = '<div><div class="graph-expression-row"><input></div></div>'; const row = document.querySelector('.graph-expression-row')!; row.scrollIntoView = vi.fn();
  showTypedRow(document.querySelector('input')); expect(row.scrollIntoView).not.toHaveBeenCalled();
  row.parentElement!.dataset.keyboardRoom = ''; showTypedRow(document.querySelector('input')); expect(row.scrollIntoView).toHaveBeenCalledWith({ block: 'nearest' });
});
