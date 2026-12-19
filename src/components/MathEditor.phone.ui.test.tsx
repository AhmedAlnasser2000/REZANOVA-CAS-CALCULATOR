// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { PHONE_MEDIA_QUERY } from '../lib/device/phone';
import { MathEditor } from './MathEditor';

// OFFLINE1 decisions 21–25: what MathEditor does differently on a phone.
type Keyboard = { layouts: readonly unknown[]; show: () => void; hide: () => void; visible: boolean; boundingRect: DOMRect };
const keyboard = () => window.mathVirtualKeyboard as unknown as Keyboard;
const originalMatchMedia = window.matchMedia;

function setPhone(phone: boolean) {
  window.matchMedia = ((query: string) => ({
    matches: phone && query === PHONE_MEDIA_QUERY, media: query, onchange: null, addListener: vi.fn(), removeListener: vi.fn(),
    addEventListener: vi.fn(), removeEventListener: vi.fn(), dispatchEvent: vi.fn(),
  })) as unknown as typeof window.matchMedia;
}

const lineBreak = () => Object.assign(new Event('beforeinput', { bubbles: true, cancelable: true }), { inputType: 'insertLineBreak' });
const labels = () => keyboard().layouts.map((layout) => (layout as { label?: string }).label);

describe('MathEditor on a phone', () => {
  beforeEach(() => {
    Object.assign(keyboard(), { hide: vi.fn(), visible: false, boundingRect: new DOMRect(0, 0, 0, 0), layouts: [] });
    window.localStorage.clear();
  });
  afterEach(() => { window.matchMedia = originalMatchMedia; });

  it("submits on the on-screen keyboard's Enter and closes the keyboard", () => {
    setPhone(true);
    const onSubmit = vi.fn();
    render(<MathEditor value="x=1" onChange={() => {}} onSubmit={onSubmit} dataTestId="field" />);
    fireEvent(screen.getByTestId('field'), lineBreak());
    expect(onSubmit).toHaveBeenCalledTimes(1);
    expect(keyboard().hide).toHaveBeenCalledTimes(1);
  });

  it('submits once when a real Enter key raises both events', () => {
    setPhone(true);
    const onSubmit = vi.fn();
    render(<MathEditor value="x=1" onChange={() => {}} onSubmit={onSubmit} dataTestId="field" />);
    const field = screen.getByTestId('field');
    fireEvent(field, lineBreak());
    fireEvent.keyDown(field, { key: 'Enter' });
    expect(onSubmit).toHaveBeenCalledTimes(1);
  });

  it('leaves the desktop as it was: only the Enter key submits, and the keyboard is not touched', () => {
    setPhone(false);
    const onSubmit = vi.fn();
    render(<MathEditor value="x=1" onChange={() => {}} onSubmit={onSubmit} dataTestId="field" />);
    const field = screen.getByTestId('field');
    fireEvent(field, lineBreak());
    expect(onSubmit).not.toHaveBeenCalled();
    expect(keyboard().hide).not.toHaveBeenCalled();
    fireEvent.keyDown(field, { key: 'Enter' });
    expect(onSubmit).toHaveBeenCalledTimes(1);
  });

  it('gives every field the phone pages on focus, with its own extras, and none on a desktop', () => {
    setPhone(true);
    const { unmount } = render(<MathEditor value="" onChange={() => {}} dataTestId="field" phoneExtras={['inverse-trig']} />);
    fireEvent.focus(screen.getByTestId('field'));
    expect(labels()).toEqual(['123', 'f(x)', 'abc']);
    const functions = (keyboard().layouts[1] as { layers: { rows: { label?: string; variants?: unknown[] }[][] }[] }).layers[0]!.rows.flat();
    expect(functions.find((key) => key.label?.startsWith('sin'))?.variants).toHaveLength(1);
    // The first-time tip is installed with the phone pages.
    expect(document.querySelector('[data-testid="phone-keyboard-tip"]')).not.toBeNull();
    unmount();

    setPhone(false);
    Object.assign(keyboard(), { layouts: [] });
    render(<MathEditor value="" onChange={() => {}} dataTestId="desktop-field" />);
    fireEvent.focus(screen.getByTestId('desktop-field'));
    expect(keyboard().layouts).toEqual([]);
  });

  // PHONE-KEYBOARD-FIX: setting the pages makes MathLive build its keyboard again, so they are set only when they change.
  it('sets the keyboard pages once, not again on every focus', () => {
    setPhone(true);
    const board = keyboard();
    let stored: readonly unknown[] = [];
    let sets = 0;
    // MathLive keeps its own frozen copy of the list, with the same items.
    Object.defineProperty(board, 'layouts', { configurable: true, get: () => stored, set: (next: readonly unknown[]) => { sets += 1; stored = Object.freeze([...next]); } });
    try {
      render(<MathEditor value="" onChange={() => {}} dataTestId="field" />);
      const field = screen.getByTestId('field');
      fireEvent.focus(field);
      fireEvent.blur(field);
      fireEvent.focus(field);
      expect(sets).toBe(1);
      expect(labels()).toEqual(['123', 'f(x)', 'abc']);
    } finally {
      Object.defineProperty(board, 'layouts', { configurable: true, writable: true, value: [] });
    }
  });

  it('opens the keyboard when the field is touched, on a phone only', () => {
    const show = vi.fn(() => { keyboard().visible = true; });
    Object.assign(keyboard(), { show });
    setPhone(false);
    const { unmount } = render(<MathEditor value="" onChange={() => {}} dataTestId="field" />);
    fireEvent.pointerDown(screen.getByTestId('field'));
    fireEvent.pointerUp(screen.getByTestId('field'));
    expect(show).not.toHaveBeenCalled();
    unmount();

    setPhone(true);
    render(<MathEditor value="" onChange={() => {}} dataTestId="field" />);
    fireEvent.pointerDown(screen.getByTestId('field'));
    fireEvent.pointerUp(screen.getByTestId('field'));
    expect(show).toHaveBeenCalledTimes(1);
  });
});
