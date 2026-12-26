// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Tips } from './Tips';

const over = (element: Element, { pointerType = 'mouse', ...init }: { pointerType?: string; buttons?: number } = {}) => { const event = new MouseEvent('pointerover', { bubbles: true, ...init }); Object.assign(event, { pointerType }); fireEvent(element, event); };
const wait = (ms: number) => act(() => { vi.advanceTimersByTime(ms); });

describe('the app’s tips', () => {
  beforeEach(() => { vi.useFakeTimers(); render(<><button title="Solve it">Solve</button><button title="Next one">Next</button><button aria-expanded="true" title="Is open">Menu</button><Tips /></>); });
  afterEach(() => vi.useRealTimers());

  it('shows a control’s tip once the mouse rests on it, and the browser shows none', () => {
    const solve = screen.getByRole('button', { name: 'Solve' }); over(solve); wait(300); expect(screen.queryByRole('tooltip')).toBeNull(); wait(200);
    expect(screen.getByRole('tooltip')).toHaveTextContent('Solve it'); expect(solve).toHaveAttribute('title', '');
    fireEvent.pointerDown(solve); expect(screen.queryByRole('tooltip')).toBeNull(); expect(solve).toHaveAttribute('title', 'Solve it');
  });

  it('shows the next one at once, and follows a tip that changes', async () => {
    const next = screen.getByRole('button', { name: 'Next' }); over(screen.getByRole('button', { name: 'Solve' })); wait(500); over(next); wait(0); expect(screen.getByRole('tooltip')).toHaveTextContent('Next one');
    await act(async () => { next.title = 'Another'; await Promise.resolve(); }); expect(screen.getByRole('tooltip')).toHaveTextContent('Another'); expect(next).toHaveAttribute('title', '');
    fireEvent.keyDown(next, { key: 'a' }); expect(next).toHaveAttribute('title', 'Another');
  });

  it('ends when the control takes its tip away, and does not put it back', async () => {
    const solve = screen.getByRole('button', { name: 'Solve' }); over(solve); wait(500); expect(screen.getByRole('tooltip')).toBeVisible();
    await act(async () => { solve.removeAttribute('title'); await Promise.resolve(); }); expect(screen.queryByRole('tooltip')).toBeNull();
    fireEvent.keyDown(solve, { key: 'a' }); expect(solve).not.toHaveAttribute('title');
    const next = screen.getByRole('button', { name: 'Next' }); over(next); wait(500); next.removeAttribute('title'); fireEvent.keyDown(next, { key: 'a' }); expect(next).not.toHaveAttribute('title');
  });

  it('says nothing about a button that comes under a mouse that has not moved since its press', () => {
    const next = screen.getByRole('button', { name: 'Next' }); const at = (type: string, clientX: number) => { const event = new MouseEvent(type, { bubbles: true, clientX, clientY: 9 }); Object.assign(event, { pointerType: 'mouse' }); fireEvent(next, event); };
    at('pointerdown', 50); at('pointerover', 50); wait(900); expect(screen.queryByRole('tooltip')).toBeNull();
    at('pointerover', 51); wait(900); expect(screen.getByRole('tooltip')).toHaveTextContent('Next one');
  });

  it('shows none for a finger, for a pressed button or for a control whose menu is open', () => {
    over(screen.getByRole('button', { name: 'Solve' }), { pointerType: 'touch' }); wait(900); expect(screen.queryByRole('tooltip')).toBeNull();
    over(screen.getByRole('button', { name: 'Solve' }), { buttons: 1 }); wait(900); expect(screen.queryByRole('tooltip')).toBeNull();
    over(screen.getByRole('button', { name: 'Menu' })); wait(900); expect(screen.queryByRole('tooltip')).toBeNull();
  });
});
