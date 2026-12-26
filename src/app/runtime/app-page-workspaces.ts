// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export const NEW_INTEGRATION_PAGE_WORKSPACE_KIND = 'new-integration' as const;
export const NEW_EQUATION_PAGE_WORKSPACE_KIND = 'new-equation' as const;
export const SETTINGS_PAGE_WORKSPACE_KIND = 'settings' as const;
export const HISTORY_PAGE_WORKSPACE_KIND = 'history' as const;
export const GUIDE_PAGE_WORKSPACE_KIND = 'guide-page' as const;
export const NOTEBOOK_PAGE_WORKSPACE_KIND = 'notebook' as const;
export const GRAPHING_PAGE_WORKSPACE_KIND = 'graphing' as const;

export type AppPageWorkspaceKind =
  | typeof NEW_INTEGRATION_PAGE_WORKSPACE_KIND
  | typeof NEW_EQUATION_PAGE_WORKSPACE_KIND
  | typeof SETTINGS_PAGE_WORKSPACE_KIND
  | typeof HISTORY_PAGE_WORKSPACE_KIND
  | typeof GUIDE_PAGE_WORKSPACE_KIND
  | typeof NOTEBOOK_PAGE_WORKSPACE_KIND
  | typeof GRAPHING_PAGE_WORKSPACE_KIND;

export type SingletonAppPageWorkspaceKind =
  | typeof SETTINGS_PAGE_WORKSPACE_KIND
  | typeof HISTORY_PAGE_WORKSPACE_KIND
  | typeof GUIDE_PAGE_WORKSPACE_KIND;

/** Guide, History and Settings have one tab each. */
export const isSingletonWorkspaceKind = (kind: AppPageWorkspaceKind): kind is SingletonAppPageWorkspaceKind =>
  kind === SETTINGS_PAGE_WORKSPACE_KIND || kind === HISTORY_PAGE_WORKSPACE_KIND || kind === GUIDE_PAGE_WORKSPACE_KIND;

export const APP_PAGE_WORKSPACE_KINDS: readonly AppPageWorkspaceKind[] = [
  NEW_INTEGRATION_PAGE_WORKSPACE_KIND,
  NEW_EQUATION_PAGE_WORKSPACE_KIND,
  SETTINGS_PAGE_WORKSPACE_KIND,
  HISTORY_PAGE_WORKSPACE_KIND,
  GUIDE_PAGE_WORKSPACE_KIND,
  NOTEBOOK_PAGE_WORKSPACE_KIND,
  GRAPHING_PAGE_WORKSPACE_KIND,
];

const WORKSPACE_NAMES: Readonly<Record<AppPageWorkspaceKind, string>> = {
  [NEW_EQUATION_PAGE_WORKSPACE_KIND]: 'Equation',
  [GRAPHING_PAGE_WORKSPACE_KIND]: 'Graphing',
  [NEW_INTEGRATION_PAGE_WORKSPACE_KIND]: 'Integration',
  [NOTEBOOK_PAGE_WORKSPACE_KIND]: 'Notebook',
  [GUIDE_PAGE_WORKSPACE_KIND]: 'Guide',
  [HISTORY_PAGE_WORKSPACE_KIND]: 'History',
  [SETTINGS_PAGE_WORKSPACE_KIND]: 'Settings',
};

/** A workspace's own name, which its first open tab carries (APP-FRAME1). */
export function appPageWorkspaceTitle(workspaceKind: AppPageWorkspaceKind) {
  return WORKSPACE_NAMES[workspaceKind];
}

/** What an unnamed tab was called before APP-FRAME1, and what an unnamed notebook still calls itself. */
const UNNAMED: Partial<Record<AppPageWorkspaceKind, string>> = {
  [NEW_INTEGRATION_PAGE_WORKSPACE_KIND]: 'New Integration',
  [GRAPHING_PAGE_WORKSPACE_KIND]: 'Untitled Graph',
  [NOTEBOOK_PAGE_WORKSPACE_KIND]: 'Untitled Notebook',
};
const isNumbered = (title: string, name: string) => title === name || (title.startsWith(`${name} `) && /^\d+$/u.test(title.slice(name.length + 1)));

/** The first free one of "Graphing", "Graphing 2", "Graphing 3"… */
export function freeWorkspaceTitle(workspaceKind: AppPageWorkspaceKind, taken: readonly string[]) {
  const name = appPageWorkspaceTitle(workspaceKind);
  if (!taken.includes(name)) return name;
  let number = 2; while (taken.includes(`${name} ${number}`)) number += 1;
  return `${name} ${number}`;
}

/**
 * The title a tab gets when it is given one: a name a person chose stays as it is; no name, or a name of the app's own
 * making, is an automatic one, and no two open tabs share an automatic one. `before` is the tab's automatic title, if
 * it has one, which it keeps.
 */
export function workspaceTitleFor(workspaceKind: AppPageWorkspaceKind, wanted: string, taken: readonly string[], before: string | null) {
  const title = wanted.trim(); const unnamed = UNNAMED[workspaceKind];
  if (title === '' || (unnamed !== undefined && isNumbered(title, unnamed))) {
    return { title: before ?? freeWorkspaceTitle(workspaceKind, taken), source: 'default' as const };
  }
  if (!isNumbered(title, appPageWorkspaceTitle(workspaceKind))) return { title, source: 'custom' as const };
  return { title: taken.includes(title) ? freeWorkspaceTitle(workspaceKind, taken) : title, source: 'default' as const };
}
