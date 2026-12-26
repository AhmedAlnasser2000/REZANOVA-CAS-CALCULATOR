// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  APP_PAGE_WORKSPACE_KINDS,
  freeWorkspaceTitle,
  isSingletonWorkspaceKind,
  NEW_EQUATION_PAGE_WORKSPACE_KIND,
  NEW_INTEGRATION_PAGE_WORKSPACE_KIND,
} from './app-page-workspaces';
import { MAX_CLOSED_TABS, tabHasWork, type ClosedTab } from './closed-tabs';
import { EQUATION_DRAFT_KEY, EQUATION_DRAFT_KEY_V1, loadEquationDrafts } from './new-equation-drafts';
import { INTEGRATION_DRAFT_KEY, loadIntegrationDrafts } from './new-integration-drafts';
import {
  createBlankWorkspaceInstance,
  createInitialWorkspaceInstancesState,
  DEFAULT_WORKSPACE_KIND,
  renameWorkspaceInstance,
  restoreSavedTab,
  savedTabOf,
  updateWorkspaceInstanceSurfaceState,
  type SavedTab,
  type WorkspaceInstance,
  type WorkspaceInstancesState,
  type WorkspaceInstanceStateSlot,
  type WorkspaceKind,
} from './workspace-instances';

/**
 * The open tabs come back (APP-FRAME1; owner, 2026-12-26: always, also after the window was closed). Each window keeps
 * its own tabs under a number of its own, in this browser only: what is typed, the order, the names, the tab in front
 * and the last closed tabs. Answers are never stored. This module only reads and writes; tab-session-window.ts finds
 * which number is this window's.
 */
export const TAB_SESSION_PREFIX = 'rezanova.tabs.v1.';
const VERSION = 1;

type SavedClosedTab = Omit<ClosedTab, 'tab'> & { tab: SavedTab };
export type SavedTabSession = {
  version: typeof VERSION;
  savedAt: number;
  activeId: string;
  nextOrder: number;
  tabs: SavedTab[];
  closed: SavedClosedTab[];
  /** The app stopped on an error, or never got through its start: next time an empty tab opens in front, so the same page cannot stop the app again. */
  stopped?: true;
};
type TabStorage = Pick<Storage, 'getItem' | 'setItem' | 'removeItem' | 'key' | 'length'>;

export const tabSessionKey = (slot: string) => `${TAB_SESSION_PREFIX}${slot}`;

const isRecord = (value: unknown): value is Record<string, unknown> => Boolean(value && typeof value === 'object' && !Array.isArray(value));
const finite = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value);

function readTab(value: unknown): SavedTab | null {
  if (!isRecord(value)) return null;
  const { createdAt, id, lastActivatedAt, order, surfaceState, title, titleSource, updatedAt, workspaceKind } = value;
  if (typeof id !== 'string' || id === '' || !APP_PAGE_WORKSPACE_KINDS.includes(workspaceKind as WorkspaceKind)
    || typeof title !== 'string' || title === '' || (titleSource !== 'default' && titleSource !== 'custom')
    || !finite(order) || !finite(createdAt) || !finite(updatedAt) || !finite(lastActivatedAt)
    || (surfaceState !== null && !isRecord(surfaceState))) return null;
  // What a tab holds is checked by its own page, which knows its older formats.
  return { id, workspaceKind: workspaceKind as WorkspaceKind, title, titleSource, order, createdAt, updatedAt, lastActivatedAt, surfaceState };
}

/** Reads one saved window; a damaged tab is left out and the others stay. */
export function readTabSession(text: string | null): SavedTabSession | null {
  if (!text) return null;
  let value: unknown; try { value = JSON.parse(text); } catch { return null; }
  if (!isRecord(value) || value.version !== VERSION || !Array.isArray(value.tabs)) return null;
  const seen = new Set<string>();
  const fresh = (tab: SavedTab | null): tab is SavedTab => { if (!tab || seen.has(tab.id)) return false; seen.add(tab.id); return true; };
  const tabs = value.tabs.map(readTab).filter(fresh);
  const closed = (Array.isArray(value.closed) ? value.closed : []).flatMap((item): SavedClosedTab[] => {
    if (!isRecord(item) || !finite(item.closedAt) || !Number.isSafeInteger(item.index) || Number(item.index) < 0) return [];
    const tab = readTab(item.tab);
    return fresh(tab) ? [{ tab, index: Number(item.index), closedAt: item.closedAt, wasActive: item.wasActive === true }] : [];
  }).slice(0, MAX_CLOSED_TABS);
  if (tabs.length === 0) return null;
  return {
    version: VERSION, savedAt: finite(value.savedAt) ? value.savedAt : 0, tabs, closed,
    activeId: tabs.some(({ id }) => id === value.activeId) ? String(value.activeId) : tabs[0].id,
    nextOrder: Math.max(finite(value.nextOrder) ? value.nextOrder : 1, ...[...tabs, ...closed.map(({ tab }) => tab)].map(({ order }) => order + 1)),
    ...(value.stopped === true ? { stopped: true } : {}),
  };
}

export function tabSessionOf(state: WorkspaceInstancesState, savedAt: number, stopped = false): SavedTabSession {
  return {
    ...(stopped ? { stopped } : {}),
    version: VERSION, savedAt, activeId: state.activeInstanceId, nextOrder: state.nextOrder,
    tabs: state.instances.map(savedTabOf),
    closed: state.closed.map(({ tab, ...rest }) => ({ ...rest, tab: savedTabOf(tab) })),
  };
}

export const withEmptyTabInFront = (state: WorkspaceInstancesState) => createBlankWorkspaceInstance(state, DEFAULT_WORKSPACE_KIND);

export function stateFromTabSession(session: SavedTabSession): WorkspaceInstancesState {
  const state: WorkspaceInstancesState = {
    activeInstanceId: session.activeId, nextOrder: session.nextOrder, undo: null,
    instances: session.tabs.map(restoreSavedTab),
    closed: session.closed.map(({ tab, ...rest }) => ({ ...rest, tab: restoreSavedTab(tab) })),
  };
  return session.stopped ? withEmptyTabInFront(state) : state;
}

/** The numbers under which windows are saved here, the last used first. */
export function savedWindows(storage: TabStorage): { slot: string; savedAt: number }[] {
  const found: { slot: string; savedAt: number }[] = [];
  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);
    if (key?.startsWith(TAB_SESSION_PREFIX)) found.push({ slot: key.slice(TAB_SESSION_PREFIX.length), savedAt: readTabSession(storage.getItem(key))?.savedAt ?? 0 });
  }
  return found.sort((a, b) => b.savedAt - a.savedAt || a.slot.localeCompare(b.slot));
}

const sameTab = (a: SavedTab, b: SavedTab) => a.workspaceKind === b.workspaceKind && a.createdAt === b.createdAt && JSON.stringify(a.surfaceState) === JSON.stringify(b.surfaceState);

/**
 * Adds what another window held, one that is no longer open: its tabs with work behind the open ones, and its closed
 * tabs among the closed ones. IDs are made anew, because two windows number their tabs alike. A tab that both held, unchanged,
 * stays one: without the browser's locks two open windows can hold the same tabs.
 */
export function withTabsOf(state: WorkspaceInstancesState, other: SavedTabSession): WorkspaceInstancesState {
  let nextOrder = state.nextOrder;
  const renumbered = (tab: SavedTab): WorkspaceInstance => {
    const order = nextOrder; nextOrder += 1;
    return restoreSavedTab({ ...tab, order, id: `workspace.${tab.workspaceKind}.${order}` });
  };
  const instances = [...state.instances];
  for (const tab of other.tabs) {
    if (isSingletonWorkspaceKind(tab.workspaceKind) || !tabHasWork(tab) || instances.some((open) => sameTab(open, tab))) continue;
    const titles = instances.map(({ title }) => title);
    instances.push(renumbered({ ...tab, title: tab.titleSource === 'default' && titles.includes(tab.title) ? freeWorkspaceTitle(tab.workspaceKind, titles) : tab.title }));
  }
  const closed = [...state.closed, ...other.closed.filter(({ tab }) => !state.closed.some((known) => sameTab(known.tab, tab))).map((item) => ({ ...item, tab: renumbered(item.tab) }))]
    .sort((a, b) => b.closedAt - a.closedAt).slice(0, MAX_CLOSED_TABS);
  return { ...state, instances, closed, nextOrder };
}

const DRAFT_KEYS = [EQUATION_DRAFT_KEY, EQUATION_DRAFT_KEY_V1, INTEGRATION_DRAFT_KEY];

/** The tabs Equation and Integration kept for themselves before every tab was kept here: read once, then removed. */
export function stateFromOlderDrafts(storage: TabStorage): WorkspaceInstancesState | null {
  const drafts: { kind: WorkspaceKind; title: string; state: WorkspaceInstanceStateSlot }[] = [
    ...loadEquationDrafts(storage).map(({ draft, title }) => ({ kind: NEW_EQUATION_PAGE_WORKSPACE_KIND, title, state: { ...draft } })),
    ...loadIntegrationDrafts(storage).map(({ draft, formulaView, title }) => ({ kind: NEW_INTEGRATION_PAGE_WORKSPACE_KIND, title, state: { ...draft, formulaView: formulaView ?? 'compact' } })),
  ];
  const [first, ...rest] = drafts; if (!first) return null;
  const fill = (state: WorkspaceInstancesState, { state: surfaceState, title }: typeof first) =>
    renameWorkspaceInstance(updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, surfaceState), state.activeInstanceId, title);
  let state = fill(createInitialWorkspaceInstancesState({}, first.kind), first); const front = state.activeInstanceId;
  for (const draft of rest) state = fill(createBlankWorkspaceInstance(state, draft.kind), draft);
  return { ...state, activeInstanceId: front };
}
export const removeOlderDrafts = (storage: TabStorage) => { for (const key of DRAFT_KEYS) storage.removeItem(key); };

/**
 * Writes this window's tabs. When the browser's room is full the closed tabs go first, the oldest before the others.
 * Gives back what it wrote, or null when not even the open tabs fit.
 */
export function writeTabSession(storage: TabStorage, slot: string, session: SavedTabSession): string | null {
  for (let { closed } = session; ; closed = closed.slice(0, -1)) {
    const text = JSON.stringify({ ...session, closed });
    try { storage.setItem(tabSessionKey(slot), text); return text; } catch { if (closed.length === 0) return null; }
  }
}
