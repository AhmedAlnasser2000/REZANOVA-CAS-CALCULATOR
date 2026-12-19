// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { hidePhoneEditBar, showPhoneEditBar } from './phone-edit-bar';

// OFFLINE1 decision 30 (user, 2026-12-19): after a long press a small bar above the field offers Cut, Copy, Paste and
// Select all; with nothing selected it offers Paste and Select all.
type Field = HTMLElement & { selectionIsCollapsed: boolean; value: string; readOnly: boolean; executeCommand: ReturnType<typeof vi.fn> };
const bar = () => document.querySelector<HTMLElement>('[data-testid="phone-edit-bar"]');
const labels = () => [...(bar()?.querySelectorAll('button') ?? [])].filter((button) => !button.hidden).map((button) => button.textContent);
const press = (label: string) => [...bar()!.querySelectorAll('button')].find((button) => button.textContent === label)!.click();

function setUp(over: Partial<Pick<Field, 'selectionIsCollapsed' | 'value' | 'readOnly'>> = {}) {
  const field = document.createElement('math-field') as unknown as Field;
  Object.assign(field, { selectionIsCollapsed: false, value: 'x^2+1', readOnly: false, ...over });
  field.executeCommand = vi.fn();
  field.focus = vi.fn();
  field.getBoundingClientRect = () => new DOMRect(20, 200, 300, 60);
  document.body.append(field);
  return field;
}

describe('the phone edit bar', () => {
  beforeEach(() => { document.body.replaceChildren(); });
  afterEach(() => { hidePhoneEditBar(); });

  it('offers Cut, Copy, Paste and Select all for a selection, just above the field', () => {
    const field = setUp();
    showPhoneEditBar(field, 170);
    expect(bar()!.hidden).toBe(false);
    expect(labels()).toEqual(['Cut', 'Copy', 'Paste', 'Select all']);
    expect(bar()!.getAttribute('role')).toBe('toolbar');
    // jsdom gives the bar no size, so its bottom edge is its top: 8 px above the field's top (200).
    expect(bar()!.style.top).toBe('192px');
  });

  it('offers Paste and Select all when nothing is selected, and only Paste in an empty field', () => {
    showPhoneEditBar(setUp({ selectionIsCollapsed: true }), 170);
    expect(labels()).toEqual(['Paste', 'Select all']);
    showPhoneEditBar(setUp({ selectionIsCollapsed: true, value: '' }), 170);
    expect(labels()).toEqual(['Paste']);
  });

  it('offers a field that cannot be changed only Copy and Select all, and stays away when it has nothing to offer', () => {
    showPhoneEditBar(setUp({ readOnly: true }), 170);
    expect(labels()).toEqual(['Copy', 'Select all']);
    showPhoneEditBar(setUp({ readOnly: true, selectionIsCollapsed: true, value: '' }), 170);
    expect(bar()!.hidden).toBe(true);
  });

  it('focuses the field, runs MathLive\'s command and goes away', () => {
    const field = setUp();
    showPhoneEditBar(field, 170);
    press('Copy');
    expect(field.focus).toHaveBeenCalledTimes(1);
    expect(field.executeCommand).toHaveBeenCalledWith('copyToClipboard');
    expect(bar()!.hidden).toBe(true);
    showPhoneEditBar(field, 170);
    press('Cut');
    expect(field.executeCommand).toHaveBeenLastCalledWith('cutToClipboard');
    showPhoneEditBar(field, 170);
    press('Paste');
    expect(field.executeCommand).toHaveBeenLastCalledWith('pasteFromClipboard');
  });

  it('pastes the field\'s own way when the field has one', () => {
    const field = setUp();
    const paste = vi.fn();
    showPhoneEditBar(field, 170, { paste });
    press('Paste');
    expect(field.focus).toHaveBeenCalledTimes(1);
    expect(paste).toHaveBeenCalledTimes(1);
    expect(field.executeCommand).not.toHaveBeenCalled();
    expect(bar()!.hidden).toBe(true);
  });

  it('stays after Select all, now offering what a selection offers', () => {
    const field = setUp({ selectionIsCollapsed: true });
    field.executeCommand = vi.fn(() => { field.selectionIsCollapsed = false; });
    showPhoneEditBar(field, 170);
    press('Select all');
    expect(field.executeCommand).toHaveBeenCalledWith('selectAll');
    expect(bar()!.hidden).toBe(false);
    expect(labels()).toEqual(['Cut', 'Copy', 'Paste', 'Select all']);
  });

  it('goes away on a touch anywhere else, and not on a touch of the bar itself', () => {
    showPhoneEditBar(setUp(), 170);
    bar()!.querySelector('button')!.dispatchEvent(new Event('pointerdown', { bubbles: true }));
    expect(bar()!.hidden).toBe(false);
    document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }));
    expect(bar()!.hidden).toBe(true);
  });

  it('sits below the field when there is no room above it', () => {
    const field = setUp();
    field.getBoundingClientRect = () => new DOMRect(20, 4, 300, 60);
    showPhoneEditBar(field, 170);
    expect(bar()!.style.top).toBe('72px');
  });
});
