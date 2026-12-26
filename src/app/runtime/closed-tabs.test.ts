// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { MAX_CLOSED_TABS, tabHasWork } from './closed-tabs';
import {
  closeOtherWorkspaceInstances, closeWorkspaceInstance, createBlankWorkspaceInstance, createInitialWorkspaceInstancesState, focusWorkspaceInstance,
  reopenClosedInstance, undoWorkspaceClose, updateWorkspaceInstanceSurfaceState, type WorkspaceInstancesState, type WorkspaceInstanceStateSlot, type WorkspaceKind,
} from './workspace-instances';

const equation = (math: string): WorkspaceInstanceStateSlot => ({ rows: [{ math }, { math: '' }] });
const notebook = (libraryId: string): WorkspaceInstanceStateSlot => ({ kind: 'notebook-surface-state', libraryId, revision: 1, title: 'Notes' });
const graph = (...items: unknown[]): WorkspaceInstanceStateSlot => ({ version: 7, document: { version: 4, title: 'Graphing', contentRevision: 0, items }, authoring: { piecewiseDrafts: [] } });
const curve = { kind: 'relation', source: { sourceLatex: 'y=x' } };
/** A state with these tabs in this order, the last one in front. */
function tabs(...all: [WorkspaceKind, WorkspaceInstanceStateSlot][]): WorkspaceInstancesState {
  const [[kind, first], ...rest] = all; let now = 0; const options = { now: () => (now += 1) };
  let state = createInitialWorkspaceInstancesState(options, kind); state = updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, first);
  for (const [next, content] of rest) { state = createBlankWorkspaceInstance(state, next, options); state = updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, content); }
  return state;
}
const titles = (state: WorkspaceInstancesState) => state.instances.map(({ title }) => title);
const idOf = (state: WorkspaceInstancesState, title: string) => state.instances.find((tab) => tab.title === title)!.id;

describe('whether a tab holds work', () => {
  it('is what a person typed, not an empty page', () => {
    expect(tabHasWork({ workspaceKind: 'new-equation', surfaceState: equation('') })).toBe(false);
    expect(tabHasWork({ workspaceKind: 'new-equation', surfaceState: null })).toBe(false);
    expect(tabHasWork({ workspaceKind: 'new-equation', surfaceState: equation('x=1') })).toBe(true);
    expect(tabHasWork({ workspaceKind: 'new-integration', surfaceState: { source: 'x' } })).toBe(true);
    expect(tabHasWork({ workspaceKind: 'settings', surfaceState: null })).toBe(false);
    expect(tabHasWork({ workspaceKind: 'graphing', surfaceState: graph() })).toBe(false);
    expect(tabHasWork({ workspaceKind: 'graphing', surfaceState: graph({ kind: 'invalid-relation-draft', source: { sourceLatex: ' ' } }, { kind: 'note', text: '' }) })).toBe(false);
  });

  it('is anything in a graph’s list: a formula, a parameter, a note, a set of points', () => {
    for (const item of [curve, { kind: 'parameter', parameter: {} }, { kind: 'note', text: 'see page 3' }, { kind: 'point-set', source: { sourceLatex: '' }, points: [] }]) {
      expect(tabHasWork({ workspaceKind: 'graphing', surfaceState: graph(item) })).toBe(true);
    }
  });
});

describe('closing a tab and undoing it', () => {
  it('puts the tab back where it stood, in front when it was in front, with what it held', () => {
    const before = focusWorkspaceInstance(tabs(['new-equation', equation('x=1')], ['graphing', graph(curve)], ['new-integration', { source: 'x' }]), 'workspace.graphing.2');
    const closed = closeWorkspaceInstance(before, 'workspace.graphing.2');
    expect(titles(closed)).toEqual(['Equation', 'Integration']);
    const back = undoWorkspaceClose(closed);
    expect(titles(back)).toEqual(['Equation', 'Graphing', 'Integration']);
    expect(back.instances[1].surfaceState).toBe(before.instances[1].surfaceState);
    expect(back.activeInstanceId).toBe('workspace.graphing.2');
    expect([back.closed, back.undo]).toEqual([[], null]);
  });

  it('leaves the tab in front alone when another one comes back', () => {
    const before = tabs(['new-equation', equation('x=1')], ['graphing', graph(curve)]);
    const back = undoWorkspaceClose(closeWorkspaceInstance(before, idOf(before, 'Equation')));
    expect(titles(back)).toEqual(['Equation', 'Graphing']);
    expect(back.activeInstanceId).toBe(idOf(back, 'Graphing'));
  });

  it('takes the empty tab away again that stood in for the last one, but not when it was used', () => {
    const only = tabs(['new-equation', equation('x=1')]); const closed = closeWorkspaceInstance(only, only.activeInstanceId);
    expect(titles(closed)).toEqual(['Equation']);
    expect(closed.activeInstanceId).not.toBe(only.activeInstanceId);
    const back = undoWorkspaceClose(closed);
    expect(back.instances.map(({ id, surfaceState }) => ({ id, surfaceState }))).toEqual(only.instances.map(({ id, surfaceState }) => ({ id, surfaceState })));
    const used = undoWorkspaceClose(updateWorkspaceInstanceSurfaceState(closed, closed.activeInstanceId, equation('y=2')));
    expect(titles(used)).toEqual(['Equation 2', 'Equation']);
  });

  it('undoes "Close others" as one, also the tabs without work', () => {
    const before = tabs(['new-equation', equation('')], ['graphing', graph(curve)], ['settings', null], ['graphing', graph(curve)], ['new-equation', equation('x=1')]);
    const kept = idOf(before, 'Graphing'); const closed = closeOtherWorkspaceInstances(before, kept);
    expect(titles(closed)).toEqual(['Graphing']);
    expect(closed.closed.map(({ tab }) => tab.title)).toEqual(['Equation 2', 'Graphing 2']);
    const back = undoWorkspaceClose(closed);
    expect(back.instances.map(({ id }) => id)).toEqual(before.instances.map(({ id }) => id));
    expect(back.activeInstanceId).toBe(before.activeInstanceId);
  });

  it('offers nothing for a tab that held nothing', () => {
    const before = tabs(['new-equation', equation('x=1')], ['graphing', graph()]);
    const closed = closeWorkspaceInstance(before, before.activeInstanceId);
    expect([closed.closed, closed.undo]).toEqual([[], null]);
  });

  it('gives an automatic name that was taken in the meantime the next free number, in the graph too', () => {
    const before = tabs(['new-equation', equation('x=1')], ['graphing', graph(curve)]);
    const again = createBlankWorkspaceInstance(closeWorkspaceInstance(before, before.activeInstanceId), 'graphing');
    const back = undoWorkspaceClose(again);
    expect(titles(back)).toEqual(['Equation', 'Graphing 2', 'Graphing']);
    expect(back.instances[1].surfaceState).toMatchObject({ document: { title: 'Graphing 2', items: [curve] } });
  });

  it('never opens one page or one notebook twice', () => {
    const book = notebook('notebook.one');
    const before = tabs(['notebook', book], ['settings', null], ['new-equation', equation('x=1')]);
    let state = closeOtherWorkspaceInstances(before, before.activeInstanceId);
    state = createBlankWorkspaceInstance(createBlankWorkspaceInstance(state, 'settings'), 'notebook');
    state = updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, book);
    expect(titles(undoWorkspaceClose(state))).toEqual(titles(state));
  });
});

describe('the closed tabs in the "+" list', () => {
  it('are the last ones with work, the newest first, each notebook once', () => {
    let state = tabs(['new-equation', equation('')]);
    for (let index = 0; index < MAX_CLOSED_TABS + 3; index += 1) {
      state = createBlankWorkspaceInstance(state, 'new-equation');
      state = updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, equation(`x=${index}`));
      state = closeWorkspaceInstance(state, state.activeInstanceId);
    }
    expect(state.closed).toHaveLength(MAX_CLOSED_TABS);
    expect(state.closed[0].tab.surfaceState).toEqual(equation(`x=${MAX_CLOSED_TABS + 2}`));
    for (let time = 0; time < 2; time += 1) {
      state = createBlankWorkspaceInstance(state, 'notebook');
      state = updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, notebook('notebook.one'));
      state = closeWorkspaceInstance(state, state.activeInstanceId);
    }
    expect(state.closed.filter(({ tab }) => tab.workspaceKind === 'notebook')).toHaveLength(1);
  });

  it('come back to the front one by one', () => {
    const before = tabs(['new-equation', equation('x=1')], ['graphing', graph(curve)], ['new-integration', { source: 'x' }]);
    const closed = closeOtherWorkspaceInstances(before, before.activeInstanceId);
    const back = reopenClosedInstance(closed, 'workspace.graphing.2');
    expect(titles(back)).toEqual(['Integration', 'Graphing']);
    expect(back.activeInstanceId).toBe('workspace.graphing.2');
    expect(back.closed.map(({ tab }) => tab.title)).toEqual(['Equation']);
    expect(reopenClosedInstance(back, 'unknown')).toBe(back);
  });
});
