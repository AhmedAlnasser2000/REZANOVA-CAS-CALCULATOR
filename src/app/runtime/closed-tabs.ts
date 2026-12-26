// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { isNotebookLibrarySurfaceState } from '../../lib/notebook/document/surface-state';
import { GRAPHING_PAGE_WORKSPACE_KIND, NOTEBOOK_PAGE_WORKSPACE_KIND } from './app-page-workspaces';
import { workspaceFormulas } from './workspace-formulas';
import type { WorkspaceInstance, WorkspaceInstanceId } from './workspace-instances';

/** A tab that was closed, as it was, and where it stood among the open ones. */
export type ClosedTab = { tab: WorkspaceInstance; index: number; closedAt: number; wasActive: boolean };

/** What one closing took away, which Undo brings back whole: also the tabs without work that "Close others" closed. */
export type UndoableClose = {
  tabs: readonly ClosedTab[];
  /** The empty tab that took the place of the last one, which goes again if it is still empty. */
  fillerId: WorkspaceInstanceId | null;
};

/** How many closed tabs the "+" list keeps (owner, 2026-12-26). */
export const MAX_CLOSED_TABS = 10;

const record = (value: unknown): Record<string, unknown> => (value && typeof value === 'object' ? value as Record<string, unknown> : {});
const list = (value: unknown): unknown[] => (Array.isArray(value) ? value : []);

/** Whether closing the tab would lose something a person made: a formula, anything in a graph's list, or a notebook. */
export function tabHasWork(tab: Pick<WorkspaceInstance, 'workspaceKind' | 'surfaceState'>): boolean {
  if (tab.workspaceKind === NOTEBOOK_PAGE_WORKSPACE_KIND) return isNotebookLibrarySurfaceState(tab.surfaceState);
  if ((workspaceFormulas(tab) ?? []).length > 0) return true;
  if (tab.workspaceKind !== GRAPHING_PAGE_WORKSPACE_KIND) return false;
  const { authoring, document } = record(tab.surfaceState);
  return list(record(authoring).piecewiseDrafts).length > 0
    || list(record(document).items).some((item) => {
      const { kind, source, text } = record(item);
      // A row left empty, and an empty note, are not work; a parameter and a set of points are.
      return kind === 'note' ? typeof text === 'string' && text.trim() !== '' : source === undefined || kind === 'point-set';
    });
}

const notebookOf = ({ tab }: ClosedTab) => (isNotebookLibrarySurfaceState(tab.surfaceState) ? tab.surfaceState.libraryId : null);

/** The closed tabs worth listing, the newest first, each notebook once. */
export function rememberClosed(before: readonly ClosedTab[], closing: readonly ClosedTab[]): ClosedTab[] {
  const all = [...closing.filter(({ tab }) => tabHasWork(tab)).reverse(), ...before]; const notebooks = all.map(notebookOf);
  return all.filter((_, index) => notebooks[index] === null || notebooks.indexOf(notebooks[index]) === index).slice(0, MAX_CLOSED_TABS);
}
