// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { PHONE_MEDIA_QUERY } from '../../lib/device/phone';
import { SIDEWAYS_MEDIA_QUERY } from '../../lib/device/phone-layout';
import { COMPUTING_PAGE_TAB_ACTION_POLICY } from '../runtime/workspace-surfaces';
import { WorkspaceTabs, type WorkspaceTabItem } from './WorkspaceTabs';

const original = window.matchMedia;
const hold = (layout: 'upright' | 'sideways') => {
  window.matchMedia = ((query: string) => ({ matches: query === PHONE_MEDIA_QUERY || (layout === 'sideways' && query === SIDEWAYS_MEDIA_QUERY), media: query, addEventListener: vi.fn(), removeEventListener: vi.fn() })) as unknown as typeof window.matchMedia;
};
const tab = (id: string, title: string, isActive = false): WorkspaceTabItem => ({ activeJobCount: 0, actionPolicy: COMPUTING_PAGE_TAB_ACTION_POLICY, id, isActive, surfaceKind: 'page', title, workspaceKind: 'graphing' });

function show() {
  const handlers = { onCloseOtherTabs: vi.fn(), onCloseTab: vi.fn(), onCreateBlankTab: vi.fn(), onCreateGraphPageTab: vi.fn(), onCreateNotebookPageTab: vi.fn(), onFocusTab: vi.fn(), onOpenAppPageTab: vi.fn(), onOpenNewIntegration: vi.fn(), onRenameTab: vi.fn(), onStopJobsInTab: vi.fn() };
  const bar = (inFront: 'a' | 'b') => <WorkspaceTabs formulasOf={(id) => (id === 'a' ? ['y=x^2'] : [])} tabs={[tab('a', 'Graphing', inFront === 'a'), tab('b', 'Graphing 2', inFront === 'b')]} {...handlers} />;
  const { rerender } = render(bar('b')); return { ...handlers, open: (id: 'a' | 'b') => rerender(bar(id)) };
}
const page = document.documentElement;

describe('a phone’s title bar', () => {
  beforeEach(() => { vi.useFakeTimers(); hold('upright'); });
  afterEach(() => { vi.useRealTimers(); window.matchMedia = original; delete page.dataset.sheet; });

  it('names the open tab in place of the strip, and lists all tabs on a tap', () => {
    const { onCloseTab, onFocusTab } = show();
    expect(screen.queryByTestId('workspace-tab')).toBeNull(); fireEvent.click(screen.getByTestId('phone-bar-title'), { detail: 1 });
    const list = screen.getByTestId('phone-tab-list'); expect(within(list).getByRole('menuitemradio', { checked: true })).toHaveTextContent('Graphing 2');
    fireEvent.click(within(list).getByRole('menuitem', { name: 'Close Graphing' })); expect(onCloseTab).toHaveBeenCalledWith('a'); expect(list).toBeInTheDocument();
    fireEvent.click(within(list).getAllByRole('menuitemradio')[0]!); expect(onFocusTab).toHaveBeenCalledWith('a'); expect(screen.queryByTestId('phone-tab-list')).toBeNull();
  });

  it('changes the open tab’s name in the bar', () => {
    const { onRenameTab } = show(); fireEvent.click(screen.getByTestId('phone-bar-title')); fireEvent.click(screen.getByRole('menuitem', { name: 'Rename Graphing 2' }));
    const field = within(screen.getByTestId('phone-bar')).getByRole('textbox'); fireEvent.change(field, { target: { value: 'Waves' } }); fireEvent.submit(field.closest('form')!);
    expect(onRenameTab).toHaveBeenCalledWith('b', 'Waves');
  });

  it('ends the change of a name when another tab comes to the front', () => {
    const { onRenameTab, open } = show(); fireEvent.click(screen.getByTestId('phone-bar-title')); fireEvent.click(screen.getByRole('menuitem', { name: 'Rename Graphing 2' }));
    fireEvent.change(screen.getByRole('textbox'), { target: { value: 'Waves' } }); open('a');
    expect(screen.queryByRole('textbox')).toBeNull(); expect(screen.getByTestId('phone-bar-title')).toHaveTextContent('Graphing'); open('b'); expect(screen.queryByRole('textbox')).toBeNull(); expect(onRenameTab).not.toHaveBeenCalled();
  });

  it('comes up from the bottom, and the tap that closes it reaches nothing behind it', () => {
    show(); fireEvent.click(screen.getByTestId('phone-bar-title')); expect(screen.getByTestId('phone-tab-list')).toHaveClass('is-sheet'); expect(page.dataset.sheet).toBe('open');
    fireEvent.pointerDown(document.body); expect(screen.queryByTestId('phone-tab-list')).toBeNull(); expect(page.dataset.sheet).toBe('open');
    fireEvent.pointerUp(document.body); expect(page.dataset.sheet).toBe('open'); act(() => { vi.advanceTimersByTime(40); }); expect(page.dataset.sheet).toBeUndefined();
  });

  it('wakes the page at once when Escape closes the menu, and is no sheet on the phone’s side', () => {
    show(); fireEvent.click(screen.getByTestId('phone-bar-title')); fireEvent.keyDown(document.body, { key: 'Escape' }); expect(screen.queryByTestId('phone-tab-list')).toBeNull(); expect(page.dataset.sheet).toBeUndefined();
    hold('sideways'); fireEvent.click(screen.getByTestId('phone-bar-title')); expect(screen.getByTestId('phone-tab-list')).not.toHaveClass('is-sheet'); expect(page.dataset.sheet).toBeUndefined();
  });
});
