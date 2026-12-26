// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useRef, type KeyboardEvent, type PointerEvent, type ReactNode } from 'react';

/** Where a sheet rests: its top line and one row, half open, or over the whole graph. */
export type GraphSheetRest = 'low' | 'half' | 'full';

const RESTS: readonly GraphSheetRest[] = ['low', 'half', 'full'];
const SAID: Record<GraphSheetRest, string> = { low: 'one row', half: 'half open', full: 'fully open' };
/** A finger that moved less than this has tapped. */
const TAP_PX = 6;
/** A flick goes on for this long: its speed takes the sheet on to the next rest. */
const FLICK_MS = 140;

const sheetOf = (inside: Element) => inside.closest<HTMLElement>('.graph-sheet');
/** The page keeps the sheet's room as it is now, whatever the sheet itself does next. */
function holdRoom(sheet: HTMLElement) {
  if (sheet.dataset.rest !== 'full') sheet.parentElement?.style.setProperty('--graph-sheet-room', `${sheet.getBoundingClientRect().height}px`);
}
/** The heights of the three rests now, measured with the sheet put there for a moment. */
function restHeights(sheet: HTMLElement) {
  const was = sheet.dataset.rest;
  const found = RESTS.map((one) => { sheet.dataset.rest = one; return sheet.getBoundingClientRect().height; });
  sheet.dataset.rest = was; return found;
}

/** The sheet has its height from the stylesheet again. */
function letGo(sheet: HTMLElement) { delete sheet.dataset.dragging; sheet.style.height = ''; }

/**
 * The top line of a sheet at the bottom of the graph's page on a small screen (APP-FRAME1, F4). At rest the sheet
 * stands under the graph and takes its height from the page. While a finger drags the line, the sheet moves over the
 * graph, whose size stays, so nothing is computed again until the finger leaves. Fully open it lies over the graph.
 */
export function GraphSheetTop({ children, end, label, onRest, rest }: {
  children?: ReactNode;
  /** What stands beside the line and is not dragged. */
  end?: ReactNode;
  label: string;
  onRest: (rest: GraphSheetRest) => void;
  rest: GraphSheetRest;
}) {
  const drag = useRef<{ from: number; height: number; at: number; when: number; speed: number; moved: boolean; sheet: HTMLElement } | null>(null);
  // Turned while a finger drags it, the phone has no sheets any more and the finger's end never comes here.
  useEffect(() => () => { if (drag.current) letGo(drag.current.sheet); }, []);
  const go = (inside: Element, next: GraphSheetRest) => { const sheet = sheetOf(inside); if (sheet) holdRoom(sheet); onRest(next); };
  const tap = (inside: Element) => go(inside, rest === 'half' ? 'low' : 'half');

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const step = event.key === 'ArrowUp' ? 1 : event.key === 'ArrowDown' ? -1 : 0; if (step === 0) return;
    event.preventDefault(); go(event.currentTarget, RESTS[Math.max(0, Math.min(2, RESTS.indexOf(rest) + step))]!);
  };
  const onPointerDown = (event: PointerEvent<HTMLElement>) => {
    const sheet = sheetOf(event.currentTarget); if (!sheet || event.button !== 0) return;
    event.currentTarget.setPointerCapture?.(event.pointerId);
    drag.current = { from: event.clientY, height: sheet.getBoundingClientRect().height, at: event.clientY, when: event.timeStamp, speed: 0, moved: false, sheet };
  };
  const onPointerMove = (event: PointerEvent<HTMLElement>) => {
    const now = drag.current; const sheet = sheetOf(event.currentTarget); if (!now || !sheet) return;
    if (!now.moved && Math.abs(event.clientY - now.from) < TAP_PX) return;
    if (!now.moved) { now.moved = true; holdRoom(sheet); sheet.dataset.dragging = 'true'; }
    const time = event.timeStamp - now.when;
    if (time > 0) { now.speed = 0.6 * ((now.at - event.clientY) / time) + 0.4 * now.speed; now.at = event.clientY; now.when = event.timeStamp; }
    sheet.style.height = `${Math.max(60, now.height + now.from - event.clientY)}px`;
  };
  const onPointerEnd = (event: PointerEvent<HTMLElement>) => {
    const now = drag.current; const sheet = sheetOf(event.currentTarget); drag.current = null;
    if (!now || !sheet) return;
    if (!now.moved) { if (event.type === 'pointerup') tap(event.currentTarget); return; }
    const ends = sheet.getBoundingClientRect().height + (event.type === 'pointercancel' ? 0 : now.speed * FLICK_MS);
    letGo(sheet); const found = restHeights(sheet);
    onRest(RESTS[found.reduce((best, height, index) => (Math.abs(height - ends) < Math.abs(found[best]! - ends) ? index : best), 0)]!);
  };

  return <div className="graph-sheet-top">
    <button aria-expanded={rest !== 'low'} aria-label={`${label}, ${SAID[rest]}`} className="graph-sheet-handle" data-testid="graph-sheet-handle"
      onClick={(event) => { if (event.detail === 0) tap(event.currentTarget); }} onKeyDown={onKeyDown} onPointerCancel={onPointerEnd} onPointerDown={onPointerDown}
      onPointerMove={onPointerMove} onPointerUp={onPointerEnd} type="button"><i aria-hidden="true" /><span>{children}</span></button>
    {end}
  </div>;
}
