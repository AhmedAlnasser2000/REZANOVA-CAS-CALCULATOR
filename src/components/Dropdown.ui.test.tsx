// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { choose } from '../test-utils/choose';
import { Dropdown } from './Dropdown';

const SIZES = [{ value: 'a4', label: 'A4' }, { value: 'a5', label: 'A5' }, { value: 'legal', label: 'Legal' }, { value: 'letter', label: 'Letter' }] as const;
function sizes(first: (typeof SIZES)[number]['value'] = 'a4', onKeyDown?: () => void) {
  const onChange = vi.fn();
  function Held() { const [value, setValue] = useState(first); return <div onKeyDown={onKeyDown}><Dropdown aria-label="Paper size" onChange={(next) => { onChange(next); setValue(next); }} options={SIZES} value={value} /></div>; }
  render(<Held />); return { onChange, box: screen.getByRole('combobox', { name: 'Paper size' }) };
}
const at = (box: HTMLElement) => document.getElementById(box.getAttribute('aria-activedescendant') ?? '')?.textContent;

describe('the app’s dropdown', () => {
  it('shows the choice, opens its list on a press and takes an entry', () => {
    const { box, onChange } = sizes(); expect(box).toHaveTextContent('A4'); expect(box).toHaveAttribute('aria-expanded', 'false'); expect(screen.queryByRole('listbox')).toBeNull();
    fireEvent.click(box); expect(screen.getByRole('listbox', { name: 'Paper size' })).toHaveAttribute('id', box.getAttribute('aria-controls')); expect(screen.getByRole('option', { selected: true })).toHaveTextContent('A4');
    fireEvent.click(box); expect(screen.queryByRole('listbox')).toBeNull();
    choose(box, 'letter'); expect(onChange).toHaveBeenCalledExactlyOnceWith('letter'); expect(box).toHaveTextContent('Letter'); expect(box).toHaveAttribute('value', 'letter'); expect(screen.queryByRole('listbox')).toBeNull();
    choose(box, 'letter'); expect(onChange).toHaveBeenCalledTimes(1);
  });

  it('works with the keyboard as the browser’s own does, and keeps its keys from the page', () => {
    const page = vi.fn(); const { box, onChange } = sizes('a5', page); const key = (name: string) => fireEvent.keyDown(box, { key: name });
    key('ArrowDown'); expect(at(box)).toBe('A5'); key('ArrowDown'); expect(at(box)).toBe('Legal'); key('End'); key('ArrowDown'); expect(at(box)).toBe('Letter'); key('Home'); key('ArrowUp'); expect(at(box)).toBe('A4');
    key('Escape'); expect(screen.queryByRole('listbox')).toBeNull(); expect(onChange).not.toHaveBeenCalled(); expect(box).toHaveTextContent('A5');
    page.mockClear(); key(' '); key('ArrowDown'); key('Enter'); expect(onChange).toHaveBeenLastCalledWith('legal'); key('ArrowDown'); key('End'); key('Tab'); expect(onChange).toHaveBeenLastCalledWith('letter');
    expect(page.mock.calls.length).toBeLessThanOrEqual(1); // Tab goes on, so the focus moves.
    fireEvent.keyDown(box, { key: 'z', ctrlKey: true }); expect(screen.queryByRole('listbox')).toBeNull();
  });

  it('finds an entry by its first letters', () => {
    const { box } = sizes(); const type = (letters: string) => { for (const key of letters) fireEvent.keyDown(box, { key }); };
    type('le'); expect(at(box)).toBe('Legal'); type('t'); expect(at(box)).toBe('Letter');
  });

  it('closes on a press outside', () => { const { box } = sizes(); fireEvent.click(box); fireEvent.pointerDown(document.body); expect(screen.queryByRole('listbox')).toBeNull(); });
});
