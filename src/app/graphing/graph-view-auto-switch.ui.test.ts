// @vitest-environment jsdom
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { buildVisibleGraphItem, replaceGraphDocumentItem } from './graph-document';
import { useGraphViewAutoSwitch } from './graph-view-auto-switch';
import { createGraphWorkspaceSessionState, type GraphWorkspaceSessionStateV7 } from './graph-workspace-session';

/** A graph whose first row is typed key by key, as the page does it. */
function typing(dimension: '2d' | '3d') {
  const first = createGraphWorkspaceSessionState('graph.auto', 'Graph'); const { surface } = first;
  let session: GraphWorkspaceSessionStateV7 = { ...first, surface: { ...surface, panes: { ...surface.panes, real: { ...surface.panes.real, dimension } } } };
  const modes: string[] = []; const commit = (next: GraphWorkspaceSessionStateV7) => { session = next; if (modes.at(-1) !== next.surface.viewPolicy.mode) modes.push(next.surface.viewPolicy.mode); };
  const { result, unmount } = renderHook(() => useGraphViewAutoSwitch({ commit, read: () => session }));
  const type = (latex: string, waitMs = 100) => act(() => {
    const previous = session.document.items.find((item) => item.itemId === 'a'); result.current.waitWithAutoView(session);
    commit({ ...session, document: replaceGraphDocumentItem(session.document, buildVisibleGraphItem({ itemId: 'a', sourceLatex: latex, sourceRevision: 1, index: 0,
      previous: previous?.kind === 'note' ? undefined : previous })) });
    vi.advanceTimersByTime(waitMs);
  });
  return { modes, type, result, unmount, wait: (ms: number) => act(() => { vi.advanceTimersByTime(ms); }) };
}
const SINE = ['z', 'z=', 'z=s', 'z=si', String.raw`z=\sin`, String.raw`z=\sin(x)`];

describe('the view while a formula is typed', () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });

  it.each(['2d', '3d'] as const)('stays where it is while a height z = f(x, y) is typed in %s', (dimension) => {
    const { modes, type, wait, result } = typing(dimension); SINE.forEach((latex) => type(latex)); wait(2_000);
    act(() => result.current.finishAutoView()); expect(modes).toEqual(['real']); expect(result.current.autoViewNotice).toBeNull();
  });

  it('stays in 3D however slow the keys are, and opens Complex when a map is finished', () => {
    const { modes, type, result } = typing('3d'); SINE.forEach((latex) => type(latex, 3_000)); type('z', 3_000); type('z^2', 3_000);
    expect(modes).toEqual(['real']); act(() => result.current.finishAutoView()); expect(modes).toEqual(['real', 'complex']); expect(result.current.autoViewNotice?.to).toBe('complex');
  });

  it('opens Complex in 2D once typing rests for half a second, and goes back the same way', () => {
    const { modes, type, wait } = typing('2d'); type('z', 0); type('z^2', 499); expect(modes).toEqual(['real']); wait(1); expect(modes).toEqual(['real', 'complex']);
    type('z^2=', 0); type('y=x', 499); expect(modes).toEqual(['real', 'complex']); wait(1); expect(modes).toEqual(['real', 'complex', 'real']);
  });

  it('leaves the view that a person chooses meanwhile, and a closed graph, alone', () => {
    const chosen = typing('2d'); chosen.type('z^2', 100); act(() => chosen.result.current.markManualView()); chosen.wait(2_000); expect(chosen.modes).toEqual(['real']);
    const closed = typing('2d'); closed.type('z^2', 100); closed.unmount(); closed.wait(2_000); expect(closed.modes).toEqual(['real']);
  });
});
