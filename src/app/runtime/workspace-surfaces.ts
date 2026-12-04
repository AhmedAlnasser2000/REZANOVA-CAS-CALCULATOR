import {
  FORMULA_VIEWER_WORKSPACE_KIND,
  type FormulaViewerWorkspaceKind,
} from './formula-viewer-artifacts';
import {
  GRAPHING_PAGE_WORKSPACE_KIND,
  NEW_EQUATION_PAGE_WORKSPACE_KIND,
  NEW_INTEGRATION_PAGE_WORKSPACE_KIND,
  type SingletonAppPageWorkspaceKind,
  type AppPageWorkspaceKind,
} from './app-page-workspaces';
import type { WorkspaceKind } from './workspace-instances';

/** Every workspace is a page since OLD-CODE-REMOVAL removed the calculator shell (2026-12-04). */
export type WorkspaceSurfaceKind = 'page';
export type LivePageSurfaceKind = FormulaViewerWorkspaceKind | AppPageWorkspaceKind;

export type WorkspaceTabActionPolicy = {
  canClose: boolean;
  canCloseOthers: boolean;
  canRename: boolean;
  canStopJobs: boolean;
};

export type WorkspaceSurfaceDescriptor = {
  pageKind: LivePageSurfaceKind;
  surfaceKind: WorkspaceSurfaceKind;
  tabActionPolicy: WorkspaceTabActionPolicy;
};

export type SingletonPageSurfacePolicy = {
  pageKind: SingletonAppPageWorkspaceKind;
  singleton: true;
};

export const FORMULA_VIEWER_PAGE_TAB_ACTION_POLICY: WorkspaceTabActionPolicy = {
  canClose: true,
  canCloseOthers: true,
  canRename: true,
  canStopJobs: false,
};

export const APP_PAGE_TAB_ACTION_POLICY: WorkspaceTabActionPolicy = {
  canClose: true,
  canCloseOthers: true,
  canRename: false,
  canStopJobs: false,
};

/** Pages that run jobs (Graphing, New Integration, Equation): they can be renamed and their jobs stopped. */
export const COMPUTING_PAGE_TAB_ACTION_POLICY: WorkspaceTabActionPolicy = {
  canClose: true,
  canCloseOthers: true,
  canRename: true,
  canStopJobs: true,
};

export const SINGLETON_PAGE_SURFACE_POLICIES: readonly SingletonPageSurfacePolicy[] = [
  {
    pageKind: 'settings',
    singleton: true,
  },
  {
    pageKind: 'history',
    singleton: true,
  },
  {
    pageKind: 'guide-page',
    singleton: true,
  },
];

export function resolveWorkspaceSurfaceDescriptor(
  workspaceKind: WorkspaceKind,
): WorkspaceSurfaceDescriptor {
  if (workspaceKind === FORMULA_VIEWER_WORKSPACE_KIND) {
    return {
      pageKind: FORMULA_VIEWER_WORKSPACE_KIND,
      surfaceKind: 'page',
      tabActionPolicy: FORMULA_VIEWER_PAGE_TAB_ACTION_POLICY,
    };
  }

  return {
    pageKind: workspaceKind,
    surfaceKind: 'page',
    tabActionPolicy: (
      workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND
      || workspaceKind === NEW_INTEGRATION_PAGE_WORKSPACE_KIND
      || workspaceKind === NEW_EQUATION_PAGE_WORKSPACE_KIND
    )
      ? COMPUTING_PAGE_TAB_ACTION_POLICY
      : APP_PAGE_TAB_ACTION_POLICY,
  };
}
