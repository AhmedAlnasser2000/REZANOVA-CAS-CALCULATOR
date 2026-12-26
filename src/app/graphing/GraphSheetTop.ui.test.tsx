// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useState } from 'react';
import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { GraphSheetTop, type GraphSheetRest } from './GraphSheetTop';

const HEIGHTS = { low: 88, half: 200, full: 700 };
function Sheet({ sideways = false }: { sideways?: boolean }) {
  const [rest, setRest] = useState<GraphSheetRest>('half');
  return <main><section className="graph-sheet" data-rest={rest} data-testid="sheet" ref={(sheet) => {
    // The stylesheet's heights: a height being dragged wins over the rest's own.
    if (sheet) sheet.getBoundingClientRect = () => ({ height: Number.parseFloat(sheet.style.height) || HEIGHTS[sheet.dataset.rest as GraphSheetRest] }) as DOMRect;
  }}>{sideways ? null : <GraphSheetTop label="Expression list" onRest={setRest} rest={rest}>Ready</GraphSheetTop>}</section></main>;
}
const line = () => screen.getByTestId('graph-sheet-handle'); const sheet = () => screen.getByTestId('sheet');
const point = (type: string, clientY: number, at: number) => { const event = new MouseEvent(type, { bubbles: true, button: 0, clientY }); Object.defineProperty(event, 'timeStamp', { value: at + 1 }); fireEvent(line(), event); };
/** A drag that stands still at its end, or a flick that does not. */
const drag = (from: number, to: number, still = true) => { point('pointerdown', from, 0); point('pointermove', (from + to) / 2, 400); point('pointermove', to, still ? 800 : 420); if (still) for (let time = 1000; time < 2000; time += 100) point('pointermove', to, time); };

describe('the top line of a graph sheet', () => {
  let turn: () => void;
  beforeEach(() => { const { rerender } = render(<Sheet />); turn = () => rerender(<Sheet sideways />); });

  it('goes between one row and half open on a tap, also from the keyboard', () => {
    point('pointerdown', 500, 0); point('pointermove', 503, 20); point('pointerup', 503, 30); expect(sheet().dataset.rest).toBe('low'); expect(line()).toHaveAccessibleName('Expression list, one row');
    fireEvent.click(line(), { detail: 1 }); expect(sheet().dataset.rest).toBe('low');
    fireEvent.click(line(), { detail: 0 }); expect(sheet().dataset.rest).toBe('half');
    fireEvent.keyDown(line(), { key: 'ArrowUp' }); fireEvent.keyDown(line(), { key: 'ArrowUp' }); expect(sheet().dataset.rest).toBe('full'); expect(line()).toHaveAttribute('aria-expanded', 'true');
    fireEvent.keyDown(line(), { key: 'ArrowDown' }); expect(sheet().dataset.rest).toBe('half');
  });

  it('keeps the page’s room while it is dragged, and rests at the nearest place', () => {
    drag(500, 200); expect(sheet().style.height).toBe('500px'); expect(sheet().dataset.dragging).toBe('true'); expect(sheet().parentElement!.style.getPropertyValue('--graph-sheet-room')).toBe('200px');
    point('pointerup', 200, 2100); expect(sheet().dataset.rest).toBe('full'); expect(sheet().style.height).toBe(''); expect(sheet().dataset.dragging).toBeUndefined();
    drag(100, 300); point('pointerup', 300, 2100); expect(sheet().dataset.rest).toBe('full');
    drag(100, 720); point('pointerup', 720, 2100); expect(sheet().dataset.rest).toBe('low');
  });

  it('leaves the list its own height when the phone is turned during a drag', () => {
    drag(500, 400); expect(sheet().style.height).toBe('300px'); turn(); expect(sheet().style.height).toBe(''); expect(sheet().dataset.dragging).toBeUndefined();
  });

  it('goes on to the next place after a flick, and not when the browser takes the finger away', () => {
    drag(500, 380, false); point('pointerup', 380, 421); expect(sheet().dataset.rest).toBe('full');
    fireEvent.keyDown(line(), { key: 'ArrowDown' }); point('pointerdown', 500, 0); point('pointermove', 490, 20); point('pointercancel', 490, 30); expect(sheet().dataset.rest).toBe('half');
    point('pointerdown', 500, 0); point('pointercancel', 500, 30); expect(sheet().dataset.rest).toBe('half');
  });
});
