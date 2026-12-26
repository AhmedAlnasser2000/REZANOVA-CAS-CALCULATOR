// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ComponentProps } from 'react';
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import {
  afterEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import { WorkspaceTabs, type WorkspaceTabItem } from './WorkspaceTabs';
import {
  APP_PAGE_TAB_ACTION_POLICY,
  COMPUTING_PAGE_TAB_ACTION_POLICY,
} from '../runtime/workspace-surfaces';
import '../../styles/app/shell.css';

function tab(input: Partial<WorkspaceTabItem> & Pick<WorkspaceTabItem, 'id'>): WorkspaceTabItem {
  const { id, ...rest } = input;
  return {
    activeJobCount: 0,
    actionPolicy: COMPUTING_PAGE_TAB_ACTION_POLICY,
    id,
    isActive: false,
    surfaceKind: 'page',
    title: 'Sketch',
    workspaceKind: 'graphing',
    ...rest,
  };
}

function renderTabs(tabs: WorkspaceTabItem[], closed: Pick<ComponentProps<typeof WorkspaceTabs>, 'closedNote' | 'closedTabs'> = {}) {
  const handlers = {
    onCloseOtherTabs: vi.fn(),
    onCloseTab: vi.fn(),
    onCreateBlankTab: vi.fn(),
    onCreateGraphPageTab: vi.fn(),
    onCreateNotebookPageTab: vi.fn(),
    onFocusTab: vi.fn(),
    onOpenAppPageTab: vi.fn(),
    onOpenNewIntegration: vi.fn(),
    onRenameTab: vi.fn(),
    onStopJobsInTab: vi.fn(),
    onDismissClosedNote: vi.fn(),
    onReopenTab: vi.fn(),
    onUndoClose: vi.fn(),
  };

  render(<WorkspaceTabs tabs={tabs} {...closed} {...handlers} />);
  return handlers;
}

function openMenu(label: string) {
  const tabElement = screen.getByRole('tab', { name: new RegExp(label) }).closest('.workspace-tab');
  if (!tabElement) {
    throw new Error(`Missing tab element for ${label}`);
  }
  fireEvent.click(within(tabElement as HTMLElement).getByTestId('workspace-tab-menu-button'));
}

describe('WorkspaceTabs', () => {
  it('shows the open tabs, each with its workspace mark, and the two buttons', () => {
    renderTabs([
      tab({ id: 'workspace.graphing.1', isActive: true }),
      tab({ id: 'workspace.new-equation.2', title: 'Equation', workspaceKind: 'new-equation' }),
    ]);

    expect(screen.getByRole('tab', { name: 'Sketch' })).toHaveAttribute('aria-selected', 'true');
    expect(screen.getByRole('tab', { name: 'Equation' })).toHaveAttribute('aria-selected', 'false');
    expect(screen.getByRole('tablist', { name: 'Open workspaces' })).toBeInTheDocument();
    expect(screen.getByRole('tab', { name: 'Sketch' }).querySelector('.workspace-icon')).toHaveAttribute('data-kind', 'graphing');
    expect(screen.getByRole('tab', { name: 'Equation' }).querySelector('.workspace-icon')).toHaveAttribute('data-kind', 'new-equation');
    // Only the open tab carries its "…"; every tab can be closed.
    expect(screen.getByLabelText('Open actions for Sketch')).toBeInTheDocument();
    expect(screen.queryByLabelText('Open actions for Equation')).not.toBeInTheDocument();
    expect(screen.getByLabelText('Close Equation')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'New tab' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Open menu' })).toBeInTheDocument();
  });

  it('keeps a number apart from its name, so that the name shortens first', () => {
    renderTabs([tab({ id: 'workspace.graphing.1', isActive: true, title: 'Graphing 12' })]);
    const parts = screen.getByRole('tab', { name: 'Graphing 12' }).querySelectorAll('.workspace-tab-title > span');
    expect([...parts].map((part) => part.textContent)).toEqual(['Graphing', '12']);
  });

  it('lists the four workspaces under plus and opens each', () => {
    const handlers = renderTabs([tab({ id: 'workspace.graphing.1', isActive: true })]);
    const plus = screen.getByTestId('workspace-tab-add');
    fireEvent.click(plus);
    expect(plus).toHaveAttribute('aria-expanded', 'true');
    expect(screen.getAllByRole('menuitem').map((item) => item.textContent)).toEqual(['Equation', 'Graphing', 'Integration', 'Notebook']);
    fireEvent.click(plus);
    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
    for (const [name, handler] of [
      ['Equation', handlers.onCreateBlankTab], ['Graphing', handlers.onCreateGraphPageTab],
      ['Integration', handlers.onOpenNewIntegration], ['Notebook', handlers.onCreateNotebookPageTab],
    ] as const) {
      fireEvent.click(plus);
      fireEvent.click(screen.getByRole('menuitem', { name }));
      expect(handler).toHaveBeenCalledTimes(1);
      expect(screen.queryByRole('menu')).not.toBeInTheDocument();
    }
  });

  it('opens Guide, History and Settings from the app menu', () => {
    const handlers = renderTabs([tab({ id: 'workspace.graphing.1', isActive: true })]);
    for (const [name, kind] of [['Guide', 'guide-page'], ['History', 'history'], ['Settings', 'settings']]) {
      fireEvent.click(screen.getByTestId('workspace-tab-add-menu'));
      fireEvent.click(within(screen.getByTestId('workspace-tab-app-menu')).getByRole('menuitem', { name }));
      expect(handlers.onOpenAppPageTab).toHaveBeenLastCalledWith(kind);
    }
  });

  it('opens the plus list with Ctrl+K on its first entry, walks it with the arrows and gives the focus back on Escape', () => {
    renderTabs([tab({ id: 'workspace.graphing.1', isActive: true })]);
    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    const item = (name: string) => screen.getByRole('menuitem', { name });
    expect(item('Equation')).toHaveFocus();
    fireEvent.keyDown(item('Equation'), { key: 'ArrowUp' });
    expect(item('Notebook')).toHaveFocus();
    fireEvent.keyDown(item('Notebook'), { key: 'ArrowDown' });
    expect(item('Equation')).toHaveFocus();
    fireEvent.keyDown(item('Equation'), { key: 'End' });
    expect(item('Notebook')).toHaveFocus();
    fireEvent.keyDown(item('Notebook'), { key: 'Escape' });
    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
    expect(screen.getByTestId('workspace-tab-add')).toHaveFocus();
  });

  it('shows one menu at a time and closes it on a press outside', () => {
    renderTabs([tab({ id: 'workspace.graphing.1', isActive: true })]);
    fireEvent.click(screen.getByTestId('workspace-tab-add'));
    fireEvent.click(screen.getByTestId('workspace-tab-add-menu'));
    expect(screen.getAllByRole('menu')).toHaveLength(1);
    expect(screen.getByTestId('workspace-tab-app-menu')).toBeInTheDocument();
    fireEvent.pointerDown(document.body);
    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  });

  it('stays open when a page takes the focus by itself, and closes when Tab leaves it', () => {
    renderTabs([tab({ id: 'one', isActive: true })]); const field = document.createElement('input'); document.body.append(field);
    fireEvent.click(screen.getByTestId('workspace-tab-add-menu')); fireEvent.focusIn(field);
    expect(screen.getByTestId('workspace-tab-app-menu')).toBeVisible();
    fireEvent.keyDown(screen.getByTestId('workspace-tab-app-menu'), { key: 'Tab' }); fireEvent.focusIn(field);
    expect(screen.queryByTestId('workspace-tab-app-menu')).toBeNull(); field.remove();
  });

  it('goes on beside the button when Tab leaves a menu, and keeps Tab inside a question', () => {
    renderTabs([tab({ id: 'a', isActive: true, activeJobCount: 1, workspaceKind: 'new-equation' })]); const add = screen.getByTestId('workspace-tab-add'); fireEvent.click(add);
    fireEvent.keyDown(screen.getByTestId('workspace-tab-create-menu'), { key: 'Tab' }); expect(screen.queryByTestId('workspace-tab-create-menu')).toBeNull(); expect(add).toHaveFocus();
    fireEvent.click(screen.getByRole('button', { name: 'Close Sketch' })); const choices = within(screen.getByRole('alertdialog')).getAllByRole('button'); expect(choices[0]).toHaveFocus();
    fireEvent.keyDown(choices[0]!, { key: 'Tab', shiftKey: true }); expect(choices.at(-1)).toHaveFocus(); fireEvent.keyDown(choices.at(-1)!, { key: 'Tab' }); expect(choices[0]).toHaveFocus();
  });

  it('walks the tabs with the arrows, Home and End, and gives the focus back to a renamed tab', () => {
    const { onFocusTab } = renderTabs([tab({ id: 'a', title: 'One', isActive: true }), tab({ id: 'b', title: 'Two' }), tab({ id: 'c', title: 'Three' })]); const tabs = screen.getAllByRole('tab');
    tabs[0]!.focus(); for (const [key, at] of [['ArrowRight', 1], ['End', 2], ['ArrowRight', 0], ['ArrowLeft', 2], ['Home', 0]] as const) { fireEvent.keyDown(document.activeElement!, { key }); expect(tabs[at]).toHaveFocus(); }
    expect(onFocusTab).not.toHaveBeenCalled();
    fireEvent.click(screen.getByTestId('workspace-tab-menu-button')); fireEvent.click(screen.getByRole('menuitem', { name: 'Rename' })); const field = screen.getByRole('textbox'); fireEvent.keyDown(field, { key: 'ArrowRight' }); expect(field).toHaveFocus();
    fireEvent.keyDown(field, { key: 'Escape' }); expect(screen.getAllByRole('tab')[0]).toHaveFocus();
  });

  it('opens the Patreon page in a separate tab from Support REZANOVA and closes the menu', async () => {
    renderTabs([tab({ id: 'workspace.graphing.1', isActive: true })]);
    const open = vi.spyOn(window, 'open').mockReturnValue(null);
    try {
      fireEvent.click(screen.getByTestId('workspace-tab-add-menu'));
      fireEvent.click(screen.getByRole('menuitem', { name: 'Support REZANOVA' }));
      await waitFor(() => expect(open).toHaveBeenCalledWith(
        'https://www.patreon.com/REZANOVACAS', '_blank', 'noopener,noreferrer'));
      expect(open).toHaveBeenCalledTimes(1);
      expect(screen.queryByTestId('workspace-tab-app-menu')).not.toBeInTheDocument();
    } finally {
      open.mockRestore();
    }
  });

  it('lists the workspaces being rebuilt in the app menu, folded, disabled and signed', () => {
    renderTabs([tab({ id: 'workspace.graphing.1', isActive: true })]);

    fireEvent.click(screen.getByTestId('workspace-tab-add-menu'));
    expect(screen.queryByTestId('workspace-tab-unavailable-group')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('menuitem', { name: 'Being rebuilt: 7 workspaces' }));
    const group = screen.getByTestId('workspace-tab-unavailable-group');
    // Old Calculus was removed entirely (OLD-CODE-REMOVAL, 2026-12-04): it is not listed.
    expect(within(group).getAllByRole('menuitem')).toHaveLength(7);
    for (const label of ['Calculate', 'Table', 'Matrix', 'Vector', 'Trigonometry', 'Geometry', 'Statistics']) {
      expect(within(group).getByRole('menuitem', { name: `${label}. Unavailable: being rebuilt` })).toBeDisabled();
    }
  });

  it('focuses an existing workspace tab', () => {
    const handlers = renderTabs([
      tab({ id: 'workspace.graphing.1', isActive: true }),
      tab({
        id: 'workspace.new-equation.2',
        title: 'Equation',
        workspaceKind: 'new-equation',
      }),
    ]);

    fireEvent.click(screen.getByRole('tab', { name: /Equation/ }));

    expect(handlers.onFocusTab).toHaveBeenCalledWith('workspace.new-equation.2');
  });

  it('renames from the compact tab menu', () => {
    const handlers = renderTabs([
      tab({ id: 'workspace.graphing.1', isActive: true }),
    ]);

    openMenu('Sketch');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Rename' }));

    const input = screen.getByLabelText('Workspace tab name');
    fireEvent.change(input, { target: { value: '  Scratch Work  ' } });
    fireEvent.click(screen.getByText('Save'));

    expect(handlers.onRenameTab).toHaveBeenCalledWith('workspace.graphing.1', '  Scratch Work  ');
  });

  it('dispatches close others and stop actions from the tab menu', () => {
    const handlers = renderTabs([
      tab({
        activeJobCount: 1, workspaceKind: 'new-equation',
        id: 'workspace.graphing.1',
        isActive: true,
      }),
      tab({
        id: 'workspace.new-equation.2',
        title: 'Equation',
        workspaceKind: 'new-equation',
      }),
    ]);

    openMenu('Sketch');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Stop jobs in this tab' }));
    expect(handlers.onStopJobsInTab).toHaveBeenCalledWith('workspace.graphing.1');

    openMenu('Sketch');
    fireEvent.click(screen.getByRole('menuitem', { name: 'Close others' }));
    expect(handlers.onCloseOtherTabs).toHaveBeenCalledWith('workspace.graphing.1');
  });

  it('closes idle tabs immediately', () => {
    const handlers = renderTabs([
      tab({ id: 'workspace.graphing.1', isActive: true }),
    ]);

    fireEvent.click(screen.getByLabelText('Close Sketch'));

    expect(handlers.onCloseTab).toHaveBeenCalledWith('workspace.graphing.1');
  });

  it('confirms before closing a tab with active jobs', () => {
    const handlers = renderTabs([
      tab({
        activeJobCount: 1, workspaceKind: 'new-equation',
        id: 'workspace.graphing.1',
        isActive: true,
      }),
    ]);

    fireEvent.click(screen.getByLabelText('Close Sketch'));

    expect(screen.getByRole('alertdialog', { name: 'Close workspace tab with active jobs' }))
      .toHaveTextContent('Cancel jobs before closing');
    expect(handlers.onCloseTab).not.toHaveBeenCalled();

    fireEvent.click(screen.getByText('Keep open'));
    expect(handlers.onCloseTab).not.toHaveBeenCalled();

    fireEvent.click(screen.getByLabelText('Close Sketch'));
    fireEvent.click(screen.getByText('Cancel jobs and close'));

    expect(handlers.onCloseTab).toHaveBeenCalledWith('workspace.graphing.1');
  });

  it('opens the tab menu from right-click', () => {
    renderTabs([
      tab({ id: 'workspace.graphing.1', isActive: true }),
    ]);

    fireEvent.contextMenu(screen.getByTestId('workspace-tab'));

    expect(screen.getByRole('menu', { name: 'Open actions for Sketch' })).toBeInTheDocument();
  });

  it('protects Settings and History app page tabs from rename and solver actions', () => {
    renderTabs([
      tab({
        actionPolicy: APP_PAGE_TAB_ACTION_POLICY,
        id: 'settings.2',
        isActive: true,
        surfaceKind: 'page',
        title: 'Settings',
        workspaceKind: 'settings',
      }),
    ]);

    openMenu('Settings');

    expect(screen.getByTestId('workspace-tab')).toHaveAttribute('data-surface-kind', 'page');
    expect(screen.queryByRole('menuitem', { name: 'Rename' })).not.toBeInTheDocument();
    expect(screen.getByRole('menuitem', { name: 'Close' })).toBeInTheDocument();
    expect(screen.getByRole('menuitem', { name: 'Close others' })).toBeInTheDocument();
    expect(screen.queryByRole('menuitem', { name: 'Stop jobs in this tab' })).not.toBeInTheDocument();
  });
});

it('closes a graph that is still drawing without a question: nothing is lost', () => {
  const handlers = renderTabs([tab({ id: 'a', isActive: true, title: 'Graphing', activeJobCount: 1 })]);
  fireEvent.click(screen.getByRole('button', { name: 'Close Graphing' }));
  expect(screen.queryByRole('alertdialog')).toBeNull(); expect(handlers.onCloseTab).toHaveBeenCalledWith('a');
});

describe('a tab that was closed', () => {
  afterEach(() => { vi.useRealTimers(); });
  const open = [tab({ id: 'a', isActive: true, title: 'Graphing' })];

  it('says so beside the buttons, with Undo, and can be put away', () => {
    const handlers = renderTabs(open, { closedNote: { titles: ['Graphing 2'], index: 1 } });
    expect(screen.getByRole('status')).toHaveTextContent('Graphing 2 closed');
    fireEvent.click(screen.getByRole('button', { name: 'Undo' })); expect(handlers.onUndoClose).toHaveBeenCalledOnce();
    fireEvent.click(screen.getByRole('button', { name: 'Hide this note' })); expect(handlers.onDismissClosedNote).toHaveBeenCalledOnce();
  });

  it('counts them when several were closed at once', () => {
    renderTabs(open, { closedNote: { titles: ['Graphing 2', 'Equation', 'Settings'], index: 1 } });
    expect(screen.getByRole('status')).toHaveTextContent('3 tabs closed');
  });

  it('stays while someone points at it, and ends by itself afterwards', () => {
    vi.useFakeTimers(); const handlers = renderTabs(open, { closedNote: { titles: ['Graphing 2'], index: 1 } }); const note = screen.getByRole('status');
    act(() => { vi.advanceTimersByTime(9_000); }); fireEvent.pointerEnter(note); act(() => { vi.advanceTimersByTime(60_000); });
    expect(handlers.onDismissClosedNote).not.toHaveBeenCalled();
    fireEvent.pointerLeave(note); act(() => { vi.advanceTimersByTime(10_000); });
    expect(handlers.onDismissClosedNote).toHaveBeenCalledOnce();
  });

  it('is in the plus list under "Recently closed" and comes back from there', () => {
    const handlers = renderTabs(open, { closedTabs: [{ id: 'b', title: 'Graphing 2', workspaceKind: 'graphing', formula: 'y=x^2' }, { id: 'c', title: 'Notes', workspaceKind: 'notebook', formula: null }] });
    fireEvent.click(screen.getByTestId('workspace-tab-add'));
    const closed = within(screen.getByRole('group', { name: 'Recently closed' }));
    expect(closed.getAllByRole('menuitem').map((item) => item.textContent)).toEqual([expect.stringMatching(/^(x=)?Graphing 2/u), expect.stringMatching(/Notes$/u)]);
    fireEvent.click(closed.getByRole('menuitem', { name: 'Notes' }));
    expect(handlers.onReopenTab).toHaveBeenCalledWith('c'); expect(screen.queryByTestId('closed-tabs')).toBeNull();
  });

  it('leaves the plus list as it is when nothing was closed', () => {
    renderTabs(open); fireEvent.click(screen.getByTestId('workspace-tab-add'));
    expect(screen.queryByText('Recently closed')).toBeNull();
  });
});
